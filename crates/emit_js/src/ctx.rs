//! Global emission context: program, types, well-known classes, the set of
//! native types (`dartx`), library names and type utilities.

use crate::js;
use crate::ty::{Ty, TyParam};
use dartforge_elements::model::{
    ClassId, ClassKind, Element, ExtensionId, FunctionElementId, FunctionKind, LibraryId, Program,
    UnitId, VariableId,
};
use dartforge_frontend::ast;
use dartforge_frontend::ast::DeclKind as DeclKindRef;
use dartforge_intern::{Interner, SymbolId};
use dartforge_types::js_annotations::{ANONYMOUS, ANY_JS, DART_JS, Interop, STATIC};
use dartforge_types::resolve::OutlineTypes;
use dartforge_types::resolved::BodyTypes;
use dartforge_types::table::{CoreTypes, Type, TypeId, TypeParamId, TypeTable};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::cell::RefCell;

/// Information about a library for emission.
#[derive(Clone, Debug)]
pub struct LibInfo {
    /// JS identifier (`main`, `lib__util`, `foo__src__a`, `core`).
    pub ident: String,
    /// Module path (`main.js`, `packages/foo/a.js`); empty for the SDK.
    pub module_path: String,
    pub is_sdk: bool,
    /// JS variable of the namespace (`L$main` for user code; `core` for the SDK).
    pub js_var: String,
}

/// Member found in a class.
#[derive(Clone, Debug)]
pub struct Member {
    pub class: ClassId,
    pub kind: MemberKind,
    /// Substitution of the declaring class's parameters.
    pub subst: HashMap<u32, Ty>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberKind {
    Method(FunctionElementId),
    Getter(FunctionElementId),
    Setter(FunctionElementId),
    /// Field (implicit getter); `setter` tells whether it can be assigned.
    Field(VariableId),
}

/// The library is that of a private name.
type MemberLookup = (ClassId, SymbolId, bool, Option<LibraryId>);
type MemberResolution = Option<(ClassId, MemberKind)>;
/// The abstract members of a class without an implementation.
type Unimplemented = Box<[(String, MemberKind)]>;

/// The members of a JavaScript object that a dynamic access finds, by Dart
/// name: flags and the ranges of positional arguments ([`Ctx::foreign_members`]).
pub type ForeignMembers = std::collections::BTreeMap<String, (u8, Vec<(usize, usize)>)>;

/// What emission computes from the declarations of the program and their types,
/// before any body: names, well-known classes, the hierarchy, the modules, the
/// interop annotations. It costs one walk of the whole program, so the resident
/// session keeps it while its program has the same declarations
/// ([`FactsCache`]); ids are those of that program.
#[derive(Default)]
pub struct Facts {
    pub libs: Vec<LibInfo>,
    pub object: Option<ClassId>,
    pub int_: Option<ClassId>,
    pub double_: Option<ClassId>,
    pub num_: Option<ClassId>,
    pub bool_: Option<ClassId>,
    pub string_: Option<ClassId>,
    pub null_: Option<ClassId>,
    pub list_: Option<ClassId>,
    pub map_: Option<ClassId>,
    pub set_: Option<ClassId>,
    pub iterable_: Option<ClassId>,
    pub function_: Option<ClassId>,
    pub record_: Option<ClassId>,
    pub future_: Option<ClassId>,
    pub stream_: Option<ClassId>,
    pub sync_star_iterable: Option<ClassId>,
    pub sync_star_iterator: Option<ClassId>,
    pub enum_: Option<ClassId>,
    pub underscore_enum: Option<ClassId>,
    pub type_: Option<ClassId>,
    pub symbol_: Option<ClassId>,
    pub comparable_: Option<ClassId>,
    pub js_array: Option<ClassId>,
    pub linked_hash_map: Option<ClassId>,
    pub linked_hash_set: Option<ClassId>,
    pub jsstring: Option<ClassId>,
    pub jsnumber: Option<ClassId>,
    pub jsbool: Option<ClassId>,
    pub stack_trace: Option<ClassId>,
    pub map_entry: Option<ClassId>,
    pub invocation_: Option<ClassId>,
    pub future_or: Option<ClassId>,
    /// Native classes (JSArray, JSString…) and the interfaces they implement:
    /// members accessed through `dartx`.
    pub ext_set: HashSet<ClassId>,
    pub native_set: HashSet<ClassId>,
    /// The types of Dart that an object of JavaScript can have: those of an array,
    /// of typed data and of an object of the browser that is a list, a map or a
    /// rectangle. At their use nothing says that the object is not one of Dart.
    pub native_interfaces: HashSet<ClassId>,
    /// An object of another window or a `Proxy` can come
    /// ([`Program::needs_native_dispatch`]), and the library has the patches for it.
    pub native_dispatch: bool,
    /// `JavaScriptIndexingBehavior` of `dart:_js_helper`, which the lists that the
    /// browser makes have.
    pub js_indexing: Option<ClassId>,
    /// The list that a native member gives (`@Returns('NodeList')`), by function.
    pub native_lists: HashMap<u32, ClassId>,
    /// Direct supertypes (types instantiated in terms of the class's parameters).
    pub class_supers: Vec<Vec<Ty>>,
    pub class_params: Vec<Vec<TyParam>>,
    /// Strongly connected components of the import graph of the user's
    /// libraries: each one becomes a JS module (classes of libraries in a cycle
    /// need a single order). Key: id of each member → sorted group.
    pub groups: HashMap<u32, Vec<LibraryId>>,
    /// Classes `@JS` (package:js / dart:_js_annotations / dart:js_interop).
    pub js_classes: HashMap<ClassId, JsClass>,
    /// Libraries with `@JS(...)` on the `library` directive: JS prefix.
    pub js_libs: HashMap<LibraryId, Option<String>>,
    /// Functions (top-level, methods, constructors) with an explicit `@JS(...)`.
    pub fn_js: HashMap<FunctionElementId, Option<String>>,
    /// Variables (fields, top-level) with an explicit `@JS(...)`.
    pub var_js: HashMap<VariableId, Option<String>>,
    /// Top-level functions and variables, and libraries, whose `@JS` is
    /// `dart:js_interop`'s (not `package:js`'s, which re-exports
    /// `dart:_js_annotations`): the CFE lowers their `external` members with a
    /// cast of the result to the declared type ([`Ctx::js_checked_result`]).
    pub js_interop_fns: HashSet<FunctionElementId>,
    pub js_interop_vars: HashSet<VariableId>,
    pub js_interop_libs: HashSet<LibraryId>,
    /// `dart:js_interop`: the `external` members of its extension types
    /// (`JSArray.from`, `JSArray`'s `[]`) are lowered as those of a program's.
    pub sdk_interop_lib: Option<LibraryId>,
    /// A Dart function may be a plain one of JavaScript, which sees the `this`
    /// it is called with ([`Program::has_javascript_functions`]).
    pub javascript_functions: bool,
    /// Some interop class of the program, or renamed member of
    /// `dart:js_interop`: a member access has to look for the JS name.
    pub interop_names: bool,
    /// Names, as a dynamic access writes them, of the members of the `@JS`
    /// classes (not `@staticInterop`) that Dart objects have under another
    /// property: [`Self::dynamic_interop`].
    dynamic_interop_names: HashSet<String>,
    /// `dart:_interceptors::JSObject`: target of the erasure of interop
    /// extension types in rti recipes (it is what the DDC emits).
    pub js_object_ic: Option<ClassId>,
    /// `dart:_interceptors::JavaScriptObject`: what a `@staticInterop` class is
    /// in the rti ([`Ctx::interop_erasure`]).
    pub javascript_object: Option<ClassId>,
    /// Interop extension types that are kept (not erased to their
    /// representation): those of `dart:js_interop` and of `@JS()` libraries.
    pub interop_ext_types: HashSet<ClassId>,
    /// `@JSName('x')` of members of native classes: the JS name differs from
    /// the Dart name, and the DDC symbolizes these members (`_isSymbolizedMember`).
    pub js_names: HashMap<u32, String>,
    /// The classes some class of the program mixes in, computed on first use.
    mixed_in: std::sync::OnceLock<HashSet<ClassId>>,
    /// The mixins of [`Ctx::repeats_mixin`], computed on first use.
    repeated_mixins: std::sync::OnceLock<HashSet<ClassId>>,
    /// Classes that are a supertype of some class outside its `extends`
    /// chain ([`Ctx::nominal_class`]).
    implemented: std::sync::OnceLock<HashSet<ClassId>>,
    /// Classes that are a supertype of some instantiable class outside its
    /// prototype chain ([`Ctx::implemented_outside_prototype`]).
    outside_prototype: std::sync::OnceLock<HashSet<ClassId>>,
    /// The accessors of the `noSuchMethod` forwarders of each class
    /// ([`Ctx::nsm_accessor_forwarders`]).
    nsm_accessors: std::sync::OnceLock<HashMap<ClassId, HashSet<SymbolId>>>,
    /// The classes in the prototype chain of a native peer (the peer, its
    /// superclasses and their mixins), computed on first use.
    native_chain: std::sync::OnceLock<HashSet<ClassId>>,
    /// The instance member names of every class, and whether a class other
    /// than `Object` declares `noSuchMethod` ([`Ctx::unanswered_selector`]).
    member_names: std::sync::OnceLock<(HashSet<SymbolId>, bool)>,
    /// [`Ctx::foreign_members`], computed on first use.
    foreign_members: std::sync::OnceLock<ForeignMembers>,
    /// [`Ctx::unimplemented_abstract`] of each class asked about, by class id.
    unimplemented: std::sync::OnceLock<Box<[std::sync::OnceLock<Unimplemented>]>>,
    /// The classes of each library that declare a private instance member, in
    /// id order ([`Ctx::private_declarers`]).
    private_declarers: std::sync::OnceLock<HashMap<(LibraryId, SymbolId), Vec<ClassId>>>,
    /// [`Ctx::static_slots`], computed on first use.
    pub(crate) static_slots: std::sync::OnceLock<crate::static_slots::StaticSlots>,
    /// The path of every module of the program ([`crate::Emitted::paths`]).
    pub module_paths: std::sync::Arc<std::collections::BTreeSet<String>>,
    /// The bounds and the names of the type parameters that the hierarchy
    /// mentions, under the ones of each context ([`Ctx::bound_of`],
    /// [`Ctx::is_param_named`]).
    declared_bounds: HashMap<u32, Ty>,
    declared_names: HashMap<u32, String>,
}

/// The [`Facts`] of the program of a resident session, computed by the first
/// emission after it was loaded. The session drops them with the program.
#[derive(Default)]
pub struct FactsCache(Option<std::sync::Arc<Facts>>);

impl FactsCache {
    /// Forgets the facts: the declarations of the program changed.
    pub fn clear(&mut self) {
        self.0 = None;
    }
}

/// What one emission computes once from the program and its filter, for all its
/// contexts.
#[derive(Default)]
pub(crate) struct EmissionFacts {
    /// The short ids of the classes in SDK-mode recipes
    /// ([`crate::recipe_ids`]), computed on first use.
    recipe_ids: std::sync::OnceLock<Vec<String>>,
    /// [`Ctx::positional_type_variables`], computed on first use.
    positional_type_variables: std::sync::OnceLock<bool>,
    /// The types of [`crate::super_parameters`], copied on first use.
    super_parameter_table: crate::super_parameters::OwnTable,
    /// Whether emitted bodies require lexical `super.toString` dispatch.
    live_super_to_string: std::sync::OnceLock<bool>,
    /// [`Ctx::member_declarers`], computed on first use.
    member_declarers: std::sync::OnceLock<HashMap<SymbolId, Vec<ClassId>>>,
    /// [`Ctx::user_nsm_classes`], computed on first use.
    user_nsm_classes: std::sync::OnceLock<Vec<ClassId>>,
    /// [`Ctx::class_supers`], computed on first use.
    class_supers: std::sync::OnceLock<Vec<Box<[ClassId]>>>,
    /// [`Ctx::class_subs`], computed on first use.
    class_subs: std::sync::OnceLock<Vec<Vec<ClassId>>>,
    /// [`Ctx::js_annotations`], read on first use.
    pub(crate) js_annotations: std::sync::OnceLock<dartforge_types::js_annotations::Annotations>,
    /// [`Ctx::field_writes`], computed on first use.
    field_writes: std::sync::OnceLock<crate::field_writes::Writes>,
    /// [`Ctx::late_once`], computed on first use.
    late_once: std::sync::OnceLock<rustc_hash::FxHashSet<VariableId>>,
    /// [`Ctx::torn_off`], computed on first use.
    torn_off: std::sync::OnceLock<rustc_hash::FxHashSet<FunctionElementId>>,
    /// [`Ctx::unit_facts`], one entry per unit, computed on first use.
    unit_facts: std::sync::OnceLock<Box<[std::sync::OnceLock<crate::body::UnitFacts>]>>,
    /// [`Ctx::setter_stubs`], computed on first use.
    setter_stubs: std::sync::OnceLock<crate::own_sdk::SetterStubs>,
    /// The answers of `accessor_inline::single_target`.
    single_targets: std::sync::Mutex<HashMap<(ClassId, ClassId, SymbolId), bool>>,
    /// What [`crate::field_holders`] computes on first use.
    field_holders: crate::field_holders::Memo,
    /// [`Ctx::ssa_program`], computed on first use.
    ssa_program: std::sync::OnceLock<Option<crate::ssa::Program>>,
}

/// Everything emission reads: the analyzed program, the [`Facts`] (reached as if
/// they were fields) and the memos of this emission.
pub struct Ctx<'a> {
    facts: std::sync::Arc<Facts>,
    /// What depends on the filter too, shared by the contexts of one emission.
    pub(crate) emission: std::sync::Arc<EmissionFacts>,
    compilation_constants:
        RefCell<HashMap<(UnitId, ast::ExprId), Option<dartforge_types::const_eval::value::Value>>>,
    /// [`Ctx::table`] with the types that [`Ctx::compilation_constant`] adds, copied on
    /// first use. It is of this context alone: no thread waits for the constants of another.
    constant_table: RefCell<Option<TypeTable>>,
    pub program: &'a Program,
    pub interner: &'a Interner,
    pub table: &'a TypeTable,
    pub core: &'a CoreTypes,
    pub outline: &'a OutlineTypes,
    pub bodies: &'a BodyTypes,
    /// Bounds by type parameter id: the ones this context met, which win over
    /// those of the facts. [`Ctx::bound_of`] reads both.
    param_bounds: RefCell<HashMap<u32, Ty>>,
    /// The type parameter of the table that a fresh one copies
    /// ([`Ctx::copy_of_param`]).
    param_origins: RefCell<HashMap<u32, u32>>,
    /// Their names, as the bounds; [`Ctx::is_param_named`] reads both.
    param_names: RefCell<HashMap<u32, String>>,
    pub next_param_id: RefCell<u32>,
    pub empty_sym: Option<SymbolId>,
    /// Memo of the member lookup: `(initial class, name, setter)` →
    /// `(declaring class, kind)`. The lookup walks the hierarchy and what it
    /// finds depends only on the class graph, not on the receiver's type
    /// arguments — that is why it can be stored. Measured on `new_sali`:
    /// 316 thousand lookups cost 1.84 M allocations (queue, visited set and
    /// instantiated supertypes on every call).
    member_memo: RefCell<HashMap<MemberLookup, MemberResolution>>,
    /// [`Ctx::visible_extensions`] per library.
    extension_memo: RefCell<HashMap<LibraryId, Vec<ExtensionId>>>,
    /// Memo of the rti of closed types (without `Ty::Param`): the recipe and
    /// the expression do not depend on the runtime environment. 132 thousand
    /// calls, 1.78 M allocations.
    pub rti_memo: RefCell<HashMap<Ty, String>>,
    /// [`Ctx::single_method_type`], by member name, computed on first use.
    pub single_method_types: RefCell<Option<HashMap<dartforge_intern::SymbolId, Option<Ty>>>>,
    /// `DARTFORGE_JSPROD_SHORT_RECIPE=0` keeps the library in every recipe.
    short_recipe: bool,
    /// Per unit, the nodes that are the target of a compound assignment or of
    /// `++`/`--` ([`Ctx::is_write_target`]).
    write_targets: RefCell<HashMap<u32, std::rc::Rc<HashSet<u32>>>>,
    /// Memo of `as_super`: `(class, target)` → the target written in terms of
    /// the class's parameters. 78 thousand calls, 525 thousand allocations.
    super_memo: RefCell<HashMap<(ClassId, ClassId), Option<Ty>>>,
    /// Reachability filter of the production profile (`crate::filter`). `None`
    /// is the development profile: everything emitted, exactly as before.
    pub filter: Option<&'a dyn crate::filter::Liveness>,
    /// Language errors found during emission (a dot shorthand without a
    /// context or without a member, docs/VERSOES-LINGUAGEM.md §3): emission
    /// fails with them. The emitter is the one with the complete inference of
    /// the context.
    pub errors: RefCell<Vec<dartforge_diagnostics::Diagnostic>>,
    /// Check of the emitter's types against the common inference
    /// (`DARTFORGE_JS_CHECK_TYPES`, see `crate::type_check`); `None` when
    /// it is off.
    pub type_check: Option<RefCell<crate::type_check::TypeCheck>>,
    /// The `dart2js` check pragmas of each unit's declarations
    /// ([`crate::checks`]), computed on the first question about the unit.
    pub check_pragmas: RefCell<HashMap<UnitId, std::rc::Rc<crate::checks::UnitPragmas>>>,
    /// What the inlining of trivial accessors learned ([`crate::accessor_inline`]).
    pub accessor_memo: RefCell<crate::accessor_inline::Memo>,
    /// SDK mode (`crate::own_sdk`): the `dart:` libraries are compiled
    /// too, through our own pipeline. `None` on every path that links against
    /// `dart_sdk.js` — the mode's hooks do not fire.
    pub sdk: Option<std::sync::Arc<crate::own_sdk::SdkMode>>,
}

/// What the contexts of one emission share ([`Ctx::seed`]).
pub(crate) struct Seed<'a> {
    facts: std::sync::Arc<Facts>,
    emission: std::sync::Arc<EmissionFacts>,
    program: &'a Program,
    interner: &'a Interner,
    table: &'a TypeTable,
    core: &'a CoreTypes,
    outline: &'a OutlineTypes,
    bodies: &'a BodyTypes,
    sdk: Option<std::sync::Arc<crate::own_sdk::SdkMode>>,
}

impl<'a> Seed<'a> {
    pub(crate) fn context<'c>(&self, filter: &'c dyn crate::filter::Liveness) -> Ctx<'c>
    where
        'a: 'c,
    {
        let mut ctx = Ctx::with_facts(
            self.program,
            self.interner,
            self.table,
            self.core,
            self.outline,
            self.bodies,
            &mut FactsCache(Some(self.facts.clone())),
        );
        ctx.emission = self.emission.clone();
        ctx.sdk = self.sdk.clone();
        ctx.filter = Some(filter);
        ctx
    }
}

impl std::ops::Deref for Ctx<'_> {
    type Target = Facts;
    fn deref(&self) -> &Facts {
        &self.facts
    }
}

/// The name in the `@JS('name')` of a declaration, when one gives it.
fn js_name(of: &Interop) -> Option<String> {
    (!of.js.is_empty()).then(|| of.js.clone())
}

/// JS interop class (the DDC's `js_interop.dart`: `usesJSInterop`,
/// `isJSAnonymousType`, `isStaticInteropType`).
#[derive(Clone, Debug, Default)]
pub struct JsClass {
    /// Name in `@JS('name')`; `None` uses the Dart name.
    pub name: Option<String>,
    pub anonymous: bool,
    pub static_interop: bool,
}

impl<'a> Ctx<'a> {
    /// The text of a constant expression, when it is a string.
    pub(crate) fn constant_text(&self, unit: UnitId, expression: ast::ExprId) -> Option<String> {
        if let ast::ExprKind::String(s) = &self.program.unit(unit).ast.expr(expression).kind
            && let Some(value) = s.constant_value()
        {
            return Some(value.to_string_lossy());
        }
        let value = self.compilation_constant(unit, expression)?;
        String::from_utf16(value.as_text()?).ok()
    }

    /// Resolves a compilation expression, including imported and local constants.
    /// The types it adds go to [`Ctx::constant_table`]: nothing else of the context may
    /// read a type of the value.
    pub(crate) fn compilation_constant(
        &self,
        unit: UnitId,
        expression: ast::ExprId,
    ) -> Option<dartforge_types::const_eval::value::Value> {
        if let Some(value) = self.compilation_constants.borrow().get(&(unit, expression)) {
            return value.clone();
        }
        let mut table = self.constant_table.borrow_mut();
        let table = table.get_or_insert_with(|| self.table.clone());
        let inferred = (0..self.program.libraries.len())
            .map(|index| LibraryId(index as u32))
            .collect();
        let mut engine = dartforge_types::const_eval::evaluation::Engine::new(
            self.program,
            self.interner,
            table,
            self.core,
            self.outline,
            self.bodies,
            &inferred,
        );
        let context = dartforge_types::const_eval::evaluation::Ctx::simple(
            unit,
            self.program.unit(unit).library,
        );
        let value = engine.evaluate(&context, expression, true).value().cloned();
        self.compilation_constants
            .borrow_mut()
            .insert((unit, expression), value.clone());
        value
    }

