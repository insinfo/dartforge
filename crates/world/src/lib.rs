//! Closed world over the element model: what of the user's program and of the
//! packages is reachable from the roots.
//!
//! It is Bacon's RTA in the shape of dart2js's `ResolutionWorldBuilder`
//! (`pkg/compiler/lib/src/universe/resolution_world_builder.dart:196-240`):
//! two sets that only grow — **instantiated** classes and invoked
//! **selectors** — and the rule "an instance member is live if its class is
//! instantiated **and** its name is a live selector". The impact of each
//! element is computed when it enters the queue
//! (`resolution/enqueuer.dart:283-302`), so dead code is never traversed.
//!
//! The crate knows no backend. What only the backend knows — what the runtime
//! calls by name, what interop exposes — comes in through the [`Roots`].
//!
//! Conservativeness decisions (the contract is in `docs/JS-PRODUCAO.md` §1.7):
//!
//! * selector by name **restricted by the receiver type**: `foo` called only
//!   on receivers of static type `T` keeps `foo` live in the classes reachable
//!   from `T` — `T` itself, the superclasses it inherits from (the member
//!   lives in the owner, not in the receiver), the subclasses that override it
//!   and the hierarchy that an instantiated subtype of `T` brings in (a mixin
//!   applied or an interface implemented only in the subclass). A dynamic or
//!   unknown receiver (`dynamic`, an inference gap) records the selector
//!   unrestricted, as before — nothing is ever pruned for lack of information;
//! * selector **by kind**: read/call (`foo`) and write (`foo_=`) are distinct
//!   selectors, like the keys of `instance_members`. Names that come from
//!   outside the program (the runtime calling by string) apply to both kinds;
//!   uses in the program record the exact kind;
//! * operators, `Object` members and `call` are live in every instantiated
//!   class, and so are the members that implement an SDK supertype (the
//!   precompiled runtime calls those names without the program seeing it);
//! * three class levels — dead, type only (identity and rti) and
//!   instantiated — which are the three reachabilities of
//!   `docs/PESQUISA-OTIMIZACAO.md` §5.

mod constants;
mod impact;
mod params;
mod units;
pub use units::{Graph, Units};

pub use constants::{Constants, ParamKey};

use dartforge_elements::model::UnitId;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionKind, FunctionRef, LibraryId, Program,
    VariableId, VariableRef,
};
use dartforge_frontend::ast;
use dartforge_intern::{Interner, SymbolId};
use dartforge_types::resolve::OutlineTypes;
use dartforge_types::resolved::BodyTypes;
use dartforge_types::table::{Type, TypeTable};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::collections::VecDeque;
use std::sync::Arc;

/// Supertype closure of every class, computed once: `sub ⊑ sup` becomes a
/// bit test (`docs/JS-PRODUCAO-TAMANHO.md` §2.1). The chain is the nominal
/// one — the class itself, superclass, applied mixins, interfaces and `on`,
/// transitively —, without type arguments (conservative for generics).
pub struct Hierarchy {
    words: usize,
    bits: Vec<u64>,
    lists: Vec<Vec<ClassId>>,
}

impl Hierarchy {
    pub fn new(p: &Program, interner: &Interner) -> Hierarchy {
        let n = p.classes.len();
        let core_class = |name: &str| {
            let name = interner.lookup(name)?;
            match p.library(p.core?).declared.get(&name)?.getter? {
                Element::Class(c) => Some(c),
                _ => None,
            }
        };
        // The element model gives no superclass to an enum, which in JavaScript
        // extends `_Enum` (it implements `Enum`), nor to a mixin.
        let enum_super = core_class("_Enum").or_else(|| core_class("Enum"));
        let object = core_class("Object");
        let implied = |kind: ClassKind| match kind {
            ClassKind::Enum => enum_super,
            ClassKind::Mixin => object,
            _ => None,
        };
        let words = n.div_ceil(64).max(1);
        let mut h = Hierarchy {
            words,
            bits: vec![0; n * words],
            lists: vec![Vec::new(); n],
        };
        // 0 = to do, 1 = in progress (cycle: the class keeps what it already
        // has), 2 = done.
        let mut state = vec![0u8; n];
        for root in 0..n {
            if state[root] != 0 {
                continue;
            }
            // Post-order DFS without recursion: each class merges its parents' bits.
            let mut stack: Vec<(usize, bool)> = vec![(root, false)];
            while let Some((c, parents_done)) = stack.pop() {
                if parents_done {
                    let base = c * words;
                    h.bits[base + c / 64] |= 1 << (c % 64);
                    let k = p.class(ClassId(c as u32));
                    let parents: Vec<usize> = k
                        .supertype_class
                        .iter()
                        .chain(k.mixin_classes.iter())
                        .chain(k.interface_classes.iter())
                        .chain(k.on_classes.iter())
                        .copied()
                        .chain(implied(k.kind))
                        .map(|x| x.0 as usize)
                        .collect();
                    for q in parents {
                        if q == c || q >= n {
                            continue;
                        }
                        for w in 0..words {
                            let v = h.bits[q * words + w];
                            h.bits[base + w] |= v;
                        }
                    }
                    state[c] = 2;
                    continue;
                }
                if state[c] != 0 {
                    continue;
                }
                state[c] = 1;
                stack.push((c, true));
                let k = p.class(ClassId(c as u32));
                for q in k
                    .supertype_class
                    .iter()
                    .chain(k.mixin_classes.iter())
                    .chain(k.interface_classes.iter())
                    .chain(k.on_classes.iter())
                    .copied()
                    .chain(implied(k.kind))
                {
                    let q = q.0 as usize;
                    if q < n && state[q] == 0 {
                        stack.push((q, false));
                    }
                }
            }
        }
        for c in 0..n {
            let base = c * words;
            let mut l = Vec::new();
            for w in 0..words {
                let mut v = h.bits[base + w];
                while v != 0 {
                    let b = v.trailing_zeros() as usize;
                    l.push(ClassId((w * 64 + b) as u32));
                    v &= v - 1;
                }
            }
            h.lists[c] = l;
        }
        h
    }
    /// `sub ⊑ sup` in the nominal chain (the class itself included).
    pub fn is_subtype(&self, sub: ClassId, sup: ClassId) -> bool {
        let (a, b) = (sub.0 as usize, sup.0 as usize);
        if a * self.words >= self.bits.len() {
            return sub == sup;
        }
        (self.bits[a * self.words + b / 64] >> (b % 64)) & 1 == 1
    }
    /// The supertypes of `c`, itself included, in id order.
    pub fn supertypes(&self, c: ClassId) -> &[ClassId] {
        self.lists
            .get(c.0 as usize)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
}

/// The instantiated classes, as the cone rule ([`Instantiated::reaches`]) asks
/// for them.
#[derive(Clone)]
struct Instantiated {
    /// The instantiated subtypes of each class.
    subtypes: Vec<Vec<ClassId>>,
    /// For each class, a bit for every class that shares an instantiated
    /// subtype with it: the rows of [`Hierarchy`] of its instantiated subtypes,
    /// together.
    related: Vec<u64>,
}

impl Instantiated {
    fn new(h: &Hierarchy) -> Instantiated {
        Instantiated {
            subtypes: vec![Vec::new(); h.lists.len()],
            related: vec![0; h.bits.len()],
        }
    }

    /// `k` is instantiated from now on.
    fn add(&mut self, h: &Hierarchy, k: ClassId) {
        let row = |c: ClassId| c.0 as usize * h.words..(c.0 as usize + 1) * h.words;
        for &t in h.supertypes(k) {
            self.subtypes[t.0 as usize].push(k);
            for (related, own) in self.related[row(t)].iter_mut().zip(&h.bits[row(k)]) {
                *related |= own;
            }
        }
    }

    /// The cone reach rule: the member of owner `member` serves a receiver of
    /// static type `cone` if they are the same class, if one is an ancestor of
    /// the other (inherited or overridden) or if some **instantiated** subtype
    /// of the cone has the member in its chain (the subtype brings a
    /// mixin/interface outside the cone's hierarchy).
    fn reaches(&self, h: &Hierarchy, member: ClassId, cone: ClassId) -> bool {
        let (m, c) = (member.0 as usize, cone.0 as usize);
        (self.related.get(m * h.words + c / 64)).is_some_and(|w| (w >> (c % 64)) & 1 == 1)
            || h.is_subtype(member, cone)
            || h.is_subtype(cone, member)
    }
}

/// The analyzed program, borrowed from whoever compiled it.
#[derive(Clone, Copy)]
pub struct WorldInput<'a> {
    pub program: &'a Program,
    pub interner: &'a Interner,
    pub table: &'a TypeTable,
    pub outline: &'a OutlineTypes,
    pub bodies: &'a BodyTypes,
}

/// What the Dart program does not see, but which calls or creates its code.
#[derive(Default, Clone)]
pub struct Roots {
    /// `main` and whatever else is called from outside.
    pub functions: Vec<FunctionElementId>,
    pub variables: Vec<VariableId>,
    /// Instantiated by code we do not see.
    pub instantiated_classes: Vec<ClassId>,
    /// Instantiated by code we do not see, given only their type: from the
    /// moment the program mentions them (`Struct.create<T>()`, `pointer.ref`,
    /// the parameter of an FFI callback).
    pub classes_created_by_type: Vec<ClassId>,
    /// At least type identity (shell and rti rules).
    pub type_classes: Vec<ClassId>,
    /// Instantiated and with **all** members live (`@JSExport`).
    pub all_members_classes: Vec<ClassId>,
    /// Names called from outside the program (`dart.dsend(o, "toJson")` in
    /// the runtime): they apply to every instantiated class.
    pub selectors: Vec<String>,
    /// Selectors whose kind is known (`name` for a read or call, `name_=`
    /// for a write: the production verifier's fixes), recorded as they are
    /// rather than as both kinds like [`Roots::selectors`].
    pub exact_selectors: Vec<String>,
    /// Constructors whose static tearoff is referenced from outside.
    pub tearoffs: Vec<FunctionElementId>,
    /// The interceptors of JavaScript's own errors (`Error`, `TypeError`,
    /// `RangeError` tags): instantiated once a JavaScript exception can
    /// reach Dart code (`Engine::open_js_errors`).
    pub js_error_classes: Vec<ClassId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClassLevel {
    Dead,
    /// Identity: shell, `addRtiResources`, rti rules, live statics.
    Type,
    /// Constructed: instance members eligible by selector.
    Instantiated,
}

/// A node of [`Engine::edges`]: the kind in the two high bits.
pub(crate) fn node(c: Cause) -> u32 {
    match c {
        Cause::Root => 0,
        Cause::Function(f) => (1 << 30) | f.0,
        Cause::Variable(v) => (2 << 30) | v.0,
        Cause::Class(c) => (3 << 30) | c.0,
    }
}

/// Who pulled an element into the world (the first one that did).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Root,
    Function(FunctionElementId),
    Variable(VariableId),
    Class(ClassId),
}

#[derive(Default, Debug, Clone)]
pub struct Statistics {
    pub user_classes: usize,
    pub instantiated_classes: usize,
    pub type_classes: usize,
    pub user_functions: usize,
    pub live_functions: usize,
    pub live_variables: usize,
    pub selectors: usize,
    /// Selectors with a receiver restriction (`foo` only in the cone of `T`).
    pub restricted_selectors: usize,
    pub processed_items: usize,
}

/// The result: what is live.
pub struct World {
    /// [`Engine::deferred_entries`], in the order they were met.
    deferred_entries: Vec<(LibraryId, SymbolId, Element)>,
    preserve_constant_conditions: bool,
    constant_asserts_disabled: bool,
    elided_const_initializers: HashSet<(UnitId, dartforge_frontend::ast::ExprId)>,
    weak_calls: HashMap<(UnitId, dartforge_frontend::ast::ExprId), FunctionElementId>,
    classes: Vec<ClassLevel>,
    functions: Vec<bool>,
    variables: Vec<bool>,
    tearoffs: Vec<bool>,
    selectors: HashSet<String>,
    /// Names written only in `JS()` *templates* (`#.split(#)`): string-keyed
    /// JavaScript properties, which reach every class but the
    /// [`World::dartx_classes`].
    template_selectors: HashSet<String>,
    /// Names a `JS()` *template* only calls (`#.entries()`): they reach the
    /// methods of every class but the [`World::dartx_classes`], never a
    /// getter or a field.
    template_calls: HashSet<String>,
    /// Native classes whose members the emitter keys by `dartx` (or private)
    /// symbols (`JSString`, `JSArray`…): a string-keyed property never
    /// reaches them.
    dartx_classes: HashSet<ClassId>,
    /// Closed-world restriction by receiver type: `name` called only on
    /// receivers of known static type is live only in the listed cones. The
    /// list per name is sorted (determinism).
    sel_cone: HashMap<String, Vec<ClassId>>,
    cause_fn: Vec<Option<Cause>>,
    cause_class: Vec<Option<Cause>>,
    cause_var: Vec<Option<Cause>>,
    pub stats: Statistics,
    /// Computed with the SDK in the fixed point (`Options::include_sdk`).
    pub include_sdk: bool,
    hier: Arc<Hierarchy>,
    instantiated: Arc<Instantiated>,
    /// Words of the live `JS()` *templates* (JavaScript names).
    pub js_names: HashSet<String>,
    /// Parameters proved always `null` (`params.rs`), sorted.
    null_params: Vec<ParamKey>,
    /// [`World::in_instance_prototype_chain`], per class.
    proto_chain: Vec<bool>,
    /// [`World::records_seen`].
    records_seen: bool,
}

/// The instantiated classes and their superclasses, transitively.
fn prototype_chains(p: &dartforge_elements::model::Program, classes: &[ClassLevel]) -> Vec<bool> {
    let mut out = vec![false; classes.len()];
    for (i, level) in classes.iter().enumerate() {
        if *level != ClassLevel::Instantiated {
            continue;
        }
        let mut cur = Some(ClassId(i as u32));
        while let Some(c) = cur {
            let k = c.0 as usize;
            if k >= out.len() || out[k] {
                break;
            }
            out[k] = true;
            cur = p.class(c).supertype_class;
        }
    }
    out
}

impl World {
    /// A proven constant initializer with no runtime reads.
    pub fn elided_const_initializer(
        &self,
        unit: UnitId,
        expr: dartforge_frontend::ast::ExprId,
    ) -> bool {
        self.elided_const_initializers.contains(&(unit, expr))
    }

    /// The target of a normalized weak use, without keeping it alive.
    pub fn weak_reference(
        &self,
        unit: UnitId,
        expr: dartforge_frontend::ast::ExprId,
    ) -> Option<(FunctionElementId, bool)> {
        self.weak_calls
            .get(&(unit, expr))
            .map(|&f| (f, self.is_live_function(f)))
    }

    /// The parameters proved always `null`: the emitter hands them to its
    /// [`Constants`] ([`Constants::set_null_params`]) so it folds the same
    /// conditions the world did.
    pub fn null_params(&self) -> &[ParamKey] {
        &self.null_params
    }
    /// The deferred accesses a [`Computation::split_deferred`] world did not
    /// traverse: the importing library, the prefix and the element.
    pub fn deferred_entries(&self) -> &[(LibraryId, SymbolId, Element)] {
        &self.deferred_entries
    }
    pub fn class_level(&self, c: ClassId) -> ClassLevel {
        self.classes
            .get(c.0 as usize)
            .copied()
            .unwrap_or(ClassLevel::Dead)
    }
    /// `c` is an instantiated class or the superclass (transitively) of one:
    /// an object whose prototype chain reaches `c`'s prototype may exist.
    /// Interfaces and mixins do not count (their members and tags are copied).
    /// Some record type or record value may exist at run time: a record
    /// type or literal in live code, or `RecordImpl` instantiated.
    pub fn records_seen(&self) -> bool {
        self.records_seen
    }
    /// The instantiated classes below `c` (itself included when
    /// instantiated): the classes a receiver of static class `c` can have.
    pub fn instantiated_subtypes(&self, c: ClassId) -> &[ClassId] {
        (self.instantiated.subtypes)
            .get(c.0 as usize)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
    /// `sub ⊑ sup` in the nominal class hierarchy ([`Hierarchy::is_subtype`]).
    pub fn is_subclass(&self, sub: ClassId, sup: ClassId) -> bool {
        self.hier.is_subtype(sub, sup)
    }
    pub fn in_instance_prototype_chain(&self, c: ClassId) -> bool {
        self.proto_chain.get(c.0 as usize).copied().unwrap_or(false)
    }
    pub fn is_live_function(&self, f: FunctionElementId) -> bool {
        self.functions.get(f.0 as usize).copied().unwrap_or(false)
    }
    pub fn is_live_variable(&self, v: VariableId) -> bool {
        self.variables.get(v.0 as usize).copied().unwrap_or(false)
    }
    pub fn selector(&self, name: &str) -> bool {
        self.selectors.contains(name)
            || self.template_selectors.contains(name)
            || self.template_calls.contains(name)
    }
    /// The members of `class` are keyed by symbols (`dartx`, private): a
    /// `.name` in the text never reaches them.
    pub fn dartx_class(&self, class: ClassId) -> bool {
        self.dartx_classes.contains(&class)
    }
    /// Some use with a receiver of known type recorded `name` (even if
    /// restricted to another cone). The forwarder filter uses it so as not to
    /// emit too little; member pruning uses [`World::selector_live_for`].
    pub fn has_restriction(&self, name: &str) -> bool {
        self.sel_cone.contains_key(name)
    }
    /// `name` keeps a member of `class` live: an unrestricted selector applies
    /// to all classes; a restricted one, only to the classes reachable from
    /// the receiver's cone (the same rule as the fixed point, `Instantiated::reaches`).
    pub fn selector_live_for(&self, _program: &Program, name: &str, class: ClassId) -> bool {
        if self.selectors.contains(name)
            || ((self.template_selectors.contains(name) || self.template_calls.contains(name))
                && !self.dartx_classes.contains(&class))
        {
            return true;
        }
        let Some(cones) = self.sel_cone.get(name) else {
            return false;
        };
        cones
            .iter()
            .any(|c| self.instantiated.reaches(&self.hier, class, *c))
    }
    /// The live selectors, in alphabetical order (the set is a `HashSet`).
    pub fn selectors(&self) -> impl Iterator<Item = &str> {
        let mut v: Vec<&str> = self.selectors.iter().map(String::as_str).collect();
        v.sort_unstable();
        v.into_iter()
    }
    pub fn ctor_tearoff(&self, f: FunctionElementId) -> bool {
        self.tearoffs.get(f.0 as usize).copied().unwrap_or(false)
    }
    pub fn function_cause(&self, f: FunctionElementId) -> Option<Cause> {
        self.cause_fn.get(f.0 as usize).copied().flatten()
    }
    pub fn class_cause(&self, c: ClassId) -> Option<Cause> {
        self.cause_class.get(c.0 as usize).copied().flatten()
    }
    pub fn variable_cause(&self, v: VariableId) -> Option<Cause> {
        self.cause_var.get(v.0 as usize).copied().flatten()
    }
}

/// An element waiting to have its impact computed.
#[derive(Clone, Copy, Debug)]
enum Item {
    Function(FunctionElementId),
    Variable(VariableId),
    /// Initializers of the instance fields of an instantiated class.
    Fields(ClassId),
}

/// Options of the computation.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// The `dart:` libraries enter the fixed point like the program's (the
    /// production profile with the SDK compiled by our own pipeline,
    /// `docs/JS-PRODUCAO-SDK-PROPRIO.md` §4). Requires the SDK bodies to be
    /// inferred. Without it, the SDK is a boundary, as always.
    pub include_sdk: bool,
    /// `assert`s disabled (the production profile's default, as in
    /// `dart2js`): their bodies are not traversed, and the conditions that
    /// only they changed become constants (`constants.rs`).
    pub without_asserts: bool,
    /// Keep evaluations of proven constant conditions reachable when the backend
    /// executes them rather than replacing their expressions with literals.
    pub preserve_constant_conditions: bool,
    /// No record value or record type exists at run time (assumed, then
    /// checked: [`World::records_seen`]). The `dart:_rti` branches for the
    /// record kind fold away (`constants.rs`).
    pub without_records: bool,
    /// No legacy (`T*`) type exists at run time (assumed in sound null
    /// safety, then checked against the emitted recipes).
    pub without_legacy: bool,
    /// No function type exists at run time (assumed, then checked against
    /// the emitted text: no closure, tear-off or recipe with a function
    /// type). The `dart:_rti` branches for the function kinds and the
    /// recipe syntax of function types fold away (`constants.rs`).
    pub without_functions: bool,
    /// No function type is ever the target of a subtype test (assumed,
    /// then checked against the emitted text: every function-type recipe is
    /// a closure's signature). The tests of `t`'s kind against the function
    /// kinds in `_isSubtype` fold away (`constants.rs`).
    pub without_function_targets: bool,
    /// No generic function type exists at run time (assumed, then checked
    /// against the emitted text: no recipe with a generic function type and
    /// no generic instantiation). The generic-function kinds, the `^` recipe
    /// syntax and the parser's generic-function `case` fold away
    /// (`constants.rs`).
    pub without_generic_functions: bool,
    /// No dynamic call passes named arguments (assumed, then checked
    /// against the emitted text): the `named` parameters of the runtime's
    /// dynamic-call helpers are always `null` (`constants.rs`).
    pub without_dynamic_named: bool,
}

