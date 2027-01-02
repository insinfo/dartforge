//! Body emitter: scopes, local types, rti environment and statements.

use crate::async_machine::{TAKEN, deliver};
use crate::ctx::{Ctx, Member, MemberKind};
use crate::js::{self, Js, P_ASSIGN, P_COND, P_UNARY, Writer};
use crate::module::ModState;
use crate::ty::{ParameterTypes, Ty};
use dartforge_elements::model::{
    ClassId, Element, FunctionElementId, FunctionKind, LibraryId, UnitId,
};
use dartforge_frontend::ast::{
    self, Ast, CollectionElement, ExprId, ExprKind, ForInTarget, FunctionBody, PatternKind, StmtId,
    StmtKind, UnaryOp,
};
use dartforge_intern::SymbolId;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

/// JS parameters, prologue and declaration-ordered (kind, Dart name, JS name).
///
/// ```
/// use dartforge_emit_js::body::ParameterDeclaration;
/// let declaration: ParameterDeclaration = (String::new(), String::new(), vec![]);
/// assert!(declaration.2.is_empty());
/// ```
pub type ParameterDeclaration = (String, String, Vec<ParameterName>);

/// A declared parameter: its kind, its Dart name and its JS name.
pub type ParameterName = (ast::ParameterKind, String, String);

/// The JS names of the parameters of an `async` or `sync*` function
/// ([`FnEmitter::own_parameters`]): only its own body changes them.
#[derive(Default)]
pub struct OwnParameters {
    names: Vec<String>,
    /// The ones that the body of a `sync*` writes: each of its iterators has its
    /// own.
    written: Vec<String>,
}

/// Local variable in scope.
#[derive(Clone, Debug)]
pub struct Local {
    pub js: String,
    pub ty: Ty,
    /// `late x = init`: initializer evaluated on the first read.
    pub lazy_init: Option<String>,
    /// `late x;`: a read checks initialization, also of a nullable type.
    pub late_check: bool,
    /// `late final x;`: a single assignment only.
    pub late_final: bool,
    /// Declared `late`: the text that its variable holds until it has a value
    /// ([`FnEmitter::declare_late`]).
    pub late: Option<&'static str>,
    /// A final local initialized by a non-`const` list literal: always a
    /// growable JavaScript array (`crate::proven_array`).
    pub array: bool,
    /// An `array` local whose element type may be wider than its array's:
    /// initialized by a read through a receiver with wider type arguments
    /// (`final l = b.items;` with `Box<Object> b = Box<int>()`) or from such
    /// a local, or declared with a type that is not a `List` and promoted
    /// later (`final Object o = [1];`) ([`FnEmitter::array_element_exact`]).
    /// Reads use it as an array; a store of an element keeps the array's
    /// check (JS311).
    pub wide_array: bool,
    /// A final local that holds a list of the browser
    /// ([`FnEmitter::host_list_value`]).
    pub host_list: Option<ClassId>,
    /// A final local without a declared type, initialized by a generative
    /// constructor call: its runtime type is exactly its static type, type
    /// arguments included (a covariant field written through it needs no
    /// check, `crate::module::checked_setter_key`).
    pub exact: bool,
    /// A `const` local: its value is a canonical constant.
    pub constant: bool,
    /// The text of the value of a `const` local, when it means the same
    /// anywhere in the module (`crate::const_slots::is_closed`).
    pub value: Option<String>,
    /// Declared by a statement without a value, or with `null`.
    pub starts_null: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsyncKind {
    None,
    Async,
    AsyncStar,
    SyncStar,
}

/// State saved on entering a nested function body.
pub struct SavedFn {
    fresh_lists: HashMap<ExprId, crate::fresh_list_append::FreshList>,
    temps: Vec<String>,
    temp_counter: u32,
    async_kind: AsyncKind,
    never_waits: bool,
    ret_ty: Ty,
    returns: Vec<Ty>,
    w: Writer,
    label_counter: u32,
    fn_type_params: Vec<(u32, String)>,
    is_static: bool,
    switch_labels: Vec<(Option<String>, usize)>,
    checks: crate::checks::Checks,
    fn_scope: usize,
}

pub struct FnEmitter<'m, 'a> {
    pub ctx: &'m Ctx<'a>,
    pub m: &'m ModState,
    /// The run-time checks the body being emitted writes (the level's
    /// defaults and the member's `dart2js` pragmas, [`crate::checks`]).
    pub checks: crate::checks::Checks,
    pub unit: UnitId,
    pub lib: LibraryId,
    pub class: Option<ClassId>,
    pub is_static: bool,
    pub scopes: Vec<HashMap<SymbolId, Local>>,
    /// Where the scopes of the function being written begin in `scopes`.
    fn_scope: usize,
    /// Function type parameters in scope (innermost first): (id, JS name).
    pub fn_type_params: Vec<(u32, String)>,
    pub temps: Vec<String>,
    pub temp_counter: u32,
    pub async_kind: AsyncKind,
    /// In the initializer of a `late` local, which may run in any read, in a
    /// closure too: Dart has no `await` there.
    pub(crate) never_waits: bool,
    pub ret_ty: Ty,
    /// The expressions inside a deferred access the outer one already checked
    /// (`deferred.rs`).
    pub deferred_checked: rustc_hash::FxHashSet<ExprId>,
    /// The expressions whose context only guides inference: the coercions
    /// (implicit `call` tear-off, downcast) apply to the enclosing expression
    /// (`_shouldSkipImplicitCallReferenceDueToForm`).
    pub uncoerced: rustc_hash::FxHashSet<ExprId>,
    /// The next [`Self::emit_method_call`] calls a member through an implicit
    /// `this` (`m(arg)`): the identifier.
    pub implicit_this_call: Option<ExprId>,
    /// The member `a.g` that the next [`Self::emit_target`] reads, when `a` goes to
    /// a temporary of [`Self::before_read`], and the call of that one.
    pub held_access: Option<(ExprId, ExprId)>,
    /// What runs before the value that the call being written calls is read: the
    /// call, by its first argument, and the assignments of its temporaries
    /// ([`Self::emit_called_value`]).
    pub before_read: Option<(ExprId, Vec<String>)>,
    /// The out-of-scope type parameters whose bounds `Self::recipe` is
    /// expanding (an F-bound must not recurse forever).
    pub expanding_bounds: std::cell::RefCell<Vec<u32>>,
    /// The constructor being written, for the default values that it inherits.
    pub(crate) constructor: Option<FunctionElementId>,
    /// Generic constructor tear-offs made through a type alias, by their
    /// code: an implicit instantiation of one is the alias instantiated
    /// (`Bounded.new` in an `C<int> Function(int)` context is `C<int>.new`).
    pub alias_tearoffs:
        rustc_hash::FxHashMap<String, (dartforge_elements::model::TypedefId, String)>,
    pub returns: Vec<Ty>,
    pub w: Writer,
    pub label_counter: u32,
    /// Stack of cascade targets: (js, type).
    pub cascade: Vec<(String, Ty)>,
    /// The `switch` statements being emitted, innermost last: the JS label
    /// that an unlabeled `break` of its cases leaves (`None`: a plain
    /// `break` does), and the length of `continue_scopes` when its cases
    /// began. Every loop pushes onto `continue_scopes`, so a longer stack
    /// means that the `break` is inside a loop of the case and leaves that
    /// loop instead.
    pub switch_labels: Vec<(Option<String>, usize)>,
    /// Dart → JS labels.
    pub labels: Vec<(String, String)>,
    /// In signature mode (`_ti` as the class environment).
    pub sig_mode: bool,
    pub unique: u32,
    pub in_constructor: bool,
    pub factory_ti: bool,
    pub is_closure_body: bool,
    pub rethrow_var: Vec<String>,
    pub pending_promotions: Vec<(SymbolId, Ty)>,
    /// Promotions valid when the condition is false (`x is! T`).
    pub negated_promotions: Vec<(SymbolId, Ty)>,
    pub pending_prefix: Vec<String>,
    pub extension_this: Option<Ty>,
    pub current_extension: Option<dartforge_elements::model::ExtensionId>,
    /// Extension type (erased, not interop) that owns the member being emitted:
    /// its statics are reachable without qualification (`crate::extension_type`).
    pub extension_type: Option<ClassId>,
    /// Explicitly applied extension (`Ext(x).m`), consumed by the next access.
    pub(crate) forced_ext: Option<crate::expr::ExtensionAccess>,
    /// [`Self::match_type`] binds a parameter matched against `Never` (the
    /// context of an implicit instantiation, where `Never` is a solution).
    pub match_never: std::cell::Cell<bool>,
    /// JS names of the parameters declared in this function
    /// ([`FnEmitter::declare`] does not reuse them).
    pub param_names: Vec<String>,
    /// Null-aware receivers of the compound assignment being emitted
    /// (`FnEmitter::emit_compound`).
    pub compound_guards: Vec<crate::expr::Guard>,
    /// Assignment pattern: the variables already exist.
    pub pattern_assign: bool,
    /// The variables that a pattern declares are temporaries of the function
    /// (a `switch` expression written as a chain of conditionals, without a
    /// block of its own).
    pub hoist_pattern_vars: bool,
    /// The variables of the `switch` expression cases being written that a
    /// closure inside them captures. Being temporaries of the function, each
    /// closure that names one gets its own copy of it
    /// (`FnEmitter::closure_copies_of`).
    pub closure_copies: Vec<(dartforge_intern::SymbolId, String)>,
    /// Inside a constant expression (implicit instantiations become `dart.const`).
    pub in_const: bool,
    /// The initializer of a lazy static or top-level variable, outside any
    /// closure: it runs once, so its constants need no per-site slot
    /// (`crate::const_slots`).
    pub evaluated_once: bool,
    /// Arguments of a JS interop call: functions go through
    /// `dart.assertInterop` (except a direct `allowInterop(...)`).
    pub interop_args: bool,
    /// `case` labels reachable by `continue`: (Dart name, JS label of the
    /// loop, the assignment of the state variable that selects the case).
    pub case_labels: Vec<(String, String, String)>,
    /// What an unlabeled `continue` would continue in JavaScript, innermost
    /// last: a loop (false) or the `while (true)` of a `switch` with case
    /// labels (true), where it needs the label of the enclosing loop.
    pub continue_scopes: Vec<bool>,
    /// The JavaScript label of each enclosing loop, if it has one.
    loops: Vec<Option<String>>,
    /// The body is not a method of a JavaScript class (a constructor, emitted
    /// as `C.new = function() {…}`): `super` is not valid there, and
    /// `super.x` goes through the superclass's prototype with `this` as the
    /// receiver.
    pub explicit_super: bool,
    /// The `_` symbol when the library has wildcards (Dart 3.7): a local,
    /// parameter or type parameter with that name does not bind a name.
    pub wildcard: Option<SymbolId>,
    /// The parameters named with a wildcard, keyed by the start of the name in
    /// the source: no scope has them, but the type of the function, the check
    /// of a covariant parameter and the constructor (`this._`, `super._`)
    /// still need them. Read through [`FnEmitter::param_local`].
    pub wildcard_params: HashMap<usize, Local>,
    /// The library has dot shorthands (Dart 3.10).
    pub shorthands: bool,
    /// Context (*shorthand context*) of each dot shorthand at the root of a
    /// selector chain being emitted: registered by the outermost node of the
    /// chain, and undone when it finishes.
    pub shorthand_contexts: HashMap<ExprId, Option<Ty>>,
    /// Depth of speculative emission (`type_of`): language errors count only
    /// outside it.
    pub speculating: u32,
    /// The `x[i]` target of an `x[i] = v` whose value is discarded (an
    /// expression statement): [`FnEmitter::emit_index_set`] then needs no
    /// temporary for the value. Also that of an `x[i] op= v`, whose write then
    /// converts the index before the read.
    pub discarded_index_target: Option<ExprId>,
    /// Type parameters of local generic functions in scope, from the `TypeTable`
    /// (the ones the shared inference uses) to the `Ty::Param` with its own id
    /// that the emitter created ([`Ctx::fresh_param`]): translates the shared
    /// types that mention them ([`FnEmitter::common_ty_in_scope`]).
    pub shared_params: HashMap<u32, Ty>,
    /// Emitting an argument of `JS()` in SDK mode (`crate::own_sdk`): a type
    /// literal comes out as a raw rti and a static *tear-off* without `dart.fn`.
    pub in_foreign_js: bool,
    /// Proven raw selectors only inside the guarded branch of a typed read loop.
    pub(crate) typed_loop_raw: HashMap<ExprId, Ty>,
    /// The list and the counter of each loop being written whose reads `nodes[i]` are in
    /// range ([`FnEmitter::page_walk`]).
    pub(crate) page_walks: Vec<(SymbolId, SymbolId)>,
    /// Certified SDK modulo-result comparison; no class-wide numeric assumptions.
    pub(crate) sdk_number_comparison: Option<ExprId>,
    /// Confined fresh-list append sites certified in this function body.
    pub(crate) fresh_list_append: HashMap<ExprId, crate::fresh_list_append::FreshList>,
    /// Modulo nodes certified in the current unescaped nonnegative counter.
    pub(crate) counter_modulo: HashSet<ExprId>,
    /// The never-negative locals of the body being emitted (production).
    pub(crate) nonnegative: Option<crate::nonnegative::NonNegative>,
    /// The list literal that a `for-in` iterates directly (production): it
    /// never escapes the loop, so it is a bare JavaScript array.
    pub(crate) bare_list: Option<ExprId>,
    /// Nesting of inlined accessor bodies ([`crate::accessor_inline`]).
    pub inline_depth: u32,
    /// The values of the parameters of the inlined calls being written that
    /// read without effect (`crate::call_inline`).
    pub inline_pure: Vec<String>,
    /// Nesting of closures inside the member being emitted.
    pub fn_depth: u32,
    /// Nesting of `try` statements (body, `catch` and `finally`) around the
    /// code being emitted.
    pub try_depth: u32,
    /// The accesses of the final fields of `this` read in the body of an
    /// instance method, by placeholder index ([`crate::accessor_inline`]).
    pub this_fields: Option<Vec<String>>,
    /// The JavaScript label of the `for` or `await for` about to be emitted,
    /// whose code may start with something else than the loop.
    pub loop_label: Option<String>,
}

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// `var (a, b) = e;` / `final [x, y] = e;`: the value in a temporary, the
    /// pattern's variables declared and the pattern test (irrefutable in Dart;
    /// the test only remains where the static type is not enough).
    pub(crate) fn emit_pattern_variables(
        &mut self,
        pattern: ast::PatternId,
        value: ExprId,
    ) -> Vec<(SymbolId, Ty, String)> {
        let (vjs, vty) = self.emit_expr(value, None);
        let t = self.temp();
        crate::emit_line!(self.w, "{t} = {};", vjs.code);
        let mut binds = Vec::new();
        let cond = self.pattern_cond(pattern, &t, &vty, &mut binds);
        for (_, _, jsn) in &binds {
            crate::emit_line!(self.w, "let {jsn} = null;");
        }
        if cond != "true" {
            crate::emit_line!(
                self.w,
                "if (!({cond})) dart.throw(new core.StateError.new(\"Pattern matching error\"));"
            );
            self.m.use_sdk("core");
        }
        binds
    }

    /// The initializer of the JavaScript `for` of `for (var (a, b) = e; …)`,
    /// whose pattern declared `binds` before the loop: a variable of the
    /// header for each one, which JavaScript renews at each iteration as Dart
    /// does (the CFE makes the same copies). The names of the pattern mean the
    /// copies from here on.
    pub(crate) fn pattern_loop_variables(&mut self, binds: &[(SymbolId, Ty, String)]) -> String {
        if binds.is_empty() {
            return String::new();
        }
        self.push_scope();
        let copies: Vec<String> = binds
            .iter()
            .map(|(sym, ty, outer)| {
                let copy = self.declare(*sym, ty.clone());
                format!("{copy} = {outer}")
            })
            .collect();
        format!("let {}", copies.join(", "))
    }

    /// Whether a closure or a local function is written inside `span`.
    pub(crate) fn closure_inside(&self, span: dartforge_diagnostics::Span) -> bool {
        let ast = self.ast();
        let inside = |s: dartforge_diagnostics::Span| span.start <= s.start && s.end <= span.end;
        ast.exprs
            .iter()
            .any(|x| matches!(x.kind, ExprKind::FunctionExpression(_)) && inside(x.span))
            || ast
                .stmts
                .iter()
                .any(|x| matches!(x.kind, StmtKind::Function(_)) && inside(x.span))
    }

    pub fn new(
        ctx: &'m Ctx<'a>,
        m: &'m ModState,
        unit: UnitId,
        class: Option<ClassId>,
        is_static: bool,
    ) -> Self {
        let lib = ctx.program.unit(unit).library;
        FnEmitter {
            ctx,
            m,
            checks: crate::checks::Checks::level_default(ctx),
            unit,
            lib,
            class,
            is_static,
            scopes: vec![HashMap::default()],
            fn_scope: 0,
            fn_type_params: Vec::new(),
            temps: Vec::new(),
            temp_counter: 0,
            async_kind: AsyncKind::None,
            never_waits: false,
            ret_ty: Ty::Dynamic,
            deferred_checked: rustc_hash::FxHashSet::default(),
            uncoerced: rustc_hash::FxHashSet::default(),
            implicit_this_call: None,
            held_access: None,
            before_read: None,
            expanding_bounds: std::cell::RefCell::new(Vec::new()),
            constructor: None,
            alias_tearoffs: rustc_hash::FxHashMap::default(),
            returns: Vec::new(),
            w: Writer::default(),
            label_counter: 0,
            cascade: Vec::new(),
            switch_labels: Vec::new(),
            labels: Vec::new(),
            sig_mode: false,
            unique: 0,
            in_constructor: false,
            factory_ti: false,
            is_closure_body: false,
            rethrow_var: Vec::new(),
            pending_promotions: Vec::new(),
            negated_promotions: Vec::new(),
            pending_prefix: Vec::new(),
            extension_this: None,
            current_extension: None,
            extension_type: None,
            forced_ext: None,
            match_never: std::cell::Cell::new(false),
            param_names: Vec::new(),
            compound_guards: Vec::new(),
            pattern_assign: false,
            hoist_pattern_vars: false,
            loop_label: None,
            closure_copies: Vec::new(),
            in_const: false,
            evaluated_once: false,
            interop_args: false,
            case_labels: Vec::new(),
            continue_scopes: Vec::new(),
            loops: Vec::new(),
            explicit_super: false,
            wildcard: ctx
                .program
                .library(lib)
                .features
                .has(dartforge_frontend::Feature::WildcardVariables)
                .then(|| ctx.sym("_"))
                .flatten(),
            wildcard_params: HashMap::default(),
            shorthands: ctx
                .program
                .library(lib)
                .features
                .has(dartforge_frontend::Feature::DotShorthands),
            shorthand_contexts: HashMap::default(),
            speculating: 0,
            discarded_index_target: None,
            shared_params: HashMap::default(),
            in_foreign_js: false,
            typed_loop_raw: HashMap::default(),
            page_walks: Vec::new(),
            sdk_number_comparison: None,
            fresh_list_append: HashMap::default(),
            counter_modulo: HashSet::default(),
            nonnegative: None,
            bare_list: None,
            inline_depth: 0,
            inline_pure: Vec::new(),
            fn_depth: 0,
            try_depth: 0,
            this_fields: None,
        }
    }

