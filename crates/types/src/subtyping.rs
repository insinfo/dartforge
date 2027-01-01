//! Dart 3 normative subtyping algorithm (`is_subtype`).
//!
//! Strictly implements the rule order of:
//! `references/dart-language/resources/type-system/subtyping.md`
//!
//! The convention is that the rules are evaluated from top to bottom; the first rule
//! whose syntactic pattern matches fully defines the answer to the query.

use crate::hierarchy::ClassHierarchy;
use crate::table::{CoreTypes, Type, TypeId, TypeTable};
use std::collections::HashSet;

/// Execution context for subtyping queries.
pub struct SubtypeEnv<'a> {
    pub table: &'a mut TypeTable,
    pub hierarchy: &'a ClassHierarchy,
    pub core: &'a CoreTypes,
    visiting: HashSet<(TypeId, TypeId)>,
    /// The type variable steps of the upper bound in progress (`bounds::up`).
    pub(crate) bounding: Vec<(TypeId, TypeId)>,
}

/// The nesting at which a query is given up: each level takes off one type constructor,
/// one bound or one superinterface, so a type of a real program is far below it, and a
/// query that gets there is one that grows (`class C<X> implements D<C<C<X>>>`, with a
/// contravariant `D`), for which the rules have no answer either.
const SUBTYPE_DEPTH: usize = 1000;

impl<'a> SubtypeEnv<'a> {
    pub fn new(
        table: &'a mut TypeTable,
        hierarchy: &'a ClassHierarchy,
        core: &'a CoreTypes,
    ) -> Self {
        Self {
            table,
            hierarchy,
            core,
            visiting: HashSet::new(),
            bounding: Vec::new(),
        }
    }
}

/// Checks whether `t0` is a subtype of `t1` (`t0 <: t1`) according to the normative rules.
pub fn is_subtype(t0: TypeId, t1: TypeId, env: &mut SubtypeEnv) -> bool {
    // 1. Reflexivity: if T0 and T1 are the same type then T0 <: T1
    if t0 == t1 {
        return true;
    }

    // `_` is top and bottom during inference (`subtype.dart:41-45`): only a
    // whole `_` (not nested).
    if env.core.is_unknown(env.table, t0) || env.core.is_unknown(env.table, t1) {
        return true;
    }

    // `InvalidType` (the recovery type of a name that does not resolve) is a
    // subtype and supertype of everything (`subtype.dart:46-50`): the name's
    // error was already reported, and nothing that depends on the type is
    // reported again. It only exists in analysis (decorated types); in the
    // emitters the table has none.
    if !env.table.empty_display() && (env.table.is_invalid(t0) || env.table.is_invalid(t1)) {
        return true;
    }

    // `T0 <: T1` holds when the rules derive it: a derivation that needs itself is
    // none. With `X extends FutureOr<X>`, `X <: Object` asks for `FutureOr<X> <:
    // Object` and that for `X <: Object`; the answer is no, since `X` may be `int?`.
    if env.visiting.len() >= SUBTYPE_DEPTH || !env.visiting.insert((t0, t1)) {
        return false;
    }

    let result = is_subtype_inner(t0, t1, env);
    env.visiting.remove(&(t0, t1));
    result
}

