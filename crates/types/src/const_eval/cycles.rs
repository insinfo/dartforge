//! The constant cycles of a library, as the analyzer's `computeConstants`
//! finds them (`compute.dart:13-96`): the targets of `ConstantFinder`
//! (`utilities.dart:107-210`) and the loose dependencies of
//! `ConstantExpressionsDependenciesFinder` (`:20-101`), walked in order by
//! the walker of [`super::graph`], with the dependencies of
//! `computeDependencies` (`evaluation.dart:223-326`) and of `ReferenceFinder`
//! (`utilities.dart:214-273`).
//!
//! The graph only **finds the components** (docs/ANALYZER-ESPECIFICACAO.md
//! §G, T8.5): the value of each constant is still computed on demand by the
//! [`Engine`]. What comes out of here is who is in a cycle:
//!
//! * each variable of a component gets `recursive_compile_time_constant`
//!   at its name ([`State::variables_in_cycle`], [`State::locals_in_cycle`]);
//! * each constructor of a component stops being cycle-free
//!   ([`State::constructors_in_cycle`]): every creation through it is worth
//!   an unknown of the type, and the verifier reports
//!   `recursive_constant_constructor` at the name of the header's class.
//!
//! The walker's state (the node indices) persists across the libraries of a
//! single verification, as elements persist in the analyzer's session.
//! Elements of libraries whose bodies were not inferred count as already
//! evaluated: they do not become nodes.

use super::evaluation::Engine;
use super::graph::{Graph, Walker};
use crate::resolved::{MemberRef, Resolved};
use crate::table::Type;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionKind, FunctionRef, LibraryId, Program,
    UnitId, UnitRole, VariableId, VariableRef,
};
use dartforge_frontend::ast::{
    self, CollectionElement, DeclKind, ExprId, ExprKind, MemberKind, PatternId, PatternKind,
    StmtId, StmtKind,
};
use dartforge_intern::SymbolId;
use std::collections::{HashMap, HashSet};

/// A constant evaluation target (`ConstantEvaluationTarget`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    /// Top-level variable, field or enum constant.
    Var(VariableId),
    Ctor(FunctionElementId),
    /// Optional parameter (the analyzer's `DefaultFormalParameter`, with or
    /// without a default value): the unit, the start of the parameter and the
    /// default. A required parameter is always evaluated and does not become a
    /// target.
    Param(UnitId, usize, Option<ExprId>),
    /// Local constant: the unit and the name's offset.
    Local(UnitId, usize),
    /// Annotation: the index in `InstanceState::annotations`.
    Annot(u32),
    /// The synthetic `const` field `values` of an enum, whose initializer is the
    /// list of the constants (`LibraryBuilder.buildEnumChildren`): it depends on
    /// all of them, and `e1(values)` closes a cycle.
    Values(ClassId),
}

/// The program's declarations by tree node, built unit by unit when a unit is
/// first asked about (from `Program::index`, the unit's elements in id order:
/// a later element of the same node wins, as in a walk of the whole arena).
/// Building them for the whole program at each analysis cost a pass over every
/// variable, function and class (~180,000 on `new_sali`) for a batch of a few
/// libraries.
#[derive(Debug, Default)]
struct Indices {
    units: std::cell::RefCell<HashMap<UnitId, UnitIndices>>,
}

/// [`Indices`] of one unit.
#[derive(Debug, Default)]
struct UnitIndices {
    top: HashMap<(ast::DeclId, usize), VariableId>,
    fields: HashMap<(ast::MemberId, usize), VariableId>,
    constructors: HashMap<ast::MemberId, FunctionElementId>,
    classes: HashMap<ast::DeclId, ClassId>,
}

impl Indices {
    /// `f` over the indices of unit `u`, built on the first question.
    fn with<T>(&self, program: &Program, u: UnitId, f: impl FnOnce(&UnitIndices) -> T) -> T {
        let mut units = self.units.borrow_mut();
        let x = units.entry(u).or_insert_with(|| {
            let index = program.index();
            let mut x = UnitIndices::default();
            for &v in index.unit_variables.get(u.0 as usize).into_iter().flatten() {
                match program.variable(v).node {
                    VariableRef::TopLevel { unit, decl, index } if unit == u => {
                        x.top.insert((decl, index), v);
                    }
                    VariableRef::Field {
                        unit,
                        member,
                        index,
                    } if unit == u => {
                        x.fields.insert((member, index), v);
                    }
                    _ => {}
                }
            }
            for &f in index.unit_functions.get(u.0 as usize).into_iter().flatten() {
                if let FunctionRef::Constructor { unit, member } = program.function(f).node
                    && unit == u
                {
                    x.constructors.insert(member, f);
                }
            }
            let library = program.unit(u).library;
            for &c in &index.library_classes[library.0 as usize] {
                if let Some(d) = program.class(c).decl
                    && d.unit == u
                {
                    x.classes.insert(d.decl, c);
                }
            }
            x
        });
        f(x)
    }
}

/// What persists in the [`Engine`] across libraries.
#[derive(Debug, Default)]
pub struct State {
    walker: Walker,
    nodes: Vec<Target>,
    by_target: HashMap<Target, usize>,
    /// `isConstantEvaluated` of each node.
    evaluated: Vec<bool>,
    /// The dependencies of each annotation, computed when it is found (nothing
    /// depends on an annotation: it only starts walks).
    annotations: Vec<Vec<Target>>,
    indices: Indices,
    /// Constructors with `isCycleFree == false`.
    pub constructors_in_cycle: HashSet<FunctionElementId>,
    /// Variables whose result is the cycle's invalid value.
    pub variables_in_cycle: HashSet<VariableId>,
    /// Same, local constants (unit and name offset).
    pub locals_in_cycle: HashSet<(UnitId, usize)>,
}

