//! Patterns (Dart 3): the type schema of a pattern (the context of the
//! matched value), typing of subpatterns by the matched type, pattern
//! variables, `switch` as an expression, `if-case`, declarations and
//! assignments by pattern.

use super::BodyInferrer;
use super::body::{Body, Local, MemberName};
use super::expr::{self, declare_local, infer, infer_free};
use super::flow::Flow;
use super::members::Search;
use crate::constraints::GenericInferrer;
use crate::resolved::Resolved;
use crate::table::{Type, TypeId};
use dartforge_elements::model::{ClassId, Element};
use dartforge_frontend::ast::{self, ExprId, ListPatternElement, PatternId, PatternKind};

mod matching;
pub(crate) use matching::{Matching, declared_variables};

/// The analyzer's pattern flow (T6) is in use in this body.
pub(crate) fn pattern_flow_enabled(inf: &BodyInferrer<'_>) -> bool {
    matching::enabled(inf)
}

/// Type schema of a pattern (`_` where nothing constrains).
pub(crate) fn schema(inf: &mut BodyInferrer<'_>, cx: &Body, p: PatternId) -> TypeId {
    schema_in(inf, cx, p, false)
}

/// The schema of `p`; in an assignment pattern (`assignment`), an untyped
/// variable is an existing local and contributes its promoted type, or the
/// declared one (`analyzeAssignedVariablePatternSchema`).
fn schema_in(inf: &mut BodyInferrer<'_>, cx: &Body, p: PatternId, assignment: bool) -> TypeId {
    let a = &inf.program.unit(cx.unit).ast;
    let u = inf.core.unknown;
    match &a.pattern(p).kind {
        PatternKind::Variable {
            name,
            ty: None,
            var_: false,
            final_: false,
        } if assignment => match cx.lookup(name.sym) {
            Some(MemberName::Local(id)) => cx.flow.current_type(id, cx.local(id).ty),
            _ => u,
        },
        PatternKind::Wildcard { ty } | PatternKind::Variable { ty, .. } => match ty {
            Some(t) => inf.type_from_annotation(cx, *t),
            None => u,
        },
        PatternKind::Constant(_)
        | PatternKind::Relational { .. }
        | PatternKind::Cast { .. }
        | PatternKind::Or(..) => u,
        // `analyzeLogicalAndPatternSchema`: the GLB of both sides.
        PatternKind::And(x, y) => {
            let (x, y) = (*x, *y);
            let a1 = schema_in(inf, cx, x, assignment);
            let a2 = schema_in(inf, cx, y, assignment);
            inf.down(a1, a2)
        }
        // `analyzeNullCheckOrAssertPatternSchema`: `E?` for `p!`; `p?` only
        // occurs in refutable contexts, which propagate no schema.
        PatternKind::NullAssert(x) => {
            let s = schema_in(inf, cx, *x, assignment);
            if inf.the_is_unknown(s) {
                s
            } else {
                inf.nullable(s)
            }
        }
        PatternKind::NullCheck(_) => u,
        PatternKind::Parenthesized(x) => schema_in(inf, cx, *x, assignment),
        PatternKind::List {
            type_args,
            elements,
        } => {
            // `analyzeListPatternSchema`: the GLB of the element schemas; a
            // rest pattern contributes `T` of a schema `Iterable<T>`.
            let el = if let Some(t) = type_args.first() {
                inf.type_argument_type(cx, *t)
            } else {
                let mut acc = u;
                for e in elements.iter() {
                    let s = match e {
                        ListPatternElement::Pattern(x) => schema_in(inf, cx, *x, assignment),
                        ListPatternElement::Rest(Some(x)) => {
                            let s = schema_in(inf, cx, *x, assignment);
                            let iterable = inf.core.iterable_class;
                            match inf.as_instance_of(s, iterable) {
                                Some(args) if args.len() == 1 => args[0],
                                _ => continue,
                            }
                        }
                        ListPatternElement::Rest(None) => continue,
                    };
                    acc = inf.down(acc, s);
                }
                acc
            };
            inf.list(el)
        }
        // `analyzeMapPatternSchema`: `Map<_, V>` with `V` the GLB of the
        // value schemas.
        PatternKind::Map {
            type_args, entries, ..
        } => {
            let (k, v) = if type_args.len() == 2 {
                (
                    inf.type_argument_type(cx, type_args[0]),
                    inf.type_argument_type(cx, type_args[1]),
                )
            } else {
                let mut acc = u;
                for entry in entries.iter() {
                    let s = schema_in(inf, cx, entry.value, assignment);
                    acc = inf.down(acc, s);
                }
                (u, acc)
            };
            inf.map_type(k, v)
        }
        PatternKind::Record { fields } => {
            let mut pos = Vec::new();
            let mut nm = Vec::new();
            let fields: Vec<(Option<ast::Name>, PatternId)> =
                fields.iter().map(|f| (f.name, f.pattern)).collect();
            for (n, x) in fields {
                let s = schema_in(inf, cx, x, assignment);
                match n {
                    Some(n) => nm.push((n.sym, s)),
                    None => match implicit_name(inf, cx, x) {
                        Some(sym) if implicit_named_field(inf, cx, p, x) => nm.push((sym, s)),
                        _ => pos.push(s),
                    },
                }
            }
            inf.table.intern(Type::Record {
                positional: pos.into_boxed_slice(),
                named: nm.into_boxed_slice(),
                nullable: false,
            })
        }
        PatternKind::Object { ty, .. } => inf.type_from_annotation(cx, *ty),
    }
}

/// `:x` in a named record/object field uses the variable's name.
fn implicit_name(
    inf: &BodyInferrer<'_>,
    cx: &Body,
    p: PatternId,
) -> Option<dartforge_intern::SymbolId> {
    let a = &inf.program.unit(cx.unit).ast;
    match &a.pattern(p).kind {
        PatternKind::Variable { name, .. } => Some(name.sym),
        PatternKind::NullCheck(x) | PatternKind::NullAssert(x) | PatternKind::Parenthesized(x) => {
            implicit_name(inf, cx, *x)
        }
        PatternKind::Cast { pattern, .. } => implicit_name(inf, cx, *pattern),
        _ => None,
    }
}