fn is_subtype_inner(t0_id: TypeId, t1_id: TypeId, env: &mut SubtypeEnv) -> bool {
    let t0 = env.table.get(t0_id).clone();
    let t1 = env.table.get(t1_id).clone();

    // 2. Right Top: if T1 is a top type (dynamic, void, Object?) then T0 <: T1
    if matches!(t1, Type::Dynamic | Type::Void) || t1_id == env.core.object_nullable {
        return true;
    }
    if let Type::Interface {
        class,
        nullable: true,
        ..
    } = t1
        && let Some(obj_class) = env.core.object_class
        && class == obj_class
    {
        return true;
    }

    // 3. Left Top: if T0 is dynamic or void then T0 <: T1 if Object? <: T1
    if matches!(t0, Type::Dynamic | Type::Void) {
        return is_subtype(env.core.object_nullable, t1_id, env);
    }

    // 4. Left Bottom: if T0 is Never then T0 <: T1
    if matches!(t0, Type::Never) {
        return true;
    }

    // Promoted variables `X & S` (subtyping.md, "Right/Left Promoted Variable").
    if let Type::Intersection {
        param,
        bound,
        nullable,
    } = t1
    {
        let x1 = env.table.intern(Type::TypeParameter { param, nullable });
        return is_subtype(t0_id, x1, env) && is_subtype(t0_id, bound, env);
    }
    if let Type::Intersection {
        param,
        bound,
        nullable,
    } = t0
    {
        let x0 = env.table.intern(Type::TypeParameter { param, nullable });
        return is_subtype(x0, t1_id, env) || is_subtype(bound, t1_id, env);
    }

    // 5. Right Object: if T1 is Object then:
    if is_non_nullable_object(t1_id, &t1, env) {
        return check_right_object(t0_id, &t0, t1_id, env);
    }

    // 6. Left Null: if T0 is Null then:
    if matches!(t0, Type::Null) {
        return check_left_null(&t1, env);
    }

    // 7. Left FutureOr: if T0 is FutureOr<S0> then Future<S0> <: T1 and S0 <: T1
    if let Type::FutureOr {
        arg: s0,
        nullable: false,
    } = t0
    {
        if let Some(future_class) = env.core.future_class {
            let future_s0 = env.table.intern(Type::Interface {
                class: future_class,
                args: Box::new([s0]),
                nullable: false,
            });
            return is_subtype(future_s0, t1_id, env) && is_subtype(s0, t1_id, env);
        } else {
            return is_subtype(s0, t1_id, env);
        }
    }

    // 8. Left Nullable: if T0 is S0? then S0 <: T1 and Null <: T1
    if t0.is_declared_nullable() {
        let s0 = strip_nullability(t0_id, &t0, env.table);
        return is_subtype(s0, t1_id, env) && is_subtype(env.core.null, t1_id, env);
    }

    // 9. Type Variable Reflexivity 1 & 2: if T0 is X0 and T1 is X0
    if let (Type::TypeParameter { param: p0, .. }, Type::TypeParameter { param: p1, .. }) =
        (&t0, &t1)
        && p0 == p1
    {
        return true;
    }

    // 10. Right FutureOr: if T1 is FutureOr<S1> then:
    if let Type::FutureOr {
        arg: s1,
        nullable: false,
    } = t1
    {
        // either T0 <: Future<S1>
        if let Some(future_class) = env.core.future_class {
            let future_s1 = env.table.intern(Type::Interface {
                class: future_class,
                args: Box::new([s1]),
                nullable: false,
            });
            if is_subtype(t0_id, future_s1, env) {
                return true;
            }
        }
        // or T0 <: S1
        if is_subtype(t0_id, s1, env) {
            return true;
        }
        // or T0 is X0 and X0 has bound S0 and S0 <: T1
        if let Type::TypeParameter { param, .. } = t0 {
            let bound = env.table.param(param).bound;
            if is_subtype(bound, t1_id, env) {
                return true;
            }
        }
        return false;
    }

    // 11. Right Nullable: if T1 is S1? then:
    if t1.is_declared_nullable() {
        let s1 = strip_nullability(t1_id, &t1, env.table);
        // either T0 <: S1
        if is_subtype(t0_id, s1, env) {
            return true;
        }
        // or T0 <: Null
        if is_subtype(t0_id, env.core.null, env) {
            return true;
        }
        // or T0 is X0 and X0 has bound S0 and S0 <: T1
        if let Type::TypeParameter { param, .. } = t0 {
            let bound = env.table.param(param).bound;
            if is_subtype(bound, t1_id, env) {
                return true;
            }
        }
        return false;
    }

    // 12. Left Type Variable Bound: T0 is X0 with bound B0 and B0 <: T1
    if let Type::TypeParameter { param, .. } = t0 {
        let bound = env.table.param(param).bound;
        return is_subtype(bound, t1_id, env);
    }

    // 13. Function Type / Function: T0 is a function type and T1 is Function
    if matches!(t0, Type::Function { .. })
        && is_interface_class(t1_id, &t1, env.core.function_class)
    {
        return true;
    }

    // 14. Record Type / Record: T0 is a record type and T1 is Record
    if matches!(t0, Type::Record { .. }) && is_interface_class(t1_id, &t1, env.core.record_class) {
        return true;
    }

    // 15. Interface Compositionality and Super-Interface
    if let (
        Type::Interface {
            class: c0,
            args: args0,
            nullable: false,
        },
        Type::Interface {
            class: c1,
            args: args1,
            nullable: false,
        },
    ) = (&t0, &t1)
    {
        if c0 == c1 {
            if args0.len() == args1.len() {
                return interface_arguments(*c0, args0, args1, env);
            }
        } else if let Some(super_t) = env.hierarchy.supertype_of(t0_id, *c1, env.table, env.core) {
            return is_subtype(super_t, t1_id, env);
        }
    }

    // 16. Extension Types (Dart 3.3+)
    if let Type::ExtensionType {
        decl: e0,
        args: args0,
        nullable: false,
    } = &t0
    {
        if let Type::ExtensionType {
            decl: e1,
            args: args1,
            nullable: false,
        } = &t1
            && e0 == e1
            && args0.len() == args1.len()
        {
            return interface_arguments(*e0, args0, args1, env);
        }
        // Subinterfaces declared in the extension type's implements (classes
        // or other extension types, like `JSObject implements JSAny`).
        if let Type::Interface { class: c1, .. } | Type::ExtensionType { decl: c1, .. } = &t1
            && let Some(super_t) = env.hierarchy.supertype_of(t0_id, *c1, env.table, env.core)
            && super_t != t0_id
        {
            return is_subtype(super_t, t1_id, env);
        }
    }

    // 17. Positional & Named Function Types
    if let (
        Type::Function {
            type_params: tp0,
            ret: ret0,
            positional: pos0,
            optional: opt0,
            named: named0,
            nullable: false,
        },
        Type::Function {
            type_params: tp1,
            ret: ret1,
            positional: pos1,
            optional: opt1,
            named: named1,
            nullable: false,
        },
    ) = (&t0, &t1)
    {
        // If both have type parameters, the counts must match
        if tp0.len() != tp1.len() {
            return false;
        }
        // Generic functions: renames the parameters of T1 to those of T0
        // (the specification's fresh Z, "Subtype Rules" 17) and requires
        // mutually subtype bounds.
        if !tp0.is_empty() && tp0 != tp1 {
            let mut m = std::collections::HashMap::new();
            for (&y, &x) in tp1.iter().zip(tp0.iter()) {
                let tx = env.table.intern(Type::TypeParameter {
                    param: x,
                    nullable: false,
                });
                m.insert(y, tx);
            }
            for (&y, &x) in tp1.iter().zip(tp0.iter()) {
                let b1 = env.table.param(y).bound;
                let b1 = crate::ops::substitute(b1, &m, env.table);
                let b0 = env.table.param(x).bound;
                if !(is_subtype(b0, b1, env) && is_subtype(b1, b0, env)) {
                    return false;
                }
            }
            let (ret1, pos1, opt1, named1) = (*ret1, pos1.clone(), opt1.clone(), named1.clone());
            let sub = |t: TypeId, env: &mut SubtypeEnv| crate::ops::substitute(t, &m, env.table);
            let ret = sub(ret1, env);
            let positional: Box<[TypeId]> = pos1.iter().map(|&t| sub(t, env)).collect();
            let optional: Box<[TypeId]> = opt1.iter().map(|&t| sub(t, env)).collect();
            let named: Box<[_]> = named1
                .iter()
                .map(|&(n, t, r)| (n, sub(t, env), r))
                .collect();
            let t1r = env.table.intern(Type::Function {
                type_params: tp0.clone(),
                ret,
                positional,
                optional,
                named,
                nullable: false,
            });
            return is_subtype(t0_id, t1r, env);
        }

        // Functions with optional positional parameters
        if !opt0.is_empty() || !opt1.is_empty() || (named0.is_empty() && named1.is_empty()) {
            if !named0.is_empty() || !named1.is_empty() {
                return false;
            }
            let n = pos0.len();
            let p = pos1.len();
            let m = n + opt0.len();
            let q = p + opt1.len();

            // p >= n and m >= q
            if !(p >= n && m >= q) {
                return false;
            }

            // Parameters are contravariant: S_i <: V_i
            let get_param0 =
                |idx: usize| -> TypeId { if idx < n { pos0[idx] } else { opt0[idx - n] } };
            let get_param1 =
                |idx: usize| -> TypeId { if idx < p { pos1[idx] } else { opt1[idx - p] } };

            for i in 0..q {
                let v_i = get_param0(i);
                let s_i = get_param1(i);
                if !is_subtype(s_i, v_i, env) {
                    return false;
                }
            }

            // The return is covariant: U0 <: U1
            return is_subtype(*ret0, *ret1, env);
        }

        // Functions with named parameters
        if pos0.len() != pos1.len() {
            return false;
        }
        for (&p0, &p1) in pos0.iter().zip(pos1.iter()) {
            if !is_subtype(p1, p0, env) {
                return false;
            }
        }

        // All named parameters of T1 must be present in T0 (T1 subset of T0)
        for &(sym1, ty1, req1) in named1.iter() {
            if let Some(&(_, ty0, req0)) = named0.iter().find(|(s, _, _)| *s == sym1) {
                // Contravariant named parameters
                if !is_subtype(ty1, ty0, env) {
                    return false;
                }
                // If it was required in T0, it must be required in T1
                if req0 && !req1 {
                    return false;
                }
            } else {
                return false;
            }
        }

        // If some parameter in T0 is required, it must exist in T1 as required
        for &(sym0, _, req0) in named0.iter() {
            if req0 {
                let found_req1 = named1.iter().any(|(s, _, r)| *s == sym0 && *r);
                if !found_req1 {
                    return false;
                }
            }
        }

        // Covariant return
        return is_subtype(*ret0, *ret1, env);
    }

    // 18. Record Types
    if let (
        Type::Record {
            positional: pos0,
            named: named0,
            nullable: false,
        },
        Type::Record {
            positional: pos1,
            named: named1,
            nullable: false,
        },
    ) = (&t0, &t1)
    {
        if pos0.len() != pos1.len() || named0.len() != named1.len() {
            return false;
        }

        // Field-by-field covariance
        for (&p0, &p1) in pos0.iter().zip(pos1.iter()) {
            if !is_subtype(p0, p1, env) {
                return false;
            }
        }

        for (&(sym0, ty0), &(sym1, ty1)) in named0.iter().zip(named1.iter()) {
            if sym0 != sym1 || !is_subtype(ty0, ty1, env) {
                return false;
            }
        }

        return true;
    }

    false
}

