//! Type inference of bodies: expressions, statements, patterns and flow.
//!
//! Follows the inference specification (`references/dart-language/resources/
//! type-system/inference.md`), flow analysis (`flow-analysis.md`) and, where
//! the specification is silent, the official implementation
//! (`pkg/analyzer/lib/src/dart/resolver`,
//! `_fe_analyzer_shared/lib/src/type_inference`).
//!
//! Organization:
//!
//! * `corpo`: state of a body (locals, scopes, function context);
//! * `flow`: flow model: promotion, definite assignment, reachability;
//! * `membros`: member lookup (interface, statics, extensions);
//! * `expr`: expressions, with context (schema) downwards and type upwards;
//! * `chamadas`: invocations and type argument inference;
//! * `the_collections`: list, set and map literals;
//! * `funcoes`: bodies, function expressions and local functions;
//! * `instrucoes`: statements;
//! * `padroes`: patterns (Dart 3);
//! * `types`: type operations used by all (subtype, UP, flatten…).
//!
//! Top-level inference (untyped variables and fields) is on demand
//! (`BodyInferrer::variable_type`): whoever reads the variable triggers the
//! inference of the initializer, with cycle detection (`inference.md`,
//! "Top-level inference procedure").

mod body;
mod calls;
mod collections;
mod expr;
mod flow;
mod formals;
mod functions;
mod integers;
mod members;
mod non_promotion;
mod overrides;
mod patterns;
mod shorthands;
mod statements;
mod types;

pub use integers::{exact_as_double, integer_as_double};

use crate::resolved::{BodyTypes, UnitBodyTypes};
use crate::table::{CoreTypes, TypeId, TypeTable};
use body::Body;
use dartforge_diagnostics::{Diagnostic, Span};
use dartforge_elements::model::{
    ExtensionId, FunctionElementId, LibraryId, Program, UnitId, VariableId, VariableRef,
};
use dartforge_frontend::ast;
use dartforge_intern::{Interner, SymbolId};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// State of the top-level inference of a variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VarState {
    Pending,
    InProgress,
    Ready,
}

/// Frequently used symbols, resolved once.
pub(crate) struct Symbols {
    pub empty: Option<SymbolId>,
    pub call: Option<SymbolId>,
    pub new_: Option<SymbolId>,
    pub index: Option<SymbolId>,
    pub set_index: Option<SymbolId>,
    pub equal: Option<SymbolId>,
    pub unary_minus: Option<SymbolId>,
    pub til: Option<SymbolId>,
    pub remainder: Option<SymbolId>,
    pub clamp: Option<SymbolId>,
    pub this_: Option<SymbolId>,
}

impl Symbols {
    fn new(i: &Interner) -> Self {
        Self {
            empty: i.lookup(""),
            call: i.lookup("call"),
            new_: i.lookup("new"),
            index: i.lookup("[]"),
            set_index: i.lookup("[]="),
            equal: i.lookup("=="),
            unary_minus: i.lookup("unary-"),
            til: i.lookup("~"),
            remainder: i.lookup("remainder"),
            clamp: i.lookup("clamp"),
            this_: i.lookup("this"),
        }
    }
}

/// A body that can be inferred in isolation (see
/// [`BodyInferrer::only_bodies`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyRef {
    /// Top-level function, method, constructor, getter/setter or local function
    /// declared as an element.
    Function(FunctionElementId),
    /// The initializer of a top-level variable or of a field.
    Variable(VariableId),
}

/// The body that contains offset `pos` of unit `u`: the executable or
/// variable initializer whose node encloses it (the smallest).
pub fn body_at_offset(program: &Program, u: UnitId, pos: usize) -> Option<BodyRef> {
    use dartforge_elements::model::FunctionRef;
    let a = &program.unit(u).ast;
    let mut best: Option<(usize, BodyRef)> = None;
    // The unit's elements, in id order (as a walk of the whole arena).
    let index = program.index();
    let unit_functions = index
        .unit_functions
        .get(u.0 as usize)
        .map_or(&[][..], |l| &l[..]);
    let unit_variables = index
        .unit_variables
        .get(u.0 as usize)
        .map_or(&[][..], |l| &l[..]);
    for (i, fe) in unit_functions
        .iter()
        .map(|&e| (e.0 as usize, program.function(e)))
    {
        let span = match fe.node {
            FunctionRef::Function { unit, function } if unit == u => a.function(function).span,
            FunctionRef::Constructor { unit, member } if unit == u => a.member(member).span,
            _ => continue,
        };
        if span.start <= pos
            && pos <= span.end
            && best.is_none_or(|(t, _)| span.end - span.start < t)
        {
            best = Some((
                span.end - span.start,
                BodyRef::Function(FunctionElementId(i as u32)),
            ));
        }
    }
    for (i, v) in unit_variables
        .iter()
        .map(|&e| (e.0 as usize, program.variable(e)))
    {
        let span = match v.node {
            VariableRef::TopLevel { unit, decl, .. } if unit == u => a.decl(decl).span,
            VariableRef::Field { unit, member, .. } if unit == u => a.member(member).span,
            _ => continue,
        };
        if span.start <= pos
            && pos <= span.end
            && best.is_none_or(|(t, _)| span.end - span.start < t)
        {
            best = Some((
                span.end - span.start,
                BodyRef::Variable(VariableId(i as u32)),
            ));
        }
    }
    best.map(|(_, c)| c)
}

/// The bodies of unit `u`, in the order of full inference (variables, then
/// functions). With `all = false`, only the initializers of variables
/// without a written type that the sketch already inferred: what the
/// inference of a library whose bodies were not requested writes into this
/// unit's tables (on-demand top-level inference).
pub fn unit_bodies(
    program: &Program,
    outline: &crate::resolve::OutlineTypes,
    u: UnitId,
    all: bool,
) -> Vec<BodyRef> {
    use dartforge_elements::model::FunctionRef;
    let mut v = Vec::new();
    // The unit's variables and its library's functions (a synthetic function
    // has no node of its own), in id order, as a walk of the whole arena.
    let index = program.index();
    for (i, var) in index
        .unit_variables
        .get(u.0 as usize)
        .into_iter()
        .flatten()
        .map(|&e| (e.0 as usize, program.variable(e)))
    {
        let unit_id = match var.node {
            VariableRef::TopLevel { unit, .. }
            | VariableRef::Field { unit, .. }
            | VariableRef::EnumConstant { unit, .. }
            | VariableRef::Representation { unit, .. } => unit,
            VariableRef::None => continue,
        };
        if unit_id != u {
            continue;
        }
        let d = &outline.variables[i];
        if all || (d.declared_type.is_none() && d.inferred.is_some()) {
            v.push(BodyRef::Variable(VariableId(i as u32)));
        }
    }
    if !all {
        return v;
    }
    let library = program.unit(u).library;
    for (i, f) in index.library_functions[library.0 as usize]
        .iter()
        .map(|&e| (e.0 as usize, program.function(e)))
    {
        let its = match f.node {
            FunctionRef::Function { unit, .. } | FunctionRef::Constructor { unit, .. } => unit == u,
            // Synthetic ones (implicit constructor, field accessors): through the
            // class declaration or through the originating variable.
            FunctionRef::None => {
                f.class
                    .and_then(|c| program.class(c).decl)
                    .is_some_and(|d| d.unit == u && f.variable.is_none())
                    || f.variable.is_some_and(|x| match program.variable(x).node {
                        VariableRef::TopLevel { unit, .. }
                        | VariableRef::Field { unit, .. }
                        | VariableRef::EnumConstant { unit, .. }
                        | VariableRef::Representation { unit, .. } => unit == u,
                        VariableRef::None => false,
                    })
            }
        };
        if its {
            v.push(BodyRef::Function(FunctionElementId(i as u32)));
        }
    }
    v
}