/// Computes the world. Deterministic: the queue is FIFO, the roots are
/// sorted, and the result (the sets) is the least fixed point, which does not
/// depend on order.
pub fn compute(e: WorldInput<'_>, r: &Roots) -> World {
    compute_with(e, r, Options::default())
}

/// Constant whose value the emitter folds at the use site (DDC's
/// `shouldInlineConstant`, `kernel/constants.dart:105-120`): a `const` with a
/// numeric, boolean or null literal initializer, or a *string* of fewer than
/// 32 units. It is the same criterion as
/// `emit_js::own_sdk::inlinable_literal`.
pub fn is_inlinable_constant(p: &Program, v: VariableId) -> bool {
    inlinable_constant_depth(p, v, 0)
}

/// [`is_inlinable_constant`], following aliases (`static const String
/// separatorString = _commaString;` in `dart:_recipe_syntax`): the alias
/// folds to the value of the constant it names, which DDC's constant
/// evaluator also does. The same rule is `dartforge_emit_js::own_sdk::inline_constant`.
fn inlinable_constant_depth(p: &Program, v: VariableId, depth: usize) -> bool {
    let var = p.variable(v);
    // An extension static is read through the key `L['Ext|x']`, without folding.
    if !var.const_ || var.extension.is_some() || depth > 8 {
        return false;
    }
    let (unit, init) = match var.node {
        VariableRef::TopLevel { unit, decl, index } => match &p.unit(unit).ast.decl(decl).kind {
            ast::DeclKind::Variables(l) => {
                (unit, l.variables.get(index).and_then(|x| x.initializer))
            }
            _ => return false,
        },
        VariableRef::Field {
            unit,
            member,
            index,
        } => match &p.unit(unit).ast.member(member).kind {
            ast::MemberKind::Field(l) => (unit, l.variables.get(index).and_then(|x| x.initializer)),
            _ => return false,
        },
        _ => return false,
    };
    let Some(x) = init else { return false };
    fn literal(a: &ast::Ast, x: ast::ExprId) -> bool {
        match &a.expr(x).kind {
            ast::ExprKind::Int(_)
            | ast::ExprKind::Double(_)
            | ast::ExprKind::Bool(_)
            | ast::ExprKind::Null => true,
            ast::ExprKind::String(lit) => lit.constant_value().is_some_and(|v| v.utf16_len() < 32),
            ast::ExprKind::Unary {
                op: ast::UnaryOp::Neg,
                operand,
            } => matches!(
                a.expr(*operand).kind,
                ast::ExprKind::Int(_) | ast::ExprKind::Double(_)
            ),
            ast::ExprKind::Parenthesized(i) => literal(a, *i),
            _ => false,
        }
    }
    let a = &p.unit(unit).ast;
    if literal(a, x)
        || const_string_value(p, v).is_some_and(|s| s.len() < 32)
        || const_int_value(p, v).is_some()
    {
        return true;
    }
    match const_alias(p, v, a, x) {
        Some(target) => inlinable_constant_depth(p, target, depth + 1),
        None => false,
    }
}

/// The constant variable that the initializer `x` of `v` names with a plain
/// identifier: a static of `v`'s class or a declaration of its library.
pub fn const_alias(p: &Program, v: VariableId, a: &ast::Ast, x: ast::ExprId) -> Option<VariableId> {
    let ast::ExprKind::Identifier(n) = &a.expr(x).kind else {
        return None;
    };
    let var = p.variable(v);
    let as_variable = |el: Element| match el {
        Element::Variable(t) => Some(t),
        Element::Function(f) => p.function(f).variable,
        _ => None,
    };
    if let Some(c) = var.class
        && let Some(f) = p.class(c).static_members.get(&n.sym)
    {
        return p.function(*f).variable;
    }
    let lib = p.library(var.library);
    lib.declared
        .get(&n.sym)
        .or_else(|| lib.scope.get(&n.sym))
        .and_then(|b| b.getter)
        .and_then(as_variable)
}

/// The value of a `const` int computed from int literals and other such
/// constants with `<<`, `>>`, `|`, `&`, `^`, `+`, `-` and `*`, every operand
/// and the result in `0..2^30`: the emitter folds it at the use site
/// (`DARTFORGE_JSPROD_FOLD_CONST_INTS=0` leaves it alone). The same rule is
/// `dartforge_emit_js::own_sdk::const_int_value`.
pub fn const_int_value(p: &Program, v: VariableId) -> Option<i64> {
    if dartforge_elements::env_switch!("DARTFORGE_JSPROD_FOLD_CONST_INTS").is_some_and(|x| x == "0")
    {
        return None;
    }
    const_int_depth(p, v, 0)
}

fn const_int_depth(p: &Program, v: VariableId, depth: usize) -> Option<i64> {
    let var = p.variable(v);
    if !var.const_ || var.extension.is_some() || depth > 8 {
        return None;
    }
    let (unit, x) = const_initializer(p, v)?;
    const_int_expr(p, v, unit, x, depth)
}

fn const_int_expr(
    p: &Program,
    v: VariableId,
    unit: dartforge_elements::model::UnitId,
    x: ast::ExprId,
    depth: usize,
) -> Option<i64> {
    const LIMIT: i64 = 1 << 30;
    let a = &p.unit(unit).ast;
    let value = match &a.expr(x).kind {
        ast::ExprKind::Int(span) => int_literal_value(&p.unit(unit).source[span.start..span.end])?,
        ast::ExprKind::Parenthesized(i) => const_int_expr(p, v, unit, *i, depth)?,
        ast::ExprKind::Identifier(_) => const_int_depth(p, const_alias(p, v, a, x)?, depth + 1)?,
        ast::ExprKind::Binary { op, left, right } => {
            let l = const_int_expr(p, v, unit, *left, depth)?;
            let r = const_int_expr(p, v, unit, *right, depth)?;
            match op {
                ast::BinaryOp::Shl if r < 31 => l << r,
                ast::BinaryOp::Shr if r < 31 => l >> r,
                ast::BinaryOp::BitOr => l | r,
                ast::BinaryOp::BitAnd => l & r,
                ast::BinaryOp::BitXor => l ^ r,
                ast::BinaryOp::Add => l + r,
                ast::BinaryOp::Sub => l - r,
                ast::BinaryOp::Mul => l.checked_mul(r)?,
                _ => return None,
            }
        }
        _ => return None,
    };
    (0..LIMIT).contains(&value).then_some(value)
}

/// The value of a `const` string whose initializer only interpolates `int`
/// constants written as decimal or hexadecimal literals (`'$pushNeverExtension'`
/// in `dart:_recipe_syntax`), with ASCII text around them: Dart's
/// `int.toString()` of such a value is its decimal digits, on every
/// platform. `None` for anything else. `DARTFORGE_JSPROD_FOLD_CONST_STRINGS=0`
/// leaves them alone.
pub fn const_string_value(p: &Program, v: VariableId) -> Option<String> {
    if dartforge_elements::env_switch!("DARTFORGE_JSPROD_FOLD_CONST_STRINGS")
        .is_some_and(|x| x == "0")
    {
        return None;
    }
    let (unit, x) = const_initializer(p, v)?;
    let a = &p.unit(unit).ast;
    let ast::ExprKind::String(lit) = &a.expr(x).kind else {
        return None;
    };
    let mut out = String::new();
    let mut interpolated = false;
    for part in lit.parts.iter() {
        match part {
            ast::StringPart::Text(t) => out.push_str(t.as_str().filter(|s| s.is_ascii())?),
            ast::StringPart::Interpolation(e) => {
                let mut target = const_alias(p, v, a, *e)?;
                let mut depth = 0;
                let value = loop {
                    let (u, init) = const_initializer(p, target)?;
                    let ia = &p.unit(u).ast;
                    match &ia.expr(init).kind {
                        ast::ExprKind::Int(span) => {
                            break int_literal_value(&p.unit(u).source[span.start..span.end])?;
                        }
                        _ if depth < 8 => {
                            target = const_alias(p, target, ia, init)?;
                            depth += 1;
                        }
                        _ => return None,
                    }
                };
                out.push_str(&value.to_string());
                interpolated = true;
            }
        }
    }
    interpolated.then_some(out)
}

/// The unit and initializer of the `const` variable `v`.
fn const_initializer(
    p: &Program,
    v: VariableId,
) -> Option<(dartforge_elements::model::UnitId, ast::ExprId)> {
    let var = p.variable(v);
    if !var.const_ || var.extension.is_some() {
        return None;
    }
    match var.node {
        VariableRef::TopLevel { unit, decl, index } => match &p.unit(unit).ast.decl(decl).kind {
            ast::DeclKind::Variables(l) => Some((unit, l.variables.get(index)?.initializer?)),
            _ => None,
        },
        VariableRef::Field {
            unit,
            member,
            index,
        } => match &p.unit(unit).ast.member(member).kind {
            ast::MemberKind::Field(l) => Some((unit, l.variables.get(index)?.initializer?)),
            _ => None,
        },
        _ => None,
    }
}

/// A decimal or `0x` hexadecimal `int` literal without separators, if it fits
/// in 53 bits.
fn int_literal_value(text: &str) -> Option<i64> {
    let v = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(h) => i64::from_str_radix(h, 16).ok()?,
        None => text.parse::<i64>().ok()?,
    };
    (v < (1i64 << 53)).then_some(v)
}

/// `@Native`/`@JsPeerInterface` classes of the SDK libraries (DDC's
/// `native_types.dart`).
fn native_classes(e: &WorldInput<'_>) -> HashSet<ClassId> {
    let p = e.program;
    let mut out = HashSet::default();
    for (i, c) in p.classes.iter().enumerate() {
        if !p.library(c.library).is_sdk {
            continue;
        }
        let Some(d) = c.decl else { continue };
        let decl = p.unit(d.unit).ast.decl(d.decl);
        if decl.metadata.iter().any(|a| {
            a.name
                .last()
                .is_some_and(|n| matches!(e.interner.resolve(n.sym), "Native" | "JsPeerInterface"))
        }) {
            out.insert(ClassId(i as u32));
        }
    }
    out
}

/// The classes that the type string of a `JS()` call creates, as
/// `dart2js` reads it (`native/behavior.dart`, `processSpecString`). Without
/// `:` and `;` the whole string is the list of types (`'Blob|Null'`); with
/// them it is a list of `tag:value` pairs (`'returns:bool;effects:none'`),
/// and the types are those of `creates:`, or of `returns:` when there is no
/// `creates:`. The other tags (`depends`, `effects`, `gvn`, `new`, `throws`)
/// create nothing.
pub(crate) fn native_spec_classes(
    e: &WorldInput<'_>,
    library: LibraryId,
    spec: &str,
) -> Vec<ClassId> {
    if !spec.contains(';') && !spec.contains(':') {
        return native_type_list(e, library, spec);
    }
    let (mut creates, mut returns) = (None, None);
    for part in spec.split(';') {
        match part.split_once(':') {
            Some((k, v)) if k.trim() == "creates" => creates = Some(v),
            Some((k, v)) if k.trim() == "returns" => returns = Some(v),
            _ => {}
        }
    }
    match creates.or(returns) {
        Some(v) => native_type_list(e, library, v),
        None => Vec::new(),
    }
}

/// The classes of a list of types of `dart2js` (`T1|…|Tn`), each name looked up
/// in `library`. `void`, `var` and the empty list are "any type that already
/// exists" and create nothing; neither does `=Object` (a plain JavaScript
/// object).
fn native_type_list(e: &WorldInput<'_>, library: LibraryId, list: &str) -> Vec<ClassId> {
    let list = list.trim();
    if matches!(list, "" | "var" | "void") {
        return Vec::new();
    }
    let mut out = Vec::new();
    for t in list.split('|') {
        let name = t.split('<').next().unwrap_or("").trim();
        if name.is_empty() || name.starts_with('=') {
            continue;
        }
        if let Some(sym) = e.interner.lookup(name)
            && let Some(Element::Class(c)) = e.program.lookup(library, sym).and_then(|b| b.getter)
            && !out.contains(&c)
        {
            out.push(c);
        }
    }
    out
}

/// Interfaces that the browser does not put below the one of their Dart
/// superclass: nothing on the object's prototype chain has the class of
/// `Body` (`Request` and `Response` inherit from `Object`), so only the
/// object's own class answers for the superclass. Every other `@Native` class
/// of SDK 3.6.2 inherits in the page from the interface of its superclass.
const NOT_BELOW_IN_THE_PAGE: &[&str] = &[
    "CSSImageValue",
    "KeyframeEffect",
    "Navigator",
    "Request",
    "Response",
    "StylePropertyMap",
];

/// The native classes of the browser that the program may meet without naming
/// them. dart2js instantiates every native subclass of a type that live native
/// code gives (`NativeEnqueuer._processNativeBehavior`); here an object of a
/// class nobody names has the class of its superclass, by the prototype chain
/// of the page, which is enough unless the class itself is needed: for a member
/// that is Dart code or has another name in JavaScript (`@JSName`), for a
/// dynamic use of any member, which the runtime finds by the class, and for a
/// superclass that is not on that chain ([`NOT_BELOW_IN_THE_PAGE`]).
#[derive(Default)]
struct Unnamed {
    /// The native classes of the browser, with their members by key. A member
    /// that JavaScript runs under the same name has its function: a use with a
    /// static type needs no class for it, but what it gives arrives too.
    members: HashMap<ClassId, Vec<(String, Option<FunctionElementId>)>>,
    /// The same by key.
    by_member: HashMap<String, Vec<(ClassId, Option<FunctionElementId>)>>,
    /// The keys used on a receiver that may be anything, by Dart code.
    dynamic: HashSet<String>,
    /// Native superclass → the classes of [`NOT_BELOW_IN_THE_PAGE`] below it.
    apart: HashMap<ClassId, Vec<ClassId>>,
    /// The types that live native code gives, whose subclasses may arrive.
    given: HashSet<ClassId>,
    /// The classes of `members` below a type of `given`, and those above them.
    may_arrive: HashSet<ClassId>,
    /// The classes that are live only because a Dart interface of theirs is
    /// (`TextTrackCueList` by `List`), and that no code names or gives: no
    /// object of them exists in the program, so what their members would give
    /// (the type, and whether it is created) waits here.
    only_by_interface: HashMap<ClassId, Vec<(ClassId, bool)>>,
    /// The classes that an interface, or the opening of the gate, is marking
    /// now: that mark says nothing about objects of them.
    marked_by_interface: Vec<ClassId>,
}

impl Unnamed {
    fn new(e: &WorldInput<'_>, natives: &HashSet<ClassId>) -> Unnamed {
        let p = e.program;
        let mut out = Unnamed::default();
        for (c, tags) in native_tags(e) {
            let class = p.class(c);
            if !DOM_LIBRARIES.contains(&p.library(class.library).uri.as_str()) {
                continue;
            }
            let members = native_class_members(e, c);
            if tags
                .iter()
                .any(|t| NOT_BELOW_IN_THE_PAGE.contains(&t.as_str()))
            {
                let mut above = class.supertype_class;
                while let Some(s) = above.filter(|s| natives.contains(s)) {
                    out.apart.entry(s).or_default().push(c);
                    above = p.class(s).supertype_class;
                }
            }
            for (k, f) in &members {
                (out.by_member.entry(k.clone()).or_default()).push((c, *f));
            }
            out.members.insert(c, members);
        }
        out
    }
}

