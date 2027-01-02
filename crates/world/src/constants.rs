//! Boolean conditions that are constant across the whole program
//! (`docs/JS-PRODUCAO-TAMANHO.md` §3.3).
//!
//! With `assert`s disabled (the production profile's default, as in
//! `dart2js`), ngdart's `isDevMode` —
//! `bool get _assertionsEnabled { var enabled = false; assert(enabled = true); return enabled; }` —
//! is `false`, and with it `isDevToolsEnabled` (`isDevMode && _isDevToolsEnabled`)
//! and `debugThrowIfChanged`. dart2js proves this through inference
//! (`inferrer/engine.dart:850-884`) and deletes the dead branch. Here the proof
//! is syntactic and conservative: literals, `!`, `&&`/`||` (with
//! short-circuiting), `==`/`!=` between literals, top-level `const` and `final`
//! with an evaluable initializer, and top-level or static parameterless
//! *getters* whose body is an evaluable expression or a block made only of
//! local declarations with a literal, `assert` (ignored without asserts) and a
//! final `return`. Anything else is unknown, and the code stays.
//!
//! The world (the dead branch is not traversed) and the emitter (the dead
//! branch is not emitted) use the same answer, so the text verifier agrees.
//!
//! The environment constructors (`bool.fromEnvironment`, `int.fromEnvironment`,
//! `String.fromEnvironment`, `bool.hasEnvironment`) in a constant context take
//! the compilation's `-D` values, or their `defaultValue`, as `dart2js` folds
//! them; `==` and `!=` compare them with literals. Outside a constant context
//! they throw at run time on the web, and stay unknown.
//!
//! A formal parameter that the world proved always `null` (`params.rs`: every
//! call that reaches it passes `null` or omits it with a `null` default, and
//! the body never writes it) reads as the `null` literal, so `p == null` and
//! `p != null` fold too. The set of those parameters comes from the world
//! ([`Constants::set_null_params`] on the emitter's side).

use crate::WorldInput;
use dartforge_elements::model::{
    Element, FunctionElementId, FunctionKind, FunctionRef, UnitId, VariableId, VariableRef,
};
use dartforge_frontend::ast::{self, BinaryOp, ExprId, ExprKind, FunctionBody, StmtKind, UnaryOp};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::table::{Type, TypeId};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::cell::RefCell;
use std::rc::Rc;

/// A formal parameter of a declared function or constructor: its unit and the
/// offset of its name in the declaration.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct ParamKey {
    pub unit: UnitId,
    pub offset: u32,
    pub name: SymbolId,
}

/// Per unit: the parameters of every function, constructor and closure (by
/// name: the span of the declaring node and the parameter's offset) and the
/// positions where each name is written (`x = …`, `x++`, `for (x in …)`, a
/// variable pattern) or declared as a local (variable, loop variable, `catch`
/// clause, local function).
#[derive(Default)]
struct UnitParams {
    by_name: HashMap<SymbolId, Vec<(usize, usize, u32)>>,
    writes: HashMap<SymbolId, Vec<usize>>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Value {
    Bool(bool),
    Null,
    Int(i64),
    Str(Rc<str>),
}

/// What a [`Constants`] knows about the program, without its memos: it goes to
/// other threads, each of which evaluates with its own
/// ([`Constants::with_settings`]).
#[derive(Clone)]
pub struct Settings {
    no_asserts: bool,
    null_params: HashSet<ParamKey>,
    null_names: HashMap<SymbolId, u32>,
    without_records: bool,
    without_host_values: bool,
    without_legacy: bool,
    without_functions: bool,
    without_function_targets: bool,
    without_generic_functions: bool,
    dynamic_named: HashSet<ParamKey>,
    omit_implicit_checks: bool,
    named_source_names: bool,
    sdk_opaque: bool,
}

/// The evaluator, memoized per *getter* and per variable.
pub struct Constants<'a> {
    e: WorldInput<'a>,
    no_asserts: bool,
    memo_fn: RefCell<HashMap<FunctionElementId, Option<Value>>>,
    memo_var: RefCell<HashMap<VariableId, Option<Value>>>,
    /// Parameters proved always `null`.
    null_params: RefCell<HashSet<ParamKey>>,
    /// How many of [`Constants::null_params`] have each name (a cheap
    /// filter before looking the declaration up).
    null_names: RefCell<HashMap<SymbolId, u32>>,
    units: RefCell<HashMap<UnitId, Rc<UnitParams>>>,
    /// No record exists at run time ([`crate::Options::without_records`]).
    without_records: std::cell::Cell<bool>,
    /// No value that the scripts of the page choose
    /// ([`crate::Options::without_host_values`]).
    without_host_values: std::cell::Cell<bool>,
    /// [`dartforge_elements::model::Program::needs_native_dispatch`], asked once.
    native_dispatch: std::cell::OnceCell<bool>,
    /// No legacy (`T*`) type exists at run time
    /// ([`crate::Options::without_legacy`]).
    without_legacy: std::cell::Cell<bool>,
    /// No function type exists at run time
    /// ([`crate::Options::without_functions`]).
    without_functions: std::cell::Cell<bool>,
    /// No function type is the target of a subtype test
    /// ([`crate::Options::without_function_targets`]).
    without_function_targets: std::cell::Cell<bool>,
    /// No generic function type exists at run time
    /// ([`crate::Options::without_generic_functions`]).
    without_generic_functions: std::cell::Cell<bool>,
    /// The `named` parameters of the runtime's dynamic-call path, always
    /// `null` when no dynamic call passes named arguments
    /// ([`crate::Options::without_dynamic_named`]); empty otherwise.
    dynamic_named: RefCell<HashSet<ParamKey>>,
    /// The level omits implicit checks (`-O3`/`-O4`):
    /// `JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')` of the production SDK patches.
    omit_implicit_checks: std::cell::Cell<bool>,
    /// `JS_GET_FLAG('NAMED_SOURCE_NAMES')` of the production SDK patches: a
    /// printable function type cites a shortened named-parameter key.
    named_source_names: std::cell::Cell<bool>,
    /// Native boundary mode has SDK declarations but no inferred SDK bodies.
    sdk_opaque: bool,
    /// The expression being evaluated is in a constant context (the
    /// initializer of a `const`), where the environment constructors fold.
    in_const: std::cell::Cell<bool>,
}