/// The result of [`infer_bodies`].
pub struct InferredBodies {
    /// The unit's tables, filled by the requested bodies.
    pub tables: UnitBodyTypes,
    /// The diagnostics of those bodies.
    pub diagnostics: Vec<Diagnostic>,
    /// The scope captured by the probe, when requested and reached.
    pub scope: Option<crate::resolved::ProbedScope>,
}

/// Infers only `bodies` (all from unit `unit_id`) over a sketch and a type
/// table already populated by an earlier inference of the same program
/// (docs/LSP-ESPECIFICACAO.md §16.5, E1): the already inferred variable
/// types hold, field overrides were already completed (the sketch's list is
/// empty) and override inference already ran. With `metadata`, the unit's
/// annotations too (recreating the tables of a whole unit; completion does
/// not request them).
///
/// Invariant: for every body `c`, the tables and diagnostics of `c` are
/// those that full inference of the program gives `c`.
#[allow(clippy::too_many_arguments)]
pub fn infer_bodies(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &mut crate::resolve::OutlineTypes,
    unit_id: UnitId,
    bodies: &[BodyRef],
    metadata: bool,
    probe: Option<(UnitId, usize)>,
    record_locals: bool,
) -> InferredBodies {
    let mut inf =
        BodyInferrer::with_tables(program, interner, table, core, outline, Some(unit_id), None);
    inf.only_libraries = Some(HashSet::from([program.unit(unit_id).library.0]));
    inf.record_locals = record_locals;
    inf.scope_probe = probe;
    inf.use_retained_sketch();
    inf.note_formals();
    inf.complete_field_overrides();
    inf.infer_overrides();
    inf.complete_formals();
    for &c in bodies {
        match c {
            BodyRef::Variable(v) => inf.reinfer_variable(v),
            BodyRef::Function(f) => functions::infer_declared_function(&mut inf, f),
        }
    }
    if metadata {
        inf.current_unit = Some(unit_id);
        functions::infer_unit_metadata(&mut inf, unit_id);
    }
    InferredBodies {
        tables: std::mem::take(&mut inf.body_types.units[unit_id.0 as usize]),
        diagnostics: std::mem::take(&mut inf.diagnostics),
        scope: inf.probed_scope.take(),
    }
}

/// Infers the declarations of the SDK whose values the constants of the
/// libraries `of` read, into the tables of `bodies`, and records them in
/// [`BodyTypes::sdk_constants`]. `of` are libraries that `bodies` already has.
/// Nothing is reported: the SDK is not judged. Units of the SDK that have
/// their tables from an earlier inference are only recorded.
pub fn infer_sdk_constants(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &mut crate::resolve::OutlineTypes,
    bodies: &mut BodyTypes,
    of: &[LibraryId],
) {
    let mut citations =
        crate::const_eval::citations::Citations::of_sdk(program, interner, bodies, of);
    let mut pieces = citations.sdk_pieces(program);
    if pieces.is_empty() {
        return;
    }
    let sdk: Vec<LibraryId> = (0..program.libraries.len() as u32)
        .map(LibraryId)
        .filter(|&l| program.library(l).is_sdk)
        .collect();
    let ready: Vec<bool> = bodies.units.iter().map(|u| u.has_tables()).collect();
    let mut inf = BodyInferrer::with_tables(
        program,
        interner,
        table,
        core,
        outline,
        Some(UnitId(u32::MAX)),
        None,
    );
    std::mem::swap(&mut inf.body_types, bodies);
    inf.only_libraries = Some(sdk.iter().map(|l| l.0).collect());
    inf.record_locals = true;
    let mut started = false;
    while !pieces.is_empty() {
        for piece in pieces {
            if !inf.body_types.sdk_constants.insert(piece) {
                continue;
            }
            if unit_of_body(program, piece).is_none_or(|u| ready[u.0 as usize]) {
                continue;
            }
            if !started {
                started = true;
                inf.allocate_bodies_of(&sdk);
                inf.use_retained_sketch();
                inf.note_formals();
                inf.complete_field_overrides();
                inf.infer_overrides();
                inf.complete_formals();
            }
            match piece {
                BodyRef::Variable(v) => inf.reinfer_variable(v),
                BodyRef::Function(f) => functions::infer_declared_function(&mut inf, f),
            }
        }
        citations.follow_sdk(program, &inf.body_types);
        pieces = citations.sdk_pieces(program);
    }
    if started {
        let units = inf.body_types.units.iter().enumerate();
        let new = units.filter(|(i, u)| u.has_tables() && !ready[*i]);
        inf.body_types.sdk_constant_units = new.map(|(i, _)| i).collect();
    }
    std::mem::swap(&mut inf.body_types, bodies);
}

/// The unit in which `body` is written; `None` for a synthetic declaration.
fn unit_of_body(program: &Program, body: BodyRef) -> Option<UnitId> {
    use dartforge_elements::model::FunctionRef;
    match body {
        BodyRef::Variable(v) => match program.variable(v).node {
            VariableRef::TopLevel { unit, .. }
            | VariableRef::Field { unit, .. }
            | VariableRef::EnumConstant { unit, .. } => Some(unit),
            _ => None,
        },
        BodyRef::Function(f) => match program.function(f).node {
            FunctionRef::Function { unit, .. } | FunctionRef::Constructor { unit, .. } => {
                Some(unit)
            }
            _ => None,
        },
    }
}

/// What the inference passes over one program share when they run one after
/// the other (the analysis engine runs one pass per library): results that
/// do not depend on the pass. Without it, each pass recomputed the interfaces
/// of the classes it used, the types of the variables it read, the field promotability of every library it
/// touched and the extensions each library sees.
///
/// Only what is a function of the program, the outline and the type table is
/// kept: the class interfaces built after override inference without any
/// provisional member type or inference cycle, the variables already
/// inferred (a pass takes those of the other libraries as ready), the field
/// promotability ([`crate::field_promotion::compute`]) and the accessible
/// extensions.
#[derive(Default)]
pub struct SharedInference {
    interfaces: std::cell::RefCell<
        rustc_hash::FxHashMap<
            dartforge_elements::model::ClassId,
            Rc<crate::inheritance::Interface>,
        >,
    >,
    promotion: std::cell::RefCell<
        rustc_hash::FxHashMap<LibraryId, Rc<crate::field_promotion::LibraryPromotion>>,
    >,
    extensions: std::cell::RefCell<rustc_hash::FxHashMap<u32, Rc<[ExtensionId]>>>,
    /// The variables whose type some pass already inferred (the type is in the
    /// outline): a later pass over other libraries takes it as ready instead
    /// of inferring the initializer again.
    ready: std::cell::RefCell<Vec<VariableId>>,
    ready_mark: std::cell::RefCell<Vec<bool>>,
    /// Body tables of an earlier pass, made fresh again
    /// ([`SharedInference::recycle`]): a pass gives every unit of the
    /// program a table, and building them for each library's pass cost as
    /// much as inferring its bodies.
    spare: std::cell::RefCell<Vec<Vec<UnitBodyTypes>>>,
}

