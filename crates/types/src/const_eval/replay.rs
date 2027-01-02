//! What a constant cycle is to the front end. The analyzer has a graph
//! ([`super::cycles`]); the front end has none: a constant is in a cycle when its
//! evaluation comes back to an expression that it has not finished
//! (`_evaluateSubexpression`, 3.14.5 `constant_evaluator.dart:3119-3192`). So
//! `const A(this.b) : y = b ? const A(false) : null` is accepted, unless the
//! expression is still under way when `const A(false)` needs it, and that depends
//! on what was evaluated before: the order is part of the rule.
//!
//! [`run`] evaluates the constants of the program in that order, in an [`Engine`]
//! of its own that starts empty. An expression finished where no name has a value
//! is not evaluated again; each written constant (a root), once evaluated, is its
//! value from then on. The order decides only what is a cycle: the evaluation has
//! no effects, and so a constant that ends has the same value in any order.

use super::cycles::the_initializer;
use super::evaluation::{Constant, Ctx, Engine};
use super::value::Value;
use crate::resolved::{MemberRef, Resolved};
use crate::table::{Type, TypeId};
use dartforge_diagnostics::{ContextMessage, Diagnostic, Span, codes::compile_time_error as c};
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionKind, FunctionRef, LibraryId, UnitId,
    UnitRole, VariableId, VariableRef,
};
use dartforge_frontend::LanguageVersion;
use dartforge_frontend::ast::{
    self, CollectionElement, DeclKind, DirectiveKind, ExprId, ExprKind, ForInTarget, MemberKind,
    PatternKind, StmtId, StmtKind, TypeKind,
};
use dartforge_intern::SymbolId;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

/// A class that a `with` makes: the class that writes it, and how many of its mixins it
/// has. With all of them, `class N = A with M;` is `N` itself.
pub(super) type Application = (ClassId, usize);

/// Whether the written type `t` has a name that `named` says: the last name alone, whatever
/// it refers to (`usesTypeParameters`, 3.14.5 `named_type_builder.dart:1155` and
/// `function_type_builder.dart:445`).
fn names_one(a: &ast::Ast, t: ast::TypeId, named: &dyn Fn(SymbolId) -> bool) -> bool {
    let of = |t: ast::TypeId| names_one(a, t, named);
    match &a.ty(t).kind {
        TypeKind::Named { name, args } => {
            name.last().is_some_and(|n| named(n.sym)) || args.iter().any(|&t| of(t))
        }
        TypeKind::Function {
            return_type,
            type_params,
            parameters,
        } => {
            let bounds = type_params.iter().filter_map(|p| p.bound);
            let of_parameters = parameters.iter().filter_map(|p| p.ty);
            of_parameters.chain(bounds).chain(*return_type).any(of)
        }
        TypeKind::Record { positional, named } => {
            (positional.iter().chain(named.iter().map(|(_, t)| t))).any(|&t| of(t))
        }
        TypeKind::Void => false,
    }
}

/// The copy of a default value in another constructor: the front end gives its own to
/// each constructor that a mixin application forwards, and to each `super.x`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Copied {
    application: Option<Application>,
    constructor: FunctionElementId,
}

/// A node of the front end's tree, as an evaluation finds it again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Node {
    Expression(UnitId, ExprId, Option<Copied>),
    /// The creation of an enum constant.
    Constant(VariableId),
    /// The list `values` of an enum.
    Values(ClassId),
}

/// Where an expression is evaluated.
#[derive(Debug, Clone, Copy)]
pub(super) struct Environment {
    /// No parameter and no type parameter has a value (`env.isEmpty`).
    empty: bool,
    /// A constant constructor of an extension type is under way: a new environment sees
    /// the names of the one where it starts (`inExtensionTypeConstConstructor`).
    nested: bool,
    /// The expression belongs to this copy of a default value.
    copied: Option<Copied>,
}

impl Environment {
    const EMPTY: Environment = Environment {
        empty: true,
        nested: false,
        copied: None,
    };

    /// The environment that starts in this one, with names of its own or not
    /// (`withNewEnvironment`), `nested` if that of an extension type starts it.
    fn new_environment(self, names: bool, nested: bool) -> Environment {
        let nested = self.nested || nested;
        Environment {
            empty: !names && (!nested || self.empty),
            nested,
            copied: None,
        }
    }
}

/// The state of the evaluation in the order of the front end.
#[derive(Debug)]
pub(super) struct Replay {
    environment: Environment,
    /// The nodes under way.
    running: HashSet<Node>,
    /// The nodes finished in an empty environment (`nodeCache`).
    finished: HashMap<Node, Constant>,
    /// The roots, which their value replaced (`ConstantExpression`), or their error.
    roots: HashMap<Node, Constant>,
    /// The node that the evaluation of the current root found under way: nothing else
    /// is evaluated for that root.
    circular: Option<(UnitId, Span)>,
    /// What the next constructor call creates: the mixin application through which it
    /// runs, if any. Without it, the type of the creation says it.
    through: Option<Option<Application>>,
    /// The constructors under way, each with how many nodes were when it started: one
    /// that starts again without a new node redirects to itself.
    calls: Vec<(FunctionElementId, usize)>,
    /// Every root was evaluated.
    complete: bool,
}

impl<'a> Engine<'a> {
    /// What the front end finds under way at `span` of unit `u`.
    fn under_way(&mut self, u: UnitId, span: Span) -> Constant {
        if let Some(replay) = &mut self.replay
            && !replay.complete
        {
            replay.circular.get_or_insert((u, span));
        }
        self.silent(u, span)
    }

