//! # dartforge-types — The DartForge type system
//!
//! Implementation of the hash-consed structural representation of Dart 3 types,
//! resolution of type annotations in program outlines, the transitive closure of
//! the hierarchy of instantiated supertypes, strict algorithmic subtyping following
//! the normative rules (`subtyping.md`), and the core type operations.
//!
//! ## Memory discipline (docs/FRONTEND-ARQUITETURA.md §2)
//!
//! - **Hash-consing**: Every structurally equal instance shares the same [`TypeId`].
//! - **No cyclic pointer graphs**: Using `Rc<RefCell<...>>` is forbidden. Relations
//!   are kept through compact [`TypeId`] and [`TypeParamId`] indices.
//! - **Side tables**: Resolution results live in external structures indexed by
//!   element IDs ([`OutlineTypes`]), preserving the immutability of the AST.
//! - **Memory tracking**: The [`TypeTable`] continuously computes its `payload_bytes`
//!   for LSP plateau monitoring and compiler measurements.

pub mod a_main;
pub mod alias_rename;
pub mod annotations;
pub mod best_practices;
pub mod bound_checks;
pub mod bounds;
pub mod coded;
pub mod codes;
pub mod const_eval;
pub mod constant;
pub mod constraints;
pub mod display;
pub mod dump;
pub mod evaluated;
pub mod extension_types;
pub mod field_promotion;
pub mod hierarchy;
pub mod inference;
pub mod inheritance;
pub mod js_annotations;
pub mod js_export;
pub mod js_interop_verifier;
pub mod ops;
pub mod optimization_annotations;
pub mod override_checks;
pub mod parameters;
pub mod phase_access;
pub mod phase_catch_error;
pub mod phase_deprecated;
pub mod phase_do_not_store;
pub mod phase_ffi;
pub mod phase_generics;
pub mod phase_inheritance;
pub mod phase_literal;
pub mod phase_mixins;
pub mod phase_override;
pub mod phase_required;
pub mod phase_result;
pub mod phase_sdk;
pub mod phase_strict;
pub mod phase_super;
pub mod phase_unused;
pub mod raw_cycles;
pub mod redirection;
pub mod resolve;
pub mod resolved;
pub mod scope;
/// The `typedef` that reaches itself (`TypeAliasSelfReferenceFinder`).
pub mod self_reference;
pub mod subtyping;
pub mod super_parameters;
pub mod table;
pub mod typed_lints;
pub mod typed_lints2;
pub mod typed_lints3;
pub mod typed_lints4;
pub mod typed_lints5;
pub mod typed_lints6;
pub mod typed_lints7;
pub mod typed_lints8;
pub mod typed_lints9;
pub mod variance;

pub use codes::*;
pub use constant::{ConstValue, ConstantEvaluator};
pub use constraints::GenericInferrer;
pub use hierarchy::{ClassHierarchy, ClassHierarchyData, build_class_hierarchy};
pub use inference::{
    BodyInferrer, BodyRef, InferredBodies, SharedInference, applicable_extensions,
    applicable_extensions_among, body_at_offset, infer_bodies, unit_bodies,
};
pub use ops::{erase_extension_type, glb, lub, non_nullable, normalize, nullable, substitute};
pub use resolve::{
    ClassTypeData, ExtensionTypeData, FunctionTypeData, OutlineResolver, OutlineTypes,
    ParameterTypeData, TypedefTypeData, VariableTypeData,
};
pub use resolved::{
    BodyTypes, LocalId, MemberRef, ProbedScope, Resolved, UnitBodyTypes, VisibleLocal,
};
pub use scope::ordered_supertypes;
pub use subtyping::{SubtypeEnv, is_subtype};
pub use table::{
    CoreTypes, Type, TypeId, TypeParamId, TypeParamOwner, TypeParameterData, TypeTable, Variance,
};

use dartforge_diagnostics::Diagnostic;
use dartforge_elements::model::Program;
use dartforge_intern::Interner;

/// Entry point for resolving the outline type annotations of a [`Program`].
///
/// Resolves all written annotations of classes, functions, variables and typedefs,
/// instantiates the transitive class hierarchy, and returns the side tables
/// ([`OutlineTypes`]) and the accumulated diagnostics.
pub fn resolve_outline(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
) -> (OutlineTypes, Vec<Diagnostic>) {
    let resolver = OutlineResolver::new(program, interner, table, core);
    resolver.resolve_all()
}

