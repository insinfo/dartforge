//! Typed call and the entry that only checks what the static caller does not
//! guarantee (N17, docs/NATIVO-PLANO.md §9).
//!
//! **The Dart rule.** In a call whose receiver has a known static type,
//! the analyzer has already guaranteed that each argument is a subtype of the type
//! of the parameter in the interface — except for *covariant* parameters: those
//! declared `covariant` (or that inherit the keyword from an overridden member)
//! and those that mention a type parameter of the class (the covariance of
//! generic classes: `List<Object?> l = <int>[]; l.add('x')` passes
//! analysis and throws `TypeError` at run time). That is why the VM compiles two
//! entries per method: the *checked entry*, for the dynamic forwarders
//! (`dyn:m`), which checks everything, and the *unchecked entry*, for typed
//! calls, which only checks the covariant ones. A `dynamic` argument in a
//! typed call gets from the CFE an implicit cast around it (`as T`, with
//! the `T` of the invocation), evaluated right after the argument itself.
//!
//! **Here.** The call by selector of a member of the source SDK with a
//! typed receiver uses the selector `t` + the usual one (`tc:m`, `ts:x`); the
//! class table binds it to the `$tc`/`$ts` entry of the method when it
//! exists — only when the `$c` checks some parameter that the typed one waives
//! ([`needs_typed_entry`]) — and the runtime (`dartforge_selector`) falls back to the
//! selector without the `t` when the class does not have the typed one (methods with nothing to
//! waive, `noSuchMethod` forwarders, program classes). The
//! typed entry does not check the arity either (`dartforge_args_match`): a
//! valid override accepts the arguments of the interface.
//!
//! The implicit cast of `dynamic` arguments (and the rule for when the call
//! can be typed) is that of [`FnBuilder::evaluate_args`] with the types
//! armed by `FnBuilder::arm_arg_types`: the type of the parameter in the
//! invocation, without free type variables. Only a call whose arguments
//! all have a guaranteed type (`checked_args`) uses the typed selector; the
//! other goes back to the one that checks everything.

use super::fn_builder::FnBuilder;
use super::members::Evaluated;
use crate::context::Context;
use crate::hir::*;
use dartforge_elements::model::{ClassId, FunctionRef};
use dartforge_frontend::ast::MemberKind;
use dartforge_frontend::ast::{self, ParameterKind};
use dartforge_intern::SymbolId;
use dartforge_types::TypeId;
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::table::{Type as T, TypeParamId, TypeParamOwner};
use std::collections::HashMap;

/// The types of the parameters of an invocation, already with the type arguments
/// of the receiver or of the creation substituted: positionals in order and named ones
/// by their external name.
#[derive(Clone, Debug, Default)]
pub struct InvocationTypes {
    positionals: Vec<ParameterType>,
    named: Vec<(SymbolId, ParameterType)>,
}

/// The type of a parameter in the invocation and, when it mentions type
/// parameters of the created class, the substitution that closes it.
#[derive(Clone, Debug)]
struct ParameterType {
    ty: TypeId,
    subst: Option<HashMap<TypeParamId, TypeId>>,
    /// The type is written in the caller's scope (it comes from the static
    /// type of the called expression, seen through the receiver): its free
    /// type variables are the caller's, so the cast reads them at run time.
    in_scope: bool,
}

impl InvocationTypes {
    fn of_argument(&self, name: Option<SymbolId>, i_pos: usize) -> Option<&ParameterType> {
        match name {
            Some(n) => self.named.iter().find(|(m, _)| *m == n).map(|(_, t)| t),
            None => self.positionals.get(i_pos),
        }
    }
}

/// `t` does not mention a type parameter (neither of the class, nor of the function, nor the
/// bound ones of a generic function type): the recipe is constant and the cast
/// can be done at the call site.
fn closed(ctx: &Context, t: TypeId, subst: Option<&HashMap<TypeParamId, TypeId>>) -> bool {
    closed_until(ctx, t, subst, 8)
}

fn closed_until(
    ctx: &Context,
    t: TypeId,
    subst: Option<&HashMap<TypeParamId, TypeId>>,
    prof: u32,
) -> bool {
    let closed = |ctx: &Context, t: TypeId, subst: Option<&HashMap<TypeParamId, TypeId>>| {
        closed_until(ctx, t, subst, prof)
    };
    match ctx.table.get(t) {
        // The substitution may lead to another parameter (that of the supertype to that of the class
        // of the receiver), replaced by the same map.
        T::TypeParameter { param, .. } | T::Intersection { param, .. } => {
            prof > 0
                && subst
                    .and_then(|s| s.get(param))
                    .is_some_and(|&x| closed_until(ctx, x, subst, prof - 1))
        }
        T::Interface { args, .. } | T::ExtensionType { args, .. } => {
            args.iter().all(|a| closed(ctx, *a, subst))
        }
        T::FutureOr { arg, .. } => closed(ctx, *arg, subst),
        T::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            type_params.is_empty()
                && closed(ctx, *ret, subst)
                && positional
                    .iter()
                    .chain(optional.iter())
                    .all(|p| closed(ctx, *p, subst))
                && named.iter().all(|(_, p, _)| closed(ctx, *p, subst))
        }
        T::Record {
            positional, named, ..
        } => {
            positional.iter().all(|p| closed(ctx, *p, subst))
                && named.iter().all(|(_, p)| closed(ctx, *p, subst))
        }
        T::Dynamic | T::Void | T::Never | T::Null => true,
    }
}

/// The top (`dynamic`, `void`, `Object?`): nothing to check.
fn top(ctx: &Context, t: TypeId) -> bool {
    is_top(ctx, t)
}

/// `t` is a top type (`dynamic`, `Object?`, `void`): no check accepts less.
pub(crate) fn is_top(ctx: &Context, t: TypeId) -> bool {
    t == ctx.core.dynamic_ || t == ctx.core.object_nullable || matches!(ctx.table.get(t), T::Void)
}