    pub fn ast(&self) -> &'a Ast {
        &self.ctx.program.unit(self.unit).ast
    }
    pub fn source(&self) -> &'a str {
        &self.ctx.program.unit(self.unit).source
    }
    pub fn expr(&self, e: ExprId) -> &'a ast::Expr {
        self.ast().expr(e)
    }
    pub fn name(&self, s: SymbolId) -> &'a str {
        self.ctx.interner.resolve(s)
    }
    pub fn text(&self, span: dartforge_diagnostics::Span) -> &'a str {
        &self.source()[span.start..span.end]
    }

    // -----------------------------------------------------------------------
    // Scopes and temporaries
    // -----------------------------------------------------------------------

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::default());
    }
    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }
    /// Declares a local and returns the JS name (renaming to avoid shadowing
    /// between sibling scopes: JS `let` is block scoped too).
    pub fn declare(&mut self, sym: SymbolId, ty: Ty) -> String {
        if self.wildcard == Some(sym) {
            // Wildcard (Dart 3.7): a new JS name that nobody reads, and nothing
            // in scope — reading `_` still finds whatever is outside.
            return self.wildcard_name();
        }
        let base = js::ident(self.name(sym));
        let js = self.free_name(base);
        self.scopes.last_mut().expect("scope").insert(
            sym,
            Local {
                js: js.clone(),
                ty,
                lazy_init: None,
                late_check: false,
                late_final: false,
                late: None,
                array: false,
                wide_array: false,
                host_list: None,
                exact: false,
                constant: false,
                value: None,
                starts_null: false,
            },
        );
        js
    }
    /// `base`, or another name made from it when a local, a parameter or a type
    /// parameter of the functions around has it. Dart looks the names of the
    /// parameters up before those of the type parameters (`f<T>(int T)`), and
    /// both are parameters of one JavaScript function.
    pub(crate) fn free_name(&self, base: String) -> String {
        let taken = |n: &str| {
            self.param_names.iter().any(|p| p == n)
                || self.fn_type_params.iter().any(|(_, j)| j == n)
                || self.scopes.iter().any(|s| s.values().any(|l| l.js == n))
        };
        if !taken(&base) {
            return base;
        }
        (1..)
            .map(|n| js::renamed(&base, n))
            .find(|n| !taken(n))
            .expect("the scopes are finite")
    }
    /// JS name of a wildcard: `t$wN`. The `t$` prefix is reserved for
    /// temporaries (`js::ident` appends `$` to user names that start with it) and
    /// temporaries are `t$` followed by digits, so there is no collision; the
    /// counter never goes back within the emitter.
    pub fn wildcard_name(&mut self) -> String {
        let n = format!("t$w{}", self.unique);
        self.unique += 1;
        n
    }

    /// JS name of a type parameter of a generic function: `<_>` in a library
    /// with wildcards does not bind a name, and two of them cannot share the
    /// same JS parameter name.
    pub fn type_param_js_name(&mut self, name: &str) -> String {
        if name == "_" && self.wildcard.is_some() {
            return self.wildcard_name();
        }
        // A method's `T` that shadows the extension's `T`: both are
        // parameters of the same JS function.
        self.free_name(js::ident(name))
    }

    /// JS name of the already declared parameter `n` (`this.x`, `super.x`): the
    /// one in scope, or the one kept for a wildcard.
    pub fn param_js_name(&self, n: ast::Name) -> String {
        self.param_local(n)
            .map(|l| l.js.clone())
            .unwrap_or_else(|| js::ident(self.name(n.sym)))
    }

    /// The already declared parameter `n`. A wildcard is found by its position:
    /// its name is not in scope, and looking it up would find nothing or
    /// whatever `_` is outside the function.
    pub fn param_local(&self, n: ast::Name) -> Option<&Local> {
        if self.wildcard == Some(n.sym) {
            return self.wildcard_params.get(&n.span.start);
        }
        self.lookup_local(n.sym)
    }

    pub fn declare_js(&mut self, sym: SymbolId, js: String, ty: Ty) {
        self.scopes.last_mut().expect("scope").insert(
            sym,
            Local {
                js,
                ty,
                lazy_init: None,
                late_check: false,
                late_final: false,
                late: None,
                array: false,
                wide_array: false,
                host_list: None,
                exact: false,
                constant: false,
                value: None,
                starts_null: false,
            },
        );
    }
    /// The local `loc` again, under the promoted type `ty`. The rest stays: a
    /// `late` local may be promoted on a path that did not read it
    /// (`c ? true : x is T`).
    pub fn declare_promoted(&mut self, sym: SymbolId, loc: Local, ty: Ty) {
        self.scopes
            .last_mut()
            .expect("scope")
            .insert(sym, Local { ty, ..loc });
    }
    pub fn lookup_local(&self, sym: SymbolId) -> Option<&Local> {
        for s in self.scopes.iter().rev() {
            if let Some(l) = s.get(&sym) {
                return Some(l);
            }
        }
        None
    }
    /// The local variable `sym` is of the function being written, not of one
    /// around it. The copy of a variable with a promoted type
    /// ([`Self::declare_promoted`]) has the JavaScript name of the variable.
    pub(crate) fn declared_in_this_function(&self, sym: SymbolId) -> bool {
        let (around, own) = self.scopes.split_at(self.fn_scope);
        let local = own.iter().rev().find_map(|s| s.get(&sym));
        local.is_some_and(|l| {
            let mut outer = around.iter().filter_map(|s| s.get(&sym));
            !outer.any(|o| o.js == l.js)
        })
    }
    pub fn set_local_ty(&mut self, sym: SymbolId, ty: Ty) {
        for s in self.scopes.iter_mut().rev() {
            if let Some(l) = s.get_mut(&sym) {
                l.ty = ty;
                return;
            }
        }
    }
    pub fn temp(&mut self) -> String {
        let n = format!("t${}", self.temp_counter);
        self.temp_counter += 1;
        self.temps.push(n.clone());
        n
    }
    /// A name as [`Self::temp`]'s, for who declares it: a temporary of the
    /// function is read through the context where a function inside it uses it
    /// (the elements of a literal are written in one), at every step of a loop.
    pub(crate) fn loop_temp(&mut self) -> String {
        let n = format!("t${}", self.temp_counter);
        self.temp_counter += 1;
        n
    }
    /// Element type of `t` seen as what the current generator produces:
    /// `Iterable<E>` in a `sync*`, `Stream<E>` in an `async*` (the `E` of
    /// `yield*` and of the `yield` context). `None` outside a generator or when
    /// `t` is not of that type (`dynamic`, `Object`).
    pub fn generator_element(&self, t: &Ty) -> Option<Ty> {
        let target = match self.async_kind {
            AsyncKind::SyncStar => self.ctx.iterable_?,
            AsyncKind::AsyncStar => self.ctx.stream_?,
            _ => return None,
        };
        if t.is_dynamic() {
            return None;
        }
        self.ctx
            .as_super(&t.non_null(), target)
            .and_then(|s| s.args().first().cloned())
    }

    pub fn fresh_label(&mut self) -> String {
        let n = format!("L{}", self.label_counter);
        self.label_counter += 1;
        n
    }

    /// Enters a nested function body; returns the state to restore.
    pub fn enter_fn(&mut self, async_kind: AsyncKind, ret_ty: Ty, is_static: bool) -> SavedFn {
        let saved = SavedFn {
            fresh_lists: std::mem::take(&mut self.fresh_list_append),
            temps: std::mem::take(&mut self.temps),
            temp_counter: self.temp_counter,
            async_kind: self.async_kind,
            never_waits: std::mem::replace(&mut self.never_waits, false),
            ret_ty: std::mem::replace(&mut self.ret_ty, ret_ty),
            returns: std::mem::take(&mut self.returns),
            w: std::mem::take(&mut self.w),
            label_counter: self.label_counter,
            fn_type_params: self.fn_type_params.clone(),
            is_static: self.is_static,
            switch_labels: std::mem::take(&mut self.switch_labels),
            checks: self.checks,
            fn_scope: std::mem::replace(&mut self.fn_scope, self.scopes.len()),
        };
        // A closure has the level's checks, not its member's pragmas (as in
        // `dart2js`, where it is a member of its own).
        self.checks = crate::checks::Checks::level_default(self.ctx);
        self.async_kind = async_kind;
        self.is_static = is_static;
        self.fn_depth += 1;
        self.push_scope();
        saved
    }
    /// Leaves the nested body returning (body text with declared temps, returned types).
    pub fn exit_fn(&mut self, saved: SavedFn) -> (String, Vec<Ty>) {
        self.pop_scope();
        self.fn_depth -= 1;
        let mut body = String::new();
        if !self.temps.is_empty() {
            body.push_str(&format!("let {};\n", self.temps.join(", ")));
        }
        body.push_str(&self.w.out);
        let returns = std::mem::replace(&mut self.returns, saved.returns);
        self.temps = saved.temps;
        self.temp_counter = saved.temp_counter;
        self.async_kind = saved.async_kind;
        self.never_waits = saved.never_waits;
        self.ret_ty = saved.ret_ty;
        self.w = saved.w;
        self.label_counter = saved.label_counter;
        self.fn_type_params = saved.fn_type_params;
        self.is_static = saved.is_static;
        self.switch_labels = saved.switch_labels;
        self.fresh_list_append = saved.fresh_lists;
        self.checks = saved.checks;
        self.fn_scope = saved.fn_scope;
        (body, returns)
    }

    /// Indents a ready-made block of text inside the current writer.
    pub fn write_block_text(&mut self, text: &str) {
        for line in text.lines() {
            self.w.line(line);
        }
    }

    // -----------------------------------------------------------------------
    // References to libraries and elements
    // -----------------------------------------------------------------------

    /// JS variable of a library's namespace, registering the import.
    pub fn lib_var(&self, lib: LibraryId) -> String {
        self.m.lib_var(self.ctx, lib)
    }

    pub fn dartx(&self, name: &str) -> String {
        self.m.dartx(name)
    }

    /// Private symbol `dart.privateName(lib, name)`.
    pub fn private_sym(&self, lib: LibraryId, name: &str) -> String {
        self.m.private_sym(self.ctx, lib, name)
    }

    /// The key of a dynamic access (`dart.dload`, `dart.dput`, `dart.dsend`)
    /// to the Dart member `name`: a private name is the current library's.
    pub fn dynamic_member_key(&self, name: &str) -> String {
        if name.starts_with('_') {
            self.private_sym(self.lib, name)
        } else {
            js::string_literal(&js_member_name(name))
        }
    }

    /// `recv.name` or `recv.name = value` with a dynamic receiver. When a `@JS`
    /// class declares a name that Dart objects have under another property
    /// ([`Ctx::dynamic_interop`]), the receiver says which one it is.
    pub(crate) fn dynamic_property(&mut self, recv: &Js, name: &str, value: Option<&Js>) -> Js {
        let key = self.dynamic_member_key(name);
        let access = self.ctx.dynamic_interop(name, value.is_some());
        let Some(access) = access else {
            return Js::prim(match value {
                Some(v) => format!("dart.dput({}, {key}, {})", recv.code, v.code),
                None => format!("dart.dload({}, {key})", recv.code),
            });
        };
        let r = self.temp();
        let receiver = recv.at(P_ASSIGN);
        Js::prim(match value {
            Some(v) => {
                let t = self.temp();
                format!(
                    "({r} = {receiver}, {t} = {}, dart.isJsInterop({r}) ? {r}{access} = {t} : dart.dput({r}, {key}, {t}))",
                    v.at(P_ASSIGN)
                )
            }
            None => format!(
                "({r} = {receiver}, dart.isJsInterop({r}) ? {r}{access} : dart.dload({r}, {key}))"
            ),
        })
    }

    /// DDC's `_assertInterop`: a function passed to JS without a direct
    /// `allowInterop` becomes `dart.assertInterop(f)` (fails at run time if not wrapped).
    pub fn assert_interop(&self, js: Js, ty: &Ty) -> Js {
        let is_fn = matches!(ty, Ty::Fn { .. })
            || ty.class().is_some_and(|c| Some(c) == self.ctx.function_);
        if is_fn && !js.code.starts_with("js_util.allowInterop(") {
            return Js::prim(format!("dart.assertInterop({})", js.code));
        }
        js
    }

    /// The result of the interop read or call `js` of `mk`, whose type at
    /// this use is `inst`: cast to the declared type (instantiated) for a
    /// member of `dart:js_interop`'s kind ([`Ctx::js_checked_result_at`]),
    /// `dart.jsInteropNullCheck(e)` when another interop member is
    /// non-nullable. The class of a value that may be any object is found here, at every
    /// level ([`Ctx::admits_any_object`]), and that of one that is not checked where its
    /// type needs it ([`Self::trusted`]).
    pub fn js_null_check(&self, js: Js, mk: &MemberKind, inst: &Ty) -> Js {
        let cast = (self.checks.downcasts && !self.in_const)
            .then(|| self.ctx.js_checked_result_at(mk, Some(inst)))
            .flatten();
        let trusted = cast.is_none();
        let js = match cast {
            Some(ty) => self.as_cast(&js, &ty),
            None if self.ctx.js_null_checkable(mk) => {
                Js::prim(format!("dart.jsInteropNullCheck({})", js.code))
            }
            None => js,
        };
        if self.ctx.is_js_member_kind(mk) && self.ctx.admits_any_object(inst) {
            self.from_page(js, inst)
        } else if trusted {
            self.trusted(&js, inst)
        } else {
            js
        }
    }

    /// `js`, a value that JavaScript gives to the program as a `t`, with its class found
    /// where `t` may be any object ([`Ctx::admits_any_object`]).
    pub fn from_page(&self, js: Js, t: &Ty) -> Js {
        if self.in_const || !self.ctx.admits_any_object(t) {
            return js;
        }
        Js::prim(format!("dart.adoptHost({})", js.at(P_ASSIGN)))
    }

    /// JS assignment target for a non-local name (field via `this`, top level).
    pub fn emit_assign_to_name(&mut self, sym: SymbolId) -> (String, Ty) {
        let n = self.name(sym).to_string();
        match self.resolve_ident(sym) {
            crate::expr::IdentTarget::ThisMember(m) => {
                let this_ty = self.ctx.this_ty(m.class);
                let access = self.member_access(&this_ty, &n, true);
                (format!("this{access}"), self.ctx.member_ty(&m))
            }
            crate::expr::IdentTarget::Element(Element::Function(fid))
                if self.ctx.is_js_member(fid) =>
            {
                let f = self.ctx.program.function(fid);
                (
                    self.ctx
                        .js_static_ref(None, f.library, &MemberKind::Setter(fid), &n),
                    Ty::Dynamic,
                )
            }
            crate::expr::IdentTarget::Element(Element::Variable(vid)) => {
                let var = self.ctx.program.variable(vid);
                (
                    format!("{}{}", self.lib_var(var.library), js::prop_access(&n)),
                    self.ctx.var_ty(vid),
                )
            }
            _ => (js::ident(&n), Ty::Dynamic),
        }
    }

    /// JS property name of an instance member (getter/method/field).
    /// Returns `.name`, `[$name]`, `[_private]` or `['+']`.
    pub fn member_access(&self, recv_ty: &Ty, name: &str, setter: bool) -> String {
        // A write of a native member has no result to look at: it goes out as in
        // dart2js, by the name of JavaScript.
        if setter && let Some((_, js)) = self.ctx.host_member(recv_ty, name, true, self.lib) {
            return js::prop_access(&js);
        }
        // SDK mode: a member with `@JSExportName('Symbol.iterator')` is accessed
        // by the exported name, as it is declared.
        if self.ctx.sdk.is_some() {
            if let Some(m) = self.ctx.lookup_member(recv_ty, name, setter, self.lib) {
                if let MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f) =
                    m.kind
                {
                    if let Some(x) = crate::own_sdk::export_name(self.ctx, f) {
                        return if x.contains('.') {
                            format!("[{x}]")
                        } else {
                            js::prop_access(x)
                        };
                    }
                }
            }
        }
        let private = name.starts_with('_');
        let member = (private || self.ctx.interop_names)
            .then(|| self.lookup_member_here(recv_ty, name, setter))
            .flatten();
        // An `external` member of an interop type has the JS name of its
        // `@JS('x')`, when there is one, and a private one its own name.
        if let Some(m) = &member
            && self.ctx.is_js_class(m.class)
            && self.ctx.is_js_member_kind(&m.kind)
        {
            return js::path_access(&self.ctx.js_interop_member_name(&m.kind, name));
        }
        if private {
            // Private: scope of the library that declares it.
            let lib = member
                .map(|m| self.ctx.lib_of_class(m.class))
                .unwrap_or(self.lib);
            return format!("[{}]", self.private_sym(lib, name));
        }
        // A member of a JavaScript object has the name it has there.
        let external = is_reserved_property(name)
            && self
                .ctx
                .lookup_member(recv_ty, name, setter, self.lib)
                .is_some_and(|m| self.ctx.is_js_member_kind(&m.kind));
        let js_name = js_member_name_ext(name, external);
        if self.ctx.is_ext_member(recv_ty, name, setter) {
            return format!("[{}]", self.dartx(&js_name));
        }
        js::prop_access(&js_name)
    }

    /// The receiver `recv` of the member `name`, as the access by a symbol reads it
    /// ([`crate::ctx::Ctx::adopts_receiver`]).
    pub fn native_receiver(&self, recv: &Js, ty: &Ty, name: &str, setter: bool) -> Js {
        // `this` was found by a member of its class.
        if matches!(recv.code.as_str(), "this" | "super")
            || !self.ctx.adopts_receiver(ty, name, setter, self.lib)
        {
            return recv.clone();
        }
        Js::prim(format!("dart.adoptNative({})", recv.at(P_ASSIGN)))
    }

    /// `recv` as first read, and again. A name without a property is its own text, and
    /// anything else goes through a temporary.
    fn read_twice(&mut self, recv: &Js) -> (String, String) {
        if crate::settled::reads_no_property(&recv.code) && js::is_js_ident(&recv.code) {
            return (recv.code.clone(), recv.code.clone());
        }
        let t = self.temp();
        (format!("({t} = {})", recv.at(P_ASSIGN)), t)
    }

    /// The value of the getter or field `name` of `recv`, where `access` is `[symbol]`.
    /// Most objects have it already: the class is looked for only where the read gives
    /// `null`, and `adoptRead` does not read again a member that is there.
    pub fn native_read(&mut self, recv: &Js, ty: &Ty, name: &str, access: &str) -> Js {
        let key = access.strip_prefix('[').and_then(|a| a.strip_suffix(']'));
        match key {
            Some(key)
                if !matches!(recv.code.as_str(), "this" | "super")
                    && self.ctx.adopts_receiver(ty, name, false, self.lib) =>
            {
                let (first, again) = self.read_twice(recv);
                Js::prim(if self.ctx.legacy_browsers() {
                    let t = self.temp();
                    format!(
                        "({t} = {first}{access}, {t} == null ? dart.adoptRead({again}, {key}) : {t})"
                    )
                } else {
                    format!("({first}{access} ?? dart.adoptRead({again}, {key}))")
                })
            }
            _ => Js::prim(format!("{}{access}", recv.at(js::P_PRIMARY))),
        }
    }

    /// The receiver of a call of the method `name`, in the same way.
    pub fn native_callee(&mut self, recv: &Js, ty: &Ty, name: &str, access: &str) -> Js {
        if matches!(recv.code.as_str(), "this" | "super")
            || !self.ctx.adopts_receiver(ty, name, false, self.lib)
        {
            return recv.clone();
        }
        let (first, again) = self.read_twice(recv);
        Js::prim(format!(
            "({first}{access} ? {again} : dart.adoptNative({again}))"
        ))
    }

    /// Member access by the JS declaration name (inside the class itself).
    pub fn decl_member_key(&self, class: ClassId, name: &str) -> String {
        if name.starts_with('_') {
            let lib = self.ctx.lib_of_class(class);
            return format!("[{}]", self.private_sym(lib, name));
        }
        // SDK mode: a member of a native class is declared by the `dartx` symbol.
        if crate::own_sdk::is_native_class(self.ctx, class) {
            return crate::own_sdk::native_key(self.m, name);
        }
        js::prop_key(&js_member_name(name))
    }

    /// JS reference to a class.
    pub fn class_ref(&self, c: ClassId) -> String {
        let lib = self.ctx.lib_of_class(c);
        format!("{}.{}", self.lib_var(lib), self.ctx.class_name(c))
    }

    /// The static member `name` of `c` that is not JavaScript's: a property of
    /// the class, or of its library object ([`crate::static_slots`]).
    pub(crate) fn static_ref(&self, c: ClassId, name: &str, mk: MemberKind) -> String {
        match self.ctx.static_slot(mk) {
            Some(slot) => format!("{}.{slot}", self.lib_var(self.ctx.lib_of_class(c))),
            None => format!(
                "{}{}",
                self.class_ref(c),
                js::prop_access(&static_member_name(name))
            ),
        }
    }

    /// The static member `name` (read or called) of the class `c`.
    pub(crate) fn static_member_ref(&self, c: ClassId, name: &str, mk: MemberKind) -> String {
        self.ddc_ext_type_function(c, name)
            .unwrap_or_else(|| self.static_ref(c, name, mk))
    }

    /// Reference to a top-level element.
    pub fn element_ref(&self, e: Element) -> Option<(String, Ty)> {
        match e {
            Element::Class(c) => Some((self.class_ref(c), self.ctx.t_type())),
            Element::Function(fid) => {
                let f = self.ctx.program.function(fid);
                let lib = f.library;
                let n = self.name(f.name);
                let ty = self.ctx.fn_ty(fid);
                if self.ctx.is_js_member(fid) {
                    let mk = match f.kind {
                        FunctionKind::Getter => MemberKind::Getter(fid),
                        FunctionKind::Setter => MemberKind::Setter(fid),
                        _ => MemberKind::Method(fid),
                    };
                    return Some((self.ctx.js_static_ref(None, lib, &mk, n), ty));
                }
                // SDK mode: `@JSExportName('throw')` on `throw_`.
                if let Some(x) = crate::own_sdk::export_name(self.ctx, fid) {
                    return Some((format!("{}{}", self.lib_var(lib), js::prop_access(x)), ty));
                }
                let js = format!(
                    "{}{}",
                    self.lib_var(lib),
                    js::prop_access(&top_level_name(n))
                );
                Some((js, ty))
            }
            Element::Variable(vid) => {
                let v = self.ctx.program.variable(vid);
                let n = self.name(v.name);
                if self.ctx.is_js_var(vid) {
                    return Some((
                        self.ctx
                            .js_static_ref(None, v.library, &MemberKind::Field(vid), n),
                        self.ctx.var_ty(vid),
                    ));
                }
                if let Some(x) = crate::own_sdk::export_name_var(self.ctx, vid) {
                    return Some((
                        format!("{}{}", self.lib_var(v.library), js::prop_access(x)),
                        self.ctx.var_ty(vid),
                    ));
                }
                let js = format!(
                    "{}{}",
                    self.lib_var(v.library),
                    js::prop_access(&top_level_name(n))
                );
                Some((js, self.ctx.var_ty(vid)))
            }
            Element::Typedef(_) | Element::Extension(_) | Element::Prefix(..) => None,
        }
    }

    // -----------------------------------------------------------------------
    // Types: resolution of annotations and the rti environment
    // -----------------------------------------------------------------------

    /// Type parameters in scope by name (class + functions). With wildcards `_` is none.
    pub fn type_param_by_name(&self, name: &str) -> Option<Ty> {
        if name == "_" && self.wildcard.is_some() {
            return None;
        }
        for (id, _) in &self.fn_type_params {
            if self.ctx.is_param_named(*id, name) {
                return Some(Ty::Param {
                    id: *id,
                    name: name.to_string(),
                    nullable: false,
                });
            }
        }
        if let Some(c) = self.class {
            for p in &self.ctx.class_params[c.0 as usize] {
                if p.name == name {
                    return Some(Ty::Param {
                        id: p.id,
                        name: name.to_string(),
                        nullable: false,
                    });
                }
            }
        }
        None
    }

    /// Resolves a type annotation of the AST to `Ty`.
    pub fn resolve_type(&self, t: ast::TypeId) -> Ty {
        let node = self.ast().ty(t);
        let nullable = node.nullable;
        match &node.kind {
            ast::TypeKind::Void => Ty::Void,
            ast::TypeKind::Named { name, args } => {
                let args: Vec<Ty> = args.iter().map(|a| self.resolve_type(*a)).collect();
                let (lib, sym) = if name.len() == 2 {
                    let prefix = name[0].sym;
                    (Some(prefix), name[1].sym)
                } else {
                    (None, name[0].sym)
                };
                let n = self.name(sym);
                let binding = match lib {
                    Some(p) => self.ctx.program.lookup_prefixed_in_unit(self.unit, p, sym),
                    None => self.ctx.program.lookup_in_unit(self.unit, sym),
                };
                let element = binding.and_then(|b| b.getter);
                // In a static member the type parameters of the class are `dynamic`, which
                // only the inference knows.
                let types = &self.ctx.bodies.units[self.unit.0 as usize].annotation_types;
                let recorded = types.get(&t).map(|&t| self.ctx.table.get(t));
                if matches!(recorded, Some(dartforge_types::table::Type::Dynamic)) {
                    return Ty::Dynamic;
                }
                if lib.is_none()
                    && let Some(p) = self.type_param_by_name(n)
                {
                    return p.with_nullable(nullable);
                }
                // `dart:core`'s names without an element; a declaration of the program
                // with the name comes first (`class Never {}`).
                match (element, n) {
                    (None, "dynamic") => return Ty::Dynamic,
                    (None, "void") => return Ty::Void,
                    (None, "Never") => return if nullable { Ty::Null } else { Ty::Never },
                    (Some(Element::Class(c)), _) if Some(c) == self.ctx.core.null_class => {
                        return Ty::Null;
                    }
                    _ => {}
                }
                match element {
                    Some(Element::Class(c)) => {
                        let class = self.ctx.program.class(c);
                        if class.kind == dartforge_elements::model::ClassKind::ExtensionType
                            && !self.ctx.interop_ext_types.contains(&c)
                        {
                            let args = if args.is_empty() {
                                if let Some(ty) = self.ctx.bodies.units[self.unit.0 as usize]
                                    .annotation_types
                                    .get(&t)
                                    && let Some(ty) = self.common_ty_in_scope(*ty)
                                {
                                    return ty;
                                }
                                let params: Vec<_> = self.ctx.class_params[c.0 as usize]
                                    .iter()
                                    .map(|p| (p.id, (*p.bound).clone()))
                                    .collect();
                                self.ctx.bounds_instantiation(&params)
                            } else {
                                args
                            };
                            let t = self.ctx.denoted_type(c, args);
                            return if nullable { t.with_nullable(true) } else { t };
                        }
                        if Some(c) == self.ctx.future_or {
                            let t = self.ctx.denoted_type(c, args);
                            return if nullable { t.with_nullable(true) } else { t };
                        }
                        // A raw type (`C` for `class C<T extends num>`).
                        let args = if args.is_empty() {
                            self.ctx.this_ty_default(c).args().to_vec()
                        } else {
                            args
                        };
                        Ty::Iface {
                            class: c,
                            args,
                            nullable,
                        }
                    }
                    Some(Element::Typedef(tid)) => {
                        let data = &self.ctx.outline.typedefs[tid.0 as usize];
                        let args = if args.is_empty() {
                            self.ctx.typedef_defaults(tid)
                        } else {
                            args
                        };
                        let ids = data.type_params.iter().map(|p| p.0);
                        let map: HashMap<u32, Ty> = ids.zip(args).collect();
                        let t = self.ctx.ty_of(data.target_type).subst_prop(&map);
                        if nullable { t.with_nullable(true) } else { t }
                    }
                    _ => Ty::Dynamic,
                }
            }
            ast::TypeKind::Function {
                return_type,
                type_params,
                parameters,
            } => self.function_ty(*return_type, type_params, parameters, nullable),
            ast::TypeKind::Record { positional, named } => {
                let pos = positional.iter().map(|t| self.resolve_type(*t)).collect();
                let mut named: Vec<(String, Ty)> = named
                    .iter()
                    .map(|(n, t)| (self.name(n.sym).to_string(), self.resolve_type(*t)))
                    .collect();
                named.sort_by(|a, b| a.0.cmp(&b.0));
                Ty::Record {
                    pos,
                    named,
                    nullable,
                }
            }
        }
    }

    /// The type of a function written in full, or in the form of a parameter
    /// (`void f<T>(T t)?`).
    fn function_ty(
        &self,
        return_type: Option<ast::TypeId>,
        type_params: &[ast::TypeParameter],
        parameters: &[ast::Parameter],
        nullable: bool,
    ) -> Ty {
        // Type parameters of the function type: new ids.
        let mut tps = Vec::new();
        let mut scoped: Vec<(u32, String)> = Vec::new();
        for tp in type_params.iter() {
            let p = self.ctx.fresh_param(self.name(tp.name.sym), Ty::Dynamic);
            scoped.push((p.id, p.name.clone()));
            tps.push(p);
        }
        // Resolves bounds and signature with the parameters in scope.
        let inner;
        let sub = if scoped.is_empty() {
            self
        } else {
            inner = self.with_fn_params(&scoped);
            &inner
        };
        for (tp, p) in type_params.iter().zip(tps.iter_mut()) {
            let bound = match tp.bound {
                Some(b) => sub.resolve_type(b),
                None => self.ctx.t_object_q(),
            };
            self.ctx.set_bound(p.id, bound.clone());
            *p.bound = bound;
        }
        let ret = return_type
            .map(|r| sub.resolve_type(r))
            .unwrap_or(Ty::Dynamic);
        let (pos, opt, named) = sub.resolve_params(parameters);
        Ty::Fn {
            type_params: tps,
            ret: Box::new(ret),
            pos,
            opt,
            named,
            nullable,
        }
    }

    /// Lightweight copy of the emitter with extra type parameters in scope (only for resolving types).
    fn with_fn_params(&self, extra: &[(u32, String)]) -> FnEmitter<'m, 'a> {
        let mut e = FnEmitter::new(self.ctx, self.m, self.unit, self.class, self.is_static);
        e.fn_type_params = extra.to_vec();
        e.fn_type_params.extend(self.fn_type_params.iter().cloned());
        e.scopes = self.scopes.clone();
        e
    }

    pub fn resolve_params(&self, params: &[ast::Parameter]) -> ParameterTypes {
        let mut pos = Vec::new();
        let mut opt = Vec::new();
        let mut named = Vec::new();
        for p in params {
            let t = self.param_ty(p);
            match p.kind {
                ast::ParameterKind::Required => pos.push(t),
                ast::ParameterKind::Optional => opt.push(t),
                ast::ParameterKind::Named => named.push((
                    p.external_name()
                        .map(|n| self.name(n.sym).to_string())
                        .unwrap_or_default(),
                    t,
                    p.required,
                )),
            }
        }
        named.sort_by(|a, b| a.0.cmp(&b.0));
        (pos, opt, named)
    }

    /// Type of a formal parameter (annotation, old function form, or dynamic).
    pub fn param_ty(&self, p: &ast::Parameter) -> Ty {
        if let Some(fp) = &p.function_parameters {
            return self.function_ty(p.ty, &p.function_type_params, fp, p.function_nullable);
        }
        match p.ty {
            Some(t) => self.resolve_type(t),
            None => Ty::Dynamic,
        }
    }

    // -----------------------------------------------------------------------
    // rti recipes
    // -----------------------------------------------------------------------

    /// Recipe of a type; `unbound` are the parameters of nested generic function
    /// types (`0^`), `used_fn` accumulates the function parameters used,
    /// `used_class` flags use of the class's parameters.
    fn recipe(
        &self,
        t: &Ty,
        unbound: &mut Vec<u32>,
        used_fn: &mut Vec<u32>,
        used_class: &mut bool,
    ) -> String {
        match t {
            Ty::Dynamic => "@".into(),
            Ty::Void => "~".into(),
            Ty::Never => "0&".into(),
            Ty::Null => match self.ctx.null_ {
                Some(n) => self.ctx.class_recipe(n),
                None => "core|Null".into(),
            },
            Ty::Iface {
                class,
                args,
                nullable,
            } => {
                // A `@staticInterop` class is any JavaScript object, and in an
                // interop extension type the recipe is that of the
                // representation type (`JSArray<JSString>` →
                // `_interceptors|JSArray<core|Object?>`, `JSString` →
                // `core|String`), as DDC emits.
                if let Some(t) = self.ctx.interop_erasure(*class, args) {
                    let t = if *nullable { t.with_nullable(true) } else { t };
                    return self.recipe(&t, unbound, used_fn, used_class);
                }
                let mut s = self.ctx.class_recipe(*class);
                // Declared arity, always: `raw|Caixa<@>`, never `raw|Caixa`
                // (`Ctx::args_at_arity`).
                let args = self.ctx.args_at_arity(*class, args);
                if !args.is_empty() {
                    s.push('<');
                    let parts: Vec<String> = args
                        .iter()
                        .map(|a| self.recipe(a, unbound, used_fn, used_class))
                        .collect();
                    s.push_str(&parts.join(","));
                    s.push('>');
                }
                if *nullable {
                    s.push('?');
                }
                s
            }
            Ty::FutureOr { arg, nullable } => {
                let mut s = self.recipe(arg, unbound, used_fn, used_class);
                s.push('/');
                if *nullable {
                    s.push('?');
                }
                s
            }
            Ty::Param { id, nullable, name } => {
                let q = if *nullable { "?" } else { "" };
                if let Some(i) = unbound.iter().position(|x| x == id) {
                    return format!("{i}^{q}");
                }
                if let Some(c) = self.class {
                    if self.ctx.class_params[c.0 as usize]
                        .iter()
                        .any(|p| p.id == *id)
                    {
                        *used_class = true;
                        return format!("{}{q}", self.ctx.type_var_key(c, name));
                    }
                }
                if self.fn_type_params.iter().any(|(pid, _)| pid == id) {
                    if !used_fn.contains(id) {
                        used_fn.push(*id);
                    }
                    // Index filled in later: a marker.
                    return format!("\u{1}{id}\u{2}{q}");
                }
                // Out-of-scope parameter: uses the bound; an F-bound
                // (`Y extends A<Y>`) mentioning a parameter being expanded
                // is `dynamic` there.
                let b = self.ctx.bound_of(*id);
                if matches!(b, Ty::Param { .. }) || self.expanding_bounds.borrow().contains(id) {
                    return format!("@{}", "");
                }
                let bt = if *nullable { b.with_nullable(true) } else { b };
                self.expanding_bounds.borrow_mut().push(*id);
                let r = self.recipe(&bt, unbound, used_fn, used_class);
                self.expanding_bounds.borrow_mut().pop();
                r
            }
            Ty::Fn {
                type_params,
                ret,
                pos,
                opt,
                named,
                nullable,
            } => {
                let saved = unbound.clone();
                let mut new_unbound: Vec<u32> = type_params.iter().map(|p| p.id).collect();
                new_unbound.extend(saved.iter().cloned());
                *unbound = new_unbound;
                let mut s = self.recipe(ret, unbound, used_fn, used_class);
                s.push('(');
                let mut parts: Vec<String> = pos
                    .iter()
                    .map(|a| self.recipe(a, unbound, used_fn, used_class))
                    .collect();
                if !opt.is_empty() {
                    let o: Vec<String> = opt
                        .iter()
                        .map(|a| self.recipe(a, unbound, used_fn, used_class))
                        .collect();
                    parts.push(format!("[{}]", o.join(",")));
                }
                if !named.is_empty() {
                    // The rti compares named parameters in name order: the order
                    // is that of the name that goes into the JS (`Ctx::named_key`).
                    let mut ns: Vec<(String, &Ty, bool)> = named
                        .iter()
                        .map(|(n, t, r)| (self.ctx.named_key(n), t, *r))
                        .collect();
                    ns.sort_by(|a, b| a.0.cmp(&b.0));
                    let n: Vec<String> = ns
                        .iter()
                        .map(|(n, t, r)| {
                            format!(
                                "{n}{}{}",
                                if *r { "!" } else { ":" },
                                self.recipe(t, unbound, used_fn, used_class)
                            )
                        })
                        .collect();
                    parts.push(format!("{{{}}}", n.join(",")));
                }
                s.push_str(&parts.join(","));
                s.push(')');
                if !type_params.is_empty() {
                    s.push('<');
                    let b: Vec<String> = type_params
                        .iter()
                        .map(|p| self.recipe(&p.bound, unbound, used_fn, used_class))
                        .collect();
                    s.push_str(&b.join(","));
                    s.push('>');
                }
                *unbound = saved;
                if *nullable {
                    s.push('?');
                }
                s
            }
            Ty::Record {
                pos,
                named,
                nullable,
            } => {
                let mut s = String::from("+");
                let names: Vec<&str> = named.iter().map(|(n, _)| n.as_str()).collect();
                s.push_str(&names.join(","));
                s.push('(');
                let mut parts: Vec<String> = pos
                    .iter()
                    .map(|a| self.recipe(a, unbound, used_fn, used_class))
                    .collect();
                parts.extend(
                    named
                        .iter()
                        .map(|(_, t)| self.recipe(t, unbound, used_fn, used_class)),
                );
                s.push_str(&parts.join(","));
                s.push(')');
                if *nullable {
                    s.push('?');
                }
                s
            }
        }
    }

    /// JS expression that evaluates to the rti of `t` in the current environment.
    pub fn rti(&self, t: &Ty) -> String {
        // A constant cannot depend on type parameters: in a constant context
        // they denote their least closure, `Never` (`const C(f)` in
        // `getC<T>()` is a `C<Never>`).
        if self.in_const && !t.has_no_params() {
            let mut ids = Vec::new();
            t.collect_params(&mut ids);
            if !ids.is_empty() {
                let map: rustc_hash::FxHashMap<u32, Ty> =
                    ids.into_iter().map(|id| (id, Ty::Never)).collect();
                return self.rti_unconst(&t.subst(&map));
            }
        }
        self.rti_unconst(t)
    }

    /// The type argument that the constructor of `ty.class()` receives.
    pub(crate) fn constructor_rti(&self, ty: &Ty) -> String {
        let elements = match ty {
            Ty::Iface { class, args, .. } if self.ctx.typed_by_elements(*class) => args.first(),
            _ => None,
        };
        let Some(elements) = elements else {
            return self.rti(ty);
        };
        // The iterator of an iterable has the same elements.
        let own = self.class.is_some_and(|c| {
            self.ctx.typed_by_elements(c)
                && matches!(elements, Ty::Param { id, nullable: false, .. }
                    if self.ctx.class_params[c.0 as usize].iter().any(|p| p.id == *id))
        });
        if own && !self.is_static {
            self.type_of_the_elements()
        } else {
            self.rti(elements)
        }
    }

    /// Where an object of a class of [`crate::ctx::Ctx::typed_by_elements`] keeps
    /// the type of its elements. A private key of `dart:async`: no dynamic access
    /// of the program reaches it.
    pub(crate) fn type_of_the_elements(&self) -> String {
        format!("this[{}]", self.private_sym(self.lib, "_elementType"))
    }

    /// The `$ti` of a class of [`crate::ctx::Ctx::typed_by_elements`]. `self` is
    /// the emitter of no class, in the library of `c`. The first read keeps it: an
    /// object whose type is asked in a loop would look it up each time. Most are
    /// never asked, and the constructor does not pay for the property.
    pub(crate) fn type_of_elements(mut self, c: ClassId) -> String {
        let ctx = self.ctx;
        let elements = self.type_of_the_elements();
        for p in &ctx.class_params[c.0 as usize] {
            self.fn_type_params.push((p.id, elements.clone()));
        }
        let own = self.rti(&ctx.this_ty(c));
        let kept = format!("this[{}]", self.private_sym(self.lib, "_ownType"));
        format!("get $ti() {{ let t = {kept}; return t === void 0 ? {kept} = {own} : t; }}")
    }

    /// [`Self::rti`] without closing the type parameters of a constant context.
    pub(crate) fn rti_unconst(&self, t: &Ty) -> String {
        // Closed type (no `Ty::Param`): the recipe does not mention the
        // environment (`used_fn`/`used_class` are only set in the `Ty::Param`
        // branch), so the expression is the same anywhere in the program and is
        // memoized in the `Ctx`. The classes used are still registered in the module.
        if t.has_no_params() {
            if let Some(s) = self.ctx.rti_memo.borrow().get(t) {
                self.register_recipe_classes(t);
                return s.clone();
            }
            let s = self.rti_calc(t);
            self.ctx.rti_memo.borrow_mut().insert(t.clone(), s.clone());
            return s;
        }
        self.rti_calc(t)
    }

    fn rti_calc(&self, t: &Ty) -> String {
        let mut unbound = Vec::new();
        let mut used_fn = Vec::new();
        let mut used_class = false;
        let raw = self.recipe(t, &mut unbound, &mut used_fn, &mut used_class);
        self.register_recipe_classes(t);
        // Orders the used function parameters in scope order (innermost first).
        let mut ordered: Vec<(u32, String)> = Vec::new();
        for (id, jsn) in &self.fn_type_params {
            if used_fn.contains(id) {
                ordered.push((*id, jsn.clone()));
            }
        }
        let class_env = if used_class {
            Some(if self.sig_mode || self.factory_ti {
                "_ti".to_string()
            } else {
                "dart_rti.instanceType(this)".to_string()
            })
        } else {
            None
        };
        let mut recipe = raw;
        if class_env.is_none() && ordered.len() == 1 {
            let (id, jsn) = &ordered[0];
            recipe = recipe.replace(&format!("\u{1}{id}\u{2}"), "0");
            if recipe == "0" {
                return jsn.clone();
            }
            return format!("{jsn}[_eval]({})", js::string_literal(&recipe));
        }
        for (i, (id, _)) in ordered.iter().enumerate() {
            recipe = recipe.replace(&format!("\u{1}{id}\u{2}"), &(i + 1).to_string());
        }
        if class_env.is_none() && ordered.is_empty() {
            return format!(
                "dart_rti._Universe.eval(dart_rti._theUniverse(), {}, true)",
                js::string_literal(&recipe)
            );
        }
        let mut env = match class_env {
            Some(e) => e,
            None => "dart_rti._Universe.eval(dart_rti._theUniverse(), \"@\", true)".to_string(),
        };
        for (_, jsn) in &ordered {
            env = format!("{env}[_bind]({jsn})");
        }
        format!("{env}[_eval]({})", js::string_literal(&recipe))
    }

    /// "Raw" recipe in class mode (parameters by index 1..n), for the rules.
    pub fn register_recipe_classes(&self, t: &Ty) {
        match t {
            Ty::Iface { class, args, .. } => {
                self.m.note_class(*class);
                for a in args {
                    self.register_recipe_classes(a);
                }
            }
            Ty::Fn {
                ret,
                pos,
                opt,
                named,
                type_params,
                ..
            } => {
                self.register_recipe_classes(ret);
                pos.iter()
                    .chain(opt.iter())
                    .for_each(|a| self.register_recipe_classes(a));
                named
                    .iter()
                    .for_each(|(_, t, _)| self.register_recipe_classes(t));
                type_params
                    .iter()
                    .for_each(|p| self.register_recipe_classes(&p.bound));
            }
            Ty::Record { pos, named, .. } => {
                pos.iter().for_each(|a| self.register_recipe_classes(a));
                named
                    .iter()
                    .for_each(|(_, t)| self.register_recipe_classes(t));
            }
            Ty::FutureOr { arg, .. } => self.register_recipe_classes(arg),
            _ => {}
        }
    }

    /// `T[_is](x)` / `typeof x == 'string'`.
    pub fn is_test(&self, value: &Js, t: &Ty) -> Js {
        if let Ty::Iface {
            class,
            args,
            nullable: false,
        } = t
        {
            if args.is_empty() {
                if Some(*class) == self.ctx.string_ {
                    return Js::new(
                        format!("typeof {} == 'string'", value.at(P_UNARY + 1)),
                        crate::js::P_EQ,
                    );
                }
                if Some(*class) == self.ctx.bool_ {
                    return Js::new(
                        format!("typeof {} == 'boolean'", value.at(P_UNARY + 1)),
                        crate::js::P_EQ,
                    );
                }
                // Production: every value but `null` is an `Object`.
                if Some(*class) == self.ctx.object && self.ctx.production() {
                    return Js::new(
                        format!("{} != null", value.at(crate::js::P_EQ)),
                        crate::js::P_EQ,
                    );
                }
                // Production: the rti's own tests (`_isNum` for `num` and
                // `double`, `_isInt` for `int`), without evaluating the rti.
                // `int` reads the value three times: only a name.
                if self.ctx.production()
                    && dartforge_elements::env_switch!("DARTFORGE_JSPROD_NUMBER_TESTS")
                        .is_none_or(|v| v != "0")
                {
                    if Some(*class) == self.ctx.num_ || Some(*class) == self.ctx.double_ {
                        return Js::new(
                            format!("typeof {} == 'number'", value.at(P_UNARY + 1)),
                            crate::js::P_EQ,
                        );
                    }
                    if Some(*class) == self.ctx.int_ && js::is_js_ident(&value.code) {
                        let v = &value.code;
                        return Js::prim(format!(
                            "(typeof {v} == 'number' && Math.floor({v}) === {v})"
                        ));
                    }
                }
            }
        }
        if let Ty::Iface {
            class,
            nullable: true,
            ..
        } = t
        {
            if Some(*class) == self.ctx.object {
                return always_true(value);
            }
        }
        if matches!(t, Ty::Dynamic | Ty::Void) {
            return always_true(value);
        }
        // Production: a class whose subtypes are all its subclasses is
        // tested by the prototype chain, as `dart2js` does, without
        // evaluating its rti (`null instanceof C` is false, as `null is C`).
        // `DARTFORGE_JSPROD_INSTANCEOF=0` keeps the rti test.
        if let Ty::Iface {
            class,
            args,
            nullable: false,
        } = t
            && args.is_empty()
            && self.ctx.production()
            && self.ctx.nominal_class(*class)
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_INSTANCEOF")
                .is_none_or(|v| v != "0")
        {
            self.m.note_class(*class);
            let mut reference = self.class_ref(*class);
            if crate::module::unit_markers(self.ctx) {
                reference = crate::module::marked_class(*class, &reference);
            }
            return Js::new(
                format!("{} instanceof {reference}", value.at(crate::js::P_REL + 1)),
                crate::js::P_REL,
            );
        }
        Js::prim(format!("{}[_is]({})", self.rti(t), value.code))
    }

    /// The value of an implicit conversion to `t`: checked, or [`Self::trusted`]
    /// where the level, or a pragma of the member, does not check it.
    pub fn implicit_cast(&self, value: &Js, t: &Ty) -> Js {
        if self.checks.downcasts {
            self.as_cast(value, t)
        } else {
            self.trusted(value, t)
        }
    }

    /// `value`, which becomes a `t` without a check: only its class is found, where
    /// the uses of a `t` do not look for it ([`Ctx::adoption`]).
    pub fn trusted(&self, value: &Js, t: &Ty) -> Js {
        match self.ctx.adoption(t) {
            Some(function) if !self.in_const => {
                Js::prim(format!("dart.{function}({})", value.at(P_ASSIGN)))
            }
            _ => value.clone(),
        }
    }

    /// [`Self::trusted`] for a cast that is written, of a value of type `from`:
    /// one that already has a type of Dart got its class when it got that type.
    pub fn trusted_from(&self, value: &Js, from: &Ty, t: &Ty) -> Js {
        if self.ctx.may_be_unadopted(from) {
            self.trusted(value, t)
        } else {
            value.clone()
        }
    }

    pub fn as_cast(&self, value: &Js, t: &Ty) -> Js {
        if matches!(t, Ty::Dynamic | Ty::Void) {
            return value.clone();
        }
        if let Ty::Iface {
            class,
            nullable: true,
            ..
        } = t
        {
            if Some(*class) == self.ctx.object {
                return value.clone();
            }
        }
        Js::prim(format!("{}[_as]({})", self.rti(t), value.code))
    }

    // -----------------------------------------------------------------------
    // Function body
    // -----------------------------------------------------------------------

    /// Declares a function's parameters in the current scope and returns the
    /// list of JS parameters (`a, b = 1, opts`) and the prologue (named ones).
    pub fn declare_params(
        &mut self,
        params: &[ast::Parameter],
        tys: Option<&Ty>,
    ) -> (String, String) {
        let (js, prologue, _) = self.declare_params_with_names(params, tys);
        (js, prologue)
    }

    /// Like [`Self::declare_params`], also returning, in declaration order,
    /// `(parameter kind, Dart name, JS name)` of each one — the `noSuchMethod`
    /// forwarder passes each parameter on to the `Invocation`.
    pub fn declare_params_with_names(
        &mut self,
        params: &[ast::Parameter],
        tys: Option<&Ty>,
    ) -> ParameterDeclaration {
        let mut names: Vec<ParameterName> = Vec::new();
        let mut js_params: Vec<String> = Vec::new();
        let mut prologue = String::new();
        let mut has_named = false;
        let (pos_expected, opt_expected, named_expected): ParameterTypes = match tys {
            Some(Ty::Fn {
                pos, opt, named, ..
            }) => (pos.clone(), opt.clone(), named.clone()),
            _ => (vec![], vec![], vec![]),
        };
        let mut pi = 0;
        let mut oi = 0;
        for (i, p) in params.iter().enumerate() {
            let Some(name) = p.name else { continue };
            // External name (the key in `opts`): the public one of a 3.12 private
            // named parameter; the local one stays `name`.
            let external = p.external_name().unwrap_or(name);
            let mut ty = if p.ty.is_none() && p.function_parameters.is_none() {
                match p.kind {
                    ast::ParameterKind::Required => {
                        pos_expected.get(pi).cloned().unwrap_or(Ty::Dynamic)
                    }
                    ast::ParameterKind::Optional => {
                        opt_expected.get(oi).cloned().unwrap_or(Ty::Dynamic)
                    }
                    ast::ParameterKind::Named => named_expected
                        .iter()
                        .find(|(n, _, _)| n == self.name(external.sym))
                        .map(|(_, t, _)| t.clone())
                        .unwrap_or(Ty::Dynamic),
                }
            } else {
                self.param_ty(p)
            };
            if p.this_ {
                // `this.x`: the field's type.
                if let Some(c) = self.class {
                    if let Some(m) = self.ctx.lookup_member(
                        &self.ctx.this_ty(c),
                        self.name(name.sym),
                        false,
                        self.lib,
                    ) {
                        if p.ty.is_none() && p.function_parameters.is_none() {
                            ty = self.ctx.member_ty(&m);
                        }
                    }
                }
            }
            let jsn = self.declare(name.sym, ty.clone());
            // The JS parameter stays declared in the whole function, even
            // where the Dart name is out of scope (the body of a constructor
            // with `this.y`): a local `y` there gets another JS name.
            self.param_names.push(jsn.clone());
            if self.wildcard == Some(name.sym) {
                self.wildcard_params.insert(
                    name.span.start,
                    Local {
                        js: jsn.clone(),
                        ty: ty.clone(),
                        lazy_init: None,
                        late_check: false,
                        late_final: false,
                        late: None,
                        array: false,
                        wide_array: false,
                        host_list: None,
                        exact: false,
                        constant: false,
                        value: None,
                        starts_null: false,
                    },
                );
            }
            match p.kind {
                ast::ParameterKind::Required => {
                    pi += 1;
                    names.push((p.kind, self.name(name.sym).to_string(), jsn.clone()));
                    js_params.push(jsn);
                }
                ast::ParameterKind::Optional => {
                    oi += 1;
                    let def = self.parameter_default(i, p, &ty, P_ASSIGN + 1);
                    let def = def.as_deref().unwrap_or("null");
                    names.push((p.kind, self.name(name.sym).to_string(), jsn.clone()));
                    js_params.push(format!("{jsn} = {def}"));
                }
                ast::ParameterKind::Named => {
                    has_named = true;
                    let def = self.parameter_default(i, p, &ty, P_COND + 1);
                    let def = def.as_deref().unwrap_or("null");
                    // The `noSuchMethod` `Invocation` sees the external name.
                    let key = self.name(external.sym);
                    names.push((p.kind, key.to_string(), jsn.clone()));
                    let named_key = self.ctx.named_key(key);
                    prologue.push_str(&format!(
                        "let {jsn} = opts && {} ? opts{} : {def};\n",
                        js::has_named("opts", &named_key),
                        js::prop_access(&named_key)
                    ));
                }
            }
        }
        if has_named {
            js_params.push("opts".to_string());
        }
        (js_params.join(", "), prologue, names)
    }

    /// The parameters of `f`, when it is `async` or `sync*`; `names` are the
    /// declared ones ([`Self::declare_params_with_names`]).
    pub fn own_parameters(&self, f: &ast::Function, names: &[ParameterName]) -> OwnParameters {
        match f.modifier {
            ast::AsyncModifier::None | ast::AsyncModifier::AsyncStar => OwnParameters::default(),
            ast::AsyncModifier::Async | ast::AsyncModifier::SyncStar => OwnParameters {
                names: names.iter().map(|(_, _, js)| js.clone()).collect(),
                written: self.written_parameters(f, names),
            },
        }
    }

    /// The JS names of the parameters of the `sync*` function `f` that its body
    /// writes, directly or in a closure; empty for another kind of function.
    /// The scan goes by name: a local that hides a parameter may add a copy.
    fn written_parameters(&self, f: &ast::Function, names: &[ParameterName]) -> Vec<String> {
        if f.modifier != ast::AsyncModifier::SyncStar || names.is_empty() {
            return Vec::new();
        }
        let span = match &f.body {
            FunctionBody::Block(s) => self.ast().stmt(*s).span,
            FunctionBody::Expression(e) => self.ast().expr(*e).span,
            _ => return Vec::new(),
        };
        let written = names_written_in(self.ast(), span);
        let parameters = f.parameters.iter().flat_map(|p| p.iter());
        parameters
            .filter_map(|p| p.name)
            .zip(names)
            .filter(|(name, _)| written.contains(&name.sym))
            .map(|(_, (_, _, js))| js.clone())
            .collect()
    }

    /// The code of the default value of the optional parameter `p`, of index `i`
    /// and type `ty`: its own, or the one that it inherits. `None` is `null`.
    fn parameter_default(
        &mut self,
        i: usize,
        p: &ast::Parameter,
        ty: &Ty,
        minimum: u8,
    ) -> Option<String> {
        match p.default_value {
            Some(d) => {
                // It sees none of the parameters, which the last scope has: `([int y = y])`
                // may read a constant of the function around it.
                self.default_code(minimum, |e| {
                    let parameters = std::mem::take(e.scopes.last_mut().expect("scope"));
                    let value = e.emit_expr(d, Some(ty)).0;
                    *e.scopes.last_mut().expect("scope") = parameters;
                    Some(value)
                })
            }
            None => self.inherited_default(i, minimum),
        }
    }

    /// The code of a default value, written by `value`, as one expression that
    /// needs nothing else: the temporaries that the body of the function declares
    /// are out of the scope of its parameters.
    pub(crate) fn default_code(
        &mut self,
        minimum: u8,
        value: impl FnOnce(&mut Self) -> Option<Js>,
    ) -> Option<String> {
        let saved_const = std::mem::replace(&mut self.in_const, true);
        let kind = std::mem::replace(&mut self.async_kind, AsyncKind::None);
        let (temps, out) = (
            std::mem::take(&mut self.temps),
            std::mem::take(&mut self.w.out),
        );
        let js = value(self);
        let temps = std::mem::replace(&mut self.temps, temps);
        let out = std::mem::replace(&mut self.w.out, out);
        self.async_kind = kind;
        self.in_const = saved_const;
        let js = js?;
        if temps.is_empty() && out.is_empty() {
            return Some(js.into_at(minimum));
        }
        let mut code = String::from("(() => {\n");
        if !temps.is_empty() {
            code.push_str(&format!("let {};\n", temps.join(", ")));
        }
        code.push_str(&format!("{out}return {};\n}})()", js.into_at(P_ASSIGN)));
        Some(code)
    }

    /// Emits a function body (block or expression) into the current writer.
    pub fn emit_body(&mut self, body: &FunctionBody) {
        match body {
            FunctionBody::Block(s) => {
                let stmt = self.ast().stmt(*s);
                if let StmtKind::Block(stmts) = &stmt.kind {
                    // The body block is a scope inside the parameters' scope (a
                    // local may shadow a parameter, as in the VM); in JS it is
                    // still the same function body.
                    let nonnegative = self.ctx.production()
                        && self.async_kind == AsyncKind::None
                        && crate::nonnegative::enabled()
                        && !self
                            .ctx
                            .program
                            .library(self.ctx.program.unit(self.unit).library)
                            .uri
                            .starts_with("dart:");
                    let outer: HashSet<SymbolId> = if nonnegative {
                        self.scopes.iter().flat_map(|s| s.keys().copied()).collect()
                    } else {
                        HashSet::default()
                    };
                    let saved_nonnegative = std::mem::replace(
                        &mut self.nonnegative,
                        nonnegative.then(|| {
                            crate::nonnegative::NonNegative::new(self.unit, stmt.span, outer)
                        }),
                    );
                    self.push_scope();
                    self.hoist_locals(stmts);
                    self.fresh_list_append = self.fresh_lists(stmts);
                    for &st in stmts.iter() {
                        self.emit_stmt(st);
                        if self.always_exits(st) {
                            break;
                        }
                    }
                    self.pop_scope();
                    self.nonnegative = saved_nonnegative;
                } else {
                    self.emit_stmt(*s);
                }
            }
            FunctionBody::Expression(e) => {
                let expected = self.ret_ty.clone();
                // Dot shorthand (3.10) in an `=> e` of an `async` function: the
                // value's context is `FutureOr<T>`, which denotes what `T`
                // denotes (`return` already unwraps the `Future`).
                let future = match (&self.async_kind, &expected) {
                    (AsyncKind::Async, Ty::Iface { args, .. }) if !args.is_empty() => {
                        Some(Ty::FutureOr {
                            arg: Box::new(args[0].clone()),
                            nullable: false,
                        })
                    }
                    (AsyncKind::Async, Ty::FutureOr { .. }) => Some(expected.clone()),
                    _ => None,
                };
                // The value is checked against `FutureOr<T>`, not the
                // function's `Future<T>`.
                let (js, ty) = match future {
                    Some(ctx) => {
                        self.with_shorthand_context(*e, &ctx, |s| s.emit_expr(*e, Some(&ctx)))
                    }
                    None => self.emit_expr(*e, Some(&expected)),
                };
                let (js, ty) = self.convert_async_value(*e, js, ty, &expected);
                self.returns.push(ty);
                if matches!(self.async_kind, AsyncKind::None | AsyncKind::Async) {
                    // `void f() => e` still returns the value of `e`.
                    crate::emit_line!(self.w, "return {};", js.code);
                } else {
                    crate::emit_line!(self.w, "{};", js.code);
                }
            }
            FunctionBody::Empty | FunctionBody::Native(_) => {}
        }
    }

    /// Declares the block's local functions ahead of time (for mutual recursion).
    pub fn hoist_locals(&mut self, _stmts: &[StmtId]) {}

    /// Builds the full text of a function: `head` is the header
    /// (`function(a) {`, `(a) => {`, `m(a) {`); applies the async/generator transformation.
    ///
    /// `own` are its parameters ([`Self::own_parameters`]).
    pub fn wrap_async_head(
        &self,
        kind: AsyncKind,
        head: &str,
        prologue: &str,
        own: &OwnParameters,
        body: &str,
        ret_ty: &Ty,
    ) -> String {
        let suspended = || self.m.super_uses.suspend(body);
        let inner_ty = match ret_ty {
            Ty::Iface { args, .. } if !args.is_empty() => args[0].clone(),
            Ty::FutureOr { arg, .. } => (**arg).clone(),
            _ => Ty::Dynamic,
        };
        match kind {
            AsyncKind::None => format!("{head}\n{prologue}{body}}}"),
            // Production: an `async` body without `await` (no `yield` in its
            // text, which is also how a nested `async` closure shows) runs to
            // the end in its first step: a plain function in place of the
            // generator, with the same completer, the same zone-registered
            // step (`_wrapJsFunctionForAsync`) and the same start, return and
            // error paths: an error makes the step run again with it, and only
            // deliver it. The arrow keeps `this`; a body naming the
            // JavaScript `arguments` keeps the generator.
            // `DARTFORGE_JSPROD_SYNC_ASYNC_BODIES=0` keeps the generator.
            AsyncKind::Async
                if self.ctx.production()
                    && !body.contains("yield")
                    && !mentions_js_arguments(body)
                    && dartforge_elements::env_switch!("DARTFORGE_JSPROD_SYNC_ASYNC_BODIES")
                        .is_none_or(|v| v != "0") =>
            {
                self.m.use_sdk("async");
                let rti = self.rti(&inner_ty);
                format!(
                    "{head}\n{prologue}let t$completer = async._makeAsyncAwaitCompleter({rti});\n\
let t$body = async._wrapJsFunctionForAsync((t$code, t$res) => {{\n\
  if (t$code === 1) {{ {TAKEN} {} }}\n\
  return async._asyncReturn((() => {{\n{body}}})(), t$completer);\n\
}});\n\
return async._asyncStartSync(t$body, t$completer);\n}}",
                    deliver("async._asyncRethrow(t$res, t$completer)")
                )
            }
            AsyncKind::Async => {
                let body = &suspended();
                self.m.use_sdk("async");
                let rti = self.rti(&inner_ty);
                // Production: a state machine instead of the generator
                // (`crate::async_machine`); what it does not handle keeps
                // the generator. `DARTFORGE_JSPROD_ASYNC_MACHINE=0` keeps
                // them all.
                let user_futures = match (self.ctx.filter, self.ctx.core.future_class) {
                    (Some(f), Some(future)) => f.user_futures(future),
                    _ => true,
                };
                if let Some(lowered) = self.state_machine(head, own, |mutable_free, is_class| {
                    let outer = format!("{head}\n{prologue}");
                    crate::async_machine::lower_async(
                        body,
                        &rti,
                        &outer,
                        mutable_free,
                        user_futures,
                        is_class,
                    )
                }) {
                    return format!("{head}\n{prologue}{lowered}}}");
                }
                format!(
                    "{head}\n{prologue}let t$completer = async._makeAsyncAwaitCompleter({rti});\n\
let t$gen = (function*() {{\n{body}}}).call(this);\n\
let t$body = async._wrapJsFunctionForAsync((t$code, t$res) => {{\n\
  let t$r;\n\
  if (t$code === 1) {TAKEN}\n\
  try {{ t$r = t$code === 1 ? t$gen.throw(t$res) : t$gen.next(t$res); }}\n\
  catch (t$e) {{ {} }}\n\
  if (t$r.done) return async._asyncReturn(t$r.value, t$completer);\n\
  return async._asyncAwait(t$r.value, t$body, t$completer);\n\
}});\n\
return async._asyncStartSync(t$body, t$completer);\n}}",
                    deliver("async._asyncRethrow(t$e, t$completer)")
                )
            }
            AsyncKind::AsyncStar => {
                let body = &suspended();
                self.m.use_sdk("async");
                let rti = self.rti(&inner_ty);
                format!(
                    "{head}\n{prologue}let t$gen = (function*() {{\n{body}}}).call(this);\n\
let t$controller;\n\
let t$body = async._wrapJsFunctionForAsync((t$code, t$res) => {{\n\
  let t$r;\n\
  if (t$code === 1) {TAKEN}\n\
  try {{ t$r = t$code === 2 ? t$gen.return(void 0) : t$code === 1 ? t$gen.throw(t$res) : t$gen.next(t$res); }}\n\
  catch (t$e) {{ {} }}\n\
  if (t$r.done) {}\n\
  return async._asyncStarHelper(t$r.value, t$body, t$controller);\n\
}});\n\
t$controller = async._makeAsyncStarStreamController({rti}, t$body);\n\
return async._streamOfController(t$controller);\n}}",
                    deliver("async._asyncStarHelper(t$e, 1, t$controller)"),
                    deliver("async._asyncStarHelper(null, 0, t$controller)")
                )
            }
            AsyncKind::SyncStar => {
                let body = &suspended();
                self.m.use_sdk("async");
                // Production: the same state machine. The arrows keep `this`,
                // and the body starts with a copy, for each iterator, of the
                // parameters that it writes.
                let written = &own.written;
                let numbered = || (1..).zip(written);
                if let Some(lowered) = self.state_machine(head, own, |mutable_free, is_class| {
                    let outer = format!("{head}\n{prologue}");
                    let copies: String = numbered()
                        .map(|(i, js)| format!("let {js} = t$own${i};\n"))
                        .collect();
                    let body = format!("{copies}{body}");
                    crate::async_machine::lower_sync_star(
                        &body,
                        written.len(),
                        &outer,
                        mutable_free,
                        is_class,
                    )
                }) {
                    let copies: String = numbered()
                        .map(|(i, js)| format!("let t$own${i} = {js};\n"))
                        .collect();
                    let steps = format!("{copies}{lowered}");
                    let rti = self.rti(&inner_ty);
                    // `_makeSyncStarIterable` would make the type of the iterable.
                    let make = match self.ctx.sync_star_iterable {
                        Some(c) if self.ctx.typed_by_elements(c) => {
                            format!("new {}.new", self.class_ref(c))
                        }
                        _ => "async._makeSyncStarIterable".to_string(),
                    };
                    return format!(
                        "{head}\n{prologue}return {make}({rti}, () => {{\n{steps}}});\n}}"
                    );
                }
                let rti = self.rti(&inner_ty);
                // They go as arguments of the generator, a copy for each
                // iterator (JS118).
                let copies: String = written.iter().map(|js| format!(", {js}")).collect();
                let own = copies.strip_prefix(", ").unwrap_or_default();
                format!(
                    "{head}\n{prologue}let t$self = this;\n\
return async._makeSyncStarIterable({rti}, () => {{\n\
  let t$gen = (function*({own}) {{\n{body}}}).call(t$self{copies});\n\
  return (t$it, t$code, t$err) => {{\n\
    let t$r;\n\
    try {{ t$r = t$code === 1 ? t$gen.throw(t$err) : t$gen.next(); }}\n\
    catch (t$e) {{ t$it[_datum] = t$e; return 3; }}\n\
    if (t$r.done) return 0;\n\
    if (t$r.value instanceof async._IterationMarker) return t$it[_yieldStar](t$r.value.value);\n\
    t$it[_current] = t$r.value;\n\
    return 1;\n\
  }};\n\
}});\n}}"
                )
            }
        }
    }

    /// Production: the state machine that `lower` makes of the body of the
    /// function `head`, with the parameters `own` (`crate::async_machine`);
    /// `None` keeps the generator. `lower` takes the names that code outside the
    /// body may write, and the test of a class ([`crate::ctx::Ctx::is_class_path`]).
    fn state_machine(
        &self,
        head: &str,
        own: &OwnParameters,
        lower: impl FnOnce(
            &HashSet<String>,
            &dyn Fn(&str, &str) -> bool,
        ) -> Result<String, &'static str>,
    ) -> Option<String> {
        if !self.ctx.production()
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_ASYNC_MACHINE")
                .is_some_and(|v| v == "0")
        {
            return None;
        }
        // Locals of the enclosing functions a closure here may share: a value
        // read from one before an `await` is kept. Its own parameters change
        // only in its body, and the receiver of an extension never does.
        let mutable_free: HashSet<String> = (self.scopes.iter())
            .flat_map(|s| s.values())
            .filter(|l| l.js != "$this" && !own.names.contains(&l.js))
            .map(|l| l.js.clone())
            .collect();
        match lower(&mutable_free, &|library, name| {
            self.ctx.is_class_path(library, name)
        }) {
            Ok(text) => Some(text),
            Err(why) => {
                if dartforge_elements::env_switch!("DARTFORGE_JSPROD_ASYNC_MACHINE_DEBUG").is_some()
                {
                    eprintln!("async machine: generator kept ({why}): {head}");
                }
                None
            }
        }
    }

    // -----------------------------------------------------------------------
    // Statements
    // -----------------------------------------------------------------------

    pub fn emit_stmt(&mut self, s: StmtId) {
        let stmt = self.ast().stmt(s);
        let label_inside = match stmt.kind {
            StmtKind::While { .. } | StmtKind::DoWhile { .. } => false,
            // The variables of a pattern, the test of a loop emitted twice and
            // the iterator of an `await for` come before the JavaScript loop.
            StmtKind::For { .. } => true,
            StmtKind::ForIn { await_, .. } => await_,
            _ => return self.emit_stmt_inner(s),
        };
        let mut label = self.loop_label.take();
        if label.is_none()
            && self
                .ctx
                .unit_facts(self.unit)
                .continued_switch_in(stmt.span)
        {
            label = Some(self.fresh_label());
        }
        self.loops.push(label.clone());
        if label_inside {
            self.loop_label = label;
        } else {
            self.emit_loop_label(label.as_deref());
        }
        self.emit_stmt_inner(s);
        self.loops.pop();
    }

    fn emit_stmt_inner(&mut self, s: StmtId) {
        let stmt = self.ast().stmt(s);
        match &stmt.kind {
            StmtKind::Block(stmts) => {
                self.w.open("{");
                self.push_scope();
                for &st in stmts.iter() {
                    self.emit_stmt(st);
                    if self.always_exits(st) {
                        break;
                    }
                }
                self.pop_scope();
                self.w.close("}");
            }
            StmtKind::Variables(list) => self.emit_var_list(list),
            StmtKind::PatternVariables { pattern, value, .. } => {
                let schema = self.pattern_schema(*pattern);
                let (vjs, vty) = self.emit_expr(*value, schema.as_ref());
                let (vjs, vty) = match &schema {
                    _ if vty.is_dynamic() => (self.coerce_to_pattern(*pattern, vjs), vty),
                    Some(s) => self.coerce_to(vjs, vty, s),
                    None => (vjs, vty),
                };
                let t = self.temp();
                crate::emit_line!(self.w, "{t} = {};", vjs.code);
                let mut binds = Vec::new();
                let cond = self.pattern_cond(*pattern, &t, &vty, &mut binds);
                for (_, _, jsn) in &binds {
                    crate::emit_line!(self.w, "let {jsn} = null;");
                }
                if cond != "true" {
                    crate::emit_line!(
                        self.w,
                        "if (!({cond})) dart.throw(new core.StateError.new(\"Pattern matching error\"));"
                    );
                    self.m.use_sdk("core");
                }
            }
            StmtKind::Function(fid) => self.emit_local_function(*fid),
            StmtKind::Expression(e) => {
                // SDK mode: `JS('', 'throw #', x)` is a statement.
                if self.ctx.sdk.is_some() {
                    if let Some(t) = crate::own_sdk::js_statement(self, *e) {
                        crate::emit_line!(self.w, "{t};");
                        return;
                    }
                }
                let js = self.emit_discarded(*e);
                // A call with nothing to do (`crate::accessor_inline`) leaves
                // an empty statement.
                if js.code == "void 0" {
                    crate::emit_line!(self.w, ";");
                } else {
                    crate::emit_line!(self.w, "{};", js.code);
                }
            }
            StmtKind::If {
                condition,
                case_pattern,
                guard,
                then,
                else_,
            } => {
                if let Some(pat) = case_pattern {
                    let (vjs, vty) = self.emit_expr(*condition, None);
                    let t = self.temp();
                    crate::emit_line!(self.w, "{t} = {};", vjs.code);
                    self.w.open("{");
                    self.push_scope();
                    let mut binds = Vec::new();
                    let cond = self.pattern_cond(*pat, &t, &vty, &mut binds);
                    for (_, _, jsn) in &binds {
                        crate::emit_line!(self.w, "let {jsn} = null;");
                    }
                    let mut full = cond;
                    if let Some(g) = guard {
                        let (gjs, _) = self.emit_expr(*g, Some(&self.ctx.t_bool()));
                        full =
                            format!("{} && {}", paren_if_needed(&full), gjs.at(crate::js::P_AND));
                    }
                    crate::open_block!(self.w, "if ({full}) {{");
                    // The then branch is a scope inside the pattern
                    // variables'; the else branch does not see them.
                    self.push_scope();
                    self.emit_stmt(*then);
                    self.pop_scope();
                    self.w.close("}");
                    let pattern_scope = self.scopes.pop();
                    if let Some(e) = else_ {
                        self.w.open("else {");
                        self.push_scope();
                        self.emit_stmt(*e);
                        self.pop_scope();
                        self.w.close("}");
                    }
                    if let Some(scope) = pattern_scope {
                        self.scopes.push(scope);
                    }
                    self.pop_scope();
                    self.w.close("}");
                    return;
                }
                self.pending_promotions.clear();
                self.negated_promotions.clear();
                let cjs = self.emit_cond(*condition).0.code;
                let promos = std::mem::take(&mut self.pending_promotions);
                let neg_promos = std::mem::take(&mut self.negated_promotions);
                // Constant condition (typical of `const bool.fromEnvironment`):
                // the dead branch is not emitted, as in dartdevc.
                if cjs == "false" || cjs == "true" {
                    let live = if cjs == "true" { Some(*then) } else { *else_ };
                    if let Some(st) = live {
                        self.push_scope();
                        self.emit_stmt(st);
                        self.pop_scope();
                    }
                    return;
                }
                crate::open_block!(self.w, "if ({}) {{", cjs);
                self.push_scope();
                for (sym, t) in &promos {
                    if let Some(loc) = self.lookup_local(*sym).cloned() {
                        self.declare_promoted(*sym, loc, t.clone());
                    }
                }
                self.emit_stmt(*then);
                self.pop_scope();
                self.w.close("}");
                if let Some(e) = else_ {
                    self.w.open("else {");
                    self.push_scope();
                    for (sym, t) in &neg_promos {
                        if let Some(loc) = self.lookup_local(*sym).cloned() {
                            self.declare_promoted(*sym, loc, t.clone());
                        }
                    }
                    self.emit_stmt(*e);
                    self.pop_scope();
                    self.w.close("}");
                } else if self.stmt_ends_with_jump(*then) {
                    // `if (x is! T) return;` promotes `x` in the rest of the block.
                    for (sym, t) in &neg_promos {
                        self.set_local_ty(*sym, t.clone());
                    }
                }
            }
            StmtKind::While { condition, body } => {
                let cjs = self.emit_cond(*condition).0.code;
                crate::open_block!(self.w, "while ({cjs}) {{");
                self.push_scope();
                self.continue_scopes.push(false);
                self.emit_stmt(*body);
                self.continue_scopes.pop();
                self.pop_scope();
                self.w.close("}");
            }
            StmtKind::DoWhile { body, condition } => {
                self.w.open("do {");
                self.push_scope();
                self.continue_scopes.push(false);
                self.emit_stmt(*body);
                self.continue_scopes.pop();
                self.pop_scope();
                let cjs = self.emit_cond(*condition).0.code;
                crate::close_block!(self.w, "}} while ({cjs});");
            }
            StmtKind::For {
                init,
                condition,
                updates,
                body,
                ..
            } => {
                let label = self.loop_label.take();
                self.push_scope();
                if let Some(ast::ForInit::Variables(list)) = init {
                    if list
                        .variables
                        .iter()
                        .any(|v| v.initializer.is_some_and(|e| self.contains_closure(e)))
                    {
                        self.emit_for_capturing_init(label, list, *condition, updates, |s| {
                            s.emit_stmt(*body);
                        });
                        self.pop_scope();
                        return;
                    }
                }
                let mut copied = false;
                let init_js = match init {
                    Some(ast::ForInit::Variables(list)) => self.emit_header_variables(list),
                    Some(ast::ForInit::Expression(e)) => self.emit_discarded(*e).code,
                    // The pattern declaration comes out before the loop, in a
                    // block of its own.
                    Some(ast::ForInit::Pattern { pattern, value, .. }) => {
                        self.w.open("{");
                        let binds = self.emit_pattern_variables(*pattern, *value);
                        if self.closure_inside(self.ast().stmt(s).span) {
                            let init = self.pattern_loop_variables(&binds);
                            copied = !init.is_empty();
                            init
                        } else {
                            String::new()
                        }
                    }
                    None => String::new(),
                };
                let counter = self.positive_counter_modulo(init, *condition, updates, *body);
                let previous_counter = std::mem::replace(&mut self.counter_modulo, counter);
                let plan = self.typed_read_loop(init, *condition, updates, *body);
                let upd: Vec<String> = updates
                    .iter()
                    .map(|u| self.emit_discarded(*u).code)
                    .collect();
                let versioned = plan.is_some();
                if let Some(plan) = plan {
                    self.w.open(&format!("if ({}) {{", plan.guard));
                    let saved = std::mem::replace(&mut self.typed_loop_raw, plan.raw);
                    let cond_js = self.emit_cond(condition.unwrap()).0.code;
                    self.emit_loop_label(label.as_deref());
                    self.w.open(&format!(
                        "for ({init_js}; {cond_js}; {}) {{",
                        upd.join(", ")
                    ));
                    self.push_scope();
                    self.continue_scopes.push(false);
                    self.emit_stmt(*body);
                    self.continue_scopes.pop();
                    self.pop_scope();
                    self.w.close("}");
                    self.typed_loop_raw = saved;
                    self.w.close("}");
                    self.w.open("else {");
                }
                // A list of the browser, and a body that only reads the page.
                let walk = (!versioned && init_js.starts_with("let "))
                    .then(|| self.page_walk(init, *condition, updates, *body))
                    .flatten();
                let names = walk.and_then(|(list, index)| {
                    let list = self.lookup_local(list)?.js.clone();
                    Some((list, self.lookup_local(index)?.js.clone()))
                });
                let (init_js, cond_js) = match (names, condition) {
                    (Some((list, index)), _) => {
                        let n = self.loop_temp();
                        (
                            format!("{init_js}, {n} = {list}.length"),
                            format!("{index} < {n}"),
                        )
                    }
                    (None, Some(c)) => (init_js, self.emit_cond(*c).0.code),
                    (None, None) => (init_js, String::new()),
                };
                self.emit_loop_label(label.as_deref());
                self.w.open(&format!(
                    "for ({init_js}; {cond_js}; {}) {{",
                    upd.join(", ")
                ));
                self.push_scope();
                self.continue_scopes.push(false);
                self.page_walks.extend(walk);
                self.emit_stmt(*body);
                if walk.is_some() {
                    self.page_walks.pop();
                }
                self.continue_scopes.pop();
                self.pop_scope();
                self.w.close("}");
                if versioned {
                    self.w.close("}");
                }
                self.counter_modulo = previous_counter;
                if copied {
                    self.pop_scope();
                }
                if let Some(ast::ForInit::Pattern { .. }) = init {
                    self.w.close("}");
                }
                self.pop_scope();
            }
            StmtKind::ForIn {
                await_,
                target,
                iterable,
                body,
            } => {
                self.continue_scopes.push(false);
                self.emit_for_in(*await_, target, *iterable, *body);
                self.continue_scopes.pop();
            }
            StmtKind::Switch { value, cases } => self.emit_switch(*value, cases),
            StmtKind::Break(label) => match label {
                Some(l) => {
                    let js = self.js_label(self.name(l.sym));
                    crate::emit_line!(self.w, "break {js};");
                }
                // The innermost `switch` or loop: a `switch` that needs its
                // label only when no loop was entered since it began.
                None => match self.switch_labels.last() {
                    Some((Some(l), depth)) if *depth == self.continue_scopes.len() => {
                        let l = l.clone();
                        crate::emit_line!(self.w, "break {l};");
                    }
                    _ => self.w.line("break;"),
                },
            },
            StmtKind::Continue(label) => match label {
                Some(l) => {
                    let n = self.name(l.sym).to_string();
                    if let Some((_, loop_label, state)) = self
                        .case_labels
                        .iter()
                        .rev()
                        .find(|(k, _, _)| *k == n)
                        .cloned()
                    {
                        crate::emit_line!(self.w, "{state};");
                        crate::emit_line!(self.w, "continue {loop_label};");
                    } else {
                        let js = self.js_label(&n);
                        crate::emit_line!(self.w, "continue {js};");
                    }
                }
                None => self.emit_unlabeled_continue(),
            },
            StmtKind::Return(e) => match e {
                Some(e) => {
                    let expected = self.ret_ty.clone();
                    // In an `async` body the value is a `FutureOr<T>` (a
                    // `dynamic` one may be a future).
                    let expected = match (&self.async_kind, &expected) {
                        (AsyncKind::Async, Ty::Iface { args, .. }) if !args.is_empty() => {
                            Ty::FutureOr {
                                arg: Box::new(args[0].clone()),
                                nullable: false,
                            }
                        }
                        (AsyncKind::Async, Ty::FutureOr { .. }) => expected.clone(),
                        _ => expected,
                    };
                    let (js, ty) = self.emit_expr(*e, Some(&expected));
                    let (js, ty) = self.convert_async_value(*e, js, ty, &expected);
                    self.returns.push(ty);
                    crate::emit_line!(self.w, "return {};", js.code);
                }
                None => self.w.line("return;"),
            },
            StmtKind::Yield { star, value } => {
                // Context: the element type (`yield e`) or the generator's own
                // return type (`yield* e`), when known.
                let element = self.generator_element(&self.ret_ty.clone());
                let context = match (star, &element) {
                    (false, Some(e)) => Some(e.clone()),
                    (true, Some(_)) => Some(self.ret_ty.non_null()),
                    _ => None,
                };
                let (mut js, ty) = self.emit_expr(*value, context.as_ref());
                // `yield* e` where the function is `dynamic` or `Object`: `e` is still
                // converted to `Iterable<dynamic>`, as the CFE does; the runtime of a
                // `sync*` trusts it.
                if *star && element.is_none() && self.async_kind == AsyncKind::SyncStar {
                    let iterable = self.ctx.t_iterable(Ty::Dynamic);
                    js = self.coerce_to(js, ty.clone(), &iterable).0;
                }
                // In a generator, `return e;` is forbidden: `returns` keeps the
                // produced element types, which give the inferred return type of
                // a function literal (`emit_function_expr`).
                let produced = if *star {
                    self.generator_element(&ty).unwrap_or(Ty::Dynamic)
                } else {
                    ty
                };
                self.returns.push(produced);
                match (self.async_kind, star) {
                    (AsyncKind::AsyncStar, false) => {
                        self.m.use_sdk("async");
                        crate::emit_line!(
                            self.w,
                            "yield async._IterationMarker.yieldSingle({});",
                            js.code
                        );
                    }
                    (AsyncKind::AsyncStar, true) => {
                        self.m.use_sdk("async");
                        crate::emit_line!(
                            self.w,
                            "yield async._IterationMarker.yieldStar({});",
                            js.code
                        );
                    }
                    (AsyncKind::SyncStar, true) => {
                        self.m.use_sdk("async");
                        crate::emit_line!(
                            self.w,
                            "yield async._IterationMarker.yieldStar({});",
                            js.code
                        );
                    }
                    _ => crate::emit_line!(self.w, "yield {};", js.code),
                }
            }
            StmtKind::Try {
                body,
                catches,
                finally_,
            } => self.emit_try(*body, catches, *finally_),
            StmtKind::Labeled { labels, body } => {
                let mut js_labels = Vec::new();
                for l in labels.iter() {
                    let jl = self.fresh_label();
                    self.labels.push((self.name(l.sym).to_string(), jl.clone()));
                    js_labels.push(jl);
                }
                // A single JS label is enough: the others become aliases for it.
                let first = js_labels[0].clone();
                for l in labels.iter().skip(1) {
                    let n = self.name(l.sym).to_string();
                    if let Some(e) = self.labels.iter_mut().rev().find(|(k, _)| *k == n) {
                        e.1 = first.clone();
                    }
                }
                let body_stmt = self.ast().stmt(*body);
                let is_loop = matches!(
                    body_stmt.kind,
                    StmtKind::For { .. }
                        | StmtKind::ForIn { .. }
                        | StmtKind::While { .. }
                        | StmtKind::DoWhile { .. }
                );
                // A labeled declaration stays in the enclosing scope (no JS
                // block): nothing can break to its label.
                let declaration = matches!(
                    body_stmt.kind,
                    StmtKind::Variables(_)
                        | StmtKind::PatternVariables { .. }
                        | StmtKind::Function(_)
                );
                if declaration {
                    self.emit_stmt(*body);
                } else if is_loop {
                    // The label of a loop marks the JavaScript loop itself.
                    self.loop_label = Some(first);
                    self.emit_stmt(*body);
                } else {
                    // A `switch` too: its emission may start with the
                    // assignment of its value, which a bare label would mark
                    // instead of the `switch`.
                    crate::open_block!(self.w, "{first}: {{");
                    self.emit_stmt(*body);
                    self.w.close("}");
                }
                for _ in labels.iter() {
                    self.labels.pop();
                }
            }
            StmtKind::Assert { condition, message } => {
                if crate::own_sdk::omit_assert(self.ctx, self.lib) {
                    return;
                }
                let cjs = self.emit_cond(*condition).0.code;
                let msg = match message {
                    Some(m) => self.emit_expr(*m, None).0.code,
                    None => "null".to_string(),
                };
                let text = js::string_literal(self.text(self.expr(*condition).span));
                crate::emit_line!(
                    self.w,
                    "if (!({cjs})) dart.assertFailed({msg}, null, 0, 0, {text});"
                );
            }
            StmtKind::Empty => self.w.line(";"),
        }
    }

    pub fn js_label(&self, name: &str) -> String {
        self.labels
            .iter()
            .rev()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_else(|| name.to_string())
    }

    /// Boolean condition (with `dart.test` when the type is not a strict `bool`).
    pub fn emit_cond(&mut self, e: ExprId) -> (Js, Ty) {
        let (js, ty) = self.emit_expr(e, Some(&self.ctx.t_bool()));
        let js = if self.ctx.is_bool(&ty) {
            js
        } else if !self.checks.downcasts {
            // A trusted condition (`-O3`, `dart2js:downcast:trust`): no
            // check, and only `true` is true, as `dart2js` compiles it.
            Js::prim(format!("({} === true)", js.at(crate::js::P_EQ)))
        } else if ty.is_class(self.ctx.bool_) {
            Js::prim(format!("dart.test({})", js.code))
        } else {
            Js::prim(format!("dart.dtest({})", js.code))
        };
        (js, ty)
    }

    /// Declares the variable `v` of the `late` declaration `list`, of type
    /// `declared` if it is written: its JavaScript name, and the text that it holds
    /// until it has a value. That is `void 0` for a type without `null`. A `null`
    /// may be `undefined` in JavaScript (the result of a function without a
    /// `return`, a value of interop), so the variable of a type that takes it holds
    /// the class `LateError`, which is no value of Dart (its `Type` is another
    /// object).
    fn declare_late(
        &mut self,
        list: &ast::VariableList,
        v: &ast::Variable,
        declared: Option<&Ty>,
    ) -> (String, &'static str) {
        let mut ty = Ty::Dynamic;
        let init = v.initializer.map(|e| {
            let temps_before = self.temps.len();
            let outer = std::mem::replace(&mut self.never_waits, true);
            let (mut js, t) = self.emit_expr(e, declared);
            self.never_waits = outer;
            ty = t;
            // The initializer is written again at each read, and a read may run
            // while another is still evaluating it (a closure called from the
            // initializer). Its temporaries are then its own, one set per
            // evaluation: the temporary of a `switch` expression's value, the
            // variables of its patterns.
            if self.temps.len() > temps_before {
                let own: Vec<String> = self.temps.drain(temps_before..).collect();
                js = Js::prim(format!(
                    "(() => {{\nlet {};\nreturn {};\n}})()",
                    own.join(", "),
                    js.code
                ));
            }
            js.into_at(crate::js::P_ASSIGN + 1)
        });
        let ty = declared.cloned().unwrap_or(ty);
        let empty = if ty.is_dynamic() || self.ctx.is_potentially_nullable(&ty) {
            self.m.use_sdk("_internal");
            "_internal.LateError"
        } else {
            "void 0"
        };
        let js = self.declare(v.name.sym, ty);
        if let Some(l) = self
            .scopes
            .last_mut()
            .and_then(|s| s.get_mut(&v.name.sym))
            .filter(|l| l.js == js)
        {
            l.late_check = init.is_none();
            l.lazy_init = init;
            l.late_final = list.final_;
            l.late = Some(empty);
        }
        (js, empty)
    }

    fn emit_var_list(&mut self, list: &ast::VariableList) {
        let declared = list.ty.map(|t| self.resolve_type(t));
        for v in list.variables.iter() {
            // Another declaration with the same name in the same scope: the program
            // is invalid (shadowing one from an outer scope is allowed).
            if self.wildcard != Some(v.name.sym)
                && self
                    .scopes
                    .last()
                    .is_some_and(|s| s.contains_key(&v.name.sym))
            {
                let name = self.name(v.name.sym).to_string();
                self.language_error(
                    v.name.span,
                    format!("'{name}' is already declared in this scope."),
                );
            }
            if list.late {
                let (jsn, empty) = self.declare_late(list, v, declared.as_ref());
                crate::emit_line!(self.w, "let {jsn} = {empty};");
                continue;
            }
            match v.initializer {
                Some(e) => {
                    let (js, ty) = self.emit_initializer(list, e, declared.as_ref());
                    let ty = match &declared {
                        Some(d) => d.clone(),
                        None => ty,
                    };
                    let jsn = self.declare(v.name.sym, ty);
                    crate::emit_line!(self.w, "let {jsn} = {};", js.code);
                    if matches!(self.expr(e).kind, ExprKind::Null) {
                        self.declare_null(v.name.sym);
                    }
                    if list.const_ {
                        self.declare_constant(v.name.sym, &js.code);
                    }
                    // A fresh list literal, or (without a declared type,
                    // so the same element type) a read already proven an
                    // array (`final views = containers[i].views;`).
                    let fresh =
                        crate::proven_array::fresh_list_literal(self.ast(), e, declared.is_some());
                    let read = (!fresh && declared.is_none())
                        .then(|| self.proven_array_element(e))
                        .flatten();
                    // A literal under a declared type that is not a `List`
                    // (`final Object o = [1];`) takes its element type from its
                    // elements, and a promotion (`o is List<Object>`) then gives
                    // the local a wider one.
                    let wide = read.as_ref().is_some_and(|element| {
                        !self.array_element_exact(e, element.has_no_params())
                    }) || declared
                        .as_ref()
                        .is_some_and(|d| crate::proven_array::list_element(self.ctx, d).is_none());
                    if list.final_
                        && !list.const_
                        && (fresh || read.is_some())
                        && let Some(l) = self.scopes.last_mut().and_then(|s| s.get_mut(&v.name.sym))
                    {
                        l.array = true;
                        l.wide_array = wide;
                    }
                    // `final nodes = element.childNodes;`. The type of the element is
                    // the same one (`Ctx::returned_list`).
                    if list.final_
                        && !list.const_
                        && declared.is_none()
                        && let Some(c) = self.host_list_value(e)
                        && let Some(l) = self.scopes.last_mut().and_then(|s| s.get_mut(&v.name.sym))
                    {
                        l.host_list = Some(c);
                    }
                    if list.final_
                        && declared.is_none()
                        && self.generative_construction(e)
                        && let Some(l) = self.scopes.last_mut().and_then(|s| s.get_mut(&v.name.sym))
                    {
                        l.exact = true;
                    }
                }
                None => {
                    let ty = declared.clone().unwrap_or(Ty::Dynamic);
                    let jsn = self.declare(v.name.sym, ty);
                    crate::emit_line!(self.w, "let {jsn} = null;");
                    self.declare_null(v.name.sym);
                }
            }
        }
    }

    /// The local `sym`, just declared, is `null` until it is assigned.
    fn declare_null(&mut self, sym: SymbolId) {
        if let Some(l) = self.scopes.last_mut().and_then(|s| s.get_mut(&sym)) {
            l.starts_null = true;
        }
    }

    /// The initial value `e` of a variable of `list`: a constant expression if the
    /// list is `const`.
    fn emit_initializer(
        &mut self,
        list: &ast::VariableList,
        e: ExprId,
        declared: Option<&Ty>,
    ) -> (Js, Ty) {
        let saved = self.in_const;
        self.in_const |= list.const_;
        let initial = self.emit_expr(e, declared);
        self.in_const = saved;
        initial
    }

    /// The `const` local `sym`, just declared, holds the constant that `code` gives.
    fn declare_constant(&mut self, sym: SymbolId, code: &str) {
        let value = self.closed_constant(code);
        if let Some(l) = self.scopes.last_mut().and_then(|s| s.get_mut(&sym)) {
            l.constant = true;
            l.value = value;
        }
    }

    /// Declares the variables `list` of the header of a `for`, statement or element,
    /// and returns the declaration. None of them is `late`: the parser refuses it.
    pub(crate) fn emit_header_variables(&mut self, list: &ast::VariableList) -> String {
        let declared = list.ty.map(|t| self.resolve_type(t));
        let mut parts = Vec::with_capacity(list.variables.len());
        for v in list.variables.iter() {
            let initial =
                (v.initializer).map(|e| self.emit_initializer(list, e, declared.as_ref()));
            let (js, ty) = initial.map_or((None, Ty::Null), |(js, ty)| (Some(js), ty));
            let name = self.declare(v.name.sym, declared.clone().unwrap_or(ty));
            parts.push(match js {
                Some(js) => {
                    if list.const_ {
                        self.declare_constant(v.name.sym, &js.code);
                    }
                    format!("{name} = {}", js.at(P_ASSIGN + 1))
                }
                None => name,
            });
        }
        format!("let {}", parts.join(", "))
    }

    fn emit_local_function(&mut self, fid: ast::FunctionId) {
        let f = self.ast().function(fid);
        let name = f.name.expect("local function with a name");
        let ty = self.local_fn_ty(f);
        let jsn = self.declare(name.sym, ty.clone());
        // The signature is that of `local_fn_ty` (the one in scope, which the
        // calls already read). The shared type gives the return type inferred
        // from every `return`, also those of branches not emitted (`if (false)`).
        let common = self
            .ctx
            .bodies
            .units
            .get(self.unit.0 as usize)
            .and_then(|u| {
                u.function_runtime_type(fid)
                    .or_else(|| u.local_type(name.span.start))
            });
        // A call of a local function reads nothing of its object: one that is
        // never a value is a function of JavaScript, as in dart2js.
        let reified = !self.ctx.production()
            || (self.ctx.unit_facts(self.unit))
                .torn_functions(self.ast())
                .contains(&name.sym);
        let (fn_js, inferred) = self.emit_function_expr(fid, Some(&ty), common, reified);
        crate::emit_line!(self.w, "let {jsn} = {};", fn_js.code);
        // Without a written return type, the local function's return type is
        // the one inferred from the body (the same its rti carries): the
        // following reads see it. Inside its own body (recursion) it still
        // returns `dynamic`.
        if f.return_type.is_none() && matches!(inferred, Ty::Fn { .. }) {
            self.set_local_ty(name.sym, inferred);
        }
    }

    /// Declared type of a function (local or expression) from its annotation.
    pub fn local_fn_ty(&mut self, f: &ast::Function) -> Ty {
        let mut tps = Vec::new();
        let mut scope_params = Vec::new();
        for tp in f.type_params.iter() {
            let p = self
                .ctx
                .fresh_param(self.name(tp.name.sym), self.ctx.t_object_q());
            let jsn = self.type_param_js_name(&p.name);
            scope_params.push((p.id, jsn));
            tps.push(p);
        }
        let saved = self.fn_type_params.clone();
        let mut new = scope_params.clone();
        new.extend(saved.iter().cloned());
        self.fn_type_params = new;
        for (tp, p) in f.type_params.iter().zip(tps.iter_mut()) {
            if let Some(b) = tp.bound {
                let bt = self.resolve_type(b);
                self.ctx.set_bound(p.id, bt.clone());
                *p.bound = bt;
            }
        }
        let ret = f
            .return_type
            .map(|r| self.resolve_type(r))
            .unwrap_or(Ty::Dynamic);
        let (pos, opt, named) = match &f.parameters {
            Some(ps) => self.resolve_params(ps),
            None => (vec![], vec![], vec![]),
        };
        self.fn_type_params = saved;
        Ty::Fn {
            type_params: tps,
            ret: Box::new(ret),
            pos,
            opt,
            named,
            nullable: false,
        }
    }

    /// Whether a function expression occurs inside `e`. Sub-expressions are
    /// allocated before their parent, so they sit right below `e` in the
    /// arena, with spans inside its span.
    pub(crate) fn contains_closure(&self, e: ExprId) -> bool {
        let ast = self.ast();
        let span = ast.expr(e).span;
        (0..=e.0)
            .rev()
            .map(|i| ast.expr(ExprId(i)))
            .take_while(|x| x.span.start >= span.start && x.span.end <= span.end)
            .any(|x| matches!(x.kind, ast::ExprKind::FunctionExpression(_)))
    }

    /// `for (var i = 0, f = () => i; c; u) b` where a closure in the
    /// initializer captures the loop variables. Dart makes the initializer's
    /// variables those of the first iteration, but a JS `for` copies them
    /// into a fresh environment before it. The variables are declared without
    /// value in the header and initialized in the first iteration, where the
    /// condition also runs; the update still runs in the next iteration's
    /// copy, as in Dart.
    pub(crate) fn emit_for_capturing_init(
        &mut self,
        label: Option<String>,
        list: &ast::VariableList,
        condition: Option<ExprId>,
        updates: &[ExprId],
        body: impl FnOnce(&mut Self),
    ) {
        let first = format!("t${}", self.temp_counter);
        self.temp_counter += 1;
        let declared = list.ty.map(|t| self.resolve_type(t));
        let mut names = vec![format!("{first} = true")];
        let mut inits = Vec::new();
        for v in list.variables.iter() {
            let (ijs, ity) = match v.initializer {
                Some(e) => {
                    let (j, t) = self.emit_expr(e, declared.as_ref());
                    (j.at(P_ASSIGN + 1).to_string(), t)
                }
                None => ("null".to_string(), Ty::Null),
            };
            let ty = declared.clone().unwrap_or(ity);
            let jsn = self.declare(v.name.sym, ty);
            inits.push(format!("{jsn} = {ijs};"));
            names.push(jsn);
        }
        let upd: Vec<String> = updates
            .iter()
            .map(|u| self.emit_discarded(*u).code)
            .collect();
        self.emit_loop_label(label.as_deref());
        self.w.open(&format!(
            "for (let {}; ; {}) {{",
            names.join(", "),
            upd.join(", ")
        ));
        self.w.open(&format!("if ({first}) {{"));
        crate::emit_line!(self.w, "{first} = false;");
        for i in inits {
            self.w.line(&i);
        }
        self.w.close("}");
        if let Some(c) = condition {
            let cjs = self.emit_cond(c).0.code;
            crate::emit_line!(self.w, "if (!({cjs})) break;");
        }
        self.push_scope();
        self.continue_scopes.push(false);
        body(self);
        self.continue_scopes.pop();
        self.pop_scope();
        self.w.close("}");
    }

    /// The line of the JavaScript label of the loop that follows, if any.
    fn emit_loop_label(&mut self, label: Option<&str>) {
        if let Some(label) = label {
            crate::emit_line!(self.w, "{label}:");
        }
    }

    fn emit_for_in(
        &mut self,
        await_: bool,
        target: &ast::ForInTarget,
        iterable: ExprId,
        body: StmtId,
    ) {
        let label = self.loop_label.take();
        // Production: `for (x in [a, b])` iterates a list nobody else can
        // see; without its reified type it is the same JavaScript array,
        // iterated the same way (`DARTFORGE_JSPROD_BARE_LOOP_LISTS=0` keeps
        // `JSArray.of`).
        let saved_bare = self.bare_list;
        if !await_
            && self.ctx.production()
            && matches!(self.expr(iterable).kind, ast::ExprKind::List { .. })
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_BARE_LOOP_LISTS")
                .is_none_or(|v| v != "0")
        {
            self.bare_list = Some(iterable);
        }
        let (ijs, ity) = self.emit_expr(iterable, None);
        self.bare_list = saved_bare;
        let (ijs, ity) = self.checked_iterable(iterable, ijs, ity, await_);
        let elem_ty = if await_ {
            self.ctx
                .stream_
                .and_then(|s| self.ctx.as_super(&ity, s))
                .and_then(|t| t.args().first().cloned())
                .unwrap_or(Ty::Dynamic)
        } else {
            self.ctx
                .iterable_
                .and_then(|s| self.ctx.as_super(&ity, s))
                .and_then(|t| t.args().first().cloned())
                .unwrap_or(Ty::Dynamic)
        };
        self.push_scope();
        let (var_js, decl_ty, pattern) = match target {
            ast::ForInTarget::Declared { ty, name, .. } => {
                let t = ty.map(|t| self.resolve_type(t)).unwrap_or(elem_ty.clone());
                (self.declare(name.sym, t.clone()), t, None)
            }
            ast::ForInTarget::Pattern { pattern, .. } => {
                (self.temp(), elem_ty.clone(), Some(*pattern))
            }
            ast::ForInTarget::Expression(e) => {
                let t = self.temp();
                (
                    t,
                    elem_ty.clone(),
                    Some(*e).map(|_| ast::PatternId(u32::MAX)),
                )
            }
        };
        if await_ {
            self.m.use_sdk("async");
            let it = self.temp();
            let elem_rti = self.rti(&elem_ty);
            let recipe = self
                .ctx
                .recipe_of("dart:async", "StreamIterator", "async|StreamIterator");
            crate::emit_line!(
                self.w,
                "{it} = async.StreamIterator.new({elem_rti}[_eval](\"{recipe}<0>\"), {});",
                ijs.code
            );
            self.w.open("try {");
            self.emit_loop_label(label.as_deref());
            crate::open_block!(self.w, "while ((yield {it}.moveNext())) {{");
            match pattern {
                Some(p) if p.0 != u32::MAX => {
                    crate::emit_line!(self.w, "let {var_js} = {it}.current;");
                    self.emit_pattern_bind_stmt(p, &var_js, &elem_ty);
                }
                Some(_) => {
                    if let ast::ForInTarget::Expression(e) = target {
                        let current = format!("{it}.current");
                        let (value, ty) =
                            self.checked_target_value(iterable, *e, &current, &elem_ty);
                        let (ljs, _) = self.emit_assign_to(*e, &value, &ty);
                        crate::emit_line!(self.w, "{};", ljs.code);
                    }
                }
                None => {
                    let current = format!("{it}.current");
                    let value = self.checked_loop_value(iterable, &current, &elem_ty, &decl_ty);
                    crate::emit_line!(self.w, "let {var_js} = {value};");
                }
            }
            self.emit_stmt(body);
            self.w.close("}");
            self.w.close("}");
            self.w.open("finally {");
            crate::emit_line!(self.w, "yield {it}.cancel();");
            self.w.close("}");
        } else {
            let reads =
                matches!(target, ast::ForInTarget::Declared { .. }) && self.page_reads(body, &[]);
            let source = self.open_array_walk(iterable, &ijs, &ity, reads);
            match pattern {
                Some(p) if p.0 != u32::MAX => {
                    match &source {
                        Some(cur) => crate::emit_line!(self.w, "let {var_js} = {cur};"),
                        None => crate::open_block!(self.w, "for (let {var_js} of {}) {{", ijs.code),
                    }
                    self.emit_pattern_bind_stmt(p, &var_js, &elem_ty);
                }
                Some(_) => {
                    match &source {
                        Some(cur) => crate::emit_line!(self.w, "let {var_js} = {cur};"),
                        None => crate::open_block!(self.w, "for (let {var_js} of {}) {{", ijs.code),
                    }
                    if let ast::ForInTarget::Expression(e) = target {
                        let (value, ty) =
                            self.checked_target_value(iterable, *e, &var_js, &elem_ty);
                        let (ljs, _) = self.emit_assign_to(*e, &value, &ty);
                        crate::emit_line!(self.w, "{};", ljs.code);
                    }
                }
                None => match &source {
                    Some(cur) => {
                        let value = self.checked_loop_value(iterable, cur, &elem_ty, &decl_ty);
                        crate::emit_line!(self.w, "let {var_js} = {value};");
                    }
                    None => {
                        crate::open_block!(self.w, "for (let {var_js} of {}) {{", ijs.code);
                        let value = self.checked_loop_value(iterable, &var_js, &elem_ty, &decl_ty);
                        if value != var_js {
                            crate::emit_line!(self.w, "{var_js} = {value};");
                        }
                    }
                },
            }
            self.emit_stmt(body);
            self.w.close("}");
        }
        self.pop_scope();
    }

    /// Production: opens the loop of a synchronous `for`-`in` (the statement
    /// or the element of a literal) over `iterable`, of value `ijs` and type
    /// `ity`, and returns the text of the current element. `None` leaves the
    /// JavaScript `for…of`, which is the loop of the development profile, as
    /// in DDC.
    ///
    /// Dart walks an iterable with its iterator, and the one of a list throws
    /// `ConcurrentModificationError` when the length is another one at the next
    /// step. The `for…of` over a JavaScript array has no such test. As in
    /// `dart2js` (`_buildForInIndexable` and `_buildForInIterator`):
    ///
    /// * a JavaScript array is walked by index, and the length is compared
    ///   after the body, before the next step (a `continue` gets there, a
    ///   `break` does not: the iterator would not be asked again either). The
    ///   first step needs no test, for nothing runs before it. The length of
    ///   the condition is the first one: each later step starts by comparing
    ///   it with the current one;
    /// * without the comparison when the length cannot change
    ///   ([`Self::walked_array`]);
    /// * any other iterable is walked with its Dart iterator, which compares:
    ///   `for (it = x.iterator; it.moveNext();) { v = it.current; … }`;
    /// * a `List` that is not known to be an array almost always is one. The
    ///   loop asks once, at its start, and is one of the two above. Making the
    ///   iterator of an array costs more than walking a short one
    ///   (`docs/JS-PRODUCAO-VELOCIDADE.md`, §16.32).
    ///
    /// The private libraries of the runtime (`dart:_runtime`, `dart:_rti`…)
    /// keep the `for…of` for what is not known to be an array: part of their
    /// code runs while the runtime loads, before the extension members of the
    /// arrays they walk are installed.
    pub(crate) fn open_array_walk(
        &mut self,
        iterable: ExprId,
        ijs: &Js,
        ity: &Ty,
        reads: bool,
    ) -> Option<String> {
        if !self.ctx.production() {
            return None;
        }
        // A list of the browser, as an array: a live one may change inside the loop, and
        // dart2js compares its length too (`_buildForInIndexable` of `ssa/builder.dart`),
        // but not where the body only `reads` the page ([`Self::page_reads`]).
        let view = self.array_view(iterable, ity);
        if self.host_list_receiver(&view) {
            let (list, n, i) = (self.loop_temp(), self.loop_temp(), self.loop_temp());
            let compare = if reads {
                String::new()
            } else {
                self.m.use_sdk("_js_helper");
                format!(
                    "{list}.length === {n} || _js_helper.throwConcurrentModificationError({list}), "
                )
            };
            crate::open_block!(
                self.w,
                "for (let {list} = {}, {n} = {list}.length, {i} = 0; {i} < {n}; {compare}{i}++) {{",
                ijs.at(P_ASSIGN)
            );
            let element = (self.ctx.list_)
                .and_then(|l| self.ctx.as_super(&view, l))
                .and_then(|l| l.args().first().cloned());
            return Some(if element.is_some_and(|t| self.ctx.adopts_result(&t)) {
                format!("dart.adoptNative({list}[{i}])")
            } else {
                format!("{list}[{i}]")
            });
        }
        if let Some(fixed) = self.walked_array(iterable, ity) {
            let (list, i) = (self.loop_temp(), self.loop_temp());
            let source = ijs.at(P_ASSIGN);
            if fixed {
                crate::open_block!(
                    self.w,
                    "for (let {list} = {source}, {i} = 0; {i} < {list}.length; {i}++) {{"
                );
            } else {
                let n = self.loop_temp();
                self.m.use_sdk("_js_helper");
                crate::open_block!(
                    self.w,
                    "for (let {list} = {source}, {n} = {list}.length, {i} = 0; {i} < {n}; {list}.length === {n} || _js_helper.throwConcurrentModificationError({list}), {i}++) {{"
                );
            }
            return Some(format!("{list}[{i}]"));
        }
        if self.ctx.program.library(self.lib).uri.starts_with("dart:_") {
            return None;
        }
        // The member as `Iterable` declares it, also for a `dynamic`
        // receiver that -O3 does not cast.
        let iterable = self
            .ctx
            .iterable_
            .and_then(|c| self.ctx.as_super(ity, c))
            .or_else(|| {
                self.ctx
                    .iterable_
                    .map(|c| Ty::iface_args(c, vec![Ty::Dynamic]))
            })
            .unwrap_or(ity.clone());
        let key = self.member_key_string(&iterable, "iterator");
        let get = match key.strip_prefix('"').and_then(|k| k.strip_suffix('"')) {
            Some(k) if js::is_js_ident(k) => format!(".{k}"),
            _ => format!("[{key}]"),
        };
        let it = self.loop_temp();
        let list = |l| self.ctx.as_super(ity, l).is_some();
        if !self.ctx.list_.is_some_and(list) {
            crate::open_block!(
                self.w,
                "for (let {it} = {}{get}; {it}.moveNext();) {{",
                ijs.at(js::P_PRIMARY)
            );
            return Some(format!("{it}.current"));
        }
        let (array, n, i) = (self.loop_temp(), self.loop_temp(), self.loop_temp());
        self.m.use_sdk("_js_helper");
        crate::open_block!(
            self.w,
            "for (let {it} = {}, {array} = Array.isArray({it}), {n} = {array} ? {it}.length : ({it} = {it}{get}, 0), {i} = 0; {array} ? {i} < {n} : {it}.moveNext(); {array} && ({it}.length === {n} || _js_helper.throwConcurrentModificationError({it}), {i}++)) {{",
            ijs.at(P_ASSIGN)
        );
        Some(format!("({array} ? {it}[{i}] : {it}.current)"))
    }

    /// Whether `iterable`, of type `ity`, can only be a JavaScript array (or
    /// typed array), and then whether nothing changes its length during the
    /// loop: a typed array, a constant list and a literal, which only the loop
    /// sees. The literal is also here because the world counts no iterator for
    /// it (`dartforge_world::impact`, `iteration_protocol`).
    /// `DARTFORGE_JSPROD_INDEXED_LOOPS=0` leaves the others to the iterator.
    fn walked_array(&self, iterable: ExprId, ity: &Ty) -> Option<bool> {
        if self.fixed_list(iterable) {
            return Some(true);
        }
        if dartforge_elements::env_switch!("DARTFORGE_JSPROD_INDEXED_LOOPS")
            .is_some_and(|v| v == "0")
        {
            return None;
        }
        if let Some(class) = self.indexable_receiver(ity) {
            return Some(self.ctx.filter.is_some_and(|f| f.typed_array_class(class)));
        }
        self.proven_array(iterable).map(|_| false)
    }

    /// `e` is a list literal, or reads a constant that is one.
    pub(crate) fn fixed_list(&self, e: ExprId) -> bool {
        match &self.expr(e).kind {
            ast::ExprKind::Parenthesized(i) => self.fixed_list(*i),
            ast::ExprKind::List { .. } => true,
            ast::ExprKind::Identifier(_) | ast::ExprKind::Property { .. } => self
                .common_resolution(e)
                .is_some_and(|r| crate::proven_array::constant_list(self.ctx, r)),
            _ => false,
        }
    }

    /// Destructures `value_js` with the pattern, declaring the variables (irrefutable pattern).
    pub fn emit_pattern_bind_stmt(&mut self, p: ast::PatternId, value_js: &str, vty: &Ty) {
        let mut binds = Vec::new();
        let cond = self.pattern_cond(p, value_js, vty, &mut binds);
        for (_, _, jsn) in &binds {
            crate::emit_line!(self.w, "let {jsn} = null;");
        }
        if cond != "true" {
            self.m.use_sdk("core");
            crate::emit_line!(
                self.w,
                "if (!({cond})) dart.throw(new core.StateError.new(\"Pattern matching error\"));"
            );
        }
    }

    /// An unlabeled `continue`. The `while (true)` of a `switch` with case
    /// labels is no loop of the program: inside it, `continue` names the
    /// enclosing loop, as dart2js does. A mark left for the code after the
    /// `switch` would be a value the `switch` can have, and would stay when a
    /// `finally` takes the jump elsewhere.
    fn emit_unlabeled_continue(&mut self) {
        match (self.continue_scopes.last(), self.loops.last()) {
            (Some(true), Some(Some(label))) => {
                crate::emit_line!(self.w, "continue {label};");
            }
            _ => self.w.line("continue;"),
        }
    }

    /// Whether the constants of `cases` are seen to differ for `===`: then the first
    /// one of a case selects that case. A case can repeat an earlier one, by the same
    /// or by another name, and `NaN` selects nothing.
    fn constants_differ(&self, cases: &[ast::SwitchCase]) -> bool {
        let mut constants = Vec::new();
        for p in cases.iter().filter_map(|c| c.pattern) {
            self.pattern_constants(p, &mut constants);
        }
        let mut seen = HashSet::default();
        (constants.into_iter()).all(|e| {
            (self.primitive_constant(e).or_else(|| self.enum_constant(e)))
                .is_some_and(|v| seen.insert(v))
        })
    }

    fn emit_switch(&mut self, value: ExprId, cases: &[ast::SwitchCase]) {
        let (mut vjs, vty) = self.emit_expr(value, None);
        // Classic JS switch when the value is primitive/enum and all cases are constants.
        let all_const = cases.iter().all(|c| match c.pattern {
            None => true,
            Some(p) => self.is_simple_const_pattern(p),
        });
        let prim = self.equal_by_identity(&vty)
            || matches!(vty, Ty::Iface { class, .. } if Some(class) == self.ctx.type_);
        let no_guards = cases.iter().all(|c| c.guard.is_none());
        let has_case_labels = cases.iter().any(|c| !c.labels.is_empty());
        if all_const && prim && no_guards && (!has_case_labels || self.constants_differ(cases)) {
            let label = self.fresh_label();
            // `switch` compares with `===`, and a `null` from JavaScript may
            // be `undefined`.
            if self.ctx.is_potentially_nullable(&vty)
                && cases
                    .iter()
                    .filter_map(|c| c.pattern)
                    .any(|p| self.may_match_null(p))
            {
                vjs = if !self.ctx.legacy_browsers() {
                    Js::new(format!("{} ?? null", vjs.at(js::P_PRIMARY)), js::P_ASSIGN)
                } else if crate::expr::is_simple(&vjs.code) {
                    Js::prim(format!("({0} == null ? null : {0})", vjs.code))
                } else {
                    let t = self.temp();
                    Js::prim(format!(
                        "({t} = {}, {t} == null ? null : {t})",
                        vjs.at(js::P_ASSIGN)
                    ))
                };
            }
            if has_case_labels {
                // `continue label` to another case: a loop with a state variable.
                let state = self.temp();
                crate::emit_line!(self.w, "{state} = {};", vjs.code);
                crate::emit_line!(self.w, "{label}:");
                self.w.open("while (true) {");
                self.w.open(&format!("switch ({state}) {{"));
                self.continue_scopes.push(true);
                // `break` leaves the `while (true)`.
                self.switch_labels
                    .push((Some(label.clone()), self.continue_scopes.len()));
                let mut n_pushed = 0;
                for c in cases {
                    // The value that selects the case: its first constant, or for
                    // `default:` a new object, equal to no constant.
                    let selector = match c.pattern {
                        Some(p) => self.const_pattern_values(p).first().cloned(),
                        None => Some("{}".to_string()),
                    };
                    if let Some(first) = selector {
                        for l in c.labels.iter() {
                            self.case_labels.push((
                                self.name(l.sym).to_string(),
                                label.clone(),
                                format!("{state} = {first}"),
                            ));
                            n_pushed += 1;
                        }
                    }
                }
                for c in cases {
                    match c.pattern {
                        None => self.w.line("default:"),
                        Some(p) => {
                            for cv in self.const_pattern_values(p) {
                                crate::emit_line!(self.w, "case {}:", cv);
                            }
                        }
                    }
                    // An empty case shares the next case's body.
                    if c.body.is_empty() {
                        continue;
                    }
                    self.w.open("{");
                    self.push_scope();
                    for &s in c.body.iter() {
                        self.emit_stmt(s);
                    }
                    self.pop_scope();
                    if !self.ends_with_jump(&c.body) {
                        crate::emit_line!(self.w, "break {label};");
                    }
                    self.w.close("}");
                }
                self.w.close("}");
                self.w.line("break;");
                self.w.close("}");
                for _ in 0..n_pushed {
                    self.case_labels.pop();
                }
                self.switch_labels.pop();
                self.continue_scopes.pop();
                return;
            }
            crate::emit_line!(self.w, "{label}:");
            crate::open_block!(self.w, "switch ({}) {{", vjs.code);
            self.switch_labels.push((None, self.continue_scopes.len()));
            // A case that never matches (`Liveness::dead_case`) loses its
            // label, and its body unless an empty case before it falls into
            // it (the world's rule, `dartforge_world::impact`).
            let mut falls = false;
            for c in cases {
                let has_stmts = !c.body.is_empty();
                let dead = c
                    .pattern
                    .is_some_and(|p| self.ctx.filter.is_some_and(|f| f.dead_case(self.unit, p)));
                if dead && !falls {
                    continue;
                }
                falls = !has_stmts && (!dead || falls);
                match c.pattern {
                    None => self.w.line("default:"),
                    Some(_) if dead => {}
                    Some(p) => {
                        let consts = self.const_pattern_values(p);
                        for cv in consts {
                            crate::emit_line!(self.w, "case {}:", cv);
                        }
                    }
                }
                if has_stmts {
                    self.w.open("{");
                    self.push_scope();
                    for &s in c.body.iter() {
                        self.emit_stmt(s);
                    }
                    self.pop_scope();
                    // Dart 3: no implicit fallthrough.
                    if !self.ends_with_jump(&c.body) {
                        crate::emit_line!(self.w, "break {label};");
                    }
                    self.w.close("}");
                }
            }
            self.w.close("}");
            self.switch_labels.pop();
            return;
        }
        // General form: a labeled block with pattern tests. With case labels
        // (`continue L` to another case), a `while (true)` whose state
        // variable selects the case (-1: match the patterns).
        let label = self.fresh_label();
        let t = self.temp();
        crate::emit_line!(self.w, "{t} = {};", vjs.code);
        // The reads that the cases' patterns share, cleared before the first.
        let patterns: Vec<ast::PatternId> = cases.iter().filter_map(|c| c.pattern).collect();
        let guarded = cases.iter().any(|c| {
            c.guard
                .is_some_and(|g| !self.effect_free_guard(g, c.pattern))
        });
        let (mut scope, reset) = self.pattern_scope(&patterns, &vty, guarded);
        if let Some(reset) = reset {
            crate::emit_line!(self.w, "{reset};");
        }
        let labeled = cases.iter().any(|c| !c.labels.is_empty());
        let state = labeled.then(|| self.temp());
        let mut n_pushed = 0;
        if let Some(state) = &state {
            crate::emit_line!(self.w, "{state} = -1;");
            crate::open_block!(self.w, "{label}: while (true) {{");
            self.continue_scopes.push(true);
            let mut i = 0;
            let mut k = 0;
            while i < cases.len() {
                let mut j = i;
                while j + 1 < cases.len() && cases[j].body.is_empty() {
                    j += 1;
                }
                for c in &cases[i..=j] {
                    for l in c.labels.iter() {
                        self.case_labels.push((
                            self.name(l.sym).to_string(),
                            label.clone(),
                            format!("{state} = {k}"),
                        ));
                        n_pushed += 1;
                    }
                }
                k += 1;
                i = j + 1;
            }
        } else {
            crate::open_block!(self.w, "{label}: {{");
        }
        self.switch_labels
            .push((Some(label.clone()), self.continue_scopes.len()));
        let mut i = 0;
        let mut k = 0;
        while i < cases.len() {
            // Consecutive cases without a body share the next body.
            let mut j = i;
            while j + 1 < cases.len() && cases[j].body.is_empty() {
                j += 1;
            }
            let group = &cases[i..=j];
            let body_case = &cases[j];
            self.w.open("{");
            self.push_scope();
            let mut alts: Vec<String> = Vec::new();
            let mut binds = Vec::new();
            // Several heads sharing a body: each binds its own variables (a
            // closure in its guard captures that head's), copied to the
            // body's variables when it matches.
            let per_head = group.len() > 1;
            let mut head_scopes = 0;
            let mut heads: Vec<Vec<(SymbolId, Ty, String)>> = Vec::new();
            for c in group {
                let mut hb = Vec::new();
                if per_head {
                    self.push_scope();
                    head_scopes += 1;
                }
                let cond = match c.pattern {
                    None => "true".to_string(),
                    Some(p) => self.pattern_cond_in(&mut scope, p, &t, &vty, &mut hb),
                };
                let mut full = cond;
                if let Some(g) = c.guard {
                    let (gjs, _) = self.emit_expr(g, Some(&self.ctx.t_bool()));
                    full = format!("{} && {}", paren_if_needed(&full), gjs.at(crate::js::P_AND));
                }
                alts.push(full);
                heads.push(hb);
            }
            if per_head && heads.iter().any(|h| !h.is_empty()) {
                // The body's variables: those of the last head, with fresh
                // names while the heads' are still in use.
                let body_vars: Vec<(SymbolId, Ty, String)> = heads
                    .last()
                    .map(|h| {
                        h.iter()
                            .map(|(sym, ty, _)| (*sym, ty.clone(), self.declare(*sym, ty.clone())))
                            .collect()
                    })
                    .unwrap_or_default();
                for (alt, hb) in alts.iter_mut().zip(&heads) {
                    let copies: Vec<String> = body_vars
                        .iter()
                        .filter_map(|(sym, _, b)| {
                            let (_, _, h) = hb.iter().find(|(s, _, _)| s == sym)?;
                            Some(format!("{b} = {h}"))
                        })
                        .collect();
                    if !copies.is_empty() {
                        *alt = format!("{} && ({}, true)", paren_if_needed(alt), copies.join(", "));
                    }
                }
                for hb in heads.drain(..) {
                    binds.extend(hb);
                }
                for _ in 0..head_scopes {
                    self.pop_scope();
                }
                for (sym, ty, js) in &body_vars {
                    self.declare_js(*sym, js.clone(), ty.clone());
                }
                binds.extend(body_vars);
            } else {
                for _ in 0..head_scopes {
                    self.pop_scope();
                }
                // The heads' variables stay visible to the body.
                for hb in heads.drain(..) {
                    for (sym, ty, js) in &hb {
                        if per_head {
                            self.declare_js(*sym, js.clone(), ty.clone());
                        }
                    }
                    binds.extend(hb);
                }
            }
            for (_, _, jsn) in &binds {
                crate::emit_line!(self.w, "let {jsn} = null;");
            }
            let full = if alts.len() == 1 {
                alts.remove(0)
            } else {
                alts.iter()
                    .map(|a| format!("({a})"))
                    .collect::<Vec<_>>()
                    .join(" || ")
            };
            let full = match &state {
                Some(state) => format!("{state} === {k} || {state} === -1 && ({full})"),
                None => full,
            };
            k += 1;
            crate::open_block!(self.w, "if ({full}) {{");
            // The body is a scope inside the pattern variables' one.
            self.push_scope();
            for &s in body_case.body.iter() {
                self.emit_stmt(s);
            }
            self.pop_scope();
            if !self.ends_with_jump(&body_case.body) {
                crate::emit_line!(self.w, "break {label};");
            }
            self.w.close("}");
            self.pop_scope();
            self.w.close("}");
            i = j + 1;
        }
        if state.is_some() {
            // No case matched: leave the loop.
            crate::emit_line!(self.w, "break {label};");
            self.w.close("}");
            for _ in 0..n_pushed {
                self.case_labels.pop();
            }
            self.continue_scopes.pop();
        } else {
            self.w.close("}");
        }
        self.switch_labels.pop();
    }

    /// Whether `s` always leaves the function, so what follows it in a block
    /// is dead and is not emitted. Only with a production filter (the
    /// world folds the same conditions and skips the same statements:
    /// `dartforge_world::Constants::always_exits`, which this mirrors).
    pub fn always_exits(&self, s: StmtId) -> bool {
        if !self.ctx.filter.is_some_and(|f| f.production()) {
            return false;
        }
        match &self.ast().stmt(s).kind {
            StmtKind::Return(_) => true,
            StmtKind::Expression(e) => matches!(
                self.expr(*e).kind,
                ast::ExprKind::Throw(_) | ast::ExprKind::Rethrow
            ),
            StmtKind::Block(ss) => ss.iter().any(|t| self.always_exits(*t)),
            StmtKind::If {
                condition,
                case_pattern: None,
                guard: None,
                then,
                else_,
            } => match self.constant(*condition) {
                Some(true) => self.always_exits(*then),
                Some(false) => else_.is_some_and(|e| self.always_exits(e)),
                None => false,
            },
            _ => false,
        }
    }

    pub fn stmt_ends_with_jump(&self, s: StmtId) -> bool {
        match &self.ast().stmt(s).kind {
            StmtKind::Block(b) => self.ends_with_jump(b),
            _ => self.ends_with_jump(std::slice::from_ref(&s)),
        }
    }

    fn ends_with_jump(&self, body: &[StmtId]) -> bool {
        let Some(last) = body.last() else {
            return false;
        };
        matches!(
            self.ast().stmt(*last).kind,
            StmtKind::Break(_) | StmtKind::Continue(_) | StmtKind::Return(_)
        ) || matches!(&self.ast().stmt(*last).kind, StmtKind::Expression(e) if matches!(self.expr(*e).kind, ast::ExprKind::Throw(_) | ast::ExprKind::Rethrow))
    }

    pub fn is_simple_const_pattern(&self, p: ast::PatternId) -> bool {
        match &self.ast().pattern(p).kind {
            ast::PatternKind::Constant(e) => self.is_switchable_const(*e),
            ast::PatternKind::Or(a, b) => {
                self.is_simple_const_pattern(*a) && self.is_simple_const_pattern(*b)
            }
            ast::PatternKind::Parenthesized(p) => self.is_simple_const_pattern(*p),
            _ => false,
        }
    }

    /// A constant of [`Self::is_simple_const_pattern`] may be `null`.
    fn may_match_null(&self, p: ast::PatternId) -> bool {
        match &self.ast().pattern(p).kind {
            ast::PatternKind::Constant(e) => self
                .common_type(*e)
                .is_none_or(|t| self.ctx.is_potentially_nullable(&t)),
            ast::PatternKind::Or(a, b) => self.may_match_null(*a) || self.may_match_null(*b),
            ast::PatternKind::Parenthesized(p) => self.may_match_null(*p),
            _ => true,
        }
    }

    /// Whether two values of type `t` are equal only when they are `===`.
    fn equal_by_identity(&self, t: &Ty) -> bool {
        self.ctx.is_js_primitive(t) || t.class().is_some_and(|c| self.ctx.is_enum_class(c))
    }

    fn is_switchable_const(&self, e: ExprId) -> bool {
        self.is_switchable_const_at(e, 0)
    }

    /// Whether a value is equal to the constant `e` only when they are `===`: `case c:`
    /// is `c == value`, which the class of `c` can define, also behind a variable of a
    /// wider type.
    fn is_switchable_const_at(&self, e: ExprId, depth: usize) -> bool {
        match &self.expr(e).kind {
            ast::ExprKind::Int(_)
            | ast::ExprKind::Double(_)
            | ast::ExprKind::Bool(_)
            | ast::ExprKind::Null => true,
            ast::ExprKind::String(lit) => lit.constant_value().is_some(),
            ast::ExprKind::Identifier(_) | ast::ExprKind::Property { .. } => {
                let ty = self.common_type(e);
                if (ty.as_ref()).is_some_and(|t| self.equal_by_identity(t)) {
                    return true;
                }
                if let Some(v) = self.constant_variable(e) {
                    return depth <= 8
                        && crate::own_sdk::any_const_initializer(self.ctx.program, v).is_some_and(
                            |(unit, init)| {
                                if unit == self.unit {
                                    return self.is_switchable_const_at(init, depth + 1);
                                }
                                FnEmitter::new(self.ctx, self.m, unit, None, true)
                                    .is_switchable_const_at(init, depth + 1)
                            },
                        );
                }
                // The name of a type; `dynamic` and `Never` have no element.
                match self.common_resolution(e) {
                    Some(dartforge_types::resolved::Resolved::Local(_)) => {
                        self.primitive_constant(e).is_some()
                    }
                    Some(r) => matches!(
                        r,
                        dartforge_types::resolved::Resolved::Element(
                            Element::Class(_) | Element::Typedef(_)
                        )
                    ),
                    None => ty
                        .and_then(|t| t.class())
                        .is_some_and(|c| Some(c) == self.ctx.type_),
                }
            }
            ast::ExprKind::Unary {
                op: ast::UnaryOp::Neg,
                operand,
            } => self.is_switchable_const_at(*operand, depth),
            // `List<int>`, and not a function with its type arguments.
            ast::ExprKind::TypeArguments { .. } => (self.common_type(e))
                .and_then(|t| t.class())
                .is_some_and(|c| Some(c) == self.ctx.type_),
            ast::ExprKind::Parenthesized(i) => self.is_switchable_const_at(*i, depth),
            _ => false,
        }
    }

    /// What tells the enum value `e` from the others of its enum. Another enum has the
    /// same.
    fn enum_constant(&self, e: ExprId) -> Option<String> {
        use dartforge_types::const_eval::value::{Field, InstanceState};
        let InstanceState::Generic { fields, .. } =
            self.ctx.compilation_constant(self.unit, e)?.state
        else {
            return None;
        };
        (fields.iter()).find_map(|(field, v)| match (field, &v.state) {
            (Field::Index, InstanceState::Int(Some(i))) => Some(format!("enum{i}")),
            _ => None,
        })
    }

    /// What tells the constant `e` from the others that `===` compares by value: a
    /// number, a text, a `bool` or `null`. `None` for another one, for `NaN`, which
    /// equals nothing, and for a value that is not known.
    pub(crate) fn primitive_constant(&self, e: ExprId) -> Option<String> {
        use dartforge_types::const_eval::value::InstanceState;
        match self.ctx.compilation_constant(self.unit, e)?.state {
            InstanceState::Bool(Some(v)) => Some(v.to_string()),
            InstanceState::Int(Some(v)) => Some((v as f64 + 0.0).to_string()),
            InstanceState::Double(Some(v)) if !v.is_nan() => Some((v + 0.0).to_string()),
            InstanceState::Str(Some(v)) => Some(format!("{v:?}")),
            InstanceState::Null { .. } => Some("null".to_string()),
            _ => None,
        }
    }

    /// The constants of a pattern that [`Self::is_simple_const_pattern`] accepts.
    fn pattern_constants(&self, p: ast::PatternId, out: &mut Vec<ExprId>) {
        match &self.ast().pattern(p).kind {
            ast::PatternKind::Constant(e) => out.push(*e),
            ast::PatternKind::Or(a, b) => {
                self.pattern_constants(*a, out);
                self.pattern_constants(*b, out);
            }
            ast::PatternKind::Parenthesized(p) => self.pattern_constants(*p, out),
            _ => {}
        }
    }

    fn const_pattern_values(&mut self, p: ast::PatternId) -> Vec<String> {
        match &self.ast().pattern(p).kind {
            ast::PatternKind::Constant(e) => vec![self.emit_expr(*e, None).0.code],
            ast::PatternKind::Or(a, b) => {
                let mut v = self.const_pattern_values(*a);
                v.extend(self.const_pattern_values(*b));
                v
            }
            ast::PatternKind::Parenthesized(p) => self.const_pattern_values(*p),
            _ => vec![],
        }
    }

    fn emit_try(&mut self, body: StmtId, catches: &[ast::CatchClause], finally_: Option<StmtId>) {
        self.try_depth += 1;
        self.emit_try_statement(body, catches, finally_);
        self.try_depth -= 1;
    }

    fn emit_try_statement(
        &mut self,
        body: StmtId,
        catches: &[ast::CatchClause],
        finally_: Option<StmtId>,
    ) {
        self.w.open("try {");
        self.push_scope();
        self.emit_stmt(body);
        self.pop_scope();
        self.w.close("}");
        if !catches.is_empty() {
            let e = format!("t$e{}", self.unique);
            self.unique += 1;
            crate::open_block!(self.w, "catch ({e}) {{");
            let ex = format!("t$ex{}", self.unique);
            let st = format!("t$st{}", self.unique);
            self.unique += 1;
            crate::emit_line!(self.w, "let {ex} = dart.getThrown({e});");
            if catches.iter().any(|c| c.stack_trace.is_some()) {
                crate::emit_line!(self.w, "let {st} = dart.stackTrace({e});");
            }
            let mut first = true;
            let mut catch_all = false;
            for c in catches {
                let on_ty = c.on_type.map(|t| self.resolve_type(t));
                let is_all = match &on_ty {
                    None => true,
                    Some(Ty::Dynamic) => true,
                    Some(Ty::Iface {
                        class, nullable, ..
                    }) => Some(*class) == self.ctx.object && *nullable,
                    _ => false,
                };
                let cond = match &on_ty {
                    Some(t) if !is_all => self.is_test(&Js::prim(ex.clone()), t).code,
                    _ => "true".to_string(),
                };
                let head = if first {
                    format!("if ({cond}) {{")
                } else {
                    format!("else if ({cond}) {{")
                };
                first = false;
                self.w.open(&head);
                self.push_scope();
                if let Some(n) = c.exception {
                    let ty = match &on_ty {
                        Some(t) if !is_all => t.clone(),
                        _ => self.ctx.t_object(),
                    };
                    let jsn = self.declare(n.sym, ty);
                    crate::emit_line!(self.w, "let {jsn} = {ex};");
                }
                if let Some(n) = c.stack_trace {
                    let ty = self.ctx.stack_trace.map(Ty::iface).unwrap_or(Ty::Dynamic);
                    let jsn = self.declare(n.sym, ty);
                    crate::emit_line!(self.w, "let {jsn} = {st};");
                }
                self.rethrow_var.push(e.clone());
                self.emit_stmt(c.body);
                self.rethrow_var.pop();
                self.pop_scope();
                self.w.close("}");
                if is_all {
                    catch_all = true;
                    break;
                }
            }
            if !catch_all {
                crate::emit_line!(self.w, "else throw {e};");
            }
            self.w.close("}");
        }
        if let Some(f) = finally_ {
            self.w.open("finally {");
            self.push_scope();
            self.emit_stmt(f);
            self.pop_scope();
            self.w.close("}");
        }
    }

    /// True if the body contains `await`/`yield` (to decide on a generator).
    pub fn member_lookup_this(&self, name: &str, setter: bool) -> Option<Member> {
        let c = self.class?;
        self.ctx
            .lookup_member(&self.ctx.this_ty(c), name, setter, self.lib)
    }

    pub fn member_of(&self, m: &Member) -> (String, Ty) {
        let _ = m;
        (String::new(), Ty::Dynamic)
    }
}