/// The field was written as `:x` (name omitted but with a colon): the parser
/// records `name = None` with the field's span starting at `:`.
fn implicit_named_field(
    inf: &BodyInferrer<'_>,
    cx: &Body,
    parent: PatternId,
    child: PatternId,
) -> bool {
    let a = &inf.program.unit(cx.unit).ast;
    let fields = match &a.pattern(parent).kind {
        PatternKind::Record { fields } | PatternKind::Object { fields, .. } => fields,
        _ => return false,
    };
    fields.iter().any(|f| {
        f.pattern == child
            && f.name.is_none()
            && inf
                .program
                .unit(cx.unit)
                .source
                .as_bytes()
                .get(f.span.start)
                == Some(&b':')
    })
}

/// Reports each `:x` of `fields` whose pattern is not a variable, as `buildSharedPatternFields`
/// (an611 `resolver.dart:498-523`): the constant `x` of a matching pattern names no field.
fn constant_shorthands(inf: &mut BodyInferrer<'_>, cx: &Body, fields: &[ast::PatternField]) {
    let a = &inf.program.unit(cx.unit).ast;
    let nameless: Vec<dartforge_diagnostics::Span> = fields
        .iter()
        .filter(|f| f.name.is_some_and(|n| constant_named(a, f.pattern, n)))
        .map(|f| f.span)
        .collect();
    for span in nameless {
        inf.warning_with_code(
            dartforge_diagnostics::codes::compile_time_error::MISSING_NAMED_PATTERN_FIELD_NAME,
            span,
            &[],
        );
    }
}

/// `p` is the constant that the very name `name` reads, also inside `x?`, `x!`, `x as T`
/// and `(x)`.
fn constant_named(a: &ast::Ast, p: PatternId, name: ast::Name) -> bool {
    match &a.pattern(p).kind {
        PatternKind::Constant(e) => {
            matches!(&a.expr(*e).kind, ast::ExprKind::Identifier(n) if n.span == name.span)
        }
        PatternKind::NullCheck(x)
        | PatternKind::NullAssert(x)
        | PatternKind::Cast { pattern: x, .. }
        | PatternKind::Parenthesized(x) => constant_named(a, *x, name),
        _ => false,
    }
}