impl SharedInference {
    /// Forgets the interfaces of the classes, which a later pass builds again for
    /// the ones it asks for: those of a whole program are a quarter of what a
    /// resident session holds.
    pub fn forget_interfaces(&self) {
        self.interfaces.take();
    }

    /// Forgets what cites the functions and variables of `libraries`, declared
    /// again in `program` ([`dartforge_elements::redeclare`]). `seen_by`: the
    /// libraries that see them, whose classes may have their members.
    pub fn redeclared(&self, program: &Program, libraries: &[LibraryId], seen_by: &[LibraryId]) {
        let classes = &program.index().library_classes;
        let mut interfaces = self.interfaces.borrow_mut();
        let mut promotion = self.promotion.borrow_mut();
        for l in libraries.iter().chain(seen_by) {
            promotion.remove(l);
            for c in &classes[l.0 as usize] {
                interfaces.remove(c);
            }
        }
        // The new variables are not ready; those they replace are not read.
        self.ready_mark
            .borrow_mut()
            .resize(program.variables.len(), false);
    }

    /// Takes back the tables of a pass whose own units the caller already
    /// took: the written ones are made fresh again, and the next pass uses
    /// them instead of building new ones.
    pub fn recycle(&self, program: &Program, body: BodyTypes, fallback: TypeId) {
        let mut units = body.units;
        if units.len() != program.units.len() {
            return;
        }
        for (t, u) in units.iter_mut().zip(&program.units) {
            let sdk = program.library(u.library).is_sdk;
            let n = u.ast.exprs.len();
            let lazy = (!sdk && n > 0).then_some((n as u32, fallback));
            if !t.is_fresh(lazy) {
                *t = if sdk {
                    UnitBodyTypes::default()
                } else {
                    UnitBodyTypes::new(n, fallback)
                };
            }
        }
        self.spare.borrow_mut().push(units);
    }
}

/// Member name, candidate list and an optional pair of full extension descriptions.
type ExtensionAmbiguity = (String, String, Option<(String, String)>);

/// Body inference context for the whole program.
pub struct BodyInferrer<'a> {
    pub program: &'a Program,
    pub interner: &'a Interner,
    pub table: &'a mut TypeTable,
    pub core: &'a CoreTypes,
    pub outline: &'a mut crate::resolve::OutlineTypes,
    pub diagnostics: Vec<Diagnostic>,
    pub body_types: BodyTypes,
    /// Resident session: when `Some`, only the function bodies of these
    /// libraries are inferred; the others will not be re-emitted, and the
    /// emitter only consults the bodies of what it emits. Variable initializers
    /// are still inferred in all libraries, because the inferred type of a
    /// variable (`var x = 1;`) is read by whoever uses it.
    pub only_libraries: Option<HashSet<u32>>,
    /// [`Self::only_libraries`] by library index, made when the inference
    /// starts.
    only_mask: Vec<bool>,
    /// Incremental inference (LSP completion): when `Some`, only these bodies
    /// (functions/methods/constructors and variable initializers) are inferred;
    /// the types of top-level variables they read are still on demand. Unit
    /// metadata is not visited.
    pub only_bodies: Option<HashSet<BodyRef>>,
    vars_state: Vec<VarState>,
    /// The constructors whose signature waits for the type of a field, with the
    /// index of the parameters (`formals`).
    pending_formals: HashMap<FunctionElementId, Vec<usize>>,
    /// Initializers already visited for the side tables.
    visited_initializer: Vec<bool>,
    extensions: HashMap<u32, Rc<[ExtensionId]>>,
    pub(crate) sym: Symbols,
    /// Depth of nested top-level inferences (stack protection).
    top_depth: u32,
    /// Auxiliary parameters (E, K, V) for collection literal inference.
    pub(crate) collection_params_cache: Option<[crate::table::TypeParamId; 3]>,
    /// New parameters, per class, for constructor inference.
    pub(crate) constructor_params: HashMap<u32, Vec<crate::table::TypeParamId>>,
    /// The `FieldPromotability` of each library already consulted.
    pub(crate) promotion_by_library:
        HashMap<LibraryId, std::rc::Rc<crate::field_promotion::LibraryPromotion>>,
    /// The `whyNotPromoted` of each reference read (local or property) that has
    /// some reason: `ty -> motivo`, in the order of the flow's map.
    pub(crate) non_promotions:
        HashMap<(UnitId, ast::ExprId), Vec<(TypeId, flow::NonPromotionReason)>>,
    /// Refined context of the arguments of `clamp`/`remainder` for the next
    /// invocation.
    pub(crate) pending_numeric_context: Option<TypeId>,
    /// The `errorEntity` of the next generic invocation (where the
    /// `COULD_NOT_INFER` goes) and the names of the target's positional
    /// parameters (for the message); only whoever knows the target sets them.
    pub(crate) inference_entity: Option<Span>,
    /// Parameters whose written type does not resolve (`InvalidType` in the
    /// analyzer), by unit and name offset: reading them has the recovery type.
    pub(crate) invalid_locals: HashSet<(UnitId, usize)>,
    pub(crate) positional_names: Option<Vec<String>>,
    /// Target of the next arity check (`calls::verify_arity`): the name
    /// cited in `NOT_ENOUGH_POSITIONAL_ARGUMENTS_NAME_*` and the range of
    /// `MISSING_REQUIRED_ARGUMENT`; only whoever knows the call sets it.
    pub(crate) arity_target: Option<calls::ArityTarget>,
    /// The next [`calls::invoke`] is that of an implicit `call`: the invoked
    /// function has an interface type, and `_checkInvocationTypeArguments`
    /// (`type_arguments_verifier.dart`) does not check the bounds of the written
    /// type arguments (the generic type is not a `FunctionType`).
    pub(crate) implicit_call: bool,
    /// Unit of each diagnostic (parallel to `diagnostics`), for whoever needs
    /// the file (tools; the LSP).
    pub warning_units: Vec<Option<UnitId>>,
    /// Unit of the body being inferred.
    pub(crate) current_unit: Option<UnitId>,
    /// Types of the spreads of a spreads-only `{…}`, already inferred without a
    /// context to decide between set and map (the visit of the elements reuses
    /// them instead of inferring again).
    pub(crate) inferred_spreads: HashMap<dartforge_frontend::ast::ExprId, TypeId>,
    /// The type of each spread after the literal's visit, for the shape from the
    /// elements (`collections::literal`).
    pub(crate) visited_spreads: HashMap<dartforge_frontend::ast::ExprId, TypeId>,
    /// LSP: records in [`UnitBodyTypes::local_declarations`] the declaration
    /// of each referenced local (rename, references). Off in the compiler, which
    /// does not pay for the table.
    pub record_locals: bool,
    /// LSP (completion): the simple identifier at `(unit_id, offset do name)`
    /// has its lexical scope captured in [`BodyInferrer::probed_scope`] when
    /// inference goes through it.
    pub scope_probe: Option<(UnitId, usize)>,
    /// The scope captured by [`BodyInferrer::scope_probe`].
    pub probed_scope: Option<crate::resolved::ProbedScope>,
    /// The context of the next resolved annotation (read and cleared by
    /// `resolve_annotation`).
    pub(crate) type_context: crate::resolve::TypeContext,
    /// The body's locals visible in the annotation being resolved (see
    /// [`Body::visible_locals`](body::Body::visible_locals)).
    pub(crate) locals_as_type: HashMap<SymbolId, (Span, bool)>,
    /// The class and the extension whose members are in scope in the
    /// annotation.
    pub(crate) type_container: (
        Option<dartforge_elements::model::ClassId>,
        Option<ExtensionId>,
    ),
    /// Extension ambiguity of the last member lookup: `(name, list)`.
    pub(crate) extension_ambiguity: Option<ExtensionAmbiguity>,
    /// The annotation being resolved is in a static method or field.
    pub(crate) in_static_member: bool,
    /// The `InheritanceManager3` (the classes' interfaces), with the types of
    /// the fields inferred on demand.
    pub(crate) inheritance: crate::inheritance::InheritanceManager,
    /// The parents of the expressions of each unit, on demand (the rules that
    /// depend on a node's syntactic place).
    parents: HashMap<UnitId, Rc<dartforge_frontend::parents::Parents>>,
    /// `_inferring` of top-level inference: the variables whose initializer is
    /// being inferred, in order.
    variable_stack: Vec<VariableId>,
    /// The variables in an inference cycle (`dependencyCycle`): the type is
    /// `dynamic`, and the report was already made.
    in_cycle: HashSet<VariableId>,
    /// When looking up what an untyped field overrides, its class: the fields
    /// declared in it are not typed when building the interface
    /// ([`crate::inheritance::Provider::member_type`]).
    pub(crate) declared_untyped: Option<dartforge_elements::model::ClassId>,
    /// Some interface in the cache was built with an untyped field.
    pub(crate) provisional_inheritance: bool,
    /// How many times [`Self::provisional_inheritance`] was set: an interface
    /// built while it did not change has no provisional member type.
    pub(crate) provisional_events: u64,
    /// The part of [`Self::provisional_events`] that comes from the fields of
    /// [`Self::declared_untyped`] (the rest is another kind of provisional
    /// type: a field in progress, a lookup during top-level inference, a cycle).
    pub(crate) untyped_events: u64,
    /// The interfaces built for the override inference of the previous
    /// untyped field of a class, provisional only in that class's own fields:
    /// they serve the class's next field while no other provisional type
    /// appeared (a class with many untyped fields stays linear).
    pub(crate) overlay_cache: Option<(
        dartforge_elements::model::ClassId,
        u64,
        crate::inheritance::InheritanceManager,
    )>,
    /// The results shared with the other passes over the program.
    pub(crate) shared: Option<&'a SharedInference>,
    /// The interfaces may be read from and written to [`Self::shared`] (or
    /// [`Self::settled`]): after override inference (before it, member types
    /// still change).
    pub(crate) share_interfaces: bool,
    /// Without [`Self::shared`]: the interfaces without a provisional member
    /// type, which stay when a lookup with one empties [`Self::inheritance`].
    /// Built again after each such lookup, they were half of the inference of
    /// a program with many untyped fields.
    pub(crate) settled: rustc_hash::FxHashMap<
        dartforge_elements::model::ClassId,
        Rc<crate::inheritance::Interface>,
    >,
    /// The name (without the `=`) looked up in the interface during a top-level
    /// inference: fields not yet inferred with another name stay provisional
    /// ([`crate::inheritance::Provider::member_type`]).
    pub(crate) lookup_name: Option<SymbolId>,
}