fn is_non_nullable_object(ty_id: TypeId, ty: &Type, env: &SubtypeEnv) -> bool {
    if ty_id == env.core.object {
        return true;
    }
    if let Type::Interface {
        class,
        nullable: false,
        ..
    } = ty
        && let Some(obj_class) = env.core.object_class
    {
        return *class == obj_class;
    }
    false
}

fn is_interface_class(
    _ty_id: TypeId,
    ty: &Type,
    target_class: Option<dartforge_elements::model::ClassId>,
) -> bool {
    let target = match target_class {
        Some(t) => t,
        None => return false,
    };
    if let Type::Interface {
        class,
        nullable: false,
        ..
    } = ty
    {
        *class == target
    } else {
        false
    }
}

fn check_right_object(_t0_id: TypeId, t0: &Type, t1_id: TypeId, env: &mut SubtypeEnv) -> bool {
    // - if T0 is an unpromoted type variable with bound B then T0 <: T1 iff B <: Object
    if let Type::TypeParameter {
        param,
        nullable: false,
    } = t0
    {
        let bound = env.table.param(*param).bound;
        return is_subtype(bound, t1_id, env);
    }
    // - if T0 is FutureOr<S> then S <: Object
    if let Type::FutureOr {
        arg: s,
        nullable: false,
    } = t0
    {
        return is_subtype(*s, t1_id, env);
    }
    // - if T0 is Null, dynamic, void, or S? for any S, then the subtyping does not hold
    if matches!(t0, Type::Null | Type::Dynamic | Type::Void) || t0.is_declared_nullable() {
        return false;
    }
    // - an extension type without a superinterface leading to a class is only
    //   a subtype of `Object?`.
    if let Type::ExtensionType { decl, .. } = t0
        && env.hierarchy.extensions_without_object.contains(decl)
    {
        return false;
    }
    // - Otherwise T0 <: T1 is true
    true
}