/// Types pattern `p` against the matched type `t`, declaring variables.
/// `decl`: declaration context (untyped variables are declared with the
/// matched type); in an assignment, the identifiers are existing variables.
fn type_check(
    inf: &mut BodyInferrer<'_>,
    cx: &mut Body,
    p: PatternId,
    t: TypeId,
    final_: bool,
    assignment: bool,
) {
    let a = &inf.program.unit(cx.unit).ast;
    // The matched type of each pattern, read by the constant verifier
    // (`UnitBodyTypes::matched_types`); still without the pattern flow's
    // promotion (T6 of the specification).
    inf.body_types.units[cx.unit.0 as usize]
        .matched_types
        .insert(p, t);
    match &a.pattern(p).kind {
        PatternKind::Wildcard { ty: Some(x) } => {
            let x = *x;
            let r = inf.type_from_annotation(cx, x);
            let inv = invalid_annotation(inf, cx, x, r);
            record_pattern_type(inf, cx, p, r, inv);
            let sp = inf.program.unit(cx.unit).ast.ty(x).span;
            never_matches(inf, cx, t, r, sp);
        }
        PatternKind::Wildcard { .. } => {}
        PatternKind::Variable {
            final_: f2,
            var_,
            ty,
            name,
        } => {
            let (f2, ty, name) = (*f2, *ty, *name);
            // With `var`, `final` or a type, it is a declaration even in an
            // assignment (`DeclaredVariablePattern`).
            if assignment && !*var_ && !f2 && ty.is_none() {
                if let Some(MemberName::Local(id)) = cx.lookup(name.sym) {
                    if cx.local_functions.contains(&id) {
                        inf.warning_with_code(dartforge_diagnostics::codes::compile_time_error::PATTERN_ASSIGNMENT_NOT_LOCAL_VARIABLE, name.span, &[]);
                        return;
                    }
                    super::expr::check_final_local(inf, cx, id, name.span);
                    super::expr::write_in_primary(inf, cx, id, name.span);
                    if inf.record_locals {
                        let offset = cx.local(id).offset;
                        inf.body_types.units[cx.unit.0 as usize]
                            .pattern_declarations
                            .insert(p, offset);
                    }
                    let decl = cx.local(id).ty;
                    record_pattern_type(inf, cx, p, decl, false);
                    let mut f = std::mem::replace(&mut cx.flow, Flow::reachable());
                    let reason = super::flow::NonPromotionReason::Write {
                        name: name.sym,
                        span: name.span,
                    };
                    inf.assign_flow(&mut f, id, decl, t, Some(reason));
                    cx.flow = f;
                }
                return;
            }
            let typ = match ty {
                Some(x) => {
                    let r = inf.type_from_annotation(cx, x);
                    never_matches(inf, cx, t, r, inf.program.unit(cx.unit).ast.ty(x).span);
                    r
                }
                None => t,
            };
            let inv = ty.is_some_and(|x| invalid_annotation(inf, cx, x, typ));
            record_pattern_type(inf, cx, p, typ, inv);
            declare_local(
                inf,
                cx,
                Local {
                    name: name.sym,
                    ty: typ,
                    final_: final_ || f2,
                    late: false,
                    const_: false,
                    offset: name.span.start,
                    local_function: false,
                },
                true,
            );
        }
        PatternKind::Constant(e) => {
            let e = *e;
            infer(inf, cx, e, t);
        }
        PatternKind::Relational { op, value } => {
            let (op, value) = (*op, *value);
            relational_pattern(inf, cx, p, op, value, t);
        }
        PatternKind::Or(x, y) => {
            let (x, y) = (*x, *y);
            type_check(inf, cx, x, t, final_, assignment);
            type_check(inf, cx, y, t, final_, assignment);
        }
        PatternKind::And(x, y) => {
            let (x, y) = (*x, *y);
            type_check(inf, cx, x, t, final_, assignment);
            type_check(inf, cx, y, t, final_, assignment);
        }
        PatternKind::NullCheck(x) | PatternKind::NullAssert(x) => {
            let x = *x;
            let nn = inf.non_null(t);
            type_check(inf, cx, x, nn, final_, assignment);
        }
        PatternKind::Parenthesized(x) => {
            let x = *x;
            type_check(inf, cx, x, t, final_, assignment);
        }
        PatternKind::Cast { pattern, ty } => {
            let (pattern, ty) = (*pattern, *ty);
            let c = inf.type_from_annotation(cx, ty);
            let inv = invalid_annotation(inf, cx, ty, c);
            record_pattern_type(inf, cx, p, c, inv);
            let sp = inf.program.unit(cx.unit).ast.ty(ty).span;
            never_matches(inf, cx, t, c, sp);
            type_check(inf, cx, pattern, c, final_, assignment);
        }
        PatternKind::List {
            type_args,
            elements,
        } => {
            let el = if let Some(x) = type_args.first() {
                inf.type_argument_type(cx, *x)
            } else if inf.is_dynamic(t) {
                inf.core.dynamic_
            } else {
                inf.as_instance_of(t, inf.core.list_class)
                    .map(|a| a[0])
                    .unwrap_or(inf.core.object_nullable)
            };
            {
                let the_required = inf.list(el);
                let inv = type_args
                    .first()
                    .is_some_and(|&x| invalid_annotation(inf, cx, x, el));
                record_pattern_type(inf, cx, p, the_required, inv);
                let sp = inf.program.unit(cx.unit).ast.pattern(p).span;
                never_matches(inf, cx, t, the_required, sp);
            }
            let els: Vec<ListPatternElement> = elements
                .iter()
                .map(|e| match e {
                    ListPatternElement::Pattern(x) => ListPatternElement::Pattern(*x),
                    ListPatternElement::Rest(x) => ListPatternElement::Rest(*x),
                })
                .collect();
            for e in els {
                match e {
                    ListPatternElement::Pattern(x) => {
                        type_check(inf, cx, x, el, final_, assignment)
                    }
                    ListPatternElement::Rest(Some(x)) => {
                        let l = inf.list(el);
                        type_check(inf, cx, x, l, final_, assignment);
                    }
                    ListPatternElement::Rest(None) => {}
                }
            }
        }
        PatternKind::Map {
            type_args, entries, ..
        } => {
            let (k, v) = if type_args.len() == 2 {
                (
                    inf.type_argument_type(cx, type_args[0]),
                    inf.type_argument_type(cx, type_args[1]),
                )
            } else if inf.is_dynamic(t) {
                (inf.core.dynamic_, inf.core.dynamic_)
            } else {
                match inf.as_instance_of(t, inf.core.map_class) {
                    Some(a) => (a[0], a[1]),
                    None => (inf.core.object_nullable, inf.core.object_nullable),
                }
            };
            if let Some(mc) = inf.core.map_class {
                let the_required = inf.table.intern(Type::Interface {
                    class: mc,
                    args: vec![k, v].into_boxed_slice(),
                    nullable: false,
                });
                let inv = type_args.len() == 2
                    && (invalid_annotation(inf, cx, type_args[0], k)
                        || invalid_annotation(inf, cx, type_args[1], v));
                record_pattern_type(inf, cx, p, the_required, inv);
            }
            let es: Vec<(ExprId, PatternId)> = entries.iter().map(|e| (e.key, e.value)).collect();
            for (key, val) in es {
                infer(inf, cx, key, k);
                type_check(inf, cx, val, v, final_, assignment);
            }
        }
        PatternKind::Record { fields } => {
            constant_shorthands(inf, cx, fields);
            let fields: Vec<(Option<ast::Name>, PatternId, dartforge_diagnostics::Span)> =
                fields.iter().map(|f| (f.name, f.pattern, f.span)).collect();
            let tnn = inf.non_null(t);
            let rec = match inf.table.get(tnn).clone() {
                Type::Record {
                    positional, named, ..
                } => Some((positional, named)),
                _ => None,
            };
            let mut ipos = 0;
            for (n, x, _) in fields {
                let the_name = n.map(|n| n.sym).or_else(|| {
                    if implicit_named_field(inf, cx, p, x) {
                        implicit_name(inf, cx, x)
                    } else {
                        None
                    }
                });
                let ft = match (&rec, the_name) {
                    (Some((_, named)), Some(nm)) => {
                        named.iter().find(|(s, _)| *s == nm).map(|(_, t)| *t)
                    }
                    (Some((pos, _)), None) => {
                        let r = pos.get(ipos).copied();
                        ipos += 1;
                        r
                    }
                    _ => None,
                };
                let ft = ft.unwrap_or(if inf.is_dynamic(t) {
                    inf.core.dynamic_
                } else {
                    inf.core.object_nullable
                });
                type_check(inf, cx, x, ft, final_, assignment);
            }
        }
        PatternKind::Object { ty, fields } => {
            constant_shorthands(inf, cx, fields);
            let ty = *ty;
            let fields: Vec<(Option<ast::Name>, PatternId)> =
                fields.iter().map(|f| (f.name, f.pattern)).collect();
            let obj = object_pattern_type(inf, cx, ty, t);
            let inv = invalid_annotation(inf, cx, ty, obj);
            record_pattern_type(inf, cx, p, obj, inv);
            {
                let sp = inf.program.unit(cx.unit).ast.ty(ty).span;
                never_matches(inf, cx, t, obj, sp);
            }
            for (n, x) in fields {
                let the_name = n.map(|n| n.sym).or_else(|| implicit_name(inf, cx, x));
                let ft = match the_name {
                    Some(nm) => match inf.lookup_member(cx.lib, obj, nm, false) {
                        Search::Finding(m) => {
                            record_pattern_field(inf, cx, x, &m, false);
                            m.ty
                        }
                        Search::NeverType => inf.core.never,
                        _ => inf.core.dynamic_,
                    },
                    None => inf.core.dynamic_,
                };
                type_check(inf, cx, x, ft, final_, assignment);
            }
        }
    }
}

fn record_pattern_field(
    inf: &mut BodyInferrer<'_>,
    cx: &Body,
    p: PatternId,
    m: &super::members::InterfaceMember,
    all_members: bool,
) {
    let extension = m.resolved.is_extension_member(inf.program);
    // A backend checks the value that a member of a class gives.
    let all_members = all_members || inf.table.for_compile;
    let unit = &mut inf.body_types.units[cx.unit.0 as usize];
    if all_members || extension {
        unit.field_elements.insert(p, m.resolved.clone());
    } else {
        unit.field_elements.remove(&p);
    }
    if extension {
        unit.extension_fields.insert(p, m.ty);
    } else {
        unit.extension_fields.remove(&p);
    }
    record_pattern_arguments(unit, p, m);
}

fn record_pattern_arguments(
    unit: &mut crate::resolved::UnitBodyTypes,
    p: PatternId,
    m: &super::members::InterfaceMember,
) {
    if !m.extension_arguments.is_empty() {
        unit.pattern_extension_arguments
            .insert(p, m.extension_arguments.clone());
    } else {
        unit.pattern_extension_arguments.remove(&p);
    }
}