/// Extensions accessible in a library (see
/// `BodyInferrer::accessible_extensions`, which caches this).
pub fn accessible_extensions_of(program: &Program, lib: LibraryId) -> Vec<ExtensionId> {
    let l = program.library(lib);
    let mut v: Vec<ExtensionId> = Vec::new();
    fn the_push(e: ExtensionId, v: &mut Vec<ExtensionId>) {
        if !v.contains(&e) {
            v.push(e);
        }
    }
    for (i, e) in program.extensions.iter().enumerate() {
        if e.library == lib {
            the_push(ExtensionId(i as u32), &mut v);
        }
    }
    // The scope also brings the implicit `dart:core` (which is not a
    // directive).
    let mut names: Vec<(&SymbolId, &dartforge_elements::model::Binding)> = l.scope.iter().collect();
    names.sort_by_key(|(s, _)| s.as_u32());
    for (_, b) in names {
        if let Some(dartforge_elements::model::Element::Extension(e)) = b.getter {
            the_push(e, &mut v);
        }
    }
    for import in l.imports.iter().filter(|i| !i.deferred) {
        let exported = &program.library(import.library).exported;
        let mut names: Vec<_> = exported
            .iter()
            .filter(|(s, _)| {
                import.combinators.iter().all(|c| match c {
                    ast::Combinator::Show(ns) => ns.iter().any(|n| n.sym == **s),
                    ast::Combinator::Hide(ns) => !ns.iter().any(|n| n.sym == **s),
                })
            })
            .collect();
        names.sort_by_key(|(s, _)| s.as_u32());
        for (_, b) in names {
            if let Some(dartforge_elements::model::Element::Extension(e)) = b.getter {
                the_push(e, &mut v);
            }
        }
    }
    v
}

/// The extensions accessible in `lib` (the library's own and those the
/// imports bring in, `BodyInferrer::accessible_extensions`) that apply to
/// `recv`, with the inferred type arguments (the analyzer's `applicableTo`,
/// used by completion: `InstanceExtensionMembersOperation` and the extension
/// members of `DeclarationHelper`). The receiver is taken as is: the caller
/// already promoted it to non-nullable (`promoteToNonNull`).
pub fn applicable_extensions(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &mut crate::resolve::OutlineTypes,
    lib: LibraryId,
    recv: TypeId,
) -> Vec<(ExtensionId, Vec<TypeId>)> {
    // Without body tables: only applicability is consulted.
    let mut inf = BodyInferrer::with_tables(
        program,
        interner,
        table,
        core,
        outline,
        Some(UnitId(u32::MAX)),
        None,
    );
    let exts = inf.accessible_extensions(lib);
    exts.iter()
        .filter_map(|&e| inf.applicable_extension(e, recv).map(|a| (e, a)))
        .collect()
}

/// Like [`applicable_extensions`], for a given list of extensions (those of
/// the `exportNamespace` of a library not yet imported,
/// `addNotImportedExtensionMethods`).
pub fn applicable_extensions_among(
    program: &Program,
    interner: &Interner,
    table: &mut TypeTable,
    core: &CoreTypes,
    outline: &mut crate::resolve::OutlineTypes,
    candidates: &[ExtensionId],
    recv: TypeId,
) -> Vec<(ExtensionId, Vec<TypeId>)> {
    let mut inf = BodyInferrer::with_tables(
        program,
        interner,
        table,
        core,
        outline,
        Some(UnitId(u32::MAX)),
        None,
    );
    candidates
        .iter()
        .filter_map(|&e| inf.applicable_extension(e, recv).map(|a| (e, a)))
        .collect()
}

impl<'a> BodyInferrer<'a> {
    pub fn new(
        program: &'a Program,
        interner: &'a Interner,
        table: &'a mut TypeTable,
        core: &'a CoreTypes,
        outline: &'a mut crate::resolve::OutlineTypes,
    ) -> Self {
        Self::with_tables(program, interner, table, core, outline, None, None)
    }