    /// The context of one emission, with its [`Facts`] computed.
    pub fn new(
        program: &'a Program,
        interner: &'a Interner,
        table: &'a TypeTable,
        core: &'a CoreTypes,
        outline: &'a OutlineTypes,
        bodies: &'a BodyTypes,
    ) -> Ctx<'a> {
        Self::with_facts(
            program,
            interner,
            table,
            core,
            outline,
            bodies,
            &mut FactsCache::default(),
        )
    }

    /// [`Ctx::new`], with the facts of `cache` when it has them.
    pub fn with_facts(
        program: &'a Program,
        interner: &'a Interner,
        table: &'a TypeTable,
        core: &'a CoreTypes,
        outline: &'a OutlineTypes,
        bodies: &'a BodyTypes,
        cache: &mut FactsCache,
    ) -> Ctx<'a> {
        let mut ctx = Ctx {
            facts: cache.0.clone().unwrap_or_default(),
            emission: std::sync::Arc::default(),
            compilation_constants: RefCell::new(HashMap::default()),
            constant_table: RefCell::new(None),
            program,
            interner,
            table,
            core,
            outline,
            bodies,
            param_bounds: RefCell::new(HashMap::default()),
            param_origins: RefCell::new(HashMap::default()),
            param_names: RefCell::new(HashMap::default()),
            next_param_id: RefCell::new(1 << 30),
            empty_sym: interner.lookup(""),
            member_memo: RefCell::new(HashMap::default()),
            extension_memo: RefCell::new(HashMap::default()),
            rti_memo: RefCell::new(HashMap::default()),
            single_method_types: RefCell::new(None),
            short_recipe: dartforge_elements::env_switch!("DARTFORGE_JSPROD_SHORT_RECIPE")
                .is_none_or(|v| v != "0"),
            write_targets: RefCell::new(HashMap::default()),
            super_memo: RefCell::new(HashMap::default()),
            filter: None,
            errors: RefCell::new(Vec::new()),
            type_check: crate::type_check::TypeCheck::from_env().map(RefCell::new),
            check_pragmas: RefCell::new(HashMap::default()),
            accessor_memo: RefCell::default(),
            sdk: None,
        };
        if cache.0.is_none() {
            ctx.compute_facts();
            // Few programs ask for a constant after the names of their declarations.
            ctx.constant_table.take();
            cache.0 = Some(ctx.facts.clone());
        }
        ctx
    }

    /// Another context of this emission, for another thread: the same program,
    /// facts and SDK mode, with memos of its own. `filter` answers like this
    /// context's.
    pub(crate) fn seed(&self) -> Seed<'a> {
        Seed {
            facts: self.facts.clone(),
            emission: self.emission.clone(),
            program: self.program,
            interner: self.interner,
            table: self.table,
            core: self.core,
            outline: self.outline,
            bodies: self.bodies,
            sdk: self.sdk.clone(),
        }
    }

    /// The facts while they are being computed, when nothing else holds them.
    fn facts_mut(&mut self) -> &mut Facts {
        std::sync::Arc::get_mut(&mut self.facts).expect("facts are shared only once computed")
    }

    fn compute_facts(&mut self) {
        let (program, interner) = (self.program, self.interner);
        let find_lib = |uri: &str| -> Option<LibraryId> {
            program
                .libraries
                .iter()
                .position(|l| l.uri == uri)
                .map(|i| LibraryId(i as u32))
        };
        let find_class = |lib: &str, name: &str| -> Option<ClassId> {
            let lib = find_lib(lib)?;
            let sym = interner.lookup(name)?;
            match program.library(lib).declared.get(&sym)?.getter {
                Some(Element::Class(c)) => Some(c),
                _ => None,
            }
        };
        *self.facts_mut() = Facts {
            libs: compute_libs(program),
            object: find_class("dart:core", "Object"),
            int_: find_class("dart:core", "int"),
            double_: find_class("dart:core", "double"),
            num_: find_class("dart:core", "num"),
            bool_: find_class("dart:core", "bool"),
            string_: find_class("dart:core", "String"),
            null_: find_class("dart:core", "Null"),
            list_: find_class("dart:core", "List"),
            map_: find_class("dart:core", "Map"),
            set_: find_class("dart:core", "Set"),
            iterable_: find_class("dart:core", "Iterable"),
            function_: find_class("dart:core", "Function"),
            record_: find_class("dart:core", "Record"),
            future_: find_class("dart:async", "Future"),
            stream_: find_class("dart:async", "Stream"),
            sync_star_iterable: find_class("dart:async", "_SyncStarIterable"),
            sync_star_iterator: find_class("dart:async", "_SyncStarIterator"),
            enum_: find_class("dart:core", "Enum"),
            underscore_enum: find_class("dart:core", "_Enum"),
            type_: find_class("dart:core", "Type"),
            symbol_: find_class("dart:core", "Symbol"),
            comparable_: find_class("dart:core", "Comparable"),
            js_array: find_class("dart:_interceptors", "JSArray"),
            js_indexing: find_class("dart:_js_helper", "JavaScriptIndexingBehavior"),
            linked_hash_map: find_class("dart:collection", "LinkedHashMap"),
            linked_hash_set: find_class("dart:collection", "LinkedHashSet"),
            jsstring: find_class("dart:_interceptors", "JSString"),
            jsnumber: find_class("dart:_interceptors", "JSNumber"),
            jsbool: find_class("dart:_interceptors", "JSBool"),
            stack_trace: find_class("dart:core", "StackTrace"),
            map_entry: find_class("dart:core", "MapEntry"),
            invocation_: find_class("dart:core", "Invocation"),
            future_or: find_class("dart:async", "FutureOr"),
            js_object_ic: find_class("dart:_interceptors", "JSObject"),
            javascript_object: find_class("dart:_interceptors", "JavaScriptObject"),
            native_dispatch: program.needs_native_dispatch() && crate::sdk_patches::host_objects(),
            ..Facts::default()
        };
        // Interop comes before the hierarchy: interop extension types are not
        // erased, and the supertypes (`implements JSAny`) need that for the
        // SDK's extensions to apply to the right receiver.
        self.compute_js_interop();
        self.compute_hierarchy();
        self.compute_ext_set(find_lib);
        self.compute_groups();
        self.compute_js_names();
        let paths = (self.libs.iter().zip(&program.libraries))
            .filter(|(info, lib)| !info.is_sdk && !lib.units.is_empty())
            .map(|(info, _)| info.module_path.clone())
            .chain(std::iter::once("preambulo.js".to_string()))
            .collect();
        self.facts_mut().module_paths = std::sync::Arc::new(paths);
        self.facts_mut().declared_bounds = self.param_bounds.take();
        self.facts_mut().declared_names = self.param_names.take();
    }

    // -----------------------------------------------------------------------
    // JS interop (package:js): the DDC's `js_interop.dart`
    // -----------------------------------------------------------------------

    /// The name in the `@JS('name')` annotation of the class `c`, when it has
    /// one.
    pub fn js_annotation_name(&self, c: ClassId) -> Option<String> {
        self.js_annotations().class(c).and_then(js_name)
    }

    fn ann_is(&self, a: &ast::Annotation, name: &str) -> bool {
        a.name
            .last()
            .is_some_and(|n| self.interner.resolve(n.sym) == name)
    }

    /// The members of `lib` are JavaScript interop by the rules of a program's
    /// library: any library outside the SDK, and [`Facts::sdk_interop_lib`].
    fn follows_interop_rules(&self, lib: LibraryId) -> bool {
        !self.libs[lib.0 as usize].is_sdk || self.sdk_interop_lib == Some(lib)
    }

    /// Classes, libraries, functions and variables annotated with `@JS`
    /// (outside the SDK, and those of [`Facts::sdk_interop_lib`]).
    fn compute_js_interop(&mut self) {
        let program = self.program;
        self.facts_mut().sdk_interop_lib = (program.libraries.iter())
            .position(|l| l.uri == "dart:js_interop")
            .map(|i| LibraryId(i as u32));
        let annotations = self.js_annotations();
        let annotated = |of: &Interop| of.has(ANY_JS).then(|| js_name(of));
        let mut js_classes = HashMap::default();
        let js_libs: HashMap<LibraryId, Option<String>> = annotations
            .libraries()
            .filter_map(|(l, of)| Some((l, annotated(of)?)))
            .collect();
        let fn_js = annotations
            .functions()
            .filter_map(|(f, of)| Some((f, annotated(of)?)))
            .collect();
        let var_js = annotations
            .variables()
            .filter_map(|(v, of)| Some((v, annotated(of)?)))
            .collect();
        // Those of a member do not say how its result is checked: its library does.
        let js_interop_fns = annotations
            .functions()
            .filter(|(f, of)| {
                let f = program.function(*f);
                of.has(DART_JS) && f.class.is_none() && f.extension.is_none()
            })
            .map(|(f, _)| f)
            .collect();
        let js_interop_vars = annotations
            .variables()
            .filter(|(v, of)| {
                let v = program.variable(*v);
                of.has(DART_JS) && v.class.is_none() && v.extension.is_none()
            })
            .map(|(v, _)| v)
            .collect();
        let js_interop_libs = annotations
            .libraries()
            .filter(|(_, of)| of.has(DART_JS))
            .map(|(l, _)| l)
            .collect();
        for (i, c) in self.program.classes.iter().enumerate() {
            if !self.follows_interop_rules(c.library) {
                continue;
            }
            let Some(decl) = c.decl else { continue };
            let d = self.program.unit(decl.unit).ast.decl(decl.decl);
            let annotation = annotations.class(ClassId(i as u32));
            let mut info = annotation.filter(|of| of.has(ANY_JS)).map(|of| JsClass {
                name: js_name(of),
                anonymous: of.has(ANONYMOUS),
                static_interop: of.has(STATIC),
            });
            if let Some(info) = info.as_mut()
                && info.name.is_none()
                && !info.static_interop
                && c.kind == ClassKind::Class
            {
                info.name = self.name(c.name).strip_prefix("JS$").map(str::to_owned);
            }
            // `dart:js_interop`/package:web: `extension type X._(JSObject _)`
            // with `external` members is interop with or without an `@JS()`
            // annotation (on the library or on the type), as the DDC's
            // `usesJSInterop`: the CFE only accepts such members over a JS
            // type, and the annotation only renames. Only its `external`
            // members are: those with a body stay plain Dart
            // (`extension_type`).
            let external_members = |ed: &ast::ExtensionTypeDecl| {
                let ast = &self.program.unit(decl.unit).ast;
                ed.members.iter().any(|&mid| match &ast.member(mid).kind {
                    ast::MemberKind::Method(f) => ast.function(*f).external,
                    ast::MemberKind::Constructor(k) => k.external,
                    ast::MemberKind::Field(list) => list.external,
                })
            };
            if info.is_none()
                && c.kind == ClassKind::ExtensionType
                && (js_libs.contains_key(&c.library)
                    || self.sdk_interop_lib == Some(c.library)
                    || matches!(&d.kind, DeclKindRef::ExtensionType(ed) if external_members(ed)))
            {
                info = Some(JsClass {
                    name: None,
                    anonymous: false,
                    static_interop: true,
                });
            }
            if let Some(info) = info {
                js_classes.insert(ClassId(i as u32), info);
            }
        }
        // An extension type that implements one with `external` instance members has
        // them too, whatever its representation is: its values keep their type as
        // well (JS292). A type of `dart:js_interop` is not such a reason: a
        // representation that is one of them, or an extension type of one, already
        // has the members.
        let mut with_members: Vec<ClassId> = Vec::new();
        let mut implemented_by: HashMap<ClassId, Vec<ClassId>> = HashMap::default();
        for (i, class) in self.program.classes.iter().enumerate() {
            if class.kind != ClassKind::ExtensionType
                || !self.follows_interop_rules(class.library)
                || self.sdk_interop_lib == Some(class.library)
            {
                continue;
            }
            let c = ClassId(i as u32);
            for &t in self.outline.classes[i].interfaces.iter() {
                if let Type::ExtensionType { decl, .. } = self.table.get(t) {
                    implemented_by.entry(*decl).or_default().push(c);
                }
            }
            let external = class.instance_members.values().any(|&f| {
                let f = self.program.function(f);
                f.external || (f.variable).is_some_and(|v| self.program.variable(v).external)
            });
            if external {
                with_members.push(c);
            }
        }
        // Each type leaves the map the first time one above it is found.
        while let Some(c) = with_members.pop() {
            for child in implemented_by.remove(&c).unwrap_or_default() {
                js_classes.entry(child).or_insert_with(|| JsClass {
                    static_interop: true,
                    ..JsClass::default()
                });
                with_members.push(child);
            }
        }
        // Extension types of `dart:js_interop` (JSPromise, JSString, JSAny…):
        // we do not emit them, but the type has to survive for the SDK's
        // extension members (`toDart`, `toJS`) to be the right ones.
        let mut ext_types: HashSet<ClassId> = js_classes
            .keys()
            .copied()
            .filter(|c| self.program.class(*c).kind == ClassKind::ExtensionType)
            .collect();
        for (i, c) in self.program.classes.iter().enumerate() {
            if c.kind != ClassKind::ExtensionType {
                continue;
            }
            let uri = self.program.library(c.library).uri.as_str();
            if uri == "dart:js_interop" || uri == "dart:js_interop_unsafe" {
                ext_types.insert(ClassId(i as u32));
            }
        }
        self.facts_mut().interop_ext_types = ext_types;
        self.facts_mut().js_classes = js_classes;
        self.facts_mut().js_libs = js_libs;
        self.facts_mut().fn_js = fn_js;
        self.facts_mut().var_js = var_js;
        self.facts_mut().js_interop_fns = js_interop_fns;
        self.facts_mut().js_interop_vars = js_interop_vars;
        self.facts_mut().js_interop_libs = js_interop_libs;
        let sdk = self.sdk_interop_lib;
        self.facts_mut().javascript_functions = self.program.has_javascript_functions();
        self.facts_mut().interop_names = (self.js_classes.keys())
            .any(|&c| Some(self.program.class(c).library) != sdk)
            || self.fn_js.keys().any(|&f| {
                let f = self.program.function(f);
                f.class.is_some() && Some(f.library) == sdk
            });
        self.facts_mut().dynamic_interop_names = self.compute_dynamic_interop_names();
    }

    fn compute_dynamic_interop_names(&self) -> HashSet<String> {
        let mut names = HashSet::default();
        for &c in self.js_classes.keys() {
            if !self.is_legacy_js_class(c) {
                continue;
            }
            for (&key, &f) in &self.program.class(c).instance_members {
                let key = self.name(key);
                let name = key.trim_end_matches("_=");
                if (name.starts_with('_')
                    || js::legacy_name(name) != crate::body::js_member_name(name))
                    && self.is_js_member(f)
                {
                    names.insert(key.to_string());
                }
            }
        }
        names
    }

    /// `c` is a class of `package:js`: `@JS` without `@staticInterop`.
    fn is_legacy_js_class(&self, c: ClassId) -> bool {
        self.program.class(c).kind == ClassKind::Class
            && self.js_classes.get(&c).is_some_and(|j| !j.static_interop)
    }

    /// The JavaScript property that a dynamic read or call (write, with
    /// `setter`) of `name` uses on a JavaScript object, when Dart objects have
    /// another one: a private name, one with `JS$`, `constructor`, `prototype`…
    /// As in dart2js, the declaration can be in any library, a private one too.
    pub fn dynamic_interop(&self, name: &str, setter: bool) -> Option<String> {
        if self.dynamic_interop_names.is_empty() {
            return None;
        }
        let declared = if setter {
            self.dynamic_interop_names.contains(&format!("{name}_="))
        } else {
            self.dynamic_interop_names.contains(name)
        };
        declared.then(|| js::prop_access(js::legacy_name(name)))
    }

    /// The members that a dynamic access finds on a JavaScript object that no
    /// Dart class describes, by Dart name (JS158). dart2js gives that object
    /// (`LegacyJavaScriptObject`) the members of `Object` and the `external`
    /// instance members of every `package:js` class of the program, each under
    /// its Dart name (not its `@JS` one), even of a class that nothing uses; a
    /// dynamic access of another name ends in `noSuchMethod`. A name has flags
    /// and ranges: flag 1, a read (a getter, a field, or the tear-off of a
    /// method); 2, a write (a setter, a field that is not final); 4, a call
    /// with any positional arguments (through a getter or a field); and, for
    /// each of its methods, the numbers of positional arguments it takes, from
    /// the first to the second of a range.
    pub fn foreign_members(&self) -> &ForeignMembers {
        self.foreign_members.get_or_init(|| {
            let mut members = ForeignMembers::default();
            for &c in self.js_classes.keys() {
                if !self.is_legacy_js_class(c) {
                    continue;
                }
                for (&key, &f) in &self.program.class(c).instance_members {
                    if !self.is_js_member(f) {
                        continue;
                    }
                    let key = self.name(key);
                    let (name, setter) = match key.strip_suffix("_=") {
                        Some(name) => (name, true),
                        None => (key, false),
                    };
                    let (flags, range) = match self.program.function(f).kind {
                        _ if setter => (2, None),
                        FunctionKind::Getter | FunctionKind::ImplicitAccessor => (1 | 4, None),
                        FunctionKind::Function => {
                            let parameters = &self.outline.functions[f.0 as usize].parameters;
                            let (mut required, mut optional) = (0, 0);
                            for p in parameters.iter() {
                                match p.kind {
                                    ast::ParameterKind::Required => required += 1,
                                    ast::ParameterKind::Optional => optional += 1,
                                    ast::ParameterKind::Named => {}
                                }
                            }
                            (1, Some((required, required + optional)))
                        }
                        _ => continue,
                    };
                    let entry = members.entry(name.to_string()).or_default();
                    entry.0 |= flags;
                    entry.1.extend(range);
                }
            }
            for (_, ranges) in members.values_mut() {
                ranges.sort_unstable();
                ranges.dedup();
            }
            members
        })
    }

    /// [`Self::foreign_members`] as the text of a JSON object for the
    /// production bootstrap (`dart.foreignMembers`, read by the runtime's
    /// `_foreignMember`, `crate::sdk_patches`): each name has `[flags, first,
    /// last, …]`. The names of [`Self::dynamic_interop`] are accessed inline,
    /// and are not here. `None` when there is no name.
    pub fn foreign_member_table(&self) -> Option<String> {
        let entries: Vec<String> = (self.foreign_members().iter())
            .filter(|(name, _)| {
                !name.starts_with('_') && js::legacy_name(name) == crate::body::js_member_name(name)
            })
            .map(|(name, (flags, ranges))| {
                let mut value = flags.to_string();
                for (first, last) in ranges {
                    value.push_str(&format!(",{first},{last}"));
                }
                format!("{}:[{value}]", js::string_literal(name))
            })
            .collect();
        (!entries.is_empty()).then(|| format!("{{{}}}", entries.join(",")))
    }

    /// Whether a dynamic call of `name` with `count` positional arguments and
    /// no named one finds a member on a JavaScript object that no Dart class
    /// describes ([`Self::foreign_members`]).
    pub fn foreign_call_accepts(&self, name: &str, count: usize) -> bool {
        self.foreign_members()
            .get(name)
            .is_some_and(|(flags, ranges)| {
                flags & 4 != 0
                    || ranges
                        .iter()
                        .any(|&(first, last)| (first..=last).contains(&count))
            })
    }

    /// Annotation `@JSName('x')` (from `dart:_js_helper`): the JS name of the native member.
    fn ann_js_name(&self, unit: UnitId, a: &ast::Annotation) -> Option<String> {
        self.annotation_text(unit, a, "JSName")
    }

    /// The text of the annotation `@name('text')`.
    fn annotation_text(&self, unit: UnitId, a: &ast::Annotation, name: &str) -> Option<String> {
        let last = a.name.last()?;
        if self.interner.resolve(last.sym) != name {
            return None;
        }
        let args = a.arguments.as_ref()?;
        self.constant_text(unit, args.args.first()?.value)
    }

    /// Map `member → JS name` for the classes of the native hierarchy. It is
    /// read from the outline's `@JSName` annotation (not from a list of names):
    /// in `dart:html` there are 614 members, and the rule applies to any
    /// `@Native` class.
    fn compute_js_names(&mut self) {
        let mut map: HashMap<u32, String> = HashMap::default();
        let mut lists: HashMap<u32, ClassId> = HashMap::default();
        let classes: Vec<ClassId> = self.ext_set.iter().copied().collect();
        for c in classes {
            let class = self.program.class(c);
            let Some(decl) = class.decl else { continue };
            let unit = self.program.unit(decl.unit);
            let d = unit.ast.decl(decl.decl);
            let members: &[ast::MemberId] = match &d.kind {
                DeclKindRef::Class(cd) => &cd.members,
                DeclKindRef::Mixin(md) => &md.members,
                _ => continue,
            };
            // JS name per AST function (methods, getters, setters) and per
            // field declaration (the implicit accessors inherit the name).
            let mut by_function: HashMap<u32, String> = HashMap::default();
            let mut by_field: HashMap<u32, String> = HashMap::default();
            let mut list_of: HashMap<u32, ClassId> = HashMap::default();
            for &mid in members {
                let mem = unit.ast.member(mid);
                if let ast::MemberKind::Method(fid) = &mem.kind
                    && let Some(types) = (mem.metadata.iter())
                        .find_map(|a| self.annotation_text(decl.unit, a, "Returns"))
                    && let Some(list) = self.annotated_list(class.library, &types)
                {
                    list_of.insert(fid.0, list);
                }
                let Some(js_name) = mem
                    .metadata
                    .iter()
                    .find_map(|a| self.ann_js_name(decl.unit, a))
                else {
                    continue;
                };
                match &mem.kind {
                    ast::MemberKind::Method(fid) => {
                        by_function.insert(fid.0, js_name);
                    }
                    ast::MemberKind::Field(_) => {
                        by_field.insert(mid.0, js_name);
                    }
                    ast::MemberKind::Constructor(_) => {}
                }
            }
            if by_function.is_empty() && by_field.is_empty() && list_of.is_empty() {
                continue;
            }
            for &fid in class
                .instance_members
                .values()
                .chain(class.static_members.values())
            {
                let f = self.program.function(fid);
                if let dartforge_elements::model::FunctionRef::Function { function, .. } = f.node {
                    if let Some(&list) = list_of.get(&function.0) {
                        lists.insert(fid.0, list);
                    }
                    if let Some(n) = by_function.get(&function.0) {
                        map.insert(fid.0, n.clone());
                        continue;
                    }
                }
                if let Some(v) = f.variable {
                    if let dartforge_elements::model::VariableRef::Field { member, .. } =
                        self.program.variable(v).node
                    {
                        if let Some(n) = by_field.get(&member.0) {
                            map.insert(fid.0, n.clone());
                        }
                    }
                }
            }
        }
        self.facts_mut().js_names = map;
        self.facts_mut().native_lists = lists;
    }

    /// The first class of `types`, the text of a `@Returns` of `library` (`A|B|Null`), if
    /// each one that it names is a list that the browser makes.
    fn annotated_list(&self, library: LibraryId, types: &str) -> Option<ClassId> {
        let mut first = None;
        for name in types.split('|').filter(|&n| n != "Null") {
            let sym = self.interner.lookup(name)?;
            let declared = self.program.library(library).declared.get(&sym)?;
            let Some(Element::Class(c)) = declared.getter else {
                return None;
            };
            if !self.is_subclass(c, self.js_indexing?) {
                return None;
            }
            first = first.or(Some(c));
        }
        first
    }

    /// Representation type of an extension type, with the arguments
    /// substituted: `JSArray<JSString>` → `_interceptors.JSArray<Object?>`,
    /// `JSString` → `String`, `JSObject` → `_interceptors.JSObject`. It is what
    /// the DDC uses in rti recipes (extension types are erased).
    pub fn erase_ext(&self, class: ClassId, args: &[Ty]) -> Option<Ty> {
        let rep = self.program.class(class).representation?;
        let v = &self.outline.variables[rep.0 as usize];
        let t = v.declared_type.or(v.inferred)?;
        let mut map = HashMap::default();
        for (p, a) in self
            .class_params
            .get(class.0 as usize)?
            .iter()
            .zip(args.iter())
        {
            map.insert(p.id, a.clone());
        }
        Some(self.ty_of(t).subst_prop(&map))
    }

    /// The type that `class<args>` written in the program denotes, in an
    /// annotation and in a type literal alike: an extension type is its
    /// representation, and `FutureOr` is a union, which the rti normalizes, not
    /// a class of its own. An interop type keeps its class, which the recipe
    /// erases (`interop_erasure`).
    pub fn denoted_type(&self, class: ClassId, args: Vec<Ty>) -> Ty {
        if self.program.class(class).kind == dartforge_elements::model::ClassKind::ExtensionType
            && !self.interop_ext_types.contains(&class)
        {
            return self.erase_ext(class, &args).unwrap_or(Ty::Dynamic);
        }
        if Some(class) == self.future_or {
            return Ty::FutureOr {
                arg: Box::new(args.into_iter().next().unwrap_or(Ty::Dynamic)),
                nullable: false,
            };
        }
        Ty::Iface {
            class,
            args,
            nullable: false,
        }
    }

    /// What the interop type `class<args>` is in the rti: an extension type is
    /// its representation, and a `@staticInterop` class is any JavaScript object
    /// (`StaticInteropClassEraser` of the SDK), so that `is` and `as` accept every
    /// one. `None` for the other classes, which have a recipe of their own.
    pub fn interop_erasure(&self, class: ClassId, args: &[Ty]) -> Option<Ty> {
        if self.interop_ext_types.contains(&class) {
            return self.erase_ext(class, args);
        }
        if self.is_static_interop_class(class) {
            return self.javascript_object.map(|class| Ty::Iface {
                class,
                args: Vec::new(),
                nullable: false,
            });
        }
        None
    }

    /// A class, not an extension type, with `@staticInterop`.
    pub fn is_static_interop_class(&self, class: ClassId) -> bool {
        (self.js_classes.get(&class)).is_some_and(|j| j.static_interop)
            && self.program.class(class).kind != ClassKind::ExtensionType
    }

    /// Reachability level of the class; without a filter, `Instantiated` (everything emitted).
    pub fn class_level(&self, c: ClassId) -> crate::filter::Level {
        self.filter
            .map_or(crate::filter::Level::Instantiated, |f| f.class_level(c))
    }

    /// `--legacy-browsers`: whoever writes an operator newer than ES2017
    /// (`??`, `??=`, `?.`, the spread of an object) writes its older form
    /// instead (`docs/JS-PRODUCAO.md`, "Navegadores antigos").
    pub fn legacy_browsers(&self) -> bool {
        self.filter.is_some_and(|f| f.legacy_browsers())
    }

    /// State of the function; without a filter, `Live`.
    /// The name a `LateError` message shows for the `late` variable `name`:
    /// in the production profile none, as `dart2js -O2` (`omitLateNames`)
    /// prints `Field '' has not been initialized.`
    /// (`docs/JS-PRODUCAO-TAMANHO.md` §13.5). `DARTFORGE_JSPROD_LATE_NAMES=0`
    /// keeps them; the development profile always keeps them.
    pub fn late_name<'n>(&self, name: &'n str) -> &'n str {
        if self.production()
            && self.filter.is_some_and(|f| f.omit_late_names())
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_NAMES")
                .is_none_or(|v| v != "0")
        {
            ""
        } else {
            name
        }
    }

    /// Production: no class of the program (SDK included) has an instance
    /// member `name` (method, getter, setter or field) and none but `Object`
    /// declares `noSuchMethod`. A dynamic call of `name` then always ends in
    /// `noSuchMethod`'s error on a Dart object, which is what the JavaScript
    /// `TypeError` of calling the missing property is to Dart code
    /// (`JSNoSuchMethodError`, a `NoSuchMethodError`); a JavaScript object
    /// with that method runs it, as `dart.dsend` does.
    pub fn unanswered_selector(&self, name: &str) -> bool {
        let (names, nsm) = self.member_names.get_or_init(|| {
            let mut names = HashSet::default();
            let mut nsm = false;
            let object = self.object;
            for c in &self.program.classes {
                for n in c
                    .instance_members
                    .keys()
                    .chain(c.shadowed_instance_members.iter().map(|(n, _)| n))
                {
                    names.insert(*n);
                }
            }
            // `JSNull` (the receiver of `null` tear-offs) declares the
            // default `noSuchMethod`, which throws like `Object`'s.
            let js_null = self
                .program
                .libraries
                .iter()
                .find(|l| l.uri == "dart:_interceptors")
                .and_then(|l| l.declared.get(&self.sym("JSNull")?)?.getter)
                .and_then(|e| match e {
                    Element::Class(c) => Some(c),
                    _ => None,
                });
            if let Some(sym) = self.sym("noSuchMethod") {
                for (i, c) in self.program.classes.iter().enumerate() {
                    let id = Some(ClassId(i as u32));
                    if id != object && id != js_null && c.instance_members.contains_key(&sym) {
                        nsm = true;
                    }
                }
            }
            (names, nsm)
        });
        if *nsm {
            return false;
        }
        let lookup = |n: &str| self.sym(n).is_some_and(|s| names.contains(&s));
        !lookup(name) && !lookup(&format!("{name}=")) && !lookup(&format!("{name}_="))
    }

    /// The production profile's emission choices that are not pruning
    /// ([`crate::filter::Liveness::production`]).
    pub fn production(&self) -> bool {
        self.filter.is_some_and(|f| f.production())
    }

    /// The development profile: neither the filter of production nor its SDK.
    pub fn development(&self) -> bool {
        !self.production() && self.sdk.is_none()
    }

    pub fn fn_state(&self, f: FunctionElementId) -> crate::filter::State {
        self.filter
            .map_or(crate::filter::State::Live, |x| x.function(f))
    }

    /// State of the variable; without a filter, `Live`.
    pub fn var_state(&self, v: VariableId) -> crate::filter::State {
        self.filter
            .map_or(crate::filter::State::Live, |x| x.variable(v))
    }

    /// The classes that declare each instance member name (the same for all
    /// the contexts of an emission).
    /// The values the program stores in its fields (`crate::field_writes`).
    pub(crate) fn field_writes(&self) -> &crate::field_writes::Writes {
        self.emission
            .field_writes
            .get_or_init(|| crate::field_writes::Writes::compute(self))
    }

    /// The `late` fields that every constructor sets before the object can
    /// be seen (`crate::late_once`).
    pub(crate) fn late_once(&self) -> &rustc_hash::FxHashSet<VariableId> {
        self.emission
            .late_once
            .get_or_init(|| crate::late_once::compute(self))
    }

    /// The program reads the static function `f` as a value (`crate::checks`).
    pub(crate) fn torn_off(&self, f: FunctionElementId) -> bool {
        self.emission
            .torn_off
            .get_or_init(|| crate::checks::torn_off(self))
            .contains(&f)
    }

    /// What the emission asks about the whole `unit`.
    pub(crate) fn unit_facts(&self, unit: UnitId) -> &crate::body::UnitFacts {
        let units = self.emission.unit_facts.get_or_init(|| {
            (0..self.program.units.len())
                .map(|_| std::sync::OnceLock::new())
                .collect()
        });
        units[unit.0 as usize]
            .get_or_init(|| crate::body::UnitFacts::new(&self.program.unit(unit).ast))
    }

    /// The inherited setters that a class of the program checks before
    /// calling them ([`crate::own_sdk::SetterStub`]).
    pub(crate) fn setter_stubs(&self) -> &crate::own_sdk::SetterStubs {
        self.emission
            .setter_stubs
            .get_or_init(|| crate::own_sdk::compute_setter_stubs(self))
    }

    /// The classes that declare each instance member. Not the extension types, whose
    /// members are static calls and override nothing.
    pub(crate) fn member_declarers(&self) -> &HashMap<SymbolId, Vec<ClassId>> {
        self.emission.member_declarers.get_or_init(|| {
            let mut map: HashMap<SymbolId, Vec<ClassId>> = HashMap::default();
            for (i, class) in self.program.classes.iter().enumerate() {
                if class.kind == ClassKind::ExtensionType {
                    continue;
                }
                for &member in class.instance_members.keys() {
                    map.entry(member).or_default().push(ClassId(i as u32));
                }
            }
            map
        })
    }

    /// The classes with a `noSuchMethod` of their own ([`Ctx::has_user_nsm`]).
    pub(crate) fn user_nsm_classes(&self) -> &[ClassId] {
        self.emission.user_nsm_classes.get_or_init(|| {
            (0..self.program.classes.len() as u32)
                .map(ClassId)
                .filter(|&k| self.has_user_nsm(k))
                .collect()
        })
    }

    /// What the optimizing pipeline knows of the program (`crate::ssa`).
    pub(crate) fn ssa_program(&self) -> Option<&crate::ssa::Program> {
        self.emission
            .ssa_program
            .get_or_init(|| crate::ssa::Program::new(self))
            .as_ref()
    }

    /// The memo of `accessor_inline::single_target`, shared by the contexts
    /// of an emission.
    pub(crate) fn single_targets(
        &self,
    ) -> &std::sync::Mutex<HashMap<(ClassId, ClassId, SymbolId), bool>> {
        &self.emission.single_targets
    }

    pub(crate) fn field_holders(&self) -> &crate::field_holders::Memo {
        &self.emission.field_holders
    }

    /// Every class that `k` extends, mixes in, implements or is `on`
    /// (transitively, without `k`), sorted: the class graph only, the same
    /// for all the contexts of an emission.
    pub(crate) fn class_supers(&self, k: ClassId) -> &[ClassId] {
        let all = self.emission.class_supers.get_or_init(|| {
            let n = self.program.classes.len();
            let mut done: Vec<Option<Box<[ClassId]>>> = vec![None; n];
            fn visit(
                program: &Program,
                k: usize,
                done: &mut Vec<Option<Box<[ClassId]>>>,
                active: &mut Vec<bool>,
            ) {
                if done[k].is_some() || active[k] {
                    return;
                }
                active[k] = true;
                let c = &program.classes[k];
                let direct: Vec<ClassId> = c
                    .supertype_class
                    .iter()
                    .chain(&c.mixin_classes)
                    .chain(&c.interface_classes)
                    .chain(&c.on_classes)
                    .copied()
                    .collect();
                let mut set: HashSet<ClassId> = HashSet::default();
                for d in direct {
                    set.insert(d);
                    visit(program, d.0 as usize, done, active);
                    if let Some(more) = &done[d.0 as usize] {
                        set.extend(more.iter().copied());
                    }
                }
                set.remove(&ClassId(k as u32));
                let mut v: Vec<ClassId> = set.into_iter().collect();
                v.sort_unstable_by_key(|c| c.0);
                done[k] = Some(v.into_boxed_slice());
                active[k] = false;
            }
            let mut active = vec![false; n];
            for k in 0..n {
                visit(self.program, k, &mut done, &mut active);
            }
            done.into_iter().map(Option::unwrap_or_default).collect()
        });
        &all[k.0 as usize]
    }

    /// Every class that has `c` in its [`Self::class_supers`], sorted.
    pub(crate) fn class_subs(&self, c: ClassId) -> &[ClassId] {
        let all = self.emission.class_subs.get_or_init(|| {
            let n = self.program.classes.len();
            let mut subs = vec![Vec::new(); n];
            for k in (0..n as u32).map(ClassId) {
                for s in self.class_supers(k) {
                    subs[s.0 as usize].push(k);
                }
            }
            subs
        });
        &all[c.0 as usize]
    }

    pub(crate) fn super_parameter_table(&self) -> &crate::super_parameters::OwnTable {
        &self.emission.super_parameter_table
    }

    /// Dynamic Object forwarding cannot implement a lexical super selection.
    /// Include SDK patch bodies and field initializers, where late closures
    /// need not have a separate function element. Dead declarations do not
    /// disable the optimization for the rest of the program.
    pub(crate) fn has_live_super_to_string(&self) -> bool {
        use dartforge_elements::model::{FunctionRef, VariableRef};
        *self.emission.live_super_to_string.get_or_init(|| {
            let candidates: Vec<Vec<dartforge_diagnostics::Span>> = self
                .program
                .units
                .iter()
                .map(|unit| {
                    unit.ast
                        .exprs
                        .iter()
                        .filter_map(|expr| {
                            let ast::ExprKind::Property { target, name, .. } = &expr.kind else {
                                return None;
                            };
                            if self.name(name.sym) != "toString" {
                                return None;
                            }
                            let mut target = *target;
                            while let ast::ExprKind::Parenthesized(inner) =
                                unit.ast.expr(target).kind
                            {
                                target = inner;
                            }
                            matches!(unit.ast.expr(target).kind, ast::ExprKind::Super)
                                .then_some(expr.span)
                        })
                        .collect()
                })
                .collect();
            let contains = |unit: UnitId, span: dartforge_diagnostics::Span| {
                candidates[unit.0 as usize]
                    .iter()
                    .any(|expr| span.start <= expr.start && expr.end <= span.end)
            };
            for (i, function) in self.program.functions.iter().enumerate() {
                if self.fn_state(FunctionElementId(i as u32)) != crate::filter::State::Live {
                    continue;
                }
                let function = function
                    .patched_by
                    .map_or(function, |f| self.program.function(f));
                let live = match function.node {
                    FunctionRef::Function { unit, function } => {
                        contains(unit, self.program.unit(unit).ast.function(function).span)
                    }
                    FunctionRef::Constructor { unit, member } => {
                        contains(unit, self.program.unit(unit).ast.member(member).span)
                    }
                    FunctionRef::None => false,
                };
                if live {
                    return true;
                }
            }
            for (i, variable) in self.program.variables.iter().enumerate() {
                // Instance fields are reached through their accessors or
                // constructor, rather than the world's static-variable set.
                let instance_initializer = !variable.static_
                    && variable
                        .class
                        .is_some_and(|c| self.class_level(c) != crate::filter::Level::Dead)
                    && (!variable.late
                        || [variable.getter, variable.setter]
                            .into_iter()
                            .flatten()
                            .any(|f| self.fn_state(f) != crate::filter::State::Dead));
                if !instance_initializer
                    && self.var_state(VariableId(i as u32)) == crate::filter::State::Dead
                {
                    continue;
                }
                let (unit, list, index) = match variable.node {
                    VariableRef::TopLevel { unit, decl, index } => {
                        let ast::DeclKind::Variables(list) =
                            &self.program.unit(unit).ast.decl(decl).kind
                        else {
                            continue;
                        };
                        (unit, list, index)
                    }
                    VariableRef::Field {
                        unit,
                        member,
                        index,
                    } => {
                        let ast::MemberKind::Field(list) =
                            &self.program.unit(unit).ast.member(member).kind
                        else {
                            continue;
                        };
                        (unit, list, index)
                    }
                    _ => continue,
                };
                if list.variables[index]
                    .initializer
                    .is_some_and(|expr| contains(unit, self.program.unit(unit).ast.expr(expr).span))
                {
                    return true;
                }
            }
            false
        })
    }

    /// Name invoked somewhere or retained by the implicit callable protocol.
    /// Without a filter, every name is live.
    pub fn selector_live(&self, name: &str) -> bool {
        // The world retains `call` bodies without an explicit selector. Their
        // noSuchMethod and covariance forwarders must follow the same rule.
        name == "call" || self.filter.is_none_or(|x| x.selector(name))
    }

    /// Name written somewhere (`x.name = v`); without a filter, always.
    pub fn write_selector(&self, base_name: &str) -> bool {
        self.filter.is_none_or(|x| x.write_selector(base_name))
    }

    /// Static tearoff of the referenced constructor; without a filter, always.
    pub fn tearoff_live(&self, f: FunctionElementId) -> bool {
        self.filter.is_none_or(|x| x.tearoff_ctor(f))
    }

    /// The signature entry of the member `name` is emitted ([`crate::filter::Liveness::signature`]).
    pub fn signature_live(&self, name: &str) -> bool {
        self.filter.is_none_or(|x| x.signature(name))
    }

    /// The `dartx` signature entry of the member `name` of a Dart class
    /// outside every native chain is emitted
    /// ([`crate::filter::Liveness::symbol_signature`]).
    pub fn symbol_signature_live(&self, name: &str) -> bool {
        self.filter.is_none_or(|x| x.symbol_signature(name))
    }

    /// Label of a pruned element for the *stub* (`dart_podado("…")`).
    pub fn pruned_label(&self, lib: LibraryId, class: Option<ClassId>, name: &str) -> String {
        let uri = &self.program.library(lib).uri;
        match class {
            Some(c) => format!("{uri}::{}.{name}", self.class_name(c)),
            None => format!("{uri}::{name}"),
        }
    }

    pub fn is_js_class(&self, c: ClassId) -> bool {
        self.js_classes.contains_key(&c)
    }

    /// `external` interop member (the DDC's `isJsMember`): outside the SDK (or
    /// in [`Facts::sdk_interop_lib`], without a patch), with `@JS` on the
    /// member itself, on the class or (top-level) on the library.
    pub fn is_js_member(&self, fid: FunctionElementId) -> bool {
        let f = self.program.function(fid);
        if !f.external || !self.follows_interop_rules(f.library) {
            return false;
        }
        if self.sdk_interop_lib == Some(f.library) && f.patched_by.is_some() {
            return false;
        }
        if self.fn_js.contains_key(&fid) || f.variable.is_some_and(|v| self.var_js.contains_key(&v))
        {
            return true;
        }
        if self.interop_extension_member(fid).is_some() {
            return true;
        }
        match f.class {
            Some(c) => self.js_classes.contains_key(&c),
            None => self.js_libs.contains_key(&f.library),
        }
    }

    /// JS property name of an `external` instance member of an `extension`
    /// (`extension SafeElement on Element { @JS('innerHTML') external String
    /// get innerHtml; }`): `@JS('x')` or the Dart name. The CFE only accepts
    /// such members on interop types, and its `JsUtilOptimizer` lowers them to
    /// a direct property access, call or write on the receiver
    /// (`js_util.getProperty`/`callMethod`/`setProperty`); the extension has
    /// no `Ext|get#m` function for them.
    pub fn interop_extension_member(&self, fid: FunctionElementId) -> Option<String> {
        let f = self.program.function(fid);
        if !f.external || f.static_ || f.extension.is_none() {
            return None;
        }
        if self.libs[f.library.0 as usize].is_sdk {
            // `dart:js_interop`'s `@JS('call') external callAsFunction(…)` has
            // no patch: like the CFE, every call becomes `f.call(…)`.
            return self
                .fn_js
                .get(&fid)
                .cloned()
                .flatten()
                .filter(|n| !n.is_empty());
        }
        let name = self.name(f.name).trim_end_matches("_=");
        Some(self.js_interop_member_name(&MemberKind::Method(fid), name))
    }

    pub fn is_js_var(&self, vid: VariableId) -> bool {
        let v = self.program.variable(vid);
        if !v.external || !self.follows_interop_rules(v.library) {
            return false;
        }
        if self.var_js.contains_key(&vid) || (v.extension.is_some() && !v.static_) {
            return true;
        }
        match v.class {
            Some(c) => self.js_classes.contains_key(&c),
            None => self.js_libs.contains_key(&v.library),
        }
    }

    pub fn is_js_member_kind(&self, mk: &MemberKind) -> bool {
        match *mk {
            MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f) => {
                self.is_js_member(f)
            }
            MemberKind::Field(v) => self.is_js_var(v),
        }
    }

    /// The declared type an interop read or call of `mk` is cast to, when the
    /// result is checked: an `external` member of `dart:js_interop`'s kind
    /// (an extension type over a JS type, a `@staticInterop` class or an
    /// extension on one, or a top-level member whose `@JS`, or its library's,
    /// is `dart:js_interop`'s). The CFE lowers each to a dynamic property read
    /// or call followed by an implicit downcast to the declared type, so
    /// `dart2js` and the DDC throw at the boundary when the JavaScript value is
    /// not of that type (`external String get name` given `5` or
    /// `undefined`). Omitted with the implicit downcasts (`-O3` up), as in
    /// `dart2js`. `None` for `package:js`'s classes (only
    /// [`Self::js_null_checkable`]), setters, top types and, without the
    /// type of the use ([`Self::js_checked_result_at`]), types with type
    /// parameters.
    pub fn js_checked_result(&self, mk: &MemberKind) -> Option<Ty> {
        self.js_checked_result_at(mk, None)
    }

    /// [`Self::js_checked_result`] at a use whose result type is `inst`: a
    /// declared type with type parameters (`external T get x` of a generic
    /// extension type, `external T f<T extends JSAny?>()`) is checked against
    /// the instantiated one, as `dart2js` and the DDC do (the CFE's downcast
    /// is to the substituted type). Inside generic code `inst` still names
    /// the type parameters of the enclosing function or class, and the cast
    /// reads them at run time (the reified `T`), as both do too.
    pub fn js_checked_result_at(&self, mk: &MemberKind, inst: Option<&Ty>) -> Option<Ty> {
        if !self.is_js_member_kind(mk) {
            return None;
        }
        let (class, extension, library, ty, top_level) = match *mk {
            MemberKind::Method(f) | MemberKind::Getter(f) => {
                let fe = self.program.function(f);
                if matches!(
                    fe.kind,
                    FunctionKind::Constructor
                        | FunctionKind::SyntheticConstructor
                        | FunctionKind::Setter
                ) || fe.factory
                {
                    return None;
                }
                let ty = self.ty_of(self.outline.functions[f.0 as usize].return_type);
                let top_level = fe.class.is_none()
                    && fe.extension.is_none()
                    && self.js_interop_fns.contains(&f);
                (fe.class, fe.extension, fe.library, ty, top_level)
            }
            MemberKind::Field(v) => {
                let var = self.program.variable(v);
                let top_level = var.class.is_none() && self.js_interop_vars.contains(&v);
                (
                    var.class,
                    var.extension,
                    var.library,
                    self.var_ty(v),
                    top_level,
                )
            }
            MemberKind::Setter(_) => return None,
        };
        let lowered = match class {
            Some(c) => {
                self.program.class(c).kind == ClassKind::ExtensionType
                    || self.js_classes.get(&c).is_some_and(|j| j.static_interop)
            }
            None => extension.is_some() || top_level || self.js_interop_libs.contains(&library),
        };
        let ty = match inst {
            _ if !ty.mentions_params() => ty,
            Some(t) => t.clone(),
            None => return None,
        };
        (lowered && !self.erases_to_top(&ty)).then_some(ty)
    }

    /// `t` is a top type once its extension types are erased, so that every
    /// value passes a cast to it: `JSAny?` is `Object?`.
    fn erases_to_top(&self, t: &Ty) -> bool {
        match t {
            Ty::Dynamic | Ty::Void => true,
            Ty::Iface {
                class,
                args,
                nullable,
            } if self.program.class(*class).kind == ClassKind::ExtensionType => {
                self.erase_ext(*class, args).is_some_and(|rep| {
                    self.erases_to_top(&rep.with_nullable(*nullable || rep.is_nullable()))
                })
            }
            Ty::Iface {
                class,
                nullable: true,
                ..
            } => Some(*class) == self.object,
            _ => false,
        }
    }

    /// `_isNullCheckableJsInterop`: an interop member (not `@staticInterop`)
    /// whose type (return or getter) is non-nullable. Never from `-O3` up,
    /// as `dart2js`'s `nativeNullAssertions`.
    pub fn js_null_checkable(&self, mk: &MemberKind) -> bool {
        if !self.is_js_member_kind(mk) || self.filter.is_some_and(|f| f.omit_implicit_checks()) {
            return false;
        }
        let class = match *mk {
            MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f) => {
                self.program.function(f).class
            }
            MemberKind::Field(v) => self.program.variable(v).class,
        };
        if class
            .and_then(|c| self.js_classes.get(&c))
            .is_some_and(|j| j.static_interop)
        {
            return false;
        }
        let ty = match *mk {
            MemberKind::Method(f) | MemberKind::Getter(f) => {
                self.ty_of(self.outline.functions[f.0 as usize].return_type)
            }
            MemberKind::Setter(_) => return false,
            MemberKind::Field(v) => self.var_ty(v),
        };
        !ty.is_nullable()
    }

    /// `dart.global.<library prefix>.<parts>` (`_emitJSInteropForGlobal`).
    pub fn js_global(&self, lib: LibraryId, name: &str) -> String {
        let mut full = String::new();
        if let Some(Some(p)) = self.js_libs.get(&lib) {
            full.push_str(p);
            full.push('.');
        }
        full.push_str(name);
        let mut out = String::from("dart.global");
        for part in full.split('.') {
            out.push_str(&js::prop_access(part));
        }
        out
    }

    /// Global JS name of an interop class (`_jsNameWithoutGlobal`).
    pub fn js_class_global(&self, c: ClassId) -> String {
        let class = self.program.class(c);
        let name = self
            .js_classes
            .get(&c)
            .and_then(|j| j.name.clone())
            .unwrap_or_else(|| self.name(class.name).to_string());
        self.js_global(class.library, &name)
    }

    /// JS name of an `external` interop member: `@JS('x')` or the Dart name,
    /// without the `JS$` that `package:js` escapes names with (dart2js keeps
    /// it in a static member of a class). It can be a path (`@JS('a.b')`), from
    /// the global object or from the receiver; a member of `dart:js_interop`'s
    /// kind only has the last name of it in dart2js 3.6.2, and all in 3.14.
    pub fn js_interop_member_name(&self, mk: &MemberKind, dart_name: &str) -> String {
        let (explicit, class, extension, lib, modern, static_) = match *mk {
            MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f) => {
                let fe = self.program.function(f);
                if let Some(v) = fe.variable {
                    return self.js_interop_member_name(&MemberKind::Field(v), dart_name);
                }
                (
                    self.fn_js.get(&f),
                    fe.class,
                    fe.extension,
                    fe.library,
                    self.js_interop_fns.contains(&f),
                    fe.static_,
                )
            }
            MemberKind::Field(v) => {
                let var = self.program.variable(v);
                (
                    self.var_js.get(&v),
                    var.class,
                    var.extension,
                    var.library,
                    self.js_interop_vars.contains(&v),
                    var.static_,
                )
            }
        };
        let top_level = class.is_none() && extension.is_none();
        let legacy = if top_level {
            !modern && !self.js_interop_libs.contains(&lib)
        } else {
            class.is_some_and(|c| self.is_legacy_js_class(c))
        };
        let path = top_level
            || legacy
            || self
                .program
                .platform_since(dartforge_frontend::LanguageVersion::DART_3_14);
        match explicit {
            Some(Some(name)) if path => name.as_str(),
            Some(Some(name)) => name.rsplit('.').next().unwrap_or(name),
            _ if legacy && !static_ => js::legacy_name(dart_name),
            _ => dart_name,
        }
        .to_string()
    }

    /// Global reference of an `external` static member of an interop class, or
    /// of an interop top-level function/variable.
    pub fn js_static_ref(
        &self,
        class: Option<ClassId>,
        lib: LibraryId,
        mk: &MemberKind,
        dart_name: &str,
    ) -> String {
        let member = self.js_interop_member_name(mk, dart_name);
        match class {
            Some(c) => format!("{}{}", self.js_class_global(c), js::path_access(&member)),
            None => self.js_global(lib, &member),
        }
    }

    /// Module granularity (docs/EMISSAO-DDC.md): project libraries → one
    /// module per library; pub cache packages → one module per package
    /// (`packages/<name>.js`). Import cycles between modules are merged into
    /// the module of the first library (classes in a cycle need a single order).
    fn compute_groups(&mut self) {
        let n = self.program.libraries.len();
        let is_user =
            |i: usize, s: &Self| !s.libs[i].is_sdk && !s.program.libraries[i].units.is_empty();
        // 1. Initial module of each library.
        let mut key_of: Vec<Option<String>> = vec![None; n];
        for (i, module_key) in key_of.iter_mut().enumerate() {
            if !is_user(i, self) {
                continue;
            }
            let lib = &self.program.libraries[i];
            let in_pub_cache = lib
                .units
                .first()
                .and_then(|u| self.program.unit(*u).path.as_ref())
                .map(|p| {
                    let s = p.to_string_lossy().replace('\\', "/").to_lowercase();
                    s.contains("/pub/cache/")
                        || s.contains("/.pub-cache/")
                        || s.contains("/hosted/pub.dev/")
                })
                .unwrap_or(false);
            let key = match lib.uri.strip_prefix("package:") {
                Some(rest) if in_pub_cache => {
                    let pkg = rest.split('/').next().unwrap_or(rest);
                    format!("packages/{pkg}.js")
                }
                _ => self.libs[i].module_path.clone(),
            };
            self.facts_mut().libs[i].module_path = key.clone();
            *module_key = Some(key);
        }
        // 2. Module graph.
        let mut keys: Vec<String> = Vec::new();
        let mut index_of: HashMap<String, usize> = HashMap::default();
        for k in key_of.iter().flatten() {
            if !index_of.contains_key(k) {
                index_of.insert(k.clone(), keys.len());
                keys.push(k.clone());
            }
        }
        let m = keys.len();
        let mut edges: Vec<Vec<usize>> = vec![Vec::new(); m];
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); m];
        for i in 0..n {
            let Some(k) = &key_of[i] else { continue };
            let a = index_of[k];
            members[a].push(i);
            let lib = &self.program.libraries[i];
            for j in lib
                .imports
                .iter()
                .map(|x| x.library.0 as usize)
                .chain(lib.exports.iter().map(|x| x.library.0 as usize))
            {
                if let Some(kj) = &key_of[j] {
                    let b = index_of[kj];
                    if b != a && !edges[a].contains(&b) {
                        edges[a].push(b);
                    }
                }
            }
        }
        // 3. Iterative Tarjan over the modules.
        let mut index = vec![usize::MAX; m];
        let mut low = vec![0usize; m];
        let mut on_stack = vec![false; m];
        let mut stack: Vec<usize> = Vec::new();
        let mut next_index = 0usize;
        let mut sccs: Vec<Vec<usize>> = Vec::new();
        for start in 0..m {
            if index[start] != usize::MAX {
                continue;
            }
            let mut call: Vec<(usize, usize)> = vec![(start, 0)];
            index[start] = next_index;
            low[start] = next_index;
            next_index += 1;
            stack.push(start);
            on_stack[start] = true;
            while let Some(&mut (v, ref mut ei)) = call.last_mut() {
                if *ei < edges[v].len() {
                    let w = edges[v][*ei];
                    *ei += 1;
                    if index[w] == usize::MAX {
                        index[w] = next_index;
                        low[w] = next_index;
                        next_index += 1;
                        stack.push(w);
                        on_stack[w] = true;
                        call.push((w, 0));
                    } else if on_stack[w] {
                        low[v] = low[v].min(index[w]);
                    }
                } else {
                    call.pop();
                    if let Some(&(u, _)) = call.last() {
                        low[u] = low[u].min(low[v]);
                    }
                    if low[v] == index[v] {
                        let mut comp = Vec::new();
                        while let Some(w) = stack.pop() {
                            on_stack[w] = false;
                            comp.push(w);
                            if w == v {
                                break;
                            }
                        }
                        sccs.push(comp);
                    }
                }
            }
        }
        // 4. Final groups: the libraries of each component, sorted by id.
        for comp in sccs {
            let mut libs: Vec<usize> = comp
                .iter()
                .flat_map(|&mi| members[mi].iter().copied())
                .collect();
            libs.sort();
            if libs.len() < 2 {
                continue;
            }
            // Path: that of the first library's module (package → `packages/x.js`).
            let path = key_of[libs[0]].clone().unwrap();
            let group: Vec<LibraryId> = libs.iter().map(|&i| LibraryId(i as u32)).collect();
            for &i in &libs {
                self.facts_mut().libs[i].module_path = path.clone();
                self.facts_mut().groups.insert(i as u32, group.clone());
            }
        }
    }

    fn compute_hierarchy(&mut self) {
        let n = self.program.classes.len();
        let mut supers = Vec::with_capacity(n);
        let mut params = Vec::with_capacity(n);
        for i in 0..n {
            let data = &self.outline.classes[i];
            let mut ps = Vec::new();
            for &pid in data.type_params.iter() {
                ps.push(self.ty_param_of(pid));
            }
            params.push(ps);
            let mut s = Vec::new();
            if let Some(t) = data.supertype {
                s.push(self.ty_of(t));
            } else if self.program.classes[i].kind == ClassKind::Enum {
                if let Some(e) = self.underscore_enum {
                    s.push(Ty::iface(e));
                }
            }
            for &t in data.mixins.iter() {
                s.push(self.ty_of(t));
            }
            for &t in data.interfaces.iter() {
                s.push(self.ty_of(t));
            }
            for &t in data.on.iter() {
                s.push(self.ty_of(t));
            }
            supers.push(s);
        }
        self.facts_mut().class_supers = supers;
        self.facts_mut().class_params = params;
    }

    fn compute_ext_set(&mut self, find_lib: impl Fn(&str) -> Option<LibraryId>) {
        let mut natives = Vec::new();
        // `@Native` classes of the SDK: interceptors, typed data and the web
        // libraries (in the DDC with null safety the native members of
        // `dart:html` are symbolized too, with `checkNativeNonNull`).
        for lib_uri in [
            "dart:_interceptors",
            "dart:_native_typed_data",
            "dart:html",
            "dart:indexed_db",
            "dart:svg",
            "dart:web_audio",
            "dart:web_gl",
        ] {
            if let Some(lib) = find_lib(lib_uri) {
                for (i, c) in self.program.classes.iter().enumerate() {
                    if c.library == lib && self.has_native_annotation(ClassId(i as u32)) {
                        natives.push(ClassId(i as u32));
                    }
                }
            }
        }
        for c in [self.int_, self.double_, self.bool_, self.string_]
            .into_iter()
            .flatten()
        {
            natives.push(c);
        }
        let mut extensible: Vec<ClassId> = Vec::new();
        if let Some(f) = self.function_ {
            extensible.push(f);
        }
        for (lib, names) in [
            ("dart:core", &["Comparable", "Map"][..]),
            ("dart:collection", &["ListBase", "MapBase"][..]),
            ("dart:math", &["Rectangle"][..]),
        ] {
            if let Some(l) = find_lib(lib) {
                for n in names {
                    if let Some(sym) = self.interner.lookup(n) {
                        if let Some(Element::Class(c)) = self
                            .program
                            .library(l)
                            .declared
                            .get(&sym)
                            .and_then(|b| b.getter)
                        {
                            extensible.push(c);
                        }
                    }
                }
            }
        }
        let mut ext_set = HashSet::default();
        let mut native_set = HashSet::default();
        let mut queue: Vec<ClassId> = Vec::new();
        for c in natives {
            native_set.insert(c);
            ext_set.insert(c);
            queue.push(c);
        }
        for c in extensible {
            ext_set.insert(c);
            queue.push(c);
        }
        while let Some(c) = queue.pop() {
            for s in &self.class_supers[c.0 as usize] {
                if let Some(sc) = s.class() {
                    if Some(sc) == self.object {
                        continue;
                    }
                    if ext_set.insert(sc) {
                        queue.push(sc);
                    }
                }
            }
        }
        if let Some(o) = self.object {
            ext_set.insert(o);
        }
        let uri = |c: ClassId| self.program.library(self.lib_of_class(c)).uri.as_str();
        let mut native_interfaces = HashSet::default();
        let mut queue: Vec<ClassId> = (native_set.iter().copied())
            .filter(|&c| {
                Some(c) == self.js_array
                    || uri(c) == "dart:_native_typed_data"
                    || self.is_web_library(self.lib_of_class(c))
            })
            .collect();
        let mut seen: HashSet<ClassId> = queue.iter().copied().collect();
        while let Some(c) = queue.pop() {
            if Some(c) != self.object
                && uri(c) != "dart:_interceptors"
                && !self.is_web_library(self.lib_of_class(c))
            {
                native_interfaces.insert(c);
            }
            for s in &self.class_supers[c.0 as usize] {
                if let Some(s) = s.class()
                    && seen.insert(s)
                {
                    queue.push(s);
                }
            }
        }
        self.facts_mut().native_interfaces = native_interfaces;
        self.facts_mut().ext_set = ext_set;
        self.facts_mut().native_set = native_set;
    }

    pub(crate) fn native_tags(&self, c: ClassId) -> Option<Vec<String>> {
        let decl = self.program.class(c).decl?;
        let d = self.program.unit(decl.unit).ast.decl(decl.decl);
        let names = d.metadata.iter().find_map(|a| {
            if self.ann_is(a, "Native") || self.ann_is(a, "JsPeerInterface") {
                crate::own_sdk::annotation_text(self, decl.unit, a)
            } else {
                None
            }
        })?;
        Some(
            names
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.starts_with('!'))
                .map(str::to_owned)
                .collect(),
        )
    }

    pub(crate) fn js_class_static_ref(
        &self,
        c: ClassId,
        mk: MemberKind,
        name: &str,
    ) -> Option<String> {
        if self.is_js_class(c) && self.is_js_member_kind(&mk) {
            return Some(self.js_static_ref(Some(c), self.lib_of_class(c), &mk, name));
        }
        self.native_static_ref(c, mk, name)
    }

    /// Static native members live on the peer, not the Dart class.
    fn native_static_ref(&self, c: ClassId, mk: MemberKind, name: &str) -> Option<String> {
        if !self.native_set.contains(&c) || !self.is_web_library(self.lib_of_class(c)) {
            return None;
        }
        let fid = match mk {
            MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f) => f,
            MemberKind::Field(v) => self.program.variable(v).getter?,
        };
        let f = self.program.function(fid);
        if !f.static_
            || f.patched_by.is_some()
            || !(self.has_native_body(fid) || crate::own_sdk::external_without_body(self, fid))
        {
            return None;
        }
        let tags = self.native_tags(c)?;
        let peer = tags.first()?;
        let member = self.js_names.get(&fid.0).map_or(name, String::as_str);
        // Production renames properties; a string key keeps its spelling.
        let access = |key: &str| {
            if self.production() {
                format!("[{}]", js::string_literal(key))
            } else {
                js::prop_access(key)
            }
        };
        Some(format!("dart.global{}{}", access(peer), access(member)))
    }

    fn has_native_annotation(&self, c: ClassId) -> bool {
        let class = self.program.class(c);
        let Some(decl) = class.decl else { return false };
        let unit = self.program.unit(decl.unit);
        let d = unit.ast.decl(decl.decl);
        d.metadata.iter().any(|a| {
            let n = a
                .name
                .first()
                .map(|n| self.interner.resolve(n.sym))
                .unwrap_or("");
            n == "Native" || n == "JsPeerInterface"
        })
    }

    // -----------------------------------------------------------------------
    // Type conversion
    // -----------------------------------------------------------------------

    pub fn ty_param_of(&self, pid: TypeParamId) -> TyParam {
        let data = self.table.param(pid);
        let bound = self.ty_of(data.bound);
        let name = self.interner.resolve(data.name).to_string();
        self.set_bound(pid.0, bound.clone());
        self.param_names.borrow_mut().insert(pid.0, name.clone());
        TyParam {
            id: pid.0,
            name,
            bound: Box::new(bound),
        }
    }

    pub fn ty_of(&self, id: TypeId) -> Ty {
        match self.table.get(id) {
            Type::Dynamic => Ty::Dynamic,
            Type::Void => Ty::Void,
            Type::Never => Ty::Never,
            Type::Null => Ty::Null,
            Type::Interface {
                class,
                args,
                nullable,
            } => {
                // Raw type coming from the table (`Caixa` for `Caixa<dynamic>`):
                // complete the arity here, at the single entry point, so that
                // recipes, rti rules, substitutions and member lookup always
                // see the same shape (see `args_at_arity`).
                let args: Vec<Ty> = args.iter().map(|a| self.ty_of(*a)).collect();
                let args = self.args_at_arity(*class, &args).into_owned();
                Ty::Iface {
                    class: *class,
                    args,
                    nullable: *nullable,
                }
            }
            Type::Function {
                type_params,
                ret,
                positional,
                optional,
                named,
                nullable,
            } => Ty::Fn {
                type_params: type_params.iter().map(|p| self.ty_param_of(*p)).collect(),
                ret: Box::new(self.ty_of(*ret)),
                pos: positional.iter().map(|a| self.ty_of(*a)).collect(),
                opt: optional.iter().map(|a| self.ty_of(*a)).collect(),
                named: {
                    let mut v: Vec<(String, Ty, bool)> = named
                        .iter()
                        .map(|(n, t, r)| {
                            (self.interner.resolve(*n).to_string(), self.ty_of(*t), *r)
                        })
                        .collect();
                    v.sort_by(|a, b| a.0.cmp(&b.0));
                    v
                },
                nullable: *nullable,
            },
            Type::Record {
                positional,
                named,
                nullable,
            } => {
                let mut named: Vec<(String, Ty)> = named
                    .iter()
                    .map(|(n, t)| (self.interner.resolve(*n).to_string(), self.ty_of(*t)))
                    .collect();
                named.sort_by(|a, b| a.0.cmp(&b.0));
                Ty::Record {
                    pos: positional.iter().map(|a| self.ty_of(*a)).collect(),
                    named,
                    nullable: *nullable,
                }
            }
            Type::TypeParameter { param, nullable } => {
                let data = self.table.param(*param);
                let name = self.interner.resolve(data.name).to_string();
                if !self.param_bounds.borrow().contains_key(&param.0)
                    && !self.facts.declared_bounds.contains_key(&param.0)
                {
                    // Register the bound (avoiding infinite recursion on F-bounds).
                    self.set_bound(param.0, Ty::Dynamic);
                    let b = self.ty_of(data.bound);
                    self.set_bound(param.0, b);
                    self.param_names.borrow_mut().insert(param.0, name.clone());
                }
                Ty::Param {
                    id: param.0,
                    name,
                    nullable: *nullable,
                }
            }
            Type::FutureOr { arg, nullable } => Ty::FutureOr {
                arg: Box::new(self.ty_of(*arg)),
                nullable: *nullable,
            },
            // `X & B` (type variable promotion, only in inference): at runtime
            // it is the variable `X` itself.
            Type::Intersection {
                param, nullable, ..
            } => {
                let p = *param;
                let t = self.table.intern_lookup(Type::TypeParameter {
                    param: p,
                    nullable: false,
                });
                match t {
                    Some(t) if *nullable => self.ty_of(t).with_nullable(true),
                    Some(t) => self.ty_of(t),
                    None => Ty::Dynamic,
                }
            }
            Type::ExtensionType {
                decl,
                args,
                nullable,
            } => {
                // Interop (`@JS`): keep the type, so that the `external`
                // members become properties of the JS object; the others are
                // erased to the representation type.
                if self.interop_ext_types.contains(decl) {
                    let args: Vec<Ty> = args.iter().map(|a| self.ty_of(*a)).collect();
                    let args = self.args_at_arity(*decl, &args).into_owned();
                    return Ty::Iface {
                        class: *decl,
                        args,
                        nullable: *nullable,
                    };
                }
                let class = self.program.class(*decl);
                if let Some(rep) = class.representation {
                    let v = &self.outline.variables[rep.0 as usize];
                    if let Some(t) = v.declared_type.or(v.inferred) {
                        let mut map = HashMap::default();
                        // During `compute_hierarchy` the table does not exist
                        // yet: a supertype may mention an extension type, so the
                        // parameters come from the outline in that case.
                        let params: Vec<TyParam> = match self.class_params.get(decl.0 as usize) {
                            Some(p) => p.clone(),
                            None => self.outline.classes[decl.0 as usize]
                                .type_params
                                .iter()
                                .map(|&pid| self.ty_param_of(pid))
                                .collect(),
                        };
                        for (p, a) in params.iter().zip(args.iter()) {
                            map.insert(p.id, self.ty_of(*a));
                        }
                        let t = self.ty_of(t).subst_prop(&map);
                        return if *nullable { t.with_nullable(true) } else { t };
                    }
                }
                Ty::Dynamic
            }
        }
    }

    pub fn fresh_param(&self, name: &str, bound: Ty) -> TyParam {
        let mut n = self.next_param_id.borrow_mut();
        let id = *n;
        *n += 1;
        self.set_bound(id, bound.clone());
        self.param_names.borrow_mut().insert(id, name.to_string());
        TyParam {
            id,
            name: name.to_string(),
            bound: Box::new(bound),
        }
    }

    /// The fresh parameter `id` stands for `origin`: whether its bound was
    /// written and its default type are those of `origin`.
    pub fn copy_of_param(&self, id: u32, origin: u32) {
        let mut origins = self.param_origins.borrow_mut();
        let origin = origins.get(&origin).copied().unwrap_or(origin);
        origins.insert(id, origin);
    }

    /// Registers the bound of a type parameter, in this context only.
    pub fn set_bound(&self, id: u32, bound: Ty) {
        self.param_bounds.borrow_mut().insert(id, bound);
    }

    /// Is `name` the source name of the type parameter `id`?
    pub fn is_param_named(&self, id: u32, name: &str) -> bool {
        (self.param_names.borrow().get(&id))
            .or_else(|| self.facts.declared_names.get(&id))
            .is_some_and(|n| n == name)
    }

    pub fn bound_of(&self, id: u32) -> Ty {
        (self.param_bounds.borrow().get(&id))
            .or_else(|| self.facts.declared_bounds.get(&id))
            .cloned()
            .unwrap_or(Ty::Dynamic)
    }

    // -----------------------------------------------------------------------
    // Well-known types
    // -----------------------------------------------------------------------

    pub fn t_int(&self) -> Ty {
        self.int_.map(Ty::iface).unwrap_or(Ty::Dynamic)
    }
    pub fn t_double(&self) -> Ty {
        self.double_.map(Ty::iface).unwrap_or(Ty::Dynamic)
    }
    pub fn t_num(&self) -> Ty {
        self.num_.map(Ty::iface).unwrap_or(Ty::Dynamic)
    }
    pub fn t_bool(&self) -> Ty {
        self.bool_.map(Ty::iface).unwrap_or(Ty::Dynamic)
    }
    pub fn t_string(&self) -> Ty {
        self.string_.map(Ty::iface).unwrap_or(Ty::Dynamic)
    }
    pub fn t_object(&self) -> Ty {
        self.object.map(Ty::iface).unwrap_or(Ty::Dynamic)
    }
    pub fn t_object_q(&self) -> Ty {
        self.object
            .map(|c| Ty::Iface {
                class: c,
                args: vec![],
                nullable: true,
            })
            .unwrap_or(Ty::Dynamic)
    }
    pub fn t_list(&self, e: Ty) -> Ty {
        self.list_
            .map(|c| Ty::iface_args(c, vec![e]))
            .unwrap_or(Ty::Dynamic)
    }
    pub fn t_map(&self, k: Ty, v: Ty) -> Ty {
        self.map_
            .map(|c| Ty::iface_args(c, vec![k, v]))
            .unwrap_or(Ty::Dynamic)
    }
    pub fn t_set(&self, e: Ty) -> Ty {
        self.set_
            .map(|c| Ty::iface_args(c, vec![e]))
            .unwrap_or(Ty::Dynamic)
    }
    pub fn t_iterable(&self, e: Ty) -> Ty {
        self.iterable_
            .map(|c| Ty::iface_args(c, vec![e]))
            .unwrap_or(Ty::Dynamic)
    }
    pub fn t_future(&self, e: Ty) -> Ty {
        self.future_
            .map(|c| Ty::iface_args(c, vec![e]))
            .unwrap_or(Ty::Dynamic)
    }
    pub fn t_stream(&self, e: Ty) -> Ty {
        self.stream_
            .map(|c| Ty::iface_args(c, vec![e]))
            .unwrap_or(Ty::Dynamic)
    }
    pub fn t_type(&self) -> Ty {
        self.type_.map(Ty::iface).unwrap_or(Ty::Dynamic)
    }

    pub fn is_int(&self, t: &Ty) -> bool {
        t.is_class(self.int_) && !t.is_nullable()
    }
    pub fn is_double(&self, t: &Ty) -> bool {
        t.is_class(self.double_) && !t.is_nullable()
    }
    pub fn is_num_like(&self, t: &Ty) -> bool {
        (t.is_class(self.int_) || t.is_class(self.double_) || t.is_class(self.num_))
            && !t.is_nullable()
    }
    pub fn is_num_like_nullable(&self, t: &Ty) -> bool {
        t.is_class(self.int_) || t.is_class(self.double_) || t.is_class(self.num_)
    }
    pub fn is_string(&self, t: &Ty) -> bool {
        t.is_class(self.string_) && !t.is_nullable()
    }
    pub fn is_bool(&self, t: &Ty) -> bool {
        t.is_class(self.bool_) && !t.is_nullable()
    }
    /// Types whose JS representation is primitive (number, string, bool, null).
    pub fn is_js_primitive(&self, t: &Ty) -> bool {
        let t = self.resolve_param_bound(t);
        match &t {
            Ty::Null => true,
            Ty::Iface { class, .. } => {
                Some(*class) == self.int_
                    || Some(*class) == self.double_
                    || Some(*class) == self.num_
                    || Some(*class) == self.bool_
                    || Some(*class) == self.string_
                    || Some(*class) == self.null_
                    || Some(*class) == self.jsnumber
                    || Some(*class) == self.jsstring
                    || Some(*class) == self.jsbool
            }
            _ => false,
        }
    }
    /// `t` through the bounds of its type variables, at any length of the
    /// chain (`X0 extends X1, …, Xn extends String`), keeping a `?` met on the
    /// way. A cycle of bounds is an error of the front end; here it ends at a
    /// type variable. The next bound depends only on the variable, so Brent's
    /// method finds the cycle in linear time without a set or a limit.
    pub fn resolve_param_bound(&self, t: &Ty) -> Ty {
        let mut t = t.clone();
        let mut mark: Option<u32> = None;
        let (mut power, mut steps) = (1usize, 0usize);
        while let Ty::Param { id, nullable, .. } = &t {
            let (id, n) = (*id, *nullable);
            if mark == Some(id) {
                break;
            }
            if steps == power {
                mark = Some(id);
                power *= 2;
                steps = 0;
            }
            steps += 1;
            let b = self.bound_of(id);
            t = if n { b.with_nullable(true) } else { b };
        }
        t
    }
    /// Whether the runtime has `adoptNative`: the production one, compiled with the
    /// program (not with `--sdk-ddc`), of a program with the DOM or interop.
    pub fn finds_native_classes(&self) -> bool {
        self.production() && self.sdk.is_some() && self.native_dispatch
    }
    /// Whether `c` is, or implements, a type of Dart that an object of JavaScript
    /// can have ([`Facts::native_interfaces`]), and such an object can be a `c`.
    fn native_interface(&self, c: ClassId) -> bool {
        self.ext_set.contains(&c)
            && (self.native_interfaces.contains(&c)
                || (self.class_supers(c).iter()).any(|k| self.native_interfaces.contains(k)))
    }

    /// The function of the runtime that gives a value its class where it becomes a
    /// `t` and nothing checks it: an array of another window has no member of Dart
    /// until the runtime sees it, and the use of a list does not ask. dart2js asks
    /// at each use (`getInterceptor`). `None` where the use asks, or no such value can
    /// come: in a program without interop, or with the DOM alone and no member that
    /// gives a value that the page chose (`JS_GET_FLAG('HOST_VALUES')`).
    pub fn adoption(&self, t: &Ty) -> Option<&'static str> {
        if !self.finds_native_classes() || !self.filter.is_some_and(|f| f.host_values()) {
            return None;
        }
        self.adoption_inside(t, false, &mut HashSet::default())
    }
    /// `bound`: `t` is the bound of a type parameter, or inside it. The type argument may be
    /// more specific than the bound wherever the bound takes any object. `seen`: the type
    /// parameters whose bound was read, each one once: it may come back inside its own
    /// bound (`T extends (T?, int)`), and adds nothing there.
    fn adoption_inside(
        &self,
        t: &Ty,
        bound: bool,
        seen: &mut HashSet<u32>,
    ) -> Option<&'static str> {
        let any = match t {
            Ty::Dynamic | Ty::Void => bound,
            Ty::Iface { class, .. } => {
                if self.native_interface(*class) {
                    return Some("adoptCast");
                }
                bound && self.takes_any_object(*class)
            }
            Ty::Param { id, .. } => {
                seen.insert(*id)
                    && (self.adoption_inside(&self.bound_of(*id), true, seen)).is_some()
            }
            Ty::FutureOr { arg, .. } => self.adoption_inside(arg, bound, seen).is_some(),
            Ty::Record { pos, named, .. } => (pos.iter())
                .chain(named.iter().map(|(_, t)| t))
                .any(|t| self.adoption_inside(t, bound, seen).is_some()),
            _ => false,
        };
        any.then_some("adoptValue")
    }
    /// Whether a value that JavaScript gives to the program as a `t` may be an array or
    /// typed data, and `t` is not their type of Dart: one that any object may have, or one
    /// of `dart:js_interop`. It may go from
    /// there to a place that needs its class with no conversion on the way (an
    /// `Object?` given to an `f(covariant List x)` that is called as an `f(Object? x)`),
    /// so its class is found where it comes in ([`crate::body::FnEmitter::js_null_check`]).
    /// An extension type of the program over a `JSObject`, as those of `package:web`, says
    /// which kind of object it has, and is not asked.
    pub fn admits_any_object(&self, t: &Ty) -> bool {
        self.finds_native_classes()
            && self.filter.is_some_and(|f| f.host_values())
            && self.any_object_inside(t, false, &mut HashSet::default())
    }
    /// `represents`: `t` is the representation of an extension type of the program.
    /// `seen`: the type parameters and the extension types already opened.
    fn any_object_inside(&self, t: &Ty, represents: bool, seen: &mut HashSet<(bool, u32)>) -> bool {
        match t {
            Ty::Dynamic => true,
            Ty::Iface { class, args, .. } if self.interop_ext_types.contains(class) => {
                let represents =
                    represents || self.sdk_interop_lib != Some(self.lib_of_class(*class));
                seen.insert((true, class.0))
                    && (self.erase_ext(*class, args)).is_some_and(|t| match t {
                        Ty::Iface { class: c, .. } if Some(c) == self.js_object_ic => !represents,
                        Ty::Iface { class: c, .. } if self.native_interface(c) => true,
                        t => self.any_object_inside(&t, represents, seen),
                    })
            }
            Ty::Iface { class, .. } => Some(*class) == self.object,
            Ty::Param { id, .. } => {
                seen.insert((false, *id))
                    && self.any_object_inside(&self.bound_of(*id), represents, seen)
            }
            Ty::FutureOr { arg, .. } => self.any_object_inside(arg, represents, seen),
            _ => false,
        }
    }
    /// `Object` and `Record`: a value of the type says nothing of its members, or fields.
    fn takes_any_object(&self, class: ClassId) -> bool {
        Some(class) == self.object || Some(class) == self.record_
    }
    /// Whether a value of type `t` may still have no class: nothing looked for it when it
    /// became a `t`, a type that takes any object.
    pub fn may_be_unadopted(&self, t: &Ty) -> bool {
        self.takes_any(t, &mut HashSet::default())
    }
    /// Whether `t`, or a field of it, takes any object, or those of an interop type. `seen`
    /// is that of [`Self::adoption_inside`].
    fn takes_any(&self, t: &Ty, seen: &mut HashSet<u32>) -> bool {
        match t {
            Ty::Dynamic | Ty::Void => true,
            Ty::Iface { class, .. } => {
                self.takes_any_object(*class)
                    || self.interop_ext_types.contains(class)
                    || self.js_classes.contains_key(class)
            }
            Ty::Param { id, .. } => seen.insert(*id) && self.takes_any(&self.bound_of(*id), seen),
            Ty::FutureOr { arg, .. } => self.takes_any(arg, seen),
            Ty::Record { pos, named, .. } => (pos.iter())
                .chain(named.iter().map(|(_, t)| t))
                .any(|t| self.takes_any(t, seen)),
            _ => false,
        }
    }
    /// Whether a value of type `t` gets its class in the member of the web library
    /// that got it from the browser: its uses are those of any list of the program,
    /// and none asks whether it came from another window.
    pub fn adopts_result(&self, t: &Ty) -> bool {
        self.finds_native_classes()
            && matches!(t, Ty::Iface { class, .. } if self.native_interface(*class))
    }
    /// Whether the member `name` of a receiver of type `ty` is found by a symbol on
    /// an object that the browser made, and nothing before gave the object its class:
    /// one of another window, or of a class without a global constructor. dart2js
    /// looks for the class there too (`getInterceptor`). A list, a map or a rectangle
    /// got it from the member that gave it ([`Self::adopts_result`]). `lib` is the
    /// library of the access.
    pub fn adopts_receiver(&self, ty: &Ty, name: &str, setter: bool, lib: LibraryId) -> bool {
        if !self.finds_native_classes() {
            return false;
        }
        let Ty::Iface { class, .. } = self.resolve_param_bound(ty) else {
            return false;
        };
        self.ext_set.contains(&class)
            && self.is_web_library(self.lib_of_class(class))
            && !self.native_interface(class)
            && (name.starts_with('_') || self.is_ext_member(ty, name, setter))
            // A write goes out by the name of JavaScript (`FnEmitter::member_access`).
            && !(setter && self.host_member(ty, name, true, lib).is_some())
    }
    /// The native member of a web library that the member `name` of a receiver of type
    /// `ty` is, and its name in JavaScript, when every such object is one of the
    /// browser and has this member: the access needs no class, as in dart2js
    /// (`tryInlineNativeGetter` of `ssa/optimize.dart`). `lib` is the library of the
    /// access, which a private name belongs to.
    pub fn host_member(
        &self,
        ty: &Ty,
        name: &str,
        setter: bool,
        lib: LibraryId,
    ) -> Option<(FunctionElementId, String)> {
        if !self.finds_native_classes() {
            return None;
        }
        let Ty::Iface { class, .. } = self.resolve_param_bound(ty) else {
            return None;
        };
        if !self.native_set.contains(&class) || !self.is_web_library(self.lib_of_class(class)) {
            return None;
        }
        let (fid, is_field) = self.native_forwarded_member(class, name, setter)?;
        let f = self.program.function(fid);
        if is_field || !self.is_web_library(f.library) || name.starts_with('_') && f.library != lib
        {
            return None;
        }
        let forwarded = if f.external || self.has_native_body(fid) {
            None
        } else if setter {
            return None;
        } else {
            Some(self.native_forwarder(fid)?)
        };
        // No class below replaces it. Most names are of one class only.
        let key = self.sym(&if setter {
            format!("{name}_=")
        } else {
            name.to_string()
        })?;
        let alone = (self.member_declarers().get(&key)).is_some_and(|all| all.len() == 1);
        let same = |k: ClassId| {
            self.native_set.contains(&k)
                && (alone
                    || (self.native_forwarded_member(k, name, setter))
                        .is_some_and(|(other, _)| other == fid))
        };
        if !self.filter?.every_instance(class, &same) {
            return None;
        }
        if let Some(inner) = forwarded {
            return self.host_member(ty, inner, false, f.library);
        }
        let js = (self.js_names.get(&fid.0)).map_or_else(|| name.to_string(), String::clone);
        Some((fid, js))
    }
    /// Whether every object of type `c`, a class of a web library, is one of the browser
    /// that is equal to itself only: none is of a class of the program that implements
    /// `c`, or has an operator of its own (`DomRectReadOnly` asks the other object).
    pub fn browser_identity(&self, c: ClassId) -> bool {
        let by_identity = |k: ClassId| {
            self.native_set.contains(&k)
                && self
                    .native_forwarded_member(k, "==", false)
                    .is_none_or(|(f, _)| !self.is_web_library(self.program.function(f).library))
        };
        self.finds_native_classes()
            && self.native_set.contains(&c)
            && self.is_web_library(self.lib_of_class(c))
            && (self.filter).is_some_and(|f| f.every_instance(c, &by_identity))
    }
    /// The native member that the method `fid` only calls, with its own parameters in
    /// order, after `assert(p != null)` of parameters that cannot be null
    /// (`Element.getAttribute`). dart2js writes it at the call (`dart2js:tryInline`).
    fn native_forwarder(&self, fid: FunctionElementId) -> Option<&'a str> {
        let f = self.program.function(fid);
        let dartforge_elements::model::FunctionRef::Function { unit, function } = f.node else {
            return None;
        };
        let ast = &self.program.unit(unit).ast;
        let af = ast.function(function);
        if af.kind != ast::FunctionKind::Function
            || af.static_
            || af.modifier != ast::AsyncModifier::None
            || !af.type_params.is_empty()
        {
            return None;
        }
        let parameters: Vec<SymbolId> = (af.parameters.as_ref()?.iter())
            .map(|p| {
                (p.kind == ast::ParameterKind::Required && !p.this_ && !p.super_)
                    .then_some(p.name?.sym)
            })
            .collect::<Option<_>>()?;
        let Ty::Fn { pos, .. } = self.fn_ty(fid) else {
            return None;
        };
        let ast::FunctionBody::Block(body) = af.body else {
            return None;
        };
        let ast::StmtKind::Block(statements) = &ast.stmt(body).kind else {
            return None;
        };
        let (last, asserts) = statements.split_last()?;
        // The assertion of something that the type already says.
        let holds = |condition: ast::ExprId| {
            let ast::ExprKind::Binary {
                op: ast::BinaryOp::NotEq,
                left,
                right,
            } = ast.expr(condition).kind
            else {
                return false;
            };
            let ast::ExprKind::Identifier(name) = &ast.expr(left).kind else {
                return false;
            };
            matches!(ast.expr(right).kind, ast::ExprKind::Null)
                && (parameters.iter().zip(&pos))
                    .any(|(&p, t)| p == name.sym && !self.is_potentially_nullable(t))
        };
        if !(asserts.iter()).all(|&s| {
            matches!(ast.stmt(s).kind, ast::StmtKind::Assert { condition, .. } if holds(condition))
        }) {
            return None;
        }
        let (ast::StmtKind::Return(Some(call)) | ast::StmtKind::Expression(call)) =
            ast.stmt(*last).kind
        else {
            return None;
        };
        let ast::ExprKind::Call { target, arguments } = &ast.expr(call).kind else {
            return None;
        };
        let ast::ExprKind::Identifier(callee) = &ast.expr(*target).kind else {
            return None;
        };
        let same = arguments.type_args.is_empty()
            && arguments.args.len() == parameters.len()
            && (arguments.args.iter().zip(&parameters)).all(|(a, &p)| {
                a.name.is_none()
                    && matches!(&ast.expr(a.value).kind, ast::ExprKind::Identifier(n) if n.sym == p)
            });
        // Declared by the class itself, so the name can be nothing else.
        let inner = *(self.program.class(f.class?).instance_members).get(&callee.sym)?;
        let g = self.program.function(inner);
        (same
            && !parameters.contains(&callee.sym)
            && g.kind == FunctionKind::Function
            && (g.external || self.has_native_body(inner)))
        .then(|| self.interner.resolve(callee.sym))
    }
    /// Whether every object of class `c` is a list that the browser made, whose
    /// `length` and `[]` in the library are the ones of JavaScript, after a test of
    /// the index (`JavaScriptIndexingBehavior`).
    pub fn host_list(&self, c: ClassId) -> bool {
        let Some(indexing) = self.js_indexing.filter(|_| self.finds_native_classes()) else {
            return false;
        };
        let list = |k: ClassId| {
            self.native_set.contains(&k)
                && self.is_web_library(self.lib_of_class(k))
                && self.is_subclass(k, indexing)
        };
        list(c) && self.filter.is_some_and(|f| f.every_instance(c, &list))
    }
    /// The class of the list that the native member `fid` gives by its annotation, when
    /// it is the list that its type says.
    pub fn returned_list(&self, fid: FunctionElementId) -> Option<ClassId> {
        let c = *self.native_lists.get(&fid.0)?;
        let declared = self.ty_of(self.outline.functions[fid.0 as usize].return_type);
        (self.host_list(c)
            && self.as_super(&Ty::iface(c), self.list_?).as_ref() == Some(&declared.non_null()))
        .then_some(c)
    }
    /// A value of type `t` may be `null` (the CFE's `isPotentiallyNullable`):
    /// besides the nullable types, a type variable whose bound may be nullable
    /// (`T` in `class C<T>`), a `FutureOr` of such a type and an interop
    /// extension type, which keeps its own type here, whose representation may
    /// be. It is what decides whether `null` can mean "not assigned" in a `late`
    /// variable.
    pub fn is_potentially_nullable(&self, t: &Ty) -> bool {
        self.potentially_nullable_at(t, 0)
    }

    fn potentially_nullable_at(&self, t: &Ty, depth: u32) -> bool {
        match self.resolve_param_bound(t) {
            // A cycle of bounds: either.
            _ if depth > 24 => true,
            Ty::Param { .. } => true,
            Ty::FutureOr { arg, nullable } => {
                nullable || self.potentially_nullable_at(&arg, depth + 1)
            }
            Ty::Iface {
                class,
                args,
                nullable: false,
            } if self.interop_ext_types.contains(&class) => self
                .erase_ext(class, &args)
                .is_none_or(|rep| self.potentially_nullable_at(&rep, depth + 1)),
            t => t.is_nullable(),
        }
    }
    pub fn is_enum_class(&self, c: ClassId) -> bool {
        self.program.class(c).kind == ClassKind::Enum
    }

    // -----------------------------------------------------------------------
    // Hierarchy and members
    // -----------------------------------------------------------------------

    /// Whether `library.name`, in the emitted code, is a class.
    pub(crate) fn is_class_path(&self, library: &str, name: &str) -> bool {
        let Some(sym) = self.interner.lookup(name) else {
            return false;
        };
        self.libs.iter().enumerate().any(|(i, l)| {
            l.js_var == library
                && self
                    .program
                    .library(LibraryId(i as u32))
                    .declared
                    .get(&sym)
                    .is_some_and(|b| matches!(b.getter, Some(Element::Class(_))))
        })
    }

    pub fn class_name(&self, c: ClassId) -> &str {
        self.interner.resolve(self.program.class(c).name)
    }

    /// Direct supertypes of `ty` (an Iface) with the arguments substituted.
    pub fn direct_supers(&self, ty: &Ty) -> Vec<Ty> {
        let Ty::Iface { class, args, .. } = ty else {
            return vec![];
        };
        let params = &self.class_params[class.0 as usize];
        let mut map = HashMap::default();
        for (p, a) in params.iter().zip(args.iter()) {
            map.insert(p.id, a.clone());
        }
        for p in params.iter().skip(args.len()) {
            map.insert(p.id, Ty::Dynamic);
        }
        self.class_supers[class.0 as usize]
            .iter()
            .map(|s| s.subst(&map))
            .collect()
    }

    /// `ty` seen as an instance of the class `target` (`List<int>` → `Iterable<int>`).
    ///
    /// The path through the hierarchy depends only on the two classes: the
    /// answer is computed once in terms of the parameters of `class` (memo
    /// `(class, target)`) and then instantiated with the arguments of `ty`.
    pub fn as_super(&self, ty: &Ty, target: ClassId) -> Option<Ty> {
        let resolved;
        let ty: &Ty = if matches!(ty, Ty::Param { .. }) {
            resolved = self.resolve_param_bound(ty);
            &resolved
        } else {
            ty
        };
        let Ty::Iface { class, args, .. } = ty else {
            return None;
        };
        if *class == target {
            return Some(ty.clone());
        }
        let generic = self.super_memo.borrow().get(&(*class, target)).cloned();
        let generic = match generic {
            Some(g) => g,
            None => {
                let g = self.as_super_generic(*class, target);
                self.super_memo
                    .borrow_mut()
                    .insert((*class, target), g.clone());
                g
            }
        };
        let g = generic?;
        let params = &self.class_params[class.0 as usize];
        if params.is_empty() {
            return Some(g);
        }
        let mut map = HashMap::default();
        for (p, a) in params.iter().zip(args.iter()) {
            map.insert(p.id, a.clone());
        }
        for p in params.iter().skip(args.len()) {
            map.insert(p.id, Ty::Dynamic);
        }
        Some(g.subst_prop(&map))
    }

    /// `target` seen from `class`, written in terms of the parameters of
    /// `class` (`List<E>` → `Iterable<E>`); `None` if it is not a supertype.
    fn as_super_generic(&self, class: ClassId, target: ClassId) -> Option<Ty> {
        let own = Ty::Iface {
            class,
            args: self.class_params[class.0 as usize]
                .iter()
                .map(|p| Ty::Param {
                    id: p.id,
                    name: p.name.clone(),
                    nullable: false,
                })
                .collect(),
            nullable: false,
        };
        let mut seen = HashSet::default();
        let mut queue = vec![own];
        while let Some(t) = queue.pop() {
            for s in self.direct_supers(&t) {
                if let Some(c) = s.class() {
                    if c == target {
                        return Some(s);
                    }
                    if seen.insert(c) {
                        queue.push(s);
                    }
                }
            }
        }
        if Some(target) == self.object {
            return self.object.map(Ty::iface);
        }
        None
    }

    pub fn is_subclass(&self, c: ClassId, target: ClassId) -> bool {
        if c == target {
            return true;
        }
        let mut seen = HashSet::default();
        let mut queue = vec![c];
        while let Some(x) = queue.pop() {
            for s in &self.class_supers[x.0 as usize] {
                if let Some(sc) = s.class() {
                    if sc == target {
                        return true;
                    }
                    if seen.insert(sc) {
                        queue.push(sc);
                    }
                }
            }
        }
        Some(target) == self.object
    }

    /// Superclass chain (extends) and mixins, from the class upwards.
    pub fn superclass_of(&self, c: ClassId) -> Option<ClassId> {
        // From the type outline (expands typedefs such as `IterableBase`), otherwise by name.
        if let Some(t) = self.outline.classes[c.0 as usize].supertype {
            if let Some(sc) = self.ty_of(t).class() {
                return Some(sc);
            }
        }
        self.program.class(c).supertype_class
    }

    /// The instance member `key` that `k` declares, as `library` names it: a
    /// private name of another library is another member.
    pub fn declared_for(
        &self,
        k: ClassId,
        key: SymbolId,
        library: LibraryId,
    ) -> Option<FunctionElementId> {
        let class = self.program.class(k);
        let member = class.instance_members.get(&key).copied()?;
        (class.library == library || !self.name(key).starts_with('_')).then_some(member)
    }

    /// Looks up an instance member declared in the class (not inherited).
    pub fn declared_member(&self, c: ClassId, name: &str, setter: bool) -> Option<MemberKind> {
        let class = self.program.class(c);
        let key = if setter {
            format!("{name}_=")
        } else {
            name.to_string()
        };
        let found = self
            .interner
            .lookup(&key)
            .and_then(|sym| class.instance_members.get(&sym).copied());
        let Some(fid) = found else {
            if setter {
                // A `late final` without an initializer accepts one assignment.
                let fsym = self.interner.lookup(name)?;
                let vid = class.fields.iter().copied().find(|v| {
                    let var = self.program.variable(*v);
                    var.name == fsym && !var.static_ && var.late
                })?;
                return Some(MemberKind::Field(vid));
            }
            return None;
        };
        let f = self.program.function(fid);
        // The synthetic `name` getter of an enum is the core `EnumName.name`
        // extension, not an instance member. A field the enum declares with
        // that name also has no node (an implicit accessor), but it is a real
        // instance member and wins over the extension.
        if class.kind == ClassKind::Enum
            && name == "name"
            && f.kind == FunctionKind::Getter
            && f.variable.is_none()
            && matches!(f.node, dartforge_elements::model::FunctionRef::None)
        {
            return None;
        }
        Some(match f.kind {
            FunctionKind::ImplicitAccessor => {
                if setter {
                    MemberKind::Setter(fid)
                } else {
                    MemberKind::Field(f.variable?)
                }
            }
            FunctionKind::Getter => MemberKind::Getter(fid),
            FunctionKind::Setter => MemberKind::Setter(fid),
            _ => MemberKind::Method(fid),
        })
    }

    /// The field `name` that the extension `ext` declares.
    pub fn extension_field(&self, ext: ExtensionId, name: SymbolId) -> Option<VariableId> {
        let mut fields = self.program.extension(ext).fields.iter().copied();
        fields.find(|&v| self.program.variable(v).name == name)
    }

    pub fn declared_static(&self, c: ClassId, name: &str, setter: bool) -> Option<MemberKind> {
        let class = self.program.class(c);
        let key = if setter {
            format!("{name}_=")
        } else {
            name.to_string()
        };
        let sym = self.interner.lookup(&key)?;
        let fid = *class.static_members.get(&sym)?;
        let f = self.program.function(fid);
        Some(match f.kind {
            FunctionKind::ImplicitAccessor => {
                if setter {
                    MemberKind::Setter(fid)
                } else {
                    MemberKind::Field(f.variable?)
                }
            }
            FunctionKind::Getter => MemberKind::Getter(fid),
            FunctionKind::Setter => MemberKind::Setter(fid),
            _ => MemberKind::Method(fid),
        })
    }

    /// Looks up an instance member in `ty` and its supertypes (BFS), with substitution.
    ///
    /// A private `name` is the one of `library`, where the access is written: a
    /// class of another library that declares it declares another member.
    pub fn lookup_member(
        &self,
        ty: &Ty,
        name: &str,
        setter: bool,
        library: LibraryId,
    ) -> Option<Member> {
        let library = name.starts_with('_').then_some(library);
        // `resolve_param_bound` clones; only a `Ty::Param` needs it.
        let resolved;
        let ty: &Ty = if matches!(ty, Ty::Param { .. }) {
            resolved = self.resolve_param_bound(ty);
            &resolved
        } else {
            ty
        };
        let initial: Ty = match ty {
            Ty::Iface { class, .. } => Ty::iface(*class),
            Ty::Fn { .. } | Ty::Record { .. } | Ty::Never | Ty::Dynamic | Ty::Void => {
                if matches!(ty, Ty::Fn { .. }) && name == "call" {
                    return None;
                }
                self.object.map(Ty::iface)?
            }
            Ty::Null => self.null_.map(Ty::iface).or(self.object.map(Ty::iface))?,
            Ty::FutureOr { .. } => self.object.map(Ty::iface)?,
            Ty::Param { .. } => self.object.map(Ty::iface)?,
        };
        let initial_class = initial.class()?;
        // Consult the memo: the declaring class and the member kind are the
        // same for any instantiation of the initial class. When the declaring
        // class has no type parameters, the substitution is empty and the
        // result comes out without walking anything.
        let memo_key = self
            .interner
            .lookup(name)
            .map(|sym| (initial_class, sym, setter, library));
        if let Some(k) = memo_key {
            if let Some(found) = self.member_memo.borrow().get(&k) {
                match found {
                    None => return None,
                    Some((c, kind)) if self.class_params[c.0 as usize].is_empty() => {
                        return Some(Member {
                            class: *c,
                            kind: *kind,
                            subst: HashMap::default(),
                        });
                    }
                    Some(_) => {}
                }
            }
        }
        let store = |found: Option<(ClassId, MemberKind)>| {
            if let Some(k) = memo_key {
                self.member_memo.borrow_mut().insert(k, found);
            }
        };
        let start = match ty {
            Ty::Iface { .. } => ty.clone(),
            _ => initial,
        };
        let mut seen = HashSet::default();
        let mut queue = std::collections::VecDeque::new();
        queue.push_back(start);
        while let Some(t) = queue.pop_front() {
            let Ty::Iface { class, args, .. } = &t else {
                continue;
            };
            if !seen.insert(*class) {
                continue;
            }
            if library.is_none_or(|l| self.lib_of_class(*class) == l)
                && let Some(kind) = self.declared_member(*class, name, setter)
            {
                let params = &self.class_params[class.0 as usize];
                let mut subst = HashMap::default();
                for (p, a) in params.iter().zip(args.iter()) {
                    subst.insert(p.id, a.clone());
                }
                for p in params.iter().skip(args.len()) {
                    subst.insert(p.id, Ty::Dynamic);
                }
                store(Some((*class, kind)));
                return Some(Member {
                    class: *class,
                    kind,
                    subst,
                });
            }
            for s in self.direct_supers(&t) {
                queue.push_back(s);
            }
        }
        // Object as a last resort.
        if let Some(o) = self.object {
            if !seen.contains(&o) {
                if let Some(kind) = self.declared_member(o, name, setter) {
                    store(Some((o, kind)));
                    return Some(Member {
                        class: o,
                        kind,
                        subst: HashMap::default(),
                    });
                }
            }
        }
        store(None);
        None
    }

    /// Type of a member, already substituted: getter/field → value type; method → function type; setter → parameter type.
    pub fn member_ty(&self, m: &Member) -> Ty {
        let raw = match m.kind {
            MemberKind::Method(fid) => self.fn_ty(fid),
            MemberKind::Getter(fid) => {
                self.ty_of(self.outline.functions[fid.0 as usize].return_type)
            }
            MemberKind::Setter(fid) => self.outline.functions[fid.0 as usize]
                .parameters
                .first()
                .map(|p| self.ty_of(p.ty))
                .unwrap_or(Ty::Dynamic),
            MemberKind::Field(vid) => self.var_ty(vid),
        };
        // `subst` with an empty map clones the whole tree again; `raw` is
        // already ours (most members come from classes without type parameters).
        if m.subst.is_empty() {
            return raw;
        }
        raw.subst(&m.subst)
    }

    pub fn var_ty(&self, vid: VariableId) -> Ty {
        let v = &self.outline.variables[vid.0 as usize];
        let var = self.program.variable(vid);
        if let dartforge_elements::model::VariableRef::EnumConstant { .. } = var.node {
            if let Some(c) = var.class {
                return Ty::iface(c);
            }
        }
        match v.declared_type.or(v.inferred) {
            Some(t) => self.ty_of(t),
            None => Ty::Dynamic,
        }
    }

    /// Mixins of the class from the type outline (expands typedefs), otherwise by name.
    pub fn mixins_of(&self, c: ClassId) -> Vec<ClassId> {
        let data = &self.outline.classes[c.0 as usize];
        let mut out = Vec::new();
        for &t in data.mixins.iter() {
            if let Some(mc) = self.ty_of(t).class() {
                out.push(mc);
            }
        }
        if out.is_empty() {
            out = self.program.class(c).mixin_classes.clone();
        }
        out
    }

    /// Whether `c` has the constructor `name`: declared, or forwarded to the
    /// superclass by a named mixin application (`class D = B with M;`).
    pub fn has_constructor(&self, c: ClassId, name: SymbolId) -> bool {
        self.program.constructor_or_forwarded(c, name).is_some()
    }

    /// Whether every subtype of the program class `c` is a subclass through
    /// `extends` (no class implements it, mixes it in or has it as an `on`
    /// type; an extension type may, as no object is of it), so that the
    /// JavaScript `instanceof` of its class is its `is` test: a user class
    /// (`class`, not a mixin, an enum or an extension type) without type
    /// parameters, emitted, not a JavaScript interop class.
    pub fn nominal_class(&self, c: ClassId) -> bool {
        let class = self.program.class(c);
        if class.kind != ClassKind::Class
            || self.libs[class.library.0 as usize].is_sdk
            || !self.class_params[c.0 as usize].is_empty()
            || self.js_classes.contains_key(&c)
            || self.native_set.contains(&c)
            || self.class_level(c) == crate::filter::Level::Dead
        {
            return false;
        }
        !self
            .implemented
            .get_or_init(|| {
                let mut out = HashSet::default();
                for i in 0..self.program.classes.len() as u32 {
                    let d = ClassId(i);
                    if self.program.class(d).kind == ClassKind::ExtensionType {
                        continue;
                    }
                    let mut chain = HashSet::default();
                    let mut k = Some(d);
                    while let Some(x) = k {
                        if !chain.insert(x) {
                            break;
                        }
                        k = self.superclass_of(x);
                    }
                    let mut seen = HashSet::default();
                    let mut queue = vec![d];
                    while let Some(x) = queue.pop() {
                        for t in &self.class_supers[x.0 as usize] {
                            if let Some(sc) = t.class() {
                                if !chain.contains(&sc) {
                                    out.insert(sc);
                                }
                                if seen.insert(sc) {
                                    queue.push(sc);
                                }
                            }
                        }
                    }
                }
                out
            })
            .contains(&c)
    }

    /// The getters and setters that the `noSuchMethod` forwarders of each
    /// concrete program class with a user `noSuchMethod` define (its
    /// unimplemented abstract accessors). They are emitted after the fields
    /// and are absent from `instance_members`.
    pub fn nsm_accessor_forwarders(&self) -> &HashMap<ClassId, HashSet<SymbolId>> {
        self.nsm_accessors.get_or_init(|| {
            let mut forwarders: HashMap<ClassId, HashSet<SymbolId>> = HashMap::default();
            for (i, k) in self.program.classes.iter().enumerate() {
                let c = ClassId(i as u32);
                if k.modifiers.is_abstract()
                    || k.kind == ClassKind::Mixin
                    || self.libs[k.library.0 as usize].is_sdk
                    || !self.has_user_nsm(c)
                {
                    continue;
                }
                for (name, kind) in self.unimplemented_abstract(c) {
                    if matches!(kind, MemberKind::Getter(_) | MemberKind::Setter(_))
                        && let Some(name) = self.interner.lookup(name)
                    {
                        forwarders.entry(c).or_default().insert(name);
                    }
                }
            }
            forwarders
        })
    }

    /// Whether some class that can have instances (not abstract, not a
    /// mixin declaration, not an extension type) has `c` as a supertype
    /// without `c` in its prototype chain (its superclasses and the mixins
    /// applied to them): it implements `c`, directly or through a mixin's
    /// `implements`, and its instances do not have the methods `c`'s
    /// prototype carries.
    pub fn implemented_outside_prototype(&self, c: ClassId) -> bool {
        self.outside_prototype
            .get_or_init(|| {
                let mut out = HashSet::default();
                for i in 0..self.program.classes.len() as u32 {
                    let d = ClassId(i);
                    let class = self.program.class(d);
                    if class.modifiers.is_abstract()
                        || matches!(class.kind, ClassKind::Mixin | ClassKind::ExtensionType)
                    {
                        continue;
                    }
                    let mut chain = HashSet::default();
                    let mut stack = vec![d];
                    while let Some(x) = stack.pop() {
                        if !chain.insert(x) {
                            continue;
                        }
                        let kx = self.program.class(x);
                        stack.extend(self.superclass_of(x));
                        stack.extend(kx.mixin_classes.iter().copied());
                        if kx.kind == ClassKind::Enum
                            && let Some(e) = self.underscore_enum
                        {
                            stack.push(e);
                        }
                    }
                    let mut seen = HashSet::default();
                    let mut queue = vec![d];
                    while let Some(x) = queue.pop() {
                        for t in &self.class_supers[x.0 as usize] {
                            if let Some(sc) = t.class() {
                                if !chain.contains(&sc) {
                                    out.insert(sc);
                                }
                                if seen.insert(sc) {
                                    queue.push(sc);
                                }
                            }
                        }
                    }
                }
                out
            })
            .contains(&c)
    }

    /// The mixins that the declaration of `c` applies, in order. A mixin that
    /// applies mixins itself (`mixin class A = Object with M`, or a class with
    /// `with`): its mixins come first, then its own members, because
    /// `dart.applyMixin` only copies the members declared in the class.
    pub fn applied_mixins(&self, c: ClassId) -> Vec<ClassId> {
        // `path`: the mixins being expanded. A mixin that applies itself,
        // even through others, is an error that stays in the model: it is not
        // expanded again (FE111).
        fn expand(ctx: &Ctx, mx: ClassId, path: &mut Vec<ClassId>, out: &mut Vec<ClassId>) {
            if !path.contains(&mx) {
                path.push(mx);
                for &inner in ctx.mixins_of(mx).iter() {
                    expand(ctx, inner, path, out);
                }
                path.pop();
            }
            out.push(mx);
        }
        let mut out = Vec::new();
        for &mx in self.mixins_of(c).iter() {
            expand(self, mx, &mut Vec::new(), &mut out);
        }
        out
    }

    /// Whether the mixin `i` of `applied` ([`Ctx::applied_mixins`] of `c`) is
    /// already in the prototype chain below that application: an earlier mixin
    /// of `c`, a superclass (`class E extends M`, `class F extends E with M`)
    /// or a mixin of one.
    pub fn repeats_mixin(&self, c: ClassId, applied: &[ClassId], i: usize) -> bool {
        let mx = applied[i];
        applied[..i].contains(&mx)
            || std::iter::successors(self.superclass_of(c), |&k| self.superclass_of(k))
                .any(|k| k == mx || self.applied_mixins(k).contains(&mx))
    }

    /// Whether some class has two copies of the members of `c` in its prototype
    /// chain ([`Ctx::repeats_mixin`]). Each copy has its own fields, as in the
    /// language (a mixin application is a class with the declarations of the
    /// mixin), so the code of `c` reaches them through accessors.
    pub fn is_repeated_mixin(&self, c: ClassId) -> bool {
        self.is_mixed_in(c)
            && self
                .repeated_mixins
                .get_or_init(|| {
                    let mut out = HashSet::default();
                    for x in (0..self.program.classes.len() as u32).map(ClassId) {
                        let applied = self.applied_mixins(x);
                        for i in 0..applied.len() {
                            if !out.contains(&applied[i]) && self.repeats_mixin(x, &applied, i) {
                                out.insert(applied[i]);
                            }
                        }
                    }
                    out
                })
                .contains(&c)
    }

    /// Whether some class of the program mixes `c` in.
    pub fn is_mixed_in(&self, c: ClassId) -> bool {
        self.mixed_in
            .get_or_init(|| {
                (0..self.program.classes.len() as u32)
                    .flat_map(|i| self.mixins_of(ClassId(i)))
                    .collect()
            })
            .contains(&c)
    }

    /// Whether `c` is in the prototype chain of a native peer: the native
    /// class itself, a superclass of one or a mixin applied in that chain.
    /// `registerExtension` hands the peer's signature table, whose
    /// prototype chain runs through these classes, to the JavaScript type,
    /// and dynamic dispatch on a native receiver looks members up by their
    /// `dartx` key (`_canonicalMember`).
    pub fn in_native_chain(&self, c: ClassId) -> bool {
        self.native_chain
            .get_or_init(|| {
                let mut out = HashSet::default();
                for &n in &self.native_set {
                    let mut k = Some(n);
                    while let Some(x) = k {
                        if !out.insert(x) {
                            break;
                        }
                        out.extend(self.mixins_of(x));
                        k = self.superclass_of(x);
                    }
                }
                out
            })
            .contains(&c)
    }

    /// The function of `dart:core` that a production SDK patch
    /// (`sdk_patches.rs`) provides for a call of `fid` with `positional`
    /// positional arguments and nothing else: `Object.hash` with `n`
    /// arguments is `_hashN`, which does what `hash` does when the arguments
    /// after the `n`-th are left at their sentinel default.
    pub fn arity_specialization(
        &self,
        fid: FunctionElementId,
        positional: usize,
    ) -> Option<FunctionElementId> {
        crate::arity_specialization(self.program, self.interner, fid, positional)
    }

    /// The production SDK patch that gives `dart:_runtime` its `strNum`
    /// (`sdk_patches.rs`) is applied.
    pub fn str_num_patch(&self) -> bool {
        self.runtime_declares("strNum")
    }

    /// `dart:_runtime` declares `name` (a production SDK patch's helper).
    pub fn runtime_declares(&self, name: &str) -> bool {
        let Some(rt) = self.sdk.as_ref().and_then(|s| s.runtime) else {
            return false;
        };
        self.interner.lookup(name).is_some_and(|sym| {
            self.program
                .library(rt)
                .declared
                .get(&sym)
                .is_some_and(|b| b.getter.is_some())
        })
    }

    /// `print(x)` → `_printLine` ([`crate::print_line_specialization`]).
    pub fn print_line_specialization(
        &self,
        fid: FunctionElementId,
        positional: usize,
    ) -> Option<FunctionElementId> {
        crate::print_line_specialization(self.program, self.interner, fid, positional)
    }

    /// Interfaces of the class from the outline.
    pub fn interfaces_of(&self, c: ClassId) -> Vec<ClassId> {
        let data = &self.outline.classes[c.0 as usize];
        let mut out = Vec::new();
        for &t in data.interfaces.iter() {
            if let Some(ic) = self.ty_of(t).class() {
                out.push(ic);
            }
        }
        if out.is_empty() {
            out = self.program.class(c).interface_classes.clone();
        }
        out
    }

    /// Production: the iterables and the iterators of `sync*` functions. Their
    /// constructors receive the type of the elements and keep it under a private
    /// key; their own type, `$ti`, is made from it by a getter
    /// ([`FnEmitter::type_of_elements`]), at each of the few reads. dart2js leaves
    /// the type out when nobody reads it.
    ///
    /// [`FnEmitter::type_of_elements`]: crate::body::FnEmitter::type_of_elements
    pub(crate) fn typed_by_elements(&self, c: ClassId) -> bool {
        self.production()
            && self.sdk.is_some()
            && [self.sync_star_iterable, self.sync_star_iterator].contains(&Some(c))
    }

    /// The class (or a superclass) is generic: the constructor receives `_ti`.
    ///
    /// In the production profile only a class with type parameters of its own
    /// receives it: the rti of a class without them is closed (`C`, even
    /// under `extends S<int>`), and `instanceType` finds it through the
    /// constructor; the generic superclass's constructor gets `null` and
    /// stores it in `$ti` (`docs/JS-PRODUCAO-TAMANHO.md` §13.7).
    /// `DARTFORGE_JSPROD_CLOSED_TI=0` goes back to passing it.
    pub fn requires_rti(&self, c: ClassId) -> bool {
        if self.js_classes.contains_key(&c) {
            return false;
        }
        if self.production()
            && self.class_params[c.0 as usize].is_empty()
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_CLOSED_TI")
                .is_none_or(|v| v != "0")
        {
            return false;
        }
        let mut cur = Some(c);
        let mut guard = 0;
        while let Some(k) = cur {
            if !self.class_params[k.0 as usize].is_empty() {
                return true;
            }
            cur = self.superclass_of(k);
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        false
    }

    /// Public forwarded member in a native class: looks in the class and its
    /// superclasses (`getDispatchTarget`); `(function, is field)`.
    pub fn native_forwarded_member(
        &self,
        c: ClassId,
        name: &str,
        setter: bool,
    ) -> Option<(FunctionElementId, bool)> {
        let mut cur = Some(c);
        let mut guard = 0;
        while let Some(k) = cur {
            let class = self.program.class(k);
            let key = if setter {
                format!("{name}_=")
            } else {
                name.to_string()
            };
            if let Some(sym) = self.interner.lookup(&key) {
                if let Some(&fid) = class.instance_members.get(&sym) {
                    let f = self.program.function(fid);
                    if !f.abstract_ {
                        return Some((fid, f.kind == FunctionKind::ImplicitAccessor));
                    }
                }
            }
            for &mx in &class.mixin_classes {
                if let Some(r) = self.native_forwarded_member(mx, name, setter) {
                    return Some(r);
                }
            }
            cur = class.supertype_class;
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        None
    }

    /// The function has a `native;` body (equivalent to `external` in the SDK).
    pub fn has_native_body(&self, fid: FunctionElementId) -> bool {
        match self.program.function(fid).node {
            dartforge_elements::model::FunctionRef::Function { unit, function } => {
                matches!(
                    self.program.unit(unit).ast.function(function).body,
                    ast::FunctionBody::Native(_)
                )
            }
            _ => false,
        }
    }

    /// Web library of the SDK (the DDC's `_isWebLibrary`).
    pub fn is_web_library(&self, lib: LibraryId) -> bool {
        matches!(
            self.program.library(lib).uri.as_str(),
            "dart:html"
                | "dart:svg"
                | "dart:indexed_db"
                | "dart:web_audio"
                | "dart:web_gl"
                | "dart:web_sql"
                | "dart:html_common"
        )
    }

    /// Concrete (non-abstract) member in the chain of superclasses and mixins.
    ///
    /// A private `name` is a member of `library` only: a class of another
    /// library that declares the same private name declares another member.
    ///
    /// An enum's superclass is `_Enum` (the model gives it none), and the
    /// emitter writes each enum's `_enumToString`, abstract in `_Enum`: both
    /// are implementations the enum inherits, so its `noSuchMethod` does not
    /// get forwarders for `_name` and `_enumToString`, which would replace
    /// them and make `toString` and `name` throw.
    pub fn has_concrete_member(
        &self,
        c: ClassId,
        name: &str,
        setter: bool,
        library: LibraryId,
    ) -> bool {
        let private = name.starts_with('_');
        if private
            && self
                .unfit_private_member(c, name, setter, library)
                .is_some()
        {
            return false;
        }
        let mut seen = HashSet::default();
        let mut queue = vec![c];
        while let Some(k) = queue.pop() {
            if !seen.insert(k) {
                continue;
            }
            let class = self.program.class(k);
            let is_enum = class.kind == ClassKind::Enum;
            if is_enum && !setter && name == "_enumToString" && Some(library) == self.program.core {
                return true;
            }
            let same_member = !private || self.lib_of_class(k) == library;
            if let Some(mk) = self
                .declared_member(k, name, setter)
                .filter(|_| same_member)
            {
                let abstract_ = match mk {
                    MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f) => {
                        self.program.function(f).abstract_
                    }
                    MemberKind::Field(v) => self.abstract_variable(v),
                };
                if !abstract_ {
                    return true;
                }
            }
            queue.extend(class.mixin_classes.iter().copied());
            if let Some(s) = class.supertype_class {
                queue.push(s);
            } else if is_enum && let Some(e) = self.underscore_enum {
                queue.push(e);
            }
        }
        false
    }

    /// The member of `c`'s interface that `c` answers with a thrower because what
    /// it inherits as the implementation does not have its type
    /// (`OutlineTypes::unfit_private_members`).
    pub(crate) fn unfit_private_member(
        &self,
        c: ClassId,
        name: &str,
        setter: bool,
        library: LibraryId,
    ) -> Option<FunctionElementId> {
        let unfit = &self.outline.unfit_private_members;
        if unfit.is_empty() {
            return None;
        }
        let key = if setter {
            self.sym(&format!("{name}_="))?
        } else {
            self.sym(name)?
        };
        unfit.get(&(c, key, library)).copied()
    }

    /// What the method of `c` that forwards the member `fid` of its interface to
    /// `noSuchMethod` is made from (`OutlineTypes::forwarder`).
    pub(crate) fn forwarder(
        &self,
        c: ClassId,
        fid: FunctionElementId,
    ) -> dartforge_types::override_checks::Forwarder {
        let f = self.program.function(fid);
        let setter = f.kind == FunctionKind::Setter
            || (f.variable).is_some_and(|v| self.program.variable(v).setter == Some(fid));
        let key = match setter {
            true => self.sym(&format!("{}_=", self.name(f.name))),
            false => Some(f.name),
        };
        key.and_then(|k| (self.outline).forwarder(self.interner, c, k, f.library))
            .unwrap_or(dartforge_types::override_checks::Forwarder {
                class: c,
                function: fid,
                ty: None,
            })
    }

    /// The instance variable `v` is declared `abstract` (`abstract int x;`):
    /// only its implicit accessors carry the flag.
    pub fn abstract_variable(&self, v: VariableId) -> bool {
        let var = self.program.variable(v);
        let Some(c) = var.class else {
            return false;
        };
        self.program
            .class(c)
            .instance_members
            .get(&var.name)
            .is_some_and(|&f| {
                let f = self.program.function(f);
                f.variable == Some(v) && f.abstract_
            })
    }

    /// The class (itself or an ancestor, not counting Object) declares `noSuchMethod`.
    pub fn has_user_nsm(&self, c: ClassId) -> bool {
        let mut cur = Some(c);
        while let Some(k) = cur {
            if Some(k) == self.object {
                return false;
            }
            if self.declared_member(k, "noSuchMethod", false).is_some() {
                return true;
            }
            // With those that a mixin applies itself: `mixin class B = Object with N`.
            for mx in self.applied_mixins(k) {
                if self.declared_member(mx, "noSuchMethod", false).is_some() {
                    return true;
                }
            }
            cur = self.program.class(k).supertype_class;
        }
        false
    }

    /// Instance members declared in `k`, in declaration order (the function
    /// id is assigned by the outline in source order). The `instance_members`
    /// map is a `HashMap`: iterating it directly gives an order that changes
    /// from one run to the next.
    fn declared_members(&self, k: ClassId) -> Vec<(SymbolId, FunctionElementId)> {
        let mut v: Vec<(SymbolId, FunctionElementId)> = self
            .program
            .class(k)
            .instance_members
            .iter()
            .map(|(&s, &f)| (s, f))
            .collect();
        v.sort_by_key(|&(_, f)| f);
        v
    }

    /// Order of the instance member names of `c` as the CFE builds the
    /// `memberMap` of `ClassMembersNodeBuilder.build` (`members_node.dart`):
    /// the declared ones (getters and methods, then setters), the
    /// superclass's, the mixins' (an **abstract** mixin member does not enter
    /// as a `mixedInMember`, but through the interface of the application
    /// `S with M`, after `S`) and the interfaces', each name the first time it
    /// appears. The `noSuchMethod` forwarders are born in this order
    /// (`registerMemberComputation` → `ForwardingNode.finalize` →
    /// `cls.addProcedure`) and the DDC emits them in the order of
    /// `cls.procedures`. In deep hierarchies the CFE also separates class
    /// members from interface-only ones (`classMemberMap` before
    /// `interfaceMemberMap`); here the order is that of the depth-first
    /// search — deterministic in both cases.
    fn cfe_member_order(&self, c: ClassId) -> HashMap<String, usize> {
        fn visit(
            ctx: &Ctx,
            k: ClassId,
            seen: &mut HashSet<ClassId>,
            out: &mut HashMap<String, usize>,
        ) {
            if Some(k) == ctx.object || !seen.insert(k) {
                return;
            }
            let members = ctx.declared_members(k);
            for setters in [false, true] {
                for &(sym, _) in &members {
                    let key = ctx.interner.resolve(sym);
                    let (name, is_setter) = match key.strip_suffix("_=") {
                        Some(n) => (n, true),
                        None => (key, false),
                    };
                    if is_setter == setters && !out.contains_key(name) {
                        out.insert(name.to_string(), out.len());
                    }
                }
            }
            let class = ctx.program.class(k);
            if let Some(s) = class.supertype_class {
                visit(ctx, s, seen, out);
            }
            for &mx in &class.mixin_classes {
                visit(ctx, mx, seen, out);
            }
            for &i in class
                .interface_classes
                .iter()
                .chain(class.on_classes.iter())
            {
                visit(ctx, i, seen, out);
            }
        }
        let mut out = HashMap::default();
        visit(self, c, &mut HashSet::default(), &mut out);
        out
    }

    /// Abstract members (name, kind) reachable through the supertypes that
    /// have no concrete implementation, in the order in which the CFE creates
    /// the `noSuchMethod` forwarders (`Self::cfe_member_order`; a getter
    /// before the setter of the same name). It depends only on the declarations,
    /// so the rounds of the production profile compute it once.
    pub fn unimplemented_abstract(&self, c: ClassId) -> &[(String, MemberKind)] {
        let classes = self.unimplemented.get_or_init(|| {
            (0..self.program.classes.len())
                .map(|_| std::sync::OnceLock::new())
                .collect()
        });
        classes[c.0 as usize].get_or_init(|| self.find_unimplemented_abstract(c).into())
    }

    /// The classes of `library` that declare the private instance member `name`.
    /// That of an extension type is a static function, and overrides nothing.
    pub fn private_declarers(&self, library: LibraryId, name: SymbolId) -> &[ClassId] {
        self.private_declarers
            .get_or_init(|| {
                let mut declarers: HashMap<(LibraryId, SymbolId), Vec<ClassId>> =
                    HashMap::default();
                for (i, class) in self.program.classes.iter().enumerate() {
                    if class.kind == ClassKind::ExtensionType {
                        continue;
                    }
                    for &member in class.instance_members.keys() {
                        if self.interner.resolve(member).starts_with('_') {
                            declarers
                                .entry((class.library, member))
                                .or_default()
                                .push(ClassId(i as u32));
                        }
                    }
                }
                declarers
            })
            .get(&(library, name))
            .map_or(&[], Vec::as_slice)
    }

    fn find_unimplemented_abstract(&self, c: ClassId) -> Vec<(String, MemberKind)> {
        let mut out: Vec<(String, MemberKind)> = Vec::new();
        // The positions in `out` of the members of a name.
        let mut found: HashMap<String, Vec<usize>> = HashMap::default();
        let forwards = !self.libs[self.lib_of_class(c).0 as usize].is_sdk && self.has_user_nsm(c);
        let mut seen = HashSet::default();
        let mut queue = vec![c];
        while let Some(k) = queue.pop() {
            if !seen.insert(k) || Some(k) == self.object {
                continue;
            }
            for (sym, fid) in self.declared_members(k) {
                let f = self.program.function(fid);
                // A member of an implemented class is part of the interface
                // even when it is concrete there; what `c` inherits as an
                // implementation is excluded below (`has_concrete_member`).
                // The public ones of the SDK count only for a program class
                // whose own `noSuchMethod` receives them.
                if !f.abstract_
                    && (k == c
                        || self.libs[self.lib_of_class(k).0 as usize].is_sdk
                            && (!forwards || self.interner.resolve(sym).starts_with('_')))
                {
                    continue;
                }
                let key = self.interner.resolve(sym).to_string();
                let (name, setter) = match key.strip_suffix("_=") {
                    Some(n) => (n.to_string(), true),
                    None => (key.clone(), false),
                };
                // Two private members of different libraries share the name
                // but are different members.
                let same = |mk: &MemberKind| match mk {
                    MemberKind::Method(g) | MemberKind::Getter(g) | MemberKind::Setter(g) => {
                        !name.starts_with('_') || self.program.function(*g).library == f.library
                    }
                    MemberKind::Field(_) => true,
                };
                if found.get(&name).is_some_and(|members| {
                    members.iter().any(|&i| {
                        let mk = &out[i].1;
                        matches!(mk, MemberKind::Setter(_)) == setter && same(mk)
                    })
                }) {
                    continue;
                }
                if self.has_concrete_member(c, &name, setter, f.library) {
                    continue;
                }
                // The thrower has the signature of the interface's member, as the
                // method that calls `noSuchMethod` has.
                let fid = self
                    .unfit_private_member(c, &name, setter, f.library)
                    .unwrap_or_else(|| self.forwarder(c, fid).function);
                let f = self.program.function(fid);
                let mk = match f.kind {
                    FunctionKind::Getter => MemberKind::Getter(fid),
                    FunctionKind::Setter => MemberKind::Setter(fid),
                    FunctionKind::ImplicitAccessor => {
                        if setter {
                            MemberKind::Setter(fid)
                        } else {
                            MemberKind::Getter(fid)
                        }
                    }
                    _ => MemberKind::Method(fid),
                };
                found.entry(name.clone()).or_default().push(out.len());
                out.push((name, mk));
            }
            for s in &self.class_supers[k.0 as usize] {
                if let Some(sc) = s.class() {
                    queue.push(sc);
                }
            }
        }
        if out.len() > 1 {
            let order = self.cfe_member_order(c);
            let pos = |n: &str| order.get(n).copied().unwrap_or(usize::MAX);
            out.sort_by(|(na, ka), (nb, kb)| {
                let (sa, sb) = (
                    matches!(ka, MemberKind::Setter(_)),
                    matches!(kb, MemberKind::Setter(_)),
                );
                pos(na)
                    .cmp(&pos(nb))
                    .then_with(|| na.cmp(nb))
                    .then(sa.cmp(&sb))
            });
        }
        out
    }

    /// The function type every instance method named `name` has, in the whole
    /// program, when there is exactly one and it is closed and not generic:
    /// then the tear-off of any `name` method has that runtime type, whatever
    /// the receiver's class (an override with another type, an explicitly
    /// `covariant` parameter, whose forwarding stubs have another type, a method
    /// passing the call to `noSuchMethod` that takes more than it declares, a
    /// getter or a field of the same name anywhere give `None`).
    pub fn single_method_type(&self, name: dartforge_intern::SymbolId) -> Option<Ty> {
        let mut memo = self.single_method_types.borrow_mut();
        let map = memo.get_or_insert_with(|| {
            let mut map: HashMap<dartforge_intern::SymbolId, Option<Ty>> = HashMap::default();
            for f in self.outline.forwarders.values() {
                let function = self.program.function(f.function);
                if function.kind == FunctionKind::Function
                    && crate::module::forwarder_type(self, f.class, f.function)
                        != self.fn_ty(f.function)
                {
                    map.insert(function.name, None);
                }
            }
            for (i, f) in self.program.functions.iter().enumerate() {
                if f.class.is_none() || f.static_ || f.extension.is_some() {
                    continue;
                }
                if matches!(
                    f.kind,
                    FunctionKind::Constructor | FunctionKind::SyntheticConstructor
                ) {
                    continue;
                }
                // Setters live under `name=`: only their getter twin clashes.
                let key = match f.kind {
                    FunctionKind::Setter => continue,
                    _ => f.name,
                };
                // An explicitly `covariant` parameter makes the emitter write
                // forwarding stubs whose type has `Object?` there.
                let covariant = crate::own_sdk::ast_params(self, FunctionElementId(i as u32))
                    .iter()
                    .any(|p| p.covariant);
                let ty = if f.kind == FunctionKind::Function && !covariant {
                    Some(self.fn_ty(FunctionElementId(i as u32)))
                        .filter(|t| t.has_no_params())
                        .filter(
                            |t| matches!(t, Ty::Fn { type_params, .. } if type_params.is_empty()),
                        )
                } else {
                    None
                };
                match map.get(&key) {
                    None => {
                        map.insert(key, ty);
                    }
                    Some(prev) if prev.as_ref() != ty.as_ref() => {
                        map.insert(key, None);
                    }
                    _ => {}
                }
            }
            for v in self.program.variables.iter() {
                if v.class.is_some() && !v.static_ && v.extension.is_none() {
                    map.insert(v.name, None);
                }
            }
            map
        });
        map.get(&name).cloned().flatten()
    }

    /// The ids of `c`'s type parameters that are covariant by class: all of
    /// them, except the `in` and `inout` ones of the variance experiment (a
    /// parameter typed with those is not checked, and its tear-off keeps the
    /// declared type, as in DDC).
    pub fn covariant_param_ids(&self, c: ClassId) -> rustc_hash::FxHashSet<u32> {
        let variances: Vec<dartforge_types::table::Variance> = self
            .outline
            .classes
            .get(c.0 as usize)
            .map(|d| {
                d.type_params
                    .iter()
                    .map(|p| self.table.param(*p).variance)
                    .collect()
            })
            .unwrap_or_default();
        self.class_params[c.0 as usize]
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                !matches!(
                    variances.get(*i),
                    Some(
                        dartforge_types::table::Variance::Contravariant
                            | dartforge_types::table::Variance::Invariant
                    )
                )
            })
            .map(|(_, p)| p.id)
            .collect()
    }

    pub fn fn_ty(&self, fid: FunctionElementId) -> Ty {
        let data = &self.outline.functions[fid.0 as usize];
        let f = self.program.function(fid);
        if f.kind == FunctionKind::ImplicitAccessor {
            return self.var_ty(f.variable.expect("implicit accessor without a variable"));
        }
        // Rebuild from the parameters (does the constructors' `signature` ignore optional named ones? use it anyway).
        let mut pos = Vec::new();
        let mut opt = Vec::new();
        let mut named = Vec::new();
        for p in data.parameters.iter() {
            let t = self.ty_of(p.ty);
            match p.kind {
                ast::ParameterKind::Required => pos.push(t),
                ast::ParameterKind::Optional => opt.push(t),
                ast::ParameterKind::Named => {
                    let n = p
                        .external_name
                        .or(p.name)
                        .map(|s| self.interner.resolve(s).to_string())
                        .unwrap_or_default();
                    named.push((n, t, p.required));
                }
            }
        }
        named.sort_by(|a, b| a.0.cmp(&b.0));
        Ty::Fn {
            type_params: data
                .type_params
                .iter()
                .map(|p| self.ty_param_of(*p))
                .collect(),
            ret: Box::new(self.ty_of(data.return_type)),
            pos,
            opt,
            named,
            nullable: false,
        }
    }

    /// The instantiation to bounds of the type parameters `params` (id and
    /// bound): no bound is `dynamic`; a bound, with the
    /// parameters already instantiated substituted, in dependency order;
    /// those left in a bound cycle get the bound with the cycle's parameters
    /// as `dynamic` (the VM's `C` for `class C<T extends num>` is `C<num>`).
    /// Where the position of a parameter makes it `Never`, the analysis has
    /// the answer (`TypeParameterData::default_type`).
    pub fn bounds_instantiation(&self, params: &[(u32, Ty)]) -> Vec<Ty> {
        let ids: Vec<u32> = params.iter().map(|(id, _)| *id).collect();
        let mut done: HashMap<u32, Ty> = HashMap::default();
        for (id, bound) in params {
            let origin = self.param_origins.borrow().get(id).copied();
            match self.table.get_param(TypeParamId(origin.unwrap_or(*id))) {
                Some(data) => {
                    if let Some(t) = data.default_type {
                        done.insert(*id, self.ty_of(t));
                    } else if !data.explicit {
                        done.insert(*id, Ty::Dynamic);
                    }
                }
                // A parameter this compiler made up, whose bound may be the
                // implicit one.
                None if crate::own_sdk::is_top(self, bound) => {
                    done.insert(*id, Ty::Dynamic);
                }
                None => {}
            }
        }
        loop {
            let mut progress = false;
            for (id, b) in params {
                if done.contains_key(id) {
                    continue;
                }
                let mut used = Vec::new();
                b.collect_params(&mut used);
                if used
                    .iter()
                    .all(|u| !ids.contains(u) || done.contains_key(u))
                {
                    done.insert(*id, b.clone().subst_prop(&done));
                    progress = true;
                }
            }
            if !progress {
                break;
            }
        }
        let mut cycle = done.clone();
        for id in &ids {
            cycle.entry(*id).or_insert(Ty::Dynamic);
        }
        params
            .iter()
            .map(|(id, b)| match done.get(id) {
                Some(t) => t.clone(),
                None => b.clone().subst_prop(&cycle),
            })
            .collect()
    }

    /// The arguments of the generic type alias `td` written without them.
    pub fn typedef_defaults(&self, td: dartforge_elements::model::TypedefId) -> Vec<Ty> {
        let params: Vec<(u32, Ty)> = self.outline.typedefs[td.0 as usize]
            .type_params
            .iter()
            .map(|p| (p.0, self.ty_of(self.table.param(*p).bound)))
            .collect();
        self.bounds_instantiation(&params)
    }

    /// The type `C` of a generic class written without arguments.
    pub fn this_ty_default(&self, c: ClassId) -> Ty {
        let params: Vec<_> = self.class_params[c.0 as usize]
            .iter()
            .map(|p| (p.id, (*p.bound).clone()))
            .collect();
        Ty::Iface {
            class: c,
            args: self.bounds_instantiation(&params),
            nullable: false,
        }
    }

    /// The default type arguments of the generic member `fid`, for the calls
    /// that do not give them (`dynamic`). `keep` tells which type parameters of
    /// others they may mention; the rest are `dynamic`.
    pub fn default_type_arguments(
        &self,
        fid: FunctionElementId,
        keep: impl Fn(u32) -> bool,
    ) -> Vec<Ty> {
        let params: Vec<TyParam> = self.outline.functions[fid.0 as usize]
            .type_params
            .iter()
            .map(|p| self.ty_param_of(*p))
            .collect();
        self.default_arguments(&params, keep)
    }

    /// [`Self::default_type_arguments`] for the type parameters `params`.
    pub fn default_arguments(&self, params: &[TyParam], keep: impl Fn(u32) -> bool) -> Vec<Ty> {
        let bounds: Vec<_> = params.iter().map(|p| (p.id, (*p.bound).clone())).collect();
        let mut defaults = self.bounds_instantiation(&bounds);
        for d in &mut defaults {
            let mut free = Vec::new();
            d.collect_params(&mut free);
            if !free.into_iter().all(&keep) {
                *d = Ty::Dynamic;
            }
        }
        defaults
    }

    /// The `this` type of a class: `C<T1..Tn>`.
    pub fn this_ty(&self, c: ClassId) -> Ty {
        let args = self.class_params[c.0 as usize]
            .iter()
            .map(|p| Ty::Param {
                id: p.id,
                name: p.name.clone(),
                nullable: false,
            })
            .collect();
        Ty::Iface {
            class: c,
            args,
            nullable: false,
        }
    }

    /// Whether the member seen from `ty` is accessed through `dartx` (decided by the class that declares it).
    pub fn is_ext_member(&self, ty: &Ty, name: &str, setter: bool) -> bool {
        if name.starts_with('_') {
            return false;
        }
        let t = self.resolve_param_bound(ty);
        let class = match &t {
            Ty::Iface { class, .. } => *class,
            Ty::Fn { .. } => match self.function_ {
                Some(f) => f,
                None => return false,
            },
            Ty::Null => match self.null_ {
                Some(n) => n,
                None => return false,
            },
            _ => return false,
        };
        // Receiver of a native type (`_isSymbolizedMember`, compiler.dart:3311):
        // a (public) forwarded member that is a field or `external`/`native`
        // accesses the JS property directly, except (a) when it is `external`
        // in a web library with a non-nullable return — it needs the
        // definition's `checkNativeNonNull` — and (b) when `@JSName('x')`
        // renames it (`x != name`), because then the Dart name does not exist
        // on the JS object. Members with a Dart body are always `dartx` symbols.
        let impl_class = if Some(class) == self.int_
            || Some(class) == self.double_
            || Some(class) == self.num_
        {
            self.jsnumber
        } else if Some(class) == self.bool_ {
            self.jsbool
        } else if Some(class) == self.string_ {
            self.jsstring
        } else {
            None
        };
        let native_class = impl_class.or_else(|| self.native_set.contains(&class).then_some(class));
        if let Some(nc) = native_class {
            return match self.native_forwarded_member(nc, name, setter) {
                Some((fid, is_field)) => {
                    let f = self.program.function(fid);
                    let external = f.external || self.has_native_body(fid);
                    if !is_field && !external {
                        return true; // Dart body: always symbolized
                    }
                    // `_isNullCheckableNative`: only `external` procedures of a
                    // web library with a potentially non-nullable return, or one
                    // that finds the class of what it returns.
                    if !is_field && external && self.is_web_library(f.library) {
                        let ret = self.ty_of(self.outline.functions[fid.0 as usize].return_type);
                        if !ret.is_nullable()
                            || self.adopts_result(&ret)
                            || self.admits_any_object(&ret)
                        {
                            return true;
                        }
                    }
                    self.js_names.get(&fid.0).is_some_and(|j| j != name)
                }
                None => true,
            };
        }
        match self.lookup_member(&t, name, setter, self.lib_of_class(class)) {
            Some(m) => self.ext_set.contains(&m.class),
            None => self.ext_set.contains(&class),
        }
    }

    // -----------------------------------------------------------------------
    // Approximate subtyping and LUB
    // -----------------------------------------------------------------------

    /// Whether an `a` may be used where a `b` is expected, perhaps after a check
    /// at run time: a `dynamic` fits any type, also inside another one
    /// (`List<dynamic>` where a `List<int>` is). It only chooses between types.
    /// Before leaving out a check, or writing a body where it is called, the
    /// question is [`Self::proves_subtype`] (JS124, JS141).
    pub fn fits_with_check(&self, a: &Ty, b: &Ty) -> bool {
        self.subtype_depth(a, b, 0, false)
    }

    /// Whether every value of the static type `a` has the type `b`, by the
    /// subtyping of the language, where `dynamic` is a top type and nothing
    /// else. This is the question before dropping a test at run time: a cast, a
    /// type test, the test of a pattern. "No" may also mean "not known": the
    /// test then stays.
    pub fn proves_subtype(&self, a: &Ty, b: &Ty) -> bool {
        self.subtype_depth(a, b, 0, true)
    }

    fn subtype_depth(&self, a: &Ty, b: &Ty, depth: u32, proof: bool) -> bool {
        // A cycle of bounds (`X extends FutureOr<X>`) derives nothing, as in
        // `dartforge_types::subtyping`: the value is tested at run time.
        if depth > 24 {
            return false;
        }
        if a == b {
            return true;
        }
        match (a, b) {
            (_, Ty::Dynamic) | (_, Ty::Void) => true,
            (Ty::Dynamic | Ty::Void, b) if proof => match b {
                Ty::Iface {
                    class, nullable, ..
                } => *nullable && Some(*class) == self.object,
                Ty::FutureOr { arg, .. } => self.subtype_depth(a, arg, depth + 1, proof),
                _ => false,
            },
            (Ty::Dynamic, _) => true,
            (Ty::Never, _) => true,
            (
                _,
                Ty::Iface {
                    class, nullable, ..
                },
            ) if Some(*class) == self.object => {
                // `T <: Object` needs a bound that leaves `null` out (JS317).
                *nullable
                    || !(if proof {
                        self.is_potentially_nullable(a)
                    } else {
                        a.is_nullable()
                    })
            }
            (Ty::Null, b) => b.is_nullable(),
            (a, Ty::FutureOr { arg, nullable }) => {
                if a.is_nullable() && !*nullable {
                    return false;
                }
                let an = a.non_null();
                self.subtype_depth(&an, arg, depth + 1, proof)
                    || self.subtype_depth(&an, &self.t_future((**arg).clone()), depth + 1, proof)
            }
            (Ty::FutureOr { arg, nullable }, b) => {
                if *nullable && !b.is_nullable() {
                    return false;
                }
                self.subtype_depth(arg, b, depth + 1, proof)
                    && self.subtype_depth(&self.t_future((**arg).clone()), b, depth + 1, proof)
            }
            (Ty::Param { id, nullable, .. }, b) => {
                if let Ty::Param {
                    id: id2,
                    nullable: n2,
                    ..
                } = b
                {
                    if id == id2 {
                        return !*nullable || *n2;
                    }
                }
                if *nullable && !b.is_nullable() {
                    return false;
                }
                let bound = self.bound_of(*id);
                self.subtype_depth(&bound, b, depth + 1, proof)
            }
            (_, Ty::Param { .. }) => false,
            (
                Ty::Iface {
                    class, nullable, ..
                },
                Ty::Iface {
                    class: c2,
                    args: args2,
                    nullable: n2,
                },
            ) => {
                if *nullable && !*n2 {
                    return false;
                }
                let Some(sup) = self.as_super(&a.non_null(), *c2) else {
                    return false;
                };
                let _ = class;
                let sargs = sup.args();
                if sargs.len() != args2.len() {
                    return !proof;
                }
                sargs
                    .iter()
                    .zip(args2.iter())
                    .all(|(x, y)| self.subtype_depth(x, y, depth + 1, proof))
            }
            (
                Ty::Iface {
                    class, nullable, ..
                },
                Ty::Fn { nullable: n2, .. },
            ) => {
                let _ = (class, nullable, n2);
                false
            }
            (
                Ty::Fn { nullable, .. },
                Ty::Iface {
                    class,
                    nullable: n2,
                    ..
                },
            ) => (!*nullable || *n2) && Some(*class) == self.function_,
            (
                Ty::Fn {
                    type_params,
                    ret,
                    pos,
                    opt,
                    named,
                    nullable,
                },
                Ty::Fn {
                    type_params: tp2,
                    ret: r2,
                    pos: p2,
                    opt: o2,
                    named: n2,
                    nullable: nn2,
                },
            ) => {
                if *nullable && !*nn2 {
                    return false;
                }
                // The type parameters are not renamed here, so two generic
                // functions are only known to agree when they are equal; and
                // a call through `b` has to give what `a` requires.
                if proof
                    && (!type_params.is_empty()
                        || !tp2.is_empty()
                        || named.iter().any(|(n, _, required)| {
                            *required && !n2.iter().any(|m| m.0 == *n && m.2)
                        }))
                {
                    return false;
                }
                if !self.subtype_depth(ret, r2, depth + 1, proof) {
                    return false;
                }
                if pos.len() > p2.len() || pos.len() + opt.len() < p2.len() + o2.len() {
                    return false;
                }
                for (i, t2) in p2.iter().chain(o2.iter()).enumerate() {
                    let t1 = if i < pos.len() {
                        &pos[i]
                    } else {
                        &opt[i - pos.len()]
                    };
                    if !self.subtype_depth(t2, t1, depth + 1, proof) {
                        return false;
                    }
                }
                for (n, t2, _) in n2 {
                    match named.iter().find(|(m, _, _)| m == n) {
                        Some((_, t1, _)) => {
                            if !self.subtype_depth(t2, t1, depth + 1, proof) {
                                return false;
                            }
                        }
                        None => return false,
                    }
                }
                true
            }
            (
                Ty::Record {
                    pos,
                    named,
                    nullable,
                },
                Ty::Record {
                    pos: p2,
                    named: n2,
                    nullable: nn2,
                },
            ) => {
                (!*nullable || *nn2)
                    && pos.len() == p2.len()
                    && named.len() == n2.len()
                    && pos
                        .iter()
                        .zip(p2)
                        .all(|(x, y)| self.subtype_depth(x, y, depth + 1, proof))
                    && named.iter().zip(n2).all(|((a, x), (b, y))| {
                        a == b && self.subtype_depth(x, y, depth + 1, proof)
                    })
            }
            (
                Ty::Record { nullable, .. },
                Ty::Iface {
                    class,
                    nullable: n2,
                    ..
                },
            ) => (!*nullable || *n2) && Some(*class) == self.record_,
            _ => false,
        }
    }

    /// Least upper bound (approximate).
    pub fn lub(&self, a: &Ty, b: &Ty) -> Ty {
        if a == b {
            return a.clone();
        }
        match (a, b) {
            (Ty::Never, x) | (x, Ty::Never) => x.clone(),
            (Ty::Null, x) | (x, Ty::Null) => x.with_nullable(true),
            (Ty::Dynamic, _) | (_, Ty::Dynamic) => Ty::Dynamic,
            (Ty::Void, _) | (_, Ty::Void) => Ty::Void,
            _ => {
                let nullable = a.is_nullable() || b.is_nullable();
                // For a type that is neither of the two: `T` and `int` give
                // `Object?`.
                let either_null =
                    || self.is_potentially_nullable(a) || self.is_potentially_nullable(b);
                let an = a.non_null();
                let bn = b.non_null();
                if self.proves_subtype(&an, &bn) {
                    return bn.with_nullable(nullable);
                }
                if self.proves_subtype(&bn, &an) {
                    return an.with_nullable(nullable);
                }
                // `T extends dynamic` and another type give `dynamic`, whose value is
                // checked where a type is asked of it.
                if [&an, &bn].into_iter().any(|t| {
                    matches!(t, Ty::Param { .. }) && self.resolve_param_bound(t).is_dynamic()
                }) {
                    return Ty::Dynamic;
                }
                // int/double → num
                if self.is_num_like(&an) && self.is_num_like(&bn) {
                    return self.t_num().with_nullable(nullable);
                }
                // Same class: lub of the arguments.
                if let (
                    Ty::Iface {
                        class: ca,
                        args: aa,
                        ..
                    },
                    Ty::Iface {
                        class: cb,
                        args: ab,
                        ..
                    },
                ) = (&an, &bn)
                {
                    if ca == cb && aa.len() == ab.len() {
                        let args = aa
                            .iter()
                            .zip(ab.iter())
                            .map(|(x, y)| self.lub(x, y))
                            .collect();
                        return Ty::Iface {
                            class: *ca,
                            args,
                            nullable,
                        };
                    }
                }
                // Look for a common superclass in the `extends` chain of `a`.
                if let (Ty::Iface { .. }, Ty::Iface { .. }) = (&an, &bn) {
                    let mut cur = Some(an.clone());
                    while let Some(t) = cur {
                        if self.proves_subtype(&bn, &t) {
                            return t.with_nullable(either_null());
                        }
                        let supers = self.direct_supers(&t);
                        cur = supers.first().cloned();
                    }
                }
                if let (Ty::Fn { .. }, Ty::Fn { .. }) = (&an, &bn) {
                    return self
                        .function_
                        .map(Ty::iface)
                        .unwrap_or(Ty::Dynamic)
                        .with_nullable(nullable);
                }
                self.t_object().with_nullable(either_null())
            }
        }
    }

    // -----------------------------------------------------------------------
    // Names
    // -----------------------------------------------------------------------

    pub fn lib_of_class(&self, c: ClassId) -> LibraryId {
        self.program.class(c).library
    }

    pub fn lib_ident(&self, lib: LibraryId) -> &str {
        &self.libs[lib.0 as usize].ident
    }

    /// The JS key of a named parameter: the Dart name, or the short one of the
    /// production profile (`Liveness::named_key_of`). The same map applies at the
    /// call, in the function's prologue and in the rti recipe of the function
    /// type.
    pub fn named_key(&self, name: &str) -> String {
        self.filter
            .and_then(|f| f.named_key_of(name))
            .unwrap_or(name)
            .to_string()
    }

    /// rti recipe prefix of the class: `core|int`, `main|P`. In SDK mode
    /// (production profile), the program's library is a short label
    /// ([`crate::recipe_tag`]): the part before the `|` is opaque to the
    /// runtime (`_rtiToString` only reads what comes after it), and the full
    /// library name repeated in every recipe was ~20% of the file
    /// (`docs/JS-PRODUCAO-TAMANHO.md` §3.2).
    ///
    /// In SDK mode the recipe is a short id (`|a`, `|bK`,
    /// `docs/JS-PRODUCAO-TAMANHO.md` §9.5): the leading `|` is an identifier
    /// for the recipe *parser* (`Recipe.isIdentifierStart`) and marks the
    /// recipe for the verifier and the rules (`emit_js_production::regras`);
    /// the name that `_rtiToString` shows comes from the table the production
    /// profile puts into `unmangleGlobalNameIfPreservedAnyways`.
    /// The name of the type variable `name` of class `c` in recipes and in
    /// the rti rules (`List.E`). With the short class ids of the production
    /// profile it is the class's id (`|h.E`): the recipe parser reads any
    /// identifier with a period as a type variable, and only the rules give
    /// it meaning. `DARTFORGE_JSPROD_SHORT_TYPE_VARIABLES=0` keeps the class
    /// name.
    ///
    /// With [`Ctx::positional_type_variables`] the variable is named by its
    /// position among the class's type parameters (`|h.0`), and the rules
    /// carry no substitution entries: the patched `evalTypeVariable` derives
    /// them (`sdk_patches.rs`).
    pub fn type_var_key(&self, c: ClassId, name: &str) -> String {
        if self.positional_type_variables()
            && let Some(i) = self.class_params[c.0 as usize]
                .iter()
                .position(|p| p.name == name)
        {
            return format!("{}.{i}", self.class_recipe(c));
        }
        if self.sdk.is_some()
            && self.short_recipe
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_SHORT_TYPE_VARIABLES")
                .is_none_or(|v| v != "0")
        {
            return format!("{}.{name}", self.class_recipe(c));
        }
        format!("{}.{name}", self.class_name(c))
    }

    /// Whether class type variables are named by position in recipes and
    /// left out of the rti rules (production, SDK mode). The rules list
    /// every transitive supertype with its type arguments in the class's
    /// environment, and a class's own parameter `i` is always the recipe
    /// `i + 1` there (`module.rs::emit_rules_with`), so the substitution
    /// entries (`"|h.E": "1"`, `"|c.E": "1"` next to `"|c": ["1"]`) repeat
    /// what the patched `_Universe.evalTypeVariable` derives from the name:
    /// `C.k` is `k + 1` in an environment of class `C` and the `k`-th
    /// argument of the `C` supertype entry otherwise. Requires the patch
    /// (its `_positionalTypeVariable` must exist in `dart:_rti`).
    /// `DARTFORGE_JSPROD_POSITIONAL_TYPE_VARIABLES=0` keeps the names.
    pub fn positional_type_variables(&self) -> bool {
        *self.emission.positional_type_variables.get_or_init(|| {
            self.sdk.is_some()
                && dartforge_elements::env_switch!("DARTFORGE_JSPROD_POSITIONAL_TYPE_VARIABLES")
                    .is_none_or(|v| v != "0")
                && self.program.libraries.iter().any(|l| {
                    l.uri == "dart:_rti"
                        && self
                            .interner
                            .lookup("_positionalTypeVariable")
                            .is_some_and(|n| l.declared.contains_key(&n))
                })
        })
    }

    pub fn class_recipe(&self, c: ClassId) -> String {
        let lib = self.lib_of_class(c);
        if self.sdk.is_some() && self.short_recipe {
            if let Some(id) = self.filter.and_then(|f| f.recipe_id(c)) {
                return format!("|{id}");
            }
            let ids = self
                .emission
                .recipe_ids
                .get_or_init(|| crate::recipe_ids(self.program, self.interner));
            return format!("|{}", ids[c.0 as usize]);
        }
        if self.sdk.is_some() && !self.libs[lib.0 as usize].is_sdk {
            return format!("{}|{}", crate::recipe_tag(lib), self.class_name(c));
        }
        format!("{}|{}", self.lib_ident(lib), self.class_name(c))
    }

    /// [`Ctx::class_recipe`] of the class `name` of `uri`; `fallback` if it
    /// does not exist in the program.
    pub fn recipe_of(&self, uri: &str, name: &str, fallback: &str) -> String {
        let class = self
            .program
            .libraries
            .iter()
            .position(|l| l.uri == uri)
            .and_then(|i| {
                let sym = self.interner.lookup(name)?;
                match self
                    .program
                    .library(LibraryId(i as u32))
                    .declared
                    .get(&sym)?
                    .getter
                {
                    Some(Element::Class(c)) => Some(c),
                    _ => None,
                }
            });
        class.map_or_else(|| fallback.to_string(), |c| self.class_recipe(c))
    }

    /// How many type parameters the class declares.
    ///
    /// Uses `class_params` when it already exists and the outline while
    /// `compute_hierarchy` is still building it.
    pub fn class_arity(&self, c: ClassId) -> usize {
        match self.class_params.get(c.0 as usize) {
            Some(p) => p.len(),
            None => self
                .outline
                .classes
                .get(c.0 as usize)
                .map_or(0, |k| k.type_params.len()),
        }
    }

    /// Whether `e` (of the unit `unit`) is the target of a compound assignment
    /// (`+=`, `??=`…) or of `++`/`--`. The common inference records the read
    /// type of these targets on the assignment node and not on the target
    /// (like the analyzer, which gives `readType` to the
    /// `AssignmentExpression`), so the static type of the target does not
    /// count as the read type. Computed once per unit.
    pub fn is_write_target(&self, unit: dartforge_elements::model::UnitId, e: ast::ExprId) -> bool {
        let targets = self
            .write_targets
            .borrow_mut()
            .entry(unit.0)
            .or_insert_with(|| {
                let mut v = HashSet::default();
                for x in &self.program.unit(unit).ast.exprs {
                    match &x.kind {
                        ast::ExprKind::Assign { op, target, .. }
                            if *op != ast::AssignOp::Assign =>
                        {
                            v.insert(target.0);
                        }
                        ast::ExprKind::Unary {
                            op:
                                ast::UnaryOp::PrefixInc
                                | ast::UnaryOp::PrefixDec
                                | ast::UnaryOp::PostfixInc
                                | ast::UnaryOp::PostfixDec,
                            operand,
                        } => {
                            v.insert(operand.0);
                        }
                        _ => {}
                    }
                }
                std::rc::Rc::new(v)
            })
            .clone();
        targets.contains(&e.0)
    }

    /// Arguments of an interface at the declared arity: a **raw** type
    /// (`Caixa` meaning `Caixa<dynamic>`) receives one `dynamic` per missing
    /// parameter.
    ///
    /// The `rti` requires one argument per declared parameter —
    /// `_areArgumentsSubtypes` (`rti.dart:3676`) has
    /// `assert(length == _Utils.arrayLength(tArgs))`, and a raw recipe brings
    /// the application down at the first `is`/`as` that goes through it.
    /// `dartdevc` emits `raw|Caixa<@>` and never `raw|Caixa` (the name without
    /// arguments only appears as a **key** of `addRules`/`addRtiResources`,
    /// which is something else).
    pub fn args_at_arity<'t>(&self, class: ClassId, args: &'t [Ty]) -> std::borrow::Cow<'t, [Ty]> {
        let n = self.class_arity(class);
        if args.len() >= n {
            return std::borrow::Cow::Borrowed(args);
        }
        let mut v = args.to_vec();
        v.resize(n, Ty::Dynamic);
        std::borrow::Cow::Owned(v)
    }

    pub fn sym(&self, name: &str) -> Option<SymbolId> {
        self.interner.lookup(name)
    }

    /// The element key of a constructor name: explicit `new` and an omitted
    /// name both denote the unnamed constructor.
    pub fn constructor_symbol(&self, name: Option<ast::Name>) -> Option<SymbolId> {
        match name {
            Some(n) if self.name(n.sym) != "new" => Some(n.sym),
            _ => self.empty_sym,
        }
    }

    pub fn name(&self, s: SymbolId) -> &str {
        self.interner.resolve(s)
    }

    pub fn unit(&self, u: UnitId) -> &'a dartforge_elements::model::Unit {
        self.program.unit(u)
    }

    /// Extensions visible in a library: those declared in it and in the
    /// imported ones (and in `dart:core`).
    pub fn visible_extensions(&self, lib: LibraryId) -> Vec<ExtensionId> {
        if let Some(v) = self.extension_memo.borrow().get(&lib) {
            return v.clone();
        }
        // Those the common inference sees: declared in the library or brought
        // by a non-deferred import, after `show`/`hide`.
        let v = dartforge_types::inference::accessible_extensions_of(self.program, lib);
        self.extension_memo.borrow_mut().insert(lib, v.clone());
        v
    }
}