/// Stores the pattern's type for exhaustiveness (see
/// [`crate::resolved::UnitBodyTypes::pattern_types`]); a written type that
/// does not resolve (it is `dynamic` without being `dynamic`) marks the
/// pattern as invalid, like the analyzer's `InvalidType`.
fn record_pattern_type(
    inf: &mut BodyInferrer<'_>,
    cx: &Body,
    p: PatternId,
    t: TypeId,
    invalid: bool,
) {
    let b = &mut inf.body_types.units[cx.unit.0 as usize];
    b.pattern_types.insert(p, t);
    if invalid {
        b.invalid_patterns.insert(p);
    }
}

/// The annotation `x`, resolved to `r`, does not resolve: `dynamic` without
/// having been written `dynamic`.
fn invalid_annotation(inf: &BodyInferrer<'_>, cx: &Body, x: ast::TypeId, r: TypeId) -> bool {
    if !inf.is_dynamic(r) {
        return false;
    }
    match &inf.program.unit(cx.unit).ast.ty(x).kind {
        ast::TypeKind::Named { name, .. } => !name
            .last()
            .is_some_and(|n| inf.interner.resolve(n.sym) == "dynamic"),
        _ => true,
    }
}

/// `PATTERN_NEVER_MATCHES_VALUE_TYPE` (`checkPatternNeverMatchesValueType`,
/// `an611:src/generated/resolver.dart:613-640`): in a refutable context, the
/// matched type cannot be a subtype of the type required by the pattern.
/// Reported at the written type (variable, wildcard, cast, object) or at the
/// pattern (list).
fn never_matches(
    inf: &mut BodyInferrer<'_>,
    cx: &Body,
    matched: TypeId,
    the_required: TypeId,
    span: dartforge_diagnostics::Span,
) {
    if !cx.refutable_pattern || span.start == span.end {
        return;
    }
    if can_be_subtype(inf, matched, the_required, 0) {
        return;
    }
    inf.warning_with_args(
        dartforge_diagnostics::codes::warning::PATTERN_NEVER_MATCHES_VALUE_TYPE,
        span,
        &[
            crate::display::Arg::Type_(matched),
            crate::display::Arg::Type_(the_required),
        ],
    );
}

/// `TypeSystemImpl.canBeSubtypeOf` (`an611:src/dart/element/type_system.dart:
/// 147-315`): can a value of `left` be of `right`? On the optimistic side: it
/// only says "no" when it knows (Null, functions against interfaces, enums,
/// `final`/`sealed` classes with all subtypes in the library, records).
pub(crate) fn can_be_subtype(
    inf: &mut BodyInferrer<'_>,
    left: TypeId,
    right: TypeId,
    prof: u32,
) -> bool {
    if prof > 16 {
        return true;
    }
    let left = inf.erase_extension(left);
    let right = inf.erase_extension(right);
    if matches!(inf.table.get(left), Type::Dynamic | Type::Void)
        || matches!(inf.table.get(right), Type::Dynamic | Type::Void)
    {
        return true;
    }
    let left_nullable = !inf.is_non_nullable(left);
    let right_nullable = !inf.is_non_nullable(right);
    if matches!(inf.table.get(left), Type::Null) {
        return right_nullable;
    }
    if matches!(inf.table.get(right), Type::Null) {
        return left_nullable;
    }
    if left_nullable && right_nullable {
        return true;
    }
    let left = inf.non_null(left);
    let right = inf.non_null(right);
    let is_function = |inf: &BodyInferrer<'_>, c: ClassId| Some(c) == inf.core.function_class;
    let is_object = |inf: &BodyInferrer<'_>, c: ClassId| Some(c) == inf.core.object_class;
    let is_record = |inf: &BodyInferrer<'_>, c: ClassId| {
        inf.interner.resolve(inf.program.class(c).name) == "Record"
            && inf.program.library(inf.program.class(c).library).is_sdk
    };
    match (inf.table.get(left).clone(), inf.table.get(right).clone()) {
        (Type::Function { .. }, Type::Interface { class, .. }) => {
            return is_function(inf, class) || is_object(inf, class);
        }
        (Type::Interface { class, .. }, Type::Function { .. }) => {
            return is_function(inf, class) || is_object(inf, class);
        }
        _ => {}
    }
    if let Type::FutureOr { arg, .. } = inf.table.get(left).clone() {
        let fut = inf.future(arg);
        return can_be_subtype(inf, arg, right, prof + 1)
            || can_be_subtype(inf, fut, right, prof + 1);
    }
    if let Type::FutureOr { arg, .. } = inf.table.get(right).clone() {
        let fut = inf.future(arg);
        return can_be_subtype(inf, left, arg, prof + 1)
            || can_be_subtype(inf, left, fut, prof + 1);
    }
    if let (
        Type::Interface {
            class: lc,
            args: la,
            ..
        },
        Type::Interface {
            class: rc,
            args: ra,
            ..
        },
    ) = (inf.table.get(left).clone(), inf.table.get(right).clone())
    {
        let int = inf.core.int_class;
        let double = inf.core.double_class;
        if (Some(lc) == int && Some(rc) == double) || (Some(lc) == double && Some(rc) == int) {
            return true;
        }
        // Enum: the types of all instances are known; some constant
        // (`v1<String>()` is `A<String>`) is a subtype of the right one (3.6.2
        // `type_system.dart:221-229`).
        if inf.program.class(lc).kind == dartforge_elements::model::ClassKind::Enum {
            let constants = inf.program.class(lc).enum_constants.clone();
            return constants.into_iter().any(|v| {
                let t = inf.variable_type(v);
                inf.sub(t, right)
            });
        }
        if lc == rc {
            return la
                .iter()
                .zip(ra.iter())
                .all(|(&a, &b)| can_be_subtype(inf, a, b, prof + 1));
        }
        if let Some(subtypes) = all_subtypes(inf, lc) {
            for cand in std::iter::once(lc).chain(subtypes) {
                let tc = inf.class_this_type(cand);
                if let Some(args) = inf.as_instance_of(tc, Some(rc)) {
                    // `_canBeEqualArguments`: only different classes prevent it.
                    let equal = args.iter().zip(ra.iter()).all(|(&a, &b)| {
                        match (inf.table.get(a), inf.table.get(b)) {
                            (
                                Type::Interface { class: x, .. },
                                Type::Interface { class: y, .. },
                            ) => x == y,
                            _ => true,
                        }
                    });
                    if equal {
                        return true;
                    }
                }
            }
            return false;
        }
        if let Some(subtypes) = all_subtypes(inf, rc) {
            for cand in std::iter::once(rc).chain(subtypes) {
                let tc = if cand == rc {
                    right
                } else {
                    inf.class_this_type(cand)
                };
                if let Some(args) = inf.as_instance_of(tc, Some(lc))
                    && la
                        .iter()
                        .zip(args.iter())
                        .all(|(&a, &b)| can_be_subtype(inf, a, b, prof + 1))
                {
                    return true;
                }
            }
            return false;
        }
    }
    match (inf.table.get(left).clone(), inf.table.get(right).clone()) {
        (Type::Record { .. }, Type::Function { .. })
        | (Type::Function { .. }, Type::Record { .. }) => return false,
        (Type::Record { .. }, Type::Interface { class, .. })
        | (Type::Interface { class, .. }, Type::Record { .. }) => {
            return is_object(inf, class) || is_record(inf, class);
        }
        (
            Type::Record {
                positional: lp,
                named: ln,
                ..
            },
            Type::Record {
                positional: rp,
                named: rn,
                ..
            },
        ) => {
            if lp.len() != rp.len() || ln.len() != rn.len() {
                return false;
            }
            for (&a, &b) in lp.iter().zip(rp.iter()) {
                if !can_be_subtype(inf, a, b, prof + 1) {
                    return false;
                }
            }
            for ((at, a), (nb, b)) in ln.iter().zip(rn.iter()) {
                if at != nb || !can_be_subtype(inf, *a, *b, prof + 1) {
                    return false;
                }
            }
        }
        _ => {}
    }
    true
}