impl<'a> Constants<'a> {
    pub fn new(e: WorldInput<'a>, no_asserts: bool) -> Constants<'a> {
        Constants {
            e,
            no_asserts,
            memo_fn: RefCell::new(HashMap::default()),
            memo_var: RefCell::new(HashMap::default()),
            null_params: RefCell::new(HashSet::default()),
            null_names: RefCell::new(HashMap::default()),
            units: RefCell::new(HashMap::default()),
            without_records: std::cell::Cell::new(false),
            without_host_values: std::cell::Cell::new(false),
            native_dispatch: std::cell::OnceCell::new(),
            without_legacy: std::cell::Cell::new(false),
            dynamic_named: RefCell::new(HashSet::default()),
            without_functions: std::cell::Cell::new(false),
            without_function_targets: std::cell::Cell::new(false),
            without_generic_functions: std::cell::Cell::new(false),
            omit_implicit_checks: std::cell::Cell::new(false),
            named_source_names: std::cell::Cell::new(false),
            sdk_opaque: false,
            in_const: std::cell::Cell::new(false),
        }
    }

    /// What this evaluator was told.
    pub fn settings(&self) -> Settings {
        Settings {
            no_asserts: self.no_asserts,
            null_params: self.null_params.borrow().clone(),
            null_names: self.null_names.borrow().clone(),
            without_records: self.without_records.get(),
            without_host_values: self.without_host_values.get(),
            without_legacy: self.without_legacy.get(),
            without_functions: self.without_functions.get(),
            without_function_targets: self.without_function_targets.get(),
            without_generic_functions: self.without_generic_functions.get(),
            dynamic_named: self.dynamic_named.borrow().clone(),
            omit_implicit_checks: self.omit_implicit_checks.get(),
            named_source_names: self.named_source_names.get(),
            sdk_opaque: self.sdk_opaque,
        }
    }

    /// An evaluator that answers like the one `s` came from.
    pub fn with_settings(e: WorldInput<'a>, s: &Settings) -> Constants<'a> {
        use std::cell::Cell;
        // Exhaustive: a setting added to the evaluator has to be copied too.
        let Settings {
            no_asserts,
            null_params,
            null_names,
            without_records,
            without_host_values,
            without_legacy,
            without_functions,
            without_function_targets,
            without_generic_functions,
            dynamic_named,
            omit_implicit_checks,
            named_source_names,
            sdk_opaque,
        } = s.clone();
        Constants {
            e,
            no_asserts,
            memo_fn: RefCell::new(HashMap::default()),
            memo_var: RefCell::new(HashMap::default()),
            null_params: RefCell::new(null_params),
            null_names: RefCell::new(null_names),
            units: RefCell::new(HashMap::default()),
            without_records: Cell::new(without_records),
            without_host_values: Cell::new(without_host_values),
            native_dispatch: std::cell::OnceCell::new(),
            without_legacy: Cell::new(without_legacy),
            without_functions: Cell::new(without_functions),
            without_function_targets: Cell::new(without_function_targets),
            without_generic_functions: Cell::new(without_generic_functions),
            dynamic_named: RefCell::new(dynamic_named),
            omit_implicit_checks: Cell::new(omit_implicit_checks),
            named_source_names: Cell::new(named_source_names),
            sdk_opaque,
            in_const: Cell::new(false),
        }
    }

    /// Keep SDK getters, initializers and backend-specific flags unknown.
    pub(crate) fn with_opaque_sdk(mut self) -> Self {
        self.sdk_opaque = true;
        self
    }

    /// The optimization level omits implicit checks (`-O3`, `-O4`): the
    /// production SDK patches' `JS_GET_FLAG('OMIT_IMPLICIT_CHECKS')` is
    /// `true`, as the emitter writes it.
    pub fn set_omit_implicit_checks(&self, b: bool) {
        self.omit_implicit_checks.set(b);
    }

    /// Some function type in the text cites a shortened named-parameter
    /// key: the production SDK patches' `JS_GET_FLAG('NAMED_SOURCE_NAMES')`
    /// is `true` (the printer translates the keys back).
    pub fn set_named_source_names(&self, b: bool) {
        self.named_source_names.set(b);
    }

    /// No record type or value exists at run time: `k == Rti.kindRecord`
    /// (`k` a local or a `dart:_rti` getter call) is `false`, and so is
    /// `x is Record` (`x` a local).
    pub fn set_without_records(&self, b: bool) {
        self.without_records.set(b);
    }

    /// No value that the scripts of the page choose, such as a `Proxy`: the
    /// production SDK patches' `JS_GET_FLAG('HOST_VALUES')` is `false`.
    pub fn set_without_host_values(&self, b: bool) {
        self.without_host_values.set(b);
    }

    /// Whether the program can have such a value, or any other from interop.
    pub(crate) fn host_values(&self) -> bool {
        self.native_dispatch() && !self.without_host_values.get()
    }

    fn native_dispatch(&self) -> bool {
        *(self.native_dispatch).get_or_init(|| self.e.program.needs_native_dispatch())
    }

    /// No legacy type exists at run time (sound null safety and no `*`
    /// recipe): `k == Rti.kindStar` is `false`, its `case`s never match, and
    /// a comparison with `LEGACY_TYPE_REF<T>()` is `false`.
    pub fn set_without_legacy(&self, b: bool) {
        self.without_legacy.set(b);
    }

    /// [`Constants::set_without_legacy`].
    pub fn without_legacy(&self) -> bool {
        self.without_legacy.get()
    }

    /// No dynamic call passes named arguments: the `named` parameter of
    /// `dcall`, `dgcall`, `dsend`, `dgsend`, `dsendRepl`, `dgsendRepl`,
    /// `callMethod` and `_checkAndCall`, `namedActuals` of
    /// `_argumentErrors`, and `namedArguments`/`namedArgs` of
    /// `InvocationImpl` and its `_namedArgsToSymbols` (`dart:_runtime`) are
    /// always `null`. Every value they receive comes from those helpers'
    /// own `named` parameters, which only a dynamic call with named
    /// arguments or `Function.apply` with a map fills.
    pub fn set_without_dynamic_named(&self, b: bool) {
        let mut set = self.dynamic_named.borrow_mut();
        set.clear();
        if b {
            set.extend(dynamic_named_params(self.e));
        }
    }

    /// No function type exists at run time: `k == Rti.kindFunction` (and
    /// the generic function kinds) is `false`, and the recipe syntax of
    /// function types (`(`, `)`, `[`, `]`, `{`, `}`, `:`, `!`, `^`) never
    /// matches a `case`. Without functions no recipe has those characters
    /// (records, the only other user of `(`, keep the gate off: their
    /// recipes are caught by the same check).
    pub fn set_without_functions(&self, b: bool) {
        self.without_functions.set(b);
    }

    /// No function type is ever the target of a subtype test: in
    /// `_isSubtype`, `tKind == Rti.kindFunctionTarget` and
    /// `tKind == Rti.kindGenericFunctionTarget` (the production SDK patch's
    /// names for the function kinds in those two tests) are `false`.
    pub fn set_without_function_targets(&self, b: bool) {
        self.without_function_targets.set(b);
    }

    /// No generic function type exists at run time: `k ==
    /// Rti.kindGenericFunction` (and `kindGenericFunctionParameter`, whose
    /// types only live inside generic function types) is `false`, the `^`
    /// recipe syntax never matches a `case`, and neither does the parser's
    /// `Rti.kindGenericFunctionHead` (the production SDK patch's name for a
    /// function type followed by type arguments).
    pub fn set_without_generic_functions(&self, b: bool) {
        self.without_generic_functions.set(b);
    }

    /// [`Constants::set_without_dynamic_named`].
    pub fn without_dynamic_named(&self) -> bool {
        !self.dynamic_named.borrow().is_empty()
    }

    /// `JS_GET_FLAG('X')` of `dart:_foreign_helper`, with the values the
    /// emitter writes (`emit_js::own_sdk::SdkMode::flag`: DDC with sound null
    /// safety). `DARTFORGE_JSPROD_SDK_FLAGS=0` leaves them unknown here.
    fn flag(&self, u: UnitId, target: ExprId, arguments: &ast::Arguments) -> Option<Value> {
        if self.sdk_opaque {
            return None;
        }
        let p = self.e.program;
        let callee = match self.resolved(u, target)? {
            Resolved::Element(Element::Function(f)) => *f,
            _ => return None,
        };
        let func = p.function(callee);
        if p.library(func.library).uri != "dart:_foreign_helper"
            || self.e.interner.resolve(func.name) != "JS_GET_FLAG"
            || arguments.args.len() != 1
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_SDK_FLAGS")
                .is_some_and(|v| v == "0")
        {
            return None;
        }
        let ExprKind::String(lit) = &p.unit(u).ast.expr(arguments.args[0].value).kind else {
            return None;
        };
        let name = lit.constant_value()?.to_string_lossy();
        match name.as_str() {
            // Keep exactly the same declaration-dependent flag as the emitter.
            "VARIANCE" => Some(Value::Bool(
                self.e.outline.has_declared_class_variance(self.e.table)
                    || dartforge_elements::env_switch!("DARTFORGE_JSPROD_VARIANCE")
                        .is_some_and(|v| v == "1"),
            )),
            "DEV_COMPILER" | "SOUND_NULL_SAFETY" => Some(Value::Bool(true)),
            "OMIT_IMPLICIT_CHECKS" => Some(Value::Bool(self.omit_implicit_checks.get())),
            "NAMED_SOURCE_NAMES" => Some(Value::Bool(self.named_source_names.get())),
            "WEB_PEERS" => Some(Value::Bool(self.native_dispatch())),
            "JAVASCRIPT_FUNCTIONS" => Some(Value::Bool(p.has_javascript_functions())),
            "EXTERNAL_TO_STRING" => {
                Some(Value::Bool(p.declares_external_to_string(self.e.interner)))
            }
            "HOST_VALUES" => Some(Value::Bool(self.host_values())),
            "MINIFIED" | "LEGACY" | "EXTRA_NULL_SAFETY_CHECKS" | "PRINT_LEGACY_STARS" => {
                Some(Value::Bool(false))
            }
            _ => None,
        }
    }

    /// A `case` that can never match: its pattern is a constant that no
    /// value at run time equals (the record kind and recipe characters
    /// without records). `DARTFORGE_JSPROD_DEAD_CASES=0` keeps every case.
    pub fn dead_case(&self, u: UnitId, pattern: ast::PatternId) -> bool {
        if dartforge_elements::env_switch!("DARTFORGE_JSPROD_DEAD_CASES").is_some_and(|v| v == "0")
        {
            return false;
        }
        match &self.e.program.unit(u).ast.pattern(pattern).kind {
            ast::PatternKind::Constant(x) => self.gated_constant(u, *x),
            _ => false,
        }
    }

    /// A constant no value at run time equals: `Rti.kindRecord`,
    /// `Recipe.startRecord` or `_Parser.gotoRecord` without records,
    /// `Rti.kindStar` or `Recipe.wrapStar` without legacy types.
    fn gated_constant(&self, u: UnitId, x: ExprId) -> bool {
        let p = self.e.program;
        let v = match self.resolved(u, x) {
            Some(Resolved::Element(Element::Variable(v))) => v,
            Some(Resolved::Member {
                member: dartforge_types::resolved::MemberRef::Variable(v),
                ..
            }) => v,
            _ => return false,
        };
        let var = p.variable(*v);
        let Some(c) = var.class else {
            return false;
        };
        let lib = p.library(var.library).uri.as_str();
        let class = self.e.interner.resolve(p.class(c).name);
        let name = self.e.interner.resolve(var.name);
        let record = matches!(
            (lib, class, name),
            ("dart:_rti", "Rti", "kindRecord")
                | ("dart:_rti", "_Parser", "gotoRecord")
                | ("dart:_recipe_syntax", "Recipe", "startRecord")
        );
        let legacy = matches!(
            (lib, class, name),
            ("dart:_rti", "Rti", "kindStar") | ("dart:_recipe_syntax", "Recipe", "wrapStar")
        );
        let function = matches!(
            (lib, class, name),
            (
                "dart:_rti",
                "Rti",
                "kindFunction" | "kindGenericFunction" | "kindGenericFunctionParameter"
            ) | ("dart:_rti", "_Parser", "gotoFunction")
                | (
                    "dart:_recipe_syntax",
                    "Recipe",
                    "startFunctionArguments"
                        | "endFunctionArguments"
                        | "startOptionalGroup"
                        | "endOptionalGroup"
                        | "startNamedGroup"
                        | "endNamedGroup"
                        | "nameSeparator"
                        | "requiredNameSeparator"
                        | "genericFunctionTypeParameterIndex"
                )
        );
        let function_target = matches!(
            (lib, class, name),
            (
                "dart:_rti",
                "Rti",
                "kindFunctionTarget" | "kindGenericFunctionTarget"
            )
        );
        let generic = matches!(
            (lib, class, name),
            (
                "dart:_rti",
                "Rti",
                "kindGenericFunction"
                    | "kindGenericFunctionParameter"
                    | "kindGenericFunctionTarget"
                    | "kindGenericFunctionHead"
            ) | (
                "dart:_recipe_syntax",
                "Recipe",
                "genericFunctionTypeParameterIndex"
            )
        );
        (record && self.without_records.get())
            || (legacy && self.without_legacy.get())
            || (function && self.without_functions.get())
            || (function_target
                && (self.without_functions.get() || self.without_function_targets.get()))
            || (generic && self.without_generic_functions.get())
    }

    /// `isGenericFunctionType(x)` of `dart:_rti` (`x` pure) without generic
    /// function types: the kind it compares with is never
    /// `Rti.kindGenericFunction` (the runtime's dynamic-call paths ask it).
    fn generic_function_test(&self, u: UnitId, target: ExprId, arguments: &ast::Arguments) -> bool {
        if !self.without_generic_functions.get()
            || arguments.args.len() != 1
            || arguments.args[0].name.is_some()
            || !arguments.type_args.is_empty()
        {
            return false;
        }
        let p = self.e.program;
        let f = match self.resolved(u, target) {
            Some(Resolved::Element(Element::Function(f))) => *f,
            Some(Resolved::Member {
                member: dartforge_types::resolved::MemberRef::Function(f),
                ..
            }) => *f,
            _ => return false,
        };
        let func = p.function(f);
        p.library(func.library).uri == "dart:_rti"
            && func.class.is_none()
            && self.e.interner.resolve(func.name) == "isGenericFunctionType"
            && self.pure_rti_read(u, arguments.args[0].value, 0)
    }

    /// `_Utils.isIdentical(x, LEGACY_TYPE_REF<T>())` (either order, `x` pure).
    fn legacy_identity(&self, u: UnitId, target: ExprId, arguments: &ast::Arguments) -> bool {
        let p = self.e.program;
        if !self.without_legacy.get() || arguments.args.len() != 2 {
            return false;
        }
        let is = |x: ExprId, lib: &str, name: &str| {
            let f = match self.resolved(u, x) {
                Some(Resolved::Element(Element::Function(f))) => *f,
                Some(Resolved::Member {
                    member: dartforge_types::resolved::MemberRef::Function(f),
                    ..
                }) => *f,
                _ => return false,
            };
            let func = p.function(f);
            p.library(func.library).uri == lib && self.e.interner.resolve(func.name) == name
        };
        if !is(target, "dart:_rti", "isIdentical") {
            return false;
        }
        let legacy_ref = |x: ExprId| {
            let mut x = x;
            if let ExprKind::TypeArguments { target, .. } = &p.unit(u).ast.expr(x).kind {
                x = *target;
            }
            match &p.unit(u).ast.expr(x).kind {
                ExprKind::Call { target, .. } => {
                    let mut t = *target;
                    if let ExprKind::TypeArguments { target, .. } = &p.unit(u).ast.expr(t).kind {
                        t = *target;
                    }
                    is(t, "dart:_foreign_helper", "LEGACY_TYPE_REF")
                }
                _ => false,
            }
        };
        let (a, b) = (arguments.args[0].value, arguments.args[1].value);
        (legacy_ref(b) && self.pure_rti_read(u, a, 0))
            || (legacy_ref(a) && self.pure_rti_read(u, b, 0))
    }

    /// An expression whose evaluation has no effect: a local, a parameter,
    /// or a call of a `_get…` function of `dart:_rti` (the field accessors)
    /// with such arguments.
    fn pure_rti_read(&self, u: UnitId, x: ExprId, depth: u32) -> bool {
        if depth > 6 {
            return false;
        }
        let p = self.e.program;
        match &p.unit(u).ast.expr(x).kind {
            ExprKind::Parenthesized(i) => self.pure_rti_read(u, *i, depth + 1),
            ExprKind::Identifier(_) => matches!(
                self.resolved(u, x),
                Some(Resolved::Local(_) | Resolved::Parameter { .. })
            ),
            ExprKind::Call { target, arguments } => {
                let callee = match self.resolved(u, x).or_else(|| self.resolved(u, *target)) {
                    Some(Resolved::Element(Element::Function(f))) => *f,
                    _ => return false,
                };
                let func = p.function(callee);
                p.library(func.library).uri == "dart:_rti"
                    && (func.static_ || func.class.is_none())
                    && self.e.interner.resolve(func.name).starts_with("_get")
                    && arguments.type_args.is_empty()
                    && arguments
                        .args
                        .iter()
                        .all(|a| a.name.is_none() && self.pure_rti_read(u, a.value, depth + 1))
            }
            _ => false,
        }
    }

    /// `x is Record` with `Record` of `dart:core`, `x` a local.
    fn is_record_test(&self, u: UnitId, value: ExprId, ty: ast::TypeId) -> bool {
        let p = self.e.program;
        let unit = p.unit(u);
        let ast::TypeKind::Named { name, args } = &unit.ast.ty(ty).kind else {
            return false;
        };
        if name.len() != 1 || !args.is_empty() || unit.ast.ty(ty).nullable {
            return false;
        }
        let is_record = matches!(
            p.lookup(unit.library, name[0].sym).and_then(|b| b.getter),
            Some(Element::Class(c)) if Some(p.class(c).library) == p.core
                && self.e.interner.resolve(p.class(c).name) == "Record"
        );
        is_record && self.pure_rti_read(u, value, 0)
    }

    /// Replaces the parameters proved always `null` (the emitter's side: the
    /// set of the finished world, [`crate::World::null_params`]).
    pub fn set_null_params(&self, keys: &[ParamKey]) {
        let mut set = self.null_params.borrow_mut();
        let mut names = self.null_names.borrow_mut();
        set.clear();
        names.clear();
        for k in keys {
            if set.insert(*k) {
                *names.entry(k.name).or_insert(0) += 1;
            }
        }
    }

    /// The parameters proved always `null`, sorted.
    pub fn null_params(&self) -> Vec<ParamKey> {
        let mut v: Vec<ParamKey> = self.null_params.borrow().iter().copied().collect();
        v.sort();
        v
    }

    pub(crate) fn add_null_param(&self, k: ParamKey) {
        if self.null_params.borrow_mut().insert(k) {
            *self.null_names.borrow_mut().entry(k.name).or_insert(0) += 1;
        }
    }

    /// Removes `k`; whether it was there.
    pub(crate) fn remove_null_param(&self, k: ParamKey) -> bool {
        if !self.null_params.borrow_mut().remove(&k) {
            return false;
        }
        let mut names = self.null_names.borrow_mut();
        if let Some(n) = names.get_mut(&k.name) {
            *n -= 1;
            if *n == 0 {
                names.remove(&k.name);
            }
        }
        true
    }

    /// Whether `x` (in unit `u`) is proved to be `null`: the literal, a
    /// constant whose value is `null` or a parameter proved always `null`.
    pub fn is_null(&self, u: UnitId, x: ExprId) -> bool {
        self.expr(u, x, &HashMap::default(), 0) == Some(Value::Null)
    }

    /// Whether some write or local declaration of the name `name` lies
    /// inside `start..end` of unit `u`: a parameter written in its body is not
    /// a constant, and a local of the same name would make a read of that
    /// name ambiguous (a read resolves as a local either way). A write to a
    /// shadowing local counts too, which is only conservative.
    pub(crate) fn written_in(&self, u: UnitId, start: usize, end: usize, name: SymbolId) -> bool {
        let up = self.unit_params(u);
        up.writes
            .get(&name)
            .is_some_and(|ws| ws.iter().any(|w| *w >= start && *w < end))
    }

    /// The value of a read of parameter `name` at `x`: `null` when the
    /// innermost function that contains `x` and declares `name` has it in
    /// [`Constants::null_params`].
    fn parameter(&self, u: UnitId, x: ExprId, name: SymbolId) -> Option<Value> {
        let gated = self
            .dynamic_named
            .borrow()
            .iter()
            .any(|k| k.name == name && k.unit == u);
        if !gated && !self.null_names.borrow().contains_key(&name) {
            return None;
        }
        let up = self.unit_params(u);
        let at = self.e.program.unit(u).ast.expr(x).span;
        let mut best: Option<(usize, u32)> = None;
        for (start, end, offset) in up.by_name.get(&name)?.iter() {
            if *start <= at.start && at.end <= *end {
                let size = end - start;
                if best.is_none_or(|(s, _)| size < s) {
                    best = Some((size, *offset));
                }
            }
        }
        let (_, offset) = best?;
        let key = ParamKey {
            unit: u,
            offset,
            name,
        };
        (self.null_params.borrow().contains(&key) || self.dynamic_named.borrow().contains(&key))
            .then_some(Value::Null)
    }

    fn unit_params(&self, u: UnitId) -> Rc<UnitParams> {
        if let Some(up) = self.units.borrow().get(&u) {
            return Rc::clone(up);
        }
        let up = Rc::new(unit_params(&self.e.program.unit(u).ast));
        self.units.borrow_mut().insert(u, Rc::clone(&up));
        up
    }

    pub(crate) fn program(&self) -> &'a dartforge_elements::model::Program {
        self.e.program
    }

    /// `assert`s are disabled (the emitter does not write them).
    pub fn without_asserts(&self) -> bool {
        self.no_asserts
    }

    /// The constant boolean value of `x` (in unit `u`), if proved.
    pub fn bool_of(&self, u: UnitId, x: ExprId) -> Option<bool> {
        match self.expr(u, x, &HashMap::default(), 0)? {
            Value::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// The constant value of the condition `x` in the forms the world and
    /// the emitter fold (`impact::constant_condition`,
    /// `emit_js::expr::Emitter::constant`), including literal booleans.
    pub fn folded_condition(&self, u: UnitId, x: ExprId) -> Option<bool> {
        match &self.e.program.unit(u).ast.expr(x).kind {
            ExprKind::Bool(_)
            | ExprKind::Identifier(_)
            | ExprKind::Property { .. }
            | ExprKind::Unary { .. }
            | ExprKind::Binary { .. }
            | ExprKind::Is { .. }
            | ExprKind::Call { .. }
            | ExprKind::Parenthesized(_) => self.bool_of(u, x),
            _ => None,
        }
    }

    /// Whether statement `s` always leaves the function (`return`, `throw`,
    /// `rethrow`, a block with such a statement, an `if` whose folded
    /// condition picks a branch that leaves): what follows it in a block is
    /// dead. The emitter mirrors this rule (`emit_js::body`,
    /// `Emitter::always_exits`).
    pub fn always_exits(&self, u: UnitId, s: ast::StmtId) -> bool {
        let ast = &self.e.program.unit(u).ast;
        match &ast.stmt(s).kind {
            StmtKind::Return(_) => true,
            StmtKind::Expression(x) => {
                matches!(ast.expr(*x).kind, ExprKind::Throw(_) | ExprKind::Rethrow)
            }
            StmtKind::Block(ss) => ss.iter().any(|t| self.always_exits(u, *t)),
            StmtKind::If {
                condition,
                case_pattern: None,
                guard: None,
                then,
                else_,
            } => match self.folded_condition(u, *condition) {
                Some(true) => self.always_exits(u, *then),
                Some(false) => else_.is_some_and(|e| self.always_exits(u, e)),
                None => false,
            },
            _ => false,
        }
    }

    fn resolved(&self, u: UnitId, x: ExprId) -> Option<&'a Resolved> {
        self.e.bodies.units.get(u.0 as usize)?.get_resolved(x)
    }

    fn expr(
        &self,
        u: UnitId,
        x: ExprId,
        locals: &HashMap<SymbolId, Value>,
        depth: u32,
    ) -> Option<Value> {
        if depth > 24 {
            return None;
        }
        let ast = &self.e.program.unit(u).ast;
        match &ast.expr(x).kind {
            ExprKind::Bool(b) => Some(Value::Bool(*b)),
            ExprKind::Null => Some(Value::Null),
            ExprKind::Parenthesized(i) => self.expr(u, *i, locals, depth + 1),
            ExprKind::Unary {
                op: UnaryOp::Not,
                operand,
            } => match self.expr(u, *operand, locals, depth + 1)? {
                Value::Bool(b) => Some(Value::Bool(!b)),
                _ => None,
            },
            ExprKind::Binary {
                op: BinaryOp::And,
                left,
                right,
            } => match self.expr(u, *left, locals, depth + 1)? {
                Value::Bool(false) => Some(Value::Bool(false)),
                Value::Bool(true) => match self.expr(u, *right, locals, depth + 1)? {
                    Value::Bool(b) => Some(Value::Bool(b)),
                    _ => None,
                },
                _ => None,
            },
            ExprKind::Binary {
                op: BinaryOp::Or,
                left,
                right,
            } => match self.expr(u, *left, locals, depth + 1)? {
                Value::Bool(true) => Some(Value::Bool(true)),
                Value::Bool(false) => match self.expr(u, *right, locals, depth + 1)? {
                    Value::Bool(b) => Some(Value::Bool(b)),
                    _ => None,
                },
                _ => None,
            },
            ExprKind::Binary {
                op: op @ (BinaryOp::Eq | BinaryOp::NotEq),
                left,
                right,
            } if (self.gated_constant(u, *left) && self.pure_rti_read(u, *right, 0))
                || (self.gated_constant(u, *right) && self.pure_rti_read(u, *left, 0)) =>
            {
                Some(Value::Bool(*op == BinaryOp::NotEq))
            }
            ExprKind::Is { value, ty, negated }
                if self.without_records.get() && self.is_record_test(u, *value, *ty) =>
            {
                Some(Value::Bool(*negated))
            }
            ExprKind::Binary {
                op: op @ (BinaryOp::Eq | BinaryOp::NotEq),
                left,
                right,
            } => {
                let a = self.expr(u, *left, locals, depth + 1)?;
                let b = self.expr(u, *right, locals, depth + 1)?;
                Some(Value::Bool((a == b) == (*op == BinaryOp::Eq)))
            }
            ExprKind::Call { target, arguments }
                if self.generic_function_test(u, *target, arguments) =>
            {
                Some(Value::Bool(false))
            }
            ExprKind::Call { target, arguments } if self.legacy_identity(u, *target, arguments) => {
                Some(Value::Bool(false))
            }
            ExprKind::Call { target, arguments } => self
                .environment(u, x, Some(*target), arguments, depth)
                .or_else(|| self.flag(u, *target, arguments)),
            ExprKind::InstanceCreation {
                keyword, arguments, ..
            } => {
                let outer = self.in_const.get();
                self.in_const
                    .set(outer || *keyword == Some(ast::CreationKeyword::Const));
                let v = self.environment(u, x, None, arguments, depth);
                self.in_const.set(outer);
                v
            }
            ExprKind::Int(span) => {
                let text = self.e.program.unit(u).source.get(span.start..span.end)?;
                let digits = text.replace('_', "");
                match digits
                    .strip_prefix("0x")
                    .or_else(|| digits.strip_prefix("0X"))
                {
                    Some(hex) => i64::from_str_radix(hex, 16).ok(),
                    None => digits.parse().ok(),
                }
                .map(Value::Int)
            }
            ExprKind::String(lit) => Some(Value::Str(Rc::from(lit.constant_value()?.as_str()?))),
            ExprKind::Identifier(n) => match self.resolved(u, x)? {
                // A parameter read resolves as a local (or, in some
                // scopes, as a parameter).
                Resolved::Local(_) => match locals.get(&n.sym) {
                    Some(v) => Some(v.clone()),
                    None => self.parameter(u, x, n.sym),
                },
                Resolved::Parameter { name, .. } => self.parameter(u, x, *name),
                Resolved::Element(el) => self.element(*el, depth),
                Resolved::Member { member, .. } => self.member(member, depth),
                _ => None,
            },
            ExprKind::Property { target, .. }
                if (self.e.bodies).through_deferred_prefix(self.e.program, u, *target) =>
            {
                None
            }
            ExprKind::Property { .. } => match self.resolved(u, x)? {
                Resolved::Element(el) => self.element(*el, depth),
                Resolved::Member { member, .. } => self.member(member, depth),
                _ => None,
            },
            _ => None,
        }
    }

    /// `bool.fromEnvironment(name, defaultValue: d)` and its siblings in a
    /// constant context ([`Constants::in_const`]): the `-D` value of `name`, the
    /// default otherwise (`false`, `0`, `""` without one), as `dart2js` and the
    /// emitter (`environment_constant`) take them. `target` is the callee of an
    /// implicit creation (`bool.fromEnvironment(…)` without `new`).
    fn environment(
        &self,
        u: UnitId,
        x: ExprId,
        target: Option<ExprId>,
        arguments: &ast::Arguments,
        depth: u32,
    ) -> Option<Value> {
        if !self.in_const.get() {
            return None;
        }
        let f =
            [Some(x), target]
                .into_iter()
                .flatten()
                .find_map(|e| match self.resolved(u, e)? {
                    Resolved::Constructor(f) | Resolved::Element(Element::Function(f)) => Some(*f),
                    _ => None,
                })?;
        let p = self.e.program;
        let func = p.function(f);
        if p.library(func.library).uri != "dart:core" {
            return None;
        }
        let class = self.e.interner.resolve(p.class(func.class?).name);
        let constructor = self.e.interner.resolve(func.name);
        let mut positional = arguments.args.iter().filter(|a| a.name.is_none());
        let Value::Str(name) =
            self.expr(u, positional.next()?.value, &HashMap::default(), depth + 1)?
        else {
            return None;
        };
        let environment = p.compilation_environment.as_deref()?;
        if constructor == "hasEnvironment" {
            return (class == "bool").then(|| Value::Bool(environment.get(&name).is_some()));
        }
        if constructor != "fromEnvironment" {
            return None;
        }
        let declared = match class {
            "bool" => environment.boolean(&name).map(Value::Bool),
            "int" => match environment.integer(&name) {
                Some(n) => Some(Value::Int(n.exact_integer()?)),
                None => None,
            },
            "String" => environment.get(&name).map(|s| Value::Str(Rc::from(s))),
            _ => return None,
        };
        if declared.is_some() {
            return declared;
        }
        let default = arguments.args.iter().find(|a| {
            a.name
                .as_ref()
                .is_some_and(|n| self.e.interner.resolve(n.sym) == "defaultValue")
        });
        match default {
            Some(d) => self.expr(u, d.value, &HashMap::default(), depth + 1),
            None => Some(match class {
                "bool" => Value::Bool(false),
                "int" => Value::Int(0),
                _ => Value::Str(Rc::from("")),
            }),
        }
    }

    /// A static field or getter (`Class.name`, or `name` inside the class): an
    /// instance one stays unknown ([`Constants::variable`], [`Constants::getter`]).
    fn member(&self, member: &MemberRef, depth: u32) -> Option<Value> {
        match member {
            MemberRef::Variable(v) => self.variable(*v, depth),
            MemberRef::Function(f) => self.getter(*f, depth),
        }
    }

    fn element(&self, el: Element, depth: u32) -> Option<Value> {
        match el {
            Element::Function(f) => self.getter(f, depth),
            Element::Variable(v) => self.variable(v, depth),
            _ => None,
        }
    }

    fn variable(&self, v: VariableId, depth: u32) -> Option<Value> {
        if let Some(r) = self.memo_var.borrow().get(&v) {
            return r.clone();
        }
        self.memo_var.borrow_mut().insert(v, None);
        let p = self.e.program;
        let var = p.variable(v);
        let r = (|| {
            if self.sdk_opaque && p.library(var.library).is_sdk {
                return None;
            }
            if var.external || var.extension.is_some() {
                return None;
            }
            let (u, list) = match var.node {
                VariableRef::TopLevel { unit, decl, index } => {
                    match &p.unit(unit).ast.decl(decl).kind {
                        ast::DeclKind::Variables(l) => (unit, (l, index)),
                        _ => return None,
                    }
                }
                VariableRef::Field {
                    unit,
                    member,
                    index,
                } => match &p.unit(unit).ast.member(member).kind {
                    ast::MemberKind::Field(l) => (unit, (l, index)),
                    _ => return None,
                },
                _ => return None,
            };
            let (l, index) = list;
            // `const`, or a non-`late` top-level/static `final`: never rewritten.
            if !(l.const_ || (l.final_ && !l.late)) || (var.class.is_some() && !var.static_) {
                return None;
            }
            let init = l.variables.get(index)?.initializer?;
            let outer = self.in_const.replace(l.const_);
            let value = self.expr(u, init, &HashMap::default(), depth + 1);
            self.in_const.set(outer);
            let declared = self.e.outline.variables.get(v.0 as usize);
            value.filter(|x| {
                l.ty.is_none() || self.converts(u, init, x, declared.and_then(|d| d.declared_type))
            })
        })();
        self.memo_var.borrow_mut().insert(v, r.clone());
        r
    }

    fn getter(&self, f: FunctionElementId, depth: u32) -> Option<Value> {
        if let Some(r) = self.memo_fn.borrow().get(&f) {
            return r.clone();
        }
        // Recursion: unknown until it finishes.
        self.memo_fn.borrow_mut().insert(f, None);
        let p = self.e.program;
        let func = p.function(f);
        let r = (|| {
            if self.sdk_opaque && p.library(func.library).is_sdk {
                return None;
            }
            if let Some(v) = func.variable
                && func.kind == FunctionKind::ImplicitAccessor
            {
                return self.variable(v, depth);
            }
            if func.kind != FunctionKind::Getter
                || func.external
                || (func.class.is_some() && !func.static_)
                || func.extension.is_some()
            {
                return None;
            }
            let FunctionRef::Function { unit, function } = func.node else {
                return None;
            };
            let ast = &p.unit(unit).ast;
            let fun = ast.function(function);
            if fun.modifier != ast::AsyncModifier::None {
                return None;
            }
            let returned = fun
                .return_type
                .and(self.e.outline.functions.get(f.0 as usize))
                .map(|d| d.return_type);
            match fun.body {
                FunctionBody::Expression(x) => self
                    .expr(unit, x, &HashMap::default(), depth + 1)
                    .filter(|v| returned.is_none() || self.converts(unit, x, v, returned)),
                FunctionBody::Block(b) => self.block(unit, b, returned, depth),
                _ => None,
            }
        })();
        self.memo_fn.borrow_mut().insert(f, r.clone());
        r
    }

    /// `{ var a = lit; …; assert(…); return e; }` — the `assert` disappears
    /// only with asserts disabled; with them enabled, any `assert` makes the
    /// body unknown (it may write to a local). So does a value that its
    /// declared type refuses: the body throws. `returned` is the written
    /// return type.
    fn block(
        &self,
        u: UnitId,
        b: ast::StmtId,
        returned: Option<TypeId>,
        depth: u32,
    ) -> Option<Value> {
        let ast = &self.e.program.unit(u).ast;
        let StmtKind::Block(ss) = &ast.stmt(b).kind else {
            return None;
        };
        let mut locals: HashMap<SymbolId, Value> = HashMap::default();
        for (i, s) in ss.iter().enumerate() {
            match &ast.stmt(*s).kind {
                StmtKind::Variables(l) if !l.late => {
                    for v in l.variables.iter() {
                        let x = v.initializer?;
                        let val = self.expr(u, x, &locals, depth + 1)?;
                        if let Some(t) = l.ty
                            && !self.converts(u, x, &val, self.annotation(u, t))
                        {
                            return None;
                        }
                        locals.insert(v.name.sym, val);
                    }
                }
                StmtKind::Assert { .. } if self.no_asserts => {}
                StmtKind::Return(Some(x)) if i + 1 == ss.len() => {
                    return self
                        .expr(u, *x, &locals, depth + 1)
                        .filter(|v| returned.is_none() || self.converts(u, *x, v, returned));
                }
                _ => return None,
            }
        }
        None
    }

    fn annotation(&self, u: UnitId, t: ast::TypeId) -> Option<TypeId> {
        let body = self.e.bodies.units.get(u.0 as usize);
        body.and_then(|b| b.annotation_types.get(&t))
            .or_else(|| self.e.outline.written_types.get(&(u, t)))
            .copied()
    }

    /// Whether `v`, the value of `x`, becomes a value of the declared type
    /// `t` without an error. Only a `dynamic` expression is converted at run
    /// time, and with the checks omitted (`-O3`, `-O4`) no value is refused,
    /// as in dart2js. `false` also when it is not known.
    fn converts(&self, u: UnitId, x: ExprId, v: &Value, t: Option<TypeId>) -> bool {
        let static_type = (self.e.bodies.units.get(u.0 as usize)).and_then(|b| b.get_type(x));
        let is_dynamic = static_type.is_none_or(|s| matches!(self.e.table.get(s), Type::Dynamic));
        if !is_dynamic || self.omit_implicit_checks.get() {
            return true;
        }
        let Some(t) = t else { return false };
        match self.e.table.get(t) {
            Type::Dynamic | Type::Void => true,
            Type::Null => *v == Value::Null,
            Type::Interface {
                class, nullable, ..
            } => {
                let p = self.e.program;
                let class = p.class(*class);
                let name = self.e.interner.resolve(class.name);
                match v {
                    Value::Null => *nullable,
                    _ if Some(class.library) != p.core => false,
                    Value::Bool(_) => matches!(name, "bool" | "Object"),
                    Value::Int(_) => matches!(name, "int" | "num" | "Object"),
                    Value::Str(_) => matches!(name, "String" | "Object"),
                }
            }
            _ => false,
        }
    }
}

/// Records the identifier that `x` (through parentheses) writes.
fn write_target(a: &ast::Ast, x: ExprId, out: &mut Vec<(SymbolId, usize)>) {
    let mut cur = x;
    while let ExprKind::Parenthesized(i) = &a.expr(cur).kind {
        cur = *i;
    }
    if let ExprKind::Identifier(n) = &a.expr(cur).kind {
        out.push((n.sym, a.expr(cur).span.start));
    }
}

/// The parameter declarations and the writes of a unit ([`UnitParams`]).
/// The parameter keys of [`Constants::set_without_dynamic_named`]: the
/// declared parameter `param` of each named function of `dart:_runtime`
/// (`Class.member` for a static or constructor; `Class.` is the unnamed
/// constructor).
fn dynamic_named_params(e: WorldInput<'_>) -> Vec<ParamKey> {
    const PARAMS: &[(&str, &str)] = &[
        ("dcall", "named"),
        ("dgcall", "named"),
        ("dsend", "named"),
        ("dgsend", "named"),
        ("dsendRepl", "named"),
        ("dgsendRepl", "named"),
        ("callMethod", "named"),
        ("_checkAndCall", "named"),
        ("_argumentErrors", "namedActuals"),
        ("InvocationImpl.", "namedArguments"),
        ("InvocationImpl._namedArgsToSymbols", "namedArgs"),
    ];
    let p = e.program;
    let Some(rt) = p.libraries.iter().position(|l| l.uri == "dart:_runtime") else {
        return Vec::new();
    };
    let lib = p.library(dartforge_elements::model::LibraryId(rt as u32));
    let mut out = Vec::new();
    for (function, param) in PARAMS {
        let fid = match function.split_once('.') {
            None => e
                .interner
                .lookup(function)
                .and_then(|s| lib.declared.get(&s))
                .and_then(|b| b.getter)
                .and_then(|el| match el {
                    Element::Function(f) => Some(f),
                    _ => None,
                }),
            Some((class, member)) => e
                .interner
                .lookup(class)
                .and_then(|s| lib.declared.get(&s))
                .and_then(|b| b.getter)
                .and_then(|el| match el {
                    Element::Class(c) => Some(c),
                    _ => None,
                })
                .and_then(|c| {
                    let k = p.class(c);
                    let sym = e.interner.lookup(member)?;
                    k.static_members
                        .get(&sym)
                        .or_else(|| k.constructors.get(&sym))
                        .copied()
                }),
        };
        let Some(fid) = fid else { continue };
        let func = p.function(fid);
        let node = func.patched_by.map_or(func.node, |q| p.function(q).node);
        let (unit, list): (UnitId, &[ast::Parameter]) = match node {
            dartforge_elements::model::FunctionRef::Function { unit, function } => {
                match p.unit(unit).ast.function(function).parameters.as_deref() {
                    Some(ps) => (unit, ps),
                    None => continue,
                }
            }
            dartforge_elements::model::FunctionRef::Constructor { unit, member } => {
                match &p.unit(unit).ast.member(member).kind {
                    ast::MemberKind::Constructor(k) => (unit, &k.parameters[..]),
                    _ => continue,
                }
            }
            dartforge_elements::model::FunctionRef::None => continue,
        };
        for prm in list {
            if let Some(n) = prm.name
                && e.interner.resolve(n.sym) == *param
            {
                out.push(ParamKey {
                    unit,
                    offset: n.span.start as u32,
                    name: n.sym,
                });
            }
        }
    }
    out
}

fn unit_params(a: &ast::Ast) -> UnitParams {
    let mut up = UnitParams::default();
    let mut declare = |start: usize, end: usize, ps: &[ast::Parameter]| {
        for p in ps {
            if let Some(n) = p.name {
                up.by_name
                    .entry(n.sym)
                    .or_default()
                    .push((start, end, n.span.start as u32));
            }
        }
    };
    for f in a.functions.iter() {
        if let Some(ps) = f.parameters.as_deref() {
            declare(f.span.start, f.span.end, ps);
        }
    }
    for m in a.members.iter() {
        if let ast::MemberKind::Constructor(k) = &m.kind {
            declare(m.span.start, m.span.end, &k.parameters);
        }
    }
    let mut writes: Vec<(SymbolId, usize)> = Vec::new();
    fn elements(a: &ast::Ast, els: &[ast::CollectionElement], out: &mut Vec<(SymbolId, usize)>) {
        for el in els {
            match el {
                ast::CollectionElement::ForIn {
                    target: ast::ForInTarget::Expression(x),
                    body,
                    ..
                } => {
                    write_target(a, *x, out);
                    elements(a, std::slice::from_ref(&**body), out);
                }
                ast::CollectionElement::ForIn {
                    target: ast::ForInTarget::Declared { name, .. },
                    body,
                    ..
                } => {
                    out.push((name.sym, name.span.start));
                    elements(a, std::slice::from_ref(&**body), out);
                }
                ast::CollectionElement::For {
                    init: Some(ast::ForInit::Variables(l)),
                    body,
                    ..
                } => {
                    for v in l.variables.iter() {
                        out.push((v.name.sym, v.name.span.start));
                    }
                    elements(a, std::slice::from_ref(&**body), out);
                }
                ast::CollectionElement::ForIn { body, .. }
                | ast::CollectionElement::For { body, .. } => {
                    elements(a, std::slice::from_ref(&**body), out)
                }
                ast::CollectionElement::If { then, else_, .. } => {
                    elements(a, std::slice::from_ref(&**then), out);
                    if let Some(e) = else_ {
                        elements(a, std::slice::from_ref(&**e), out);
                    }
                }
                _ => {}
            }
        }
    }
    for x in a.exprs.iter() {
        match &x.kind {
            ExprKind::Assign { target: t, .. } => write_target(a, *t, &mut writes),
            ExprKind::Unary {
                op:
                    UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec,
                operand,
            } => write_target(a, *operand, &mut writes),
            ExprKind::List { elements: els, .. } | ExprKind::SetOrMap { elements: els, .. } => {
                elements(a, els, &mut writes)
            }
            _ => {}
        }
    }
    let variables = |l: &ast::VariableList, out: &mut Vec<(SymbolId, usize)>| {
        for v in l.variables.iter() {
            out.push((v.name.sym, v.name.span.start));
        }
    };
    for s in a.stmts.iter() {
        match &s.kind {
            StmtKind::ForIn {
                target: ast::ForInTarget::Expression(x),
                ..
            } => write_target(a, *x, &mut writes),
            StmtKind::ForIn {
                target: ast::ForInTarget::Declared { name, .. },
                ..
            } => writes.push((name.sym, name.span.start)),
            StmtKind::Variables(l)
            | StmtKind::For {
                init: Some(ast::ForInit::Variables(l)),
                ..
            } => variables(l, &mut writes),
            StmtKind::Function(f) => {
                if let Some(n) = a.function(*f).name {
                    writes.push((n.sym, n.span.start));
                }
            }
            StmtKind::Try { catches, .. } => {
                for c in catches.iter() {
                    for n in [c.exception, c.stack_trace].into_iter().flatten() {
                        writes.push((n.sym, n.span.start));
                    }
                }
            }
            _ => {}
        }
    }
    // A variable pattern names a variable it declares or (in a pattern
    // assignment) writes: every one counts.
    for p in a.patterns.iter() {
        if let ast::PatternKind::Variable { name, .. } = &p.kind {
            writes.push((name.sym, name.span.start));
        }
    }
    for (n, at) in writes {
        up.writes.entry(n).or_default().push(at);
    }
    up
}

#[cfg(test)]
mod sdk_boundary_tests {
    use super::*;

    struct OwnedDirectory(std::path::PathBuf);
    impl Drop for OwnedDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn opaque_sdk_values_stay_unknown_while_user_getters_remain_provable() {
        let path = std::env::temp_dir().join(format!(
            "dartforge-opaque-sdk-constants-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        let directory = OwnedDirectory(path);
        let sdk = directory.0.join("sdk");
        std::fs::create_dir_all(sdk.join("core")).unwrap();
        std::fs::create_dir_all(sdk.join("async")).unwrap();
        std::fs::write(sdk.join("libraries.json"), r#"{"dartdevc":{"libraries":{"core":{"uri":"core/core.dart","patches":[]},"async":{"uri":"async/async.dart","patches":[]}}}}"#).unwrap();
        std::fs::write(sdk.join("core/core.dart"), "class Object {} class bool extends Object {} class String extends Object {} class Function extends Object {} bool get sdkFlag => false; final bool sdkValue = false;").unwrap();
        std::fs::write(
            sdk.join("async/async.dart"),
            "class Future<T> {} class Stream<T> {}",
        )
        .unwrap();
        let entry = directory.0.join("main.dart");
        std::fs::write(&entry, "bool get userFlag => false; void main() { final a = sdkFlag; final b = sdkValue; final c = userFlag; }").unwrap();
        let mut names = dartforge_intern::Interner::new();
        let layout = dartforge_elements::sdk::SdkLayout::load(&sdk, "dartdevc").unwrap();
        let program = dartforge_elements::load::load(&entry, &layout, None, &mut names).unwrap();
        let mut table = dartforge_types::TypeTable::new();
        let core = dartforge_types::CoreTypes::init(&mut table, &program, &names);
        let (mut outline, _) =
            dartforge_types::resolve_outline(&program, &names, &mut table, &core);
        let libraries: Vec<_> = program
            .libraries
            .iter()
            .enumerate()
            .filter(|(_, library)| !library.is_sdk)
            .map(|(i, _)| dartforge_elements::model::LibraryId(i as u32))
            .collect();
        let (bodies, _) = dartforge_types::infer_library_bodies_with_locals(
            &program,
            &names,
            &mut table,
            &core,
            &mut outline,
            &libraries,
        );
        let input = WorldInput {
            program: &program,
            interner: &names,
            table: &table,
            outline: &outline,
            bodies: &bodies,
        };
        let inspectable = Constants::new(input, true);
        let opaque = Constants::new(input, true).with_opaque_sdk();
        let (index, unit) = program
            .units
            .iter()
            .enumerate()
            .find(|(_, unit)| !program.library(unit.library).is_sdk)
            .unwrap();
        let id = UnitId(index as u32);
        for (name, expected) in [
            ("sdkFlag", None),
            ("sdkValue", None),
            ("userFlag", Some(false)),
        ] {
            let expr = unit.ast.exprs.iter().enumerate().find_map(|(i, expression)| {
                matches!(&expression.kind, ExprKind::Identifier(n) if names.resolve(n.sym) == name)
                    .then_some(ExprId(i as u32))
            }).unwrap();
            assert_eq!(inspectable.bool_of(id, expr), Some(false), "{name}");
            assert_eq!(opaque.bool_of(id, expr), expected, "{name}");
        }
    }
}
