//! Constant evaluation and verification like analyzer 6.11
//! (`src/dart/constant/`): [`value`] (`value.dart`), [`evaluation`]
//! (`evaluation.dart`), [`potential`] (`potentially_constant.dart`) and
//! [`verifier`] (`constant_verifier.dart`).
//!
//! Runs after body inference, over its side tables (static types and
//! resolutions): [`verify`] gives the diagnostics of a library.

pub mod citations;
pub mod cycles;
mod double_text;
pub mod evaluation;
pub mod exhaustiveness;
pub mod graph;
pub mod potential;
mod replay;
mod unevaluated;
pub mod value;
pub mod verifier;

use crate::resolve::OutlineTypes;
use crate::resolved::{BodyTypes, Resolved};
use crate::table::{CoreTypes, TypeTable};
use dartforge_diagnostics::Diagnostic;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElement, FunctionKind, FunctionRef, LibraryId, Program,
    UnitId, VariableId,
};
use dartforge_intern::{Interner, SymbolId};
use std::collections::HashSet;

pub(crate) use evaluation::forwards_const;
pub use exhaustiveness::WitnessPart;
pub use verifier::CODES;

/// What the dot shorthand `.name` reads in the declaration `k` of its context, as
/// `k.name` is resolved: inference records `k` alone.
pub(crate) fn shorthand_member(
    program: &Program,
    interner: &Interner,
    k: ClassId,
    name: SymbolId,
) -> Option<Resolved> {
    if let Some(v) = static_variable(program, k, name) {
        return Some(Resolved::Element(Element::Variable(v)));
    }
    if let Some(&f) = program.class(k).static_members.get(&name) {
        return Some(Resolved::Element(Element::Function(f)));
    }
    let key = match interner.resolve(name) {
        "new" => interner.lookup("")?,
        _ => name,
    };
    let (constructor, owner) = program.constructor_or_forwarded(k, key)?;
    Some(if owner == k {
        Resolved::Constructor(constructor)
    } else {
        Resolved::ForwardedConstructor {
            application: k,
            constructor,
        }
    })
}

/// The constant `name` of the enum `k`, or the static field `name` of `k`.
fn static_variable(program: &Program, k: ClassId, name: SymbolId) -> Option<VariableId> {
    let k = program.class(k);
    (k.enum_constants.iter().chain(k.fields.iter()).copied()).find(|&v| {
        let var = program.variable(v);
        var.name == name && var.static_
    })
}

/// The enum's list is its only synthetic static const getter.
pub(crate) fn enum_values_owner(program: &Program, f: &FunctionElement) -> Option<ClassId> {
    if f.kind == FunctionKind::Getter && f.static_ && f.const_ && f.node == FunctionRef::None {
        f.class
            .filter(|&k| program.class(k).kind == ClassKind::Enum)
    } else {
        None
    }
}

/// The witnesses with parts of the non-exhaustive `switch`es of library
/// `lib`, by (unit, offset of the `switch`): the `diagnostic.data` that
/// `AddMissingSwitchCases` reads. Runs the constant verifier only for that
/// (the diagnostics are discarded).
#[allow(clippy::too_many_arguments)]
pub fn switch_witnesses(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    body: &BodyTypes,
    the_inferred: &HashSet<LibraryId>,
    lib: LibraryId,
) -> std::collections::HashMap<(UnitId, usize), Vec<Vec<WitnessPart>>> {
    let mut m =
        evaluation::Engine::new(program, interner, table, core, outline, body, the_inferred);
    m.witnesses = Some(std::collections::HashMap::new());
    let _ = verifier::the_verify(&mut m, lib);
    m.witnesses.take().unwrap_or_default()
}

/// The constant errors of the libraries `libs`. `the_inferred` are the
/// libraries whose bodies `body` has (the others are treated as opaque:
/// their constant values are unknown).
#[allow(clippy::too_many_arguments)]
pub fn verify(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    body: &BodyTypes,
    the_inferred: &HashSet<LibraryId>,
    libs: &[LibraryId],
) -> Vec<(UnitId, Diagnostic)> {
    if table.for_compile {
        return verify_program(
            program,
            interner,
            table,
            core,
            outline,
            body,
            the_inferred,
            libs,
        )
        .0;
    }
    verify_with_crashes(
        program,
        interner,
        table,
        core,
        outline,
        body,
        the_inferred,
        libs,
    )
    .0
}