/// `ClassElementImpl.allSubtypes` (`an611:src/dart/element/element.dart:
/// 235-276`): of a `final` class, all the classes of the library that have
/// it as a supertype; of a `sealed` one, likewise, provided each is
/// `final`/`sealed` or an enum (otherwise, unknown). Others: unknown.
fn all_subtypes(inf: &mut BodyInferrer<'_>, c: ClassId) -> Option<Vec<ClassId>> {
    let k = inf.program.class(c);
    if k.kind != dartforge_elements::model::ClassKind::Class {
        return None;
    }
    let (final_, sealed) = (k.modifiers.final_, k.modifiers.sealed);
    if !final_ && !sealed {
        return None;
    }
    let lib = k.library;
    let mut out = Vec::new();
    for i in 0..inf.program.classes.len() {
        let cand = ClassId(i as u32);
        if cand == c
            || inf.program.class(cand).library != lib
            || inf.program.class(cand).decl.is_none()
        {
            continue;
        }
        let tc = inf.class_this_type(cand);
        if inf.as_instance_of(tc, Some(c)).is_none() {
            continue;
        }
        if sealed && !final_ {
            let ck = inf.program.class(cand);
            let ok = match ck.kind {
                dartforge_elements::model::ClassKind::Enum => true,
                dartforge_elements::model::ClassKind::Class => {
                    ck.modifiers.final_ || ck.modifiers.sealed
                }
                _ => false,
            };
            if !ok {
                return None;
            }
        }
        out.push(cand);
    }
    Some(out)
}

/// Type of an object pattern `C(...)`: with `C` a raw generic class, extension
/// type or type alias, the arguments come from the matched type (`Option<int>`
/// matched with `Some()` → `Some<int>`;
/// `downwardInferObjectPatternRequiredType`, `resolver.dart:861` in 3.14.5).
fn object_pattern_type(
    inf: &mut BodyInferrer<'_>,
    cx: &Body,
    ty: ast::TypeId,
    matched: TypeId,
) -> TypeId {
    let a = &inf.program.unit(cx.unit).ast;
    let node = a.ty(ty);
    if let ast::TypeKind::Named { name, args } = &node.kind
        && args.is_empty()
    {
        let binding = if name.len() == 2 {
            inf.program
                .lookup_prefixed_in_unit(cx.unit, name[0].sym, name[1].sym)
        } else {
            inf.program.lookup_in_unit(cx.unit, name[0].sym)
        };
        let declared = match binding.and_then(|b| b.getter) {
            Some(Element::Class(c)) => {
                let params = inf.outline.classes[c.0 as usize].type_params.clone();
                Some((params, inf.class_this_type(c)))
            }
            Some(Element::Typedef(t)) => {
                let alias = &inf.outline.typedefs[t.0 as usize];
                Some((alias.type_params.clone(), alias.target_type))
            }
            _ => None,
        };
        if let Some((params, declared)) = declared
            && !params.is_empty()
            && !inf.is_dynamic(matched)
        {
            let mut gi = GenericInferrer::new(&params);
            let mut env = inf.env();
            gi.constrain_return(declared, matched, &mut env);
            let args = gi.choose_final(&mut env);
            drop(env);
            let map = inf.map(&params, &args);
            let t = inf.subst(declared, &map);
            return if node.nullable { inf.nullable(t) } else { t };
        }
    }
    inf.type_from_annotation(cx, ty)
}

/// The type the matched value gets when `p` matches a value of type `t`
/// (`promoteForPattern`, R-FLU-14): the written type of a variable or
/// wildcard, non-null for `p?`/`p!`/`!= null`, cast, object pattern; `None`
/// if the pattern does not narrow.
fn matched_type(inf: &mut BodyInferrer<'_>, cx: &Body, p: PatternId, t: TypeId) -> Option<TypeId> {
    let a = &inf.program.unit(cx.unit).ast;
    match &a.pattern(p).kind {
        PatternKind::Variable { ty: Some(x), .. } | PatternKind::Wildcard { ty: Some(x) } => {
            let x = *x;
            Some(inf.type_from_annotation(cx, x))
        }
        PatternKind::NullCheck(x) | PatternKind::NullAssert(x) => {
            let x = *x;
            let nn = inf.non_null(t);
            Some(matched_type(inf, cx, x, nn).unwrap_or(nn))
        }
        PatternKind::Relational {
            op: ast::BinaryOp::NotEq,
            value,
        } if matches!(a.expr(*value).kind, ast::ExprKind::Null) => Some(inf.non_null(t)),
        PatternKind::Parenthesized(x) => {
            let x = *x;
            matched_type(inf, cx, x, t)
        }
        PatternKind::And(x, y) => {
            let (x, y) = (*x, *y);
            let tx = matched_type(inf, cx, x, t);
            matched_type(inf, cx, y, tx.unwrap_or(t)).or(tx)
        }
        PatternKind::Cast { ty, .. } => {
            let ty = *ty;
            Some(inf.type_from_annotation(cx, ty))
        }
        PatternKind::Object { ty, .. } => {
            let ty = *ty;
            Some(object_pattern_type(inf, cx, ty, t))
        }
        _ => None,
    }
}