    /// Like [`BodyInferrer::new`], for a pass that shares what does not
    /// depend on it with the others (`shared`), and takes their spare tables
    /// ([`SharedInference::recycle`]).
    pub fn new_shared(
        program: &'a Program,
        interner: &'a Interner,
        table: &'a mut TypeTable,
        core: &'a CoreTypes,
        outline: &'a mut crate::resolve::OutlineTypes,
        shared: &'a SharedInference,
    ) -> Self {
        let spare = shared.spare.borrow_mut().pop();
        let mut inferrer = Self::with_tables(program, interner, table, core, outline, None, spare);
        inferrer.shared = Some(shared);
        inferrer
    }

    /// Like [`BodyInferrer::new`]; with `only = Some(u)`, only unit `u` has tables
    /// (the inference of isolated bodies, [`infer_bodies`]).
    fn with_tables(
        program: &'a Program,
        interner: &'a Interner,
        table: &'a mut TypeTable,
        core: &'a CoreTypes,
        outline: &'a mut crate::resolve::OutlineTypes,
        only: Option<UnitId>,
        spare: Option<Vec<UnitBodyTypes>>,
    ) -> Self {
        let mut units = match spare {
            Some(v) if v.len() == program.units.len() && only.is_none() => v,
            _ => Vec::with_capacity(program.units.len()),
        };
        // The tree of a unit may be another one since its spare table was made.
        for (t, u) in units.iter_mut().zip(&program.units) {
            if t.expression_count() != u.ast.exprs.len() && !program.library(u.library).is_sdk {
                *t = UnitBodyTypes::new(u.ast.exprs.len(), core.dynamic_);
            }
        }
        for (ui, u) in program.units.iter().enumerate().skip(units.len()) {
            // SDK units do not get body inference: an empty table
            // (`get_type`/`get_resolved` return `None`, `set_*` ignore).
            let allocate = match only {
                Some(s) => s.0 as usize == ui,
                None => !program.library(u.library).is_sdk,
            };
            if allocate {
                units.push(UnitBodyTypes::new(u.ast.exprs.len(), core.dynamic_));
            } else {
                units.push(UnitBodyTypes::default());
            }
        }
        let nvars = program.variables.len();
        Self {
            program,
            interner,
            table,
            core,
            outline,
            diagnostics: Vec::new(),
            body_types: BodyTypes {
                units,
                used_extensions: std::collections::HashSet::new(),
                sdk_constants: std::collections::HashSet::new(),
                sdk_constant_units: Vec::new(),
            },
            only_libraries: None,
            only_mask: Vec::new(),
            only_bodies: None,
            vars_state: vec![VarState::Pending; nvars],
            pending_formals: HashMap::new(),
            visited_initializer: vec![false; nvars],
            extensions: HashMap::new(),
            sym: Symbols::new(interner),
            top_depth: 0,
            collection_params_cache: None,
            constructor_params: HashMap::new(),
            promotion_by_library: HashMap::new(),
            non_promotions: HashMap::new(),
            pending_numeric_context: None,
            inference_entity: None,
            invalid_locals: HashSet::new(),
            positional_names: None,
            arity_target: None,
            implicit_call: false,
            warning_units: Vec::new(),
            current_unit: None,
            inheritance: crate::inheritance::InheritanceManager::default(),
            declared_untyped: None,
            provisional_inheritance: false,
            provisional_events: 0,
            untyped_events: 0,
            overlay_cache: None,
            shared: None,
            share_interfaces: false,
            settled: rustc_hash::FxHashMap::default(),
            lookup_name: None,
            parents: HashMap::new(),
            variable_stack: Vec::new(),
            in_cycle: HashSet::new(),
            inferred_spreads: HashMap::new(),
            visited_spreads: HashMap::new(),
            record_locals: false,
            scope_probe: None,
            probed_scope: None,
            type_context: crate::resolve::TypeContext::Normal,
            locals_as_type: HashMap::new(),
            type_container: (None, None),
            extension_ambiguity: None,
            in_static_member: false,
        }
    }

    /// Gives body tables to the SDK units of the libraries `libs` (which `new`
    /// leaves empty): the LSP's reference search infers the SDK bodies that
    /// cite the searched name (docs/LSP-ESPECIFICACAO.md §11.9 B).
    pub fn allocate_bodies_of(&mut self, libs: &[LibraryId]) {
        for (i, u) in self.program.units.iter().enumerate() {
            if libs.contains(&u.library)
                && self.program.library(u.library).is_sdk
                && !self.body_types.units[i].has_tables()
            {
                self.body_types.units[i] =
                    UnitBodyTypes::new(u.ast.exprs.len(), self.core.dynamic_);
            }
        }
    }

    /// The variable types already inferred in the sketch hold (a sketch retained
    /// from an earlier inference of the same program, docs/LSP-ESPECIFICACAO.md
    /// §16.5): their state starts ready, and only the requested ones are
    /// reinferred.
    fn use_retained_sketch(&mut self) {
        for (i, d) in self.outline.variables.iter().enumerate() {
            if d.declared_type.is_none() && d.inferred.is_some() {
                self.vars_state[i] = VarState::Ready;
            }
        }
    }

    /// The initializer of `vid` again, for the unit's tables: with a written
    /// type, the visit; without, the top-level inference, keeping the sketch's
    /// type (an untyped variable's initializer is a signature: in a body-class
    /// swap it did not change; in completion's speculative swap, the new type is
    /// not recorded).
    fn reinfer_variable(&mut self, vid: VariableId) {
        let d = &self.outline.variables[vid.0 as usize];
        if d.declared_type.is_some() {
            self.visit_initializer(vid);
            return;
        }
        let before = d.inferred;
        self.vars_state[vid.0 as usize] = VarState::Pending;
        let t = self.variable_type(vid);
        if let Some(a) = before
            && a != t
        {
            self.outline.variables[vid.0 as usize].inferred = Some(a);
            self.sync_accessors(vid, a);
        }
    }

    /// Entry point: infers variable initializers and bodies.
    pub fn infer_all(self) -> (BodyTypes, Vec<Diagnostic>) {
        let (b, d, _) = self.infer_all_with_units();
        (b, d)
    }

    /// Like [`BodyInferrer::infer_all`], with the unit of each diagnostic.
    pub fn infer_all_with_units(mut self) -> (BodyTypes, Vec<Diagnostic>, Vec<Option<UnitId>>) {
        self.infer_everything();
        self.offer_ready_variables();
        self.note_unfit_private_members();
        (self.body_types, self.diagnostics, self.warning_units)
    }

    /// [`crate::resolve::OutlineTypes::unfit_private_members`], for the
    /// compilers. Of every class, not only of those of the libraries inferred:
    /// a development session writes the library of the member again without
    /// inferring that of the class.
    fn note_unfit_private_members(&mut self) {
        if !self.table.for_compile {
            return;
        }
        let repeated = self.outline.repeated_private_names.take();
        let repeated = repeated.unwrap_or_else(|| {
            crate::override_checks::repeated_private_names(
                self.program,
                self.interner,
                self.outline,
            )
        });
        self.outline.unfit_private_members = crate::override_checks::unfit_private_members(
            self.program,
            self.interner,
            self.table,
            self.core,
            self.outline,
            &repeated,
        );
        self.outline.repeated_private_names = Some(repeated);
    }

    /// With [`Self::shared`]: the variables of libraries outside this pass
    /// that an earlier pass inferred start ready (their type is the outline's).
    fn take_ready_variables(&mut self) {
        let Some(shared) = self.shared else { return };
        for &v in shared.ready.borrow().iter() {
            let lib = self.program.variable(v).library;
            if !self.infer_bodies_of(lib) && self.vars_state[v.0 as usize] == VarState::Pending {
                self.vars_state[v.0 as usize] = VarState::Ready;
            }
        }
    }