    /// `evaluate`, of an expression that the front end may not evaluate. `None`: it comes
    /// back to an expression under way, which is a cycle only if it is evaluated.
    pub(super) fn unless_circular(
        &mut self,
        evaluate: impl FnOnce(&mut Self) -> Constant,
    ) -> Option<Constant> {
        let circular = |m: &Self| (m.replay.as_ref()).is_some_and(|r| r.circular.is_some());
        let before = circular(self);
        let r = evaluate(self);
        if before || !circular(self) {
            return Some(r);
        }
        if let Some(replay) = &mut self.replay {
            replay.circular = None;
        }
        None
    }

    /// An error that is reported elsewhere.
    fn silent(&self, u: UnitId, span: Span) -> Constant {
        let mut i = self.error(u, span, c::RECURSIVE_COMPILE_TIME_CONSTANT);
        i.avoid_report = true;
        i.unresolved = true;
        Constant::Invalid(Box::new(i))
    }

    /// `evaluate` of `node`, at `span` of unit `u`, in the order of the front end.
    fn replayed_node(
        &mut self,
        node: Node,
        (u, span): (UnitId, Span),
        evaluate: impl FnOnce(&mut Self) -> Constant,
    ) -> Constant {
        let Some(replay) = &mut self.replay else {
            return evaluate(self);
        };
        if replay.circular.is_some() {
            return self.silent(u, span);
        }
        if let Some(r) = replay.roots.get(&node) {
            return r.clone();
        }
        let empty = replay.environment.empty;
        let finished = replay.finished.get(&node);
        if empty && let Some(r) = finished {
            return r.clone();
        }
        // One that finished before is evaluated again where a name has a value, and
        // it does not come back to itself.
        let new = finished.is_none();
        if new && !replay.running.insert(node) {
            return self.under_way(u, span);
        }
        let r = evaluate(self);
        if let Some(replay) = &mut self.replay
            && new
        {
            replay.running.remove(&node);
            if empty && replay.circular.is_none() && matches!(r, Constant::Value(_)) {
                replay.finished.insert(node, r.clone());
            }
        }
        r
    }

    /// [`Engine::evaluate_unconverted`] in the order of the front end.
    pub(super) fn replayed(&mut self, cx: &Ctx, e: ExprId, in_const: bool) -> Constant {
        // The front end has no node for the parentheses, and takes a literal as it is.
        let literal = matches!(
            self.ast(cx.unit).expr(e).kind,
            ExprKind::Parenthesized(_)
                | ExprKind::Int(_)
                | ExprKind::Double(_)
                | ExprKind::Bool(_)
                | ExprKind::Null
        );
        if literal {
            return self.evaluate_node(cx, e, in_const);
        }
        let copied = self.replay.as_ref().and_then(|r| r.environment.copied);
        let node = Node::Expression(cx.unit, e, copied);
        let at = (cx.unit, self.span(cx.unit, e));
        self.replayed_node(node, at, |m| m.evaluate_node(cx, e, in_const))
    }