/// `case p when g`: types the pattern and the guard, returns
/// `(matched, not matched)`. `scrutinee`: the matched expression; a promotable
/// variable is promoted to the matched type on the matching branch, before
/// the guard (R-FLU-14).
pub(crate) fn case(
    inf: &mut BodyInferrer<'_>,
    cx: &mut Body,
    p: PatternId,
    t: TypeId,
    guard: Option<ExprId>,
    scrutinee: Option<ExprId>,
) -> (Flow, Flow) {
    if matching::enabled(inf) {
        return matching::the_case(inf, cx, p, t, guard, scrutinee);
    }
    let before = cx.flow.clone();
    // The scrutinee is resolved in the outer scope, before the pattern
    // declares its variables: in `switch (e) { Neg(:final e) => … }` the
    // pattern's `e` shadows the scrutinee, and it is the scrutinee (not the
    // new variable, of the field's type) that the case promotes.
    // In a `switch`, every case promotes the reference the first one resolved
    // (as `matching::the_case`).
    let target = match (cx.switch_scrutinee, scrutinee) {
        (Some(Some((e0, _, _, target))), Some(e)) if e0 == e => target,
        _ => {
            let target = scrutinee.and_then(|e| expr::promotion_target(inf, cx, e));
            if let (Some(None), Some(e), Some(id)) = (cx.switch_scrutinee, scrutinee, target) {
                cx.switch_scrutinee = Some(Some((e, id, None, target)));
            }
            target
        }
    };
    let refutable_before = std::mem::replace(&mut cx.refutable_pattern, true);
    type_check(inf, cx, p, t, false, false);
    cx.refutable_pattern = refutable_before;
    let mut yes = cx.flow.clone();
    if let Some(id) = target
        && let Some(tc) = matched_type(inf, cx, p, t)
    {
        let decl = cx.local(id).ty;
        inf.promote(&mut yes, id, decl, tc);
        cx.flow = yes.clone();
    }
    // A pattern that matches any value of the type (`case _:`,
    // `case var x:`, `case Object o:` over `Object`): the match failure is
    // unreachable, as in the analyzer's flow analysis.
    let mut not_ = if irrefutable(inf, cx, p, t) {
        before.unreachable()
    } else {
        before
    };
    if let Some(g) = guard {
        let (gv, gf) = expr::checked_condition(inf, cx, g);
        yes = gv;
        not_ = inf.join(cx, &not_, &gf);
    }
    cx.flow = yes.clone();
    (yes, not_)
}

/// Does the pattern (in a `case`) match every value of type `t`? Only the
/// simple forms: wildcard and variable (with a type that `t` satisfies),
/// `as`, `!`, parentheses, `&&` and `||`.
fn irrefutable(inf: &mut BodyInferrer<'_>, cx: &Body, p: PatternId, t: TypeId) -> bool {
    let kind = &inf.program.unit(cx.unit).ast.pattern(p).kind;
    match kind {
        PatternKind::Wildcard { ty: None } | PatternKind::Variable { ty: None, .. } => true,
        PatternKind::Wildcard { ty: Some(a) } | PatternKind::Variable { ty: Some(a), .. } => {
            let a = *a;
            let tt = inf.type_from_annotation(cx, a);
            // Coverage compares the extension type erasures, as flow analysis's
            // `promoteForPattern` does: `int _` matches every `E(int i)`.
            let (et, ett) = (inf.erase_extension(t), inf.erase_extension(tt));
            inf.sub(et, ett)
        }
        PatternKind::Cast { .. } => true,
        PatternKind::Parenthesized(q) => {
            let q = *q;
            irrefutable(inf, cx, q, t)
        }
        PatternKind::NullAssert(q) => {
            let q = *q;
            let nn = inf.non_null(t);
            irrefutable(inf, cx, q, nn)
        }
        PatternKind::And(a, b) => {
            let (a, b) = (*a, *b);
            irrefutable(inf, cx, a, t) && irrefutable(inf, cx, b, t)
        }
        PatternKind::Or(a, b) => {
            let (a, b) = (*a, *b);
            irrefutable(inf, cx, a, t) || irrefutable(inf, cx, b, t)
        }
        _ => false,
    }
}

/// `var (a, b) = e;` / `final [x] = e;`
pub(crate) fn declaration(
    inf: &mut BodyInferrer<'_>,
    cx: &mut Body,
    final_: bool,
    p: PatternId,
    the_value: ExprId,
) {
    let s = schema(inf, cx, p);
    // A top-level variable pattern (only parentheses around it) is initialized
    // with the initializer's information (`_pushScrutinee` with
    // `addPreviousInfo`, then `declaredVariablePattern` → `_initialize`):
    // `var (b) = x != null;` stores the condition in `b`, as
    // `var b = x != null;` does.
    let mut q = p;
    while let PatternKind::Parenthesized(i) = &inf.program.unit(cx.unit).ast.pattern(q).kind {
        q = *i;
    }
    let name = match &inf.program.unit(cx.unit).ast.pattern(q).kind {
        PatternKind::Variable { name, .. } => Some(name.sym),
        _ => None,
    };
    let (t, saved_condition) = if name.is_some() && expr::is_condition_form(inf, cx, the_value) {
        let (yes, not_) = expr::the_condition(inf, cx, the_value);
        cx.flow = inf.join(cx, &yes, &not_);
        let t = inf.body_types.units[cx.unit.0 as usize]
            .get_type(the_value)
            .unwrap_or(inf.core.bool_);
        (t, Some((yes, not_)))
    } else {
        (infer(inf, cx, the_value, s), None)
    };
    record_coercion(inf, cx, p, s, t);
    if matching::enabled(inf) {
        matching::irrefutable(inf, cx, p, t, final_, false, Some(the_value));
    } else {
        type_check(inf, cx, p, t, final_, false);
    }
    if let (Some(name), Some((yes, not_))) = (name, saved_condition)
        && let Some(MemberName::Local(id)) = cx.lookup(name)
        && let Some(version) = cx.flow.version(id)
    {
        cx.conditions.insert((id, version), (yes, not_));
    }
}