/// Derives the identifiers and module paths of the libraries.
fn compute_libs(program: &Program) -> Vec<LibInfo> {
    // Directory of the entry point, for relative paths.
    let entry_dir: Option<String> = program.entry.and_then(|e| {
        let lib = program.library(e);
        let uri = &lib.uri;
        uri.strip_prefix("file:///").map(|p| {
            let p = p.replace('\\', "/");
            match p.rfind('/') {
                Some(i) => p[..=i].to_string(),
                None => String::new(),
            }
        })
    });
    let mut used: HashSet<String> = HashSet::default();
    let mut infos = Vec::with_capacity(program.libraries.len());
    for lib in &program.libraries {
        let uri = &lib.uri;
        let info = if let Some(name) = uri.strip_prefix("dart:") {
            // The runtime is the `dart` object and `dart:_rti` is `dart_rti`
            // (the names of the DDC contract); the rti recipe still goes by the
            // path (`_rti|Rti`), which is the `ident`.
            let js_var = match name {
                "_runtime" => "dart",
                "_rti" => "dart_rti",
                n => n,
            };
            LibInfo {
                ident: name.to_string(),
                module_path: String::new(),
                is_sdk: true,
                js_var: js_var.to_string(),
            }
        } else if let Some(rest) = uri.strip_prefix("package:") {
            let path = rest.strip_suffix(".dart").unwrap_or(rest);
            let ident = path_ident(path);
            LibInfo {
                ident: ident.clone(),
                module_path: format!("packages/{path}.js"),
                is_sdk: false,
                js_var: format!("L${ident}"),
            }
        } else {
            let p = uri
                .strip_prefix("file:///")
                .unwrap_or(uri)
                .replace('\\', "/");
            let rel = match &entry_dir {
                Some(d) if p.starts_with(d.as_str()) => p[d.len()..].to_string(),
                _ => p.replace(':', "_"),
            };
            let stem = rel.strip_suffix(".dart").unwrap_or(&rel).to_string();
            let ident = path_ident(&stem);
            LibInfo {
                ident: ident.clone(),
                module_path: format!("{stem}.js"),
                is_sdk: false,
                js_var: format!("L${ident}"),
            }
        };
        let mut info = info;
        if !info.is_sdk {
            let mut candidate = info.ident.clone();
            let mut n = 1;
            while used.contains(&candidate) {
                candidate = format!("{}${n}", info.ident);
                n += 1;
            }
            used.insert(candidate.clone());
            info.js_var = format!("L${candidate}");
            info.ident = candidate;
        }
        infos.push(info);
    }
    infos
}

/// `lib/src/a-b` → `lib__src__a_b`, with invalid characters escaped.
pub fn path_ident(path: &str) -> String {
    let mut out = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' | '\\' => out.push_str("__"),
            '-' => out.push('_'),
            '.' => {
                if chars.peek() == Some(&'.') {
                    chars.next();
                    out.push_str("__");
                } else {
                    out.push('.');
                }
            }
            _ => out.push(c),
        }
    }
    let mut res = String::new();
    for c in out.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            res.push(c);
        } else {
            res.push_str(&format!("${}", c as u32));
        }
    }
    if res.chars().next().is_some_and(|c| c.is_ascii_digit()) || js::is_reserved(&res) {
        res.insert(0, '$');
    }
    res
}