/// The parameters of `fid` written `covariant` (by index in the declaration),
/// including the implicit setter of a `covariant` field.
fn declared_covariant(ctx: &Context, fid: usize) -> Vec<(usize, Option<SymbolId>)> {
    let f = &ctx.program.functions[fid];
    let mut exit = Vec::new();
    match f.node {
        FunctionRef::Function { unit, function } => {
            let af = ctx.program.unit(unit).ast.function(function);
            for (i, p) in af.parameters.as_deref().unwrap_or(&[]).iter().enumerate() {
                if p.covariant {
                    let name = (p.kind == ParameterKind::Named)
                        .then(|| p.external_name().map(|n| n.sym))
                        .flatten();
                    exit.push((i, name));
                }
            }
        }
        FunctionRef::None => {
            if let Some(v) = f.variable
                && let dartforge_elements::model::VariableRef::Field { unit, member, .. } =
                    ctx.program.variables[v.0 as usize].node
                && let MemberKind::Field(vl) = &ctx.program.unit(unit).ast.member(member).kind
                && vl.covariant
            {
                exit.push((0, None));
            }
        }
        FunctionRef::Constructor { .. } => {}
    }
    exit
}

/// `t` mentions a type parameter of class `c` in a covariant (or
/// invariant) position: what makes the parameter of type `t` *generic
/// covariant* (the kernel's `isGenericCovariantImpl`). `positive` is the
/// current polarity: the parameter of a function type inverts it.
fn mentions_covariant(ctx: &Context, t: TypeId, c: ClassId, positive: bool) -> bool {
    mentions_class_param(ctx, t, c, positive, false)
}

/// [`mentions_covariant`], and the parameter it mentions is covariant by
/// class: an `in` or `inout` parameter of the `variance` experiment is sound
/// where the variance check lets it be, so it makes no parameter covariant
/// (the CFE's `isCovariantByClass` stays false, and the tear-off keeps the
/// declared type). The dynamic entry still checks it.
fn mentions_covariant_by_class(ctx: &Context, t: TypeId, c: ClassId) -> bool {
    mentions_class_param(ctx, t, c, true, true)
}

fn mentions_class_param(
    ctx: &Context,
    t: TypeId,
    c: ClassId,
    positive: bool,
    by_class: bool,
) -> bool {
    let rec = |t: TypeId, positive: bool| mentions_class_param(ctx, t, c, positive, by_class);
    match ctx.table.get(t) {
        T::TypeParameter { param, .. } | T::Intersection { param, .. } => {
            let data = ctx.table.param(*param);
            positive
                && matches!(data.owner, TypeParamOwner::Class(d) if d == c)
                && !(by_class
                    && matches!(
                        data.variance,
                        dartforge_types::table::Variance::Contravariant
                            | dartforge_types::table::Variance::Invariant
                    ))
        }
        T::Interface { args, .. } | T::ExtensionType { args, .. } => {
            args.iter().any(|a| rec(*a, positive))
        }
        T::FutureOr { arg, .. } => rec(*arg, positive),
        T::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            // A bound of the function's own type parameters is an invariant
            // position (`void Function<S extends T>(S)`).
            type_params.iter().any(|&p| {
                let bound = ctx.table.param(p).bound;
                rec(bound, true) || rec(bound, false)
            }) || rec(*ret, positive)
                || positional
                    .iter()
                    .chain(optional.iter())
                    .any(|p| rec(*p, !positive))
                || named.iter().any(|(_, p, _)| rec(*p, !positive))
        }
        T::Record {
            positional, named, ..
        } => {
            positional.iter().any(|p| rec(*p, positive))
                || named.iter().any(|(_, p)| rec(*p, positive))
        }
        T::Dynamic | T::Void | T::Never | T::Null => false,
    }
}

/// The parameter of `g` that corresponds to the `i`-th one of `fid` (same position
/// among the positionals, or same name among the named ones).
fn corresponding(ctx: &Context, fid: usize, i: usize, g: usize) -> Option<usize> {
    let p = ctx.outline.functions.get(fid)?.parameters.get(i)?;
    let gp = &ctx.outline.functions.get(g)?.parameters;
    if p.kind == ParameterKind::Named {
        gp.iter()
            .position(|q| q.kind == ParameterKind::Named && q.external_name == p.external_name)
    } else {
        (gp.get(i)?.kind != ParameterKind::Named).then_some(i)
    }
}

/// The `j`-th parameter of `g` is covariant in `g` itself: written
/// `covariant`, or generic covariant of the class of `g`.
fn covariant_in(ctx: &Context, g: usize, j: usize) -> bool {
    let Some(q) = ctx
        .outline
        .functions
        .get(g)
        .and_then(|o| o.parameters.get(j))
    else {
        return false;
    };
    let name = (q.kind == ParameterKind::Named)
        .then_some(q.external_name)
        .flatten();
    let written = declared_covariant(ctx, g).iter().any(|(k, n)| match name {
        Some(x) => *n == Some(x),
        None => n.is_none() && *k == j,
    });
    written
        || ctx.program.functions[g]
            .class
            .is_some_and(|c| mentions_covariant_by_class(ctx, q.ty, c))
}

/// Parameter `i` of `fid` is covariant: in the member itself, or because the
/// corresponding one of a same-named member of some supertype of the class is
/// (covariance is inherited through overriding: `ParameterElement.isCovariant`
/// and the `isGenericCovariantImpl` that the CFE propagates).
fn inherited_covariant(ctx: &Context, fid: usize, i: usize) -> bool {
    if covariant_in(ctx, fid, i) {
        return true;
    }
    let f = &ctx.program.functions[fid];
    let Some(c) = f.class else { return false };
    covariant_through(ctx, c, fid, i)
}

