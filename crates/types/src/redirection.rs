//! The written target of a redirecting factory (`factory C() = D.name;`).
//!
//! The parser reads the target as a type and only splits off the final
//! `.name` when a dot is left over: `D.name` arrives as the type `[D, name]`,
//! which may be either the type `name` from import prefix `D` or class `D`
//! and constructor `name` (the analyzer's `AstRewriter` decides by scope).
//! The two cannot coexist in the same scope
//! (`PREFIX_COLLIDES_WITH_TOP_LEVEL_MEMBER`), so the order of the attempts
//! does not change the result.

use dartforge_elements::model::{ClassId, Element, Program, UnitId};
use dartforge_frontend::ast;
use dartforge_intern::SymbolId;

use crate::resolve::OutlineTypes;
use crate::table::{Type, TypeTable};

/// The target class and the written constructor name (`None`: the unnamed
/// one).
pub fn class_and_constructor(
    program: &Program,
    unit: UnitId,
    r: &ast::RedirectTarget,
) -> Option<(ClassId, Option<ast::Name>)> {
    match element_and_constructor(program, unit, r)? {
        (Element::Class(c), constructor) => Some((c, constructor)),
        _ => None,
    }
}

/// [`class_and_constructor`], also through an alias (`= Alias.name`): the class
/// that it expands to.
pub fn aliased_class_and_constructor(
    program: &Program,
    outline: &OutlineTypes,
    table: &TypeTable,
    unit: UnitId,
    r: &ast::RedirectTarget,
) -> Option<(ClassId, Option<ast::Name>)> {
    match element_and_constructor(program, unit, r)? {
        (Element::Class(c), constructor) => Some((c, constructor)),
        (Element::Typedef(t), constructor) => {
            match table.get(outline.typedefs.get(t.0 as usize)?.target_type) {
                Type::Interface { class, .. } | Type::ExtensionType { decl: class, .. } => {
                    Some((*class, constructor))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// The prefix, when the target is written through an `import … deferred as p`
/// of the library (`factory C() = p.D;`): the constructor may only run with the
/// library of `p` loaded.
pub fn deferred_prefix(
    program: &Program,
    unit: UnitId,
    r: &ast::RedirectTarget,
) -> Option<SymbolId> {
    let ast::TypeKind::Named { name, .. } = &program.unit(unit).ast.ty(r.ty).kind else {
        return None;
    };
    let [p, n, ..] = &name[..] else {
        return None;
    };
    let library = program.library(program.unit(unit).library);
    let deferred = (library.imports.iter()).any(|i| i.deferred && i.prefix == Some(p.sym));
    (deferred
        && program
            .lookup_prefixed_in_unit(unit, p.sym, n.sym)
            .is_some())
    .then_some(p.sym)
}

fn element_and_constructor(
    program: &Program,
    unit: UnitId,
    r: &ast::RedirectTarget,
) -> Option<(Element, Option<ast::Name>)> {
    let ast::TypeKind::Named { name, .. } = &program.unit(unit).ast.ty(r.ty).kind else {
        return None;
    };
    let (b, constructor) = match (&name[..], r.constructor) {
        ([n], ctor) => (program.lookup_in_unit(unit, n.sym), ctor),
        ([p, n], None) => match program.lookup_prefixed_in_unit(unit, p.sym, n.sym) {
            Some(b) => (Some(b), None),
            None => (program.lookup_in_unit(unit, p.sym), Some(*n)),
        },
        ([p, n], ctor) => (program.lookup_prefixed_in_unit(unit, p.sym, n.sym), ctor),
        ([p, n, c], None) => (
            program.lookup_prefixed_in_unit(unit, p.sym, n.sym),
            Some(*c),
        ),
        _ => (None, None),
    };
    Some((b?.getter?, constructor))
}