fn check_left_null(t1: &Type, env: &mut SubtypeEnv) -> bool {
    // - if T1 is a type variable (promoted or not) the query is false
    if matches!(
        t1,
        Type::TypeParameter {
            nullable: false,
            ..
        } | Type::Intersection { .. }
    ) {
        return false;
    }
    // - if T1 is Null, S? for some S, then the query is true. Comes before
    //   FutureOr: `Null <: FutureOr<int>?` is true through the `?`, even with
    //   `Null <: int` false (`Completer<int>.complete(int?)` was an error).
    if matches!(t1, Type::Null) || t1.is_declared_nullable() {
        return true;
    }
    // - if T1 is FutureOr<S> for some S, then the query is true iff Null <: S
    if let Type::FutureOr { arg: s, .. } = t1 {
        return is_subtype(env.core.null, *s, env);
    }
    // - Otherwise, the query is false
    false
}

fn strip_nullability(ty_id: TypeId, ty: &Type, table: &mut TypeTable) -> TypeId {
    match ty {
        Type::Interface { class, args, .. } => table.intern(Type::Interface {
            class: *class,
            args: args.clone(),
            nullable: false,
        }),
        Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } => table.intern(Type::Function {
            type_params: type_params.clone(),
            ret: *ret,
            positional: positional.clone(),
            optional: optional.clone(),
            named: named.clone(),
            nullable: false,
        }),
        Type::Record {
            positional, named, ..
        } => table.intern(Type::Record {
            positional: positional.clone(),
            named: named.clone(),
            nullable: false,
        }),
        Type::TypeParameter { param, .. } => table.intern(Type::TypeParameter {
            param: *param,
            nullable: false,
        }),
        Type::FutureOr { arg, .. } => table.intern(Type::FutureOr {
            arg: *arg,
            nullable: false,
        }),
        Type::ExtensionType { decl, args, .. } => table.intern(Type::ExtensionType {
            decl: *decl,
            args: args.clone(),
            nullable: false,
        }),
        _ => ty_id,
    }
}

/// `_interfaceArguments` (`analyzer/lib/src/dart/element/subtype.dart`): the
/// arguments of `C<S…>` against `C<T…>` by the declared variance of each
/// parameter (`in`, `out`, `inout`; without a modifier, covariant).
fn interface_arguments(
    c: dartforge_elements::model::ClassId,
    args0: &[TypeId],
    args1: &[TypeId],
    env: &mut SubtypeEnv,
) -> bool {
    let params: Vec<crate::table::TypeParamId> = env
        .hierarchy
        .get(c)
        .map(|d| d.type_params.to_vec())
        .unwrap_or_default();
    for (i, (&a0, &a1)) in args0.iter().zip(args1.iter()).enumerate() {
        let variance = params
            .get(i)
            .map(|&p| env.table.param(p).variance)
            .unwrap_or_default();
        let ok = match variance {
            crate::table::Variance::Contravariant => is_subtype(a1, a0, env),
            crate::table::Variance::Invariant => is_subtype(a0, a1, env) && is_subtype(a1, a0, env),
            crate::table::Variance::Covariant | crate::table::Variance::Unspecified => {
                is_subtype(a0, a1, env)
            }
        };
        if !ok {
            return false;
        }
    }
    true
}