/// The instance members of the native class `c` by key (`name_=` for a setter),
/// those of its mixins included; with the function when the JavaScript object
/// has the member under the same name.
fn native_class_members(
    e: &WorldInput<'_>,
    c: ClassId,
) -> Vec<(String, Option<FunctionElementId>)> {
    let p = e.program;
    let mut out = Vec::new();
    let Some(d) = p.class(c).decl else {
        return out;
    };
    let ast = &p.unit(d.unit).ast;
    let ast::DeclKind::Class(class) = &ast.decl(d.decl).kind else {
        return out;
    };
    let mut renamed: HashSet<u32> = HashSet::default();
    for m in class.members.iter().map(|m| ast.member(*m)) {
        if let ast::MemberKind::Method(f) = m.kind
            && m.metadata.iter().any(|a| {
                a.name
                    .last()
                    .is_some_and(|n| e.interner.resolve(n.sym) == "JSName")
            })
        {
            renamed.insert(f.0);
        }
    }
    let key = |f: FunctionElementId| {
        let name = e.interner.resolve(p.function(f).name);
        match p.function(f).kind {
            FunctionKind::Setter => format!("{name}_="),
            _ => name.to_string(),
        }
    };
    for &f in p.class(c).instance_members.values() {
        let func = p.function(f);
        let FunctionRef::Function { function, .. } = func.node else {
            continue;
        };
        if func.class != Some(c) || func.abstract_ {
            continue;
        }
        let by_browser = matches!(ast.function(function).body, ast::FunctionBody::Native(_));
        let same_name = by_browser && !renamed.contains(&function.0);
        out.push((key(f), same_name.then_some(f)));
    }
    for &m in &p.class(c).mixin_classes {
        for &f in p.class(m).instance_members.values() {
            if !p.function(f).abstract_ {
                out.push((key(f), None));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The text of a list of types: a literal, or a constant of `library`.
fn type_list_text(
    e: &WorldInput<'_>,
    library: LibraryId,
    a: &ast::Ast,
    x: ast::ExprId,
) -> Option<String> {
    match &a.expr(x).kind {
        ast::ExprKind::String(lit) => lit
            .constant_value()
            .map(|v| v.to_string_lossy().to_string()),
        ast::ExprKind::Identifier(n) => match e.program.lookup(library, n.sym)?.getter? {
            Element::Variable(v) => const_string_value(e.program, v),
            Element::Function(f) => const_string_value(e.program, e.program.function(f).variable?),
            _ => None,
        },
        _ => None,
    }
}

/// The list of types of `const name = const Creates(list)`.
fn constant_annotation(e: &WorldInput<'_>, library: LibraryId, name: SymbolId) -> Option<String> {
    let p = e.program;
    let v = match p.lookup(library, name)?.getter? {
        Element::Variable(v) => v,
        Element::Function(f) => p.function(f).variable?,
        _ => return None,
    };
    let (unit, x) = const_initializer(p, v)?;
    let a = &p.unit(unit).ast;
    let ast::ExprKind::InstanceCreation { arguments, .. } = &a.expr(x).kind else {
        return None;
    };
    type_list_text(e, p.variable(v).library, a, arguments.args.first()?.value)
}

/// The classes of the `@Creates('…')` of the members of native
/// classes, by method and by field: the browser hands back objects of those
/// classes when the member runs (`NativeBehavior._overrideWithAnnotations` of
/// dart2js). `CanvasElement.getContext` is `Object?` and creates
/// `CanvasRenderingContext2D`. `@Returns` only narrows what the member
/// returns, and dart2js instantiates nothing for it.
fn native_member_types(
    e: &WorldInput<'_>,
    natives: &HashSet<ClassId>,
) -> (
    HashMap<FunctionElementId, Vec<ClassId>>,
    HashMap<VariableId, Vec<ClassId>>,
) {
    let p = e.program;
    let (mut by_function, mut by_variable) = (HashMap::default(), HashMap::default());
    for &c in natives {
        let class = p.class(c);
        let Some(d) = class.decl else { continue };
        let unit = p.unit(d.unit);
        let members: &[ast::MemberId] = match &unit.ast.decl(d.decl).kind {
            ast::DeclKind::Class(cd) => &cd.members,
            ast::DeclKind::Mixin(md) => &md.members,
            _ => continue,
        };
        let mut by_ast_function: HashMap<u32, Vec<ClassId>> = HashMap::default();
        let mut by_field: HashMap<u32, Vec<ClassId>> = HashMap::default();
        for &mid in members {
            let member = unit.ast.member(mid);
            let mut types = None;
            for a in member.metadata.iter() {
                if !a
                    .name
                    .last()
                    .map(|n| e.interner.resolve(n.sym))
                    .is_some_and(|n| n == "Creates" || n.starts_with("annotation_Creates"))
                {
                    continue;
                }
                // `@annotation_Creates_SerializedScriptValue` is a constant
                // with the annotation.
                let spec = match &a.arguments {
                    Some(args) => args
                        .args
                        .first()
                        .and_then(|arg| type_list_text(e, class.library, &unit.ast, arg.value)),
                    None => {
                        (a.name.last()).and_then(|n| constant_annotation(e, class.library, n.sym))
                    }
                };
                if let Some(spec) = spec {
                    types.get_or_insert_with(Vec::new).extend(native_type_list(
                        e,
                        class.library,
                        &spec,
                    ));
                }
            }
            let Some(types) = types else { continue };
            match &member.kind {
                ast::MemberKind::Method(fid) => {
                    by_ast_function.insert(fid.0, types);
                }
                ast::MemberKind::Field(_) => {
                    by_field.insert(mid.0, types);
                }
                ast::MemberKind::Constructor(_) => {}
            }
        }
        if by_ast_function.is_empty() && by_field.is_empty() {
            continue;
        }
        for &f in class
            .instance_members
            .values()
            .chain(class.static_members.values())
        {
            let func = p.function(f);
            if let FunctionRef::Function { function, .. } = func.node
                && let Some(t) = by_ast_function.get(&function.0)
            {
                by_function.insert(f, t.clone());
            }
            if let Some(v) = func.variable
                && let VariableRef::Field { member, .. } = p.variable(v).node
                && let Some(t) = by_field.get(&member.0)
            {
                by_variable.insert(v, t.clone());
            }
        }
    }
    (by_function, by_variable)
}

/// The native classes whose members the emitter keys by symbols: those of
/// the libraries `dartforge_emit_js` treats as native (`Ctx::native_set`:
/// the interceptors, typed data and the web libraries). The JS built-ins'
/// `int`, `double`, `bool` and `String` are abstract here.
fn dartx_classes(e: &WorldInput<'_>, natives: &HashSet<ClassId>) -> HashSet<ClassId> {
    let p = e.program;
    natives
        .iter()
        .copied()
        .filter(|c| {
            matches!(
                p.library(p.class(*c).library).uri.as_str(),
                "dart:_interceptors"
                    | "dart:_native_typed_data"
                    | "dart:html"
                    | "dart:indexed_db"
                    | "dart:svg"
                    | "dart:web_audio"
                    | "dart:web_gl"
            )
        })
        .collect()
}

/// Native SDK classes with the JS *tags* of `@Native('A,B')` /
/// `@JsPeerInterface(name: 'A')` — whoever compiles the SDK uses the ones for
/// the JS built-in tags (`String`, `Number`, `Array`…) as roots: a JS
/// primitive value becomes an instance of them without any `new`.
pub fn native_tags(e: &WorldInput<'_>) -> Vec<(ClassId, Vec<String>)> {
    let p = e.program;
    let mut out = Vec::new();
    for (i, c) in p.classes.iter().enumerate() {
        if !p.library(c.library).is_sdk {
            continue;
        }
        let Some(d) = c.decl else { continue };
        let unit = p.unit(d.unit);
        let decl = unit.ast.decl(d.decl);
        for a in decl.metadata.iter() {
            if !a
                .name
                .last()
                .is_some_and(|n| matches!(e.interner.resolve(n.sym), "Native" | "JsPeerInterface"))
            {
                continue;
            }
            let Some(args) = &a.arguments else { continue };
            for arg in args.args.iter() {
                if arg
                    .name
                    .is_some_and(|n| e.interner.resolve(n.sym) != "name")
                {
                    continue;
                }
                if let ast::ExprKind::String(lit) = &unit.ast.expr(arg.value).kind
                    && let Some(v) = lit.constant_value()
                {
                    let tags = v
                        .to_string_lossy()
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty() && !s.starts_with('!'))
                        .collect();
                    out.push((ClassId(i as u32), tags));
                }
            }
        }
    }
    out
}

/// For each supertype of a native class that is neither native nor from
/// `dart:core`/`dart:_interceptors`/`dart:collection`, the natives that
/// implement it (deterministic: sorted).
fn natives_by_interface(
    e: &WorldInput<'_>,
    natives: &HashSet<ClassId>,
) -> HashMap<ClassId, Vec<ClassId>> {
    let p = e.program;
    let mut out: HashMap<ClassId, Vec<ClassId>> = HashMap::default();
    let mut ns: Vec<ClassId> = natives.iter().copied().collect();
    ns.sort();
    for n in ns {
        let mut seen: HashSet<ClassId> = HashSet::default();
        let mut stack = vec![n];
        while let Some(k) = stack.pop() {
            if !seen.insert(k) {
                continue;
            }
            let c = p.class(k);
            if k != n
                && !natives.contains(&k)
                && !matches!(
                    p.library(c.library).uri.as_str(),
                    "dart:core" | "dart:_interceptors" | "dart:collection"
                )
            {
                out.entry(k).or_default().push(n);
            }
            stack.extend(c.supertype_class);
            stack.extend(c.mixin_classes.iter().copied());
            stack.extend(c.interface_classes.iter().copied());
        }
    }
    out
}

/// `NativeByteData` from `dart:_native_typed_data`.
fn native_byte_data(e: &WorldInput<'_>, natives: &HashSet<ClassId>) -> Option<ClassId> {
    let p = e.program;
    natives.iter().copied().find(|&c| {
        let class = p.class(c);
        e.interner.resolve(class.name) == "NativeByteData"
            && p.library(class.library).uri == "dart:_native_typed_data"
    })
}

/// `int` and `num` from `dart:core`.
fn int_num(e: &WorldInput<'_>) -> Option<(ClassId, ClassId)> {
    let core = e.program.core?;
    let class_named = |n: &str| match e
        .program
        .library(core)
        .declared
        .get(&e.interner.lookup(n)?)?
        .getter?
    {
        Element::Class(c) => Some(c),
        _ => None,
    };
    Some((class_named("int")?, class_named("num")?))
}

/// Whether `dart:_runtime` declares `strNum` (`emit_js`'s
/// `Ctx::str_num_patch`, the same test).
fn has_str_num(e: &WorldInput<'_>) -> bool {
    let Some(rt) = e
        .program
        .libraries
        .iter()
        .position(|l| l.uri == "dart:_runtime")
    else {
        return false;
    };
    e.interner.lookup("strNum").is_some_and(|sym| {
        e.program
            .library(LibraryId(rt as u32))
            .declared
            .get(&sym)
            .is_some_and(|b| b.getter.is_some())
    })
}

/// Compute the world using already validated weak-reference edges.
///
/// The edges must refer to this exact program and body table. An empty set
/// keeps ordinary strong calls, as required by the native JIT; a production
/// backend supplies its normalized intrinsic calls. This avoids resolving
/// annotations a second time after the backend has already validated them.
///
/// ```
/// use dartforge_elements::model::Program;
/// use dartforge_intern::Interner;
/// use dartforge_types::{CoreTypes, TypeTable, resolve_outline};
/// use dartforge_types::resolved::BodyTypes;
/// use dartforge_types::static_weak_references::WeakReferences;
/// use dartforge_world::{Options, Roots, WorldInput, compute_with_weak_references};
/// let program = Program::default();
/// let mut names = Interner::new();
/// names.intern("_");
/// let mut table = TypeTable::new();
/// let core = CoreTypes::init(&mut table, &program, &names);
/// let (outline, _) = resolve_outline(&program, &names, &mut table, &core);
/// let bodies = BodyTypes::default();
/// let input = WorldInput { program: &program, interner: &names,
///     table: &table, outline: &outline, bodies: &bodies };
/// let world = compute_with_weak_references(input, &Roots::default(),
///     WeakReferences::default(), Options::default());
/// assert_eq!(world.stats.live_functions, 0);
/// ```
pub fn compute_with_weak_references(
    e: WorldInput<'_>,
    roots: &Roots,
    weak: dartforge_types::static_weak_references::WeakReferences,
    options: Options,
) -> World {
    let mut computation = Computation::configured(Engine::with_weak_references(e, weak), options);
    computation.seed(roots);
    computation.engine.finish()
}

/// Like [`compute`], with [`Options`].
pub fn compute_with(e: WorldInput<'_>, r: &Roots, op: Options) -> World {
    let mut c = Computation::new(e, op);
    c.seed(r);
    c.engine.finish()
}

/// The resumable fixed point: the rounds of the outer loop
/// (`emit_js_production`, world → emission → text verification) only add
/// roots, and the world is monotonic, so the engine stays alive between them
/// and each round processes only what the new roots reach
/// (`docs/JS-PRODUCAO-TAMANHO.md` §2.1).
pub struct Computation<'a> {
    engine: Engine<'a>,
}

/// [`Computation::basis`].
pub struct Basis {
    calls: HashMap<(UnitId, dartforge_frontend::ast::ExprId), FunctionElementId>,
    elided_const_initializers: HashSet<(UnitId, dartforge_frontend::ast::ExprId)>,
    hier: Arc<Hierarchy>,
}

impl<'a> Computation<'a> {
    pub fn new(e: WorldInput<'a>, op: Options) -> Computation<'a> {
        Self::configured(Engine::new(e), op)
    }

    /// Starts over with other [`Options`], without any root. Only what depends
    /// on the program alone stays: the hierarchy and the weak references.
    pub fn restart(&mut self, op: Options) {
        let m = &mut self.engine;
        let weak = dartforge_types::static_weak_references::WeakReferences {
            calls: std::mem::take(&mut m.weak_calls),
            elided_const_initializers: std::mem::take(&mut m.elided_const_initializers),
            ..Default::default()
        };
        let record_edges = m.edges.is_some();
        let engine = Engine::with_hierarchy(m.e, weak, Arc::clone(&m.hier));
        *self = Self::configured(engine, op);
        // The graph of the units starts over with the world.
        if record_edges {
            self.record_edges();
        }
    }

    /// What depends on the program alone (the hierarchy and the weak
    /// references), for [`Computation::with_basis`]: another computation of
    /// the same program, on any thread, without computing it again.
    pub fn basis(&self) -> Basis {
        let m = &self.engine;
        Basis {
            calls: m.weak_calls.clone(),
            elided_const_initializers: m.elided_const_initializers.clone(),
            hier: Arc::clone(&m.hier),
        }
    }

    /// A new computation, without any root, with the [`Computation::basis`]
    /// of another computation of the same program.
    pub fn with_basis(e: WorldInput<'a>, basis: Basis, op: Options) -> Computation<'a> {
        let weak = dartforge_types::static_weak_references::WeakReferences {
            calls: basis.calls,
            elided_const_initializers: basis.elided_const_initializers,
            ..Default::default()
        };
        Self::configured(Engine::with_hierarchy(e, weak, basis.hier), op)
    }

    fn configured(mut m: Engine<'a>, op: Options) -> Computation<'a> {
        let e = m.e;
        m.preserve_constant_conditions = op.preserve_constant_conditions;
        if !op.include_sdk && op.preserve_constant_conditions {
            m.constants = Some(Constants::new(e, op.without_asserts).with_opaque_sdk());
        }
        if op.include_sdk {
            m.include_sdk = true;
            m.natives = native_classes(&e);
            (m.native_member_fns, m.native_member_vars) = native_member_types(&e, &m.natives);
            m.unnamed = Unnamed::new(&e, &m.natives);
            m.int_num = int_num(&e);
            m.str_num = has_str_num(&e);
            m.natives_by_interface = natives_by_interface(&e, &m.natives);
            m.byte_data = native_byte_data(&e, &m.natives);
            m.dartx_classes = dartx_classes(&e, &m.natives);
            m.constants = Some(Constants::new(e, op.without_asserts));
            if let Some(c) = &m.constants {
                c.set_without_records(op.without_records);
                c.set_without_legacy(op.without_legacy);
                c.set_without_dynamic_named(op.without_dynamic_named);
                c.set_without_functions(op.without_functions);
                c.set_without_function_targets(op.without_function_targets);
                c.set_without_generic_functions(op.without_generic_functions);
            }
            if dartforge_elements::env_switch!("DARTFORGE_JSPROD_NULL_PARAMS")
                .is_none_or(|v| v != "0")
            {
                m.params = Some(params::ParamFlow::new(e, &m.universal_names));
            }
            m.object_selectors = object_selectors_enabled();
            if m.object_selectors && m.foreign_open {
                m.interop_open = true;
                m.open_object_members();
            }
        }
        Computation { engine: m }
    }
    /// Adds roots and runs until the fixed point.
    pub fn seed(&mut self, r: &Roots) {
        seed(&mut self.engine, r);
    }
    /// From now on, an access through the prefix of an `import … deferred` is
    /// recorded ([`World::deferred_entries`]) instead of traversed, so the world
    /// is the one of the initial file (`docs/JS-PRODUCAO-TAMANHO.md` §24).
    pub fn split_deferred(&mut self) {
        self.engine.split_deferred = true;
    }

    /// From now on, every use is recorded as an edge of the graph
    /// [`Computation::units`] reads. Only worth it for a program with a deferred
    /// import: it costs memory.
    pub fn record_edges(&mut self) {
        self.engine.edges.get_or_insert_with(Vec::new);
        let p = self.engine.e.program;
        let user = |l: LibraryId| !p.library(l).is_sdk;
        self.engine.program_nodes = [
            p.functions.iter().map(|f| user(f.library)).collect(),
            p.variables.iter().map(|v| user(v.library)).collect(),
            p.classes.iter().map(|c| user(c.library)).collect(),
        ];
    }

    /// The unit of every element of the file in parts
    /// (`docs/JS-PRODUCAO-TAMANHO.md` §24): `initial` is the world of the
    /// initial file ([`Computation::split_deferred`] with the same roots); an
    /// element it does not have goes to the deferred imports whose entries reach
    /// it in the recorded graph without passing through the initial file, and to
    /// the initial file when none does. A deferred access inside the code of a
    /// part may put an element in a larger shared unit than needed, never in one
    /// that loads later. Instance members go with their class.
    pub fn units(&self, initial: &World) -> Units {
        units::compute(units::View::of(&self.engine), initial)
    }

    /// The graph of [`Computation::units`] and the levels it reads, without
    /// the rest of the engine, whose memory goes now; `None` when the edges
    /// were not recorded.
    pub fn into_graph(self) -> Option<Graph<'a>> {
        Graph::of(self.engine)
    }

    /// Lets the graph of [`Computation::units`] go, with its memory, once the units
    /// are known. The engine keeps working without it.
    pub fn drop_edges(&mut self) {
        self.engine.edges = None;
        self.engine.program_nodes = Default::default();
        self.engine.deferred_seen = Vec::new();
    }
    /// The current world (a copy; the engine stays resumable).
    pub fn world(&self) -> World {
        self.engine.snapshot()
    }
}

fn seed(m: &mut Engine<'_>, r: &Roots) {
    m.cause = Cause::Root;
    // Before anything that marks a type.
    m.created_by_type
        .extend(r.classes_created_by_type.iter().copied());
    for s in {
        let mut v = r.selectors.clone();
        v.sort();
        v
    } {
        m.new_external_selector(&s);
    }
    for s in {
        let mut v = r.exact_selectors.clone();
        v.sort();
        v
    } {
        m.poison_name_str(s.strip_suffix("_=").unwrap_or(&s));
        m.new_selector(&s);
    }
    let mut all: Vec<ClassId> = r.all_members_classes.clone();
    all.sort();
    for c in all {
        m.all_members.insert(c);
        // Called from JavaScript with any arguments.
        let names: Vec<SymbolId> =
            m.e.program
                .class(c)
                .instance_members
                .keys()
                .copied()
                .collect();
        for n in names {
            m.poison_name(n);
        }
        m.instantiate(c);
    }
    let mut cs = r.instantiated_classes.clone();
    cs.sort();
    for c in cs {
        m.instantiate(c);
    }
    let mut es = r.js_error_classes.clone();
    es.sort();
    for c in es {
        if m.js_errors_open {
            m.instantiate(c);
        } else if !m.held_js_errors.contains(&c) {
            m.held_js_errors.push(c);
        }
    }
    let mut ts = r.type_classes.clone();
    ts.sort();
    for c in ts {
        m.mark_type(c);
    }
    let mut fs = r.functions.clone();
    fs.sort();
    for f in fs {
        m.use_function_directly(f);
    }
    let mut vs = r.variables.clone();
    vs.sort();
    for v in vs {
        m.use_variable(v);
    }
    let mut to = r.tearoffs.clone();
    to.sort();
    for f in to {
        m.use_constructor(f, true);
    }
    m.init_extensions();
    m.run();
}

/// An inconsistency found by the dry-run check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inconsistency {
    Function(FunctionElementId),
    Variable(VariableId),
    Class(ClassId),
    Selector(String),
    /// A receiver restriction (`name` in the cone of `class`) that the fixed
    /// point did not have.
    RestrictedSelector {
        name: String,
        class: ClassId,
    },
}

/// `checkEnqueuerConsistency` (`pkg/compiler/lib/src/enqueue.dart:142-156`):
/// recomputes the impact of **all** live elements, without reusing the fixed
/// point's state, and reports every use that points to something the world
/// says is dead. A non-empty result is a defect of the fixed point.
pub fn check_consistency(e: WorldInput<'_>, r: &Roots, world: &World) -> Vec<Inconsistency> {
    // Recompute in a new engine, seeded with the finished world, and compare:
    // if the engine finds anything new, the world was not a fixed point.
    let weak = dartforge_types::static_weak_references::WeakReferences {
        calls: world.weak_calls.clone(),
        elided_const_initializers: world.elided_const_initializers.clone(),
        ..Default::default()
    };
    let mut m = Engine::with_weak_references(e, weak);
    m.preserve_constant_conditions = world.preserve_constant_conditions;
    if world.preserve_constant_conditions && !world.include_sdk {
        m.constants = Some(Constants::new(e, world.constant_asserts_disabled).with_opaque_sdk());
    }
    if world.include_sdk {
        m.include_sdk = true;
        m.natives = native_classes(&e);
        (m.native_member_fns, m.native_member_vars) = native_member_types(&e, &m.natives);
        m.unnamed = Unnamed::new(&e, &m.natives);
        m.int_num = int_num(&e);
        m.str_num = has_str_num(&e);
        m.natives_by_interface = natives_by_interface(&e, &m.natives);
        m.byte_data = native_byte_data(&e, &m.natives);
        m.dartx_classes = dartx_classes(&e, &m.natives);
        m.object_selectors = object_selectors_enabled();
    }
    m.classes = world.classes.clone();
    m.fn_live = world.functions.clone();
    m.foreign_open |= world
        .functions
        .iter()
        .enumerate()
        .any(|(i, v)| *v && opens_foreign(e.program, FunctionElementId(i as u32)));
    m.interop_open |= world
        .functions
        .iter()
        .enumerate()
        .any(|(i, v)| *v && opens_interop(e.program, FunctionElementId(i as u32)));
    m.dom_open |= world.functions.iter().enumerate().any(|(i, v)| {
        *v && DOM_LIBRARIES.contains(
            &e.program
                .library(e.program.function(FunctionElementId(i as u32)).library)
                .uri
                .as_str(),
        )
    });
    // The hold is not in the world: a live interface without the class shows it.
    let live =
        |c: ClassId| (m.classes.get(c.0 as usize)).is_some_and(|level| *level != ClassLevel::Dead);
    m.held_byte_data = m.byte_data.is_some_and(|b| {
        !live(b)
            && (m.natives_by_interface.iter())
                .any(|(interface, ns)| ns.contains(&b) && live(*interface))
    });
    for (i, level) in world.classes.iter().enumerate() {
        if *level == ClassLevel::Instantiated {
            m.open_native_data(ClassId(i as u32));
        }
    }
    m.held_texts = (0..e.program.functions.len())
        .map(|i| FunctionElementId(i as u32))
        .filter(|f| {
            let live = world.functions.get(f.0 as usize).is_some_and(|live| *live);
            !live && held_text(e, *f).is_some_and(|held| !m.text_open(held))
        })
        .collect();
    m.var_live = world.variables.clone();
    m.tearoff = world.tearoffs.clone();
    m.sel = world.selectors.clone();
    m.template_sel = world.template_selectors.clone();
    m.template_calls = world.template_calls.clone();
    m.instantiated = Arc::clone(&world.instantiated);
    for (n, cs) in world.sel_cone.iter() {
        m.sel_cone.insert(n.clone(), cs.iter().copied().collect());
        for c in cs {
            if let Some(l) = m.names_by_cone.get_mut(c.0 as usize) {
                l.push(n.clone());
            }
        }
    }
    for c in &r.all_members_classes {
        m.all_members.insert(*c);
    }
    // Pending: members of instantiated classes whose name is not live yet.
    for (i, n) in world.classes.iter().enumerate() {
        if *n == ClassLevel::Instantiated {
            m.process_chain_members(ClassId(i as u32), true);
        }
    }
    m.init_extensions();
    // Redo the impact of everything that is live.
    for (i, v) in world.functions.iter().enumerate() {
        if *v {
            m.queue
                .push_back(Item::Function(FunctionElementId(i as u32)));
        }
    }
    for (i, v) in world.variables.iter().enumerate() {
        if *v {
            m.queue.push_back(Item::Variable(VariableId(i as u32)));
        }
    }
    for (i, n) in world.classes.iter().enumerate() {
        if *n == ClassLevel::Instantiated {
            m.queue.push_back(Item::Fields(ClassId(i as u32)));
        }
    }
    let base = m.queue.len();
    m.run_items(base);
    let mut out = Vec::new();
    for (i, v) in m.fn_live.iter().enumerate() {
        if *v && !world.functions[i] {
            out.push(Inconsistency::Function(FunctionElementId(i as u32)));
        }
    }
    for (i, v) in m.var_live.iter().enumerate() {
        if *v && !world.variables[i] {
            out.push(Inconsistency::Variable(VariableId(i as u32)));
        }
    }
    for (i, n) in m.classes.iter().enumerate() {
        if *n > world.classes[i] {
            out.push(Inconsistency::Class(ClassId(i as u32)));
        }
    }
    let mut new_selectors: Vec<&String> = m
        .sel
        .iter()
        .filter(|s| !world.selectors.contains(*s))
        .collect();
    new_selectors.sort();
    out.extend(
        new_selectors
            .into_iter()
            .map(|s| Inconsistency::Selector(s.clone())),
    );
    let mut new_cones: Vec<(&String, ClassId)> = Vec::new();
    for (n, cs) in m.sel_cone.iter() {
        for c in cs.iter() {
            if !world.sel_cone.get(n).is_some_and(|v| v.contains(c)) {
                new_cones.push((n, *c));
            }
        }
    }
    new_cones.sort();
    out.extend(
        new_cones
            .into_iter()
            .map(|(n, c)| Inconsistency::RestrictedSelector {
                name: n.clone(),
                class: c,
            }),
    );
    out
}

/// Owner of the pending members that have no class (extension members).
const NO_OWNER: ClassId = ClassId(u32::MAX);

pub(crate) struct Engine<'a> {
    /// A read, call or creation through the prefix of an `import … deferred`
    /// is recorded in [`Engine::deferred_entries`] instead of traversed: the
    /// world is then the one of the initial file ([`Computation::split_deferred`]).
    pub(crate) split_deferred: bool,
    /// The importing library, the prefix and the element of each deferred access
    /// [`Engine::split_deferred`] did not traverse.
    pub(crate) deferred_entries: Vec<(LibraryId, SymbolId, Element)>,
    /// Every use, `(item being processed, element used)`, also of what was
    /// already live: the graph the units of the file in parts come from
    /// ([`Computation::units`]). Recorded only with
    /// [`Computation::record_edges`], when the program has a deferred import.
    pub(crate) edges: Option<Vec<(u32, u32)>>,
    /// Whether each function, variable and class is outside the SDK (by the
    /// two high bits of a node, [`node`]); filled with [`Engine::edges`].
    program_nodes: [Vec<bool>; 3],
    /// The deferred accesses met while [`Engine::edges`] is recorded (traversed,
    /// unlike [`Engine::deferred_entries`]).
    pub(crate) deferred_seen: Vec<(LibraryId, SymbolId, Element)>,
    weak_constructor_targets: HashSet<FunctionElementId>,
    pub(crate) elided_const_initializers: HashSet<(UnitId, dartforge_frontend::ast::ExprId)>,
    pub(crate) weak_calls: HashMap<(UnitId, dartforge_frontend::ast::ExprId), FunctionElementId>,
    pub(crate) e: WorldInput<'a>,
    pub(crate) preserve_constant_conditions: bool,
    classes: Vec<ClassLevel>,
    fn_live: Vec<bool>,
    var_live: Vec<bool>,
    tearoff: Vec<bool>,
    sel: HashSet<String>,
    /// Selectors with a receiver of known type: name → classes of the
    /// receivers' static types (`foo` called on `T` is live in the cone of `T`).
    sel_cone: HashMap<String, HashSet<ClassId>>,
    /// Supertype closure (`is_subtype` in O(1)).
    hier: Arc<Hierarchy>,
    /// Shared with the worlds still in use: the engine copies it before it
    /// changes.
    instantiated: Arc<Instantiated>,
    /// Words of the live `JS()` *templates*: JavaScript names that property
    /// renaming must not touch.
    js_names: HashSet<String>,
    /// Constant conditions (production profile with the SDK in the world).
    pub(crate) constants: Option<Constants<'a>>,
    /// Parameters always `null` (`params.rs`), with [`Engine::constants`].
    pub(crate) params: Option<params::ParamFlow>,
    /// The callee (`Call` target without its type arguments) being walked:
    /// a member read that is not this is a tear-off.
    pub(crate) invoked: Option<dartforge_frontend::ast::ExprId>,
    /// Names recorded with a receiver of each cone class (the "new class"
    /// side of the matching wakes up the pending members of these names).
    names_by_cone: Vec<Vec<String>>,
    /// Members of instantiated classes whose name is not yet a live selector
    /// for them (`_invokableInstanceMembersByName`,
    /// `resolution_world_builder.dart:232`), by name and by owner class
    /// (`NO_OWNER` for extension members).
    pending: HashMap<String, HashMap<ClassId, Vec<FunctionElementId>>>,
    /// Extension members waiting for a use, by name, with the class of their
    /// `on` type (`NO_OWNER` when it has none): only a use whose receiver may be
    /// of that class wakes them ([`Engine::wake_extensions`]). A dynamic call
    /// or a JavaScript property never dispatches to an extension member.
    extension_pending: HashMap<String, Vec<(ClassId, FunctionElementId)>>,
    /// `Object`, `Function` and `Record`: an extension on one of them applies to
    /// receivers whose type has no class (a function type, a record), which a
    /// use records without a receiver. An extension on any other class needs a
    /// receiver of known static type — the emitter resolves extensions from the
    /// same types — so a use without one (`dynamic`, a gap) does not wake it.
    open_extension_targets: HashSet<ClassId>,
    all_members: HashSet<ClassId>,
    queue: VecDeque<Item>,
    /// Types (from the `TypeTable`) already scanned for classes.
    seen_types: HashSet<dartforge_types::table::TypeId>,
    /// Names the runtime calls on any object: `Object` members and `call`.
    universal_names: HashSet<String>,
    /// With the SDK in the world, the `Object` members are selectors like any
    /// other: the runtime reaches them through `extensionSymbol('toString')`
    /// (`dart.str`, `dart.hashCode`, `dart.equals`, `dart.runtimeType`,
    /// `dart.noSuchMethod`), which records them when the runtime function is
    /// live, and JavaScript code may call them on any Dart object once a
    /// foreign library is live ([`Engine::foreign_open`]), which records them
    /// all. `core.Object` itself is instantiated only by `Object()` or by the
    /// foreign gate (a plain JavaScript object is an `Object`).
    /// `DARTFORGE_JSPROD_OBJECT_SELECTORS=0` goes back to "always live".
    object_selectors: bool,
    /// [`Engine::static_access_selectors`].
    static_access: bool,
    /// [`Engine::local_names_resolved`].
    local_names: bool,
    /// Whether JavaScript code can hold Dart objects: some function of an
    /// interop library ([`FOREIGN_LIBRARIES`] without the typed data ones,
    /// which only create natives) or a non-SDK `external` is live. Opens the
    /// `Object` members ([`Engine::object_selectors`]).
    interop_open: bool,
    /// Instantiated classes whose SDK protocol rule has already been applied.
    protocol_done: HashSet<ClassId>,
    cause: Cause,
    cause_fn: Vec<Option<Cause>>,
    cause_class: Vec<Option<Cause>>,
    cause_var: Vec<Option<Cause>>,
    items: usize,
    extensions_ready: bool,
    /// The target of a simple `Assign` being traversed: its outermost member
    /// is a write (`foo_=`), not a read. Consumed (and cleared) by the
    /// `Property`/`Identifier` arm; the rest of the target is still a read.
    pub(crate) write_target: Option<dartforge_frontend::ast::ExprId>,
    /// The `C.name` being visited is the target of a call (`C.name(..)`): it
    /// creates through the constructor without the static *tearoff*, which
    /// only the reference without a call cites.
    pub(crate) call_target: Option<dartforge_frontend::ast::ExprId>,
    /// `JS_CLASS_REF(C)` calls that a `JS()` *template* only compares
    /// (`# instanceof #`, `# === #`): the class is live as a type, not
    /// instantiated.
    pub(crate) compared_class_refs: HashSet<(
        dartforge_elements::model::UnitId,
        dartforge_frontend::ast::ExprId,
    )>,
    /// The SDK enters the fixed point like the program (`Options::include_sdk`).
    include_sdk: bool,
    /// Native classes (`@Native`/`@JsPeerInterface`): live as a type means
    /// instantiated, because the object is born in the browser.
    natives: HashSet<ClassId>,
    /// The native classes that a live native member creates
    /// ([`native_member_types`]), by method and by field.
    native_member_fns: HashMap<FunctionElementId, Vec<ClassId>>,
    native_member_vars: HashMap<VariableId, Vec<ClassId>>,
    unnamed: Unnamed,
    /// `(int, num)` from `dart:core`, with the SDK in the world.
    pub(crate) int_num: Option<(ClassId, ClassId)>,
    /// `dart:_runtime` has the production patch's `strNum`: the emitter
    /// converts a number or `bool` receiver of `toString()` in place.
    pub(crate) str_num: bool,
    /// Interface (outside `core`/`_interceptors`/`collection`) → native
    /// classes that implement it: a live `ByteBuffer` may be a JS `ArrayBuffer`.
    natives_by_interface: HashMap<ClassId, Vec<ClassId>>,
    /// Whether a foreign object (a typed array, a DOM node) can reach the
    /// program: some function of a [`FOREIGN_LIBRARIES`] library or a
    /// non-SDK `external` function is live. Until then, the natives outside
    /// the JS built-ins are not instantiated by being live as a type
    /// ([`Engine::held_natives`]).
    foreign_open: bool,
    /// Natives live as a type while [`Engine::foreign_open`] is false: they
    /// are instantiated when it opens.
    held_natives: Vec<ClassId>,
    /// `NativeByteData` (`dart:_native_typed_data`). `TypedData`, which every
    /// typed list implements, reaches it with no `ByteData` in the program.
    byte_data: Option<ClassId>,
    /// Whether [`Engine::byte_data`] was reached by an interface alone. Its
    /// objects are born in its own constructors, which make it live by name, or
    /// in foreign code: until [`Engine::interop_open`], it is held.
    held_byte_data: bool,
    /// A read-only view of typed data was instantiated.
    read_only_view_open: bool,
    /// An object of a class of `dart:_native_typed_data` was instantiated.
    native_data_open: bool,
    /// The functions of [`held_text`] asked for while what they wait for is
    /// not open.
    held_texts: Vec<FunctionElementId>,
    /// Names written in `JS()` *templates* that are not (yet) ordinary
    /// selectors ([`Engine::new_template_selector`]).
    template_sel: HashSet<String>,
    /// [`World::template_calls`].
    template_calls: HashSet<String>,
    /// [`World::dartx_classes`].
    dartx_classes: HashSet<ClassId>,
    /// With the SDK in the world, operators live by selector like any other
    /// member (`DARTFORGE_JSPROD_OPERATOR_SELECTORS=0` goes back to "an
    /// operator is live in every instantiated class").
    operator_selectors: bool,
    /// Whether some function of a [`DOM_LIBRARIES`] library is live; until
    /// then the runtime's DOM `polyfill` is held ([`Engine::held_polyfill`]).
    dom_open: bool,
    /// `dart:_runtime`'s `polyfill`, used (by `global_`) while
    /// [`Engine::dom_open`] is false.
    held_polyfill: Option<FunctionElementId>,
    /// A record type or a record literal reached the world.
    records_seen: bool,
    /// `Engine::open_js_errors` happened.
    js_errors_open: bool,
    /// [`Roots::js_error_classes`] waiting for it.
    held_js_errors: Vec<ClassId>,
    /// [`Roots::classes_created_by_type`].
    created_by_type: HashSet<ClassId>,
}

/// Libraries whose code creates or receives objects of the native classes
/// outside the JS built-ins (`dart:_interceptors`). Without a live function
/// of one of them (or a non-SDK `external`), no `Uint8Array` or DOM node
/// exists in the program, whatever types it mentions: the typed data views
/// are only born in `dart:_native_typed_data` (`JS('NativeUint8List',
/// 'new Uint8Array(#)')`), reached through the factories of
/// `dart:typed_data`. It is the `NativeBehavior.typesInstantiated` of
/// dart2js (`native/behavior.dart`), coarsened to the library.
pub const FOREIGN_LIBRARIES: &[&str] = &[
    "dart:typed_data",
    "dart:_native_typed_data",
    "dart:html",
    "dart:html_common",
    "dart:svg",
    "dart:web_audio",
    "dart:web_gl",
    "dart:indexed_db",
    "dart:web_sql",
    "dart:js",
    "dart:js_util",
    "dart:js_interop",
    "dart:js_interop_unsafe",
    "dart:_js_annotations",
];

/// Members of JavaScript functions that `JS()` *templates* and the
/// runtime's own text call on JavaScript functions only (`#.bind(#)` in
/// `dart.bind` and the `async` patch): they never dispatch to the Dart
/// member with the same name (`Converter.bind`, `StreamTransformer.bind`),
/// which a Dart call reaches through its own selector.
/// `DARTFORGE_JSPROD_FUNCTION_METHODS=0` counts them as selectors again.
pub fn is_js_function_method(name: &str) -> bool {
    name == "bind"
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_FUNCTION_METHODS")
            .is_none_or(|v| v != "0")
}

/// The libraries of `dart:html` and its family: the DOM classes that the
/// runtime's `polyfill` prepares (`NodeList.prototype.get`, the
/// `AudioContext`/`FontFaceSet`… constructors the native classes register
/// against) only exist for them. Without a live function of one of these,
/// the `polyfill` call is left out of `global` (`emit_js_production`
/// removes it from the text).
pub const DOM_LIBRARIES: &[&str] = &[
    "dart:html",
    "dart:html_common",
    "dart:svg",
    "dart:web_audio",
    "dart:web_gl",
    "dart:indexed_db",
    "dart:web_sql",
];

/// Whether `f` is the top-level `polyfill` of `dart:_runtime`.
pub fn is_dom_polyfill(e: WorldInput<'_>, f: FunctionElementId) -> bool {
    let func = e.program.function(f);
    func.class.is_none()
        && e.program.library(func.library).uri == "dart:_runtime"
        && e.interner.resolve(func.name) == "polyfill"
}

/// What the program must have for a function of [`held_text`] to be called.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeldText {
    /// Interop: only it brings an object of JavaScript without a class in Dart
    /// ([`Engine::interop_open`]).
    ForeignObject,
    /// An instance of a read-only view of `dart:_native_typed_data`
    /// ([`Engine::read_only_view_open`]).
    ReadOnlyView,
    /// An instance of any class of `dart:_native_typed_data`
    /// ([`Engine::native_data_open`]).
    NativeData,
}

/// What `f` waits for, if it is one of the functions that the production
/// patches of `emit_js/src/sdk_patches.rs` add for the type and the texts of
/// objects that few programs have.
pub fn held_text(e: WorldInput<'_>, f: FunctionElementId) -> Option<HeldText> {
    let func = e.program.function(f);
    if func.class.is_some() {
        return None;
    }
    let (held, library) = match e.interner.resolve(func.name) {
        "isForeignObject"
        | "isObjectOfPrimitive"
        | "foreignRuntimeType"
        | "foreignTypeName"
        | "foreignSafeText"
        | "foreignFunctionText" => (HeldText::ForeignObject, "dart:_runtime"),
        "isReadOnlyView" | "readOnlyViewSafeText" => {
            (HeldText::ReadOnlyView, "dart:_native_typed_data")
        }
        "isNativeData" => (HeldText::NativeData, "dart:_native_typed_data"),
        _ => return None,
    };
    (e.program.library(func.library).uri == library).then_some(held)
}

/// Whether the native class `c` is a JS built-in (its library is
/// `dart:_interceptors`, `dart:_js_helper` or `dart:core`): those become
/// instances without any code of the program (`"olá"`, `[]`), and the gate of
/// [`Engine::foreign_open`] does not apply to them.
fn is_builtin_native(p: &dartforge_elements::model::Program, c: ClassId) -> bool {
    matches!(
        p.library(p.class(c).library).uri.as_str(),
        "dart:_interceptors" | "dart:_js_helper" | "dart:core"
    )
}

/// [`Engine::object_selectors`], on unless `DARTFORGE_JSPROD_OBJECT_SELECTORS=0`.
fn object_selectors_enabled() -> bool {
    dartforge_elements::env_switch!("DARTFORGE_JSPROD_OBJECT_SELECTORS").is_none_or(|v| v != "0")
}

/// Whether the live function `f` lets JavaScript hold Dart objects
/// ([`Engine::interop_open`]).
fn opens_interop(p: &dartforge_elements::model::Program, f: FunctionElementId) -> bool {
    let func = p.function(f);
    let lib = p.library(func.library);
    if lib.is_sdk {
        let uri = lib.uri.as_str();
        FOREIGN_LIBRARIES.contains(&uri)
            && uri != "dart:typed_data"
            && uri != "dart:_native_typed_data"
    } else {
        func.external
    }
}

/// Whether the live function `f` opens the gate of [`Engine::foreign_open`].
fn opens_foreign(p: &dartforge_elements::model::Program, f: FunctionElementId) -> bool {
    let func = p.function(f);
    let lib = p.library(func.library);
    if lib.is_sdk {
        FOREIGN_LIBRARIES.contains(&lib.uri.as_str())
    } else {
        func.external
    }
}

impl<'a> Engine<'a> {
    fn new(e: WorldInput<'a>) -> Engine<'a> {
        let p = e.program;
        let weak = {
            let mut table = e.table.clone();
            let core = dartforge_types::CoreTypes::init(&mut table, p, e.interner);
            let inferred = p
                .libraries
                .iter()
                .enumerate()
                .filter(|(_, l)| !l.is_sdk)
                .map(|(i, _)| LibraryId(i as u32))
                .collect();
            dartforge_types::static_weak_references::normalize(
                p, e.interner, &mut table, &core, e.outline, e.bodies, &inferred,
            )
        };
        Self::with_weak_references(e, weak)
    }

    fn with_weak_references(
        e: WorldInput<'a>,
        weak: dartforge_types::static_weak_references::WeakReferences,
    ) -> Engine<'a> {
        let hierarchy = Arc::new(Hierarchy::new(e.program, e.interner));
        Self::with_hierarchy(e, weak, hierarchy)
    }

    fn with_hierarchy(
        e: WorldInput<'a>,
        weak: dartforge_types::static_weak_references::WeakReferences,
        hier: Arc<Hierarchy>,
    ) -> Engine<'a> {
        let p = e.program;
        let mut universal: HashSet<String> = HashSet::default();
        universal.insert("call".into());
        // The `Object` members come from the element model, not from a list.
        if let Some(core) = p.core
            && let Some(sym) = e.interner.lookup("Object")
            && let Some(Element::Class(obj)) =
                p.library(core).declared.get(&sym).and_then(|b| b.getter)
        {
            for f in p.class(obj).instance_members.values() {
                universal.insert(e.interner.resolve(p.function(*f).name).to_string());
            }
        }
        let weak_constructor_targets = weak
            .calls
            .values()
            .copied()
            .filter(|&f| {
                matches!(
                    p.function(f).kind,
                    FunctionKind::Constructor | FunctionKind::SyntheticConstructor
                )
            })
            .collect();
        Engine {
            split_deferred: false,
            deferred_entries: Vec::new(),
            edges: None,
            program_nodes: Default::default(),
            deferred_seen: Vec::new(),
            preserve_constant_conditions: false,
            weak_constructor_targets,
            weak_calls: weak.calls,
            elided_const_initializers: weak.elided_const_initializers,
            e,
            classes: vec![ClassLevel::Dead; p.classes.len()],
            fn_live: vec![false; p.functions.len()],
            var_live: vec![false; p.variables.len()],
            tearoff: vec![false; p.functions.len()],
            sel: HashSet::default(),
            sel_cone: HashMap::default(),
            instantiated: Arc::new(Instantiated::new(&hier)),
            hier,
            names_by_cone: vec![Vec::new(); p.classes.len()],
            js_names: HashSet::default(),
            constants: None,
            params: None,
            invoked: None,
            pending: HashMap::default(),
            extension_pending: HashMap::default(),
            open_extension_targets: ["Object", "Function", "Record"]
                .iter()
                .filter_map(|n| {
                    let core = p.core?;
                    let sym = e.interner.lookup(n)?;
                    match p.library(core).declared.get(&sym).and_then(|b| b.getter) {
                        Some(Element::Class(c)) => Some(c),
                        _ => None,
                    }
                })
                .collect(),
            all_members: HashSet::default(),
            queue: VecDeque::new(),
            seen_types: HashSet::default(),
            universal_names: universal,
            object_selectors: false,
            interop_open: false,
            static_access: dartforge_elements::env_switch!("DARTFORGE_JSPROD_STATIC_SELECTORS")
                .is_none_or(|v| v != "0"),
            local_names: dartforge_elements::env_switch!("DARTFORGE_JSPROD_LOCAL_NAMES")
                .is_none_or(|v| v != "0"),
            protocol_done: HashSet::default(),
            cause: Cause::Root,
            cause_fn: vec![None; p.functions.len()],
            cause_class: vec![None; p.classes.len()],
            cause_var: vec![None; p.variables.len()],
            items: 0,
            extensions_ready: false,
            write_target: None,
            call_target: None,
            compared_class_refs: HashSet::default(),
            include_sdk: false,
            natives: HashSet::default(),
            native_member_fns: HashMap::default(),
            native_member_vars: HashMap::default(),
            unnamed: Unnamed::default(),
            int_num: None,
            str_num: false,
            natives_by_interface: HashMap::default(),
            foreign_open: dartforge_elements::env_switch!("DARTFORGE_JSPROD_NATIVE_GATE")
                .is_some_and(|v| v == "0"),
            held_natives: Vec::new(),
            byte_data: None,
            held_byte_data: false,
            read_only_view_open: false,
            native_data_open: false,
            held_texts: Vec::new(),
            template_sel: HashSet::default(),
            template_calls: HashSet::default(),
            dartx_classes: HashSet::default(),
            operator_selectors: dartforge_elements::env_switch!(
                "DARTFORGE_JSPROD_OPERATOR_SELECTORS"
            )
            .is_none_or(|v| v != "0"),
            dom_open: dartforge_elements::env_switch!("DARTFORGE_JSPROD_DOM_POLYFILL")
                .is_some_and(|v| v == "0"),
            held_polyfill: None,
            records_seen: false,
            js_errors_open: dartforge_elements::env_switch!("DARTFORGE_JSPROD_JS_ERRORS_GATE")
                .is_some_and(|v| v == "0"),
            held_js_errors: Vec::new(),
            created_by_type: HashSet::default(),
        }
    }

    /// Whether operators are selectors ([`Engine::operator_selectors`]): only
    /// with the SDK in the world, where every operator use of the runtime is
    /// Dart code the impact sees (or text the verifier reads). The DDC
    /// `dart_sdk.js` calls operators of the program without the world seeing
    /// it.
    pub(crate) fn operators_by_selector(&self) -> bool {
        self.include_sdk && self.operator_selectors
    }

    /// `C.name` and `prefix.name` record no instance selector (the access is
    /// static); `DARTFORGE_JSPROD_STATIC_SELECTORS=0` goes back to recording
    /// an unrestricted one.
    pub(crate) fn static_access_selectors(&self) -> bool {
        self.static_access
    }

    /// An identifier resolved to a local or a parameter does not keep the
    /// statics and top-level members of the same name live;
    /// `DARTFORGE_JSPROD_LOCAL_NAMES=0` goes back to keeping them.
    pub(crate) fn local_names_resolved(&self) -> bool {
        self.local_names
    }

    /// `late` instance field initializers are walked with the field's getter
    /// (with the SDK in the world, where the emitter puts them there);
    /// `DARTFORGE_JSPROD_LATE_INITIALIZERS=0` walks them with the class.
    pub(crate) fn lazy_late_initializers(&self) -> bool {
        self.include_sdk
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_INITIALIZERS")
                .is_none_or(|v| v != "0")
    }

    /// Whether an instance member named `name` is live in every instantiated
    /// class, whatever the selectors say ([`Engine::universal_names`],
    /// narrowed by [`Engine::object_selectors`]).
    fn always_live(&self, name: &str) -> bool {
        if self.object_selectors {
            name == "call"
        } else {
            self.universal_names.contains(name)
        }
    }

    /// `extensionSymbol('x')` in the runtime: the runtime calls the `Object`
    /// member `x` (`_equals` is `==`) on a receiver it does not know
    /// ([`Engine::object_selectors`]).
    pub(crate) fn runtime_object_selector(&mut self, js_name: &str) {
        if !self.object_selectors {
            return;
        }
        let name = if js_name == "_equals" { "==" } else { js_name };
        self.new_external_selector(name);
    }

    fn is_user_lib(&self, l: LibraryId) -> bool {
        self.include_sdk || !self.e.program.library(l).is_sdk
    }
    fn is_user_class(&self, c: ClassId) -> bool {
        self.is_user_lib(self.e.program.class(c).library)
    }

    fn name(&self, s: SymbolId) -> &'a str {
        self.e.interner.resolve(s)
    }

    // ------------------------------------------------------------ marking

    /// Records the use of `to` by the item being processed ([`Engine::edges`]).
    #[inline]
    pub(crate) fn edge(&mut self, to: u32) {
        if self.edges.is_none() {
            return;
        }
        // Only uses between elements of the program: the SDK and the roots
        // always stay in the initial file (`units.rs`), so their edges never
        // lead anywhere, and they are most of the graph.
        let from = node(self.cause);
        if !self.program_node(from) || !self.program_node(to) {
            return;
        }
        if let Some(edges) = &mut self.edges
            && edges.last() != Some(&(from, to))
        {
            edges.push((from, to));
        }
    }

    /// Whether a node of [`Engine::edges`] is an element outside the SDK.
    fn program_node(&self, n: u32) -> bool {
        let kind = (n >> 30) as usize;
        kind > 0
            && (self.program_nodes[kind - 1].get((n & ((1 << 30) - 1)) as usize))
                .copied()
                .unwrap_or(false)
    }

    fn mark_fn_live(&mut self, f: FunctionElementId) {
        self.edge(node(Cause::Function(f)));
        self.touch(f);
        let i = f.0 as usize;
        if i >= self.fn_live.len() || self.fn_live[i] {
            return;
        }
        let func = self.e.program.function(f);
        if !self.is_user_lib(func.library) {
            return;
        }
        if !self.dom_open && self.include_sdk && is_dom_polyfill(self.e, f) {
            self.held_polyfill = Some(f);
            return;
        }
        if self.include_sdk && held_text(self.e, f).is_some_and(|held| !self.text_open(held)) {
            if !self.held_texts.contains(&f) {
                self.held_texts.push(f);
            }
            return;
        }
        self.fn_live[i] = true;
        if self.weak_constructor_targets.contains(&f) {
            self.tearoff[i] = true;
        }
        self.cause_fn[i] = Some(self.cause);
        if !self.js_errors_open
            && self.include_sdk
            && self.name(func.name) == "getThrown"
            && self.e.program.library(func.library).uri == "dart:_runtime"
        {
            let saved = self.cause;
            self.cause = Cause::Function(f);
            self.open_js_errors();
            self.cause = saved;
        }
        self.params_live(f);
        self.queue.push_back(Item::Function(f));
        if !self.foreign_open && opens_foreign(self.e.program, f) {
            self.open_foreign(f);
        }
        if self.object_selectors && !self.interop_open && opens_interop(self.e.program, f) {
            self.interop_open = true;
            let saved = self.cause;
            self.cause = Cause::Function(f);
            self.open_object_members();
            if std::mem::take(&mut self.held_byte_data)
                && let Some(c) = self.byte_data
            {
                self.mark_type(c);
            }
            self.release_texts();
            self.cause = saved;
        }
        if !self.dom_open
            && DOM_LIBRARIES.contains(&self.e.program.library(func.library).uri.as_str())
        {
            self.dom_open = true;
            if let Some(h) = self.held_polyfill.take() {
                let saved = self.cause;
                self.cause = Cause::Function(f);
                self.mark_fn_live(h);
                self.cause = saved;
            }
        }
    }

    /// Live native code creates objects of the class `c`, and of those below it.
    pub(crate) fn native_created(&mut self, c: ClassId) {
        if self.waits_for_object(c, true) {
            return;
        }
        if self.natives.contains(&c) {
            self.mark_type(c);
        }
        self.native_gives(c);
    }

    /// Live native code gives objects of type `t` to the program: those of its
    /// native subclasses too. `Object` stands for any object.
    pub(crate) fn native_gives(&mut self, t: ClassId) {
        if self.unnamed.members.is_empty()
            || self.unnamed.given.contains(&t)
            || self.waits_for_object(t, false)
        {
            return;
        }
        self.unnamed.given.insert(t);
        // `List` and the other generic types mean JavaScript's own, as in
        // dart2js: no native class of the browser.
        if !self.e.program.class(t).type_params.is_empty() {
            return;
        }
        let any = Some(t) == self.object_class();
        let mut arrive: Vec<ClassId> = Vec::new();
        for &c in self.unnamed.members.keys() {
            if any || self.is_subclass_of(c, t) {
                let mut class = Some(c);
                while let Some(c) = class.filter(|c| self.unnamed.members.contains_key(c)) {
                    arrive.push(c);
                    class = self.e.program.class(c).supertype_class;
                }
            }
        }
        arrive.sort();
        arrive.dedup();
        arrive.retain(|&c| self.unnamed.may_arrive.insert(c));
        for c in arrive {
            self.object_may_exist(c);
            let apart = (self.unnamed.apart.iter())
                .any(|(s, cs)| cs.contains(&c) && self.classes[s.0 as usize] >= ClassLevel::Type);
            if apart {
                self.mark_type(c);
            }
            for (key, native) in self.unnamed.members[&c].clone() {
                let dynamic = self.unnamed.dynamic.contains(&key);
                let used = self.sel.contains(&key)
                    || (self.sel_cone.get(&key))
                        .is_some_and(|ts| ts.iter().any(|&t| self.is_subclass_of(c, t)));
                if dynamic || used {
                    self.use_unnamed(c, native, dynamic);
                }
            }
        }
    }

    /// What gives `t` now is a member of a class of
    /// [`Unnamed::only_by_interface`]: it waits there.
    fn waits_for_object(&mut self, t: ClassId, created: bool) -> bool {
        if self.unnamed.only_by_interface.is_empty() {
            return false;
        }
        let Some(c) = self.class_of_cause() else {
            return false;
        };
        match self.unnamed.only_by_interface.get_mut(&c) {
            Some(waiting) => {
                waiting.push((t, created));
                true
            }
            None => false,
        }
    }

    /// The class whose instance member is the cause now: it runs only with an
    /// object of the class, unlike a static one or a constructor.
    fn class_of_cause(&self) -> Option<ClassId> {
        let Cause::Function(f) = self.cause else {
            return None;
        };
        let f = self.e.program.function(f);
        let constructor = matches!(
            f.kind,
            FunctionKind::Constructor | FunctionKind::SyntheticConstructor
        );
        f.class.filter(|_| !f.static_ && !f.factory && !constructor)
    }

    /// Code names the class `c`, or gives an object of it: its members may run.
    fn object_may_exist(&mut self, c: ClassId) {
        let Some(waiting) = self.unnamed.only_by_interface.remove(&c) else {
            return;
        };
        let saved = self.cause;
        self.cause = Cause::Class(c);
        for (t, created) in waiting {
            if created {
                self.native_created(t);
            } else {
                self.native_gives(t);
            }
        }
        self.cause = saved;
    }

    /// The native class `n` lives because a Dart interface of it does.
    fn live_by_interface(&mut self, n: ClassId) {
        if self.classes[n.0 as usize] < ClassLevel::Type
            && self.unnamed.members.contains_key(&n)
            && !self.unnamed.may_arrive.contains(&n)
        {
            self.unnamed.only_by_interface.entry(n).or_default();
        }
        if self.foreign_open || is_builtin_native(self.e.program, n) {
            self.unnamed.marked_by_interface.push(n);
            self.mark_type(n);
            self.unnamed.marked_by_interface.pop();
        } else if !self.held_natives.contains(&n) {
            self.held_natives.push(n);
        }
    }

    /// The program uses a member of the class `c` of [`Unnamed`].
    fn use_unnamed(&mut self, c: ClassId, native: Option<FunctionElementId>, dynamic: bool) {
        if dynamic || native.is_none() {
            self.mark_type(c);
        }
        if native.is_some() {
            impact::native_member_creates(self, native, None);
        }
    }

    /// A new use of the member `key`, for the classes of [`Unnamed`]: of an
    /// object of class `receiver`, or of an unknown one; `dynamic` when it is
    /// Dart code that uses it, not a text of JavaScript.
    fn wake_unnamed(&mut self, key: &str, receiver: Option<ClassId>, dynamic: bool) {
        let Some(members) = self.unnamed.by_member.get(key) else {
            return;
        };
        let mut members = members.clone();
        members.retain(|&(c, _)| {
            self.unnamed.may_arrive.contains(&c)
                && receiver.is_none_or(|t| self.is_subclass_of(c, t))
        });
        for (c, native) in members {
            self.use_unnamed(c, native, dynamic);
        }
    }

    /// The types that the live native member `signature` gives: its result and
    /// the parameters of the functions it calls back. With a `creates` the
    /// annotation already said the result.
    pub(crate) fn native_signature_gives(
        &mut self,
        signature: dartforge_types::table::TypeId,
        created: bool,
    ) {
        let table = self.e.table;
        let Type::Function {
            ret,
            positional,
            optional,
            named,
            ..
        } = table.get(signature)
        else {
            return;
        };
        if !created {
            self.native_type_given(*ret);
        }
        let parameters = positional.iter().chain(optional.iter()).copied();
        for t in parameters.chain(named.iter().map(|n| n.1)) {
            if let Type::Function {
                positional,
                optional,
                ..
            } = table.get(t)
            {
                for &a in positional.iter().chain(optional.iter()) {
                    self.native_type_given(a);
                }
            }
        }
    }

    pub(crate) fn native_type_given(&mut self, t: dartforge_types::table::TypeId) {
        let class = match self.e.table.get(t) {
            Type::Dynamic => self.object_class(),
            _ => self.class_of_type(t),
        };
        if let Some(c) = class {
            self.native_gives(c);
        }
    }

    /// Opens the gate of [`Engine::foreign_open`]: the held natives are
    /// instantiated, with the function that opened it as the cause.
    fn open_foreign(&mut self, f: FunctionElementId) {
        self.foreign_open = true;
        let saved = self.cause;
        self.cause = Cause::Function(f);
        for c in std::mem::take(&mut self.held_natives) {
            // The class lives, and still nothing gives an object of it.
            self.unnamed.marked_by_interface.push(c);
            self.instantiate(c);
            self.unnamed.marked_by_interface.pop();
        }
        self.cause = saved;
        // Foreign code may hand Dart a JavaScript error (a rejected
        // promise, a callback argument).
        self.open_js_errors();
    }

    /// Whether the program can have the objects that `held` waits for.
    fn text_open(&self, held: HeldText) -> bool {
        match held {
            HeldText::ForeignObject => self.interop_open || !self.object_selectors,
            HeldText::ReadOnlyView => self.read_only_view_open,
            HeldText::NativeData => self.native_data_open,
        }
    }

    /// The class `c` has an instance: whether it opens a text of
    /// `dart:_native_typed_data` that was not open.
    fn open_native_data(&mut self, c: ClassId) -> bool {
        if self.native_data_open && self.read_only_view_open {
            return false;
        }
        let class = self.e.program.class(c);
        if self.e.program.library(class.library).uri != "dart:_native_typed_data" {
            return false;
        }
        let view = !self.read_only_view_open
            && (self.e.interner.resolve(class.name)).starts_with("_Unmodifiable");
        let opened = view || !self.native_data_open;
        self.read_only_view_open |= view;
        self.native_data_open = true;
        opened
    }

    /// Something opened: the functions that waited for it become live.
    fn release_texts(&mut self) {
        for f in std::mem::take(&mut self.held_texts) {
            self.mark_fn_live(f);
        }
    }

    /// Whether a `DataView` can come from code that does not name
    /// [`Engine::byte_data`].
    fn byte_data_open(&self) -> bool {
        self.foreign_open && (self.interop_open || !self.object_selectors)
    }

    /// A JavaScript exception can become a Dart value: a `catch` (through
    /// `dart.getThrown`), a `JS()` *template* with its own `catch`, or
    /// foreign code. The held error interceptors are instantiated.
    pub(crate) fn open_js_errors(&mut self) {
        if self.js_errors_open {
            return;
        }
        self.js_errors_open = true;
        for c in std::mem::take(&mut self.held_js_errors) {
            self.instantiate(c);
        }
    }

    /// JavaScript code may hold any Dart object and a plain JavaScript object
    /// is an `Object` ([`Engine::object_selectors`]): every `Object` member is
    /// a live selector and `core.Object` is instantiated.
    fn open_object_members(&mut self) {
        let mut names: Vec<String> = self
            .universal_names
            .iter()
            .filter(|n| n.as_str() != "call")
            .cloned()
            .collect();
        names.sort();
        for n in names {
            self.new_external_selector(&n);
        }
        if let Some(obj) = self.object_class() {
            self.instantiate(obj);
        }
    }

    /// `dart:_runtime`'s `RecordImpl` (the representation of every record
    /// value) is instantiated.
    fn record_impl_instantiated(&self) -> bool {
        let p = self.e.program;
        p.classes.iter().enumerate().any(|(i, c)| {
            self.classes[i] == ClassLevel::Instantiated
                && self.name(c.name) == "RecordImpl"
                && p.library(c.library).uri == "dart:_runtime"
        })
    }

    /// The world saw a record type or literal.
    pub(crate) fn see_records(&mut self) {
        if !self.records_seen
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_RECORDS_WHY").is_some()
        {
            let who = match self.cause {
                Cause::Function(f) => {
                    let p = self.e.program;
                    let func = p.function(f);
                    format!("{}::{}", p.library(func.library).uri, self.name(func.name))
                }
                other => format!("{other:?}"),
            };
            eprintln!("[jsprod] records seen in {who}");
        }
        self.records_seen = true;
    }

    /// The class `name` of `dart:core`.
    pub(crate) fn core_class(&self, name: &str) -> Option<ClassId> {
        let p = self.e.program;
        let sym = self.e.interner.lookup(name)?;
        match p.library(p.core?).declared.get(&sym).and_then(|b| b.getter) {
            Some(Element::Class(c)) => Some(c),
            _ => None,
        }
    }

    /// `sub` is `sup` or one of its subtypes.
    pub(crate) fn is_subclass_of(&self, sub: ClassId, sup: ClassId) -> bool {
        self.hier.is_subtype(sub, sup)
    }

    /// `dart:core`'s `Object`.
    fn object_class(&self) -> Option<ClassId> {
        let p = self.e.program;
        let sym = self.e.interner.lookup("Object")?;
        match p.library(p.core?).declared.get(&sym).and_then(|b| b.getter) {
            Some(Element::Class(c)) => Some(c),
            _ => None,
        }
    }

    pub(crate) fn use_variable(&mut self, v: VariableId) {
        self.use_variable_with_receiver(v, None);
    }

    pub(crate) fn use_variable_with_receiver(&mut self, v: VariableId, receiver: Option<ClassId>) {
        self.edge(node(Cause::Variable(v)));
        let i = v.0 as usize;
        if i >= self.var_live.len() || self.var_live[i] {
            return;
        }
        let var = self.e.program.variable(v);
        if !self.is_user_lib(var.library) {
            return;
        }
        // With the SDK in the world (the production profile of our own SDK),
        // the primitive constant is folded at the use site by the emitter:
        // the variable is not read at run time and does not need to exist.
        if self.include_sdk && is_inlinable_constant(self.e.program, v) {
            return;
        }
        // An instance field is storage: it lives with the instantiated class,
        // and access goes through a selector. Only top-level and static
        // variables get here. `Resolved` does not say whether the use is a
        // read or a write, so the read kind applies (the exact write comes
        // from the `Assign` target); the worst case is keeping the getter,
        // never pruning the setter without a record.
        if var.class.is_some() && !var.static_ && var.extension.is_none() {
            let n = self.name(var.name).to_string();
            self.new_selector_with_receiver(&n, receiver);
            return;
        }
        self.var_live[i] = true;
        self.cause_var[i] = Some(self.cause);
        if let Some(g) = var.getter {
            self.mark_fn_live(g);
        }
        if let Some(s) = var.setter {
            self.mark_fn_live(s);
        }
        if let Some(c) = var.class {
            self.mark_type(c);
        }
        self.queue.push_back(Item::Variable(v));
    }

    pub(crate) fn new_selector(&mut self, name: &str) {
        if !self.unnamed.members.is_empty()
            && !self.unnamed.dynamic.contains(name)
            && self.unnamed.dynamic.insert(name.to_string())
        {
            self.wake_unnamed(name, None, true);
        }
        self.add_selector(name);
    }

    fn add_selector(&mut self, name: &str) {
        // Read and call (`x.foo`, `x.foo()`) apply to the getter and the
        // method; the write (`x.foo = v`) records `foo_=` separately (the
        // setter's key in `instance_members`). Without a suffix there is no
        // serving across kinds: a read `foo` never keeps a `set foo` live.
        if self.sel.contains(name) {
            return;
        }
        self.trace_selector(name, None);
        self.sel.insert(name.to_string());
        if let Some(by_owner) = self.pending.remove(name) {
            let mut fs: Vec<FunctionElementId> = by_owner.into_values().flatten().collect();
            fs.sort();
            for f in fs {
                self.mark_fn_live(f);
            }
        }
        self.wake_unnamed(name, None, false);
        self.wake_extensions(name, None);
    }

    /// Wakes the pending extension members named `name` that a use with the
    /// receiver class `receiver` may reach: all of them when the receiver is
    /// unknown, otherwise those whose `on` class is related to it.
    fn wake_extensions(&mut self, name: &str, receiver: Option<ClassId>) {
        let Some(list) = self.extension_pending.get_mut(name) else {
            return;
        };
        let open = &self.open_extension_targets;
        let mut wake = Vec::new();
        list.retain(|&(on, f)| {
            let hit = match receiver {
                None => on == NO_OWNER || open.contains(&on),
                Some(t) => on == NO_OWNER || self.instantiated.reaches(&self.hier, on, t),
            };
            if hit {
                wake.push(f);
            }
            !hit
        });
        if list.is_empty() {
            self.extension_pending.remove(name);
        }
        wake.sort();
        for f in wake {
            self.mark_fn_live(f);
        }
    }

    /// The extension member `f` named `name` is already reached by the
    /// selectors recorded so far ([`Engine::wake_extensions`]'s rule).
    fn extension_reached(&self, name: &str, on: ClassId) -> bool {
        if self.sel.contains(name) && (on == NO_OWNER || self.open_extension_targets.contains(&on))
        {
            return true;
        }
        self.sel_cone.get(name).is_some_and(|cs| {
            cs.iter()
                .any(|t| on == NO_OWNER || self.instantiated.reaches(&self.hier, on, *t))
        })
    }

    /// A name called from outside the program (`dart.dsend`/`dput` in the
    /// runtime): it may be a read or a write, so it applies to both kinds (the
    /// write one is the `name_=` key of `instance_members`).
    pub(crate) fn new_external_selector(&mut self, name: &str) {
        self.poison_name_str(name);
        self.add_selector(name);
        if !name.ends_with('=') {
            self.add_selector(&format!("{name}_="));
        }
    }

    /// A member name written in a `JS()` *template* (`#.split(#)`), read or
    /// written on an untyped receiver: a string-keyed JavaScript property.
    /// It applies to every class except the [`World::dartx_classes`], whose
    /// members live under symbols — the `.split` of the template is the
    /// JavaScript one, not `JSString.split`.
    pub(crate) fn new_template_selector(&mut self, name: &str) {
        let mut names = vec![name.to_string()];
        if !name.ends_with('=') {
            names.push(format!("{name}_="));
        }
        for n in names {
            if self.sel.contains(&n) || !self.template_sel.insert(n.clone()) {
                continue;
            }
            let Some(by_owner) = self.pending.get_mut(&n) else {
                continue;
            };
            let wake: Vec<ClassId> = by_owner
                .keys()
                .copied()
                .filter(|k| *k == NO_OWNER || !self.dartx_classes.contains(k))
                .collect();
            let mut fs: Vec<FunctionElementId> = Vec::new();
            for k in wake {
                fs.extend(by_owner.remove(&k).unwrap_or_default());
            }
            if by_owner.is_empty() {
                self.pending.remove(&n);
            }
            fs.sort();
            for f in fs {
                self.mark_fn_live(f);
            }
        }
    }

    /// A member name a `JS()` *template* only calls (`#.name(…)`): like
    /// [`Engine::new_template_selector`], but only methods answer a call (a
    /// getter's value or a field would be called, not the member).
    /// `DARTFORGE_JSPROD_TEMPLATE_CALLS=0` treats it as any use.
    pub(crate) fn new_template_call(&mut self, name: &str) {
        if dartforge_elements::env_switch!("DARTFORGE_JSPROD_TEMPLATE_CALLS")
            .is_some_and(|v| v == "0")
        {
            self.new_template_selector(name);
            return;
        }
        if self.sel.contains(name)
            || self.template_sel.contains(name)
            || !self.template_calls.insert(name.to_string())
        {
            return;
        }
        let Some(mut by_owner) = self.pending.remove(name) else {
            return;
        };
        let p = self.e.program;
        let mut fs: Vec<FunctionElementId> = Vec::new();
        for (k, list) in by_owner.iter_mut() {
            if *k != NO_OWNER && self.dartx_classes.contains(k) {
                continue;
            }
            list.retain(|f| {
                let method = p.function(*f).kind == FunctionKind::Function;
                if method {
                    fs.push(*f);
                }
                !method
            });
        }
        by_owner.retain(|_, v| !v.is_empty());
        if !by_owner.is_empty() {
            self.pending.insert(name.to_string(), by_owner);
        }
        fs.sort();
        for f in fs {
            self.mark_fn_live(f);
        }
    }

    /// A member use with the receiver's static type known: `None` is the old
    /// behavior (unrestricted selector, applies to every instantiated class);
    /// `Some(t)` restricts to the cone of `t` — classes outside `t`'s
    /// hierarchy do not keep the member live. Monotonic like the rest of the
    /// fixed point: each new call only turns on more members, never off.
    pub(crate) fn new_selector_with_receiver(&mut self, name: &str, receiver: Option<ClassId>) {
        let Some(t) = receiver else {
            self.new_selector(name);
            return;
        };
        // With the SDK in the world: an `int` at run time is a JS number,
        // whose class is `JSNumber` — which implements `double`, not `int`
        // (DDC's `JSInt` is never instantiated). The cone of `int` is `num`'s.
        let t = match self.int_num {
            Some((int, num)) if t == int => num,
            _ => t,
        };
        // Extension type (including the implicit `this` of one of its
        // members): at run time the value is the representation.
        let t = if self.include_sdk && self.e.program.class(t).kind == ClassKind::ExtensionType {
            match self
                .e
                .program
                .class(t)
                .representation
                .and_then(|v| self.e.outline.variables.get(v.0 as usize))
                .and_then(|vt| vt.declared_type.or(vt.inferred))
                .and_then(|ty| self.class_of_type(ty))
            {
                Some(r) if r != t => match self.int_num {
                    Some((int, num)) if r == int => num,
                    _ => r,
                },
                _ => t,
            }
        } else if self.e.program.class(t).kind == ClassKind::ExtensionType {
            // Without the SDK (the native world): the representation's program
            // class is the cone (a member of a class the extension type
            // implements, `implements A, B`); an SDK representation is outside
            // the world, so the selector stays unrestricted.
            match self
                .e
                .program
                .class(t)
                .representation
                .and_then(|v| self.e.outline.variables.get(v.0 as usize))
                .and_then(|vt| vt.declared_type.or(vt.inferred))
                .and_then(|ty| self.class_of_type(ty))
                .filter(|&r| {
                    !self
                        .e
                        .program
                        .library(self.e.program.class(r).library)
                        .is_sdk
                }) {
                Some(r) => r,
                None => {
                    self.new_selector(name);
                    return;
                }
            }
        } else {
            t
        };
        if self.sel.contains(name) {
            return;
        }
        // An already recorded (name, cone) pair wakes up nothing new (dart2js's
        // `addReceiverConstraint`, `resolution_world_builder.dart:541-560`).
        match self.sel_cone.get_mut(name) {
            Some(cs) => {
                if !cs.insert(t) {
                    return;
                }
            }
            None => {
                self.sel_cone
                    .insert(name.to_string(), HashSet::from_iter([t]));
            }
        }
        self.trace_selector(name, Some(t));
        if let Some(l) = self.names_by_cone.get_mut(t.0 as usize) {
            l.push(name.to_string());
        }
        self.wake_extensions(name, Some(t));
        self.wake_unnamed(name, Some(t), false);
        // Wake up only the pending members of the same key inside the cone of
        // `t`; the rest stays pending (it is not pruning, it is waiting).
        let Some(by_owner) = self.pending.get_mut(name) else {
            return;
        };
        let mut to_wake: Vec<ClassId> = Vec::new();
        for &k in by_owner.keys() {
            if k == NO_OWNER || self.instantiated.reaches(&self.hier, k, t) {
                to_wake.push(k);
            }
        }
        let mut fs: Vec<FunctionElementId> = Vec::new();
        for k in to_wake {
            fs.extend(by_owner.remove(&k).unwrap_or_default());
        }
        if by_owner.is_empty() {
            self.pending.remove(name);
        }
        fs.sort();
        for f in fs {
            self.mark_fn_live(f);
        }
    }

    /// `DARTFORGE_JSPROD_SEL_WHY=name` (diagnostics): who records the
    /// selector `name`, and with which receiver cone; `*` traces every one.
    fn trace_selector(&self, name: &str, cone: Option<ClassId>) {
        let Some(target) = dartforge_elements::env_switch!("DARTFORGE_JSPROD_SEL_WHY") else {
            return;
        };
        if target != name && target != "*" {
            return;
        }
        let p = self.e.program;
        let who = match self.cause {
            Cause::Function(f) => {
                let func = p.function(f);
                let owner = func
                    .class
                    .map(|c| format!("{}.", self.name(p.class(c).name)))
                    .unwrap_or_default();
                format!(
                    "{}::{owner}{}",
                    p.library(func.library).uri,
                    self.name(func.name)
                )
            }
            Cause::Variable(v) => {
                let var = p.variable(v);
                let owner = var
                    .class
                    .map(|c| format!("{}.", self.name(p.class(c).name)))
                    .unwrap_or_default();
                format!(
                    "{}::{owner}{}",
                    p.library(var.library).uri,
                    self.name(var.name)
                )
            }
            other => format!("{other:?}"),
        };
        let cone = cone.map_or("(unrestricted)".to_string(), |c| {
            self.name(p.class(c).name).to_string()
        });
        eprintln!("[jsprod] selector {name} cone {cone} recorded by {who}");
    }

    /// The selector `name` (unrestricted or restricted) keeps a member of the
    /// instantiated `class` live (the rule is `Instantiated::reaches`).
    pub(crate) fn selector_for(&mut self, name: &str, class: ClassId) -> bool {
        if self.sel.contains(name)
            || (self.template_sel.contains(name) && !self.dartx_classes.contains(&class))
        {
            return true;
        }
        match self.sel_cone.get(name) {
            Some(cs) => cs
                .iter()
                .any(|c| self.instantiated.reaches(&self.hier, class, *c)),
            None => false,
        }
    }

    /// The class of static type `t`, when it exists and is nominal: `C`,
    /// `C?`, an extension type, a type variable (through its bound) and a
    /// promoted variable `X & B` (through `B`). `dynamic`, an inference gap, a
    /// function, a record, `FutureOr`, a type variable without a class in its
    /// bound and `Null`/`Never`/`void` give `None` — unknown receiver,
    /// unrestricted selector.
    pub(crate) fn class_of_type(&self, t: dartforge_types::table::TypeId) -> Option<ClassId> {
        use dartforge_types::table::Type;
        let mut cur = t;
        for _ in 0..8 {
            if cur.0 as usize >= self.e.table.len() {
                return None;
            }
            match self.e.table.get(cur) {
                Type::Dynamic | Type::Void | Type::Never | Type::Null => return None,
                Type::Interface { class, .. } => return Some(*class),
                // With the SDK in the world, an extension type is, at run
                // time, the value of its representation: the cone is the
                // representation's (`$this[$toUpperCase]` on an extension type
                // over `String` calls `JSString`).
                Type::ExtensionType { decl: class, .. } if self.include_sdk => {
                    let rep = self.e.program.class(*class).representation;
                    match rep
                        .and_then(|v| self.e.outline.variables.get(v.0 as usize))
                        .and_then(|vt| vt.declared_type.or(vt.inferred))
                    {
                        Some(t) if t != cur => cur = t,
                        _ => return Some(*class),
                    }
                }
                Type::ExtensionType { decl: class, .. } => return Some(*class),
                Type::Function { .. } | Type::Record { .. } => return None,
                Type::TypeParameter { param, .. } => cur = self.e.table.param(*param).bound,
                // `X & B` (promoted type variable): the value is a `B`.
                Type::Intersection { bound, .. } => cur = *bound,
                Type::FutureOr { .. } => return None,
            }
        }
        None
    }

    /// The selector key of an instance member: `foo` for read and call,
    /// `foo_=` for write — the same key as in `instance_members`.
    pub(crate) fn instance_member_key(&self, f: FunctionElementId) -> String {
        let func = self.e.program.function(f);
        let name = self.name(func.name);
        if func.kind == FunctionKind::Setter {
            return format!("{name}_=");
        }
        if func.kind == FunctionKind::ImplicitAccessor
            && let Some(v) = func.variable
            && self.e.program.variable(v).setter == Some(f)
        {
            return format!("{name}_=");
        }
        name.to_string()
    }

    /// Use of a function through its element: static, top-level, extension
    /// or constructor go directly; an instance member becomes a selector
    /// (restricted to the cone of `receiver`, when known).
    pub(crate) fn use_function(&mut self, f: FunctionElementId) {
        self.use_function_with_receiver(f, None);
    }

    pub(crate) fn use_function_with_receiver(
        &mut self,
        f: FunctionElementId,
        receiver: Option<ClassId>,
    ) {
        let func = self.e.program.function(f);
        match func.kind {
            FunctionKind::Constructor | FunctionKind::SyntheticConstructor => {
                self.use_constructor(f, false)
            }
            _ => {
                // Member of an extension type: static dispatch (like an
                // extension's), live through use, without waiting for
                // instantiation.
                let in_extension_type = func
                    .class
                    .is_some_and(|c| self.e.program.class(c).kind == ClassKind::ExtensionType);
                let instance = func.class.is_some()
                    && !func.static_
                    && func.extension.is_none()
                    && !in_extension_type;
                if instance {
                    let n = self.instance_member_key(f);
                    self.new_selector_with_receiver(&n, receiver);
                } else {
                    if let Some(v) = func.variable
                        && func.kind == FunctionKind::ImplicitAccessor
                    {
                        self.use_variable(v);
                        return;
                    }
                    if func.extension.is_some() {
                        let n = self.instance_member_key(f);
                        self.new_selector(&n);
                    }
                    if let Some(c) = func.class {
                        self.mark_type(c);
                    }
                    self.mark_fn_live(f);
                }
            }
        }
    }

    fn use_function_directly(&mut self, f: FunctionElementId) {
        // A root is called from outside, with any arguments.
        self.poison_function(f);
        self.use_function(f);
        self.mark_fn_live(f);
    }

    /// `C(..)`, `new C.n(..)`, `const C()`, tearoff `C.new`.
    pub(crate) fn use_constructor(&mut self, f: FunctionElementId, tearoff: bool) {
        let func = self.e.program.function(f);
        let Some(c) = func.class else { return };
        if !self.is_user_class(c) {
            return;
        }
        if tearoff {
            self.tearoff[f.0 as usize] = true;
        }
        if func.factory {
            self.mark_type(c);
        } else {
            self.instantiate(c);
        }
        self.mark_fn_live(f);
    }

    /// `C.name(..)` / `C(..)` through the class: the declared constructor, or
    /// — a mixin application, `class C = S with M;`, which has none — the
    /// direct instantiation, forwarding to the superclass constructor of
    /// that name (a mixin application has every generative constructor of its
    /// superclass, named ones included).
    pub(crate) fn create(&mut self, c: ClassId, name: &str, tearoff: bool) {
        if let Some(f) = self.constructor(c, name) {
            self.use_constructor(f, tearoff);
        } else if self.e.program.class(c).constructors.is_empty() && self.is_user_class(c) {
            self.instantiate(c);
            let n = if name == "new" { "" } else { name };
            if let Some(sc) = self.super_constructor(c, n) {
                self.use_constructor_from_initializer(sc);
            }
        }
    }

    /// A constructor call as an initializer (`super(..)`, `this.n(..)`,
    /// implicit super): it does not instantiate the class — the instantiated
    /// subclass has already instantiated the chain.
    pub(crate) fn use_constructor_from_initializer(&mut self, f: FunctionElementId) {
        let func = self.e.program.function(f);
        if let Some(c) = func.class {
            self.mark_type(c);
        }
        self.mark_fn_live(f);
    }

    pub(crate) fn mark_type(&mut self, c: ClassId) {
        self.edge(node(Cause::Class(c)));
        // Neither does a member of the class, when it names the class itself
        // (the type of its `this`).
        if !self.unnamed.only_by_interface.is_empty()
            && !self.unnamed.marked_by_interface.contains(&c)
            && self.class_of_cause() != Some(c)
        {
            self.object_may_exist(c);
        }
        let i = c.0 as usize;
        if i >= self.classes.len() || !self.is_user_class(c) || self.classes[i] >= ClassLevel::Type
        {
            return;
        }
        self.classes[i] = ClassLevel::Type;
        self.cause_class[i] = Some(self.cause);
        let p = self.e.program;
        let class = p.class(c);
        if self.created_by_type.contains(&c) {
            self.instantiate(c);
        }
        // A referenced enum: the constants exist with the class.
        if class.kind == ClassKind::Enum {
            self.instantiate(c);
            // The `_Enum` fields that the emitter reads without going through
            // the model (the enum's synthetic `index`, the `_name` of
            // `toString`). In the element model the enum implements `Enum`; in
            // JS it extends `core._Enum`, which the emitter sets as the
            // superclass.
            if self.include_sdk {
                let en = p.core.and_then(|core| {
                    let s = self.e.interner.lookup("_Enum")?;
                    match p.library(core).declared.get(&s)?.getter? {
                        Element::Class(k) => Some(k),
                        _ => None,
                    }
                });
                if let Some(en) = en {
                    self.instantiate(en);
                    // Enum mixin wrappers forward to this constructor even
                    // though the model only exposes the Enum interface.
                    // Its synthetic index/name arguments are not AST calls.
                    if !class.mixin_classes.is_empty()
                        && let Some(ctor) = self.constructor(en, "")
                    {
                        self.use_function_directly(ctor);
                    }
                    for n in ["index", "_name", "toString", "_enumToString", "name"] {
                        self.new_selector_with_receiver(n, Some(en));
                    }
                }
            }
        }
        // A native class live as a type is instantiated: the object comes from
        // the browser (or is a JS primitive), not from a `new` in the program.
        if self.natives.contains(&c) {
            if self.foreign_open || is_builtin_native(p, c) {
                self.instantiate(c);
            } else if !self.held_natives.contains(&c) {
                self.held_natives.push(c);
            }
            for s in self.unnamed.apart.get(&c).cloned().unwrap_or_default() {
                if self.unnamed.may_arrive.contains(&s) {
                    self.mark_type(s);
                }
            }
        }
        if let Some(ns) = self.natives_by_interface.get(&c).cloned() {
            for n in ns {
                // With the gate closed no native object exists, so the
                // interface does not make the native live, not even as a type.
                if self.byte_data == Some(n) && !self.byte_data_open() {
                    self.held_byte_data = true;
                } else {
                    self.live_by_interface(n);
                }
            }
        }
        let mut supers: Vec<ClassId> = Vec::new();
        supers.extend(class.supertype_class);
        supers.extend(class.mixin_classes.iter().copied());
        supers.extend(class.interface_classes.iter().copied());
        supers.extend(class.on_classes.iter().copied());
        for s in supers {
            self.mark_type(s);
        }
        // Type arguments of the supertypes enter the class's rti rules.
        if let Some(ct) = self.e.outline.classes.get(i) {
            let mut ts: Vec<dartforge_types::table::TypeId> = Vec::new();
            ts.extend(ct.supertype);
            ts.extend(ct.mixins.iter().copied());
            ts.extend(ct.interfaces.iter().copied());
            ts.extend(ct.on.iter().copied());
            for &tp in ct.type_params.iter() {
                ts.push(self.e.table.param(tp).bound);
            }
            for t in ts {
                self.visit_type(t);
            }
        }
        // Types of the instance fields: the emitter writes `setFieldSignature`
        // for every emitted class, including the type-only one.
        for &vid in &class.fields {
            if p.variable(vid).static_ {
                continue;
            }
            if let Some(vt) = self.e.outline.variables.get(vid.0 as usize)
                && let Some(t) = vt.declared_type.or(vt.inferred)
            {
                self.visit_type(t);
            }
        }
        if let Some(rep) = class.representation
            && let Some(vt) = self.e.outline.variables.get(rep.0 as usize)
            && let Some(t) = vt.declared_type.or(vt.inferred)
        {
            self.visit_type(t);
        }
    }

    /// Classes cited by a type of the `TypeTable`.
    pub(crate) fn visit_type(&mut self, t: dartforge_types::table::TypeId) {
        if !self.seen_types.insert(t) {
            return;
        }
        let table = self.e.table;
        if t.0 as usize >= table.len() {
            return;
        }
        match table.get(t) {
            Type::Dynamic | Type::Void | Type::Never | Type::Null => {}
            Type::Interface { class, args, .. }
            | Type::ExtensionType {
                decl: class, args, ..
            } => {
                let (class, args) = (*class, args.clone());
                self.mark_type(class);
                for a in args.iter() {
                    self.visit_type(*a);
                }
            }
            Type::Function {
                type_params,
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                let mut ts: Vec<dartforge_types::table::TypeId> = vec![*ret];
                ts.extend(positional.iter().copied());
                ts.extend(optional.iter().copied());
                ts.extend(named.iter().map(|(_, t, _)| *t));
                ts.extend(type_params.iter().map(|p| table.param(*p).bound));
                for x in ts {
                    self.visit_type(x);
                }
            }
            Type::Record {
                positional, named, ..
            } => {
                self.see_records();
                let mut ts: Vec<dartforge_types::table::TypeId> = positional.to_vec();
                ts.extend(named.iter().map(|(_, t)| *t));
                for x in ts {
                    self.visit_type(x);
                }
            }
            Type::TypeParameter { param, .. } => {
                let b = table.param(*param).bound;
                self.visit_type(b);
            }
            Type::FutureOr { arg, .. } => {
                let a = *arg;
                self.visit_type(a);
            }
            Type::Intersection { param, bound } => {
                let (b, pb) = (*bound, table.param(*param).bound);
                self.visit_type(b);
                self.visit_type(pb);
            }
        }
    }

    /// Instantiates `c` and its superclass chain (`_processInstantiatedClass`,
    /// `resolution_world_builder.dart:706-737`), with the applied mixins.
    pub(crate) fn instantiate(&mut self, c: ClassId) {
        if !self.is_user_class(c) {
            return;
        }
        let p = self.e.program;
        let mut chain: Vec<ClassId> = Vec::new();
        let mut cur = Some(c);
        while let Some(k) = cur {
            if !self.is_user_class(k) || chain.contains(&k) {
                break;
            }
            chain.push(k);
            cur = p.class(k).supertype_class;
        }
        for k in chain.clone() {
            let mixins = self.applied_mixins(k);
            self.raise_to_instantiated(k);
            for mx in mixins {
                if self.is_user_class(mx) {
                    self.raise_to_instantiated(mx);
                }
            }
        }
        // The SDK protocol is relative to the constructed class: a `compareTo`
        // inherited from a superclass without `Comparable` is called too.
        if self.protocol_done.insert(c) {
            self.apply_protocol(c);
        }
    }

    fn raise_to_instantiated(&mut self, k: ClassId) {
        self.edge(node(Cause::Class(k)));
        let i = k.0 as usize;
        if self.classes[i] == ClassLevel::Instantiated {
            return;
        }
        self.mark_type(k);
        self.classes[i] = ClassLevel::Instantiated;
        if self.cause_class[i].is_none() {
            self.cause_class[i] = Some(self.cause);
        }
        if self.open_native_data(k) {
            self.release_texts();
        }
        self.register_instantiated(k);
        self.queue.push_back(Item::Fields(k));
        self.process_members(k, false);
    }

    /// Stores the words (identifiers) of a `JS()` *template*.
    pub(crate) fn record_js_words(&mut self, t: &str) {
        // Only what can be a property name: after `.`, before `:` (an object
        // literal key) or between quotes. Local and global variables of the
        // *template* are not properties.
        let b = t.as_bytes();
        let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
        let mut i = 0;
        let mut quote: Option<u8> = None;
        while i < b.len() {
            let c = b[i];
            if let Some(q) = quote {
                if c == q {
                    quote = None;
                }
            } else if c == b'\'' || c == b'"' {
                quote = Some(c);
            }
            if !ident(c) || c.is_ascii_digit() {
                i += 1;
                continue;
            }
            let start = i;
            while i < b.len() && ident(b[i]) {
                i += 1;
            }
            let w = &t[start..i];
            let mut j = i;
            while j < b.len() && b[j] == b' ' {
                j += 1;
            }
            let after_dot = start > 0 && b[start - 1] == b'.';
            let key = j < b.len() && b[j] == b':' && b.get(j + 1) != Some(&b':');
            if (after_dot || key || quote.is_some()) && !self.js_names.contains(w) {
                self.js_names.insert(w.to_string());
            }
        }
    }

    /// `k` has just been instantiated: it enters the instantiated subtypes of
    /// each of its supertypes and wakes up the pending members that the third
    /// case of [`Instantiated::reaches`] now serves — a member of an owner `M` with
    /// `k ⊑ M`, pending on a name recorded with cone `T` and `k ⊑ T`. It is the
    /// "new class" side of the matching (`_processInstantiatedClass` →
    /// `processClassMembers`, `resolution/enqueuer.dart:135-139`).
    fn register_instantiated(&mut self, k: ClassId) {
        let hier = Arc::clone(&self.hier);
        let sups = hier.supertypes(k);
        Arc::make_mut(&mut self.instantiated).add(&hier, k);
        if self.pending.is_empty() {
            return;
        }
        let mut fs: Vec<FunctionElementId> = Vec::new();
        for t in sups {
            let Some(names) = self.names_by_cone.get(t.0 as usize) else {
                continue;
            };
            if names.is_empty() {
                continue;
            }
            for n in names {
                let Some(by_owner) = self.pending.get_mut(n.as_str()) else {
                    continue;
                };
                for m in sups {
                    if let Some(v) = by_owner.remove(m) {
                        fs.extend(v);
                    }
                }
                // Only here: a scan of every pending name for each class was
                // quadratic.
                if by_owner.is_empty() {
                    self.pending.remove(n.as_str());
                }
            }
        }
        if fs.is_empty() {
            return;
        }
        fs.sort();
        fs.dedup();
        for f in fs {
            self.mark_fn_live(f);
        }
    }

    /// Instance members of `k` (already instantiated): live if the key is a
    /// live selector **for `k`** (unrestricted or in its cone) or a protocol
    /// one; otherwise pending on the key (`foo` and `foo_=` are pending
    /// separately).
    fn process_members(&mut self, k: ClassId, only_pending: bool) {
        let p = self.e.program;
        let class = p.class(k);
        let all = self.all_members.contains(&k) || class.kind == ClassKind::Enum;
        let mut members: Vec<(dartforge_intern::SymbolId, FunctionElementId)> = class
            .instance_members
            .iter()
            .map(|(s, f)| (*s, *f))
            .collect();
        members.sort_by_key(|(_, f)| *f);
        for (key, f) in members {
            let func = p.function(f);
            let name = self.name(key).to_string();
            let live = all
                || (func.kind == FunctionKind::Operator && !self.operators_by_selector())
                || self.always_live(name.as_str())
                || self.selector_for(name.as_str(), k)
                || (func.kind == FunctionKind::Function
                    && self.template_calls.contains(&name)
                    && !self.dartx_classes.contains(&k));
            if live && !only_pending {
                self.mark_fn_live(f);
            } else if !live {
                self.pending
                    .entry(name)
                    .or_default()
                    .entry(k)
                    .or_default()
                    .push(f);
            }
        }
    }

    /// The classes `k` mixes in, transitively: a mixin that is itself a mixin
    /// application (`class A = Object with M;` mixed into `B`, legacy mixins)
    /// brings the members of the classes it mixes in.
    fn applied_mixins(&self, k: ClassId) -> Vec<ClassId> {
        let p = self.e.program;
        let mut out: Vec<ClassId> = Vec::new();
        let mut work: Vec<ClassId> = p.class(k).mixin_classes.clone();
        while let Some(m) = work.pop() {
            if m == k || out.contains(&m) {
                continue;
            }
            out.push(m);
            work.extend(p.class(m).mixin_classes.iter().copied());
        }
        out
    }

    fn process_chain_members(&mut self, k: ClassId, only_pending: bool) {
        self.process_members(k, only_pending);
    }

    /// Rule (i) of the contract: the implementation, in `c`'s chain, of every
    /// instance member declared in an SDK supertype of `c`. Matching is by
    /// key (`foo_=` matches `set foo`), as for the pending members.
    fn apply_protocol(&mut self, c: ClassId) {
        let p = self.e.program;
        let mut seen: HashSet<ClassId> = HashSet::default();
        let mut work = vec![c];
        let mut names: HashSet<&'a str> = HashSet::default();
        while let Some(k) = work.pop() {
            if !seen.insert(k) {
                continue;
            }
            let class = p.class(k);
            if !self.is_user_class(k) {
                for s in class.instance_members.keys() {
                    names.insert(self.name(*s));
                }
            }
            work.extend(class.supertype_class);
            work.extend(class.mixin_classes.iter().copied());
            work.extend(class.interface_classes.iter().copied());
            work.extend(class.on_classes.iter().copied());
        }
        if names.is_empty() {
            return;
        }
        // The members with those names, in the chain and in the applied mixins.
        let mut targets: Vec<ClassId> = Vec::new();
        let mut cur = Some(c);
        while let Some(k) = cur {
            if !self.is_user_class(k) || targets.contains(&k) {
                break;
            }
            targets.push(k);
            targets.extend(
                self.applied_mixins(k)
                    .into_iter()
                    .filter(|m| self.is_user_class(*m)),
            );
            cur = p.class(k).supertype_class;
        }
        for k in targets {
            let mut members: Vec<(dartforge_intern::SymbolId, FunctionElementId)> = p
                .class(k)
                .instance_members
                .iter()
                .map(|(s, f)| (*s, *f))
                .collect();
            members.sort_by_key(|(_, f)| *f);
            for (key, f) in members {
                if names.contains(self.name(key)) {
                    self.mark_fn_live(f);
                }
            }
        }
    }

    /// Instance members of the user's extensions: "always instantiated"
    /// owners, live by name (unrestricted **or** restricted — an extension
    /// member has no owner class for the cone). The emitter resolves
    /// extensions on its own (`call.rs::try_extension_call`), so matching
    /// through `Resolved` would diverge from it.
    fn init_extensions(&mut self) {
        if self.extensions_ready {
            return;
        }
        self.extensions_ready = true;
        let p = self.e.program;
        // Without operator selectors (the DDC `dart_sdk.js` calls operators the
        // world does not see) an extension operator stays live, as before.
        let operators_live = !self.operators_by_selector();
        for (i, ext) in p.extensions.iter().enumerate() {
            if !self.is_user_lib(ext.library) {
                continue;
            }
            // The class of the `on` type: a use whose receiver is unrelated to
            // it cannot resolve to this extension.
            let on = self
                .e
                .outline
                .extensions
                .get(i)
                .and_then(|x| self.class_of_type(x.on))
                .unwrap_or(NO_OWNER);
            let mut members: Vec<(dartforge_intern::SymbolId, FunctionElementId)> =
                ext.instance_members.iter().map(|(s, f)| (*s, *f)).collect();
            members.sort_by_key(|(_, f)| *f);
            for (key, f) in members {
                let name = self.name(key).to_string();
                if (operators_live && p.function(f).kind == FunctionKind::Operator)
                    || self.extension_reached(name.as_str(), on)
                {
                    self.mark_fn_live(f);
                } else {
                    self.extension_pending
                        .entry(name)
                        .or_default()
                        .push((on, f));
                }
            }
        }
    }

    // ------------------------------------------------------------ the loop

    fn run(&mut self) {
        loop {
            self.run_items(usize::MAX);
            if !self.poison_uncalled() {
                break;
            }
        }
    }

    fn run_items(&mut self, _limit: usize) {
        while let Some(it) = self.queue.pop_front() {
            self.items += 1;
            self.cause = match it {
                Item::Function(f) => Cause::Function(f),
                Item::Variable(v) => Cause::Variable(v),
                Item::Fields(c) => Cause::Class(c),
            };
            match it {
                Item::Function(f) => impact::of_function(self, f),
                Item::Variable(v) => impact::of_variable(self, v),
                Item::Fields(c) => impact::of_fields(self, c),
            }
        }
    }

    /// The current world without consuming the engine.
    fn snapshot(&self) -> World {
        let mut stats = self.statistics();
        stats.processed_items = self.items;
        let mut sel_cone: HashMap<String, Vec<ClassId>> = HashMap::default();
        for (n, cs) in &self.sel_cone {
            let mut v: Vec<ClassId> = cs.iter().copied().collect();
            v.sort();
            sel_cone.insert(n.clone(), v);
        }
        World {
            deferred_entries: self.deferred_entries.clone(),
            preserve_constant_conditions: self.preserve_constant_conditions,
            constant_asserts_disabled: self
                .constants
                .as_ref()
                .is_some_and(Constants::without_asserts),
            elided_const_initializers: self.elided_const_initializers.clone(),
            weak_calls: self.weak_calls.clone(),
            classes: self.classes.clone(),
            functions: self.fn_live.clone(),
            variables: self.var_live.clone(),
            tearoffs: self.tearoff.clone(),
            selectors: self.sel.clone(),
            template_selectors: self.template_sel.clone(),
            template_calls: self.template_calls.clone(),
            dartx_classes: self.dartx_classes.clone(),
            sel_cone,
            cause_fn: self.cause_fn.clone(),
            cause_class: self.cause_class.clone(),
            cause_var: self.cause_var.clone(),
            stats,
            include_sdk: self.include_sdk,
            hier: Arc::clone(&self.hier),
            instantiated: Arc::clone(&self.instantiated),
            js_names: self.js_names.clone(),
            null_params: self
                .constants
                .as_ref()
                .map(Constants::null_params)
                .unwrap_or_default(),
            proto_chain: prototype_chains(self.e.program, &self.classes),
            records_seen: self.records_seen || self.record_impl_instantiated(),
        }
    }

    fn statistics(&self) -> Statistics {
        let p = self.e.program;
        let mut stats = Statistics::default();
        for (i, c) in p.classes.iter().enumerate() {
            if p.library(c.library).is_sdk {
                continue;
            }
            stats.user_classes += 1;
            match self.classes[i] {
                ClassLevel::Instantiated => stats.instantiated_classes += 1,
                ClassLevel::Type => stats.type_classes += 1,
                ClassLevel::Dead => {}
            }
        }
        for (i, f) in p.functions.iter().enumerate() {
            if p.library(f.library).is_sdk {
                continue;
            }
            stats.user_functions += 1;
            if self.fn_live[i] {
                stats.live_functions += 1;
            }
        }
        stats.live_variables = self.var_live.iter().filter(|v| **v).count();
        stats.selectors = self.sel.len();
        stats.restricted_selectors = self.sel_cone.len();
        stats
    }

    fn finish(self) -> World {
        let p = self.e.program;
        let mut stats = Statistics::default();
        for (i, c) in p.classes.iter().enumerate() {
            if p.library(c.library).is_sdk {
                continue;
            }
            stats.user_classes += 1;
            match self.classes[i] {
                ClassLevel::Instantiated => stats.instantiated_classes += 1,
                ClassLevel::Type => stats.type_classes += 1,
                ClassLevel::Dead => {}
            }
        }
        for (i, f) in p.functions.iter().enumerate() {
            if p.library(f.library).is_sdk {
                continue;
            }
            stats.user_functions += 1;
            if self.fn_live[i] {
                stats.live_functions += 1;
            }
        }
        stats.live_variables = self.var_live.iter().filter(|v| **v).count();
        stats.selectors = self.sel.len();
        stats.restricted_selectors = self.sel_cone.len();
        stats.processed_items = self.items;
        let null_params = self
            .constants
            .as_ref()
            .map(Constants::null_params)
            .unwrap_or_default();
        let proto_chain = prototype_chains(self.e.program, &self.classes);
        let records_seen = self.records_seen || self.record_impl_instantiated();
        let mut sel_cone: HashMap<String, Vec<ClassId>> = HashMap::default();
        for (n, cs) in self.sel_cone {
            let mut v: Vec<ClassId> = cs.into_iter().collect();
            v.sort();
            sel_cone.insert(n, v);
        }
        World {
            deferred_entries: self.deferred_entries.clone(),
            preserve_constant_conditions: self.preserve_constant_conditions,
            constant_asserts_disabled: self
                .constants
                .as_ref()
                .is_some_and(Constants::without_asserts),
            elided_const_initializers: self.elided_const_initializers,
            weak_calls: self.weak_calls,
            classes: self.classes,
            functions: self.fn_live,
            variables: self.var_live,
            tearoffs: self.tearoff,
            selectors: self.sel,
            template_selectors: self.template_sel,
            template_calls: self.template_calls,
            dartx_classes: self.dartx_classes,
            sel_cone,
            cause_fn: self.cause_fn,
            cause_class: self.cause_class,
            cause_var: self.cause_var,
            stats,
            include_sdk: self.include_sdk,
            hier: self.hier,
            instantiated: self.instantiated,
            proto_chain,
            records_seen,
            js_names: self.js_names,
            null_params,
        }
    }

    // ------------------------------------------------------------ resolution by name

    /// Constructor `name` of class `c` (`""`/`new` is the unnamed one).
    pub(crate) fn constructor(&self, c: ClassId, name: &str) -> Option<FunctionElementId> {
        let n = if name == "new" { "" } else { name };
        let sym = self.e.interner.lookup(n)?;
        self.e.program.class(c).constructors.get(&sym).copied()
    }

    /// Constructor called by `super.name(..)` from `k`: climbs the synthetic
    /// mixin applications until it finds the one that declares it.
    pub(crate) fn super_constructor(&self, k: ClassId, name: &str) -> Option<FunctionElementId> {
        let p = self.e.program;
        let mut cur = p.class(k).supertype_class;
        let mut n = 0;
        while let Some(s) = cur {
            if let Some(f) = self.constructor(s, name) {
                return Some(f);
            }
            // A mixin application (synthetic or `class C = S with M`): the
            // emitter writes constructors that only forward to the superclass.
            let no_ctor = p.class(s).constructors.is_empty();
            if (p.class(s).decl.is_some() && !no_ctor) || n > 32 {
                return None;
            }
            cur = p.class(s).supertype_class;
            n += 1;
        }
        None
    }

    /// Every binding of `name` visible without a prefix in `lib`, plus the
    /// statics of the enclosing class and extension.
    pub(crate) fn use_name(&mut self, ctx: &impact::Context, name: SymbolId) {
        let p = self.e.program;
        let text = self.name(name);
        let setter = self.e.interner.lookup(&format!("{text}_="));
        if let Some(c) = ctx.class {
            let class = p.class(c);
            let mut fs: Vec<FunctionElementId> = Vec::new();
            fs.extend(class.static_members.get(&name).copied());
            if let Some(s) = setter {
                fs.extend(class.static_members.get(&s).copied());
            }
            for f in fs {
                self.use_function(f);
            }
        }
        if let Some(x) = ctx.extension {
            self.use_extension_static(x, name);
        }
        if let Some(b) = p.lookup(ctx.library, name) {
            for el in [b.getter, b.setter].into_iter().flatten() {
                self.use_element(el);
            }
        }
    }

    /// `Ext.name` / `name` inside the extension: a static member or a static
    /// field (extension fields have no accessor in the element model, only
    /// `ExtensionElement::fields`).
    pub(crate) fn use_extension_static(
        &mut self,
        x: dartforge_elements::model::ExtensionId,
        name: SymbolId,
    ) {
        let p = self.e.program;
        let ext = p.extension(x);
        let setter = self.e.interner.lookup(&format!("{}_=", self.name(name)));
        let mut fs: Vec<FunctionElementId> = Vec::new();
        fs.extend(ext.static_members.get(&name).copied());
        if let Some(s) = setter {
            fs.extend(ext.static_members.get(&s).copied());
        }
        for f in fs {
            self.use_function(f);
        }
        let vs: Vec<VariableId> = ext
            .fields
            .iter()
            .copied()
            .filter(|v| p.variable(*v).name == name)
            .collect();
        for v in vs {
            self.use_variable(v);
        }
    }

    pub(crate) fn use_element(&mut self, el: Element) {
        match el {
            Element::Class(c) => self.mark_type(c),
            Element::Extension(_) | Element::Prefix(..) => {}
            Element::Typedef(t) => {
                if let Some(td) = self.e.outline.typedefs.get(t.0 as usize) {
                    let tt = td.target_type;
                    self.visit_type(tt);
                }
            }
            Element::Function(f) => self.use_function(f),
            Element::Variable(v) => self.use_variable(v),
        }
    }

    /// AST node of a variable (its initializer), for the impact.
    pub(crate) fn variable_node(
        &self,
        v: VariableId,
    ) -> Option<(dartforge_elements::model::UnitId, Option<ast::ExprId>)> {
        let p = self.e.program;
        match p.variable(v).node {
            VariableRef::TopLevel { unit, decl, index } => {
                match &p.unit(unit).ast.decl(decl).kind {
                    ast::DeclKind::Variables(l) => {
                        Some((unit, l.variables.get(index).and_then(|x| x.initializer)))
                    }
                    _ => None,
                }
            }
            VariableRef::Field {
                unit,
                member,
                index,
            } => match &p.unit(unit).ast.member(member).kind {
                ast::MemberKind::Field(l) => {
                    Some((unit, l.variables.get(index).and_then(|x| x.initializer)))
                }
                _ => None,
            },
            VariableRef::EnumConstant { .. }
            | VariableRef::Representation { .. }
            | VariableRef::None => None,
        }
    }

    pub(crate) fn function_node(&self, f: FunctionElementId) -> FunctionRef {
        self.e.program.function(f).node
    }
}