/// JS member name: `[]` → `_get`, `[]=` → `_set`, `==` → `_equals`,
/// `unary-` → `_negate`, and `constructor`/`prototype` → `_constructor`/
/// `_prototype`. A name that the runtime uses on the objects gets a `$` at the
/// end ([`is_reserved_property`]).
///
/// This is DDC's `memberNameForDartMember` (`compiler/js_names.dart:411`).
/// The last two are mandatory, not cosmetic: `get constructor()` inside a
/// `class` is a syntax error in JavaScript ("Class constructor may not be an
/// accessor"), and `prototype` would collide with the object's own. A Dart field
/// named `constructor` exists in real code — `package:json_annotation` has one.
pub fn js_member_name(name: &str) -> String {
    js_member_name_ext(name, false)
}

/// Like [`js_member_name`], but `external` keeps the raw name: there the JS
/// member is intentional (DDC uses the same rule, with `isExternal`).
pub fn js_member_name_ext(name: &str, external: bool) -> String {
    match name {
        "[]" => "_get".into(),
        "[]=" => "_set".into(),
        "==" => "_equals".into(),
        "unary-" => "_negate".into(),
        "constructor" | "prototype" if !external => format!("_{name}"),
        _ if !external && is_reserved_property(name) => format!("{name}$"),
        _ => name.to_string(),
    }
}