    /// With [`Self::shared`]: records the variables this pass inferred.
    fn offer_ready_variables(&self) {
        let Some(shared) = self.shared else { return };
        let mut mark = shared.ready_mark.borrow_mut();
        if mark.len() != self.vars_state.len() {
            *mark = vec![false; self.vars_state.len()];
            shared.ready.borrow_mut().clear();
        }
        let mut ready = shared.ready.borrow_mut();
        for (i, s) in self.vars_state.iter().enumerate() {
            if *s == VarState::Ready && !mark[i] && !self.in_cycle.contains(&VariableId(i as u32)) {
                mark[i] = true;
                ready.push(VariableId(i as u32));
            }
        }
    }

    /// Like [`BodyInferrer::infer_all`], also returning the scope captured by
    /// [`BodyInferrer::scope_probe`] (LSP completion).
    pub fn infer_all_with_probe(
        mut self,
    ) -> (
        BodyTypes,
        Vec<Diagnostic>,
        Option<crate::resolved::ProbedScope>,
    ) {
        self.infer_everything();
        (self.body_types, self.diagnostics, self.probed_scope)
    }

    /// Infers initializers, bodies and metadata, filling the tables.
    fn infer_everything(&mut self) {
        // [`Self::infer_bodies_of`] is asked for every element of the program
        // on each pass: a mask by library instead of hashing.
        self.only_mask = match &self.only_libraries {
            Some(s) => {
                let mut m = vec![false; self.program.libraries.len()];
                for &l in s {
                    if let Some(x) = m.get_mut(l as usize) {
                        *x = true;
                    }
                }
                m
            }
            None => Vec::new(),
        };
        // SDK libraries requested explicitly (the native backend compiles the
        // SDK from source) get side tables like the user's.
        if let Some(requested) = self.only_libraries.clone() {
            for (ui, u) in self.program.units.iter().enumerate() {
                if self.program.library(u.library).is_sdk && requested.contains(&u.library.0) {
                    self.body_types.units[ui] =
                        UnitBodyTypes::new(u.ast.exprs.len(), self.core.dynamic_);
                }
            }
        }
        self.note_formals();
        self.complete_field_overrides();
        // `_performOverrideInference`: the combined signature of the overridden
        // members in the omitted types of instance members.
        self.infer_overrides();
        self.share_interfaces = true;
        self.take_ready_variables();
        if let Some(bodies) = self.only_bodies.clone() {
            self.complete_formals();
            for c in bodies {
                match c {
                    BodyRef::Variable(vid) => {
                        self.variable_type(vid);
                        self.visit_initializer(vid);
                    }
                    BodyRef::Function(f) => functions::infer_declared_function(self, f),
                }
            }
            return;
        }
        // With a request, only the requested libraries' elements, through the
        // program's index (in id order, like the walks below).
        if let Some(requested) = &self.only_libraries {
            let index = self.program.index();
            let mut libs: Vec<u32> = requested
                .iter()
                .copied()
                .filter(|&l| (l as usize) < self.program.libraries.len())
                .collect();
            libs.sort_unstable();
            let mut vars: Vec<VariableId> = libs
                .iter()
                .flat_map(|&l| index.library_variables[l as usize].iter().copied())
                .collect();
            let mut funcs: Vec<FunctionElementId> = libs
                .iter()
                .flat_map(|&l| index.library_functions[l as usize].iter().copied())
                .collect();
            if libs.len() > 1 {
                vars.sort_unstable();
                funcs.sort_unstable();
            }
            for vid in vars {
                self.variable_type(vid);
                self.visit_initializer(vid);
            }
            self.complete_formals();
            for f in funcs {
                functions::infer_declared_function(self, f);
            }
            for ui in 0..self.program.units.len() {
                let lib = self.program.units[ui].library;
                if !self.infer_bodies_of(lib) {
                    continue;
                }
                self.current_unit = Some(UnitId(ui as u32));
                functions::infer_unit_metadata(self, UnitId(ui as u32));
            }
            return;
        }
        for v in 0..self.program.variables.len() {
            let vid = VariableId(v as u32);
            // Resident session: variables of libraries that will not be re-emitted
            // are only inferred on demand (whoever reads them asks for the type).
            let lib = self.program.variable(vid).library;
            if !self.infer_bodies_of(lib) {
                continue;
            }
            self.variable_type(vid);
            self.visit_initializer(vid);
        }
        self.complete_formals();
        for f in 0..self.program.functions.len() {
            let lib = self.program.functions[f].library;
            if !self.infer_bodies_of(lib) {
                continue;
            }
            functions::infer_declared_function(self, FunctionElementId(f as u32));
        }
        for ui in 0..self.program.units.len() {
            let lib = self.program.units[ui].library;
            if !self.infer_bodies_of(lib) {
                continue;
            }
            self.current_unit = Some(UnitId(ui as u32));
            functions::infer_unit_metadata(self, UnitId(ui as u32));
        }
    }

    /// The bodies of `lib` are inferred: the requested ones, when there is a
    /// request (including the SDK's); otherwise all except the SDK's.
    pub(crate) fn infer_bodies_of(&self, lib: LibraryId) -> bool {
        match &self.only_libraries {
            Some(_) if self.only_mask.len() == self.program.libraries.len() => {
                self.only_mask[lib.0 as usize]
            }
            Some(s) => s.contains(&lib.0),
            None => !self.program.library(lib).is_sdk,
        }
    }

    /// Type of a top-level variable or field, inferring the initializer on
    /// demand when the type was omitted.
    pub(crate) fn variable_type(&mut self, vid: VariableId) -> TypeId {
        let d = &self.outline.variables[vid.0 as usize];
        if let Some(t) = d.declared_type {
            return t;
        }
        match self.vars_state[vid.0 as usize] {
            VarState::Ready => return d.inferred.unwrap_or(self.core.dynamic_),
            // Inference cycle: `TopLevelInference` (`top_level_inference.dart:228-240`).
            VarState::InProgress => {
                self.inference_cycle(vid);
                return self.core.dynamic_;
            }
            VarState::Pending => {}
        }
        if self.top_depth > 200 {
            return self.core.dynamic_;
        }
        self.vars_state[vid.0 as usize] = VarState::InProgress;
        self.top_depth += 1;
        let diags_before = self.diagnostics.len();
        let saved_unit = self.current_unit;
        self.variable_stack.push(vid);
        let t = functions::infer_untyped_variable_type(self, vid);
        self.variable_stack.pop();
        // In a cycle, the type already became `dynamic` (the initializer's result
        // does not count).
        let t = if self.in_cycle.contains(&vid) {
            self.core.dynamic_
        } else {
            t
        };
        self.current_unit = saved_unit;
        // On-demand inference of a variable whose bodies were not requested
        // (SDK, a library not re-emitted): its warnings do not belong to this
        // request.
        if !self.infer_bodies_of(self.program.variable(vid).library) {
            self.diagnostics.truncate(diags_before);
            self.warning_units.truncate(diags_before);
        }
        self.top_depth -= 1;
        self.outline.variables[vid.0 as usize].inferred = Some(t);
        self.vars_state[vid.0 as usize] = VarState::Ready;
        self.visited_initializer[vid.0 as usize] = true;
        self.sync_accessors(vid, t);
        t
    }