#[cfg(test)]
mod tests {
    use super::{ClassId, Hierarchy, Instantiated};

    /// The rule as it is written, over a hierarchy with several supertypes per
    /// class, while classes become instantiated.
    #[test]
    fn a_member_reaches_the_cones_that_share_an_instantiated_subtype() {
        const N: usize = 150;
        let words = N.div_ceil(64);
        let mut h = Hierarchy {
            words,
            bits: vec![0; N * words],
            lists: vec![Vec::new(); N],
        };
        for c in 0..N {
            let mut above = vec![c];
            if c > 0 {
                for parent in [c / 2, c * 7 % c, c.saturating_sub(40)] {
                    above.extend(h.lists[parent].iter().map(|k| k.0 as usize));
                }
            }
            above.sort_unstable();
            above.dedup();
            for &k in &above {
                h.bits[c * words + k / 64] |= 1 << (k % 64);
            }
            h.lists[c] = above.into_iter().map(|k| ClassId(k as u32)).collect();
        }
        let mut instantiated = Instantiated::new(&h);
        let mut so_far: Vec<ClassId> = Vec::new();
        for step in 0..12 {
            for member in (0..N as u32).map(ClassId) {
                for cone in (0..N as u32).map(ClassId) {
                    let expected = h.is_subtype(member, cone)
                        || h.is_subtype(cone, member)
                        || (so_far.iter())
                            .any(|&s| h.is_subtype(s, member) && h.is_subtype(s, cone));
                    assert_eq!(instantiated.reaches(&h, member, cone), expected);
                }
            }
            let next = ClassId((step * 53 % N) as u32);
            so_far.push(next);
            instantiated.add(&h, next);
        }
    }
}