    /// `f` where no name has a value, as the initializer of a static variable is
    /// evaluated (`withNewEnvironment`).
    fn in_empty_environment<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let new = (self.replay.as_ref()).map(|r| r.environment.new_environment(false, false));
        let before = new.and_then(|new| self.set_environment(new));
        let r = f(self);
        self.leave_environment(before);
        r
    }

    fn set_environment(&mut self, new: Environment) -> Option<Environment> {
        let replay = self.replay.as_mut()?;
        Some(std::mem::replace(&mut replay.environment, new))
    }

    /// [`Engine::variable_value`] in the order of the front end.
    pub(super) fn replayed_variable(&mut self, v: VariableId) -> Option<Constant> {
        let program = self.program;
        let var = program.variable(v);
        let (node, unit) = match var.node {
            VariableRef::EnumConstant { unit, .. } => (Some(Node::Constant(v)), unit),
            VariableRef::TopLevel { unit, .. } | VariableRef::Field { unit, .. } => (None, unit),
            _ => return self.value_of_variable(v),
        };
        // The initializer of an instance field is evaluated with the parameters of the
        // constructor, and is a part of each creation.
        let of_instance = matches!(var.node, VariableRef::Field { .. }) && !var.static_;
        let kept = self.replay.as_ref().is_none_or(|r| {
            let here = r.environment;
            here.empty || !of_instance && here.new_environment(false, false).empty
        });
        let span = match node {
            Some(_) => self.variable_name_span(v),
            None => the_initializer(self, v).map(|(u, e)| self.span(u, e)),
        };
        let at = (unit, span.unwrap_or(Span { start: 0, end: 0 }));
        if (self.replay.as_ref()).is_some_and(|r| r.circular.is_some()) {
            return Some(self.silent(at.0, at.1));
        }
        let before = match self.kept_variable(v) {
            Some(None) => return Some(self.under_way(at.0, at.1)),
            Some(Some(r)) if kept => return Some(r.clone()),
            Some(Some(r)) => Some(r.clone()),
            None => None,
        };
        self.forget_variable(v);
        let r = match node {
            Some(node) => self.in_empty_environment(|m| {
                let value =
                    |m: &mut Self| (m.value_of_variable(v)).unwrap_or_else(|| m.silent(at.0, at.1));
                Some(m.replayed_node(node, at, value))
            }),
            None if of_instance => self.value_of_variable(v),
            None => self.in_empty_environment(|m| m.value_of_variable(v)),
        };
        let circular = (self.replay.as_ref()).is_some_and(|r| r.circular.is_some());
        if circular || !kept {
            self.forget_variable(v);
            if let Some(before) = before {
                self.keep_variable(v, before);
            }
        }
        r
    }

    /// The list `values` of the enum `k`.
    pub(super) fn replayed_values(&mut self, k: ClassId) -> Constant {
        let Some((u, span)) = self.values_place(k) else {
            return Constant::Value(self.unknown(self.core.dynamic_));
        };
        self.in_empty_environment(|m| {
            m.replayed_node(Node::Values(k), (u, span), |m| {
                (m.enum_list(k)).unwrap_or_else(|| m.silent(u, span))
            })
        })
    }

    /// Where the list `values` of the enum `k` is: at its name in 3.6.2, and at its first
    /// constant in 3.14.5.
    fn values_place(&self, k: ClassId) -> Option<(UnitId, Span)> {
        let class = self.program.class(k);
        let first = class.enum_constants.first();
        first
            .filter(|_| self.program.platform_since(LanguageVersion::DART_3_14))
            .and_then(|&v| Some((class.decl?.unit, self.variable_name_span(v)?)))
            .or_else(|| self.declaration_name(k))
    }

    /// The unit and the name of the declaration of `k`; `None` for the class of a `with`.
    fn declaration_name(&self, k: ClassId) -> Option<(UnitId, Span)> {
        let d = self.program.class(k).decl?;
        let name = match &self.ast(d.unit).decl(d.decl).kind {
            DeclKind::Class(x) => x.name,
            DeclKind::Mixin(x) => x.name,
            DeclKind::Enum(x) => x.name,
            DeclKind::ExtensionType(x) => x.name,
            _ => return None,
        };
        Some((d.unit, name.span))
    }

    /// The next constructor call runs through `application`, or through none.
    pub(super) fn replay_through(&mut self, application: Option<Application>) {
        if let Some(replay) = &mut self.replay {
            replay.through = Some(application);
        }
    }

    /// Takes what [`Engine::replay_through`] said.
    pub(super) fn taken_through(&mut self) -> Option<Option<Application>> {
        self.replay.as_mut()?.through.take()
    }

    /// The mixin application that a creation of a `typ` by a constructor of `k` goes
    /// through.
    pub(super) fn application_of(&self, typ: TypeId, k: ClassId) -> Option<Application> {
        match self.table.get(typ) {
            Type::Interface { class, .. } if *class != k => Some(self.last_application(*class)),
            _ => None,
        }
    }

    /// The application of every mixin that the `with` of `k` writes.
    pub(super) fn last_application(&self, k: ClassId) -> Application {
        (k, self.program.class(k).mixin_classes.len())
    }

    /// Whether the class of an application has type parameters: those of the class that
    /// writes it, when what it is made of names one (`_applyMixins`, 3.14.5
    /// `source_class_builder.dart:2412`).
    fn application_is_generic(&self, (k, mixins): Application) -> bool {
        let class = self.program.class(k);
        if class.kind == ClassKind::MixinApplication && mixins == class.mixin_classes.len() {
            return !class.type_params.is_empty();
        }
        let named = |name: SymbolId| class.type_params.iter().any(|p| p.name == name);
        let mixins = class.mixins.iter().take(mixins);
        let mut made_of = class.supertype.iter().chain(mixins);
        made_of.any(|&(u, t)| names_one(self.ast(u), t, &named))
    }

    /// Whether the constructor `f` can start: always, unless it redirects to itself.
    pub(super) fn replay_constructor(&self, f: FunctionElementId) -> bool {
        let Some(replay) = &self.replay else {
            return true;
        };
        let under_way = replay.running.len();
        let again = |&(g, before): &(FunctionElementId, usize)| g == f && before == under_way;
        !replay.calls.iter().rev().any(again)
    }

    /// The defaults of the parameters of the constructor `f` of `k` that have no argument
    /// (`positional` were given, and those that `named` says), by index, evaluated in the
    /// order of the parameters, each seeing those before it. Empty out of a replay.
    pub(super) fn replayed_defaults(
        &mut self,
        f: FunctionElementId,
        k: ClassId,
        through: Option<Application>,
        positional: usize,
        named: impl Fn(SymbolId) -> bool,
    ) -> HashMap<usize, Option<Value>> {
        let mut defaults = HashMap::new();
        let Some(before) = self.replay.as_ref().map(|r| r.environment) else {
            return defaults;
        };
        let program = self.program;
        let Some((u, constructor)) = self.written_constructor_of(f) else {
            return defaults;
        };
        let lib = program.function(f).library;
        let class = program.class(k);
        let nested = class.kind == ClassKind::ExtensionType;
        let mut names = match through {
            Some(application) => self.application_is_generic(application),
            None => !class.type_params.is_empty(),
        };
        let mut given = 0;
        for (i, p) in constructor.parameters.iter().enumerate() {
            let has_argument = if p.kind == ast::ParameterKind::Named {
                p.external_name().is_some_and(|n| named(n.sym))
            } else {
                given += 1;
                given <= positional
            };
            if !has_argument && p.kind != ast::ParameterKind::Required && !p.required {
                let inherited = p.super_ && p.default_value.is_none();
                let copied = (through.is_some() || inherited).then_some(Copied {
                    application: through,
                    constructor: f,
                });
                self.set_environment(Environment {
                    copied,
                    ..before.new_environment(names, nested)
                });
                let value = self.parameter_default(f, u, lib, i, p);
                defaults.insert(i, value);
            }
            names = true;
        }
        self.set_environment(before);
        defaults
    }

    /// Enters the constructor `f` of `k`, whose parameters have their values; what
    /// [`Engine::leave_constructor`] takes.
    pub(super) fn enter_constructor(
        &mut self,
        f: FunctionElementId,
        k: ClassId,
    ) -> Option<Environment> {
        let class = self.program.class(k);
        let parameters = self.written_constructor_of(f);
        let names = !class.type_params.is_empty()
            || parameters.is_some_and(|(_, x)| !x.parameters.is_empty());
        let nested = class.kind == ClassKind::ExtensionType;
        let replay = self.replay.as_mut()?;
        replay.calls.push((f, replay.running.len()));
        let new = replay.environment.new_environment(names, nested);
        self.set_environment(new)
    }

    /// [`Self::enter_constructor`] of the one that the enum `k` has without writing it, which
    /// [`Engine::leave_environment`] leaves.
    pub(super) fn enter_implicit_constructor(&mut self, k: ClassId) -> Option<Environment> {
        let names = !self.program.class(k).type_params.is_empty();
        let new = (self.replay.as_ref()?.environment).new_environment(names, false);
        self.set_environment(new)
    }

    /// Goes back to the environment `before`.
    pub(super) fn leave_environment(&mut self, before: Option<Environment>) {
        if let (Some(replay), Some(before)) = (&mut self.replay, before) {
            replay.environment = before;
        }
    }

    pub(super) fn leave_constructor(&mut self, before: Option<Environment>) {
        if let Some(replay) = &mut self.replay {
            replay.calls.pop();
        }
        self.leave_environment(before);
    }

    fn written_constructor_of(
        &self,
        f: FunctionElementId,
    ) -> Option<(UnitId, &'a ast::Constructor)> {
        let FunctionRef::Constructor { unit, member } = self.program.function(f).node else {
            return None;
        };
        match &self.ast(unit).member(member).kind {
            MemberKind::Constructor(k) => Some((unit, k)),
            _ => None,
        }
    }
}