/// Whether the public name `name` would be a property that the compiler or the
/// runtime has on the objects of the program: `$ti`, the type arguments of a
/// generic instance (`_instanceType` in `rti.dart`), or the storage of a field
/// (`$C$x$1c`, [`crate::production_private_name`]). With any number of `$` at the
/// end, so that the escaped name is not the name of another member.
fn is_reserved_property(name: &str) -> bool {
    let Some(rest) = name.strip_prefix('$') else {
        return false;
    };
    let rest = rest.trim_end_matches('$');
    if rest == "ti" {
        return true;
    }
    rest.rsplit_once('$').is_some_and(|(storage, tag)| {
        !storage.is_empty()
            && tag
                .bytes()
                .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase())
    })
}

/// What the emission of a body asks about its whole unit.
pub(crate) struct UnitFacts {
    /// The `switch` statements with case labels and an unlabeled `continue`.
    pub continued_switches: Vec<dartforge_diagnostics::Span>,
    /// What [`Self::may_change`] looks at.
    writes: std::sync::OnceLock<Writes>,
    torn_functions: std::sync::OnceLock<HashSet<SymbolId>>,
}

/// The writes of variables in a unit, apart from their declarations.
struct Writes {
    /// Where each name is written, in the order of the text.
    places: HashMap<SymbolId, Vec<usize>>,
    /// How many of them each frame has, without those of the frames inside it.
    direct: HashMap<(SymbolId, usize), usize>,
    /// The value of each write that is `name = value`, by its place.
    values: HashMap<usize, ExprId>,
    /// By start, the outer one first.
    frames: Vec<Frame>,
}