/// Declares the variables of a pattern matched with `t`
/// (`for (var (a, b) in …)`).
pub(crate) fn declare_by_type(
    inf: &mut BodyInferrer<'_>,
    cx: &mut Body,
    final_: bool,
    p: PatternId,
    t: TypeId,
) {
    if matching::enabled(inf) {
        matching::irrefutable(inf, cx, p, t, final_, false, None);
        return;
    }
    type_check(inf, cx, p, t, final_, false);
}

/// `(a, b) = e`: pattern assignment to existing variables.
pub(crate) fn pattern_assignment(
    inf: &mut BodyInferrer<'_>,
    cx: &mut Body,
    p: PatternId,
    the_value: ExprId,
) -> TypeId {
    let s = assignment_schema(inf, cx, p);
    // `patternAssignment_afterRhs` pushes the scrutinee with the right side's
    // information (`_pushScrutinee`, `addPreviousInfo`); a top-level variable
    // (only parentheses around it) writes it with that information
    // (`assignedVariablePattern` → `_write`): `(b) = x != null` stores the
    // condition in `b`. In a subpattern the matched value is another one,
    // without the condition.
    let mut q = p;
    while let PatternKind::Parenthesized(i) = &inf.program.unit(cx.unit).ast.pattern(q).kind {
        q = *i;
    }
    let local = match &inf.program.unit(cx.unit).ast.pattern(q).kind {
        PatternKind::Variable { name, ty: None, .. } => match cx.lookup(name.sym) {
            Some(MemberName::Local(id)) => Some(id),
            _ => None,
        },
        _ => None,
    };
    let (t, saved_condition) = if local.is_some() && expr::is_condition_form(inf, cx, the_value) {
        let (yes, not_) = expr::the_condition(inf, cx, the_value);
        cx.flow = inf.join(cx, &yes, &not_);
        let t = inf.body_types.units[cx.unit.0 as usize]
            .get_type(the_value)
            .unwrap_or(inf.core.bool_);
        (t, Some((yes, not_)))
    } else {
        (infer(inf, cx, the_value, s), None)
    };
    record_coercion(inf, cx, p, s, t);
    record_function_context(inf, cx, the_value, s, t);
    if matching::enabled(inf) {
        matching::irrefutable(inf, cx, p, t, false, true, None);
    } else {
        type_check(inf, cx, p, t, false, true);
    }
    if let (Some(id), Some((yes, not_))) = (local, saved_condition)
        && let Some(version) = cx.flow.version(id)
    {
        cx.conditions.insert((id, version), (yes, not_));
    }
    t
}

/// Records the conversion of a `dynamic` initializer to the schema `s` of the
/// pattern `p` (see [`crate::resolved::UnitBodyTypes::pattern_coercions`]).
fn record_coercion(inf: &mut BodyInferrer<'_>, cx: &Body, p: PatternId, s: TypeId, t: TypeId) {
    if inf.is_dynamic(t) && !inf.the_is_unknown(s) {
        let s = inf.greatest_closure_of(s);
        inf.body_types.units[cx.unit.0 as usize]
            .pattern_coercions
            .insert(p, s);
    }
}

/// Records, in a compilation, the schema `s` that `the_value` of type `t` took as
/// context when it is that of a function, which a backend reads to instantiate a generic
/// one and to tear off the `call` of an object. A `dynamic` value is converted by
/// [`record_coercion`].
fn record_function_context(
    inf: &mut BodyInferrer<'_>,
    cx: &Body,
    the_value: ExprId,
    s: TypeId,
    t: TypeId,
) {
    let takes = inf.table.for_compile && !inf.is_dynamic(t) && inf.tears_off_call(s);
    let recorded = &mut inf.body_types.units[cx.unit.0 as usize].parameter_types;
    if takes {
        recorded.insert(the_value, s);
    } else if !recorded.is_empty() {
        // A closure body may be inferred more than once.
        recorded.remove(&the_value);
    }
}

/// Schema of an assignment pattern: variables contribute their type.
fn assignment_schema(inf: &mut BodyInferrer<'_>, cx: &Body, p: PatternId) -> TypeId {
    schema_in(inf, cx, p, true)
}

/// `switch (v) { p => e, ... }` as an expression.
pub(crate) fn switch_expression(
    inf: &mut BodyInferrer<'_>,
    cx: &mut Body,
    the_value: ExprId,
    cases: &[ast::SwitchExprCase],
    ctx: TypeId,
) -> TypeId {
    let t = infer_free(inf, cx, the_value);
    if !inf.table.for_compile {
        expr::void_use(inf, cx, the_value, t);
    }
    let around = cx.flow.split();
    let before = cx.flow.clone();
    let mut not_matched = before.clone();
    let mut types: Vec<TypeId> = Vec::new();
    let mut exits: Vec<Flow> = Vec::new();
    let outer_scrutinee = cx.switch_scrutinee.replace(None);
    for c in cases {
        cx.flow = not_matched.clone();
        cx.push_scope();
        // The case is a basic block (`flowEnd` at `resolver.dart:874`). A case
        // that no value reaches is entirely dead code; a case whose pattern never
        // matches, from the body to the end (Appendix B of §B).
        let new_ = matching::enabled(inf);
        if new_ {
            super::statements::enter_flow(cx, c.span.end);
            if !cx.flow.reachable && cx.dead_code.is_none() {
                inf.warning(crate::codes::DEAD_CODE.template.to_string(), c.span);
                cx.dead_code = Some(cx.flow_ends.len());
            }
        }
        let (yes, not_) = case(inf, cx, c.pattern, t, c.guard, Some(the_value));
        cx.flow = yes;
        if new_ && !cx.flow.reachable && cx.dead_code.is_none() {
            let start = inf.span_expr(cx.unit, c.body).start;
            inf.warning(
                crate::codes::DEAD_CODE.template.to_string(),
                dartforge_diagnostics::Span {
                    start,
                    end: c.span.end,
                },
            );
            cx.dead_code = Some(cx.flow_ends.len());
        }
        let tc = super::expr::infer_converted_outside(inf, cx, c.body, ctx);
        if new_ {
            super::statements::exit_flow(cx);
        }
        types.push(tc);
        exits.push(cx.flow.clone());
        cx.pop_scope();
        not_matched = not_;
    }
    cx.switch_scrutinee = outer_scrutinee;
    cx.flow = inf.join_all(cx, &before, &exits);
    cx.flow.unsplit(around);
    if types.is_empty() {
        return inf.core.never;
    }
    switch_type(inf, cx, &types, ctx)
}