impl State {
    /// Whether some constant is in a cycle.
    pub(super) fn has_cycle(&self) -> bool {
        !(self.constructors_in_cycle.is_empty()
            && self.variables_in_cycle.is_empty()
            && self.locals_in_cycle.is_empty())
    }

    /// The constructor declared in member `mid` of unit `u`.
    pub fn constructor_of(
        &self,
        program: &Program,
        u: UnitId,
        mid: ast::MemberId,
    ) -> Option<FunctionElementId> {
        self.indices
            .with(program, u, |x| x.constructors.get(&mid).copied())
    }
}

/// Finds the constant cycles of `lib` and stores them in `m.grafo`. Runs
/// before the verifier, which reads the result.
pub fn compute(m: &mut Engine<'_>, lib: LibraryId) {
    if !m.the_inferred.contains(&lib) {
        return;
    }
    let mut st = std::mem::take(&mut m.graph);
    let mut walker = std::mem::take(&mut st.walker);
    {
        let engine: &Engine<'_> = m;
        let program = engine.program;
        // The targets, unit by unit: those of `ConstantFinder` and then the
        // dependencies of the loose constant expressions.
        let mut order: Vec<Target> = Vec::new();
        for &u in &program.library(lib).units {
            if program.unit(u).role == UnitRole::Patch {
                continue;
            }
            let mut p = Walk::new(engine, &mut st, u, false);
            p.unit();
            let Walk { targets, loose, .. } = p;
            order.extend(targets);
            order.extend(loose);
        }
        let mut g = G {
            m: engine,
            st: &mut st,
        };
        for tgt in order {
            if let Some(no) = g.no(tgt) {
                walker.traverse(&mut g, no);
            }
        }
    }
    st.walker = walker;
    m.graph = st;
}

/// The written initializer of a top-level variable or a field.
pub(super) fn the_initializer(m: &Engine<'_>, v: VariableId) -> Option<(UnitId, ExprId)> {
    match m.program.variable(v).node {
        VariableRef::TopLevel { unit, decl, index } => match &m.ast(unit).decl(decl).kind {
            DeclKind::Variables(l) => l
                .variables
                .get(index)
                .and_then(|x| x.initializer)
                .map(|x| (unit, x)),
            _ => None,
        },
        VariableRef::Field {
            unit,
            member,
            index,
        } => match &m.ast(unit).member(member).kind {
            MemberKind::Field(l) => l
                .variables
                .get(index)
                .and_then(|x| x.initializer)
                .map(|x| (unit, x)),
            _ => None,
        },
        _ => None,
    }
}

/// The variable is a `ConstVariableElement`: `const`, an enum constant, or an
/// instance `final` of an enum or of a class with some `const` constructor
/// (`constFieldsForFinalInstance`). The others are always evaluated.
fn constant_element(m: &Engine<'_>, v: VariableId) -> bool {
    let program = m.program;
    let var = program.variable(v);
    if var.const_ || matches!(var.node, VariableRef::EnumConstant { .. }) {
        return true;
    }
    if !var.final_ || var.static_ {
        return false;
    }
    let Some(k) = var.class else { return false };
    let cls = program.class(k);
    match cls.kind {
        ClassKind::Enum => true,
        ClassKind::Class => cls
            .constructors
            .values()
            .any(|f| program.function(program.public(*f)).const_),
        _ => false,
    }
}

/// The declared superclass of `k`: the synthetic classes `S&M` of a `with`
/// clause do not count (the analyzer's `superclass` is `S`).
pub(super) fn declared_superclass(program: &Program, k: ClassId) -> Option<ClassId> {
    let mut sup = program.class(k).supertype_class?;
    while program.class(sup).kind == ClassKind::MixinApplication
        && program.class(sup).decl.is_none()
    {
        sup = program.class(sup).supertype_class?;
    }
    Some(sup)
}

// -- The graph -----------------------------------------------------------------

struct G<'p, 'a> {
    m: &'p Engine<'a>,
    st: &'p mut State,
}