/// A part of the text of a unit that runs on its own.
struct Frame {
    span: dartforge_diagnostics::Span,
    kind: FrameKind,
    /// The innermost one around it.
    parent: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum FrameKind {
    /// A declaration or a member of a class: no local variable is seen out of
    /// the innermost one.
    Owner,
    Function,
    /// The value of a `late` variable, which the first read computes.
    Late,
}

impl Writes {
    fn new(ast: &Ast) -> Self {
        let owners = (ast.decls.iter().map(|d| d.span)).chain(ast.members.iter().map(|m| m.span));
        let functions = ast.functions.iter().map(|f| f.span);
        let late = ast.stmts.iter().filter_map(|s| match &s.kind {
            StmtKind::Variables(list) if list.late => Some(&list.variables),
            _ => None,
        });
        let late = late.flatten().filter_map(|v| v.initializer);
        let mut spans: Vec<_> = (owners.map(|s| (s, FrameKind::Owner)))
            .chain(functions.map(|s| (s, FrameKind::Function)))
            .chain(late.map(|e| (ast.expr(e).span, FrameKind::Late)))
            .collect();
        spans.sort_unstable_by_key(|(s, kind)| (s.start, std::cmp::Reverse(s.end), *kind));
        let mut frames: Vec<Frame> = Vec::with_capacity(spans.len());
        for (span, kind) in spans {
            let mut parent = frames.len().checked_sub(1);
            while let Some(i) = parent.filter(|&i| frames[i].span.end < span.end) {
                parent = frames[i].parent;
            }
            frames.push(Frame { span, kind, parent });
        }
        let mut writes = Writes {
            places: HashMap::default(),
            direct: HashMap::default(),
            values: HashMap::default(),
            frames,
        };
        for e in ast.exprs.iter() {
            if let ExprKind::Assign {
                op: ast::AssignOp::Assign,
                target,
                value,
            } = &e.kind
            {
                let mut target = *target;
                while let ExprKind::Parenthesized(inner) = &ast.expr(target).kind {
                    target = *inner;
                }
                if matches!(ast.expr(target).kind, ExprKind::Identifier(_)) {
                    (writes.values).insert(ast.expr(target).span.start, *value);
                }
            }
        }
        let unit = dartforge_diagnostics::Span {
            start: 0,
            end: usize::MAX,
        };
        each_name_written_in(ast, unit, false, &mut |name, at| {
            writes.places.entry(name).or_default().push(at);
            if let Some(frame) = writes.frame_at(at, |_| true) {
                *writes.direct.entry((name, frame)).or_default() += 1;
            }
        });
        for places in writes.places.values_mut() {
            places.sort_unstable();
        }
        writes
    }