    /// The cycle found when the type of `vid` is requested again: the variables
    /// on the stack from it onward, still being inferred, become `dynamic` and
    /// report `TOP_LEVEL_CYCLE` (`ResolverVisitor._checkTopLevelCycle`,
    /// `resolver.dart:4009-4030`, only the non-`const` ones) at the name, with
    /// the names in the cycle in order.
    fn inference_cycle(&mut self, vid: VariableId) {
        // An interface built across a cycle is not shared with other passes.
        self.provisional_events += 1;
        let Some(start) = self.variable_stack.iter().position(|&v| v == vid) else {
            return;
        };
        let cycle: Vec<VariableId> = self.variable_stack[start..]
            .iter()
            .copied()
            .filter(|v| !self.in_cycle.contains(v))
            .collect();
        if cycle.is_empty() {
            return;
        }
        let mut names: Vec<String> = self.variable_stack[start..]
            .iter()
            .map(|&v| {
                self.interner
                    .resolve(self.program.variable(v).name)
                    .to_string()
            })
            .collect();
        names.sort();
        let list = names.join(", ");
        let saved_unit = self.current_unit;
        for v in cycle {
            self.in_cycle.insert(v);
            let var = self.program.variable(v);
            if var.const_ {
                continue;
            }
            let (unit, span) = match var.node {
                VariableRef::TopLevel { unit, decl, index } => {
                    match &self.program.unit(unit).ast.decl(decl).kind {
                        ast::DeclKind::Variables(l) => match l.variables.get(index) {
                            Some(x) => (unit, x.name.span),
                            None => continue,
                        },
                        _ => continue,
                    }
                }
                VariableRef::Field {
                    unit,
                    member,
                    index,
                } => match &self.program.unit(unit).ast.member(member).kind {
                    ast::MemberKind::Field(l) => match l.variables.get(index) {
                        Some(x) => (unit, x.name.span),
                        None => continue,
                    },
                    _ => continue,
                },
                _ => continue,
            };
            let name = self.interner.resolve(var.name).to_string();
            self.current_unit = Some(unit);
            self.warning_with_code(
                dartforge_diagnostics::codes::compile_time_error::TOP_LEVEL_CYCLE,
                span,
                &[&name, &list],
            );
        }
        self.current_unit = saved_unit;
    }

    /// Override inference over a field without a written type: the overriding
    /// getter (return) or setter (parameter) that omitted the type inherits the
    /// inferred type of the overridden field, instantiated in the overrider's
    /// class.
    fn complete_field_overrides(&mut self) {
        let pending = std::mem::take(&mut self.outline.field_overrides);
        for p in &pending {
            let t = self.variable_type(p.field);
            let subst: HashMap<_, _> = p.subst.iter().copied().collect();
            let t = crate::ops::substitute(t, &subst, self.table);
            let fd = &mut self.outline.functions[p.function.0 as usize];
            match p.parameter {
                None => fd.return_type = t,
                Some(i) => match fd.parameters.get_mut(i) {
                    Some(par) => par.ty = t,
                    None => continue,
                },
            }
            let fd = &self.outline.functions[p.function.0 as usize];
            let (mut pos, mut opt, mut the_named) = (Vec::new(), Vec::new(), Vec::new());
            for par in fd.parameters.iter() {
                match par.kind {
                    ast::ParameterKind::Required => pos.push(par.ty),
                    ast::ParameterKind::Optional => opt.push(par.ty),
                    ast::ParameterKind::Named => {
                        if let Some(n) = par.external_name {
                            the_named.push((n, par.ty, par.required));
                        }
                    }
                }
            }
            let sig = self.table.intern(crate::table::Type::Function {
                type_params: fd.type_params.clone(),
                ret: fd.return_type,
                positional: pos.into_boxed_slice(),
                optional: opt.into_boxed_slice(),
                named: the_named.into_boxed_slice(),
                nullable: false,
            });
            self.outline.functions[p.function.0 as usize].signature = sig;
        }
        self.outline.field_overrides = pending;
    }

    /// The variable's implicit accessors get the inferred type.
    fn sync_accessors(&mut self, vid: VariableId, t: TypeId) {
        let v = self.program.variable(vid);
        if let Some(g) = v.getter {
            let sig = self.table.intern(crate::table::Type::Function {
                type_params: Box::new([]),
                ret: t,
                positional: Box::new([]),
                optional: Box::new([]),
                named: Box::new([]),
                nullable: false,
            });
            let fd = &mut self.outline.functions[g.0 as usize];
            fd.return_type = t;
            fd.signature = sig;
        }
        if let Some(s) = v.setter {
            let sig = self.table.intern(crate::table::Type::Function {
                type_params: Box::new([]),
                ret: self.core.void_,
                positional: Box::new([t]),
                optional: Box::new([]),
                named: Box::new([]),
                nullable: false,
            });
            let fd = &mut self.outline.functions[s.0 as usize];
            fd.signature = sig;
            if let Some(p) = fd.parameters.first_mut() {
                p.ty = t;
            }
        }
    }

    /// Visits (once) the initializer of a variable with a written type, to fill
    /// the side tables of its expressions.
    fn visit_initializer(&mut self, vid: VariableId) {
        if self.visited_initializer[vid.0 as usize] {
            return;
        }
        self.visited_initializer[vid.0 as usize] = true;
        let v = self.program.variable(vid);
        if !self.infer_bodies_of(v.library) {
            return;
        }
        let Some(declared) = self.outline.variables[vid.0 as usize].declared_type else {
            return;
        };
        if let Some((unit, init)) = self.initializer(vid) {
            let mut cx = Body::to_variable(self, vid, unit);
            let t = expr::infer(self, &mut cx, init, declared);
            expr::verify_assignable_expr(
                self,
                &cx,
                init,
                t,
                declared,
                crate::codes::INVALID_ASSIGNMENT.template,
            );
        }
    }

    /// The non-`late` field initializers of a class with a primary constructor
    /// (Dart 3.13) are evaluated in the scope of its parameters (spec, "primary
    /// initializer scope"): a parameter shadows whatever is outside the class.
    /// The default values were already inferred in the constructor itself.
    pub(crate) fn declare_primary_parameters(
        &mut self,
        cx: &mut Body,
        c: dartforge_elements::model::ClassId,
    ) {
        let Some(d) = self.program.class(c).decl else {
            return;
        };
        let ast_unit = &self.program.unit(d.unit).ast;
        let primary = match &ast_unit.decl(d.decl).kind {
            ast::DeclKind::Class(cd) => cd.primary_constructor,
            ast::DeclKind::Enum(ed) => ed.primary_constructor,
            _ => None,
        };
        let Some(mem) = primary else { return };
        let ast::MemberKind::Constructor(k) = &ast_unit.member(mem).kind else {
            return;
        };
        let Some(f) = self
            .program
            .constructor_of_member(d.unit, mem)
            .map(|x| x.0 as usize)
        else {
            return;
        };
        let types: Vec<TypeId> = self.outline.functions[f]
            .parameters
            .iter()
            .map(|p| p.ty)
            .collect();
        cx.push_scope();
        for (i, p) in k.parameters.iter().enumerate() {
            let Some(n) = &p.name else { continue };
            let ty = types.get(i).copied().unwrap_or(self.core.dynamic_);
            let id = expr::declare_local(
                self,
                cx,
                body::Local {
                    name: n.sym,
                    ty,
                    final_: p.final_,
                    late: false,
                    const_: false,
                    offset: n.span.start,
                    local_function: false,
                },
                true,
            );
            cx.primary_parameters.insert(id);
        }
    }