impl<'a> G<'_, 'a> {
    /// The node of `tgt`; `None` when the element is from an opaque library
    /// (counts as evaluated).
    fn no(&mut self, tgt: Target) -> Option<usize> {
        let program = self.m.program;
        match tgt {
            Target::Var(v) if !self.m.the_inferred.contains(&program.variable(v).library) => {
                return None;
            }
            Target::Ctor(f) if !self.m.the_inferred.contains(&program.function(f).library) => {
                return None;
            }
            _ => {}
        }
        if let Some(&i) = self.st.by_target.get(&tgt) {
            return Some(i);
        }
        let always = match tgt {
            Target::Var(v) => !constant_element(self.m, v),
            _ => false,
        };
        let i = self.st.nodes.len();
        self.st.nodes.push(tgt);
        self.st.by_target.insert(tgt, i);
        self.st.evaluated.push(always);
        Some(i)
    }

    /// The `ReferenceFinder` over what `f` visits, in unit `u`.
    fn references(&mut self, u: UnitId, f: impl FnOnce(&mut Walk<'_, 'a>)) -> Vec<Target> {
        let mut p = Walk::new(self.m, &mut *self.st, u, true);
        f(&mut p);
        p.output
    }

    fn of_variable(&mut self, v: VariableId) -> Vec<Target> {
        let m = self.m;
        let program = m.program;
        let var = program.variable(v);
        if let VariableRef::EnumConstant { unit, decl, index } = var.node {
            let DeclKind::Enum(en) = &m.ast(unit).decl(decl).kind else {
                return Vec::new();
            };
            let Some(cst) = en.constants.get(index) else {
                return Vec::new();
            };
            // An enum called `values`, or a constant with the enum's name: the
            // error was already reported elsewhere.
            if m.interner.resolve(en.name.sym) == "values" || cst.name.sym == en.name.sym {
                return Vec::new();
            }
            let mut deps = Vec::new();
            if let Some(k) = var.class {
                // `a.new()` names the unnamed constructor.
                let written =
                    (cst.constructor.map(|n| n.sym)).filter(|&n| m.interner.resolve(n) != "new");
                let the_key = written.or_else(|| m.interner.lookup(""));
                match the_key.and_then(|c| program.class(k).constructors.get(&c).copied()) {
                    Some(g) if program.function(program.public(g)).const_ => {
                        deps.push(Target::Ctor(g));
                    }
                    // The constructor that is not written is no node of its own: what it
                    // depends on are the fields.
                    None if m.table.for_compile
                        && written.is_none()
                        && !program.has_generative_constructor(k) =>
                    {
                        deps.extend(initialized_fields(m, k));
                    }
                    _ => {}
                }
            }
            if let Some(args) = &cst.arguments {
                deps.extend(self.references(unit, |p| {
                    for x in args.args.iter() {
                        p.expr(x.value, true);
                    }
                }));
            }
            return deps;
        }
        match the_initializer(m, v) {
            Some((unit, init)) => self.references(unit, |p| p.expr(init, var.const_)),
            None => Vec::new(),
        }
    }

    fn of_constructor(&mut self, f: FunctionElementId) -> Vec<Target> {
        let m = self.m;
        let program = m.program;
        let public = program.function(program.public(f));
        if !public.const_ {
            return Vec::new();
        }
        let fe = program.function(f);
        let Some(cls) = fe.class else {
            return Vec::new();
        };
        let empty = m.interner.lookup("");
        let no = match fe.node {
            FunctionRef::Constructor { unit, member } => match &m.ast(unit).member(member).kind {
                MemberKind::Constructor(k) => Some((unit, k)),
                _ => None,
            },
            _ => None,
        };
        if public.factory || no.is_some_and(|(_, k)| k.factory) {
            // `getConstRedirectedConstructor`: only the `const` target of the
            // redirection; `dart:core`'s `Symbol` is an exception.
            let is_symbol = m.interner.resolve(program.class(cls).name) == "Symbol"
                && Some(fe.library) == m.core.core_library;
            if is_symbol {
                return Vec::new();
            }
            let tgt = no.and_then(|(unit, k)| redirection_target(m, unit, k));
            return match tgt {
                Some(g) if program.function(program.public(g)).const_ => vec![Target::Ctor(g)],
                _ => Vec::new(),
            };
        }
        let mut deps = Vec::new();
        let mut implicit_super = true;
        if let Some((unit, k)) = no {
            for init in k.initializers.iter() {
                match init {
                    ast::Initializer::Field { value, .. } => {
                        let value = *value;
                        deps.extend(self.references(unit, |p| p.expr(value, false)));
                    }
                    ast::Initializer::Assert {
                        condition, message, ..
                    } => {
                        let (condition, message) = (*condition, *message);
                        deps.extend(self.references(unit, |p| {
                            p.expr(condition, false);
                            if let Some(x) = message {
                                p.expr(x, false);
                            }
                        }));
                    }
                    ast::Initializer::Super {
                        constructor,
                        arguments,
                        ..
                    } => {
                        implicit_super = false;
                        // The target, `const` or not.
                        let the_key = constructor.map(|n| n.sym).or(empty);
                        let sup = program.class(cls).supertype_class;
                        if let Some(g) =
                            the_key.and_then(|c| sup.and_then(|s| constructor_run_by(m, s, c)))
                        {
                            deps.push(Target::Ctor(g));
                        }
                        deps.extend(self.references(unit, |p| {
                            for x in arguments.args.iter() {
                                p.expr(x.value, false);
                            }
                        }));
                    }
                    ast::Initializer::Redirect {
                        constructor,
                        arguments,
                        ..
                    } => {
                        implicit_super = false;
                        let the_key = constructor.map(|n| n.sym).or(empty);
                        if let Some(g) =
                            the_key.and_then(|c| program.class(cls).constructors.get(&c).copied())
                        {
                            deps.push(Target::Ctor(g));
                        }
                        deps.extend(self.references(unit, |p| {
                            for x in arguments.args.iter() {
                                p.expr(x.value, false);
                            }
                        }));
                    }
                }
            }
        }
        if implicit_super {
            // Without a written `super(...)`/`this(...)`: the superclass's unnamed
            // constructor, if it is `const` and the superclass is not `Object`.
            if let Some(sup) = declared_superclass(program, cls)
                && Some(sup) != m.core.object_class
                && let Some(g) = empty.and_then(|c| constructor_run_by(m, sup, c))
                && program.function(program.public(g)).const_
            {
                deps.push(Target::Ctor(g));
            }
        }
        deps.extend(initialized_fields(m, cls));
        // All the parameters.
        if let Some((unit, k)) = no {
            for p in k.parameters.iter() {
                if p.kind != ast::ParameterKind::Required {
                    deps.push(Target::Param(unit, p.span.start, p.default_value));
                }
            }
        }
        deps
    }
}

/// Every `final`/`const` instance field of `k` with an initializer.
fn initialized_fields(m: &Engine<'_>, k: ClassId) -> Vec<Target> {
    let of_object = |&v: &VariableId| {
        let var = m.program.variable(v);
        (var.final_ || var.const_) && !var.static_ && the_initializer(m, v).is_some()
    };
    let fields = m.program.class(k).fields.iter().copied();
    fields.filter(of_object).map(Target::Var).collect()
}