    /// The innermost frame around `at` of a kind that `wanted` accepts.
    fn frame_at(&self, at: usize, wanted: impl Fn(FrameKind) -> bool) -> Option<usize> {
        let before = self.frames.partition_point(|f| f.span.start <= at);
        let mut frame = before.checked_sub(1);
        while let Some(i) = frame {
            let f = &self.frames[i];
            if at < f.span.end && wanted(f.kind) {
                break;
            }
            frame = f.parent;
        }
        frame
    }
}

impl UnitFacts {
    pub(crate) fn new(ast: &Ast) -> Self {
        let inside = |s: dartforge_diagnostics::Span, out: dartforge_diagnostics::Span| {
            out.start <= s.start && s.end <= out.end
        };
        let labeled = ast.stmts.iter().filter(|s| {
            matches!(&s.kind, StmtKind::Switch { cases, .. }
                if cases.iter().any(|c| !c.labels.is_empty()))
        });
        let continued_switches = labeled
            .map(|s| s.span)
            .filter(|span| {
                ast.stmts
                    .iter()
                    .any(|s| matches!(s.kind, StmtKind::Continue(None)) && inside(s.span, *span))
            })
            .collect();
        UnitFacts {
            continued_switches,
            writes: std::sync::OnceLock::new(),
            torn_functions: std::sync::OnceLock::new(),
        }
    }