    /// `(unit_id, expressão)` of a variable's initializer, if any.
    pub(crate) fn initializer(&self, vid: VariableId) -> Option<(UnitId, ast::ExprId)> {
        match self.program.variable(vid).node {
            VariableRef::TopLevel { unit, decl, index } => {
                match &self.program.unit(unit).ast.decl(decl).kind {
                    ast::DeclKind::Variables(vl) => {
                        vl.variables.get(index)?.initializer.map(|e| (unit, e))
                    }
                    _ => None,
                }
            }
            VariableRef::Field {
                unit,
                member,
                index,
            } => match &self.program.unit(unit).ast.member(member).kind {
                ast::MemberKind::Field(vl) => {
                    vl.variables.get(index)?.initializer.map(|e| (unit, e))
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// Extensions accessible in a library: those declared in it (including
    /// unnamed ones) and those that a non-deferred import brings into its
    /// namespace (with or without a prefix, after `show`/`hide`). As in the
    /// extensions specification, the name does not need to be visible in scope:
    /// two imported `IterableExtension`s (`package:collection`'s and the
    /// analyzer's own) conflict as names, but both stay implicitly applicable.
    pub(crate) fn accessible_extensions(&mut self, lib: LibraryId) -> Rc<[ExtensionId]> {
        if let Some(e) = self.extensions.get(&lib.0) {
            return e.clone();
        }
        if let Some(e) = self
            .shared
            .and_then(|s| s.extensions.borrow().get(&lib.0).cloned())
        {
            self.extensions.insert(lib.0, e.clone());
            return e;
        }
        let v = accessible_extensions_of(self.program, lib);
        let rc: Rc<[ExtensionId]> = v.into();
        self.extensions.insert(lib.0, rc.clone());
        if let Some(s) = self.shared {
            s.extensions.borrow_mut().insert(lib.0, rc.clone());
        }
        rc
    }

    // ---------------------------------------------------------------
    // Diagnostics
    // ---------------------------------------------------------------

    /// The syntactic parent of expression `e` of unit `u`.
    pub(crate) fn parent_of(
        &mut self,
        u: UnitId,
        e: ast::ExprId,
    ) -> dartforge_frontend::parents::Parent {
        let program = self.program;
        let parents = self
            .parents
            .entry(u)
            .or_insert_with(|| Rc::new(crate::typed_lints::unit_parents(program, u)))
            .clone();
        parents.parent(e)
    }

    pub(crate) fn warning(&mut self, msg: String, span: Span) {
        self.diagnostics.push(Diagnostic::new(msg, span));
        self.warning_units.push(self.current_unit);
    }

    /// Use without a null check of a potentially nullable receiver (`code`,
    /// one of the `UNCHECKED_…_OF_NULLABLE_VALUE`); with a receiver of type
    /// `Null`, it is `INVALID_USE_OF_NULL_VALUE` (without arguments), at the
    /// same place.
    pub(crate) fn null_warning(
        &mut self,
        recv: TypeId,
        code: dartforge_diagnostics::Code,
        span: Span,
        args: &[&str],
    ) {
        // `Never?` is not `Null` for the analyzer (it is `NeverType` with `?`).
        let nullable_never = matches!(
            self.table.decoration(recv),
            Some(crate::table::DisplayDecoration::NeverNullable)
        );
        if matches!(self.table.get(recv), crate::table::Type::Null) && !nullable_never {
            self.warning_with_code(
                dartforge_diagnostics::codes::compile_time_error::INVALID_USE_OF_NULL_VALUE,
                span,
                &[],
            );
        } else {
            self.warning_with_code(code, span, args);
        }
    }

    /// A warning already with the analyzer's code, the official message and the
    /// arguments (the T1 design): the parity bridge leaves it as is.
    pub(crate) fn warning_with_code(
        &mut self,
        code: dartforge_diagnostics::Code,
        span: Span,
        args: &[&str],
    ) {
        self.diagnostics
            .push(Diagnostic::with_code(code, span, args.iter().copied()));
        self.warning_units.push(self.current_unit);
    }

    /// A warning with a code and context messages (`DiagnosticFactory`):
    /// `(file, intervalo, text)`, the file when it is not the warning's.
    pub(crate) fn warning_with_context(
        &mut self,
        code: dartforge_diagnostics::Code,
        span: Span,
        args: &[&str],
        context: Vec<(Option<String>, Span, String)>,
    ) {
        let mut d = Diagnostic::with_code(code, span, args.iter().copied());
        d.context
            .extend(context.into_iter().map(|(file, span, message)| {
                dartforge_diagnostics::ContextMessage {
                    file: file.map(Into::into),
                    span,
                    message: message.into(),
                }
            }));
        self.diagnostics.push(d);
        self.warning_units.push(self.current_unit);
    }

    /// A warning with a code whose arguments go together through the
    /// `ErrorReporter`'s conversion ([`crate::display::Displayer::arguments`],
    /// T7): the types come out with aliases, and two types of the same report
    /// with the same text get the `(where X is defined in …)`.
    pub(crate) fn warning_with_args(
        &mut self,
        code: dartforge_diagnostics::Code,
        span: Span,
        args: &[crate::display::Arg<'_>],
    ) {
        let (texts, context) = {
            let displayer = crate::display::Displayer {
                table: &*self.table,
                interner: self.interner,
                program: self.program,
            };
            displayer.arguments_and_context(args)
        };
        let mut d = Diagnostic::with_code(code, span, texts);
        d.context.extend(context);
        self.diagnostics.push(d);
        self.warning_units.push(self.current_unit);
    }

    pub(crate) fn span_expr(&self, unit: UnitId, e: ast::ExprId) -> Span {
        self.program.unit(unit).ast.expr(e).span
    }

    /// Assignability diagnostic: `dynamic` is assignable to everything (implicit
    /// cast); an object with `call` to a function type too.
    pub(crate) fn verify_assignable(
        &mut self,
        of: TypeId,
        for_: TypeId,
        span: Span,
        template: &str,
    ) {
        if self.assignable(of, for_) {
            return;
        }
        // Codes with types in their arguments go through the `ErrorReporter`'s
        // conversion (aliases and the `(where C is defined in …)`
        // disambiguation of two types with the same name).
        use crate::display::Arg;
        use dartforge_diagnostics::codes::compile_time_error as c;
        if template == crate::codes::INVALID_ASSIGNMENT.template {
            self.warning_with_args(
                c::INVALID_ASSIGNMENT,
                span,
                &[Arg::Type_(of), Arg::Type_(for_)],
            );
            return;
        }
        if template == crate::codes::ARGUMENT_TYPE_NOT_ASSIGNABLE.template {
            self.warning_with_args(
                c::ARGUMENT_TYPE_NOT_ASSIGNABLE,
                span,
                &[Arg::Type_(of), Arg::Type_(for_), Arg::Text("".into())],
            );
            return;
        }
        let msg = format!(
            "{}: '{}' is not assignable to '{}'",
            template,
            self.table.format(of, self.interner, self.program),
            self.table.format(for_, self.interner, self.program)
        );
        self.warning(msg, span);
    }
}