/// The type of a `switch` expression whose cases have the (non-empty) `types`: their
/// upper bound, or the context where only the cases fit it (`inference-update-3`).
pub(crate) fn switch_type(
    inf: &mut BodyInferrer<'_>,
    cx: &Body,
    types: &[TypeId],
    ctx: TypeId,
) -> TypeId {
    let mut acc = types[0];
    for &x in &types[1..] {
        acc = inf.up(acc, x);
    }
    if !inf.the_is_unknown(ctx) && super::expr::uses_context_upper_bound(inf, cx) {
        let s = inf.greatest_closure_of(ctx);
        if !inf.sub(acc, s) && types.iter().all(|&x| inf.sub(x, s)) {
            return s;
        }
    }
    acc
}

/// `analyzeRelationalPattern`
/// (`_fe_analyzer_shared/lib/src/type_inference/type_analyzer.dart:1700-1760`):
/// the operator through the matched type `t` (`==` for `==` and `!=`); the
/// operand with its parameter as context (nullable for equality), or a dot shorthand
/// with the matched type; the
/// operand against the parameter (`RELATIONAL_PATTERN_OPERAND_TYPE_NOT_ASSIGNABLE`)
/// and the return against `bool`. Returns the operand's type.
pub(crate) fn relational_pattern(
    inf: &mut BodyInferrer<'_>,
    cx: &mut Body,
    p: PatternId,
    op: ast::BinaryOp,
    value: ExprId,
    t: TypeId,
) -> TypeId {
    let u = inf.core.unknown;
    let (the_name, lexeme, equality) = match op {
        ast::BinaryOp::Eq => ("==", "==", true),
        ast::BinaryOp::NotEq => ("==", "!=", true),
        ast::BinaryOp::Lt => ("<", "<", false),
        ast::BinaryOp::Gt => (">", ">", false),
        ast::BinaryOp::LtEq => ("<=", "<=", false),
        ast::BinaryOp::GtEq => (">=", ">=", false),
        _ => ("", "", false),
    };
    // `resolveRelationalPatternOperator`: outside equality,
    // `TypePropertyResolver` with the matched type; potentially nullable is
    // `UNCHECKED_OPERATOR_INVOCATION_OF_NULLABLE_VALUE` at the operator (the
    // parent is `RelationalPattern`, `type_property_resolver.dart:127-130`).
    if !equality
        && let Some(s) = inf.interner.lookup(the_name)
        && inf.requires_null_check(cx.lib, t, s, false)
    {
        let start = inf.program.unit(cx.unit).ast.pattern(p).span.start;
        let token = dartforge_diagnostics::Span {
            start,
            end: start + lexeme.len(),
        };
        inf.null_warning(t, dartforge_diagnostics::codes::compile_time_error::UNCHECKED_OPERATOR_INVOCATION_OF_NULLABLE_VALUE, token, &[the_name]);
    }
    let operator = match inf
        .interner
        .lookup(the_name)
        .map(|s| inf.lookup_member(cx.lib, t, s, false))
    {
        Some(Search::Finding(m)) => {
            record_pattern_arguments(&mut inf.body_types.units[cx.unit.0 as usize], p, &m);
            inf.body_types.units[cx.unit.0 as usize]
                .relational_operators
                .insert(p, m.resolved.clone());
            match inf.table.get(m.ty).clone() {
                Type::Function {
                    positional, ret, ..
                } => positional.first().copied().map(|p| (p, ret)),
                _ => None,
            }
        }
        _ => None,
    };
    let ctx = match operator {
        Some((p, _)) if equality => inf.nullable(p),
        Some((p, _)) => p,
        None => u,
    };
    let shorthand = (inf.program.unit(cx.unit).ast.shorthand_root(value)).is_some();
    // The front end looks for the operator without the extensions before it infers the
    // operand (`resolveRelationalPatternOperator`, 3.14.5 `inference_visitor.dart:13778`).
    // That of an extension gives no context and checks nothing there: the operand is cast to
    // the parameter, and the result to `bool`, when the program runs.
    let operators = &inf.body_types.units[cx.unit.0 as usize].relational_operators;
    if inf.table.for_compile
        && !equality
        && matches!(operators.get(&p), Some(Resolved::ExtensionMember { .. }))
    {
        let tv = infer(inf, cx, value, if shorthand { t } else { u });
        let of_parameter = inf.sub(tv, ctx);
        let recorded = &mut inf.body_types.units[cx.unit.0 as usize].parameter_types;
        if of_parameter {
            recorded.remove(&value);
        } else {
            recorded.insert(value, ctx);
        }
        return tv;
    }
    let unit = &mut inf.body_types.units[cx.unit.0 as usize];
    let found = unit.relational_operators.get(&p);
    let backend = inf.table.for_compile && operator.is_some();
    if !equality && (backend || found.is_some_and(|r| r.is_extension_member(inf.program))) {
        unit.parameter_types.insert(value, ctx);
    } else {
        unit.parameter_types.remove(&value);
    }
    let tv = infer(inf, cx, value, if shorthand { t } else { ctx });
    if let Some((parameter, return_)) = operator {
        if !inf.assignable(tv, ctx) {
            let sp = inf.span_expr(cx.unit, value);
            let a1 = inf.table.format(tv, inf.interner, inf.program);
            let a2 = inf.table.format(parameter, inf.interner, inf.program);
            inf.warning_with_code(
                dartforge_diagnostics::codes::compile_time_error::RELATIONAL_PATTERN_OPERAND_TYPE_NOT_ASSIGNABLE,
                sp,
                &[&a1, &a2, lexeme],
            );
        }
        let bool_ = inf.core.bool_;
        if !inf.assignable(return_, bool_) {
            let start = inf.program.unit(cx.unit).ast.pattern(p).span.start;
            let token = dartforge_diagnostics::Span {
                start,
                end: start + lexeme.len(),
            };
            inf.warning_with_code(
                dartforge_diagnostics::codes::compile_time_error::RELATIONAL_PATTERN_OPERATOR_RETURN_TYPE_NOT_ASSIGNABLE_TO_BOOL,
                token,
                &[],
            );
        }
    }
    tv
}