/// A same-named member of some supertype of class `c` makes parameter `i` of
/// `fid` covariant.
fn covariant_through(ctx: &Context, c: ClassId, fid: usize, i: usize) -> bool {
    let f = &ctx.program.functions[fid];
    let Some(data) = ctx.outline.hierarchy.get(c) else {
        return false;
    };
    let name = ctx.symbol_name(f.name);
    let key = if f.kind == dartforge_elements::model::FunctionKind::Setter && !name.ends_with("_=")
    {
        ctx.interner.lookup(&format!("{name}_="))
    } else {
        Some(f.name)
    };
    let Some(key) = key else { return false };
    // `c` itself counts with a declaration of its own other than `fid` (an
    // abstract redeclaration over an inherited implementation).
    data.supertypes.keys().chain(std::iter::once(&c)).any(|&s| {
        ctx.program.classes[s.0 as usize]
            .instance_members
            .get(&key)
            .is_some_and(|g| {
                let g = g.0 as usize;
                g != fid
                    && (s != c || ctx.program.functions[g].abstract_)
                    && corresponding(ctx, fid, i, g).is_some_and(|j| covariant_in(ctx, g, j))
            })
    })
}

/// Class `cid` inherits the implementation `fid` from another class while its
/// own interface makes some parameter of it covariant that `fid` does not
/// check (`class D extends C implements I<B>` with `C.f(B x)` and
/// `I<T>.f(T x)`): where the VM puts a forwarding stub in `cid` that checks the
/// arguments against the implementation's parameters (the CFE's
/// `isCovariantByClass`), a call that reaches `fid` for a `cid` receiver checks
/// them all, as its `$c` entry does.
pub fn covariance_stub(ctx: &Context, cid: ClassId, fid: usize) -> bool {
    let f = &ctx.program.functions[fid];
    if f.class == Some(cid)
        || f.static_
        || f.variable.is_some()
        || ctx
            .program
            .library(ctx.program.classes[cid.0 as usize].library)
            .is_sdk
        || !super::user_function(ctx, fid)
    {
        return false;
    }
    let n = ctx
        .outline
        .functions
        .get(fid)
        .map_or(0, |o| o.parameters.len());
    (0..n).any(|i| !inherited_covariant(ctx, fid, i) && covariant_through(ctx, cid, fid, i))
}

/// The `$c` entry checks parameter `ty` of `fid`
/// ([`FnBuilder::check_entry_arguments`]): a nominal type (class),
/// or a type that mentions a type parameter of the class in a covariant
/// position (`T`, `FutureOr<T>`, `T Function()`), a function, record or
/// `FutureOr` type, outside the top. The type parameters of the function
/// keep the usual conversion.
pub fn checked_at_entry(ctx: &Context, fid: usize, ty: TypeId) -> bool {
    let f = &ctx.program.functions[fid];
    let generic = f
        .class
        .is_some_and(|c| mentions_covariant(ctx, ty, c, true));
    // `Null` and `Never` are checked as a class is (`(takesNull as
    // dynamic)(3)` is a `TypeError`).
    // A function, record or `FutureOr` type is checked too: the VM's dynamic
    // entry checks every parameter (`mv.transform((_) => mv)` against
    // `MyView Function(Object)`). One that mentions the function's own type
    // parameters is checked with the call's type arguments
    // (`check_method_type_arguments`), not here.
    let structural = matches!(
        ctx.table.get(ty),
        T::Function { .. } | T::Record { .. } | T::FutureOr { .. }
    ) && !mentions_function_params(ctx, ty, 8);
    let nominal = matches!(ctx.table.get(ty), T::Interface { .. } | T::Null | T::Never);
    !top(ctx, ty) && (generic || nominal || structural)
}

/// `t` mentions a type parameter of a function (a generic method or
/// function, or an enclosing generic closure), outside the bound variables
/// of a generic function type of its own.
fn mentions_function_params(ctx: &Context, t: TypeId, depth: u32) -> bool {
    if depth == 0 {
        return true;
    }
    let m = |x: &TypeId| mentions_function_params(ctx, *x, depth - 1);
    match ctx.table.get(t) {
        T::TypeParameter { param, .. } | T::Intersection { param, .. } => {
            !matches!(ctx.table.param(*param).owner, TypeParamOwner::Class(_))
        }
        T::Interface { args, .. } | T::ExtensionType { args, .. } => args.iter().any(m),
        T::FutureOr { arg, .. } => m(arg),
        T::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            let own = |x: &TypeId| match ctx.table.get(*x) {
                T::TypeParameter { param, .. } if type_params.contains(param) => false,
                _ => m(x),
            };
            own(ret)
                || positional.iter().chain(optional.iter()).any(own)
                || named.iter().any(|(_, p, _)| own(p))
        }
        T::Record {
            positional, named, ..
        } => positional.iter().any(m) || named.iter().any(|(_, p)| m(p)),
        T::Dynamic | T::Void | T::Never | T::Null => false,
    }
}