/// A written constant, or a part of the program whose constants are not evaluated in the
/// order of the text.
#[derive(Debug, Clone, Copy)]
enum Site<'a> {
    /// An expression written with `const`, or the constant of a pattern.
    Expression(ExprId),
    /// The operand of a relational pattern, or the key of a map pattern.
    Operand(ExprId),
    /// A read of a constant variable: its initializer.
    Variable(VariableId),
    /// A local constant, by the offset of its name: its declaration or a read.
    Local(usize),
    Values(ClassId),
    Annotation(&'a ast::Annotation),
    /// A local function or a function expression.
    Function(ast::FunctionId),
    /// A `switch` statement with patterns: every pattern comes before the bodies.
    Switch(StmtId),
}

/// The sites of a unit in the order of the text, the outer ones first.
type Sites<'a> = Rc<Vec<(Span, Site<'a>)>>;

/// The evaluation of every root, in the order of the front end (`ConstantsTransformer`,
/// 3.14.5 `constant_evaluator.dart:181-215`).
struct Roots<'m, 'a> {
    m: &'m mut Engine<'a>,
    u: UnitId,
    sites: HashMap<UnitId, Sites<'a>>,
    errors: Vec<(UnitId, Diagnostic)>,
}

/// Evaluates the constants of the user's libraries of the program in the order of the
/// front end, with `m`, which has evaluated nothing, and gives the cycles. `m` then has
/// the value of each one.
pub(super) fn run(m: &mut Engine<'_>) -> Vec<(UnitId, Diagnostic)> {
    m.replay = Some(Box::new(Replay {
        environment: Environment::EMPTY,
        running: HashSet::new(),
        finished: HashMap::new(),
        roots: HashMap::new(),
        circular: None,
        through: None,
        calls: Vec::new(),
        complete: false,
    }));
    let libraries = libraries_in_order(m);
    let mut roots = Roots {
        m,
        u: UnitId(0),
        sites: HashMap::new(),
        errors: Vec::new(),
    };
    for library in libraries {
        roots.library(library);
    }
    let errors = roots.errors;
    if let Some(replay) = &mut m.replay {
        replay.complete = true;
    }
    errors
}

/// The user's libraries whose bodies are known, breadth first from that of the entry
/// point, by their `import` and `export` in the order of the text; then the others.
fn libraries_in_order(m: &Engine<'_>) -> Vec<LibraryId> {
    let program = m.program;
    let mut seen = vec![false; program.libraries.len()];
    let mut order = Vec::new();
    let all = (0..program.libraries.len()).map(|i| LibraryId(i as u32));
    for start in program.entry.into_iter().chain(all) {
        let mut next = VecDeque::from([start]);
        while let Some(library) = next.pop_front() {
            if std::mem::replace(&mut seen[library.0 as usize], true) {
                continue;
            }
            let l = program.library(library);
            if l.is_sdk {
                continue;
            }
            if m.the_inferred.contains(&library) {
                order.push(library);
            }
            let position = |u: UnitId| l.units.iter().position(|&x| x == u);
            let imports = l.imports.iter().map(|x| (x.unit, x.directive, x.library));
            let exports = l.exports.iter().map(|x| (x.unit, x.directive, x.library));
            let mut named: Vec<(UnitId, usize, LibraryId)> = imports.chain(exports).collect();
            named.sort_by_key(|&(u, directive, _)| (position(u), directive));
            next.extend(named.into_iter().map(|(_, _, library)| library));
        }
    }
    order
}