    /// Something in the unit writes a variable called `name` after its declaration.
    pub(crate) fn writes_name(&self, ast: &Ast, name: SymbolId) -> bool {
        let writes = self.writes.get_or_init(|| Writes::new(ast));
        writes.places.contains_key(&name)
    }

    /// The local variable called `name` that is read at the start of `later` may
    /// have another value at its end, and after a getter called there: an
    /// expression in `later` writes it, or a function or the value of a `late`
    /// variable, which the getter may run. `own`: it is a variable of the
    /// innermost function around, whose own statements do not run then; one of a
    /// function around that may be written by another call of this one. Another
    /// variable of the same name counts as this one.
    pub(crate) fn may_change(
        &self,
        ast: &Ast,
        name: SymbolId,
        later: std::ops::Range<usize>,
        own: bool,
    ) -> bool {
        let writes = self.writes.get_or_init(|| Writes::new(ast));
        let Some(places) = writes.places.get(&name) else {
            return false;
        };
        let count = |start: usize, end: usize| {
            places.partition_point(|&at| at < end) - places.partition_point(|&at| at < start)
        };
        if count(later.start, later.end) > 0 {
            return true;
        }
        let scope = writes.frame_at(later.start, |kind| match own {
            true => kind != FrameKind::Late,
            false => kind == FrameKind::Owner,
        });
        let Some(scope) = scope else {
            return true;
        };
        let direct = writes.direct.get(&(name, scope)).filter(|_| own);
        let span = writes.frames[scope].span;
        count(span.start, span.end) > direct.copied().unwrap_or(0)
    }