/// The implementation of the instance method `fid` in each compiled concrete
/// subtype of its class, with the parameters that the subtype's own
/// interface makes covariant beyond those of the implementation (the VM's
/// forwarding stub): `(class id, implementation, extra covariant
/// parameters)`. The tear-off reifies the type of what the receiver runs, as
/// the VM tears off the implementation (or the stub) of the dynamic class.
pub fn tearoff_variants(ctx: &Context, fid: usize) -> Vec<(u32, usize, Vec<usize>)> {
    use dartforge_elements::model::FunctionKind;
    let f = &ctx.program.functions[fid];
    let Some(cdecl) = f.class else {
        return Vec::new();
    };
    if f.static_
        || f.variable.is_some()
        || f.kind != FunctionKind::Function
        || !super::user_function(ctx, fid)
        || ctx.program.library(f.library).is_sdk
    {
        return Vec::new();
    }
    let private = ctx.symbol_name(f.name).starts_with('_');
    let mut exit = Vec::new();
    for &kid in ctx.subtypes(cdecl).iter() {
        let class_ref = &ctx.program.classes[kid.0 as usize];
        if !ctx.compiled_library(class_ref.library)
            || class_ref.modifiers.abstract_
            || super::members::is_mixin(ctx, kid)
        {
            continue;
        }
        let Some(id) = ctx.class_id_of(kid) else {
            continue;
        };
        let implementation = super::members::linearization(ctx, kid)
            .into_iter()
            .find_map(|c| {
                let g = ctx.program.classes[c.0 as usize]
                    .instance_members
                    .get(&f.name)?
                    .0 as usize;
                let ok = !(private && ctx.program.functions[g].library != f.library)
                    && super::user_function(ctx, g)
                    && super::members::has_body(ctx, g);
                ok.then_some(g)
            });
        let Some(g) = implementation else { continue };
        if ctx.program.functions[g].kind != FunctionKind::Function {
            continue;
        }
        let n = ctx
            .outline
            .functions
            .get(g)
            .map_or(0, |o| o.parameters.len());
        let extra: Vec<usize> = (0..n)
            .filter(|&i| !inherited_covariant(ctx, g, i) && covariant_through(ctx, kid, g, i))
            .collect();
        exit.push((id, g, extra));
    }
    exit
}

/// Parameter `i` of `fid` needs a check even in a typed
/// call: it is covariant (see `inherited_covariant`).
pub fn covariant_parameter(ctx: &Context, fid: usize, i: usize) -> bool {
    inherited_covariant(ctx, fid, i)
}

/// Method `fid` gets the typed entry: its `$c` checks some
/// parameter that the typed call waives.
pub fn needs_typed_entry(ctx: &Context, fid: usize) -> bool {
    let Some(o) = ctx.outline.functions.get(fid) else {
        return false;
    };
    o.parameters
        .iter()
        .enumerate()
        .any(|(i, p)| checked_at_entry(ctx, fid, p.ty) && !covariant_parameter(ctx, fid, i))
}