/// [`verify`] for a compiler, and whether the analyzer's graph has a cycle. Then the
/// errors are those of the front end, which accepts a cycle that ends ([`replay`]): they
/// depend on every library of the user, and any of them may have one. `the_inferred`
/// has to have them all.
#[allow(clippy::too_many_arguments)]
pub fn verify_program(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    body: &BodyTypes,
    the_inferred: &HashSet<LibraryId>,
    libs: &[LibraryId],
) -> (Vec<(UnitId, Diagnostic)>, bool) {
    let mut m =
        evaluation::Engine::new(program, interner, table, core, outline, body, the_inferred);
    let mut out = Vec::new();
    for &lib in libs {
        out.extend(verifier::the_verify(&mut m, lib));
    }
    if !m.table.for_compile || !m.graph.has_cycle() {
        return (out, false);
    }
    drop(m);
    let mut m =
        evaluation::Engine::new(program, interner, table, core, outline, body, the_inferred);
    let mut out = replay::run(&mut m);
    for &lib in libs {
        out.extend(verifier::verify_without_graph(&mut m, lib));
    }
    (out, true)
}

/// [`verify`], with the libraries on which analyzer 3.6.2 throws
/// (exhaustiveness over a type parameter without a `defaultType`,
/// `exhaustiveness.dart:771`): their `LibraryAnalyzer` fails entirely and
/// the caller discards the diagnostics of their files.
#[allow(clippy::too_many_arguments)]
pub fn verify_with_crashes(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &OutlineTypes,
    body: &BodyTypes,
    the_inferred: &HashSet<LibraryId>,
    libs: &[LibraryId],
) -> (Vec<(UnitId, Diagnostic)>, Vec<LibraryId>) {
    let mut m =
        evaluation::Engine::new(program, interner, table, core, outline, body, the_inferred);
    let mut out = Vec::new();
    let mut broken = Vec::new();
    for &lib in libs {
        m.analyzer_break = false;
        out.extend(verifier::the_verify(&mut m, lib));
        if m.analyzer_break
            && program.library_reference(lib) == dartforge_diagnostics::AnalyzerReference::V3_6
        {
            broken.push(lib);
        }
    }
    (out, broken)
}

/// The user libraries whose constants the bodies of `of` cite (a `const`
/// variable, a `const` constructor) and that are not in `inferred`, in the
/// program's order. Whoever evaluates the constants of some libraries infers
/// those too (and the ones they cite): without their bodies their values are
/// unknown, and an error that depends on one is missed.
pub fn cited_libraries(
    program: &Program,
    bodies: &BodyTypes,
    of: &[LibraryId],
    inferred: &HashSet<LibraryId>,
) -> Vec<LibraryId> {
    use crate::resolved::{MemberRef, Resolved};
    use dartforge_elements::model::Element;
    let mut new = std::collections::BTreeSet::new();
    for &lib in of {
        for &u in &program.library(lib).units {
            let Some(b) = bodies.units.get(u.0 as usize) else {
                continue;
            };
            for i in 0..program.unit(u).ast.exprs.len() {
                let e = dartforge_frontend::ast::ExprId(i as u32);
                let target = match b.get_resolved(e) {
                    Some(Resolved::Element(Element::Variable(v)))
                    | Some(Resolved::Member {
                        member: MemberRef::Variable(v),
                        ..
                    }) => {
                        let var = program.variable(*v);
                        var.const_.then_some(var.library)
                    }
                    Some(Resolved::Element(Element::Function(f)))
                    | Some(Resolved::Member {
                        member: MemberRef::Function(f),
                        ..
                    }) => match program.function(*f).variable {
                        Some(v) if program.variable(v).const_ => Some(program.variable(v).library),
                        _ => None,
                    },
                    Some(Resolved::Constructor(f)) => {
                        let fe = program.function(*f);
                        fe.const_.then_some(fe.library)
                    }
                    _ => None,
                };
                if let Some(l) = target
                    && !inferred.contains(&l)
                    && !program.library(l).uri.starts_with("dart:")
                {
                    new.insert(l.0);
                }
            }
        }
    }
    new.into_iter().map(LibraryId).collect()
}