/// Like [`resolve_outline`], with the unit (file) of each diagnostic, in the
/// same order: a caller analyzing several files at once does not need to
/// guess the file from the range (two files may have the same one).
pub fn resolve_outline_with_units(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
) -> (
    OutlineTypes,
    Vec<Diagnostic>,
    Vec<dartforge_elements::model::UnitId>,
) {
    OutlineResolver::new(program, interner, table, core).resolve_all_with_units()
}

/// Drops from `table` every type that neither `outline` nor `core` reaches
/// (nor the type parameters' bounds), and renumbers what they hold: the
/// resident's table, kept across loads over a cut, would otherwise keep the
/// outlines of every earlier load. `outline` is what stays (cut with
/// `OutlineTypes::truncate`).
pub fn collect_types(table: &mut TypeTable, outline: &mut OutlineTypes, core: &mut CoreTypes) {
    let mut roots: Vec<TypeId> = Vec::new();
    outline.for_each_type(&mut |t| roots.push(*t));
    core.for_each_type(&mut |t| roots.push(*t));
    let remap = table.collect(roots);
    outline.for_each_type(&mut |t| *t = remap.get(*t));
    core.for_each_type(&mut |t| *t = remap.get(*t));
}

/// [`collect_types`] for an `outline` cut at `at` (`OutlineTypes::truncate`):
/// the type parameters of the elements after `at`, and those of generic
/// function types no kept type has, leave the table too, and their slots
/// serve the next ones ([`TypeTable::collect_dropping`]). Without it, the
/// resident's table grows with every load over the cut by the parameters of
/// what the load resolves again.
///
/// The collection walks the whole table, so it runs only when the loads
/// since the last one left enough behind ([`TypeTable::collection_due`]);
/// each load records its cut ([`TypeTable::note_reload`]), and the
/// collection drops the parameters of every load it covers.
pub fn collect_types_at(
    table: &mut TypeTable,
    outline: &mut OutlineTypes,
    core: &mut CoreTypes,
    at: &dartforge_elements::frozen::Checkpoint,
) {
    table.note_reload([at.classes, at.extensions, at.typedefs, at.functions]);
    if !table.collection_due() {
        return;
    }
    let mut roots: Vec<TypeId> = Vec::new();
    outline.for_each_type(&mut |t| roots.push(*t));
    core.for_each_type(&mut |t| roots.push(*t));
    let remap = table.collect_reloaded(roots);
    outline.for_each_type(&mut |t| *t = remap.get(*t));
    core.for_each_type(&mut |t| *t = remap.get(*t));
}

/// Like [`resolve_outline_with_units`], resolving only the elements after
/// `at` over `prefix`, the outline an earlier resolution with the same `table`
/// gave a program with the same libraries before `at` (which depend on
/// nothing after it: the frozen prefix of `program`, or a later group start,
/// `Program::groups`). The diagnostics are those of the elements after `at`.
/// The override inference of the next body inference runs from `at` on
/// (`OutlineTypes::overrides_from`) when it already ran over `prefix` (a body
/// inference mutates the outline in place, and the inference reports nothing
/// of its own): the classes before `at` keep the types it gave them.
/// Otherwise (an analysis stopped before it), from the frozen prefix's end.
///
/// # Panics
///
/// When `program` has no frozen prefix.
pub fn resolve_outline_onto(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    prefix: OutlineTypes,
    at: dartforge_elements::frozen::Checkpoint,
) -> (
    OutlineTypes,
    Vec<Diagnostic>,
    Vec<dartforge_elements::model::UnitId>,
) {
    let frozen = program.frozen.expect("a program with a frozen prefix");
    let overrides_from = if prefix.inferred_overrides {
        at.classes
    } else {
        frozen.classes.min(at.classes)
    };
    let (outline, diags, units) =
        OutlineResolver::onto(program, interner, table, core, prefix, at).resolve_all_with_units();
    (
        OutlineTypes {
            overrides_from,
            ..outline
        },
        diags,
        units,
    )
}