impl<'a> Roots<'_, 'a> {
    /// Evaluates the root `node`, whose error is at `at`, unless it was before.
    fn root(
        &mut self,
        node: Option<Node>,
        at: (UnitId, Span),
        evaluate: impl FnOnce(&mut Engine<'a>) -> Option<Constant>,
    ) {
        let done = |r: &Replay| node.is_some_and(|n| r.roots.contains_key(&n));
        if self.m.replay.as_deref().is_some_and(done) {
            return;
        }
        let mut r = evaluate(self.m);
        let circular = self.m.replay.as_mut().and_then(|r| r.circular.take());
        if let Some((u, span)) = circular {
            let mut d = Diagnostic::with_code(c::RECURSIVE_COMPILE_TIME_CONSTANT, at.1, [""; 0]);
            if (u, span) != at {
                d.context.push(ContextMessage {
                    file: (u != at.0).then(|| self.m.program.unit_path(u).into()),
                    span,
                    message: "Constant expression depends on itself.".into(),
                });
            }
            self.errors.push((at.0, d));
            r = Some(self.m.silent(at.0, at.1));
        }
        if let (Some(node), Some(r), Some(replay)) = (node, r, &mut self.m.replay) {
            replay.roots.insert(node, r);
        }
    }

    /// The root `e` of unit `u`.
    fn expression(&mut self, u: UnitId, e: ExprId, in_const: bool) {
        let cx = Ctx::simple(u, self.m.program.unit(u).library);
        self.copy(&cx, e, in_const, None, None);
    }

    /// The root `e` of the unit of `cx`, in the copy `copied`, whose error is at `at`.
    fn copy(
        &mut self,
        cx: &Ctx,
        mut e: ExprId,
        in_const: bool,
        copied: Option<Copied>,
        at: Option<(UnitId, Span)>,
    ) {
        let u = cx.unit;
        while let ExprKind::Parenthesized(x) = self.m.ast(u).expr(e).kind {
            e = x;
        }
        let at = at.unwrap_or((u, self.m.span(u, e)));
        let environment = Environment {
            copied,
            ..Environment::EMPTY
        };
        self.root(Some(Node::Expression(u, e, copied)), at, |m| {
            let before = m.set_environment(environment);
            let r = m.evaluate_unconverted(cx, e, in_const);
            m.leave_environment(before);
            Some(r)
        });
    }

    fn variable(&mut self, v: VariableId) {
        let program = self.m.program;
        if !self.m.the_inferred.contains(&program.variable(v).library) {
            return;
        }
        if let VariableRef::EnumConstant { unit, .. } = program.variable(v).node {
            let span = (self.m.variable_name_span(v)).unwrap_or(Span { start: 0, end: 0 });
            self.root(Some(Node::Constant(v)), (unit, span), |m| {
                m.variable_value(v)
            });
        } else if let Some((u, e)) = the_initializer(self.m, v) {
            self.expression(u, e, true);
        }
    }

    fn values(&mut self, k: ClassId) {
        let library = self.m.program.class(k).library;
        if self.m.the_inferred.contains(&library)
            && let Some(at) = self.m.values_place(k)
        {
            self.root(Some(Node::Values(k)), at, |m| Some(m.replayed_values(k)));
        }
    }

    fn annotations(&mut self, annotations: &'a [ast::Annotation]) {
        for annotation in annotations {
            let u = self.u;
            self.root(None, (u, annotation.span), |m| {
                m.evaluate_annotation(u, annotation);
                None
            });
        }
    }

    fn type_parameters(&mut self, parameters: &'a [ast::TypeParameter]) {
        for p in parameters {
            self.annotations(&p.metadata);
        }
    }

    // -- Declarations --------------------------------------------------------------

    fn library(&mut self, library: LibraryId) {
        let program = self.m.program;
        let units: Vec<UnitId> = (program.library(library).units.iter().copied())
            .filter(|&u| program.unit(u).role != UnitRole::Patch)
            .collect();
        for part in 0..3 {
            for &u in &units {
                self.u = u;
                for d in &program.unit(u).unit.directives {
                    let of = match d.kind {
                        DirectiveKind::Library { .. } => 0,
                        DirectiveKind::Import { .. } | DirectiveKind::Export { .. } => 1,
                        _ => 2,
                    };
                    if of == part {
                        self.annotations(&d.metadata);
                    }
                }
            }
        }
        let declarations: Vec<(UnitId, ast::DeclId, &'a ast::Decl)> = (units.iter())
            .flat_map(|&u| {
                let unit = program.unit(u);
                (unit.unit.declarations.iter()).map(move |&d| (u, d, unit.ast.decl(d)))
            })
            .collect();
        for &(u, _, d) in &declarations {
            self.u = u;
            if let DeclKind::Typedef(x) = &d.kind {
                self.annotations(&d.metadata);
                self.type_parameters(&x.type_params);
            }
        }
        self.classes(&declarations);
        for &(u, _, d) in &declarations {
            self.u = u;
            if let DeclKind::Extension(x) = &d.kind {
                self.annotations(&d.metadata);
                self.type_parameters(&x.type_params);
            }
        }
        for &(u, _, d) in &declarations {
            self.u = u;
            if let DeclKind::ExtensionType(x) = &d.kind {
                self.annotations(&d.metadata);
                self.type_parameters(&x.type_params);
            }
        }
        // The members of an extension and of an extension type are functions and
        // variables of the library.
        for &(u, _, d) in &declarations {
            self.u = u;
            match &d.kind {
                DeclKind::Function(f) => {
                    self.annotations(&d.metadata);
                    self.function(*f);
                }
                DeclKind::Extension(ast::ExtensionDecl { members, .. })
                | DeclKind::ExtensionType(ast::ExtensionTypeDecl { members, .. }) => {
                    self.functions(members, |_| true);
                }
                _ => {}
            }
        }
        for &(u, _, d) in &declarations {
            self.u = u;
            match &d.kind {
                DeclKind::Variables(l) => self.fields(&d.metadata, l),
                DeclKind::Extension(ast::ExtensionDecl { members, .. })
                | DeclKind::ExtensionType(ast::ExtensionTypeDecl { members, .. }) => {
                    self.fields_of(members);
                }
                _ => {}
            }
        }
    }

    fn classes(&mut self, declarations: &[(UnitId, ast::DeclId, &'a ast::Decl)]) {
        let program = self.m.program;
        // The classes of a `with` come before the class that writes it in 3.6.2, and after
        // all the written ones in 3.14.5, whatever the language version of the library is.
        let later = program.platform_since(LanguageVersion::DART_3_14);
        for &(u, id, d) in declarations {
            self.u = u;
            let (parameters, members) = match &d.kind {
                DeclKind::Class(x) => (&x.type_params, &x.members),
                DeclKind::Mixin(x) => (&x.type_params, &x.members),
                DeclKind::Enum(x) => (&x.type_params, &x.members),
                _ => continue,
            };
            let class = program.class_of_decl(u, id);
            if !later {
                self.applications_of(class, (u, d.span));
            }
            self.annotations(&d.metadata);
            if let DeclKind::Enum(x) = &d.kind
                && let Some(k) = class
            {
                self.values(k);
                for (constant, &v) in x.constants.iter().zip(&program.class(k).enum_constants) {
                    self.annotations(&constant.metadata);
                    self.variable(v);
                }
            }
            self.fields_of(members);
            self.type_parameters(parameters);
            for &id in members {
                if let MemberKind::Constructor(k) = &self.m.ast(u).member(id).kind
                    && !k.factory
                {
                    self.constructor(id, k);
                }
            }
            if let Some(k) = class
                && program.class(k).kind == ClassKind::MixinApplication
            {
                let at = (u, self.m.declaration_name(k).map_or(d.span, |x| x.1));
                self.forwarded(self.m.last_application(k), at);
            }
            self.functions(members, |k| k.factory);
        }
        for &(u, id, d) in declarations.iter().filter(|_| later) {
            self.applications_of(program.class_of_decl(u, id), (u, d.span));
        }
    }

    /// The classes without a name that the `with` of `class` makes, one for each mixin.
    fn applications_of(&mut self, class: Option<ClassId>, at: (UnitId, Span)) {
        let Some(k) = class else {
            return;
        };
        let class = self.m.program.class(k);
        // The last one of `class N = A with M;` is `N`.
        let named = usize::from(class.kind == ClassKind::MixinApplication);
        for mixins in 1..=class.mixin_classes.len().saturating_sub(named) {
            self.forwarded((k, mixins), at);
        }
    }

    /// The defaults that the constructors forwarded by `application` copy.
    fn forwarded(&mut self, application: Application, at: (UnitId, Span)) {
        let program = self.m.program;
        let above = program.class(application.0).supertype_class;
        let Some(class) = above.and_then(|k| program.constructors_class(k)) else {
            return;
        };
        let mut constructors: Vec<FunctionElementId> = (program.class(class).constructors)
            .values()
            .copied()
            .filter(|&f| !program.function(f).factory)
            .collect();
        constructors.sort();
        constructors.dedup();
        for f in constructors {
            self.defaults(f, Some(application), Some(at));
        }
    }

    /// The defaults of the constructor `f`, or of the copy of it that `application`
    /// forwards, without the annotations.
    fn defaults(
        &mut self,
        f: FunctionElementId,
        application: Option<Application>,
        at: Option<(UnitId, Span)>,
    ) {
        let Some((_, constructor)) = self.m.written_constructor_of(f) else {
            return;
        };
        for i in 0..constructor.parameters.len() {
            self.default(f, constructor, i, application, at);
        }
    }

    fn default(
        &mut self,
        f: FunctionElementId,
        constructor: &'a ast::Constructor,
        i: usize,
        application: Option<Application>,
        at: Option<(UnitId, Span)>,
    ) {
        let program = self.m.program;
        let p = &constructor.parameters[i];
        let inherited = p.super_ && p.default_value.is_none();
        let written = match (p.default_value, &program.function(f).node) {
            (Some(e), FunctionRef::Constructor { unit, .. }) => Some((*unit, e)),
            (None, _) if inherited => self.m.inherited_default_expression(f, i),
            _ => None,
        };
        let known = |u: UnitId| self.m.the_inferred.contains(&program.unit(u).library);
        let Some((u, e)) = written.filter(|&(u, _)| known(u)) else {
            return;
        };
        let copied = (application.is_some() || inherited).then_some(Copied {
            application,
            constructor: f,
        });
        let cx = Ctx::simple(u, self.m.program.unit(u).library);
        self.copy(&cx, e, false, copied, at);
    }

    fn constructor(&mut self, id: ast::MemberId, k: &'a ast::Constructor) {
        let u = self.u;
        let program = self.m.program;
        self.annotations(&self.m.ast(u).member(id).metadata);
        // A constructor of an extension type is a function, with them in its body.
        let of_class = (self.m.graph.constructor_of(program, u, id))
            .and_then(|f| program.function(f).class)
            .is_none_or(|k| program.class(k).kind != ClassKind::ExtensionType);
        if of_class {
            self.initializers(k);
        }
        let f = self.m.graph.constructor_of(program, u, id);
        for (i, p) in k.parameters.iter().enumerate() {
            self.annotations(&p.metadata);
            match f {
                Some(f) => self.default(f, k, i, None, None),
                None => {
                    if let Some(e) = p.default_value {
                        self.expression(u, e, false);
                    }
                }
            }
        }
        if !of_class {
            self.initializers(k);
        }
        self.body(&k.body);
    }

    fn initializers(&mut self, k: &'a ast::Constructor) {
        for x in k.initializers.iter() {
            let (ast::Initializer::Field { span, .. }
            | ast::Initializer::Super { span, .. }
            | ast::Initializer::Redirect { span, .. }
            | ast::Initializer::Assert { span, .. }) = x;
            self.sites_in(*span);
        }
    }

    /// The methods of `members` and the constructors that `included` says.
    fn functions(&mut self, members: &'a [ast::MemberId], included: fn(&ast::Constructor) -> bool) {
        for &id in members {
            let member = self.m.ast(self.u).member(id);
            match &member.kind {
                MemberKind::Method(f) => {
                    self.annotations(&member.metadata);
                    self.function(*f);
                }
                MemberKind::Constructor(k) if included(k) => self.constructor(id, k),
                _ => {}
            }
        }
    }

    fn fields_of(&mut self, members: &'a [ast::MemberId]) {
        for &id in members {
            let member = self.m.ast(self.u).member(id);
            if let MemberKind::Field(l) = &member.kind {
                self.fields(&member.metadata, l);
            }
        }
    }

    fn fields(&mut self, metadata: &'a [ast::Annotation], l: &'a ast::VariableList) {
        for v in l.variables.iter() {
            self.annotations(metadata);
            match v.initializer {
                Some(e) if l.const_ => self.expression(self.u, e, true),
                Some(e) => self.sites_in(self.m.span(self.u, e)),
                None => {}
            }
        }
    }

    fn function(&mut self, f: ast::FunctionId) {
        let function = self.m.ast(self.u).function(f);
        self.type_parameters(&function.type_params);
        let parameters = function.parameters.as_deref().unwrap_or_default();
        for p in parameters {
            self.annotations(&p.metadata);
            if let Some(e) = p.default_value {
                self.expression(self.u, e, false);
            }
        }
        self.body(&function.body);
    }

    fn body(&mut self, body: &ast::FunctionBody) {
        let a = self.m.ast(self.u);
        match body {
            ast::FunctionBody::Block(s) => self.sites_in(a.stmt(*s).span),
            ast::FunctionBody::Expression(e) => self.sites_in(a.expr(*e).span),
            ast::FunctionBody::Empty | ast::FunctionBody::Native(_) => {}
        }
    }

    // -- Sites ---------------------------------------------------------------------

    /// The roots inside `span`, in the order of the text.
    fn sites_in(&mut self, span: Span) {
        let u = self.u;
        let sites = match self.sites.get(&u) {
            Some(sites) => sites.clone(),
            None => {
                let sites: Sites<'a> = Rc::new(sites(self.m, u));
                self.sites.insert(u, sites.clone());
                sites
            }
        };
        let mut i = sites.partition_point(|(s, _)| s.start < span.start);
        while let Some(&(at, site)) = sites.get(i).filter(|(s, _)| s.start < span.end) {
            self.site(site);
            // What is inside a root went with it.
            i += 1;
            while sites.get(i).is_some_and(|(s, _)| s.start < at.end) {
                i += 1;
            }
        }
    }

    fn site(&mut self, site: Site<'a>) {
        let u = self.u;
        let a = self.m.ast(u);
        match site {
            Site::Expression(e) => self.expression(u, e, true),
            Site::Operand(e) => {
                let cx = Ctx {
                    of_pattern: true,
                    ..Ctx::simple(u, self.m.program.unit(u).library)
                };
                self.copy(&cx, e, false, None, None);
            }
            Site::Variable(v) => self.variable(v),
            Site::Local(offset) => {
                let declared = self.m.declared_constant(u, offset);
                if let Some(e) = declared.and_then(|x| x.initializer) {
                    self.expression(u, e, true);
                }
            }
            Site::Values(k) => self.values(k),
            Site::Annotation(x) => self.annotations(std::slice::from_ref(x)),
            Site::Function(f) => self.function(f),
            Site::Switch(s) => {
                let StmtKind::Switch { value, cases, .. } = &a.stmt(s).kind else {
                    return;
                };
                self.sites_in(a.expr(*value).span);
                for case in cases.iter() {
                    if let Some(p) = case.pattern {
                        self.sites_in(a.pattern(p).span);
                    }
                    if let Some(e) = case.guard {
                        self.sites_in(a.expr(e).span);
                    }
                }
                for s in cases.iter().flat_map(|case| case.body.iter()) {
                    self.sites_in(a.stmt(*s).span);
                }
            }
        }
    }
}

/// What [`Roots`] evaluates in unit `u`.
fn sites<'a>(m: &Engine<'a>, u: UnitId) -> Vec<(Span, Site<'a>)> {
    let (program, a) = (m.program, m.ast(u));
    let mut sites: Vec<(Span, Site<'a>)> = Vec::new();
    for (i, x) in a.exprs.iter().enumerate() {
        let e = ExprId(i as u32);
        let site = match &x.kind {
            ExprKind::InstanceCreation {
                keyword: Some(ast::CreationKeyword::Const),
                ..
            }
            | ExprKind::List { const_: true, .. }
            | ExprKind::SetOrMap { const_: true, .. }
            | ExprKind::Record { const_: true, .. } => Some(Site::Expression(e)),
            ExprKind::Call { target, .. } => {
                let shorthand = &a.expr(*target).kind;
                matches!(shorthand, ExprKind::DotShorthand { const_: true, .. })
                    .then_some(Site::Expression(e))
            }
            ExprKind::FunctionExpression(f) => Some(Site::Function(*f)),
            ExprKind::Identifier(_) | ExprKind::Property { .. } | ExprKind::DotShorthand { .. } => {
                read(m, u, e)
            }
            _ => None,
        };
        sites.extend(site.map(|site| (x.span, site)));
        if let ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } = &x.kind {
            for_in_annotations(elements, &mut sites);
        }
    }
    for l in a.local_constants() {
        for v in l.variables.iter() {
            if let Some(e) = v.initializer {
                sites.push((a.expr(e).span, Site::Local(v.name.span.start)));
            }
        }
    }
    for p in &a.patterns {
        match &p.kind {
            PatternKind::Constant(e) => sites.push((a.expr(*e).span, Site::Expression(*e))),
            PatternKind::Relational { value: e, .. } => {
                sites.push((a.expr(*e).span, Site::Operand(*e)));
            }
            PatternKind::Map { entries, .. } => {
                let keys = entries.iter().map(|x| x.key);
                sites.extend(keys.map(|e| (a.expr(e).span, Site::Operand(e))));
            }
            _ => {}
        }
    }
    let patterns = program.library(program.unit(u).library).features.version()
        >= dartforge_frontend::features::LanguageVersion::new(3, 0);
    for (i, s) in a.stmts.iter().enumerate() {
        match &s.kind {
            StmtKind::Function(f) => sites.push((a.function(*f).span, Site::Function(*f))),
            StmtKind::Switch { .. } if patterns => {
                sites.push((s.span, Site::Switch(StmtId(i as u32))));
            }
            StmtKind::ForIn {
                target: ForInTarget::Declared { metadata, .. },
                ..
            } => annotation_sites(metadata, &mut sites),
            _ => {}
        }
    }
    let local = a.local_metadata.iter().map(|(_, x)| x);
    for metadata in local.chain(a.loop_metadata.iter().map(|(_, x)| x)) {
        annotation_sites(metadata, &mut sites);
    }
    sites.sort_by_key(|(s, _)| (s.start, Reverse(s.end)));
    sites
}

fn annotation_sites<'a>(metadata: &'a [ast::Annotation], sites: &mut Vec<(Span, Site<'a>)>) {
    sites.extend(metadata.iter().map(|x| (x.span, Site::Annotation(x))));
}

/// The annotations of the variables of a `for` inside a collection.
fn for_in_annotations<'a>(elements: &'a [CollectionElement], sites: &mut Vec<(Span, Site<'a>)>) {
    let mut left: Vec<&'a CollectionElement> = elements.iter().collect();
    while let Some(element) = left.pop() {
        match element {
            CollectionElement::ForIn { target, body, .. } => {
                if let ForInTarget::Declared { metadata, .. } = target {
                    annotation_sites(metadata, sites);
                }
                left.push(body);
            }
            CollectionElement::For { body, .. } => left.push(body),
            CollectionElement::If { then, else_, .. } => {
                left.push(then);
                left.extend(else_.as_deref());
            }
            _ => {}
        }
    }
}

/// The constant that `e` of unit `u` reads.
fn read<'a>(m: &Engine<'a>, u: UnitId, e: ExprId) -> Option<Site<'a>> {
    let program = m.program;
    let v = match m.denoted(u, e).as_deref() {
        Some(
            Resolved::Element(Element::Variable(v))
            | Resolved::Member {
                member: MemberRef::Variable(v),
                ..
            },
        ) => *v,
        Some(
            Resolved::Element(Element::Function(f))
            | Resolved::Member {
                member: MemberRef::Function(f),
                ..
            }
            | Resolved::ExtensionMember { member: f, .. },
        ) => {
            let function = program.function(*f);
            if let Some(k) = super::enum_values_owner(program, function) {
                return Some(Site::Values(k));
            }
            (function.variable).filter(|_| function.kind == FunctionKind::ImplicitAccessor)?
        }
        Some(Resolved::Local(_)) | None => {
            let unit = m.body.units.get(u.0 as usize)?;
            let offset = unit.local_declaration(e)?;
            return m.declared_constant(u, offset).map(|_| Site::Local(offset));
        }
        _ => return None,
    };
    program.variable(v).const_.then_some(Site::Variable(v))
}
