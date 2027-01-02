//! The default value of a `super.x` parameter without one of its own: that of
//! the parameter of the superclass constructor it forwards to, when its static
//! type is a subtype of the parameter's (`_cloneDefaultValueForSuperParameters`,
//! `front_end/lib/src/kernel/kernel_helper.dart`; the analyzer's
//! `_superConstructorParameterDefaultValue`). Otherwise the parameter has none,
//! and its value is `null`:
//!
//! ```dart
//! class W { final Object? o; W([this.o = 'txt']); }
//! class X extends W { X([int? super.o]); } // `X().o` is null.
//! class Y extends W { Y([super.o]); }      // `Y().o` is 'txt'.
//! ```
//!
//! The constant evaluator, the checks of the declarations and the emitters ask
//! here, so that they agree.

use crate::resolve::OutlineTypes;
use crate::subtyping::{SubtypeEnv, is_subtype};
use crate::table::{CoreTypes, Type, TypeId, TypeTable};
use dartforge_elements::model::{FunctionElementId, FunctionRef, Program, Unit};
use dartforge_frontend::ast::{self, ExprKind, MemberKind};
use dartforge_intern::Interner;

/// The constructor declaration of `f`.
pub(crate) fn declaration(program: &Program, f: FunctionElementId) -> Option<&ast::Constructor> {
    let FunctionRef::Constructor { unit, member } = program.function(f).node else {
        return None;
    };
    match &program.unit(unit).ast.member(member).kind {
        MemberKind::Constructor(k) => Some(k),
        _ => None,
    }
}

/// The parameter of the superclass constructor that the `super.x` parameter `i`
/// of `f` forwards to (`superConstructorParameter`, 3.6.2
/// `element.dart:9291-9310`): by name, if named; otherwise by position among the
/// constructor's positional `super.x` parameters, in the positionals of the
/// constructor `super.name(…)` or of the unnamed one, declared or forwarded by a
/// mixin application.
pub fn super_parameter(
    program: &Program,
    interner: &Interner,
    f: FunctionElementId,
    i: usize,
) -> Option<(FunctionElementId, usize)> {
    let k = declaration(program, f)?;
    let p = k.parameters.get(i)?;
    let s = program.class(program.function(f).class?).supertype_class?;
    let name = k.initializers.iter().find_map(|x| match x {
        ast::Initializer::Super { constructor, .. } => *constructor,
        _ => None,
    });
    let key = match name {
        Some(n) if interner.resolve(n.sym) != "new" => n.sym,
        _ => interner.lookup("")?,
    };
    let (fs, _) = program.constructor_or_forwarded(s, key)?;
    let sk = declaration(program, program.public(fs))?;
    let named = |q: &ast::Parameter| q.kind == ast::ParameterKind::Named;
    let j = if named(p) {
        let name = p.external_name()?.sym;
        (sk.parameters.iter())
            .position(|q| named(q) && q.external_name().is_some_and(|n| n.sym == name))?
    } else {
        let before = (k.parameters[..i].iter())
            .filter(|q| q.super_ && !named(q))
            .count();
        (sk.parameters.iter().enumerate())
            .filter(|(_, q)| !named(q))
            .nth(before)?
            .0
    };
    Some((program.public(fs), j))
}

/// The parameters from `i` of `f` up the chain of `super.x` to the one that
/// writes a default; `None` when none does.
fn chain_to_default(
    program: &Program,
    interner: &Interner,
    f: FunctionElementId,
    i: usize,
) -> Option<Vec<(FunctionElementId, usize)>> {
    let mut chain = vec![(f, i)];
    loop {
        let &(f, i) = chain.last()?;
        let p = declaration(program, f)?.parameters.get(i)?;
        if p.default_value.is_some() {
            return Some(chain);
        }
        if !p.super_ {
            return None;
        }
        // A parameter met again is a circular hierarchy, an error that stays
        // in the model: no default (FE111).
        let next = super_parameter(program, interner, f, i)?;
        if chain.contains(&next) {
            return None;
        }
        chain.push(next);
    }
}