/// The types of the functions and variables of `libraries`, declared again in
/// `program` after `fresh` ([`dartforge_elements::redeclare`]), over `outline`,
/// the one of the program before that. `trees`: the units whose tree is another
/// one, with the correspondence of their headers' annotations. Gives back the
/// diagnostics of these elements, each with its unit.
///
/// The override inference over the classes of `libraries` runs with the next body
/// inference.
#[allow(clippy::too_many_arguments)]
pub fn resolve_redeclared(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    mut outline: OutlineTypes,
    libraries: &[dartforge_elements::model::LibraryId],
    trees: &std::collections::HashMap<
        dartforge_elements::model::UnitId,
        dartforge_elements::incremental::TypeMap,
    >,
    fresh: dartforge_elements::redeclare::Fresh,
) -> (
    OutlineTypes,
    Vec<(dartforge_elements::model::UnitId, Diagnostic)>,
) {
    outline.detach(program, trees);
    let (mut outline, diagnostics, units) =
        OutlineResolver::redeclared(program, interner, table, core, outline, fresh);
    if outline.inferred_overrides {
        let classes = &program.index().library_classes;
        (outline.overrides_again)
            .extend((libraries.iter()).flat_map(|l| classes[l.0 as usize].iter().copied()));
    }
    (outline, units.into_iter().zip(diagnostics).collect())
}

/// Entry point for type inference and body resolution in a [`Program`].
///
/// Walks all bodies of functions, methods and initializers, filling the side tables
/// [`BodyTypes`] and resolving the types of expressions, members and lexical scopes.
pub fn infer_program_bodies(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &mut OutlineTypes,
) -> (BodyTypes, Vec<Diagnostic>) {
    let inferrer = BodyInferrer::new(program, interner, table, core, outline);
    inferrer.infer_all()
}

/// Like [`infer_library_bodies`], recording the declaration of the
/// local that each local read resolves to
/// (`UnitBodyTypes::local_declarations`), which the evaluation of local
/// constants uses ([`const_eval`]).
pub fn infer_library_bodies_with_locals(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &mut OutlineTypes,
    libraries: &[dartforge_elements::model::LibraryId],
) -> (BodyTypes, Vec<Diagnostic>) {
    let mut inferrer = BodyInferrer::new(program, interner, table, core, outline);
    inferrer.only_libraries = Some(libraries.iter().map(|l| l.0).collect());
    inferrer.record_locals = true;
    inferrer.infer_all()
}

/// Like [`infer_library_bodies`] (with `record_locals`, as in
/// [`infer_library_bodies_with_locals`]), with the unit of each
/// diagnostic, in the same order (`None` when no body is being inferred).
pub fn infer_library_bodies_with_units(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &mut OutlineTypes,
    libraries: &[dartforge_elements::model::LibraryId],
    record_locals: bool,
) -> (
    BodyTypes,
    Vec<Diagnostic>,
    Vec<Option<dartforge_elements::model::UnitId>>,
) {
    let mut inferrer = BodyInferrer::new(program, interner, table, core, outline);
    inferrer.only_libraries = Some(libraries.iter().map(|l| l.0).collect());
    inferrer.record_locals = record_locals;
    inferrer.infer_all_with_units()
}

/// Like [`infer_library_bodies_with_units`], sharing with the other passes
/// over the same program, table and outline what does not depend on the pass
/// ([`SharedInference`]): the engine's one-pass-per-library loop.
#[allow(clippy::too_many_arguments)]
pub fn infer_library_bodies_shared(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &mut OutlineTypes,
    libraries: &[dartforge_elements::model::LibraryId],
    record_locals: bool,
    shared: &SharedInference,
) -> (
    BodyTypes,
    Vec<Diagnostic>,
    Vec<Option<dartforge_elements::model::UnitId>>,
) {
    let mut inferrer = BodyInferrer::new_shared(program, interner, table, core, outline, shared);
    inferrer.only_libraries = Some(libraries.iter().map(|l| l.0).collect());
    inferrer.record_locals = record_locals;
    inferrer.infer_all_with_units()
}

/// Like [`infer_program_bodies`], inferring the bodies **only** of the given
/// libraries, including the SDK ones when requested (the native backend
/// compiles the SDK from source). Variables of the other libraries are
/// inferred on demand, when someone reads their type, without their
/// warnings.
pub fn infer_library_bodies(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &mut OutlineTypes,
    libraries: &[dartforge_elements::model::LibraryId],
) -> (BodyTypes, Vec<Diagnostic>) {
    let mut inferrer = BodyInferrer::new(program, interner, table, core, outline);
    inferrer.only_libraries = Some(libraries.iter().map(|l| l.0).collect());
    inferrer.infer_all()
}

/// Semantic static weak-reference declarations and calls.
pub mod static_weak_references;