/// The selector of the typed call corresponding to `selector` (`c:m` → `tc:m`).
pub fn typed_selector(selector: &str) -> String {
    format!("t{selector}")
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// Arms the types of the parameters of invocation `expr_id` (target `target`)
    /// for the [`FnBuilder::evaluate_args`] of arguments `args`: the static type
    /// of the target, if it is a function type (that of the member seen through the
    /// receiver, or that of the function), otherwise that of the resolved constructor.
    /// Returns what was armed, for the caller to restore.
    pub(super) fn arm_arg_types(
        &mut self,
        target: ast::ExprId,
        expr_id: ast::ExprId,
        arguments: &ast::Arguments,
    ) -> Option<(usize, InvocationTypes)> {
        let types = self.target_types(target, expr_id, arguments.span.start);
        let key = arguments.args.as_ptr() as usize;
        std::mem::replace(&mut self.arg_types, types.map(|t| (key, t)))
    }

    /// Arms the types of the parameters of constructor `fid` of a creation whose
    /// static type is `typ` (the type arguments of the class replace its
    /// parameters).
    pub(super) fn arm_constructor_types(
        &mut self,
        fid: usize,
        typ: Option<TypeId>,
        args: &[ast::Argument],
    ) -> Option<(usize, InvocationTypes)> {
        let types = self.function_types(fid, typ, None);
        let key = args.as_ptr() as usize;
        std::mem::replace(&mut self.arg_types, types.map(|t| (key, t)))
    }

    /// The type arguments inference gave the generic call whose argument list
    /// starts at `offset` (written or inferred), as the substitution of
    /// `params`; `None` when the call has none for exactly those parameters.
    fn instantiation_subst(
        &self,
        params: &[TypeParamId],
        offset: usize,
    ) -> Option<HashMap<TypeParamId, TypeId>> {
        let args = self.ctx.bodies.units[self.unit_id.0 as usize].instantiation(offset)?;
        (args.len() == params.len())
            .then(|| params.iter().copied().zip(args.iter().copied()).collect())
    }

    fn target_types(
        &self,
        target: ast::ExprId,
        expr_id: ast::ExprId,
        offset: usize,
    ) -> Option<InvocationTypes> {
        if let Some(t) = self.ctx.get_type(self.unit_id, target)
            && let T::Function {
                type_params,
                positional,
                optional,
                named,
                ..
            } = self.ctx.table.get(t)
        {
            // A generic function's parameters are seen through the call's
            // instantiation: `T context<T>(T x)` called as
            // `context<void Function()>(d)` casts `d` to `void Function()`.
            let subst = if type_params.is_empty() {
                None
            } else {
                Some(self.instantiation_subst(type_params, offset)?)
            };
            let without = |ty: &TypeId| ParameterType {
                ty: *ty,
                subst: subst.clone(),
                in_scope: true,
            };
            return Some(InvocationTypes {
                positionals: positional
                    .iter()
                    .chain(optional.iter())
                    .map(without)
                    .collect(),
                named: named.iter().map(|(n, ty, _)| (*n, without(ty))).collect(),
            });
        }
        let resolved = self
            .ctx
            .get_resolved(self.unit_id, expr_id)
            .or_else(|| self.ctx.get_resolved(self.unit_id, target))
            .cloned();
        let fid = match resolved {
            Some(Resolved::Constructor(f)) => f.0 as usize,
            Some(Resolved::Element(dartforge_elements::model::Element::Function(f))) => {
                f.0 as usize
            }
            Some(Resolved::Member {
                member: MemberRef::Function(f),
                ..
            }) => f.0 as usize,
            _ => return None,
        };
        let typ = self.ctx.get_type(self.unit_id, expr_id);
        self.function_types(fid, typ, Some(offset))
    }

    /// The types of the parameters of `fid`; in a constructor (or factory) of a
    /// generic class, with the type arguments of `created`.
    /// With the `offset` of the call's argument list, a generic function's own
    /// type parameters take the call's instantiation.
    fn function_types(
        &self,
        fid: usize,
        created: Option<TypeId>,
        offset: Option<usize>,
    ) -> Option<InvocationTypes> {
        let o = self.ctx.outline.functions.get(fid)?;
        let mut subst = None;
        if !o.type_params.is_empty() {
            subst = Some(self.instantiation_subst(&o.type_params, offset?)?);
        }
        let f = &self.ctx.program.functions[fid];
        if let Some(c) = f.class
            && matches!(f.node, FunctionRef::Constructor { .. })
            && let Some(data) = self.ctx.outline.classes.get(c.0 as usize)
            && !data.type_params.is_empty()
            && let Some(t) = created
            && let T::Interface { class, args, .. } = self.ctx.table.get(t)
            && *class == c
            && args.len() == data.type_params.len()
        {
            subst
                .get_or_insert_with(HashMap::new)
                .extend(data.type_params.iter().copied().zip(args.iter().copied()));
        } else if let Some(c) = f.class
            && matches!(f.node, FunctionRef::Constructor { .. })
            && let Some(data) = self.ctx.outline.classes.get(c.0 as usize)
            && !data.type_params.is_empty()
            && let Some(t) = created
            && let T::Interface { class, args, .. } = self.ctx.table.get(t)
            && let Some(created_data) = self.ctx.outline.classes.get(class.0 as usize)
            && created_data.type_params.len() == args.len()
            && let Some(&sup) = self
                .ctx
                .outline
                .hierarchy
                .get(*class)
                .and_then(|h| h.supertypes.get(&c))
            && let T::Interface { args: sup_args, .. } = self.ctx.table.get(sup)
            && sup_args.len() == data.type_params.len()
        {
            // The constructor of a superclass that a named mixin application
            // forwards to (`class C<T> = B<T> with M;`, `C<String>(…)`): its
            // parameters seen through the created class (`B.T` → `C.T` →
            // `String`, the map applied again).
            let map = subst.get_or_insert_with(HashMap::new);
            map.extend(
                data.type_params
                    .iter()
                    .copied()
                    .zip(sup_args.iter().copied()),
            );
            map.extend(
                created_data
                    .type_params
                    .iter()
                    .copied()
                    .zip(args.iter().copied()),
            );
        }
        let mut t = InvocationTypes::default();
        for p in o.parameters.iter() {
            let x = ParameterType {
                ty: p.ty,
                subst: subst.clone(),
                in_scope: false,
            };
            if p.kind == ParameterKind::Named {
                if let Some(n) = p.external_name {
                    t.named.push((n, x));
                }
            } else {
                t.positionals.push(x);
            }
        }
        Some(t)
    }

    /// After evaluating argument `value` (expression `expr`, name
    /// `name`, `i_pos`-th positional): if its static type is
    /// `dynamic`, the implicit cast to the type of the parameter in the armed
    /// invocation; and the checked mark when the type becomes guaranteed.
    pub(super) fn implicit_argument_cast(
        &mut self,
        types: Option<&InvocationTypes>,
        expr: ast::ExprId,
        name: Option<SymbolId>,
        i_pos: usize,
        value: &Operand,
    ) {
        let Some(static_ty) = self.ctx.get_type(self.unit_id, expr) else {
            return;
        };
        if static_ty != self.ctx.core.dynamic_ {
            self.mark_checked(value);
            return;
        }
        let Some(p) = types.and_then(|t| t.of_argument(name, i_pos)).cloned() else {
            return;
        };
        if top(self.ctx, p.ty) {
            self.mark_checked(value);
        } else if closed(self.ctx, p.ty, p.subst.as_ref()) {
            let r = self.substituted_type_recipe(p.ty, p.subst.as_ref());
            let t = self.recipe_rti(&r);
            self.cast_rti_in(value.clone(), t, super::rti::CastContext::Implicit);
            self.mark_checked(value);
        } else if p.in_scope {
            // `void test(Foo<T> f)` called as `test(d)` inside `C<T>`: the
            // CFE's cast to `Foo<T>` with this activation's `T`.
            // A variable out of reach is written `dynamic`: the check
            // only gets weaker, never wrong.
            let r = self.substituted_type_recipe(p.ty, p.subst.as_ref());
            let t = self.recipe_rti(&r);
            self.cast_rti_in(value.clone(), t, super::rti::CastContext::Implicit);
        }
    }

    /// The type of `value` is guaranteed by the static type (see `checked_args`).
    pub(super) fn mark_checked(&mut self, value: &Operand) {
        if let Operand::Val(id) = value {
            self.checked_args.insert(*id);
        }
    }

    /// `value`, the result of `expr`, has its type guaranteed by the static type
    /// when the expression is not `dynamic` (operands of operators and of
    /// indexing, which do not go through `evaluate_args`).
    pub(super) fn mark_if_typed(&mut self, expr: ast::ExprId, value: &Operand) {
        if self
            .ctx
            .get_type(self.unit_id, expr)
            .is_some_and(|t| t != self.ctx.core.dynamic_)
        {
            self.mark_checked(value);
        }
    }

    /// All arguments have a guaranteed type (constants or marked):
    /// the call may use the typed entry.
    pub(super) fn all_checked(&self, evaluated: &[Evaluated]) -> bool {
        // An unboxed scalar (`i64`, `double`, `bool`) already tells the type.
        evaluated.iter().all(|(_, v)| match v {
            Operand::Constant(_) => true,
            Operand::Val(id) => self.checked_args.contains(id) || self.operand_type(v) != Type::Ref,
        })
    }

    /// Before the direct call to the program member `target` (dispatch of
    /// `call_member`): each argument of a covariant parameter of `target`
    /// checked against the type declared on it — evaluated with the receiver
    /// `recv`, whose type arguments hold for those of the class —, with the
    /// VM message (" of 'name'"), before converting the argument to the
    /// representation of the parameter. It is the check the VM does at the entry
    /// of the method; here the call is direct, so it goes at the call
    /// site, per implementation.
    pub(super) fn check_target_covariants(
        &mut self,
        target: usize,
        recv: &Operand,
        evaluated: &[Evaluated],
    ) {
        self.check_target_parameters(target, recv, evaluated, true);
    }

    /// The value of a `dynamic` expression written through the setter (or the
    /// implicit setter of a field) `target` of `recv`: checked against the
    /// declared type of the parameter, as the CFE's implicit downcast.
    pub(super) fn check_setter_value(&mut self, target: usize, recv: &Operand, value: &Operand) {
        self.check_target_parameters(target, recv, &[(None, value.clone())], false);
    }

    /// See [`Self::check_target_covariants`]; with `only_covariant` false,
    /// every parameter whose type is not a top type.
    fn check_target_parameters(
        &mut self,
        target: usize,
        recv: &Operand,
        evaluated: &[Evaluated],
        only_covariant: bool,
    ) {
        if !super::user_function(self.ctx, target) {
            return;
        }
        let Some(o) = self.ctx.outline.functions.get(target) else {
            return;
        };
        if !o.type_params.is_empty() {
            return;
        }
        let params = o.parameters.clone();
        let mut positionals = evaluated
            .iter()
            .filter(|(n, _)| n.is_none())
            .map(|(_, v)| v.clone());
        for (i, p) in params.iter().enumerate() {
            let v = if p.kind == ParameterKind::Named {
                evaluated
                    .iter()
                    .find(|(n, _)| n.is_some() && *n == p.external_name)
                    .map(|(_, v)| v.clone())
            } else {
                positionals.next()
            };
            let Some(v) = v else { continue };
            if top(self.ctx, p.ty)
                || (only_covariant && !covariant_parameter(self.ctx, target, i))
                || self.is_terminated()
            {
                continue;
            }
            // An unboxed scalar in the representation of the parameter already belongs to it.
            let repr = self.repr(p.ty);
            if repr != Type::Ref && self.operand_type(&v) == repr {
                continue;
            }
            let r = self.coerce(recv.clone(), Type::Ref);
            let saved = (
                self.this_param.replace(r),
                std::mem::replace(
                    &mut self.enclosing_class,
                    self.ctx.program.functions[target].class,
                ),
                std::mem::replace(&mut self.class_by_tuple, false),
                self.type_tuple.take(),
            );
            let typ = self.type_rti(p.ty);
            (
                self.this_param,
                self.enclosing_class,
                self.class_by_tuple,
                self.type_tuple,
            ) = saved;
            let name = p
                .name
                .map(|n| self.ctx.symbol_name(n).to_string())
                .unwrap_or_default();
            let v = self.coerce(v, Type::Ref);
            self.cast_rti_in(v, typ, super::rti::CastContext::Parameter(name));
        }
    }

    /// The implicit downcast that the CFE inserts where a `dynamic` value (the
    /// static type of `e`) meets a context of type `target`: an assignment to a
    /// variable, a `return`, an initializer.
    pub(super) fn implicit_downcast(&mut self, e: ast::ExprId, value: &Operand, target: TypeId) {
        if self.dynamic_expression(e) {
            self.downcast_dynamic(value, target);
        }
    }

    /// The implicit downcast of `value`, whose static type is `dynamic`.
    pub(super) fn downcast_dynamic(&mut self, value: &Operand, target: TypeId) {
        if self.is_terminated() || top(self.ctx, target) {
            return;
        }
        let rti = self.type_rti(target);
        let v = self.coerce(value.clone(), Type::Ref);
        self.cast_rti_in(v, rti, super::rti::CastContext::Implicit);
    }

    /// The static type to check the value of `e` against when `e` reads a
    /// member (a field, a getter, a method's result or tear-off) whose
    /// declared type uses a type parameter of its class in a contravariant
    /// position, through a receiver other than `this`: the value may not have
    /// the static type (`C<Object> c = C<String>(); c.f` with `void
    /// Function(T) f`), and the CFE checks it.
    pub(super) fn contravariant_member_access(
        &self,
        ast: &ast::Ast,
        e: ast::ExprId,
    ) -> Option<TypeId> {
        let (receiver, access) = match &ast.expr(e).kind {
            ast::ExprKind::Property { target, .. } => (*target, e),
            ast::ExprKind::Call { target, .. } => match &ast.expr(*target).kind {
                ast::ExprKind::Property { target: r, .. } => (*r, *target),
                _ => return None,
            },
            _ => return None,
        };
        if matches!(
            ast.expr(receiver).kind,
            ast::ExprKind::This | ast::ExprKind::Super
        ) {
            return None;
        }
        let member = [access, e].into_iter().find_map(|x| {
            match self.ctx.get_resolved(self.unit_id, x)? {
                Resolved::Member {
                    member,
                    via_super: false,
                    ..
                } => Some(*member),
                _ => None,
            }
        })?;
        let (class, ty) = match member {
            MemberRef::Variable(v) => {
                if access != e {
                    return None;
                }
                let var = &self.ctx.program.variables[v.0 as usize];
                (var.class?, super::members::variable_type(self.ctx, v))
            }
            MemberRef::Function(f) => {
                let func = &self.ctx.program.functions[f.0 as usize];
                if func.static_ {
                    return None;
                }
                let o = self.ctx.outline.functions.get(f.0 as usize)?;
                // A getter's value, a method's result, or the return type
                // in a method's tear-off. The call of a getter's value checks
                // the value (`check_contravariant_value`), not the result.
                if access != e && func.kind != dartforge_elements::model::FunctionKind::Function {
                    return None;
                }
                let ty = match func.kind {
                    dartforge_elements::model::FunctionKind::Getter
                    | dartforge_elements::model::FunctionKind::ImplicitAccessor
                    | dartforge_elements::model::FunctionKind::Function => o.return_type,
                    _ => return None,
                };
                // The tear-off of a generic method whose type parameter bound
                // uses a type parameter of the class (`f<U extends T>`): the
                // bound is invariant, so the reified type is checked too.
                let bounds = access == e
                    && func.kind == dartforge_elements::model::FunctionKind::Function
                    && func.class.is_some_and(|c| {
                        o.type_params.iter().any(|&p| {
                            let b = self.ctx.table.param(p).bound;
                            mentions_covariant(self.ctx, b, c, true)
                                || mentions_covariant(self.ctx, b, c, false)
                        })
                    });
                if bounds {
                    let t = self.ctx.get_type(self.unit_id, e)?;
                    return (!top(self.ctx, t)).then_some(t);
                }
                (func.class?, ty)
            }
        };
        if !mentions_covariant(self.ctx, ty, class, false) {
            return None;
        }
        let t = self.ctx.get_type(self.unit_id, e)?;
        (!top(self.ctx, t)).then_some(t)
    }

    /// The type arguments of a call to the generic method `fid` through the
    /// receiver `recv` (the tuple `arm_tuple` prepared), when a bound of its
    /// type parameters uses a type parameter of the class (`foo<E extends
    /// T>()`): checked against the bounds with the receiver's type arguments,
    /// as the VM's method entry does — the static type of the receiver may be
    /// a supertype (`C<Object?>` holding a `C<num>`).
    pub(super) fn check_covariant_bounds(&mut self, fid: usize, recv: &Operand) {
        let Some(class) = self.ctx.program.functions[fid].class else {
            return;
        };
        let Some(o) = self.ctx.outline.functions.get(fid) else {
            return;
        };
        let params: Vec<TypeParamId> = o.type_params.to_vec();
        let covariant = params.iter().any(|&p| {
            let bound = self.ctx.table.param(p).bound;
            mentions_covariant(self.ctx, bound, class, true)
                || mentions_covariant(self.ctx, bound, class, false)
        });
        let Some(tuple) = self.armed_tuple.clone() else {
            return;
        };
        if !covariant || self.is_terminated() {
            return;
        }
        let recv = self.coerce(recv.clone(), Type::Ref);
        let saved = std::mem::replace(&mut self.class_by_tuple, false);
        self.with_member_type_context(fid, Some(recv), Some(tuple), |b| {
            b.check_type_argument_bounds(&params)
        });
        self.class_by_tuple = saved;
    }

    /// The covariance check of [`Self::contravariant_member_access`] on the
    /// value `v` that `e` read.
    pub(super) fn check_contravariant_value(
        &mut self,
        ast: &ast::Ast,
        e: ast::ExprId,
        v: &Operand,
    ) {
        if let Some(t) = self.contravariant_member_access(ast, e)
            && !self.is_terminated()
        {
            // A tear-off that inference instantiates (`void Function(A)
            // Function(int) g = c.f;`): the check is of the generic type seen
            // through the receiver, before the instantiation.
            let rti = match self.uninstantiated_tearoff_recipe(ast, e) {
                Some(r) => self.recipe_rti(&r),
                None => self.type_rti(t),
            };
            let r = self.coerce(v.clone(), Type::Ref);
            self.cast_rti_in(r, rti, super::rti::CastContext::Implicit);
        }
    }

    /// The type of the generic method tear-off `e` (`o.m`) as the static type
    /// of `o` sees it, when inference instantiates it implicitly.
    fn uninstantiated_tearoff_recipe(
        &self,
        ast: &ast::Ast,
        e: ast::ExprId,
    ) -> Option<super::rti::Recipe> {
        self.ctx.bodies.units[self.unit_id.0 as usize].tearoff_instantiation(e)?;
        let ast::ExprKind::Property { target, .. } = &ast.expr(e).kind else {
            return None;
        };
        let Some(Resolved::Member {
            member: MemberRef::Function(f),
            ..
        }) = self.ctx.get_resolved(self.unit_id, e)
        else {
            return None;
        };
        let fid = f.0 as usize;
        let class = self.ctx.program.functions[fid].class?;
        let sig = self.ctx.outline.functions.get(fid)?.signature;
        let params = self
            .ctx
            .outline
            .classes
            .get(class.0 as usize)?
            .type_params
            .clone();
        let recv = self.ctx.get_type(self.unit_id, *target)?;
        let T::Interface {
            class: rc, args, ..
        } = self.ctx.table.get(recv)
        else {
            return None;
        };
        let args: Vec<TypeId> = if *rc == class {
            args.to_vec()
        } else {
            let sup = *self
                .ctx
                .outline
                .hierarchy
                .get(*rc)?
                .supertypes
                .get(&class)?;
            let T::Interface { args: sargs, .. } = self.ctx.table.get(sup) else {
                return None;
            };
            let rparams = self
                .ctx
                .outline
                .classes
                .get(rc.0 as usize)?
                .type_params
                .clone();
            if rparams.len() != args.len() || sargs.len() != params.len() {
                return None;
            }
            // The map is applied again by `write_type` (`C.T` → `R.U` → arg).
            let mut subst: HashMap<TypeParamId, TypeId> =
                params.iter().copied().zip(sargs.iter().copied()).collect();
            subst.extend(rparams.iter().copied().zip(args.iter().copied()));
            return Some(self.substituted_type_recipe(sig, Some(&subst)));
        };
        if args.len() != params.len() {
            return None;
        }
        let subst: HashMap<TypeParamId, TypeId> = params.iter().copied().zip(args).collect();
        Some(self.substituted_type_recipe(sig, Some(&subst)))
    }

    /// The static type of `e` is `dynamic`.
    pub(super) fn dynamic_expression(&self, e: ast::ExprId) -> bool {
        self.ctx.get_type(self.unit_id, e) == Some(self.ctx.core.dynamic_)
    }

    /// The value of `return e`, against the declared return type (the future
    /// value type of an `async` body).
    pub(super) fn return_downcast(&mut self, e: ast::ExprId, value: &Operand) {
        let Some(t) = self.return_context else {
            return;
        };
        let in_async = self
            .async_state
            .as_ref()
            .is_some_and(|s| s.ty == super::async_sm::BodyType::Async);
        if !in_async {
            self.implicit_downcast(e, value, t);
            return;
        }
        // In an `async` body the value of a `dynamic` `e` may be a future that
        // `_asyncReturn` awaits: the CFE checks it against `FutureOr<T>`
        // (`return fvi as dynamic` in a `Future<int>` function).
        if self.is_terminated() || top(self.ctx, t) || !self.dynamic_expression(e) {
            return;
        }
        let inner = self.type_recipe(t);
        let recipe = super::rti::Recipe {
            text: format!("O<{}>", inner.text),
            variables: inner.variables,
        };
        let rti = self.recipe_rti(&recipe);
        let v = self.coerce(value.clone(), Type::Ref);
        self.cast_rti_in(v, rti, super::rti::CastContext::Implicit);
    }

    /// Member `name` in the interface of class `c` (declared in it or in a
    /// supertype).
    pub(super) fn interface_member(&self, c: ClassId, name: &str) -> Option<usize> {
        let sym = self.ctx.interner.lookup(name)?;
        if let Some(f) = self.ctx.program.classes[c.0 as usize]
            .instance_members
            .get(&sym)
        {
            return Some(f.0 as usize);
        }
        let data = self.ctx.outline.hierarchy.get(c)?;
        let mut supers: Vec<ClassId> = data
            .supertypes
            .keys()
            .copied()
            .filter(|s| *s != c)
            .collect();
        supers.sort_by_key(|s| s.0);
        supers.into_iter().find_map(|s| {
            self.ctx.program.classes[s.0 as usize]
                .instance_members
                .get(&sym)
                .map(|f| f.0 as usize)
        })
    }

    /// Argument `value` (expression `arg`) of the `i`-th parameter of
    /// operator `name` (`[]`, `[]=`, `+`…) on receiver `receiver`:
    /// if it is `dynamic`, the implicit cast to the type of the parameter seen
    /// through the static type of the receiver (its type arguments replaced
    /// by the parameters of the class that declares the operator), like the CFE; and the
    /// checked mark when the type becomes guaranteed.
    pub(super) fn implicit_operator_cast(
        &mut self,
        arg: ast::ExprId,
        value: &Operand,
        receiver: ast::ExprId,
        name: &str,
        i: usize,
    ) {
        let Some(static_ty) = self.ctx.get_type(self.unit_id, arg) else {
            return;
        };
        if static_ty != self.ctx.core.dynamic_ {
            self.mark_checked(value);
            return;
        }
        let Some(rt) = self.ctx.get_type(self.unit_id, receiver) else {
            return;
        };
        let T::Interface {
            class: rc,
            args: rargs,
            ..
        } = self.ctx.table.get(rt).clone()
        else {
            return;
        };
        let Some(fid) = self.interface_member(rc, name) else {
            return;
        };
        let Some(p) = self
            .ctx
            .outline
            .functions
            .get(fid)
            .and_then(|o| o.parameters.get(i))
            .cloned()
        else {
            return;
        };
        if top(self.ctx, p.ty) {
            self.mark_checked(value);
            return;
        }
        let mut subst: HashMap<TypeParamId, TypeId> = HashMap::new();
        if let Some(data) = self.ctx.outline.classes.get(rc.0 as usize) {
            subst.extend(data.type_params.iter().copied().zip(rargs.iter().copied()));
        }
        if let Some(dc) = self.ctx.program.functions[fid].class
            && dc != rc
            && let Some(data) = self.ctx.outline.classes.get(dc.0 as usize)
            && let Some(&sup) = self
                .ctx
                .outline
                .hierarchy
                .get(rc)
                .and_then(|h| h.supertypes.get(&dc))
            && let T::Interface { args: sargs, .. } = self.ctx.table.get(sup)
        {
            subst.extend(data.type_params.iter().copied().zip(sargs.iter().copied()));
        }
        if !closed(self.ctx, p.ty, Some(&subst)) {
            return;
        }
        let r = self.substituted_type_recipe(p.ty, Some(&subst));
        let t = self.recipe_rti(&r);
        self.cast_rti_in(value.clone(), t, super::rti::CastContext::Implicit);
        self.mark_checked(value);
    }

    /// The single implementation of instance member `fid` of an SDK class
    /// whose member is closed (only its library implements it), with
    /// the same parameters; `None` without it.
    pub(super) fn single_implementation(&self, fid: usize) -> Option<usize> {
        let f = &self.ctx.program.functions[fid];
        let cid = f.class?;
        if f.static_
            || !self
                .ctx
                .program
                .library(self.ctx.program.classes[cid.0 as usize].library)
                .is_sdk
        {
            return None;
        }
        let name = self.ctx.symbol_name(f.name).to_string();
        if !super::sdk_source::closed_member(self.ctx, cid, &name) {
            return None;
        }
        let [super::sdk_source::Implementation::Function(g)] =
            super::sdk_source::implementations(self.ctx, cid, &name)[..]
        else {
            return None;
        };
        let n = |x: usize| {
            self.ctx
                .outline
                .functions
                .get(x)
                .map(|o| o.parameters.len())
        };
        (n(g) == n(fid)).then_some(g)
    }
}