/// The constructor that factory `k` redirects to (`= C.the_name`).
fn redirection_target(
    m: &Engine<'_>,
    unit: UnitId,
    k: &ast::Constructor,
) -> Option<FunctionElementId> {
    let program = m.program;
    let r = k.redirect.as_ref()?;
    let (tgt, ctor) =
        crate::redirection::aliased_class_and_constructor(program, m.outline, m.table, unit, r)?;
    let the_key = match ctor {
        Some(n) => n.sym,
        None => m.interner.lookup("")?,
    };
    constructor_run_by(m, tgt, the_key)
}

/// The constructor that creating a `k` by its constructor `the_key` runs: one of `k`, or
/// the one that a mixin application forwards. The analyzer has an element for the
/// forwarder, whose only dependency is the forwarded one; one that is not `const`
/// (`isConst`, a mixin with a field) has none.
fn constructor_run_by(m: &Engine<'_>, k: ClassId, the_key: SymbolId) -> Option<FunctionElementId> {
    let (f, owner) = m.program.constructor_or_forwarded(k, the_key)?;
    (owner == k || super::forwards_const(m.program, m.table, k)).then_some(f)
}

/// The initializer of the local constant declared at `offset`.
fn local_initializer(m: &Engine<'_>, u: UnitId, offset: usize) -> Option<ExprId> {
    m.declared_constant(u, offset)?.initializer
}

impl Graph for G<'_, '_> {
    fn dependencies(&mut self, no: usize) -> Vec<usize> {
        let tgt = self.st.nodes[no];
        let deps: Vec<Target> = match tgt {
            Target::Var(v) => self.of_variable(v),
            Target::Ctor(f) => self.of_constructor(f),
            Target::Param(u, _, Some(d)) => self.references(u, |p| p.expr(d, false)),
            Target::Param(_, _, None) => Vec::new(),
            Target::Local(u, offset) => match local_initializer(self.m, u, offset) {
                Some(init) => self.references(u, |p| p.expr(init, true)),
                None => Vec::new(),
            },
            Target::Annot(i) => self.st.annotations[i as usize].clone(),
            Target::Values(k) => self
                .m
                .program
                .class(k)
                .enum_constants
                .iter()
                .map(|&v| Target::Var(v))
                .collect(),
        };
        deps.into_iter().filter_map(|d| self.no(d)).collect()
    }

    fn evaluated(&self, no: usize) -> bool {
        self.st.evaluated[no]
    }

    fn evaluate(&mut self, no: usize) {
        let m = self.m;
        let tgt = self.st.nodes[no];
        let ready = match tgt {
            // Without an initializer there is no result to store: the node stays
            // unevaluated, as in the analyzer.
            Target::Var(v) => {
                matches!(m.program.variable(v).node, VariableRef::EnumConstant { .. })
                    || the_initializer(m, v).is_some()
            }
            // Only a `const` constructor becomes computed.
            Target::Ctor(f) => m.program.function(m.program.public(f)).const_,
            Target::Param(..) | Target::Annot(_) | Target::Values(_) => true,
            Target::Local(u, offset) => local_initializer(m, u, offset).is_some(),
        };
        if ready {
            self.st.evaluated[no] = true;
        }
    }

    fn evaluate_component(&mut self, nodes: &[usize]) {
        for &no in nodes {
            let tgt = self.st.nodes[no];
            match tgt {
                Target::Var(v) => {
                    self.st.variables_in_cycle.insert(v);
                    self.st.evaluated[no] = true;
                }
                // A constructor in a cycle never becomes evaluated.
                Target::Ctor(f) => {
                    self.st.constructors_in_cycle.insert(f);
                }
                Target::Local(u, offset) => {
                    self.st.locals_in_cycle.insert((u, offset));
                    self.st.evaluated[no] = true;
                }
                // A parameter is a variable for `generateCycleError`: it keeps the
                // stored invalid value.
                // The synthetic `values` has no name to report.
                Target::Param(..) | Target::Annot(_) | Target::Values(_) => {
                    self.st.evaluated[no] = true
                }
            }
        }
    }
}

// -- The tree walk ---------------------------------------------------------------

/// A pre-order walk over the tree of a unit, in two roles: with
/// `references`, it is `ReferenceFinder` (what it finds goes to `exit_detector`);
/// without, it is `ConstantFinder` (`targets`) together with
/// `ConstantExpressionsDependenciesFinder` (`loose`).
struct Walk<'p, 'a> {
    m: &'p Engine<'a>,
    est: &'p mut State,
    u: UnitId,
    a: &'a ast::Ast,
    references: bool,
    output: Vec<Target>,
    targets: Vec<Target>,
    loose: Vec<Target>,
    /// The loose dependencies already seen (the original's set is ordered by
    /// insertion).
    the_seen: HashSet<Target>,
    /// The class (or mixin, enum, extension type) of the visited member.
    class: Option<ClassId>,
    /// `treatFinalInstanceVarAsConst`: inside a class with some `const`
    /// constructor.
    finals_as_const: bool,
}

impl<'p, 'a> Walk<'p, 'a> {
    fn new(m: &'p Engine<'a>, st: &'p mut State, u: UnitId, references: bool) -> Self {
        Walk {
            m,
            est: st,
            u,
            a: m.ast(u),
            references,
            output: Vec::new(),
            targets: Vec::new(),
            loose: Vec::new(),
            the_seen: HashSet::new(),
            class: None,
            finals_as_const: false,
        }
    }

    /// `_find`: the references of what `f` visits become loose dependencies.
    fn release(&mut self, f: impl FnOnce(&mut Self)) {
        let stored = std::mem::take(&mut self.output);
        let before = std::mem::replace(&mut self.references, true);
        f(self);
        self.references = before;
        let found = std::mem::replace(&mut self.output, stored);
        for x in found {
            if self.the_seen.insert(x) {
                self.loose.push(x);
            }
        }
    }

    // -- Declarations ------------------------------------------------------------