    /// The values that the variables called `name` of the declaration or member
    /// around `at` are given after their declarations. `None` where one of them is
    /// not written as `name = value`.
    pub(crate) fn values_given(&self, ast: &Ast, name: SymbolId, at: usize) -> Option<Vec<ExprId>> {
        let writes = self.writes.get_or_init(|| Writes::new(ast));
        let owner = writes.frame_at(at, |kind| kind == FrameKind::Owner)?;
        let span = writes.frames[owner].span;
        let places = writes.places.get(&name).map_or(&[][..], |p| p.as_slice());
        let first = places.partition_point(|&p| p < span.start);
        let end = places.partition_point(|&p| p < span.end);
        (places[first..end].iter())
            .map(|p| writes.values.get(p).copied())
            .collect()
    }

    /// The names of local functions that the unit, whose tree is `ast`, also
    /// reads as values ([`torn_functions_in`]).
    pub(crate) fn torn_functions(&self, ast: &Ast) -> &HashSet<SymbolId> {
        self.torn_functions.get_or_init(|| torn_functions_in(ast))
    }

    /// The loop `span` has one of those `switch` statements inside.
    fn continued_switch_in(&self, span: dartforge_diagnostics::Span) -> bool {
        self.continued_switches
            .iter()
            .any(|s| span.start <= s.start && s.end <= span.end)
    }
}

/// The names that some node inside `span` writes: assignments, `++` and `--`,
/// the variables of patterns and the target of a `for (x in …)`.
fn names_written_in(ast: &Ast, span: dartforge_diagnostics::Span) -> HashSet<SymbolId> {
    let mut out = HashSet::default();
    each_name_written_in(ast, span, true, &mut |name, _| {
        out.insert(name);
    });
    out
}

/// [`names_written_in`]: each name with the place of the write. Without
/// `declared`, the variables that a pattern declares do not count, only those
/// that a pattern assignment (`(a, b) = e`) writes.
fn each_name_written_in(
    ast: &Ast,
    span: dartforge_diagnostics::Span,
    declared: bool,
    out: &mut dyn FnMut(SymbolId, usize),
) {
    fn target(ast: &Ast, e: ExprId, out: &mut dyn FnMut(SymbolId, usize)) {
        match &ast.expr(e).kind {
            ExprKind::Identifier(n) => out(n.sym, ast.expr(e).span.start),
            // `(x) = v` before Dart 3.0.
            ExprKind::Parenthesized(x) => target(ast, *x, out),
            _ => {}
        }
    }
    fn element(ast: &Ast, e: &CollectionElement, out: &mut dyn FnMut(SymbolId, usize)) {
        match e {
            CollectionElement::If { then, else_, .. } => {
                element(ast, then, out);
                if let Some(e) = else_ {
                    element(ast, e, out);
                }
            }
            CollectionElement::For { body, .. } => element(ast, body, out),
            CollectionElement::ForIn {
                target: t, body, ..
            } => {
                if let ForInTarget::Expression(e) = t {
                    target(ast, *e, out);
                }
                element(ast, body, out);
            }
            _ => {}
        }
    }
    let inside = |s: dartforge_diagnostics::Span| span.start <= s.start && s.end <= span.end;
    let mut assignments: Vec<dartforge_diagnostics::Span> = Vec::new();
    for e in ast.exprs.iter().filter(|e| inside(e.span)) {
        match &e.kind {
            ExprKind::Assign { target: t, .. } => target(ast, *t, out),
            ExprKind::PatternAssign { pattern, .. } => assignments.push(ast.pattern(*pattern).span),
            ExprKind::Unary {
                op:
                    UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec,
                operand,
            } => target(ast, *operand, out),
            ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } => {
                for e in elements.iter() {
                    element(ast, e, out);
                }
            }
            _ => {}
        }
    }
    for s in ast.stmts.iter().filter(|s| inside(s.span)) {
        if let StmtKind::ForIn {
            target: ForInTarget::Expression(e),
            ..
        } = &s.kind
        {
            target(ast, *e, out);
        }
    }
    // Only constants are in a pattern, so none of these is inside another.
    assignments.sort_unstable_by_key(|s| s.start);
    for p in ast.patterns.iter().filter(|p| inside(p.span)) {
        let assigned = || {
            let next = assignments.partition_point(|s| s.start <= p.span.start);
            next > 0 && p.span.end <= assignments[next - 1].end
        };
        if let PatternKind::Variable { name, .. } = &p.kind
            && (declared || assigned())
        {
            out(name.sym, p.span.start);
        }
    }
}

/// The names of the local functions of the unit that some identifier reads for
/// anything but to call it: `g(f)`, `f.call`, `f<int>`, `f == g`, `'$f'`. By
/// name, so that an identifier of something else may only add one.
fn torn_functions_in(ast: &Ast) -> HashSet<SymbolId> {
    let names: HashSet<SymbolId> = (ast.stmts.iter())
        .filter_map(|s| match &s.kind {
            StmtKind::Function(f) => ast.function(*f).name.as_ref().map(|n| n.sym),
            _ => None,
        })
        .collect();
    if names.is_empty() {
        return names;
    }
    let local = |e: ExprId| match &ast.expr(e).kind {
        ExprKind::Identifier(n) => names.get(&n.sym).copied(),
        _ => None,
    };
    let called: HashSet<ExprId> = (ast.exprs.iter())
        .filter_map(|e| match &e.kind {
            ExprKind::Call { target, .. } => local(*target).map(|_| *target),
            _ => None,
        })
        .collect();
    (0..ast.exprs.len() as u32)
        .map(ExprId)
        .filter(|e| !called.contains(e))
        .filter_map(local)
        .collect()
}

/// Property name of a top-level element (the same as in Dart).
pub fn top_level_name(name: &str) -> String {
    name.to_string()
}

/// Static member name (`as`, `name`, `prototype` get a `_`).
pub fn static_member_name(name: &str) -> String {
    match name {
        "as" | "name" | "prototype" => format!("{name}_"),
        _ if name.ends_with('_') => format!("{name}_"),
        _ => name.to_string(),
    }
}

pub fn paren_if_needed(s: &str) -> String {
    if s == "true"
        || s.chars()
            .all(|c| c.is_alphanumeric() || c == '$' || c == '_')
    {
        s.to_string()
    } else {
        format!("({s})")
    }
}

/// A test against a top type: `true`, after evaluating the operand when it
/// may have effects (`f() is Object?` still calls `f`).
fn always_true(value: &Js) -> Js {
    if crate::expr::is_simple(&value.code) {
        Js::prim("true")
    } else {
        Js::new(
            format!("({}, true)", value.at(P_ASSIGN)),
            crate::js::P_PRIMARY,
        )
    }
}

/// Whether `text` may read the JavaScript `arguments` of its function: the
/// word not followed by `$` or an identifier character (the emitter renames a
/// Dart `arguments` to `arguments$`).
fn mentions_js_arguments(text: &str) -> bool {
    text.match_indices("arguments").any(|(i, w)| {
        !text[i + w.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '$')
    })
}