/// [`inherited_default`] whatever the types.
pub fn written_default(
    program: &Program,
    interner: &Interner,
    f: FunctionElementId,
    i: usize,
) -> Option<(FunctionElementId, usize)> {
    chain_to_default(program, interner, f, i)?.pop()
}

/// The parameter whose written default is the default of the parameter `i` of
/// the constructor `f`: itself, or one up the chain of `super.x`. `None` without
/// a default, or when the type of the inherited one does not fit.
///
/// `core` and `bodies` are what is known of the types; the type of a default out
/// of the inferred bodies is that of the literal, or that of its parameter.
#[allow(clippy::too_many_arguments)]
pub fn inherited_default(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: Option<&CoreTypes>,
    outline: &OutlineTypes,
    bodies: Option<&crate::resolved::BodyTypes>,
    f: FunctionElementId,
    i: usize,
) -> Option<(FunctionElementId, usize)> {
    let mut chain = chain_to_default(program, interner, f, i)?;
    let (owner, index) = chain.pop()?;
    if chain.is_empty() {
        return Some((owner, index));
    }
    let core = core?;
    let written = declaration(program, owner)?
        .parameters
        .get(index)?
        .default_value?;
    let type_of = |(f, i): (FunctionElementId, usize)| {
        Some(outline.functions.get(f.0 as usize)?.parameters.get(i)?.ty)
    };
    let FunctionRef::Constructor { unit, .. } = program.function(owner).node else {
        return None;
    };
    let inferred = bodies
        .and_then(|c| c.units.get(unit.0 as usize))
        .and_then(|u| u.get_type(written));
    let ty = match inferred {
        Some(t) => t,
        None => {
            let declared = type_of((owner, index))?;
            literal_type(program.unit(unit), written, declared, table, core).unwrap_or(declared)
        }
    };
    // Each constructor of the chain copies the default of the next one, and so
    // the type has to fit in all of them.
    for &p in &chain {
        let own = type_of(p)?;
        // Without the bodies of the owner's library the type may be unknown, as
        // when the LSP analyzes a single file: no false error.
        // An integer literal is `dynamic` only when it is already an error
        // (`inference::integers`).
        if inferred == Some(core.dynamic_)
            && (!table.for_compile || is_integer_literal(program.unit(unit), written))
        {
            continue;
        }
        let mut env = SubtypeEnv::new(table, &outline.hierarchy, core);
        if !is_subtype(ty, own, &mut env) {
            return None;
        }
    }
    Some((owner, index))
}

/// The type of the literal `e` of `unit` in a parameter of type `declared`.
fn literal_type(
    unit: &Unit,
    e: ast::ExprId,
    declared: TypeId,
    table: &TypeTable,
    core: &CoreTypes,
) -> Option<TypeId> {
    Some(match &unit.ast.expr(e).kind {
        ExprKind::Null => core.null,
        ExprKind::Bool(_) => core.bool_,
        ExprKind::Int(span)
            if is_double_context(declared, table, core)
                && (!table.for_compile
                    || crate::inference::exact_as_double(&unit.source[span.start..span.end])) =>
        {
            core.double
        }
        ExprKind::Int(_) => core.int,
        ExprKind::Double(_) => core.double,
        ExprKind::String(_) => core.string,
        _ => return None,
    })
}

/// `1`, `-1` or one of them in parentheses.
pub(crate) fn is_integer_literal(unit: &Unit, e: ast::ExprId) -> bool {
    match &unit.ast.expr(e).kind {
        ExprKind::Int(_) => true,
        ExprKind::Parenthesized(x)
        | ExprKind::Unary {
            op: ast::UnaryOp::Neg,
            operand: x,
        } => is_integer_literal(unit, *x),
        _ => false,
    }
}

/// `isDoubleContext`: `double`, `double?`, or `FutureOr` of one of them.
pub(crate) fn is_double_context(mut ty: TypeId, table: &TypeTable, core: &CoreTypes) -> bool {
    while let Type::FutureOr { arg, .. } = table.get(ty) {
        ty = *arg;
    }
    match (table.get(ty), table.get(core.double)) {
        (Type::Interface { class, .. }, Type::Interface { class: double, .. }) => class == double,
        _ => false,
    }
}