    fn unit(&mut self) {
        let program = self.m.program;
        let cu = &program.unit(self.u).unit;
        for d in cu.directives.iter() {
            // The annotations of `part` and `part of` have no element.
            if matches!(
                d.kind,
                ast::DirectiveKind::Part { .. } | ast::DirectiveKind::PartOf { .. }
            ) {
                continue;
            }
            self.annotations(&d.metadata);
        }
        for &d in cu.declarations.iter() {
            self.declaration(d);
        }
    }

    fn declaration(&mut self, d: ast::DeclId) {
        let a = self.a;
        let program = self.m.program;
        let decl = a.decl(d);
        self.annotations(&decl.metadata);
        let cls = self
            .est
            .indices
            .with(program, self.u, |x| x.classes.get(&d).copied());
        match &decl.kind {
            DeclKind::Variables(l) => {
                for (i, var) in l.variables.iter().enumerate() {
                    let Some(init) = var.initializer else {
                        continue;
                    };
                    self.expr(init, l.const_);
                    if l.const_ {
                        let v = self
                            .est
                            .indices
                            .with(program, self.u, |x| x.top.get(&(d, i)).copied());
                        if let Some(v) = v {
                            self.targets.push(Target::Var(v));
                        }
                    }
                }
            }
            DeclKind::Function(f) => self.function(*f),
            DeclKind::Class(k) => {
                self.class = cls;
                self.finals_as_const = k.members.iter().any(
                    |mid| matches!(&a.member(*mid).kind, MemberKind::Constructor(c) if c.const_),
                );
                self.members(&k.members);
                self.finals_as_const = false;
                self.class = None;
            }
            DeclKind::Mixin(k) => {
                self.class = cls;
                self.members(&k.members);
                self.class = None;
            }
            DeclKind::Enum(k) => {
                self.class = cls;
                for (i, cst) in k.constants.iter().enumerate() {
                    if let Some(args) = &cst.arguments {
                        for x in args.args.iter() {
                            self.expr(x.value, true);
                        }
                    }
                    if let Some(v) =
                        cls.and_then(|c| program.class(c).enum_constants.get(i).copied())
                    {
                        self.targets.push(Target::Var(v));
                    }
                }
                self.members(&k.members);
                self.class = None;
            }
            DeclKind::Extension(k) => self.members(&k.members),
            DeclKind::ExtensionType(k) => {
                self.class = cls;
                self.members(&k.members);
                self.class = None;
            }
            DeclKind::Typedef(_) => {}
        }
    }

    fn members(&mut self, members: &'a [ast::MemberId]) {
        let a = self.a;
        for &mid in members {
            let mem = a.member(mid);
            self.annotations(&mem.metadata);
            match &mem.kind {
                MemberKind::Field(l) => {
                    for (i, var) in l.variables.iter().enumerate() {
                        let Some(init) = var.initializer else {
                            continue;
                        };
                        self.expr(init, l.const_);
                        if l.const_ || self.finals_as_const && l.final_ && !l.static_ {
                            let v = self
                                .est
                                .indices
                                .with(self.m.program, self.u, |x| x.fields.get(&(mid, i)).copied());
                            if let Some(v) = v {
                                self.targets.push(Target::Var(v));
                            }
                        }
                    }
                }
                MemberKind::Method(f) => self.function(*f),
                MemberKind::Constructor(k) => {
                    self.parameters(&k.parameters);
                    for init in k.initializers.iter() {
                        match init {
                            ast::Initializer::Field { value, .. } => self.expr(*value, false),
                            ast::Initializer::Assert {
                                condition, message, ..
                            } => {
                                self.expr(*condition, false);
                                if let Some(x) = message {
                                    self.expr(*x, false);
                                }
                            }
                            ast::Initializer::Super { arguments, .. }
                            | ast::Initializer::Redirect { arguments, .. } => {
                                for x in arguments.args.iter() {
                                    self.expr(x.value, false);
                                }
                            }
                        }
                    }
                    self.body(&k.body);
                    // The `const` constructor and all its parameters, after the
                    // children.
                    if k.const_ {
                        let f = self.est.indices.with(self.m.program, self.u, |x| {
                            x.constructors.get(&mid).copied()
                        });
                        if let Some(f) = f {
                            self.targets.push(Target::Ctor(f));
                            for p in k.parameters.iter() {
                                if p.kind != ast::ParameterKind::Required {
                                    self.targets.push(Target::Param(
                                        self.u,
                                        p.span.start,
                                        p.default_value,
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn function(&mut self, f: ast::FunctionId) {
        let a = self.a;
        let func = a.function(f);
        if let Some(ps) = &func.parameters {
            self.parameters(ps);
        }
        self.body(&func.body);
    }

    fn parameters(&mut self, ps: &'a [ast::Parameter]) {
        for p in ps {
            self.annotations(&p.metadata);
            if let Some(fp) = &p.function_parameters {
                self.parameters(fp);
            }
            if let Some(d) = p.default_value {
                self.expr(d, false);
                if !self.references {
                    self.targets
                        .push(Target::Param(self.u, p.span.start, Some(d)));
                }
            }
        }
    }

    fn body(&mut self, b: &ast::FunctionBody) {
        match b {
            ast::FunctionBody::Block(s) => self.stmt(*s),
            ast::FunctionBody::Expression(e) => self.expr(*e, false),
            _ => {}
        }
    }

    /// The annotations of a declaration: each one is a target, with the element
    /// it resolves to (the getter's variable, or the constructor) and the
    /// references of the arguments as dependencies.
    fn annotations(&mut self, ms: &'a [ast::Annotation]) {
        if self.references {
            return;
        }
        for an in ms {
            let mut deps = Vec::new();
            if let Some(x) = self.annotation_element(an) {
                deps.push(x);
            }
            if let Some(args) = &an.arguments {
                let stored = std::mem::take(&mut self.output);
                self.references = true;
                for x in args.args.iter() {
                    self.expr(x.value, true);
                }
                self.references = false;
                deps.extend(std::mem::replace(&mut self.output, stored));
            }
            let i = self.est.annotations.len() as u32;
            self.est.annotations.push(deps);
            self.targets.push(Target::Annot(i));
        }
    }

    fn annotation_element(&self, an: &ast::Annotation) -> Option<Target> {
        let program = self.m.program;
        let u = self.u;
        let empty = self.m.interner.lookup("");
        let static_ = |k: ClassId, the_name: SymbolId| -> Option<VariableId> {
            let cls = program.class(k);
            cls.enum_constants
                .iter()
                .chain(cls.fields.iter())
                .copied()
                .find(|v| {
                    let x = program.variable(*v);
                    x.name == the_name && x.static_
                })
        };
        let of_class = |k: ClassId, the_name: Option<SymbolId>| -> Option<Target> {
            if let Some(v) = the_name.and_then(|n| static_(k, n)) {
                return Some(Target::Var(v));
            }
            constructor_run_by(self.m, k, the_name.or(empty)?).map(Target::Ctor)
        };
        let of_element = |el: Option<Element>, the_name: Option<SymbolId>| -> Option<Target> {
            match el? {
                Element::Variable(v) if the_name.is_none() => Some(Target::Var(v)),
                Element::Function(f) if the_name.is_none() => {
                    program.function(f).variable.map(Target::Var)
                }
                Element::Class(k) => of_class(k, the_name),
                _ => None,
            }
        };
        match &an.name[..] {
            [n] => {
                if let Some(v) = self.class.and_then(|k| static_(k, n.sym)) {
                    return Some(Target::Var(v));
                }
                of_element(
                    program.lookup_in_unit(u, n.sym).and_then(|b| b.getter),
                    None,
                )
            }
            [x, y] => match program.lookup_prefixed_in_unit(u, x.sym, y.sym) {
                Some(b) => of_element(b.getter, None),
                None => of_element(
                    program.lookup_in_unit(u, x.sym).and_then(|b| b.getter),
                    Some(y.sym),
                ),
            },
            [p, k, n] => of_element(
                program
                    .lookup_prefixed_in_unit(u, p.sym, k.sym)
                    .and_then(|b| b.getter),
                Some(n.sym),
            ),
            _ => None,
        }
    }

    // -- Comandos ------------------------------------------------------------------

    fn local_list(&mut self, l: &'a ast::VariableList) {
        for var in l.variables.iter() {
            let Some(init) = var.initializer else {
                continue;
            };
            self.expr(init, l.const_);
            if l.const_ && !self.references {
                self.targets
                    .push(Target::Local(self.u, var.name.span.start));
            }
        }
    }

    fn for_start(&mut self, init: &'a Option<ast::ForInit>) {
        match init {
            Some(ast::ForInit::Variables(l)) => self.local_list(l),
            Some(ast::ForInit::Expression(e)) => self.expr(*e, false),
            Some(ast::ForInit::Pattern { pattern, value, .. }) => {
                self.pattern(*pattern);
                self.expr(*value, false);
            }
            None => {}
        }
    }

    fn for_in_target(&mut self, tgt: &'a ast::ForInTarget) {
        match tgt {
            ast::ForInTarget::Declared { metadata, .. } => self.annotations(metadata),
            ast::ForInTarget::Pattern { pattern, .. } => self.pattern(*pattern),
            ast::ForInTarget::Expression(e) => self.expr(*e, false),
        }
    }

    fn stmt(&mut self, s: StmtId) {
        let a = self.a;
        match &a.stmt(s).kind {
            StmtKind::Block(xs) => {
                for x in xs.iter() {
                    self.stmt(*x);
                }
            }
            StmtKind::Variables(l) => self.local_list(l),
            StmtKind::PatternVariables { pattern, value, .. } => {
                self.pattern(*pattern);
                self.expr(*value, false);
            }
            StmtKind::Function(f) => self.function(*f),
            StmtKind::Expression(e) => self.expr(*e, false),
            StmtKind::If {
                condition,
                case_pattern,
                guard,
                then,
                else_,
            } => {
                self.expr(*condition, false);
                if let Some(p) = case_pattern {
                    self.pattern(*p);
                }
                if let Some(g) = guard {
                    self.expr(*g, false);
                }
                self.stmt(*then);
                if let Some(e) = else_ {
                    self.stmt(*e);
                }
            }
            StmtKind::For {
                init,
                condition,
                updates,
                body,
                ..
            } => {
                self.for_start(init);
                if let Some(c) = condition {
                    self.expr(*c, false);
                }
                for x in updates.iter() {
                    self.expr(*x, false);
                }
                self.stmt(*body);
            }
            StmtKind::ForIn {
                target,
                iterable,
                body,
                ..
            } => {
                self.for_in_target(target);
                self.expr(*iterable, false);
                self.stmt(*body);
            }
            StmtKind::While { condition, body } => {
                self.expr(*condition, false);
                self.stmt(*body);
            }
            StmtKind::DoWhile { body, condition } => {
                self.stmt(*body);
                self.expr(*condition, false);
            }
            StmtKind::Switch { value, cases } => {
                self.expr(*value, false);
                for case in cases.iter() {
                    if let Some(p) = case.pattern {
                        self.pattern(p);
                    }
                    if let Some(g) = case.guard {
                        self.expr(g, false);
                    }
                    for x in case.body.iter() {
                        self.stmt(*x);
                    }
                }
            }
            StmtKind::Return(Some(e)) => self.expr(*e, false),
            StmtKind::Yield { value, .. } => self.expr(*value, false),
            StmtKind::Try {
                body,
                catches,
                finally_,
            } => {
                self.stmt(*body);
                for c in catches.iter() {
                    self.stmt(c.body);
                }
                if let Some(f) = finally_ {
                    self.stmt(*f);
                }
            }
            StmtKind::Labeled { body, .. } => self.stmt(*body),
            StmtKind::Assert { condition, message } => {
                self.expr(*condition, false);
                if let Some(x) = message {
                    self.expr(*x, false);
                }
            }
            _ => {}
        }
    }

    // -- Patterns --------------------------------------------------------------------

    fn pattern(&mut self, p: PatternId) {
        let a = self.a;
        match &a.pattern(p).kind {
            // `ConstantPattern.expression` and `SwitchCase.expression`.
            PatternKind::Constant(e) => {
                let e = *e;
                if self.references {
                    self.expr(e, true);
                } else {
                    self.release(|s| s.expr(e, true));
                }
            }
            PatternKind::Relational { value, .. } => {
                let e = *value;
                if self.references {
                    self.expr(e, true);
                } else {
                    self.release(|s| s.expr(e, true));
                }
            }
            PatternKind::Or(x, y) | PatternKind::And(x, y) => {
                self.pattern(*x);
                self.pattern(*y);
            }
            PatternKind::NullCheck(x)
            | PatternKind::NullAssert(x)
            | PatternKind::Parenthesized(x) => self.pattern(*x),
            PatternKind::Cast { pattern, .. } => self.pattern(*pattern),
            PatternKind::List { elements, .. } => {
                for el in elements.iter() {
                    match el {
                        ast::ListPatternElement::Pattern(x)
                        | ast::ListPatternElement::Rest(Some(x)) => self.pattern(*x),
                        _ => {}
                    }
                }
            }
            PatternKind::Map { entries, .. } => {
                for en in entries.iter() {
                    let the_key = en.key;
                    if self.references {
                        self.expr(the_key, true);
                    } else {
                        self.release(|s| s.expr(the_key, true));
                    }
                    self.pattern(en.value);
                }
            }
            PatternKind::Record { fields } | PatternKind::Object { fields, .. } => {
                for f in fields.iter() {
                    self.pattern(f.pattern);
                }
            }
            _ => {}
        }
    }

    // -- Expressions -----------------------------------------------------------------

    /// The reference that node `e` itself is: the `const` variable (direct or
    /// through the getter), top-level, static or local.
    fn reference(&mut self, e: ExprId) {
        if !self.references {
            return;
        }
        let m = self.m;
        let program = m.program;
        let v = match m.denoted(self.u, e).as_deref() {
            Some(Resolved::Element(Element::Variable(v)))
            | Some(Resolved::Member {
                member: MemberRef::Variable(v),
                ..
            }) => Some(*v),
            Some(Resolved::Element(Element::Function(f)))
            | Some(Resolved::Member {
                member: MemberRef::Function(f),
                ..
            }) => {
                let fe = program.function(*f);
                if fe.kind == FunctionKind::ImplicitAccessor {
                    fe.variable
                } else {
                    if let Some(k) = super::enum_values_owner(program, fe) {
                        self.output.push(Target::Values(k));
                    }
                    None
                }
            }
            // The local (or the local declared ahead, without resolution in
            // inference, but with the declaration recorded).
            Some(Resolved::Local(_)) | None => {
                let offset = m
                    .body
                    .units
                    .get(self.u.0 as usize)
                    .and_then(|b| b.local_declaration(e));
                if let Some(offset) = offset
                    && m.declared_constant(self.u, offset).is_some()
                {
                    self.output.push(Target::Local(self.u, offset));
                }
                None
            }
            _ => None,
        };
        if let Some(v) = v
            && program.variable(v).const_
        {
            self.output.push(Target::Var(v));
        }
    }

    /// The constructor that the creation `e` runs: its element, or the one that a mixin
    /// application forwards, which inference does not record.
    fn created_constructor(&self, e: ExprId) -> Option<FunctionElementId> {
        let (m, u) = (self.m, self.u);
        if let Some(Resolved::Constructor(f)) = m.resolved(u, e) {
            return Some(*f);
        }
        let (f, created) = match &self.a.expr(e).kind {
            ExprKind::InstanceCreation {
                ty, constructor, ..
            } => {
                let name = m.program.written_constructor(u, *ty, *constructor);
                m.forwarded_constructor(u, e, name.map(|n| n.sym))?
            }
            ExprKind::Call { target, .. } => m.forwarded_call(u, e, *target)?,
            _ => return None,
        };
        m.forwards_const(created).then_some(f)
    }

    /// An instance creation: `is_const` is the node's `isConst` (the written
    /// `const`, or the implicit creation in a constant context).
    fn creation(&mut self, e: ExprId, is_const: bool, in_const: bool, args: &'a ast::Arguments) {
        if self.references {
            if is_const && let Some(f) = self.created_constructor(e) {
                let program = self.m.program;
                if program.function(program.public(f)).const_ {
                    self.output.push(Target::Ctor(f));
                }
            }
            for x in args.args.iter() {
                self.expr(x.value, in_const || is_const);
            }
        } else if is_const {
            self.release(|s| s.expr(e, in_const));
        } else {
            for x in args.args.iter() {
                self.expr(x.value, in_const);
            }
        }
    }

    fn element(&mut self, el: &'a CollectionElement, c: bool) {
        match el {
            CollectionElement::Expression(x) | CollectionElement::NullAwareExpression(x) => {
                self.expr(*x, c)
            }
            CollectionElement::MapEntry { key, value, .. } => {
                self.expr(*key, c);
                self.expr(*value, c);
            }
            CollectionElement::Spread { value, .. } => self.expr(*value, c),
            CollectionElement::If {
                condition,
                case_pattern,
                guard,
                then,
                else_,
            } => {
                self.expr(*condition, c);
                if let Some(p) = case_pattern {
                    self.pattern(*p);
                }
                if let Some(g) = guard {
                    self.expr(*g, c);
                }
                self.element(then, c);
                if let Some(x) = else_ {
                    self.element(x, c);
                }
            }
            CollectionElement::For {
                init,
                condition,
                updates,
                body,
                ..
            } => {
                self.for_start(init);
                if let Some(x) = condition {
                    self.expr(*x, c);
                }
                for x in updates.iter() {
                    self.expr(*x, c);
                }
                self.element(body, c);
            }
            CollectionElement::ForIn {
                target,
                iterable,
                body,
                ..
            } => {
                self.for_in_target(target);
                self.expr(*iterable, c);
                self.element(body, c);
            }
        }
    }

    fn expr(&mut self, e: ExprId, in_const: bool) {
        let a = self.a;
        let u = self.u;
        match &a.expr(e).kind {
            ExprKind::Identifier(_) | ExprKind::DotShorthand { .. } => self.reference(e),
            ExprKind::InstanceCreation {
                keyword, arguments, ..
            } => {
                let is_const = match keyword {
                    Some(ast::CreationKeyword::Const) => true,
                    Some(ast::CreationKeyword::New) => false,
                    None => in_const,
                };
                self.creation(e, is_const, in_const, arguments);
            }
            ExprKind::Call { target, arguments } => {
                // Implicit creation: constant in a constant context (or with the
                // dot shorthand's `const`). The primary constructor of an
                // extension type is no function, only its argument matters.
                let const_shorthand = matches!(
                    a.expr(*target).kind,
                    ExprKind::DotShorthand { const_: true, .. }
                );
                if self.created_constructor(e).is_some()
                    || const_shorthand && self.m.called_extension_primary(u, *target).is_some()
                {
                    self.creation(e, in_const || const_shorthand, in_const, arguments);
                    return;
                }
                self.expr(*target, in_const);
                for x in arguments.args.iter() {
                    self.expr(x.value, in_const);
                }
            }
            ExprKind::List {
                const_, elements, ..
            } => {
                let c = *const_ || in_const;
                if c && !self.references {
                    self.release(|s| s.expr(e, in_const));
                    return;
                }
                for el in elements.iter() {
                    self.element(el, c);
                }
            }
            ExprKind::SetOrMap {
                const_, elements, ..
            } => {
                let c = *const_ || in_const;
                if !self.references {
                    if c {
                        self.release(|s| s.expr(e, in_const));
                        return;
                    }
                    // Without `const`: the keys of a map and the elements of a set
                    // are evaluated for the uniqueness check.
                    let cls = match self.m.table.get(self.m.the_static(u, e)) {
                        Type::Interface { class, .. } => Some(*class),
                        _ => None,
                    };
                    if cls.is_some() && cls == self.m.core.map_class {
                        for el in elements.iter() {
                            if let CollectionElement::MapEntry { key, .. } = el {
                                let the_key = *key;
                                self.release(|s| s.expr(the_key, false));
                            }
                        }
                    } else if cls.is_some() && cls == self.m.core.set_class {
                        for el in elements.iter() {
                            self.release(|s| s.element(el, false));
                        }
                    }
                }
                for el in elements.iter() {
                    self.element(el, c);
                }
            }
            ExprKind::Record {
                const_,
                positional,
                named,
            } => {
                let c = *const_ || in_const;
                if c && !self.references {
                    self.release(|s| s.expr(e, in_const));
                    return;
                }
                for x in positional.iter().chain(named.iter().map(|(_, x)| x)) {
                    self.expr(*x, c);
                }
            }
            ExprKind::FunctionExpression(f) => self.function(*f),
            ExprKind::String(lit) => {
                for p in lit.parts.iter() {
                    if let ast::StringPart::Interpolation(x) = p {
                        self.expr(*x, in_const);
                    }
                }
            }
            ExprKind::Parenthesized(x) | ExprKind::Await(x) | ExprKind::Throw(x) => {
                self.expr(*x, in_const)
            }
            ExprKind::Property { target, .. } => {
                self.expr(*target, in_const);
                self.reference(e);
            }
            ExprKind::Index { target, index, .. } => {
                self.expr(*target, in_const);
                self.expr(*index, in_const);
            }
            ExprKind::TypeArguments { target, .. } => self.expr(*target, in_const),
            ExprKind::Unary { operand, .. } => self.expr(*operand, in_const),
            ExprKind::Binary { left, right, .. } => {
                self.expr(*left, in_const);
                self.expr(*right, in_const);
            }
            ExprKind::Conditional {
                condition,
                then,
                else_,
            } => {
                self.expr(*condition, in_const);
                self.expr(*then, in_const);
                self.expr(*else_, in_const);
            }
            ExprKind::Is { value, .. } | ExprKind::As { value, .. } => self.expr(*value, in_const),
            ExprKind::Assign { target, value, .. } => {
                self.expr(*target, in_const);
                self.expr(*value, in_const);
            }
            ExprKind::PatternAssign { pattern, value } => {
                self.pattern(*pattern);
                self.expr(*value, in_const);
            }
            ExprKind::Cascade {
                target, sections, ..
            } => {
                self.expr(*target, in_const);
                for s in sections.iter() {
                    self.expr(*s, in_const);
                }
            }
            ExprKind::Switch { value, cases } => {
                self.expr(*value, in_const);
                for case in cases.iter() {
                    self.pattern(case.pattern);
                    if let Some(g) = case.guard {
                        self.expr(g, false);
                    }
                    self.expr(case.body, in_const);
                }
            }
            _ => {}
        }
    }
}
