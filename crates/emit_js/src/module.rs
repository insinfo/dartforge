//! Module emission: one ES6 module per library, classes, top-level functions
//! and variables, rti rules and `main.mjs`.

use crate::Emitted;
use crate::body::{AsyncKind, FnEmitter, OwnParameters, js_member_name, static_member_name};
use crate::ctx::Ctx;
use crate::filter::Callable;
use crate::js::{self, Js, P_ASSIGN, Writer};
use crate::super_uses::SuperUses;
use crate::ty::Ty;
use dartforge_diagnostics::Diagnostic;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, ExtensionId, FunctionElementId, FunctionKind, FunctionRef,
    LibraryId, UnitId, VariableId, VariableRef,
};
use dartforge_frontend::ast::{self, DeclKind, FunctionBody, MemberKind};
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Per-module state: library uses, `dartx` symbols and private names.
pub struct ModState {
    pub lib: LibraryId,
    /// Libraries emitted in this module (a strongly connected component of imports).
    pub group: Vec<LibraryId>,
    pub sdk_used: RefCell<BTreeSet<String>>,
    pub user_imports: RefCell<BTreeSet<u32>>,
    pub dartx_used: RefCell<BTreeMap<String, String>>,
    pub private_syms: RefCell<BTreeMap<String, (u32, String)>>,
    pub noted_classes: RefCell<BTreeSet<u32>>,
    /// Libraries whose emitted constants call their canonical cache (`$C`).
    pub const_record_libraries: RefCell<BTreeSet<u32>>,
    /// Libraries whose emitted constant records call the canonicalization by
    /// value ([`RECORD_CONSTANT_HELPER`]).
    pub record_constant_libraries: RefCell<BTreeSet<u32>>,
    /// Libraries whose emitted text canonicalizes a constant tear-off
    /// ([`TEAR_OFF_HELPER`]).
    pub tear_off_libraries: RefCell<BTreeSet<u32>>,
    /// Libraries whose emitted text canonicalizes a constant instantiation
    /// ([`INSTANTIATION_HELPER`]).
    pub instantiation_libraries: RefCell<BTreeSet<u32>>,
    /// Production slots of closed constants (`const_slots`) and their uses in
    /// the text; those still used are declared in the prelude.
    pub const_slots: RefCell<BTreeMap<String, u32>>,
    /// Private descriptor guards required by emitted typed-array loop versions.
    pub typed_read_guard_libraries: RefCell<BTreeSet<u32>>,
    /// The uses of `super` of the class being emitted.
    pub super_uses: SuperUses,
}

impl ModState {
    pub fn new(lib: LibraryId) -> Self {
        ModState {
            lib,
            group: vec![lib],
            sdk_used: RefCell::new(BTreeSet::new()),
            user_imports: RefCell::new(BTreeSet::new()),
            dartx_used: RefCell::new(BTreeMap::new()),
            private_syms: RefCell::new(BTreeMap::new()),
            noted_classes: RefCell::new(BTreeSet::new()),
            const_record_libraries: RefCell::new(BTreeSet::new()),
            record_constant_libraries: RefCell::new(BTreeSet::new()),
            tear_off_libraries: RefCell::new(BTreeSet::new()),
            instantiation_libraries: RefCell::new(BTreeSet::new()),
            const_slots: RefCell::new(BTreeMap::new()),
            typed_read_guard_libraries: RefCell::new(BTreeSet::new()),
            super_uses: SuperUses::default(),
        }
    }
    pub fn use_sdk(&self, name: &str) {
        self.sdk_used.borrow_mut().insert(name.to_string());
    }
    pub fn lib_var(&self, ctx: &Ctx, lib: LibraryId) -> String {
        let info = &ctx.libs[lib.0 as usize];
        if info.is_sdk {
            self.use_sdk(&info.js_var);
        } else if !self.group.contains(&lib) {
            self.user_imports.borrow_mut().insert(lib.0);
        }
        info.js_var.clone()
    }
    pub fn dartx(&self, name: &str) -> String {
        let var = dartx_var(name);
        self.dartx_used
            .borrow_mut()
            .insert(var.clone(), name.to_string());
        var
    }
    pub fn private_sym(&self, ctx: &Ctx, lib: LibraryId, name: &str) -> String {
        // Production uses tagged properties (`_x$1c`) unless the runtime
        // needs a symbol for noSuchMethod (docs/JS-PRODUCAO-TAMANHO.md §3.4).
        if let Some(sdk) = &ctx.sdk
            && !ctx.libs[lib.0 as usize].is_sdk
            && sdk
                .private_invocation_keys
                .get(&lib)
                .is_none_or(|keys| !keys.contains(name))
        {
            return js::string_literal(&crate::production_private_name(name, lib));
        }
        self.native_private_sym(ctx, lib, name)
    }
    fn native_private_sym(&self, ctx: &Ctx, lib: LibraryId, name: &str) -> String {
        let _ = self.lib_var(ctx, lib);
        let ident = ctx.lib_ident(lib).to_string();
        let var = crate::private_variable(&ident, name, ctx.libs[lib.0 as usize].is_sdk);
        self.private_syms
            .borrow_mut()
            .insert(var.clone(), (lib.0, name.to_string()));
        var
    }
    /// A setter shares the getter's native key. Only the first component of
    /// a qualified name determines privacy on the VM.
    pub(crate) fn dart_symbol(&self, ctx: &Ctx, lib: Option<LibraryId>, name: &str) -> String {
        let text = js::string_literal(name);
        if let Some(lib) = lib.filter(|_| name.starts_with('_')) {
            self.use_sdk("_js_helper");
            let base = name.split_once('.').map_or(name, |(first, _)| first);
            let key = self.native_private_sym(ctx, lib, base.trim_end_matches('='));
            format!("dart.const(new _js_helper.PrivateSymbol.new({text}, {key}))")
        } else {
            self.use_sdk("_internal");
            format!("dart.const(new _internal.Symbol.new({text}))")
        }
    }
    pub(crate) fn note_const_record(&self, lib: LibraryId) {
        self.const_record_libraries.borrow_mut().insert(lib.0);
    }
    pub(crate) fn note_record_constant(&self, lib: LibraryId) {
        self.record_constant_libraries.borrow_mut().insert(lib.0);
    }
    pub(crate) fn note_tear_off(&self, lib: LibraryId) {
        self.tear_off_libraries.borrow_mut().insert(lib.0);
    }
    pub(crate) fn note_instantiation(&self, lib: LibraryId) {
        self.instantiation_libraries.borrow_mut().insert(lib.0);
    }
    pub(crate) fn note_const_slot(&self, slot: &str) {
        *self
            .const_slots
            .borrow_mut()
            .entry(slot.to_string())
            .or_insert(0) += 1;
    }
    /// One use of `slot` left the text (its constant is inside another
    /// cached one).
    pub(crate) fn drop_const_slot(&self, slot: &str) {
        let mut slots = self.const_slots.borrow_mut();
        if let Some(n) = slots.get_mut(slot) {
            *n -= 1;
            if *n == 0 {
                slots.remove(slot);
            }
        }
    }
    pub fn note_class(&self, c: ClassId) {
        self.noted_classes.borrow_mut().insert(c.0);
    }

    /// Empty state with the same module and group, to emit an isolated fragment
    /// (one class, the rest of a library) and keep it in the cache.
    pub fn derived(&self) -> ModState {
        let mut m = ModState::new(self.lib);
        m.group = self.group.clone();
        m
    }

    /// Merges what a fragment accumulated. All fields are insert-only sets, and
    /// the generated names derive only from the source name (`dartx_var`,
    /// `$P_<lib>_<name>`), so merging is commutative — that is what makes the
    /// per-fragment cache correct.
    pub fn merge(&self, other: &ModState) {
        self.sdk_used
            .borrow_mut()
            .extend(other.sdk_used.borrow().iter().cloned());
        self.user_imports
            .borrow_mut()
            .extend(other.user_imports.borrow().iter().copied());
        self.dartx_used.borrow_mut().extend(
            other
                .dartx_used
                .borrow()
                .iter()
                .map(|(k, v)| (k.clone(), v.clone())),
        );
        self.private_syms.borrow_mut().extend(
            other
                .private_syms
                .borrow()
                .iter()
                .map(|(k, v)| (k.clone(), v.clone())),
        );
        self.noted_classes
            .borrow_mut()
            .extend(other.noted_classes.borrow().iter().copied());
        self.const_record_libraries
            .borrow_mut()
            .extend(other.const_record_libraries.borrow().iter().copied());
        self.record_constant_libraries
            .borrow_mut()
            .extend(other.record_constant_libraries.borrow().iter().copied());
        self.tear_off_libraries
            .borrow_mut()
            .extend(other.tear_off_libraries.borrow().iter().copied());
        self.instantiation_libraries
            .borrow_mut()
            .extend(other.instantiation_libraries.borrow().iter().copied());
        merge_counts(&self.const_slots, &other.const_slots.borrow());
        self.typed_read_guard_libraries
            .borrow_mut()
            .extend(other.typed_read_guard_libraries.borrow().iter().copied());
    }
}

/// An already emitted module fragment: the text and what it accumulated in the
/// [`ModState`]. Kept across compilations by the session (`crates/dev`) so that an
/// edit re-emits only the classes of the changed library.
pub struct Fragment {
    pub text: String,
    pub sdk_used: BTreeSet<String>,
    pub user_imports: BTreeSet<u32>,
    pub dartx_used: BTreeMap<String, String>,
    pub private_syms: BTreeMap<String, (u32, String)>,
    pub noted_classes: BTreeSet<u32>,
    pub const_record_libraries: BTreeSet<u32>,
    pub record_constant_libraries: BTreeSet<u32>,
    pub tear_off_libraries: BTreeSet<u32>,
    pub instantiation_libraries: BTreeSet<u32>,
    pub const_slots: BTreeMap<String, u32>,
    pub typed_read_guard_libraries: BTreeSet<u32>,
}

impl Fragment {
    fn new(text: String, m: ModState) -> Fragment {
        Fragment {
            text,
            sdk_used: m.sdk_used.into_inner(),
            user_imports: m.user_imports.into_inner(),
            dartx_used: m.dartx_used.into_inner(),
            private_syms: m.private_syms.into_inner(),
            noted_classes: m.noted_classes.into_inner(),
            const_record_libraries: m.const_record_libraries.into_inner(),
            record_constant_libraries: m.record_constant_libraries.into_inner(),
            tear_off_libraries: m.tear_off_libraries.into_inner(),
            instantiation_libraries: m.instantiation_libraries.into_inner(),
            const_slots: m.const_slots.into_inner(),
            typed_read_guard_libraries: m.typed_read_guard_libraries.into_inner(),
        }
    }
    fn apply_to(&self, m: &ModState) {
        m.sdk_used
            .borrow_mut()
            .extend(self.sdk_used.iter().cloned());
        m.user_imports
            .borrow_mut()
            .extend(self.user_imports.iter().copied());
        m.dartx_used
            .borrow_mut()
            .extend(self.dartx_used.iter().map(|(k, v)| (k.clone(), v.clone())));
        m.private_syms.borrow_mut().extend(
            self.private_syms
                .iter()
                .map(|(k, v)| (k.clone(), v.clone())),
        );
        m.noted_classes
            .borrow_mut()
            .extend(self.noted_classes.iter().copied());
        m.const_record_libraries
            .borrow_mut()
            .extend(self.const_record_libraries.iter().copied());
        m.record_constant_libraries
            .borrow_mut()
            .extend(self.record_constant_libraries.iter().copied());
        m.tear_off_libraries
            .borrow_mut()
            .extend(self.tear_off_libraries.iter().copied());
        m.instantiation_libraries
            .borrow_mut()
            .extend(self.instantiation_libraries.iter().copied());
        merge_counts(&m.const_slots, &self.const_slots);
        m.typed_read_guard_libraries
            .borrow_mut()
            .extend(self.typed_read_guard_libraries.iter().copied());
    }
}

/// Adds the uses of `from` to `into` (a sum: commutative, like the other
/// merges).
fn merge_counts(into: &RefCell<BTreeMap<String, u32>>, from: &BTreeMap<String, u32>) {
    let mut into = into.borrow_mut();
    for (k, n) in from {
        *into.entry(k.clone()).or_insert(0) += n;
    }
}

/// Key of a fragment: a class or the rest of a library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FragmentKey {
    Class(u32),
    Rest(u32),
    /// The top level of `dart:_runtime`, in the SDK module.
    Runtime,
}

/// Cache of fragments across compilations, owned by the session: those of the
/// modules with more than one library, where an edit of one leaves the others as
/// they were. The only library of a module is emitted whole, or not at all.
#[derive(Default)]
pub struct FragmentCache {
    pub(crate) map: HashMap<FragmentKey, Fragment>,
    /// [`FragmentCache::of_one_emission`].
    one_emission: bool,
}

impl FragmentCache {
    /// The fragments that other threads emitted for a single emission: each
    /// one leaves the cache when its module takes it, and none is added.
    pub(crate) fn of_one_emission(map: HashMap<FragmentKey, Fragment>) -> FragmentCache {
        FragmentCache {
            map,
            one_emission: true,
        }
    }

    /// Discards the fragments of the given libraries (the ones that changed).
    ///
    /// The keys are ids of the program: the cache only holds for a program with
    /// the same libraries and classes, in the same order. The caller clears it
    /// otherwise.
    pub fn invalidate(&mut self, program: &dartforge_elements::model::Program, libs: &[LibraryId]) {
        let target: HashSet<u32> = libs.iter().map(|l| l.0).collect();
        self.map.retain(|k, _| match k {
            FragmentKey::Rest(l) => !target.contains(l),
            FragmentKey::Class(c) => !target.contains(&program.classes[*c as usize].library.0),
            FragmentKey::Runtime => true,
        });
    }
    pub fn clear(&mut self) {
        self.map.clear();
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

pub(crate) fn js_safe(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '$'
            }
        })
        .collect()
}

/// Name of the variable that holds a `dartx` symbol.
pub fn dartx_var(name: &str) -> String {
    let op = match name {
        "+" => "plus",
        "-" => "minus",
        "*" => "times",
        "/" => "divide",
        "~/" => "floorDivide",
        "%" => "modulo",
        "<<" => "leftShift",
        ">>" => "rightShift",
        ">>>" => "tripleShift",
        "&" => "bitAnd",
        "|" => "bitOr",
        "^" => "bitXor",
        "~" => "bitNot",
        "<" => "lessThan",
        ">" => "greaterThan",
        "<=" => "lessOrEquals",
        ">=" => "greaterOrEquals",
        _ => return format!("${name}"),
    };
    format!("${op}")
}

/// Emits all modules of the program.
pub fn emit(ctx: &Ctx) -> Result<Emitted, Vec<Diagnostic>> {
    emit_filtered(ctx, None)
}

/// Like [`emit`], emitting the text only of the modules that contain one of the
/// libraries in `only` (resident session: the rest stays valid from the previous
/// compilation). `None` emits everything.
///
/// The skipped modules do not go into `Emitted::modules`; the caller merges them
/// with what it already had.
pub fn emit_filtered(ctx: &Ctx, only: Option<&HashSet<u32>>) -> Result<Emitted, Vec<Diagnostic>> {
    emit_with_cache(ctx, only, None)
}

/// The libraries of one module.
struct Group {
    /// The first of them in the program's order.
    representative: LibraryId,
    libraries: Vec<LibraryId>,
}

/// The modules of the program, in the order of their first library.
fn groups(ctx: &Ctx) -> Vec<Group> {
    let mut done: HashSet<u32> = HashSet::default();
    let mut out = Vec::new();
    for (i, lib) in ctx.program.libraries.iter().enumerate() {
        let lid = LibraryId(i as u32);
        if ctx.libs[i].is_sdk || lib.units.is_empty() || done.contains(&lid.0) {
            continue;
        }
        let libraries: Vec<LibraryId> =
            ctx.groups.get(&lid.0).cloned().unwrap_or_else(|| vec![lid]);
        done.extend(libraries.iter().map(|g| g.0));
        out.push(Group {
            representative: lid,
            libraries,
        });
    }
    out
}

fn group_is_emitted(group: &[LibraryId], only: Option<&HashSet<u32>>) -> bool {
    only.is_none_or(|s| group.iter().any(|g| s.contains(&g.0)))
}

/// Emits, on up to `jobs` threads, the fragments of the modules that
/// [`emit_with_cache`] (with the same `only`) and
/// [`crate::own_sdk::emit_sdk_module`] put together. `with_filter` gives each
/// thread a filter that answers like the one of `ctx`.
///
/// The text of a fragment depends only on the program and the filter, and the
/// modules take the fragments by key: the result is the one of a single thread.
/// The language errors go to [`Ctx::errors`] in the order of the fragments.
pub(crate) fn emit_fragments(
    ctx: &Ctx,
    only: Option<&HashSet<u32>>,
    jobs: usize,
    with_filter: &crate::FilterSource<'_>,
) -> FragmentCache {
    let mut owners: Vec<Vec<LibraryId>> = Vec::new();
    let mut items: Vec<(usize, FragmentKey)> = Vec::new();
    for group in groups(ctx) {
        let group = group.libraries;
        if !group_is_emitted(&group, only) {
            continue;
        }
        let owner = owners.len();
        let classes = group_classes(ctx, &group);
        items.extend(classes.iter().map(|c| (owner, FragmentKey::Class(c.0))));
        items.extend(group.iter().map(|g| (owner, FragmentKey::Rest(g.0))));
        owners.push(group);
    }
    let (sdk, keys) = crate::own_sdk::sdk_fragments(ctx);
    items.extend(keys.into_iter().map(|k| (owners.len(), k)));
    owners.push(sdk);
    // Neighbours stay together, as they share most of the memos, but no
    // thread ends up alone with a long tail.
    let batch = (items.len() / (jobs * 24)).clamp(1, 32);
    let seed = ctx.seed();
    let fragments = dartforge_elements::parallel::run(jobs, items.len(), batch, |queue, out| {
        with_filter(&mut |filter| {
            let ctx = seed.context(filter);
            while let Some(range) = queue.take() {
                for i in range {
                    let (owner, key) = items[i];
                    let mut m = ModState::new(owners[owner][0]);
                    m.group = owners[owner].clone();
                    let fragment = emit_fragment(&ctx, m, key);
                    out.push((i, (fragment, std::mem::take(&mut *ctx.errors.borrow_mut()))));
                }
            }
        });
    });
    let mut errors = ctx.errors.borrow_mut();
    let map = (items.iter().zip(fragments))
        .map(|((_, key), (fragment, found))| {
            errors.extend(found);
            (*key, fragment)
        })
        .collect();
    FragmentCache::of_one_emission(map)
}

/// Emits one fragment; `m` is the empty state of its module.
fn emit_fragment(ctx: &Ctx, m: ModState, key: FragmentKey) -> Fragment {
    let mut w = Writer::default();
    match key {
        FragmentKey::Class(c) => {
            m.note_class(ClassId(c));
            emit_class(ctx, &m, ClassId(c), &mut w);
        }
        FragmentKey::Rest(l) => emit_library_rest(ctx, &m, LibraryId(l), &mut w),
        FragmentKey::Runtime => crate::own_sdk::emit_runtime(ctx, &m, &mut w),
    }
    debug_assert!(
        !crate::super_uses::has_marks(&w.out),
        "`super` outside its class"
    );
    Fragment::new(w.out, m)
}

/// Appends a fragment to the module of `m`: the one of `cache`, or a new one,
/// kept there for the next compilation. Whether it was reused.
pub(crate) fn push_fragment(
    ctx: &Ctx,
    m: &ModState,
    key: FragmentKey,
    cache: Option<&RefCell<FragmentCache>>,
    body: &mut Writer,
) -> bool {
    if let Some(cache) = cache {
        let mut cache = cache.borrow_mut();
        if cache.one_emission {
            if let Some(f) = cache.map.remove(&key) {
                f.apply_to(m);
                body.push_raw(&f.text);
                return true;
            }
        } else if let Some(f) = cache.map.get(&key) {
            f.apply_to(m);
            body.push_raw(&f.text);
            return true;
        }
    }
    let fragment = emit_fragment(ctx, m.derived(), key);
    fragment.apply_to(m);
    body.push_raw(&fragment.text);
    if let Some(cache) = cache
        && !cache.borrow().one_emission
    {
        cache.borrow_mut().map.insert(key, fragment);
    }
    false
}

/// Like [`emit_filtered`], reusing the already emitted fragments.
pub fn emit_with_cache(
    ctx: &Ctx,
    only: Option<&HashSet<u32>>,
    cache: Option<&RefCell<FragmentCache>>,
) -> Result<Emitted, Vec<Diagnostic>> {
    // Pruned text never goes into the fragment cache of `dartforge serve`.
    debug_assert!(
        ctx.filter.is_none() || cache.is_none_or(|c| c.borrow().one_emission),
        "production filter with a fragment cache"
    );
    let mut modules = Vec::new();
    let mut entry_ident = String::from("main");
    let mut entry_path = String::from("main.js");
    let mut main_async = false;
    let mut main_args = String::new();
    // The library of the `main` the entry library exports: its own, or one it
    // re-exports (`export 'other.dart';`), as the VM finds it.
    let main_library = entry_main_library(ctx.program, ctx.interner).or(ctx.program.entry);
    for group in groups(ctx) {
        let info = &ctx.libs[group.representative.0 as usize];
        let group = group.libraries;
        if group_is_emitted(&group, only) {
            let text = emit_group(ctx, &group, cache);
            modules.push((info.module_path.clone(), text));
        }
        for &g in &group {
            if Some(g) == main_library {
                entry_ident = ctx.libs[g.0 as usize].ident.clone();
                entry_path = info.module_path.clone();
                main_async = lib_main_is_async(ctx, g);
                main_args = main_arguments(ctx, g);
            }
        }
    }
    let _ = main_async;
    if let Some(c) = &ctx.type_check {
        c.borrow().report();
    }
    let errors = std::mem::take(&mut *ctx.errors.borrow_mut());
    if !errors.is_empty() {
        return Err(errors);
    }
    // DDC's `dart_sdk.js` is the browser one: `self` is the global (Node only has `globalThis`).
    modules.push((
        "preambulo.js".to_string(),
        "if (typeof self === 'undefined') globalThis.self = globalThis;\n".to_string(),
    ));
    let sdk_imports = if main_args.is_empty() {
        "dart"
    } else {
        "_interceptors, dart, dart_rti"
    };
    let entry = format!(
        "import './preambulo.js';\nimport {{ {sdk_imports} }} from './dart_sdk.js';\nimport {{ {entry_ident} as m }} from './{entry_path}';\nm.main({main_args});\n"
    );
    Ok(Emitted {
        modules,
        entry,
        paths: ctx.module_paths.clone(),
    })
}

/// The library declaring the top-level `main` that the entry library exports.
pub fn entry_main_library(
    program: &dartforge_elements::model::Program,
    interner: &dartforge_intern::Interner,
) -> Option<LibraryId> {
    let name = interner.lookup("main")?;
    let binding = program.library(program.entry?).exported.get(&name)?;
    match binding.getter? {
        Element::Function(f) => {
            let f = &program.functions[f.0 as usize];
            (f.class.is_none() && f.extension.is_none() && f.kind == FunctionKind::Function)
                .then_some(f.library)
        }
        _ => None,
    }
}

fn lib_main_is_async(ctx: &Ctx, lib: LibraryId) -> bool {
    let Some(sym) = ctx.sym("main") else {
        return false;
    };
    let Some(b) = ctx.program.library(lib).declared.get(&sym) else {
        return false;
    };
    let Some(Element::Function(fid)) = b.getter else {
        return false;
    };
    let f = ctx.program.function(fid);
    if let FunctionRef::Function { unit, function } = f.node {
        let af = ctx.program.unit(unit).ast.function(function);
        return af.modifier == ast::AsyncModifier::Async;
    }
    false
}

/// The arguments the entry passes to `main`, as the VM and `dart2js` do:
/// an empty growable `List<String>` for the first positional parameter
/// (`dart2js` passes no process arguments, not even under Node) and `null`
/// for a second one. Empty when `main` declares no positional parameter.
fn main_arguments(ctx: &Ctx, lib: LibraryId) -> String {
    let Some(sym) = ctx.sym("main") else {
        return String::new();
    };
    let Some(Element::Function(fid)) = ctx
        .program
        .library(lib)
        .declared
        .get(&sym)
        .and_then(|b| b.getter)
    else {
        return String::new();
    };
    let FunctionRef::Function { unit, function } = ctx.program.function(fid).node else {
        return String::new();
    };
    let af = ctx.program.unit(unit).ast.function(function);
    let positional = af
        .parameters
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .filter(|p| p.kind != ast::ParameterKind::Named)
        .count();
    let (Some(array), Some(string)) = (ctx.js_array, ctx.string_) else {
        return String::new();
    };
    if positional == 0 {
        return String::new();
    }
    let m = ModState::new(lib);
    let e = FnEmitter::new(ctx, &m, unit, None, true);
    let rti = e.rti(&Ty::iface_args(array, vec![Ty::iface(string)]));
    let list = format!("_interceptors.JSArray.of({rti}, [])");
    if positional == 1 {
        list
    } else {
        format!("{list}, null")
    }
}

/// Orders classes: superclasses and mixins before subclasses.
pub(crate) fn order_classes(ctx: &Ctx, classes: &[ClassId]) -> Vec<ClassId> {
    let set: HashSet<ClassId> = classes.iter().copied().collect();
    let mut out = Vec::new();
    let mut done: HashSet<ClassId> = HashSet::default();
    fn visit(
        ctx: &Ctx,
        c: ClassId,
        set: &HashSet<ClassId>,
        done: &mut HashSet<ClassId>,
        out: &mut Vec<ClassId>,
    ) {
        if done.contains(&c) {
            return;
        }
        done.insert(c);
        let class = ctx.program.class(c);
        // An enum extends `_Enum`, which the model leaves out: `dart:core` has
        // had an enum declared before it since 3.14.
        let superclass = match class.kind {
            ClassKind::Enum => ctx.underscore_enum,
            _ => class.supertype_class,
        };
        if let Some(s) = superclass {
            if set.contains(&s) {
                visit(ctx, s, set, done, out);
            }
        }
        for &m in &ctx.mixins_of(c) {
            if set.contains(&m) {
                visit(ctx, m, set, done, out);
            }
        }
        out.push(c);
    }
    for &c in classes {
        visit(ctx, c, &set, &mut done, &mut out);
    }
    out
}

/// The classes of a module's libraries, in declaration order.
fn group_classes(ctx: &Ctx, group: &[LibraryId]) -> Vec<ClassId> {
    let index = ctx.program.index();
    let mut classes: Vec<ClassId> = (group.iter())
        .flat_map(|l| index.library_classes[l.0 as usize].iter().copied())
        .filter(|&c| {
            ctx.program.class(c).decl.is_some() && ctx.class_level(c) != crate::filter::Level::Dead
        })
        .collect();
    classes.sort_unstable_by_key(|c| c.0);
    classes
}

fn emit_group(ctx: &Ctx, group: &[LibraryId], cache: Option<&RefCell<FragmentCache>>) -> String {
    let cache = cache.filter(|c| group.len() > 1 || c.borrow().one_emission);
    let lib = group[0];
    let mut m = ModState::new(lib);
    m.group = group.to_vec();
    let info = &ctx.libs[lib.0 as usize];
    let mut body = Writer::default();

    // Classes of all libraries in the group, ordered by hierarchy.
    let classes = group_classes(ctx, group);
    // `DARTFORGE_MODULE_TIMES=1` prints the cost per module (ordering, classes, rest,
    // rules) and how many fragments came from the cache — that is how we found
    // that an edit re-emitted 1,343 classes of a module with 345 libraries.
    let cron = dartforge_elements::env_switch!("DARTFORGE_MODULE_TIMES").is_some();
    let t0 = std::time::Instant::now();
    let ordered = order_classes(ctx, &classes);
    let t_ord = t0.elapsed();
    let t1 = std::time::Instant::now();
    let n_classes = ordered.len();
    let mut reused = 0usize;
    // Each class is emitted in isolation and kept: the module state is pure
    // accumulation and the generated names do not depend on the order, so
    // reusing the text of an untouched class yields the same module.
    // The SDK always stays in the initial file.
    let markers = unit_markers(ctx) && !info.is_sdk;
    for c in ordered {
        m.note_class(c);
        if markers {
            body.push_raw(&format!("//@dartforge:c{}\n", c.0));
        }
        reused += usize::from(push_fragment(
            ctx,
            &m,
            FragmentKey::Class(c.0),
            cache,
            &mut body,
        ));
    }
    let t_cls = t1.elapsed();
    let t2 = std::time::Instant::now();
    for &glib in group {
        if markers {
            body.push_raw("//@dartforge:r\n");
        }
        reused += usize::from(push_fragment(
            ctx,
            &m,
            FragmentKey::Rest(glib.0),
            cache,
            &mut body,
        ));
    }
    if markers {
        body.push_raw("//@dartforge:r\n");
    }
    let t_rest = t2.elapsed();

    // rti rules of the module's classes (and of the referenced ones).
    let t3 = std::time::Instant::now();
    let rules = emit_rules(ctx, &m);
    let t_rules = t3.elapsed();
    if cron {
        eprintln!(
            "[crono] {} libs={} classes={} reused={reused} order={:.1}ms classes={:.1}ms rest={:.1}ms rules={:.1}ms",
            info.module_path,
            group.len(),
            n_classes,
            t_ord.as_secs_f64() * 1e3,
            t_cls.as_secs_f64() * 1e3,
            t_rest.as_secs_f64() * 1e3,
            t_rules.as_secs_f64() * 1e3
        );
    }

    // Prelude.
    let mut out = String::new();
    let mut exports: Vec<String> = Vec::new();
    for &glib in group {
        let gi = &ctx.libs[glib.0 as usize];
        out.push_str(&format!(
            "var {} = Object.create(dart.library);\n",
            gi.js_var
        ));
        exports.push(format!("{} as {}", gi.js_var, gi.ident));
    }
    out.push_str(&format!("export {{ {} }};\n", exports.join(", ")));
    let up = "../".repeat(info.module_path.matches('/').count());
    let mut sdk: BTreeSet<String> = m.sdk_used.borrow().clone();
    for s in ["dart", "dart_rti", "core", "dartx"] {
        sdk.insert(s.to_string());
    }
    sdk.insert("async".to_string());
    let sdk_list: Vec<String> = sdk.iter().cloned().collect();
    out.push_str(&format!(
        "import {{ {} }} from './{up}dart_sdk.js';\n",
        sdk_list.join(", ")
    ));
    for &ul in m.user_imports.borrow().iter() {
        let uinfo = &ctx.libs[ul as usize];
        out.push_str(&format!(
            "import {{ {} as {} }} from './{up}{}';\n",
            uinfo.ident, uinfo.js_var, uinfo.module_path
        ));
    }
    for (var, name) in m.dartx_used.borrow().iter() {
        if js::is_js_ident(name) {
            out.push_str(&format!("var {var} = dartx.{name};\n"));
        } else {
            out.push_str(&format!(
                "var {var} = dartx[{}];\n",
                js::string_literal(name)
            ));
        }
    }
    out.push_str("var _is = dart.privateName(dart_rti, \"_is\");\nvar _as = dart.privateName(dart_rti, \"_as\");\nvar _eval = dart.privateName(dart_rti, \"_eval\");\nvar _bind = dart.privateName(dart_rti, \"_bind\");\n");
    out.push_str("var _current = dart.privateName(async, \"_current\");\nvar _datum = dart.privateName(async, \"_datum\");\nvar _yieldStar = dart.privateName(async, \"_yieldStar\");\n");
    for (var, (l, name)) in m.private_syms.borrow().iter() {
        let lv = &ctx.libs[*l as usize].js_var;
        out.push_str(&format!(
            "var {var} = dart.privateName({lv}, {});\n",
            js::string_literal(name)
        ));
    }
    out.push_str("dart._checkModuleNullSafetyMode(true);\n");
    emit_const_caches(ctx, &m, group, &mut out);
    crate::typed_read_guards::emit(&m, &mut out);
    out.push_str(&body.out);
    out.push_str(&rules);
    let tracked: Vec<String> = group
        .iter()
        .map(|&g| {
            format!(
                "  {}: {}",
                js::string_literal(&ctx.program.library(g).uri),
                ctx.libs[g.0 as usize].js_var
            )
        })
        .collect();
    out.push_str(&format!(
        "dart.trackLibraries({}, {{\n{}\n}}, {{\n}}, null);\n",
        js::string_literal(&info.ident),
        tracked.join(",\n")
    ));
    out
}

/// Keep the development prelude stable; production caches only serve the
/// emitted constants that call them. In particular, an unused cache must not
/// allocate a Map in every imported library. The canonicalization of constant
/// records ([`RECORD_CONSTANT_HELPER`]) is declared, in both profiles, only
/// when a constant record of the module calls it. Uses accumulated by cached
/// fragments are included. The production constant slots
/// ([`crate::const_slots`]) are declared here too.
pub(crate) fn emit_const_caches(
    ctx: &Ctx,
    m: &ModState,
    libraries: &[LibraryId],
    out: &mut String,
) {
    let prune = ctx.production()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_CONST_CACHES")
            .is_none_or(|v| v != "0");
    let slots = m.const_slots.borrow();
    if !slots.is_empty() {
        let names: Vec<&str> = slots.keys().map(String::as_str).collect();
        out.push_str(&format!("var {};\n", names.join(", ")));
    }
    // Of any library: a default value that a constructor inherits is written in
    // the module of the subclass with the names of the library that declares it
    // (`super_parameters.rs`).
    if !m.record_constant_libraries.borrow().is_empty() {
        out.push_str(&format!(
            "var {RECORD_CONSTANT_NAME} = {RECORD_CONSTANT_HELPER};\n"
        ));
    }
    if !m.tear_off_libraries.borrow().is_empty() {
        out.push_str(&format!("var {TEAR_OFF_NAME} = {TEAR_OFF_HELPER};\n"));
    }
    if !m.instantiation_libraries.borrow().is_empty() {
        out.push_str(&format!(
            "var {INSTANTIATION_NAME} = {INSTANTIATION_HELPER};\n"
        ));
    }
    let used = m.const_record_libraries.borrow();
    for &lib in libraries {
        let lvar = &ctx.libs[lib.0 as usize].js_var;
        if prune && !used.contains(&lib.0) {
            continue;
        }
        out.push_str(&format!("{lvar}.$constCache = new Map();\n{lvar}.$C = function(k, f) {{ let v = {lvar}.$constCache.get(k); if (v === void 0) {{ v = f(); {lvar}.$constCache.set(k, v); }} return v; }};\n"));
    }
}

/// The canonical constant record equal to `r`, a record just built by
/// `dart.recordLiteral` from canonical field values (`docs/PENDENCIAS.md`,
/// JS43). Like `dart.const` and `dart.constList`, it canonicalizes by value
/// at run time: the shape (one object per shape for the whole program, which
/// `dart.recordLiteral` already looks up) keeps a tree of `Map`s, one level
/// per field, whose leaf holds the first record built with those values.
/// Equal constants written in different ways (`C.k(1)` and `C(10)`, `1 + 1`
/// and `2`, named fields in another order), in other libraries or in a
/// deferred part are then the same object, as in the VM. `Map` compares keys
/// with `SameValueZero`, which separates no `-0.0` from `0.0` (the VM and
/// `dart2js` keep both constants): a `-0.0` field gets the shape itself as
/// its key, an object that is never the value of a field. Every path of one
/// shape has the same length, so the shape key of the leaf, which holds the
/// record, never meets that of a field. `NaN` is one key, as `identical`
/// says of the constant in the VM; an `int` and the `double` of the same
/// value are one JavaScript number, so they are one constant, as in
/// `dart2js`.
///
/// It is a variable of the module ([`RECORD_CONSTANT_NAME`]), not a property
/// of the library: a top-level member named like the property would replace
/// it.
pub(crate) const RECORD_CONSTANT_HELPER: &str = "function(r) { let t = r[dart.shapeProperty], v = r[dart.valuesProperty], m = t.$constRecords || (t.$constRecords = new Map()); for (let i = 0; i < v.length; i++) { let k = v[i] === 0 && 1 / v[i] < 0 ? t : v[i], n = m.get(k); if (n === void 0) m.set(k, n = new Map()); m = n; } let c = m.get(t); if (c === void 0) m.set(t, c = r); return c; }";

/// The module variable that holds [`RECORD_CONSTANT_HELPER`]. `t$` is a prefix
/// reserved by the emitter: a Dart local starting with it is renamed
/// ([`crate::js::ident`]), so no local hides it, and it is not a property of a
/// library, so no top-level member replaces it.
pub(crate) const RECORD_CONSTANT_NAME: &str = "t$constRecord";

/// The tear-off of a constructor that has no function of its own to be: the
/// one of a generic class, of a named mixin application or of a type alias that
/// is not a proper rename. An external function of JavaScript that is torn off
/// is here too (JS215). `f` makes the closure on the first read of the key
/// `k`, which names the class or alias, its library and the constructor
/// (`FnEmitter::constant_tear_off`). The table is one for the whole program, on
/// `dart`: with one per library, the same constant written in two libraries was
/// two objects, and a constant that held it, a key of a constant map and a
/// `case` differed too (`docs/PENDENCIAS.md`, JS111). The key says which alias
/// was written: two aliases of the same shape are two constants (JS112), and
/// their closures have the same text.
pub(crate) const TEAR_OFF_HELPER: &str = "function(k, f) { let m = dart.$constTearOffs || (dart.$constTearOffs = new Map()), v = m.get(k); if (v === void 0) m.set(k, v = f()); return v; }";

/// The module variable that holds [`TEAR_OFF_HELPER`].
pub const TEAR_OFF_NAME: &str = "t$constTearOff";

/// The canonical constant equal to `r`, the instantiation of a constant generic
/// function just built by `dart.gbind` (`docs/PENDENCIAS.md`, JS111 and JS113):
/// the generic function keeps the first instantiation for each list of type
/// arguments. That list is canonical (`dart.constList` of `rti` objects, which
/// the universe makes unique), and so is the function: a static one is its own
/// property, and [`TEAR_OFF_HELPER`] gives the others. Wherever the constant is
/// written, and through whatever constant variable the function is read, the
/// result is then one object, as in the VM and in `dart2js`.
pub(crate) const INSTANTIATION_HELPER: &str = "function(r) { let f = r._originalFn, m = f.$constInstances || (f.$constInstances = new Map()), v = m.get(r._typeArgs); if (v === void 0) m.set(r._typeArgs, v = r); return v; }";

/// The module variable that holds [`INSTANTIATION_HELPER`].
pub const INSTANTIATION_NAME: &str = "t$constInstance";

/// Defines `halves`, accessors, on the library object.
fn push_properties(body: &mut Writer, lvar: &str, halves: &[&str]) {
    crate::emit_line!(body, "dart.copyProperties({lvar}, {{");
    let texts: Vec<String> = halves.iter().map(|t| indent(t)).collect();
    body.push_raw(&texts.join(",\n"));
    body.push_raw("\n});\n");
}

/// The getter and the setter of one name, each a marker node and its text, when
/// the program has deferred imports: the two may go to different units, and a
/// definition of one half takes the other half away. A part therefore defines
/// both. The initial file defines only the half that it uses when the other goes
/// to a part (`o`); the pair comes last, for a text that nobody groups.
pub(crate) fn push_accessor_pair(
    body: &mut Writer,
    lvar: &str,
    one: (&str, &str),
    other: (&str, &str),
) {
    for (a, b) in [(one, other), (other, one)] {
        body.push_raw(&format!("//@dartforge:o{},{}\n", a.0, b.0));
        push_properties(body, lvar, &[a.1]);
    }
    body.push_raw(&format!("//@dartforge:b{},{}\n", one.0, other.0));
    push_properties(body, lvar, &[one.1, other.1]);
}

/// The filter asks for the markers of the units of the file in parts
/// ([`crate::filter::Liveness::unit_markers`]).
pub(crate) fn unit_markers(ctx: &Ctx) -> bool {
    ctx.filter.is_some_and(|f| f.unit_markers())
}

/// The start and the end of the comment before a [`marked_class`]. A string
/// literal never has the control character (`js::string_literal`).
pub const CLASS_MARK: (&str, &str) = ("/*\u{1}c", "*/");
/// The comment after a [`marked_class`].
pub const CLASS_MARK_END: &str = "/*\u{1}*/";

/// `reference`, the class `c` at the right of an `instanceof`, between two
/// comments: the unit of the class may not be loaded there, which only the
/// grouping by unit knows (`own_sdk::regroup`, `emit_js_production`).
pub(crate) fn marked_class(c: ClassId, reference: &str) -> String {
    let (start, end) = CLASS_MARK;
    format!("{start}{}{end}{reference}{CLASS_MARK_END}", c.0)
}

/// Top-level functions and variables and extension statics of a library.
pub(crate) fn emit_library_rest(ctx: &Ctx, m: &ModState, lib: LibraryId, body: &mut Writer) {
    emit_library_rest_parts(ctx, m, lib, body, true, true);
}

/// [`emit_library_rest`] in two parts: `with_functions` (top-level functions and
/// accessors — definitions only, nothing runs on load) and `with_rest` (variables
/// and extension statics). The SDK module emits the functions of all libraries
/// before the classes, because the definition of a class runs code
/// (`registerExtension`…) that may call them.
pub(crate) fn emit_library_rest_parts(
    ctx: &Ctx,
    m: &ModState,
    lib: LibraryId,
    body: &mut Writer,
    with_functions: bool,
    with_rest: bool,
) {
    let lvar = ctx.libs[lib.0 as usize].js_var.clone();
    let mut functions: Vec<FunctionElementId> = Vec::new();
    let mut variables: Vec<VariableId> = Vec::new();
    let index = ctx.program.index();
    for &id in &index.library_functions[lib.0 as usize] {
        let f = ctx.program.function(id);
        if f.class.is_none()
            && f.kind != FunctionKind::ImplicitAccessor
            && ctx.fn_state(id) != crate::filter::State::Dead
            && !defined_with_variable(ctx, id)
        {
            functions.push(id);
        }
    }
    let mut ext_variables: Vec<VariableId> = Vec::new();
    for &id in &index.library_variables[lib.0 as usize] {
        let v = ctx.program.variable(id);
        if v.class.is_none() && ctx.var_state(id) != crate::filter::State::Dead {
            if v.extension.is_none() {
                variables.push(id);
            } else if v.static_ || !ctx.is_js_var(id) {
                ext_variables.push(id);
            }
        }
    }
    // Top-level and extension functions; top-level accessors grouped by name.
    let mut accessors: Vec<(String, String)> = Vec::new();
    // The SDK always stays in the initial file.
    let markers = unit_markers(ctx) && !ctx.libs[lib.0 as usize].is_sdk;
    if with_functions && markers {
        let functions_live: HashSet<FunctionElementId> = functions.iter().copied().collect();
        // One statement per element, after its marker: the accessors of two
        // units are not grouped.
        let mut halves: HashMap<dartforge_intern::SymbolId, (FunctionElementId, String)> =
            HashMap::default();
        for fid in functions {
            let node = format!("f{}", fid.0);
            body.push_raw(&format!("//@dartforge:{node}\n"));
            let mut own: Vec<(String, String)> = Vec::new();
            emit_top_function(ctx, m, fid, body, &mut own);
            let Some((_, half)) = own.pop() else {
                continue;
            };
            // Of a getter and a setter of the same name, the second one waits
            // for the first: they share a property.
            let f = ctx.program.function(fid);
            let is_paired = (ctx.program.library(lib).declared.get(&f.name))
                .and_then(|b| b.getter.zip(b.setter))
                .is_some_and(|(get, set)| {
                    [(get, set), (set, get)].iter().any(|&(one, other)| {
                        one == Element::Function(fid)
                            && matches!(other, Element::Function(o) if functions_live.contains(&o))
                    })
                });
            if !is_paired {
                push_properties(body, &lvar, &[&half]);
                continue;
            }
            match halves.remove(&f.name) {
                None => {
                    halves.insert(f.name, (fid, half));
                }
                Some((other, other_half)) => {
                    let other = format!("f{}", other.0);
                    push_accessor_pair(body, &lvar, (&other, &other_half), (&node, &half));
                }
            }
        }
        // The other one had no text.
        let mut alone: Vec<(FunctionElementId, String)> = halves.into_values().collect();
        alone.sort_unstable_by_key(|(fid, _)| *fid);
        for (fid, half) in alone {
            body.push_raw(&format!("//@dartforge:f{}\n", fid.0));
            push_properties(body, &lvar, &[&half]);
        }
        body.push_raw("//@dartforge:r\n");
    } else if with_functions {
        for fid in functions {
            emit_top_function(ctx, m, fid, body, &mut accessors);
        }
        if !accessors.is_empty() {
            crate::emit_line!(body, "dart.copyProperties({lvar}, {{");
            let texts: Vec<String> = accessors.iter().map(|(_, t)| indent(t)).collect();
            body.push_raw(&texts.join(",\n"));
            body.push_raw("\n});\n");
        }
    }
    if !with_rest {
        return;
    }
    // Top-level variables.
    if markers {
        for &vid in &variables {
            body.push_raw(&format!("//@dartforge:v{}\n", vid.0));
            emit_top_variables(ctx, m, lib, &[vid], body);
        }
        body.push_raw("//@dartforge:r\n");
    } else {
        emit_top_variables(ctx, m, lib, &variables, body);
    }
    // Extension statics: `L['Ext|name']`, or `L.Ext$name`
    // (`crate::static_slots`).
    if !ext_variables.is_empty() {
        let mut lazy: Vec<String> = Vec::new();
        for vid in ext_variables {
            let v = ctx.program.variable(vid);
            let Some(ext) = v.extension else { continue };
            let e = ctx.program.extension(ext);
            let tmp = FnEmitter::new(ctx, m, e.decl.unit, None, true);
            let ext_name = tmp.extension_js_name(ext);
            let name = ctx.name(v.name);
            let key = format!("{ext_name}|{name}");
            let VariableRef::Field {
                unit: fu,
                member,
                index,
            } = v.node
            else {
                continue;
            };
            let mem = ctx.program.unit(fu).ast.member(member);
            let MemberKind::Field(list) = &mem.kind else {
                continue;
            };
            let var = &list.variables[index];
            if v.late && var.initializer.is_none() {
                let text = late_static(ctx, m, vid, None, &lvar, &key, name);
                if markers {
                    body.push_raw(&format!("//@dartforge:v{}\n{text}//@dartforge:r\n", vid.0));
                } else {
                    body.push_raw(&text);
                }
                continue;
            }
            let ty = ctx.var_ty(vid);
            let mut e2 = FnEmitter::new(ctx, m, fu, None, true);
            e2.current_extension = Some(ext);
            e2.in_const = v.const_;
            e2.evaluated_once = true;
            let init = match var.initializer {
                Some(i) => {
                    let (js, _) = e2.emit_expr(i, Some(&ty));
                    let pre = if e2.temps.is_empty() {
                        String::new()
                    } else {
                        format!("let {};\n", e2.temps.join(", "))
                    };
                    format!("{pre}{}return {};", e2.w.out, js.code)
                }
                None => "return null;".to_string(),
            };
            let key = ctx.extension_slot(vid).unwrap_or(&key);
            if markers {
                body.push_raw(&format!("//@dartforge:v{}\n", vid.0));
            }
            if let Some(lit) = eager_literal(ctx, &init, key) {
                body.line(&format!("{lvar}{} = {lit};", js::prop_access(key)));
            } else {
                let mut entry = format!("get {}() {{\n{}\n}}", js::prop_key(key), indent(&init));
                if !v.final_ && !v.const_ {
                    entry.push_str(&format!(",\nset {}(value) {{}}", js::prop_key(key)));
                }
                if markers {
                    define_lazy(body, &lvar, &[entry]);
                } else {
                    lazy.push(entry);
                }
            }
            if markers {
                body.push_raw("//@dartforge:r\n");
            }
        }
        define_lazy(body, &lvar, &lazy);
    }
}

// ---------------------------------------------------------------------------
// rti rules
// ---------------------------------------------------------------------------

fn emit_rules(ctx: &Ctx, m: &ModState) -> String {
    emit_rules_with(ctx, m, false)
}

/// Like [`emit_rules`]; with `sdk`, the SDK classes as well (the SDK module in
/// SDK mode, `crate::own_sdk`).
pub(crate) fn emit_rules_with(ctx: &Ctx, m: &ModState, sdk: bool) -> String {
    // Only the rti reads the rules.
    if ctx.filter.is_some_and(|f| !f.rti_live()) {
        return String::new();
    }
    let mut entries: Vec<String> = Vec::new();
    let mut variances: Vec<String> = Vec::new();
    let noted: Vec<u32> = m.noted_classes.borrow().iter().copied().collect();
    let mut seen: HashSet<u32> = HashSet::default();
    let mut queue: Vec<ClassId> = noted.into_iter().map(ClassId).collect();
    // Interop types (`liveInterfaceTypeRules`): each one forwards to
    // `LegacyJavaScriptObject`, which receives them as supertypes.
    let mut interop: Vec<String> = Vec::new();
    while let Some(c) = queue.pop() {
        if !seen.insert(c.0) {
            continue;
        }
        let lib = ctx.lib_of_class(c);
        if ctx.libs[lib.0 as usize].is_sdk != sdk {
            continue;
        }
        if ctx.program.class(c).decl.is_none() {
            continue;
        }
        if ctx.interop_ext_types.contains(&c) || ctx.is_static_interop_class(c) {
            continue; // erased in the recipes (`Ctx::interop_erasure`)
        }
        if ctx.is_js_class(c) {
            entries.push(format!(
                "{}:{}",
                json_str(&ctx.class_recipe(c)),
                json_str(&ctx.recipe_of(
                    "dart:_interceptors",
                    "LegacyJavaScriptObject",
                    "_interceptors|LegacyJavaScriptObject"
                ))
            ));
            interop.push(ctx.class_recipe(c));
            continue;
        }
        let class = ctx.program.class(c);
        let params = &ctx.class_params[c.0 as usize];
        // Declaration-site variance (`class C<in T>`, the `variance`
        // experiment): the RTI's codes, as DDC writes them
        // (`addTypeParameterVariances`; legacy covariant 0, `out` 1, `in` 2,
        // `inout` 3).
        if let Some(data) = ctx.outline.classes.get(c.0 as usize) {
            let codes: Vec<&str> = data
                .type_params
                .iter()
                .map(|p| match ctx.table.param(*p).variance {
                    dartforge_types::table::Variance::Unspecified => "0",
                    dartforge_types::table::Variance::Covariant => "1",
                    dartforge_types::table::Variance::Contravariant => "2",
                    dartforge_types::table::Variance::Invariant => "3",
                })
                .collect();
            if codes.iter().any(|v| *v != "0") {
                variances.push(format!(
                    "{}:[{}]",
                    json_str(&ctx.class_recipe(c)),
                    codes.join(",")
                ));
            }
        }
        let mut items: Vec<String> = Vec::new();
        // Positional type variables: the substitutions are derived from the
        // supertype entries (`Ctx::positional_type_variables`).
        let positional = ctx.positional_type_variables();
        for (i, p) in params.iter().enumerate().filter(|_| !positional) {
            items.push(format!(
                "{}:\"{}\"",
                json_str(&ctx.type_var_key(c, &p.name.to_string())),
                i + 1
            ));
        }
        // Transitive supertypes.
        let this_ty = ctx.this_ty(c);
        let mut sseen: HashSet<u32> = HashSet::default();
        let mut squeue: Vec<Ty> = ctx.direct_supers(&this_ty);
        let mut supers: Vec<Ty> = Vec::new();
        while let Some(s) = squeue.pop() {
            let Some(sc) = s.class() else { continue };
            if Some(sc) == ctx.object || !sseen.insert(sc.0) {
                continue;
            }
            supers.push(s.clone());
            squeue.extend(ctx.direct_supers(&s));
        }
        let _ = class;
        for s in supers {
            let Ty::Iface {
                class: sc, args, ..
            } = &s
            else {
                continue;
            };
            // The supertype's `addRules` takes one argument per parameter it
            // declares; a raw supertype (`implements Box`) counts as
            // `Box<dynamic>` (`Ctx::args_at_arity`).
            let args = ctx.args_at_arity(*sc, args);
            let sparams = &ctx.class_params[sc.0 as usize];
            for (p, a) in sparams.iter().zip(args.iter()).filter(|_| !positional) {
                items.push(format!(
                    "{}:{}",
                    json_str(&ctx.type_var_key(*sc, &p.name.to_string())),
                    json_str(&rule_recipe(ctx, a, c))
                ));
            }
            let arg_recipes: Vec<String> = args
                .iter()
                .map(|a| json_str(&rule_recipe(ctx, a, c)))
                .collect();
            items.push(format!(
                "{}:[{}]",
                json_str(&ctx.class_recipe(*sc)),
                arg_recipes.join(",")
            ));
            if ctx.libs[ctx.lib_of_class(*sc).0 as usize].is_sdk == sdk {
                queue.push(*sc);
            }
        }
        if !items.is_empty() {
            entries.push(format!(
                "{}:{{{}}}",
                json_str(&ctx.class_recipe(c)),
                items.join(",")
            ));
        }
    }
    let mut out = String::new();
    if !entries.is_empty() {
        let json = format!("{{{}}}", entries.join(","));
        out.push_str(&format!(
            "dart_rti._Universe.addRules(dart.typeUniverse, JSON.parse({}));\n",
            js::string_literal(&json)
        ));
    }
    // A class with only positional parameters may have variance metadata but
    // no supertype rule. Its variance registration must still be emitted.
    if !variances.is_empty() {
        out.push_str(&format!(
            "dart_rti._Universe.addTypeParameterVariances(dart.typeUniverse, JSON.parse({}));\n",
            js::string_literal(&format!("{{{}}}", variances.join(",")))
        ));
    }
    if !interop.is_empty() {
        interop.sort();
        m.use_sdk("_interceptors");
        let update: Vec<String> = interop
            .iter()
            .map(|r| format!("{}:[]", json_str(r)))
            .collect();
        let ljo = ctx.recipe_of(
            "dart:_interceptors",
            "LegacyJavaScriptObject",
            "_interceptors|LegacyJavaScriptObject",
        );
        out.push_str(&format!(
            "dart_rti._Universe.addOrUpdateRules(dart.typeUniverse, JSON.parse({}));\n",
            js::string_literal(&format!("{{{}:{{{}}}}}", json_str(&ljo), update.join(",")))
        ));
        let names: Vec<String> = interop.iter().map(|r| js::string_literal(r)).collect();
        out.push_str(&format!(
            "dart.addRtiResources(_interceptors.LegacyJavaScriptObject, [{}, {}]);\n",
            js::string_literal(&ljo),
            names.join(", ")
        ));
    }
    out
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Recipe in a class environment (own parameters by index 1..n).
fn rule_recipe(ctx: &Ctx, t: &Ty, class: ClassId) -> String {
    if let Ty::Iface {
        class: c,
        args,
        nullable,
    } = t
    {
        if let Some(e) = ctx.interop_erasure(*c, args) {
            let e = if *nullable { e.with_nullable(true) } else { e };
            return rule_recipe(ctx, &e, class);
        }
    }
    match t {
        Ty::Dynamic => "@".into(),
        Ty::Void => "~".into(),
        Ty::Never => "0&".into(),
        Ty::Null => ctx
            .null_
            .map(|n| ctx.class_recipe(n))
            .unwrap_or("core|Null".into()),
        Ty::Iface {
            class: c,
            args,
            nullable,
        } => {
            let mut s = ctx.class_recipe(*c);
            // Declared arity, always (`Ctx::args_at_arity`).
            let args = ctx.args_at_arity(*c, args);
            if !args.is_empty() {
                s.push('<');
                let parts: Vec<String> = args.iter().map(|a| rule_recipe(ctx, a, class)).collect();
                s.push_str(&parts.join(","));
                s.push('>');
            }
            if *nullable {
                s.push('?');
            }
            s
        }
        Ty::Param { id, nullable, .. } => {
            let params = &ctx.class_params[class.0 as usize];
            match params.iter().position(|p| p.id == *id) {
                Some(i) => format!("{}{}", i + 1, if *nullable { "?" } else { "" }),
                None => "@".into(),
            }
        }
        Ty::FutureOr { arg, nullable } => format!(
            "{}/{}",
            rule_recipe(ctx, arg, class),
            if *nullable { "?" } else { "" }
        ),
        Ty::Fn {
            ret,
            pos,
            opt,
            named,
            type_params,
            nullable,
        } => {
            let mut s = rule_recipe(ctx, ret, class);
            s.push('(');
            let mut parts: Vec<String> = pos.iter().map(|a| rule_recipe(ctx, a, class)).collect();
            if !opt.is_empty() {
                parts.push(format!(
                    "[{}]",
                    opt.iter()
                        .map(|a| rule_recipe(ctx, a, class))
                        .collect::<Vec<_>>()
                        .join(",")
                ));
            }
            if !named.is_empty() {
                parts.push(format!(
                    "{{{}}}",
                    named
                        .iter()
                        .map(|(n, t, r)| format!(
                            "{n}{}{}",
                            if *r { "!" } else { ":" },
                            rule_recipe(ctx, t, class)
                        ))
                        .collect::<Vec<_>>()
                        .join(",")
                ));
            }
            s.push_str(&parts.join(","));
            s.push(')');
            if !type_params.is_empty() {
                s.push('<');
                s.push_str(
                    &type_params
                        .iter()
                        .map(|p| rule_recipe(ctx, &p.bound, class))
                        .collect::<Vec<_>>()
                        .join(","),
                );
                s.push('>');
            }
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
            s.push_str(
                &named
                    .iter()
                    .map(|(n, _)| n.clone())
                    .collect::<Vec<_>>()
                    .join(","),
            );
            s.push('(');
            let mut parts: Vec<String> = pos.iter().map(|a| rule_recipe(ctx, a, class)).collect();
            parts.extend(named.iter().map(|(_, t)| rule_recipe(ctx, t, class)));
            s.push_str(&parts.join(","));
            s.push(')');
            if *nullable {
                s.push('?');
            }
            s
        }
    }
}

// ---------------------------------------------------------------------------
// Top-level functions and variables
// ---------------------------------------------------------------------------

/// Emits `function name(params) { body }` (full text) for a function element.
pub(crate) fn function_text(
    ctx: &Ctx,
    m: &ModState,
    fid: FunctionElementId,
    head_name: Option<&str>,
    class: Option<ClassId>,
    is_static: bool,
    extension_this: Option<&Ty>,
) -> (String, AsyncKind) {
    let f = ctx.program.function(fid);
    let FunctionRef::Function { unit, function } = f.node else {
        return (String::new(), AsyncKind::None);
    };
    crate::ssa::consider(ctx, fid);
    let af = ctx.program.unit(unit).ast.function(function);
    let mut e = FnEmitter::new(ctx, m, unit, class, is_static);
    e.checks = crate::checks::Checks::of_function(ctx, fid);
    let data = &ctx.outline.functions[fid.0 as usize];
    // The function's type parameters.
    let mut tp_js: Vec<String> = Vec::new();
    for &pid in data.type_params.iter() {
        let p = ctx.ty_param_of(pid);
        let jsn = e.type_param_js_name(&p.name);
        e.fn_type_params.push((p.id, jsn.clone()));
        tp_js.push(jsn);
    }
    let kind = match af.modifier {
        ast::AsyncModifier::None => AsyncKind::None,
        ast::AsyncModifier::Async => AsyncKind::Async,
        ast::AsyncModifier::AsyncStar => AsyncKind::AsyncStar,
        ast::AsyncModifier::SyncStar => AsyncKind::SyncStar,
    };
    let ret_ty = ctx.ty_of(data.return_type);
    let sig_ty = ctx.fn_ty(fid);
    e.async_kind = kind;
    e.ret_ty = ret_ty.clone();
    let mut extra_prologue = String::new();
    // SDK mode: `@NoReifyGeneric` does not declare the type parameters.
    let mut params_js: Vec<String> = if crate::own_sdk::no_reify_generic_fn(ctx, fid) {
        Vec::new()
    } else {
        tp_js
    };
    if let Some(t) = extension_this {
        // `$this` is the extension's receiver.
        params_js.push("$this".into());
        if let Some(sym) = ctx.sym("this") {
            e.declare_js(sym, "$this".into(), t.clone());
        }
        e.extension_this = Some(t.clone());
    }
    let ps: &[ast::Parameter] = af.parameters.as_deref().unwrap_or(&[]);
    let (pjs, prologue, names) = e.declare_params_with_names(ps, Some(&sig_ty));
    let own = e.own_parameters(af, &names);
    // SDK mode: `@rest` on the last parameter.
    let pjs = crate::own_sdk::with_rest(&e, ps, pjs);
    if !pjs.is_empty() {
        params_js.push(pjs);
    }
    extra_prologue.push_str(&prologue);
    // SDK mode: `@nullCheck` on the parameters.
    if ctx.sdk.is_some() {
        extra_prologue.push_str(&crate::own_sdk::covariance_checks(&e, fid, ps));
        extra_prologue.push_str(&crate::own_sdk::null_checks(&e, ps));
        if ctx.program.library(e.lib).is_sdk {
            extra_prologue.push_str(&e.entry_checks(Callable::Member(fid), ps));
        }
    }
    extra_prologue.push_str(&crate::own_sdk::arguments_check(&e, fid, &names));
    extra_prologue.push_str(&crate::own_sdk::user_covariance_checks(&e, fid, ps));
    e.sdk_number_comparison = crate::own_sdk::modulo_number_comparison(&mut e, fid);
    let body = if let Some(body) = crate::ssa::body_text(&mut e, fid) {
        body
    } else {
        e.start_this_fields();
        e.emit_body(&af.body);
        let body = finish_body(&mut e);
        e.finish_this_fields(body)
    };
    let head = match head_name {
        Some(n) => format!("{n}({}) {{", params_js.join(", ")),
        None => format!("function({}) {{", params_js.join(", ")),
    };
    (
        e.wrap_async_head(kind, &head, &extra_prologue, &own, &body, &ret_ty),
        kind,
    )
}

/// `noSuchMethod` forwarder of an abstract method (without the name), in the
/// DDC contract: the CFE synthesizes it with the member's full signature and DDC
/// emits it as a plain method — type parameters first, optional positionals with
/// the declaration's default, named ones read from `opts` with the default — whose
/// body builds the `Invocation` with the types (`createRuntimeType`), **all** the
/// positionals and a `LinkedMap<Symbol, dynamic>` with **all** the named ones, in
/// declaration order:
///
/// ```js
/// pinta(x, opts) {
///   let brilho = opts && 'brilho' in opts ? opts.brilho : false;
///   return String[_as](dart.noSuchMethod(this, new core._Invocation.method(
///     #pinta, null, [x], new _js_helper.LinkedMap.from(LinkedMap<Symbol,dynamic>, [#brilho, brilho]))));
/// }
/// ```
///
/// The covariant parameters, the bounds that mention the type parameters of the class
/// and the result are checked against their types in `c`, the class that forwards.
fn nsm_forwarder(
    ctx: &Ctx,
    m: &ModState,
    c: ClassId,
    class_unit: UnitId,
    fid: FunctionElementId,
    sym: &str,
) -> String {
    let f = ctx.program.function(fid);
    let data = &ctx.outline.functions[fid.0 as usize];
    let method = crate::ctx::MemberKind::Method(fid);
    // The defaults are constants of the library (and class) that declares the
    // abstract member: they resolve in its scope.
    let (unit, declaring_class) = match f.node {
        FunctionRef::Function { unit, .. } => (unit, f.class.unwrap_or(c)),
        _ => (class_unit, c),
    };
    let mut e = FnEmitter::new(ctx, m, unit, Some(declaring_class), false);
    let mut params_js: Vec<String> = Vec::new();
    let mut types: Vec<Ty> = Vec::new();
    let combined = type_parameters(forwarded_member_type(ctx, c, method));
    for &pid in data.type_params.iter() {
        let p = ctx.ty_param_of(pid);
        let jsn = e.type_param_js_name(&p.name);
        e.fn_type_params.push((p.id, jsn.clone()));
        params_js.push(jsn);
        types.push(Ty::Param {
            id: p.id,
            name: p.name.clone(),
            nullable: false,
        });
    }
    let sig = ctx.fn_ty(fid);
    let (pjs, mut prologue, names) = match f.node {
        FunctionRef::Function { unit, function } => {
            let af = ctx.program.unit(unit).ast.function(function);
            let ps: &[ast::Parameter] = af.parameters.as_deref().unwrap_or(&[]);
            e.declare_params_with_names(ps, Some(&sig))
        }
        _ => {
            // No node (synthetic): the signature gives the parameters, without defaults.
            let mut names = Vec::new();
            let mut js_ps = Vec::new();
            let mut prologue = String::new();
            if let Ty::Fn {
                pos, opt, named, ..
            } = &sig
            {
                for i in 0..pos.len() {
                    let n = format!("p{i}");
                    js_ps.push(n.clone());
                    names.push((ast::ParameterKind::Required, n.clone(), n));
                }
                for i in 0..opt.len() {
                    let n = format!("p{}", pos.len() + i);
                    js_ps.push(format!("{n} = null"));
                    names.push((ast::ParameterKind::Optional, n.clone(), n));
                }
                for (i, (n, _, _)) in named.iter().enumerate() {
                    let jsn = format!("n{i}");
                    let key = ctx.named_key(n);
                    prologue.push_str(&format!(
                        "let {jsn} = opts && {} ? opts{} : null;
",
                        js::has_named("opts", &key),
                        js::prop_access(&key)
                    ));
                    names.push((ast::ParameterKind::Named, n.clone(), jsn));
                }
                if !named.is_empty() {
                    js_ps.push("opts".into());
                }
            }
            (js_ps.join(", "), prologue, names)
        }
    };
    if !pjs.is_empty() {
        params_js.push(pjs);
    }
    let positionals: Vec<&str> = names
        .iter()
        .filter(|(k, _, _)| *k != ast::ParameterKind::Named)
        .map(|(_, _, j)| j.as_str())
        .collect();
    let named: Vec<(&str, &str)> = names
        .iter()
        .filter(|(k, _, _)| *k == ast::ParameterKind::Named)
        .map(|(_, n, j)| (n.as_str(), j.as_str()))
        .collect();
    let types_js = if types.is_empty() {
        "null".to_string()
    } else {
        format!(
            "[{}]",
            types
                .iter()
                .map(|t| format!("dart_rti.createRuntimeType({})", e.rti(t)))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let map = match ctx.symbol_ {
        Some(symbol) if !named.is_empty() => {
            let (cls, rti) = e.map_impl(&Ty::iface(symbol), &Ty::Dynamic);
            let pairs: Vec<String> = named
                .iter()
                // Argument labels are unscoped, even on a private method.
                .map(|(n, j)| format!("{}, {j}", m.dart_symbol(ctx, None, n)))
                .collect();
            format!("new {cls}.from({rti}, [{}])", pairs.join(", "))
        }
        _ => "null".to_string(),
    };
    // In the class that forwards, whose type parameters the checks can read.
    let mut seen = FnEmitter::new(ctx, m, class_unit, Some(c), false);
    let names_js = e.fn_type_params.iter().map(|(_, js)| js.clone());
    seen.fn_type_params = combined.iter().map(|p| p.id).zip(names_js).collect();
    seen.checks = forwarder_checks(ctx, c, fid);
    prologue.push_str(&finish_body(&mut e));
    if seen.checks.parameters {
        let name = |i: usize| seen.fn_type_params[i].1.clone();
        prologue.push_str(&forwarded_bound_checks(&seen, c, fid, name));
        for (i, ty) in covariant_parameters(ctx, c, fid) {
            if !crate::own_sdk::is_top(ctx, &ty) {
                prologue.push_str(&format!("{}[_as]({});\n", seen.rti(&ty), names[i].2));
            }
        }
    }
    // The CFE's `as` on the forwarder's result is an implicit downcast
    // (`isTypeError`), trusted from `-O3` up.
    let ret = match forwarded_member_type(ctx, c, method) {
        Ty::Fn { ret, .. } => *ret,
        _ => Ty::Dynamic,
    };
    let cast = if matches!(ret, Ty::Dynamic | Ty::Void) {
        String::new()
    } else if seen.checks.downcasts {
        format!("{}[_as]", seen.rti(&ret))
    } else {
        unchecked_result(ctx, &ret)
    };
    format!(
        "({}) {{
{prologue}return {cast}(dart.noSuchMethod(this, new core._Invocation.method({sym}, {types_js}, [{}], {map})));
}}",
        params_js.join(", "),
        positionals.join(", ")
    )
}

/// What a forwarder of `noSuchMethod` calls with its result, a `ret` that the level does
/// not check: nothing, or the function that finds its class ([`Ctx::adoption`]).
fn unchecked_result(ctx: &Ctx, ret: &Ty) -> String {
    (ctx.adoption(ret)).map_or_else(String::new, |function| format!("dart.{function}"))
}

/// Closes the body: declares the temps.
pub(crate) fn finish_body(e: &mut FnEmitter) -> String {
    let mut body = String::new();
    if !e.temps.is_empty() {
        body.push_str(&format!("let {};\n", e.temps.join(", ")));
    }
    body.push_str(&e.w.out);
    body
}

pub(crate) fn emit_top_function(
    ctx: &Ctx,
    m: &ModState,
    fid: FunctionElementId,
    w: &mut Writer,
    accessors: &mut Vec<(String, String)>,
) {
    let f = ctx.program.function(fid);
    // Declaration completed by another one in the augmentation chain: only the
    // effective element is emitted (docs/AUGMENTATIONS.md).
    if f.patched_by.is_some() && (!ctx.program.library(f.library).is_sdk || ctx.sdk.is_some()) {
        return;
    }
    // SDK mode: an `external` without a body (the intrinsics) is never emitted.
    if ctx.sdk.is_some() && crate::own_sdk::external_without_body(ctx, fid) {
        return;
    }
    let lvar = &ctx.libs[f.library.0 as usize].js_var;
    let name = crate::own_sdk::export_name(ctx, fid).unwrap_or(ctx.name(f.name));
    if ctx.is_js_member(fid) {
        return; // interop `external`: direct access to `dart.global`
    }
    if let Some(ext) = f.extension {
        emit_extension_function(ctx, m, fid, ext, w);
        return;
    }
    if ctx.fn_state(fid) == crate::filter::State::Stub {
        let r = js::string_literal(&ctx.pruned_label(f.library, None, name));
        match f.kind {
            FunctionKind::Getter => accessors.push((
                name.to_string(),
                format!(
                    "get {}() {{ return dart_podado({r}); }}",
                    js::prop_key(name)
                ),
            )),
            FunctionKind::Setter => accessors.push((
                name.to_string(),
                format!("set {}(v) {{ dart_podado({r}); }}", js::prop_key(name)),
            )),
            _ => w.line(&format!(
                "{lvar}{} = function(...a) {{ return dart_podado({r}); }};",
                js::prop_access(name)
            )),
        }
        return;
    }
    match f.kind {
        FunctionKind::Getter | FunctionKind::Setter => {
            // Top-level accessors: `dart.copyProperties(L, { get x() {...}, set x(v) {...} })`.
            let (text, _) = function_text(
                ctx,
                m,
                fid,
                Some(&format!(
                    "{} {}",
                    if f.kind == FunctionKind::Getter {
                        "get"
                    } else {
                        "set"
                    },
                    js::prop_key(name)
                )),
                None,
                true,
                None,
            );
            accessors.push((name.to_string(), text));
        }
        _ => {
            let (text, _) = function_text(
                ctx,
                m,
                fid,
                Some(&format!("function {}", js::ident(name))),
                None,
                true,
                None,
            );
            w.line(&format!("{lvar}{} = {text};", js::prop_access(name)));
        }
    }
}

fn emit_extension_function(
    ctx: &Ctx,
    m: &ModState,
    fid: FunctionElementId,
    ext: dartforge_elements::model::ExtensionId,
    w: &mut Writer,
) {
    let f = ctx.program.function(fid);
    let lvar = &ctx.libs[f.library.0 as usize].js_var;
    let name = ctx.name(f.name);
    let e = ctx.program.extension(ext);
    let tmp = FnEmitter::new(ctx, m, e.decl.unit, None, true);
    let ext_name = tmp.extension_js_name(ext);
    let key = match f.kind {
        FunctionKind::Getter => format!("{ext_name}|get#{name}"),
        FunctionKind::Setter => format!("{ext_name}|set#{name}"),
        _ => format!("{ext_name}|{name}"),
    };
    let data = &ctx.outline.extensions[ext.0 as usize];
    let on_ty = ctx.ty_of(data.on);
    let (text, _) = if f.static_ {
        function_text_ext(ctx, m, fid, &[], None, ext)
    } else {
        function_text_ext(ctx, m, fid, &data.type_params, Some(&on_ty), ext)
    };
    w.line(&format!("{lvar}[{}] = {text};", js::string_literal(&key)));
}

fn function_text_ext(
    ctx: &Ctx,
    m: &ModState,
    fid: FunctionElementId,
    ext_tps: &[dartforge_types::table::TypeParamId],
    this_ty: Option<&Ty>,
    ext: dartforge_elements::model::ExtensionId,
) -> (String, AsyncKind) {
    let f = ctx.program.function(fid);
    let FunctionRef::Function { unit, function } = f.node else {
        return (String::new(), AsyncKind::None);
    };
    let af = ctx.program.unit(unit).ast.function(function);
    let mut e = FnEmitter::new(ctx, m, unit, None, true);
    e.current_extension = Some(ext);
    let data = &ctx.outline.functions[fid.0 as usize];
    let mut params_js: Vec<String> = Vec::new();
    // The extension's type parameters come first, named here as those of the
    // member: an emitter gives each name once.
    for &pid in ext_tps {
        let p = ctx.ty_param_of(pid);
        let jsn = e.type_param_js_name(&p.name);
        e.fn_type_params.push((p.id, jsn.clone()));
        params_js.push(jsn);
    }
    for &pid in data.type_params.iter() {
        let p = ctx.ty_param_of(pid);
        let jsn = e.type_param_js_name(&p.name);
        e.fn_type_params.insert(0, (p.id, jsn.clone()));
        params_js.push(jsn);
    }
    let kind = match af.modifier {
        ast::AsyncModifier::None => AsyncKind::None,
        ast::AsyncModifier::Async => AsyncKind::Async,
        ast::AsyncModifier::AsyncStar => AsyncKind::AsyncStar,
        ast::AsyncModifier::SyncStar => AsyncKind::SyncStar,
    };
    let ret_ty = ctx.ty_of(data.return_type);
    let sig_ty = ctx.fn_ty(fid);
    e.async_kind = kind;
    e.ret_ty = ret_ty.clone();
    if let Some(t) = this_ty {
        params_js.push("$this".into());
        e.extension_this = Some(t.clone());
        if let Some(sym) = ctx.sym("this") {
            e.declare_js(sym, "$this".into(), t.clone());
        }
    }
    let ps: &[ast::Parameter] = af.parameters.as_deref().unwrap_or(&[]);
    let (pjs, mut prologue, names) = e.declare_params_with_names(ps, Some(&sig_ty));
    let own = e.own_parameters(af, &names);
    if !pjs.is_empty() {
        params_js.push(pjs);
    }
    prologue.push_str(&e.entry_checks(Callable::Member(fid), ps));
    e.emit_body(&af.body);
    let body = finish_body(&mut e);
    let head = format!("function({}) {{", params_js.join(", "));
    (
        e.wrap_async_head(kind, &head, &prologue, &own, &body, &ret_ty),
        kind,
    )
}

/// The setter that the library declares with the name of its final (or const)
/// top-level variable `vid`. The two share a property, defined with the variable
/// ([`emit_top_variables`]), when the variable is emitted.
fn top_setter_beside(ctx: &Ctx, vid: VariableId) -> Option<FunctionElementId> {
    let v = ctx.program.variable(vid);
    if !(v.final_ || v.const_) || ctx.is_js_var(vid) {
        return None;
    }
    let names = &ctx.program.library(v.library).declared;
    match names.get(&v.name)?.setter? {
        Element::Function(f) if ctx.program.function(f).variable.is_none() => Some(f),
        _ => None,
    }
}

/// The static setter `name` that the extension itself declares, not that of a
/// field.
pub(crate) fn extension_setter(
    ctx: &Ctx,
    ext: ExtensionId,
    name: &str,
) -> Option<FunctionElementId> {
    let key = ctx.sym(&format!("{name}_="))?;
    let &setter = ctx.program.extension(ext).static_members.get(&key)?;
    let declared = ctx.program.function(setter).variable.is_none();
    declared.then_some(setter)
}

/// Whether [`emit_top_variables`] defines the top-level setter `fid`.
fn defined_with_variable(ctx: &Ctx, fid: FunctionElementId) -> bool {
    let f = ctx.program.function(fid);
    if f.kind != FunctionKind::Setter {
        return false;
    }
    let names = &ctx.program.library(f.library).declared;
    let variable = names.get(&f.name).and_then(|b| b.getter);
    matches!(variable, Some(Element::Variable(v))
    if top_setter_beside(ctx, v) == Some(fid)
        && !matches!(
            ctx.var_state(v),
            crate::filter::State::Dead | crate::filter::State::Stub
        ))
}

pub(crate) fn emit_top_variables(
    ctx: &Ctx,
    m: &ModState,
    lib: LibraryId,
    vars: &[VariableId],
    w: &mut Writer,
) {
    if vars.is_empty() {
        return;
    }
    let lvar = &ctx.libs[lib.0 as usize].js_var;
    let markers = unit_markers(ctx) && !ctx.libs[lib.0 as usize].is_sdk;
    let mut lazy: Vec<String> = Vec::new();
    let mut props: Vec<String> = Vec::new();
    let mut declared: Vec<(String, String)> = Vec::new();
    let mut eager: Vec<String> = Vec::new();
    for &vid in vars {
        let v = ctx.program.variable(vid);
        let name = ctx.name(v.name);
        if ctx.is_js_var(vid) {
            continue;
        }
        if ctx.var_state(vid) == crate::filter::State::Stub {
            let r = js::string_literal(&ctx.pruned_label(lib, None, name));
            lazy.push(format!(
                "get {}() {{ return dart_podado({r}); }}",
                js::prop_key(name)
            ));
            continue;
        }
        let VariableRef::TopLevel { unit, decl, index } = v.node else {
            continue;
        };
        let d = ctx.program.unit(unit).ast.decl(decl);
        let DeclKind::Variables(list) = &d.kind else {
            continue;
        };
        let var = &list.variables[index];
        let ty = ctx.var_ty(vid);
        let setter = top_setter_beside(ctx, vid);
        let mut e = FnEmitter::new(ctx, m, unit, None, true);
        e.in_const = v.const_;
        e.evaluated_once = true;
        let init = match var.initializer {
            Some(i) => {
                let (js, _) = e.emit_expr(i, Some(&ty));
                let mut pre = String::new();
                if !e.temps.is_empty() {
                    pre = format!("let {};\n", e.temps.join(", "));
                }
                format!("{pre}{}return {};", e.w.out, js.code)
            }
            None => "return null;".to_string(),
        };
        // With an initializer, `late` changes nothing: it runs at the first read.
        if v.late && var.initializer.is_none() || setter.is_some() {
            m.use_sdk("_internal");
            let store = format!("{lvar}[{}]", js::string_literal(&format!("_#{name}")));
            let is_set = ctx
                .is_potentially_nullable(&ty)
                .then(|| format!("{lvar}[{}]", js::string_literal(&format!("_#{name}#isSet"))));
            let (get, set) = late_accessors(
                &store,
                is_set.as_deref(),
                var.initializer.is_some().then_some(init.as_str()),
                v.final_,
                ctx.late_name(name),
                "",
            );
            props.push(format!(
                "get {}() {{\n{}\n}}",
                js::prop_key(name),
                indent(&get)
            ));
            match setter {
                // Here and not with the functions: one object defines the pair.
                Some(setter) => {
                    if ctx.fn_state(setter) != crate::filter::State::Dead {
                        emit_top_function(ctx, m, setter, w, &mut declared);
                    }
                    if markers && let Some((_, set)) = declared.pop() {
                        let get = props.pop().expect("the getter of the variable");
                        let nodes = (format!("v{}", vid.0), format!("f{}", setter.0));
                        push_accessor_pair(w, lvar, (&nodes.0, &get), (&nodes.1, &set));
                    }
                }
                None => props.push(format!(
                    "set {}(v) {{\n{}\n}}",
                    js::prop_key(name),
                    indent(&set)
                )),
            }
        } else if let Some(lit) = eager_literal(ctx, &init, name) {
            eager.push(format!("{lvar}{} = {lit};", js::prop_access(name)));
        } else {
            let mut entry = format!("get {}() {{\n{}\n}}", js::prop_key(name), indent(&init));
            if !v.final_ && !v.const_ {
                entry.push_str(&format!(",\nset {}(value) {{}}", js::prop_key(name)));
            }
            lazy.push(entry);
        }
    }
    for l in &eager {
        w.line(l);
    }
    props.extend(declared.into_iter().map(|(_, text)| text));
    if !props.is_empty() {
        crate::emit_line!(w, "dart.copyProperties({lvar}, {{");
        w.push_raw(&indent(&props.join(",\n")));
        w.push_raw("\n});\n");
    }
    if !lazy.is_empty() {
        crate::emit_line!(w, "dart.defineLazy({lvar}, {{");
        w.push_raw(&indent(&lazy.join(",\n")));
        w.push_raw("\n});\n");
    }
}

/// Creating a value of the enum `c` runs no code of the program: no instance
/// field (its initializer would run), no mixin (its fields), and only the
/// implicit constructor or `const E();` without parameters, initializers or
/// body. The superclass constructor (`_Enum`) only stores the index and the
/// name.
fn enum_construction_runs_no_code(ctx: &Ctx, c: ClassId) -> bool {
    if !ctx.program.class(c).mixin_classes.is_empty() {
        return false;
    }
    crate::own_sdk::class_members(ctx, c)
        .into_iter()
        .all(|(unit, member)| {
            let ast = &ctx.program.unit(unit).ast;
            match &ast.member(member).kind {
                MemberKind::Field(list) => list.static_,
                MemberKind::Constructor(k) => {
                    k.parameters.is_empty()
                        && k.initializers.is_empty()
                        && k.redirect.is_none()
                        && match &k.body {
                            ast::FunctionBody::Empty => true,
                            ast::FunctionBody::Block(b) => {
                                matches!(&ast.stmt(*b).kind, ast::StmtKind::Block(v) if v.is_empty())
                            }
                            _ => false,
                        }
                }
                MemberKind::Method(_) => true,
            }
        })
}

/// Getter and setter bodies (the setter's parameter is `v`) of a `late`
/// variable stored at `store`, as the CFE lowers it: a nullable type records
/// whether it was set in `is_set`, a non-nullable one uses `null`. `init` is
/// the initializer's function body; a `late final` one rejects an assignment
/// made while the initializer runs (`LateError.fieldADI`). `check` precedes
/// the write (a covariant field's check).
pub(crate) fn late_accessors(
    store: &str,
    is_set: Option<&str>,
    init: Option<&str>,
    final_: bool,
    late_name: &str,
    check: &str,
) -> (String, String) {
    let name = js::string_literal(late_name);
    let getter = match (init, is_set) {
        (Some(init), Some(set)) => {
            let adi = if final_ {
                format!("if ({set}) dart.throw(new _internal.LateError.fieldADI({name})); ")
            } else {
                String::new()
            };
            format!(
                "if (!{set}) {{ let t = (() => {{\n{init}\n}})(); {adi}{store} = t; {set} = true; }}\nreturn {store};"
            )
        }
        (Some(init), None) => {
            let adi = if final_ {
                format!(
                    "if ({store} != null) dart.throw(new _internal.LateError.fieldADI({name})); "
                )
            } else {
                String::new()
            };
            format!(
                "let t = {store};\nif (t == null) {{ t = (() => {{\n{init}\n}})(); {adi}{store} = t; }}\nreturn t;"
            )
        }
        (None, Some(set)) => {
            format!("return {set} ? {store} : dart.throw(new _internal.LateError.fieldNI({name}));")
        }
        (None, None) => format!(
            "let t = {store};\nreturn t == null ? dart.throw(new _internal.LateError.fieldNI({name})) : t;"
        ),
    };
    let mark = is_set
        .map(|set| format!(" {set} = true;"))
        .unwrap_or_default();
    let setter = if final_ {
        let assigned = is_set.map_or_else(|| format!("{store} != null"), str::to_string);
        // The covariant check comes first: a value of the wrong type is a
        // `TypeError` even when the field is already set (`dart2js -O2`).
        format!(
            "{check}if ({assigned}) dart.throw(new _internal.LateError.fieldAI({name}));\n{store} = v;{mark}"
        )
    } else {
        format!("{check}{store} = v;{mark}")
    };
    (getter, setter)
}

/// The definition, on `object`, of the property `key` of a `late` static field
/// without an initializer: reading it before the first write throws, and so does
/// a second write of a final one. `name` is the field's in the errors.
///
/// `class` is the one whose constructor function `object` is. That function
/// inherits from the one of the superclass, and the storage of a field with the
/// same name there would be found as this one's until the first write: it gets
/// its own, empty, with the definition.
pub(crate) fn late_static(
    ctx: &Ctx,
    m: &ModState,
    vid: VariableId,
    class: Option<ClassId>,
    object: &str,
    key: &str,
    name: &str,
) -> String {
    m.use_sdk("_internal");
    let store = format!("{object}[{}]", js::string_literal(&format!("_#{key}")));
    let is_set = ctx.is_potentially_nullable(&ctx.var_ty(vid)).then(|| {
        format!(
            "{object}[{}]",
            js::string_literal(&format!("_#{key}#isSet"))
        )
    });
    let (get, set) = late_accessors(
        &store,
        is_set.as_deref(),
        None,
        ctx.program.variable(vid).final_,
        ctx.late_name(name),
        "",
    );
    let field = ctx.name(ctx.program.variable(vid).name);
    let empty = if class.is_some_and(|c| inherits_static_accessor(ctx, c, field)) {
        match &is_set {
            Some(set) => format!("{set} = false;\n"),
            None => format!("{store} = null;\n"),
        }
    } else {
        String::new()
    };
    let key = js::prop_key(key);
    format!(
        "{empty}dart.copyProperties({object}, {{\n{},\n{}\n}});\n",
        indent(&format!("get {key}() {{\n{}\n}}", indent(&get))),
        indent(&format!("set {key}(v) {{\n{}\n}}", indent(&set)))
    )
}

/// Whether every JavaScript function has a property `name` of its own that is
/// read-only, or an inherited one that throws when read or written (`caller`,
/// `arguments`): on a class only a definition shadows it, not an assignment.
fn owned_by_functions(name: &str) -> bool {
    matches!(
        name,
        "length" | "name" | "prototype" | "caller" | "arguments"
    )
}

/// Production profile: the literal that a static or top-level variable's
/// initializer text (`return null;`, `return 0;`, `return "a";`) returns,
/// when there is nothing else in it. Such a variable needs no lazy getter:
/// evaluating the literal at load has no effect, so `C.x = literal` reads and
/// writes the same. `None` in development, for any other initializer and for
/// the names a JS function owns or guards ([`owned_by_functions`]), which an
/// assignment on a class cannot shadow.
pub(crate) fn eager_literal(ctx: &Ctx, init: &str, name: &str) -> Option<String> {
    if !ctx.production() || owned_by_functions(name) {
        return None;
    }
    let lit = init.strip_prefix("return ")?.strip_suffix(';')?;
    let number = |t: &str| {
        let t = t.strip_prefix('-').unwrap_or(t);
        !t.is_empty()
            && t.chars().all(|c| {
                c.is_ascii_digit() || c == '.' || c == 'e' || c == 'E' || c == '+' || c == '-'
            })
            && t.starts_with(|c: char| c.is_ascii_digit())
    };
    let string = lit.len() >= 2
        && lit.starts_with('"')
        && lit.ends_with('"')
        && !lit[1..lit.len() - 1].contains(['"', '\\', '\n']);
    (matches!(lit, "null" | "true" | "false") || number(lit) || string).then(|| lit.to_string())
}

pub(crate) fn indent(s: &str) -> String {
    s.lines()
        .map(|l| format!("  {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}

// ---------------------------------------------------------------------------
// Classes
// ---------------------------------------------------------------------------

/// Instance field and how it is stored.
struct FieldInfo {
    vid: VariableId,
    /// Emits a getter/setter pair (virtual field).
    virtual_: bool,
    /// Private `late` without an initializer through the `dart.lateField` helper
    /// (production profile): the value lives under the helper's own symbol, so
    /// there is no `= null` in the constructor.
    helper: bool,
    /// A trusted `late` field stored as a plain property ([`plain_late`]):
    /// it starts as `undefined` (`= void 0`) in the constructor, in
    /// declaration order like any field, so that every object of the class
    /// gets the property at the same point of its shape. (A field of
    /// [`crate::late_once`] starts as `null`.)
    undefined_init: bool,
    name: String,
    /// The key every write of the class's own code uses (`this[key]`): the
    /// data property, the storage of the accessors, or, for a field through
    /// the helper, the key of the helper's `get`/`set` pair, whose setter
    /// stores the value. `None` → the direct property of a public name.
    storage: Option<String>,
    /// `late` with a nullable type: the symbol of its "was set" flag.
    is_set: Option<String>,
    late: bool,
    final_: bool,
    init: Option<ast::ExprId>,
    unit: UnitId,
    ty: Ty,
}

/// Does `text` mention `name` as a free identifier (not after `.`, nor glued to
/// another identifier)? Approximate: an occurrence inside a *string* also counts,
/// and then it is merely renamed without need.
fn mentions_free_name(text: &str, name: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    text.match_indices(name).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + name.len()..].chars().next();
        !before.is_some_and(|c| ident(c) || c == '.') && !after.is_some_and(ident)
    })
}

/// The instance fields of `c` and how each one is stored. `application`: the
/// fields of a copy of the mixin `c` with storages of their own, the name of
/// that application ([`Ctx::repeats_mixin`]).
fn instance_fields(
    ctx: &Ctx,
    m: &ModState,
    c: ClassId,
    application: Option<&str>,
) -> Vec<FieldInfo> {
    let class = ctx.program.class(c);
    let cname = match application {
        Some(app) => format!("{app}.{}", ctx.class_name(c)),
        None => ctx.class_name(c).to_string(),
    };
    let mut fields: Vec<FieldInfo> = Vec::new();
    for &vid in &class.fields {
        let v = ctx.program.variable(vid);
        if v.static_ {
            continue;
        }
        let name = ctx.name(v.name).to_string();
        let VariableRef::Field {
            unit: fu,
            member,
            index,
        } = v.node
        else {
            continue;
        };
        let mem = ctx.program.unit(fu).ast.member(member);
        let MemberKind::Field(list) = &mem.kind else {
            continue;
        };
        // An abstract field only declares a getter and a setter.
        if list.abstract_ {
            continue;
        }
        let var = &list.variables[index];
        let private = name.starts_with('_');
        // The form of the field's storage, the one decision every reader
        // shares ([`field_form`]).
        let form = field_form(ctx, c, vid);
        let plain_late = match form {
            FieldForm::PlainLate { trusted } => Some(trusted),
            _ => None,
        };
        let trusted = plain_late.is_some();
        let late = v.late && !trusted;
        let helper = form == FieldForm::LateHelper;
        let storage = match form {
            // The key of the helper's `get`/`set` pair on the prototype: a
            // constructor's `this[key] = v` goes through its setter, which
            // records the value.
            FieldForm::LateHelper => Some(m.private_sym(ctx, class.library, &name)),
            FieldForm::LateAccessors => {
                Some(m.private_sym(ctx, class.library, &format!("_#{cname}#{name}")))
            }
            FieldForm::Plain | FieldForm::PlainLate { .. } if private => {
                Some(m.private_sym(ctx, class.library, &name))
            }
            FieldForm::Plain | FieldForm::PlainLate { .. } => None,
            FieldForm::Accessors => {
                Some(m.private_sym(ctx, class.library, &format!("{cname}.{name}")))
            }
        };
        let virtual_ = matches!(
            form,
            FieldForm::Accessors | FieldForm::LateAccessors | FieldForm::LateHelper
        );
        let ty = ctx.var_ty(vid);
        // A `late` field that can hold `null` records whether it was set
        // (`null` is a value), as the CFE lowers it.
        let is_set = (late && !helper && ctx.is_potentially_nullable(&ty))
            .then(|| m.private_sym(ctx, class.library, &format!("_#{cname}#{name}#isSet")));
        fields.push(FieldInfo {
            vid,
            name,
            virtual_,
            helper,
            undefined_init: plain_late == Some(true),
            storage,
            is_set,
            late,
            final_: v.final_ && !trusted,
            init: var.initializer,
            unit: fu,
            ty,
        });
    }
    fields
}

/// The `get`/`set` pairs of the virtual `fields` of `c`, and the checked setters
/// of the plain ones ([`checked_setter_key`]).
fn emit_field_accessors(
    ctx: &Ctx,
    m: &ModState,
    c: ClassId,
    fields: &[FieldInfo],
    natives: &HashSet<String>,
    cw: &mut Writer,
    late_fields: &mut Vec<(String, String, bool)>,
    ext_accessors: &mut Vec<String>,
) {
    let class = ctx.program.class(c);
    for f in fields {
        // The checked setter of a covariant private field stored without a
        // setter of its own ([`checked_setter_key`]).
        if let Some(key) = checked_setter_key(ctx, m, c, f.vid) {
            let vv = ctx.program.variable(f.vid);
            if ctx.filter.is_none()
                || vv
                    .setter
                    .is_some_and(|g| ctx.fn_state(g) != crate::filter::State::Dead)
            {
                let e = FnEmitter::new(ctx, m, f.unit, Some(c), false);
                let sym = m.private_sym(ctx, class.library, &f.name);
                crate::emit_line!(
                    cw,
                    "[{key}](v) {{ {}[_as](v); return this[{sym}] = v; }}",
                    e.rti(&f.ty)
                );
            }
        }
        if !f.virtual_ {
            continue;
        }
        if ctx.filter.is_some() {
            // The field's accessors: live if the implicit getter or setter is live.
            let vv = ctx.program.variable(f.vid);
            let live = |x: Option<FunctionElementId>| {
                x.is_some_and(|g| ctx.fn_state(g) != crate::filter::State::Dead)
            };
            if !live(vv.getter) && !live(vv.setter) {
                continue;
            }
        }
        if f.helper {
            // Production profile: the `get`/`set` pair with `LateError` comes
            // from a *bootstrap* helper (`dart.lateField`, which creates the
            // storage symbol), one call per field after the class
            // (`docs/JS-PRODUCAO-TAMANHO.md` §3.4).
            // The key is the field's storage ([`field_form`]), the one its
            // constructors write.
            if let Some(key) = &f.storage {
                late_fields.push((
                    key.clone(),
                    f.name.clone(),
                    f.final_ && !trusted_write(ctx, f),
                ));
            }
            continue;
        }
        if let Some(sym) = &f.storage {
            // A final field has no setter of its own; the forwarding one
            // keeps an inherited setter reachable. In production it is only
            // written when a superclass or a mixin declares that setter
            // (`DARTFORGE_JSPROD_FINAL_SETTERS=0` writes it always).
            // None beside a setter that the class itself declares.
            let forward_setter = !setter_beside_final_field(ctx, c, &f.name)
                .is_some_and(|s| !ctx.program.function(s).abstract_)
                && (!ctx.production()
                    || dartforge_elements::env_switch!("DARTFORGE_JSPROD_FINAL_SETTERS")
                        .is_some_and(|v| v == "0")
                    || reaches_setter_above(ctx, c, &f.name));
            let key = if f.name.starts_with('_') {
                format!("[{}]", m.private_sym(ctx, class.library, &f.name))
            } else {
                js::prop_key(&crate::body::js_member_name(&f.name))
            };
            // The inherited setter that a final field forwards to does not check
            // the value, and a supertype makes it covariant.
            let forward_check = ctx.setter_stubs().under(ctx, c, &f.name).map(|stub| {
                let e = FnEmitter::new(ctx, m, f.unit, Some(c), false);
                format!("{}[_as](v); ", e.rti(&stub.ty))
            });
            let forward_check = forward_check.as_deref().unwrap_or_default();
            // A covariant field: its setter checks the value against the
            // declared type (`Fields<Object> c = Fields<int>(); c.x = 's'`).
            let covariant_check = if covariant_checked_field(ctx, c, f.vid) {
                let e = FnEmitter::new(ctx, m, f.unit, Some(c), false);
                Some(e.rti(&f.ty))
            } else {
                None
            };
            if f.late {
                m.use_sdk("_internal");
                let mut e = FnEmitter::new(ctx, m, f.unit, Some(c), false);
                let init = f.init.map(|i| {
                    let (js, _) = e.emit_expr(i, Some(&f.ty));
                    let pre = if e.temps.is_empty() {
                        String::new()
                    } else {
                        format!("let {};\n", e.temps.join(", "))
                    };
                    format!("{pre}{}return {};", e.w.out, js.code)
                });
                let is_set = f.is_set.as_ref().map(|set| format!("this[{set}]"));
                let check = covariant_check
                    .as_ref()
                    .map(|r| format!("{r}[_as](v); "))
                    .unwrap_or_default();
                let (get, set) = late_accessors(
                    &format!("this[{sym}]"),
                    is_set.as_deref(),
                    init.as_deref(),
                    f.final_ && !trusted_write(ctx, f),
                    ctx.late_name(&f.name),
                    &check,
                );
                crate::emit_line!(cw, "get {key}() {{");
                for l in get.lines() {
                    cw.line(&format!("  {l}"));
                }
                cw.line("}");
                if f.final_ && f.init.is_some() {
                    // No setter of its own: an inherited one, if any.
                    let sup = if key.starts_with('[') {
                        key.clone()
                    } else {
                        js::prop_access(&crate::body::js_member_name(&f.name))
                    };
                    if forward_setter {
                        crate::emit_line!(cw, "set {key}(v) {{ {forward_check}super{sup} = v; }}");
                    }
                } else {
                    crate::emit_line!(cw, "set {key}(v) {{");
                    for l in set.lines() {
                        cw.line(&format!("  {l}"));
                    }
                    cw.line("}");
                }
            } else {
                crate::emit_line!(cw, "get {key}() {{ return this[{sym}]; }}");
                if f.final_ {
                    // The inherited setter, under the member's own key (for
                    // a private name, `[private name]`, not this class's
                    // storage `[sym]`, which would write this field).
                    if forward_setter {
                        let sup = if key.starts_with('[') {
                            key.clone()
                        } else {
                            js::prop_access(&crate::body::js_member_name(&f.name))
                        };
                        if forward_check.is_empty() {
                            crate::emit_line!(cw, "set {key}(value) {{ super{sup} = value; }}");
                        } else {
                            crate::emit_line!(
                                cw,
                                "set {key}(v) {{ {forward_check}super{sup} = v; }}"
                            );
                        }
                    }
                } else if let Some(check) = &covariant_check {
                    crate::emit_line!(
                        cw,
                        "set {key}(value) {{ {check}[_as](value); this[{sym}] = value; }}"
                    );
                } else {
                    crate::emit_line!(cw, "set {key}(value) {{ this[{sym}] = value; }}");
                }
            }
            if !f.name.starts_with('_') && natives.contains(&f.name) {
                ext_accessors.push(f.name.clone());
            }
        }
    }
}

/// The enum `c` as `E.values` has it, `List<E>`: a generic one instantiated to bounds.
fn raw_enum_type(ctx: &Ctx, c: ClassId) -> Ty {
    ctx.sym("values")
        .and_then(|s| ctx.program.class(c).static_members.get(&s).copied())
        .map(|f| ctx.ty_of(ctx.outline.functions[f.0 as usize].return_type))
        .and_then(|list| list.args().first().cloned())
        .unwrap_or_else(|| Ty::iface(c))
}

/// The `noSuchMethod` forwarders of a class, with the entries of their signatures, and
/// those of the members that the SDK names too.
#[derive(Default)]
struct Forwarders {
    body: Writer,
    methods: Vec<(String, Ty)>,
    defaults: Vec<(String, Vec<Ty>)>,
    getters: Vec<(String, Ty)>,
    setters: Vec<(String, Ty)>,
    ext_methods: Vec<String>,
    ext_accessors: Vec<String>,
}

pub(crate) fn emit_class(ctx: &Ctx, m: &ModState, c: ClassId, w: &mut Writer) {
    let class = ctx.program.class(c);
    let Some(decl) = class.decl else { return };
    let unit = decl.unit;
    let lvar = ctx.libs[class.library.0 as usize].js_var.clone();
    let cname = ctx.class_name(c).to_string();
    let cref = format!("{lvar}.{cname}");
    let is_enum = class.kind == ClassKind::Enum;
    let is_mixin = class.kind == ClassKind::Mixin;
    if class.kind == ClassKind::ExtensionType {
        // Support object with static functions: every member of an erased
        // extension type, and those with a body of an interop one.
        crate::extension_type::emit_extension_type(ctx, m, c, w);
        return;
    }
    if ctx.is_js_class(c) {
        emit_js_interop_class(ctx, m, c, w);
        return;
    }
    let generic = ctx.requires_rti(c);
    let d = ctx.program.unit(unit).ast.decl(decl.decl);
    // The enum values, each with its unit: those of the declaration and then
    // those of the augmentations, in application order (docs/AUGMENTATIONS.md).
    let enum_constants: Vec<(UnitId, &ast::EnumConstant)> = match &d.kind {
        DeclKind::Enum(ed) => {
            let mut v: Vec<(UnitId, &ast::EnumConstant)> =
                ed.constants.iter().map(|k| (unit, k)).collect();
            for a in ctx.program.augmentations.get(&c).into_iter().flatten() {
                if let DeclKind::Enum(ea) = &ctx.program.unit(a.unit).ast.decl(a.decl).kind {
                    v.extend(ea.constants.iter().map(|k| (a.unit, k)));
                }
            }
            v
        }
        _ => vec![],
    };
    // The members of the declaration and of its augmentations
    // (docs/AUGMENTATIONS.md), each with its unit.
    let members: Vec<(UnitId, ast::MemberId)> = match &d.kind {
        DeclKind::Class(_) | DeclKind::Mixin(_) | DeclKind::Enum(_) => {
            crate::own_sdk::class_members(ctx, c)
        }
        _ => vec![],
    };

    // Instance fields.
    let fields = instance_fields(ctx, m, c, None);

    // JS superclass.
    let super_ref = superclass_js(ctx, m, c, w);
    // The name that the calls of its helpers for `super` read them from. A mixin has one
    // in `mixinOn`, and so does a class that is a mixin too, here and there. A local of the
    // program whose name starts with `t$` ends with `$` or a number (`js::ident`,
    // `js::renamed`), and none of these does.
    let mixed_in = !is_mixin && ctx.is_mixed_in(c);
    let home = match (is_mixin, mixed_in) {
        (true, _) => "t$home".to_string(),
        (_, true) => format!("t$home${lvar}${cname}$m"),
        _ => cref.clone(),
    };
    m.super_uses.start(home.clone(), "super");

    // Class body.
    let mut cw = Writer {
        indent: 1,
        ..Writer::default()
    };
    let mut mixin_statics = Writer {
        indent: 1,
        ..Writer::default()
    };
    let mut ext_methods: Vec<String> = Vec::new();
    let mut ext_accessors: Vec<String> = Vec::new();
    // SDK mode: a native class declares its members through the `dartx` symbol
    // and has no `defineExtensionMethods` (`property_model.dart:283`).
    let native_class = crate::own_sdk::is_native_class(ctx, c);
    let natives = if native_class {
        HashSet::default()
    } else {
        native_member_names(ctx, c)
    };
    if let Some(k) = crate::own_sdk::special_constructor(ctx, c) {
        for l in k.lines() {
            cw.line(l);
        }
    }
    if ctx.typed_by_elements(c) {
        cw.line(&FnEmitter::new(ctx, m, unit, None, false).type_of_elements(c));
    }

    // `late` fields through the `dart.lateField` helper (production profile).
    // (key, name, final) — the key is the JS expression of the private name.
    let mut late_fields: Vec<(String, String, bool)> = Vec::new();
    // Getters/setters of virtual fields.
    emit_field_accessors(
        ctx,
        m,
        c,
        &fields,
        &natives,
        &mut cw,
        &mut late_fields,
        &mut ext_accessors,
    );

    // Enum: `_enumToString`.
    if is_enum {
        m.use_sdk("core");
        let name_sym = m.private_sym(ctx, ctx.program.core.expect("core"), "_name");
        let ets = m.private_sym(ctx, ctx.program.core.expect("core"), "_enumToString");
        cw.line(&format!(
            "[{ets}]() {{ return {} + this[{name_sym}]; }}",
            js::string_literal(&format!("{cname}."))
        ));
    }

    // Methods, getters, setters, operators, statics, factories.
    let mut method_sigs: Vec<(String, Ty)> = Vec::new();
    let mut getter_sigs: Vec<(String, Ty)> = Vec::new();
    let mut setter_sigs: Vec<(String, Ty)> = Vec::new();
    let mut static_methods: Vec<String> = Vec::new();
    let mut generic_methods: Vec<(String, Vec<Ty>)> = Vec::new();
    let mut ctors: Vec<(ast::MemberId, ast::Constructor)> = Vec::new();
    let _ = &mut ctors;
    let mut ctor_members: Vec<(UnitId, ast::MemberId)> = Vec::new();
    let mut has_equals = false;
    for &(mu, mid) in &members {
        let ast = &ctx.program.unit(mu).ast;
        let mem = ast.member(mid);
        match &mem.kind {
            MemberKind::Method(fid) => {
                let af = ast.function(*fid);
                let Some(fname) = af.name else { continue };
                let mut name = ctx.name(fname.sym).to_string();
                if af.kind == ast::FunctionKind::Operator
                    && name == "-"
                    && af.parameters.as_ref().is_some_and(|p| p.is_empty())
                {
                    name = "unary-".to_string();
                }
                let key = if af.kind == ast::FunctionKind::Setter {
                    format!("{name}_=")
                } else {
                    name.clone()
                };
                let ksym = ctx.sym(&key);
                let fe = ksym.and_then(|s| {
                    if af.static_ {
                        class.static_members.get(&s)
                    } else {
                        class.instance_members.get(&s)
                    }
                    .copied()
                });
                let Some(feid) = fe else { continue };
                // Member completed by another declaration of the augmentation
                // chain: the effective element is that one's.
                if ctx.program.function(feid).node
                    != (FunctionRef::Function {
                        unit: mu,
                        function: *fid,
                    })
                {
                    continue;
                }
                if matches!(af.body, FunctionBody::Empty) && !af.external {
                    continue; // abstract
                }
                let state = ctx.fn_state(feid);
                if state == crate::filter::State::Dead {
                    continue;
                }
                // SDK mode: a static `external` without a body does not exist in
                // JS (the access is `dart.global.Peer.x`); an instance one only in
                // a native class.
                let native_external = native_class
                    && !af.static_
                    && (af.external || matches!(af.body, FunctionBody::Native(_)));
                if ctx.sdk.is_some()
                    && !native_external
                    && crate::own_sdk::external_without_body(ctx, feid)
                {
                    continue;
                }
                let jsname = js_member_name(&name);
                let e_tmp = FnEmitter::new(ctx, m, mu, Some(c), af.static_);
                let key_js = e_tmp.decl_member_key(c, &name);
                let data = &ctx.outline.functions[feid.0 as usize];
                let fty = ctx.fn_ty(feid);
                let is_generic = !data.type_params.is_empty();
                let head = if af.static_ {
                    let sk = js::prop_key(&static_member_name(&name));
                    match af.kind {
                        ast::FunctionKind::Getter => format!("static get {sk}"),
                        ast::FunctionKind::Setter => format!("static set {sk}"),
                        _ => format!("static {sk}"),
                    }
                } else {
                    match af.kind {
                        ast::FunctionKind::Getter => format!("get {key_js}"),
                        ast::FunctionKind::Setter => format!("set {key_js}"),
                        _ => {
                            if name.starts_with('_') || native_class {
                                key_js.clone()
                            } else {
                                js::prop_key(&jsname)
                            }
                        }
                    }
                };
                // SDK mode: `@JSExportName('Symbol.iterator')` on a member.
                let head = match crate::own_sdk::export_name(ctx, feid) {
                    Some(x) if !af.static_ && x.contains('.') => format!("[{x}]"),
                    Some(x) if !af.static_ => js::prop_key(x),
                    _ => head,
                };
                if state == crate::filter::State::Stub {
                    let r = js::string_literal(&ctx.pruned_label(class.library, Some(c), &name));
                    match af.kind {
                        ast::FunctionKind::Getter => {
                            cw.line(&format!("{head}() {{ return dart_podado({r}); }}"))
                        }
                        ast::FunctionKind::Setter => {
                            cw.line(&format!("{head}(v) {{ dart_podado({r}); }}"))
                        }
                        _ => cw.line(&format!("{head}(...a) {{ return dart_podado({r}); }}")),
                    }
                    continue;
                }
                let (text, _) = if native_external {
                    (
                        crate::own_sdk::native_external_member(ctx, &head, feid, &name, af.kind),
                        crate::body::AsyncKind::None,
                    )
                } else {
                    function_text(ctx, m, feid, Some(&head), Some(c), af.static_, None)
                };
                let text = if name == "==" && !af.static_ {
                    has_equals = true;
                    // `_equals(other)`: checks for null first.
                    text.replacen("{\n", "{\n  if (other == null) return false;\n", 1)
                } else {
                    text
                };
                let text = if name == "==" {
                    fix_equals_param(&text)
                } else {
                    text
                };
                // A `mixin` static goes to the declared class (the shell), not to
                // the `mixinOn` one: that is where `M.f()` finds it.
                let dest = if af.static_ && is_mixin {
                    &mut mixin_statics
                } else {
                    &mut cw
                };
                for line in text.lines() {
                    dest.line(line);
                }
                if af.static_ {
                    if af.kind == ast::FunctionKind::Function {
                        static_methods.push(name.clone());
                    }
                } else {
                    match af.kind {
                        ast::FunctionKind::Getter => {
                            let rt = ctx.ty_of(data.return_type);
                            getter_sigs.push((name.clone(), rt));
                            if natives.contains(&name) {
                                ext_accessors.push(name.clone());
                            }
                        }
                        ast::FunctionKind::Setter => {
                            let pt = data
                                .parameters
                                .first()
                                .map(|p| ctx.ty_of(p.ty))
                                .filter(|_| {
                                    let checks = crate::checks::Checks::of_function(ctx, feid);
                                    !checks.trusts_parameters(ctx)
                                })
                                .unwrap_or(Ty::Dynamic);
                            setter_sigs.push((name.clone(), pt));
                            if natives.contains(&name) {
                                ext_accessors.push(name.clone());
                            }
                        }
                        _ => {
                            method_sigs.push((
                                jsname.clone(),
                                crate::own_sdk::reified_method_type(ctx, c, feid, fty.clone()),
                            ));
                            if is_generic {
                                // Instantiate to bounds: a bound over the
                                // class's parameters is read from the
                                // receiver's instantiation (`_ti`); the
                                // method's own parameters in a bound take
                                // their own defaults.
                                let class_ids: Vec<u32> = ctx.class_params[c.0 as usize]
                                    .iter()
                                    .map(|p| p.id)
                                    .collect();
                                let defaults =
                                    ctx.default_type_arguments(feid, |id| class_ids.contains(&id));
                                generic_methods.push((jsname.clone(), defaults));
                            }
                            if natives.contains(&name) || (name == "==" && !native_class) {
                                ext_methods.push(jsname.clone());
                            }
                        }
                    }
                }
            }
            MemberKind::Constructor(ctor) => {
                let effective = ctx
                    .constructor_symbol(ctor.name)
                    .and_then(|s| class.constructors.get(&s).copied());
                if effective.is_some_and(|f| {
                    ctx.program.function(f).node
                        != (FunctionRef::Constructor {
                            unit: mu,
                            member: mid,
                        })
                }) {
                    continue;
                }
                let state = effective.map_or(crate::filter::State::Live, |f| ctx.fn_state(f));
                if state == crate::filter::State::Dead {
                    continue;
                }
                if ctor.factory && state == crate::filter::State::Stub {
                    let n = ctor
                        .name
                        .map(|n| ctx.name(n.sym).to_string())
                        .unwrap_or("new".into());
                    let r = js::string_literal(&ctx.pruned_label(class.library, Some(c), &n));
                    cw.line(&format!(
                        "static {}(...a) {{ return dart_podado({r}); }}",
                        js::prop_key(&static_member_name(&n))
                    ));
                    static_methods.push(n);
                } else if ctor.factory {
                    emit_factory(ctx, m, c, mu, ctor, mid, &mut cw);
                    static_methods.push(
                        ctor.name
                            .map(|n| ctx.name(n.sym).to_string())
                            .unwrap_or("new".into()),
                    );
                } else {
                    ctor_members.push((mu, mid));
                }
            }
            MemberKind::Field(_) => {}
        }
    }
    let _ = has_equals;

    if declares_js_iterator(ctx, c) {
        cw.line(&format!(
            "[Symbol.iterator]() {{ return new dart.JsIterator(this[{}]); }}",
            m.dartx("iterator")
        ));
    }

    // `noSuchMethod` forwarders in concrete classes with abstract members.
    // Without a `noSuchMethod`, only the throwers of the private members of
    // another library's supertype (`class Foo implements lib.Bar {}`).
    let user_nsm = ctx.has_user_nsm(c);
    // The signature entries of those throwers, with the library of the member.
    let mut throwers: HashMap<String, LibraryId> = HashMap::default();
    // They are members of the class and not of the mixin that it is too: what it does not
    // implement is that of the superclass there. `dart.applyMixin` copies every member of
    // the class, so it has them from one under it.
    let mut under: Option<Forwarders> = None;
    if !class.modifiers.is_abstract()
        && !is_mixin
        && (user_nsm || foreign_private_supertype(ctx, c))
        && ctx.class_level(c) == crate::filter::Level::Instantiated
    {
        m.use_sdk("_internal");
        m.use_sdk("core");
        let mut se = FnEmitter::new(ctx, m, unit, Some(c), false);
        let mut made = Forwarders {
            body: Writer {
                indent: 1,
                ..Writer::default()
            },
            ..Forwarders::default()
        };
        for (name, mk) in ctx.unimplemented_abstract(c).iter().cloned() {
            // A private member forwards only within its own library; one of
            // another library is not accessible here.
            let declaring = match mk {
                crate::ctx::MemberKind::Method(f)
                | crate::ctx::MemberKind::Getter(f)
                | crate::ctx::MemberKind::Setter(f) => Some(ctx.program.function(f).library),
                crate::ctx::MemberKind::Field(_) => None,
            };
            if name == "noSuchMethod" {
                continue;
            }
            let inaccessible = name.starts_with('_') && declaring != Some(class.library);
            if !user_nsm && !inaccessible {
                continue;
            }
            // A concrete superclass of the declaring library that has a member
            // of the name in its interface already forwards it.
            let setter = matches!(mk, crate::ctx::MemberKind::Setter(_));
            if inaccessible
                && let Some(library) = declaring
                && forwarded_by_superclass(ctx, c, &name, setter, library)
            {
                continue;
            }
            // Abstract setter: the forwarder exists only if someone writes;
            // getter and method, if someone reads or calls.
            let live = match mk {
                crate::ctx::MemberKind::Setter(_) => ctx.write_selector(&name),
                _ => ctx.selector_live(&name),
            };
            if !live {
                continue;
            }
            // That of a superclass serves, as in the CFE (`hasValidImplementation`).
            if !inaccessible
                && let crate::ctx::MemberKind::Method(f)
                | crate::ctx::MemberKind::Getter(f)
                | crate::ctx::MemberKind::Setter(f) = mk
                && ctx.forwarder(c, f).class != c
            {
                continue;
            }
            let sym = if matches!(mk, crate::ctx::MemberKind::Setter(_)) {
                m.dart_symbol(ctx, declaring, &format!("{name}="))
            } else {
                m.dart_symbol(ctx, declaring, &name)
            };
            // A private member of another library: a thrower, not a forwarder
            // (the class's `noSuchMethod` cannot see the name).
            if inaccessible && let Some(lib) = declaring {
                let key = format!("[{}]", se.private_sym(lib, &name));
                let throw = |invocation: String| {
                    format!(
                        "return dart.throw(new core.NoSuchMethodError._withInvocation(this, {invocation}));"
                    )
                };
                // Signed under the declaring library's key, so that dynamic
                // accesses find the thrower too (`RAW_SIG_KEY`).
                let raw = format!("{RAW_SIG_KEY}{name}{RAW_SIG_KEY}{key}");
                throwers.insert(raw.clone(), lib);
                match mk {
                    crate::ctx::MemberKind::Method(f) => {
                        made.body.line(&format!(
                            "{key}(...args) {{ {}{} }}",
                            thrower_checks(&mut se, c, f),
                            throw(format!(
                                "new core._Invocation.method({sym}, null, args, null)"
                            ))
                        ));
                        let defaults = forwarder_defaults(ctx, c, f);
                        if !defaults.is_empty() {
                            made.defaults.push((raw.clone(), defaults));
                        }
                        made.methods.push((raw, forwarder_type(ctx, c, f)));
                    }
                    crate::ctx::MemberKind::Getter(_) => {
                        made.body.line(&format!(
                            "get {key}() {{ {} }}",
                            throw(format!("new core._Invocation.getter({sym})"))
                        ));
                        made.getters.push((raw, forwarded_member_type(ctx, c, mk)));
                    }
                    crate::ctx::MemberKind::Setter(_) => {
                        let value = forwarded_member_type(ctx, c, mk);
                        let covariant = se.checks.parameters
                            && !crate::own_sdk::is_top(ctx, &value)
                            && ctx.sym(&name).is_some_and(|s| {
                                crate::own_sdk::overrides_covariant_setter(ctx, c, s, lib)
                            });
                        let check = if covariant {
                            format!("{}[_as](v); ", se.rti(&value))
                        } else {
                            String::new()
                        };
                        made.body.line(&format!(
                            "set {key}(v) {{ {check}{} }}",
                            throw(format!("new core._Invocation.setter({sym}, v)"))
                        ));
                        made.setters.push((raw, value));
                    }
                    crate::ctx::MemberKind::Field(_) => {}
                }
                continue;
            }
            match mk {
                crate::ctx::MemberKind::Method(fid) => {
                    let jsname = js_member_name(&name);
                    let text = nsm_forwarder(ctx, m, c, unit, fid, &sym);
                    made.body
                        .line(&format!("{}{text}", sig_key(&jsname, &se, c)));
                    // The member's type as `c` sees it (`NoSuchMethod<T>
                    // implements Invariant<T>`: `T Function(T)` with `c`'s own
                    // `T`), not with the declaring interface's parameters,
                    // which `c`'s instance cannot evaluate.
                    let seen = forwarder_type(ctx, c, fid);
                    made.methods.push((jsname.clone(), seen));
                    // A generic forwarder's default type arguments (`dart.bind`
                    // and dynamic calls read them).
                    let defaults = forwarder_defaults(ctx, c, fid);
                    if !defaults.is_empty() {
                        made.defaults.push((jsname.clone(), defaults));
                    }
                    if natives.contains(&name) {
                        made.ext_methods.push(jsname);
                    }
                }
                crate::ctx::MemberKind::Getter(fid) => {
                    let ret = forwarded_member_type(ctx, c, crate::ctx::MemberKind::Getter(fid));
                    let checked = forwarder_checks(ctx, c, fid).downcasts;
                    let cast = if matches!(ret, Ty::Dynamic | Ty::Void) {
                        String::new()
                    } else if checked {
                        format!("{}[_as]", se.rti(&ret))
                    } else {
                        unchecked_result(ctx, &ret)
                    };
                    made.body.line(&format!("get {}() {{ return {cast}(dart.noSuchMethod(this, new core._Invocation.getter({sym}))); }}", sig_key(&name, &se, c)));
                    made.getters.push((name.clone(), ret));
                    if natives.contains(&name) {
                        made.ext_accessors.push(name.clone());
                    }
                }
                crate::ctx::MemberKind::Setter(fid) => {
                    let value = forwarded_member_type(ctx, c, crate::ctx::MemberKind::Setter(fid));
                    let checked = forwarder_checks(ctx, c, fid).parameters;
                    let check = if !matches!(value, Ty::Dynamic | Ty::Void) && checked {
                        format!("{}[_as](v); ", se.rti(&value))
                    } else {
                        String::new()
                    };
                    made.body.line(&format!("set {}(v) {{ {check}dart.noSuchMethod(this, new core._Invocation.setter({sym}, v)); }}", sig_key(&name, &se, c)));
                    // Dynamic writes also need signatures for generic types;
                    // the signature emitter evaluates them with this class's
                    // runtime type arguments.
                    made.setters.push((name.clone(), value));
                    // The getter of the name may have no forwarder: nobody
                    // reads it, or the interface has only the setter.
                    if natives.contains(&name) && !made.ext_accessors.contains(&name) {
                        made.ext_accessors.push(name.clone());
                    }
                }
                crate::ctx::MemberKind::Field(_) => {}
            }
        }
        if mixed_in && !ctx.libs[class.library.0 as usize].is_sdk {
            under = Some(made).filter(|made| !made.body.out.is_empty());
        } else {
            cw.push_raw(&made.body.out);
            generic_methods.extend(made.defaults);
            method_sigs.extend(made.methods);
            getter_sigs.extend(made.getters);
            setter_sigs.extend(made.setters);
            ext_methods.extend(made.ext_methods);
            ext_accessors.extend(made.ext_accessors);
        }
    }

    // Setter forwarding stubs: an inherited setter that does not check the
    // value, under a covariant supertype setter; the getter keeps forwarding.
    {
        let se = FnEmitter::new(ctx, m, unit, Some(c), false);
        for stub in ctx.setter_stubs().of(c) {
            let name = ctx.name(stub.name);
            let declared = !name.starts_with('_') || stub.library == class.library;
            // The accessors of the final field check the value themselves.
            if declared && fields.iter().any(|f| f.name == name) {
                continue;
            }
            let (set, get) = setter_stub_accessors(ctx, m, &se, c, stub);
            cw.line(&set);
            let own = declared && getter_sigs.iter().any(|(n, _)| n == name);
            if stub.getter && !own {
                cw.line(&get);
            }
            if natives.contains(name)
                && !ext_accessors.iter().any(|n| n == name)
                && crate::own_sdk::sdk_setter_varies(ctx, c, stub.name)
            {
                ext_accessors.push(name.to_string());
            }
        }
    }

    // Covariance forwarding stubs: an inherited implementation that does not
    // check a parameter this class's interface makes covariant.
    if !is_mixin {
        let mut se = FnEmitter::new(ctx, m, unit, Some(c), false);
        for stub in crate::own_sdk::covariance_stubs(ctx, c, None) {
            if !ctx.selector_live(&stub.name) {
                continue;
            }
            let (jsname, method) = covariance_stub_method(ctx, &mut se, c, &stub);
            // Without code, only the type of the tear-off changes.
            if let Some(method) = method {
                // The symbol of the SDK has the method that checks too.
                if natives.contains(&stub.name) {
                    ext_methods.push(jsname.clone());
                }
                cw.line(&method);
            }
            method_sigs.push((jsname, covariance_stub_type(ctx, stub)));
        }
    }

    // Constructor tear-offs (`C.new == C.new`).
    if !is_mixin {
        for (csym, cfid) in class.constructors() {
            let cf = ctx.program.function(cfid);
            let cn = ctx.name(csym);
            let jsname = if cn.is_empty() {
                "new".to_string()
            } else {
                static_member_name(cn)
            };
            // With its own type parameters the static tear-off does not exist
            // (the value is built at the use site, with the arguments).
            if !ctx.class_params[c.0 as usize].is_empty() || !ctx.tearoff_live(cfid) {
                continue;
            }
            let mut args = String::from("...args");
            if generic {
                let e = FnEmitter::new(ctx, m, unit, Some(c), true);
                args = format!("{}, ...args", e.rti(&ctx.this_ty_default(c)));
            }
            let call = if cf.factory {
                format!("{cref}.{jsname}({args})")
            } else {
                format!("new {cref}.{jsname}({args})")
            };
            let e = FnEmitter::new(ctx, m, unit, Some(c), true);
            let checks = e.tear_off_checks(&ctx.fn_ty(cfid), &[], &|i| format!("args[{i}]"));
            cw.line(&format!(
                "static [{}](...args) {{ {checks}return {call}; }}",
                js::string_literal(&format!("_#{jsname}#tearOff"))
            ));
        }
    }

    // Getter only (or setter only) overriding an inherited field/accessor: emits the missing half.
    // An enum's superclass is `_Enum` (`index`), which the model leaves out.
    {
        let superclass = class
            .supertype_class
            .or(if is_enum { ctx.underscore_enum } else { None });
        // The other half of the accessor `entry` of a signature: written only
        // when the prototype chain above has it.
        let half = |entry: &str, setter: bool, below: bool| {
            // A private member of another library ([`RAW_SIG_KEY`]) is looked up
            // as that library names it.
            let foreign = entry
                .strip_prefix(RAW_SIG_KEY)
                .and_then(|rest| rest.split_once(RAW_SIG_KEY));
            let (name, library) = match foreign {
                Some((name, _)) => (name, throwers.get(entry).copied()?),
                None => (entry, class.library),
            };
            // A setter written above, with its check.
            if setter
                && foreign.is_some()
                && (ctx.setter_stubs().of(c).iter())
                    .any(|stub| stub.library == library && ctx.name(stub.name) == name)
            {
                return None;
            }
            let declared = |k: ClassId| {
                ctx.lookup_member(&ctx.this_ty(k), name, setter, library)
                    .is_some()
            };
            if !below
                && !superclass.is_some_and(declared)
                && !ctx.mixins_of(c).into_iter().any(declared)
            {
                return None;
            }
            let (key, access) = match foreign {
                Some((_, key)) => (key.to_string(), key.to_string()),
                None if name.starts_with('_') => {
                    let key = format!("[{}]", m.private_sym(ctx, library, name));
                    (key.clone(), key)
                }
                // A class of the browser or of typed data has a symbol for each member.
                None if native_class => {
                    let key = crate::own_sdk::native_key(m, name);
                    (key.clone(), key)
                }
                None => {
                    let name = crate::body::js_member_name(name);
                    (js::prop_key(&name), js::prop_access(&name))
                }
            };
            Some(if setter {
                format!("set {key}(value) {{ super{access} = value; }}")
            } else {
                format!("get {key}() {{ return super{access}; }}")
            })
        };
        let mut extra: Vec<String> = Vec::new();
        for (n, _) in &getter_sigs {
            if setter_sigs.iter().any(|(m, _)| m == n) || fields.iter().any(|f| f.name == *n) {
                continue;
            }
            // Written above, with its check.
            if ctx.setter_stubs().under(ctx, c, n).is_some() {
                continue;
            }
            let below = (under.as_ref()).is_some_and(|u| u.setters.iter().any(|(m, _)| m == n));
            extra.extend(half(n, true, below));
        }
        for (n, _) in &setter_sigs {
            if getter_sigs.iter().any(|(m, _)| m == n) || fields.iter().any(|f| f.name == *n) {
                continue;
            }
            let below = (under.as_ref()).is_some_and(|u| u.getters.iter().any(|(m, _)| m == n));
            extra.extend(half(n, false, below));
        }
        for x in extra {
            cw.line(&x);
        }
        if let Some(under) = &mut under {
            let only = |these: &[(String, Ty)], others: &[(String, Ty)], setter: bool| {
                let alone = these
                    .iter()
                    .filter(|(n, _)| others.iter().all(|(m, _)| m != n));
                alone
                    .filter_map(|(n, _)| half(n, setter, false))
                    .collect::<Vec<_>>()
            };
            let halves = [
                only(&under.getters, &under.setters, true),
                only(&under.setters, &under.getters, false),
            ];
            for x in halves.iter().flatten() {
                under.body.line(x);
            }
        }
    }

    let mut inherited_native_aliases = HashSet::default();
    let mut inherited_native_method_signatures = HashSet::default();
    if !native_class && !is_mixin {
        for ((name, setter), fid) in inherited_native_members(ctx, c, &natives) {
            if ctx.fn_state(fid) == crate::filter::State::Dead {
                continue;
            }
            let f = ctx.program.function(fid);
            let Some(owner) = f.class else { continue };
            let Some(kind) = ctx.declared_member(owner, &name, setter) else {
                continue;
            };
            inherited_native_aliases.insert(name.clone());
            let mut ty = forwarded_member_type(ctx, c, kind);
            if let crate::ctx::MemberKind::Method(f) = kind {
                // The inherited method checks them, or the one that the class has over it.
                let params = crate::own_sdk::ast_params(ctx, f);
                for (i, _) in covariant_parameters(ctx, c, f) {
                    if let Some(t) = parameter_type(ctx, &mut ty, i, &params[i]) {
                        *t = ctx.t_object_q();
                    }
                }
                let jsname = js_member_name(&name);
                ext_methods.push(jsname.clone());
                inherited_native_method_signatures.insert(jsname.clone());
                if let Ty::Fn { type_params, .. } = &ty
                    && !type_params.is_empty()
                {
                    let defaults = ctx.default_arguments(type_params, |_| true);
                    generic_methods.push((jsname.clone(), defaults));
                }
                method_sigs.push((jsname, ty));
            } else {
                ext_accessors.push(name.clone());
                if setter {
                    setter_sigs.push((name, ty));
                } else {
                    getter_sigs.push((name, ty));
                }
            }
        }
    }

    // Class declaration.
    let (text, helpers) = m.super_uses.finish(std::mem::take(&mut cw.out), "  ");
    cw.out = text + &helpers;
    let helpers = !helpers.is_empty();
    ext_methods.sort();
    ext_methods.dedup();
    ext_accessors.sort();
    ext_accessors.dedup();
    // Mixin with native interface members: the `defineExtension*` calls go
    // inside `mixinOn`, on the class of each application — that is the one that
    // enters the prototype chain (`compiler.dart:1236-1248`). That class has a name
    // there, which the calls of its helpers for `super` use too.
    let ext_in_mixin =
        is_mixin && (helpers || !ext_methods.is_empty() || !ext_accessors.is_empty());
    // The class expression's own name: a JS reserved word gets a `$`.
    let cid = js::ident(&cname);
    let forwarders = under.map(|under| {
        // As the name of `home`, above.
        let name = format!("t$forwarders${lvar}${cname}$m");
        crate::emit_line!(w, "const {name} = class {name} extends {super_ref} {{");
        w.push_raw(&under.body.out);
        w.line("};");
        for (names, define) in [
            (&under.ext_methods, "Methods"),
            (&under.ext_accessors, "Accessors"),
        ] {
            if !names.is_empty() {
                let names: Vec<String> = names.iter().map(|n| js::string_literal(n)).collect();
                let names = names.join(", ");
                crate::emit_line!(w, "dart.defineExtension{define}({name}, [{names}]);");
            }
        }
        (name, under)
    });
    let super_ref = match &forwarders {
        Some((name, _)) => name.clone(),
        None => super_ref,
    };
    // That of the class of an application, inside `mixinOn`.
    let applied = match helpers {
        true => home,
        false => format!("{cid}$m"),
    };
    let head = if ext_in_mixin {
        format!(
            "{cref} = class {cid} extends core.Object {{{shell}}};\n{cref}[dart.mixinOn] = {cid}$mixin_super => {{\nconst {applied} = class {cid} extends {cid}$mixin_super {{",
            shell = mixin_shell(&mixin_statics)
        )
    } else if is_mixin {
        format!(
            "{cref} = class {cid} extends core.Object {{{}}};\n{cref}[dart.mixinOn] = {}$mixin_super => class {cid} extends {}$mixin_super {{",
            mixin_shell(&mixin_statics),
            cid,
            cid
        )
    } else if ctx.sdk.is_some() && Some(c) == ctx.object {
        // SDK mode: `Object` has no superclass (`compiler.dart:1257-1259`).
        format!("{cref} = class {cid} {{")
    } else if ctx.sdk.is_some() && mentions_free_name(&cw.out, &cname) {
        // SDK mode: the name of the class expression would shadow, in the body,
        // the global with the same name that a `JS()` *template* references —
        // `new ResizeObserver(#)` in the `_create_1` of `html.ResizeObserver`.
        // DDC renames the class's temporary identifier (`ResizeObserver$`).
        format!("{cref} = class {cid}$ extends {super_ref} {{")
    } else {
        format!("{cref} = class {cid} extends {super_ref} {{")
    };
    m.use_sdk("core");
    w.line(&head);
    w.push_raw(&cw.out);
    w.line("};");
    if mixed_in && helpers {
        w.line(&format!("const {applied} = {cref};"));
    }
    // A class (not a `mixin`) that some class applies as a mixin and whose
    // members use `super` (`class B { toString() => 'B(${super.toString()})'; }`
    // in a 2.19 library, `class D extends R with B`): `applyMixin` copies the
    // methods with their `super` bound to `B`'s own superclass, so the
    // application also gets a `mixinOn` class with the same members, whose
    // `super` is the application's superclass (`mixin/super_2`).
    if !is_mixin
        && !ext_in_mixin
        && ctx.is_mixed_in(c)
        && (cw.out.contains("super[") || cw.out.contains("super."))
    {
        w.line(&format!(
            "{cref}[dart.mixinOn] = {cid}$mixin_super => {{\nconst {applied} = class {cid} extends {cid}$mixin_super {{"
        ));
        w.push_raw(&cw.out);
        w.line("};");
        // The native interface aliases (`[$toString]`…) of the copy, as the
        // `mixin` case does: otherwise `applyMixin` keeps those of `B`
        // itself, whose `super` is `B`'s superclass.
        if !ext_methods.is_empty() {
            let items: Vec<String> = ext_methods.iter().map(|n| js::string_literal(n)).collect();
            w.line(&format!(
                "dart.defineExtensionMethods({applied}, [{}]);",
                items.join(", ")
            ));
        }
        if !ext_accessors.is_empty() {
            let items: Vec<String> = ext_accessors
                .iter()
                .map(|n| js::string_literal(n))
                .collect();
            w.line(&format!(
                "dart.defineExtensionAccessors({applied}, [{}]);",
                items.join(", ")
            ));
        }
        w.line(&format!("return {applied};\n}};"));
    }
    // One call per class: `dart.lateFields(C.prototype, {finals}, {others})`,
    // with the key as a property of the object literal (`_x$1c: "_x"`, which
    // property renaming shortens together with the `this._x$1c` accesses) or
    // computed (`[sym]: "_x"`, in the SDK).
    // Production without the names, every key a plain property: the keys as
    // one *string* each, `"_a$1c _b$1c"` (`dart.lateFields` splits it; the
    // minifier renames and sorts the words, `emit_js_production`'s
    // `rewrite_late_fields`). `DARTFORGE_JSPROD_LATE_STRING=0` keeps the
    // objects.
    let as_strings = ctx.production()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_STRING").is_none_or(|v| v != "0")
        && late_fields.iter().all(|(k, n, _)| {
            ctx.late_name(n).is_empty()
                && k.strip_prefix('"')
                    .and_then(|x| x.strip_suffix('"'))
                    .is_some_and(js::is_js_ident)
        });
    if !late_fields.is_empty() && as_strings {
        let words = |fin: bool| -> String {
            let items: Vec<&str> = late_fields
                .iter()
                .filter(|t| t.2 == fin)
                .filter_map(|(k, _, _)| k.strip_prefix('"').and_then(|x| x.strip_suffix('"')))
                .collect();
            js::string_literal(&items.join(" "))
        };
        w.line(&format!(
            "dart.lateFields({cref}.prototype, {}, {});",
            words(true),
            words(false)
        ));
    } else if !late_fields.is_empty() {
        let object = |fin: bool| -> String {
            let items: Vec<String> = late_fields
                .iter()
                .filter(|t| t.2 == fin)
                .map(|(k, n, _)| {
                    let key = match k.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
                        Some(x) if js::is_js_ident(x) => x.to_string(),
                        _ => format!("[{k}]"),
                    };
                    // Without the names (`Ctx::late_name`) the value is `0`,
                    // which `dart.lateFields` reads as `""`.
                    let n = ctx.late_name(n);
                    if n.is_empty() {
                        format!("{key}: 0")
                    } else {
                        format!("{key}: {}", js::string_literal(n))
                    }
                })
                .collect();
            format!("{{{}}}", items.join(", "))
        };
        w.line(&format!(
            "dart.lateFields({cref}.prototype, {}, {});",
            object(true),
            object(false)
        ));
    }
    if ext_in_mixin {
        if !ext_methods.is_empty() {
            let items: Vec<String> = ext_methods.iter().map(|n| js::string_literal(n)).collect();
            w.line(&format!(
                "dart.defineExtensionMethods({applied}, [{}]);",
                items.join(", ")
            ));
        }
        if !ext_accessors.is_empty() {
            let items: Vec<String> = ext_accessors
                .iter()
                .map(|n| js::string_literal(n))
                .collect();
            w.line(&format!(
                "dart.defineExtensionAccessors({applied}, [{}]);",
                items.join(", ")
            ));
        }
        w.line(&format!("return {applied};\n}};"));
        ext_methods.clear();
        ext_accessors.clear();
    }

    // Generative constructors.
    let has_synthetic = class
        .constructors
        .values()
        .any(|f| ctx.program.function(*f).kind == FunctionKind::SyntheticConstructor);
    // With a filter: the synthetic one lives by its element; without an element
    // (an application of no mixin) or for an enum, by the instantiated class.
    let synthetic_state = if ctx.filter.is_none() {
        crate::filter::State::Live
    } else {
        let by_class = if ctx.class_level(c) == crate::filter::Level::Instantiated {
            crate::filter::State::Live
        } else {
            crate::filter::State::Dead
        };
        match class
            .constructors
            .values()
            .find(|f| ctx.program.function(**f).kind == FunctionKind::SyntheticConstructor)
        {
            Some(f) if !is_enum => ctx.fn_state(*f),
            _ => by_class,
        }
    };
    if ctor_members.is_empty()
        && !is_mixin
        && (has_synthetic || class.constructors.is_empty() || is_enum)
        && synthetic_state == crate::filter::State::Stub
    {
        let r = js::string_literal(&ctx.pruned_label(class.library, Some(c), "new"));
        crate::emit_line!(
            w,
            "({cref}.new = function(...a) {{ dart_podado({r}); }}).prototype = {cref}.prototype;"
        );
    } else if ctor_members.is_empty()
        && !is_mixin
        && is_mixin_application(ctx, c)
        && !ctx.mixins_of(c).is_empty()
    {
        // `class C = S with M;`: a forwarding constructor for each generative
        // constructor of `S`, with the same arguments (without it the SDK's
        // `_AsyncStreamController = _StreamController with …` lost its
        // `onListen`).
        let sup = ctx.superclass_of(c);
        let s_generic = sup.is_some_and(|s| ctx.requires_rti(s));
        let tmp = FnEmitter::new(ctx, m, unit, None, true);
        let base = mixin_base_ref(
            ctx,
            c,
            &sup.map(|s| tmp.class_ref(s))
                .unwrap_or_else(|| "core.Object".to_string()),
        );
        let mut names = sup
            .map(|s| {
                // The superclass may be an application too: it has what it forwards.
                let declares = ctx.program.constructors_class(s).unwrap_or(s);
                forwarded_constructor_names(ctx, declares)
            })
            .unwrap_or_default();
        if names.is_empty() {
            names.push("new");
        }
        for name in names {
            let n = static_member_name(name);
            let (params, call) = match (generic, s_generic) {
                (true, true) => (
                    "_ti, ...args",
                    format!("{base}.{n}.call(this, _ti, ...args);"),
                ),
                (true, false) => ("_ti, ...args", format!("{base}.{n}.apply(this, args);")),
                (false, true) => ("...args", format!("{base}.{n}.call(this, null, ...args);")),
                (false, false) => ("...args", format!("{base}.{n}.apply(this, args);")),
            };
            let ti = if generic {
                "this.$ti = this.$ti || _ti || dart.getReifiedType(this); "
            } else {
                ""
            };
            let text = format!("function({params}) {{ {ti}{call} }}");
            w.line(&constructor_assignment(ctx, c, &cref, name, &n, &text));
        }
    } else if ctor_members.is_empty()
        && !is_mixin
        && (has_synthetic || class.constructors.is_empty() || is_enum)
        && synthetic_state == crate::filter::State::Live
    {
        // Synthetic constructor.
        let jsname = "new";
        let mut body = Writer {
            indent: 1,
            ..Writer::default()
        };
        if generic {
            body.line("this.$ti = this.$ti || _ti || dart.getReifiedType(this);");
        }
        emit_field_inits(ctx, m, c, &fields, &HashSet::default(), &mut body);
        if is_enum {
            let base = mixin_base_ref(ctx, c, "core._Enum");
            crate::emit_line!(body, "{base}.new.call(this, t$index, t$name);");
        } else {
            emit_super_call_default(ctx, m, c, &mut body);
        }
        let params = if is_enum && generic {
            "t$index, t$name, _ti".to_string()
        } else if is_enum {
            "t$index, t$name".to_string()
        } else if generic {
            "_ti".to_string()
        } else {
            String::new()
        };
        crate::emit_line!(w, "({cref}.{jsname} = function({params}) {{");
        w.push_raw(&body.out);
        crate::emit_line!(w, "}}).prototype = {cref}.prototype;");
    }
    for (mu, mid) in ctor_members {
        let mem = ctx.program.unit(mu).ast.member(mid);
        let MemberKind::Constructor(ctor) = &mem.kind else {
            continue;
        };
        let name = ctor.name.map_or("new", |n| ctx.name(n.sym));
        let jsname = static_member_name(name);
        let state = ctx
            .constructor_symbol(ctor.name)
            .and_then(|s| class.constructors.get(&s).copied())
            .map_or(crate::filter::State::Live, |f| ctx.fn_state(f));
        let text = if state == crate::filter::State::Stub {
            let r = js::string_literal(&ctx.pruned_label(class.library, Some(c), &jsname));
            format!("function(...a) {{ dart_podado({r}); }}")
        } else {
            emit_constructor(ctx, m, c, mu, ctor, &fields, generic, is_enum)
        };
        w.line(&constructor_assignment(ctx, c, &cref, name, &jsname, &text));
    }
    // A plain class extending `Object` can be mixed in by a library before
    // 3.0; its field initializers then run through the application too. With
    // the whole program known (production), only the classes actually mixed in.
    // A class that declares a generative constructor (a primary one included)
    // cannot be mixed in, though one with only factories can, and its field
    // initializers may read the primary constructor's parameters, which only
    // its constructor has in scope.
    let declares_constructor = class
        .constructors
        .values()
        .map(|f| ctx.program.function(*f))
        .any(|f| !f.factory && !matches!(f.node, FunctionRef::None))
        || class.decl.is_some_and(|d| {
            matches!(&ctx.program.unit(d.unit).ast.decl(d.decl).kind,
                DeclKind::Class(k) if k.primary_constructor.is_some())
        });
    let legacy_mixin = class.kind == ClassKind::Class
        && class.supertype_class == ctx.object
        && class.mixin_classes.is_empty()
        && !declares_constructor
        && !fields.is_empty()
        && (!ctx.production() || ctx.is_mixed_in(c));
    if is_mixin || class.modifiers.mixin || legacy_mixin {
        let mut body = Writer {
            indent: 1,
            ..Writer::default()
        };
        emit_field_inits(ctx, m, c, &fields, &HashSet::default(), &mut body);
        crate::emit_line!(w, "({cref}[dart.mixinNew] = function() {{");
        w.push_raw(&body.out);
        crate::emit_line!(w, "}}).prototype = {cref}.prototype;");
    }

    // rti resources: the class itself and the implemented interfaces (transitively).
    let mut recipes: Vec<String> = vec![ctx.class_recipe(c)];
    let mut iseen: HashSet<u32> = HashSet::default();
    let mut iqueue: Vec<ClassId> = ctx.interfaces_of(c);
    if is_mixin {
        iqueue.extend(class.on_classes.iter().copied());
    }
    while let Some(i) = iqueue.pop() {
        if Some(i) == ctx.object || !iseen.insert(i.0) {
            continue;
        }
        recipes.push(ctx.class_recipe(i));
        let ic = ctx.program.class(i);
        iqueue.extend(ic.interface_classes.iter().copied());
        if let Some(s) = ic.supertype_class {
            iqueue.push(s);
        }
        iqueue.extend(ic.mixin_classes.iter().copied());
    }
    let recipes_js: Vec<String> = recipes.iter().map(|r| js::string_literal(r)).collect();
    // A class no instance has in its prototype chain needs neither its recipe
    // nor its tags, unless the runtime copies them at load time: a mixin
    // (`applyMixin`), `Object` and a native peer (`registerExtension`).
    let copied = is_mixin
        || class.modifiers.mixin
        || legacy_mixin
        || Some(c) == ctx.object
        || ctx.is_mixed_in(c)
        || ctx
            .sdk
            .as_ref()
            .is_some_and(|s| s.peers.get(&c).is_some_and(|t| !t.is_empty()));
    if ctx.filter.is_none_or(|f| f.rti_live())
        && (copied || ctx.filter.is_none_or(|f| f.rti_resources(c)))
    {
        w.line(&format!(
            "dart.addRtiResources({cref}, [{}]);",
            recipes_js.join(", ")
        ));
    }

    // Signatures.
    let mut se = FnEmitter::new(ctx, m, unit, Some(c), false);
    se.sig_mode = true;
    // SDK mode: the base of `Object`'s signatures is an empty object
    // (`compiler.dart:1568-1572`).
    let base_sig = |cref: &str, kind: &str| {
        if ctx.sdk.is_some() && Some(c) == ctx.object {
            "Object.create(null)".to_string()
        } else {
            format!("dart.{kind}(Object.getPrototypeOf({cref}))")
        }
    };
    // SDK mode: the object literal with `__proto__` (DDC's form,
    // `compiler.dart:1568-1590`) instead of `Object.setPrototypeOf`.
    let sig = |cref: &str, items: &[String], kind: &str| -> String {
        if ctx.sdk.is_some() {
            let base = if Some(c) == ctx.object {
                "null".to_string()
            } else {
                format!("dart.{kind}({cref}.__proto__)")
            };
            format!("() => ({{__proto__: {base}, {}}})", items.join(", "))
        } else {
            format!(
                "() => Object.setPrototypeOf({{{}}}, {})",
                items.join(", "),
                base_sig(cref, kind)
            )
        }
    };
    // A native interface member of a Dart class also shows up under the `dartx` key
    // (`compiler.dart:1702-1720`), which is the one that a tear-off or a dynamic call
    // through the symbol looks for: without it, it finds the signature of a superclass.
    let with_dartx = |items: &mut Vec<String>, n: &str, value: &str| {
        if !native_class && natives.contains(n) && symbol_signature_read(ctx, c, n) {
            items.push(format!("{}: {value}", crate::own_sdk::native_key(m, n)));
        }
    };
    // Production profile: only the entries that dynamic dispatch and the
    // *tear-off* read (`Liveness::signature`); without a filter, all of them.
    // Newly bridged native-interface aliases require their actual substituted
    // signature: retaining only an older superclass signature loses generic
    // function information during dynamic calls of the bound method.
    // Production profile: a bridged alias is read like any other entry, by
    // dynamic dispatch or a tear-off of its name
    // (`DARTFORGE_JSPROD_ALIAS_SIGNATURES=0` keeps them all).
    let keep_aliases = !ctx.production()
        || dartforge_elements::env_switch!("DARTFORGE_JSPROD_ALIAS_SIGNATURES")
            .is_some_and(|v| v == "0");
    let alias_method = |n: &str| keep_aliases && inherited_native_method_signatures.contains(n);
    let alias_accessor = |n: &str| keep_aliases && inherited_native_aliases.contains(n);
    method_sigs.retain(|(n, _)| ctx.signature_live(signature_name(n)) || alias_method(n));
    generic_methods.retain(|(n, _)| ctx.signature_live(signature_name(n)) || alias_method(n));
    // Late fields and virtual private fields use a separate storage key.
    // Dynamic accesses need the accessor's public/library-private key too.
    for f in fields
        .iter()
        .filter(|f| (f.late || f.name.starts_with('_')) && f.virtual_ && !f.helper)
    {
        getter_sigs.push((f.name.clone(), f.ty.clone()));
        if !f.final_ || (f.late && f.init.is_none()) {
            setter_sigs.push((f.name.clone(), written_type(ctx, f.vid, &f.ty)));
        }
    }
    // A final field that overrides an assignable member keeps the inherited
    // setter (the forwarding one above). Its field entry says `isFinal`, and
    // `dput` reads the setter entries before the field entries: without an
    // entry under the setter's own type a dynamic write
    // (`dynamic b = B(); b.x = 5`) is a `NoSuchMethodError`. A setter that
    // the class declares itself already has its entry.
    for f in fields.iter().filter(|f| {
        f.final_
            && f.virtual_
            && !f.helper
            && !(f.late && f.init.is_none())
            && ctx.declared_member(c, &f.name, true).is_none()
    }) {
        if let Some(ty) = inherited_setter_ty(ctx, c, None, class.library, &f.name) {
            setter_sigs.push((f.name.clone(), ty));
        }
    }
    // The same for a final field of an applied mixin (`mixin MF on A { final
    // int x = 2; }`, `class C extends A with MF {}`): the setter is the one
    // below that mixin in `c`'s chain, so the entry goes in `c`'s signature.
    // A member of the same name in `c` or in a later mixin hides the field,
    // and a setter the mixin declares already has the mixin's own entry. A
    // private field of a mixin from another library is left out: its key
    // belongs to that library.
    let mixins = ctx.mixins_of(c);
    for (i, &mx) in mixins.iter().enumerate() {
        let mx_lib = ctx.program.class(mx).library;
        for &vid in ctx.program.class(mx).fields.iter() {
            let var = ctx.program.variable(vid);
            if var.static_ || !var.final_ || (var.late && !field_has_initializer(ctx, vid)) {
                continue;
            }
            let name = ctx.name(var.name);
            if (name.starts_with('_') && mx_lib != class.library)
                || ctx.declared_member(mx, name, true).is_some()
            {
                continue;
            }
            // A private name of another library is another member: it does
            // not hide this one.
            let hidden = |k: ClassId| {
                (!name.starts_with('_') || ctx.program.class(k).library == mx_lib)
                    && (ctx.declared_member(k, name, false).is_some()
                        || ctx.declared_member(k, name, true).is_some())
            };
            if hidden(c) || mixins[i + 1..].iter().any(|&later| hidden(later)) {
                continue;
            }
            if let Some(ty) = inherited_setter_ty(ctx, c, Some(i), mx_lib, name) {
                setter_sigs.push((name.to_string(), ty));
            }
        }
    }
    getter_sigs.retain(|(n, _)| ctx.signature_live(signature_name(n)) || alias_accessor(n));
    setter_sigs.retain(|(n, _)| ctx.signature_live(signature_name(n)) || alias_accessor(n));
    let fields_sig: Vec<&FieldInfo> = fields
        .iter()
        .filter(|f| ctx.signature_live(&f.name))
        .collect();
    let sig_value = |code: String| signature_value(ctx, code);
    // `dart.bind` looks up the signature and its defaults with the same key.
    let method_entry = |items: &mut Vec<String>, n: &str, value: String| {
        items.push(format!("{}: {value}", sig_key(n, &se, c)));
        let dart_n = match n {
            "_equals" => "==",
            "_get" => "[]",
            "_set" => "[]=",
            "_negate" => "unary-",
            x => x,
        };
        with_dartx(items, dart_n, &value);
    };
    let own = (
        cref.clone(),
        method_sigs,
        generic_methods,
        getter_sigs,
        setter_sigs,
    );
    let below = forwarders.map(|(name, mut made)| {
        let live = |n: &str| ctx.signature_live(signature_name(n));
        made.methods.retain(|(n, _)| live(n));
        made.defaults.retain(|(n, _)| live(n));
        made.getters.retain(|(n, _)| live(n));
        made.setters.retain(|(n, _)| live(n));
        (
            name,
            made.methods,
            made.defaults,
            made.getters,
            made.setters,
        )
    });
    // `dart.applyMixin` takes the entries that the class has of its own, or else those that
    // it inherits: with forwarders, the class has its own, also when they are none.
    let [no_methods, no_defaults, no_getters, no_setters] =
        below.as_ref().map_or([true; 4], |made| {
            let (_, methods, defaults, getters, setters) = made;
            [
                methods.is_empty(),
                defaults.is_empty(),
                getters.is_empty(),
                setters.is_empty(),
            ]
        });
    for (cref, methods, defaults, getters, setters) in below.into_iter().chain([own]) {
        if !(methods.is_empty() && no_methods) {
            let mut items: Vec<String> = Vec::new();
            for (n, t) in &methods {
                method_entry(&mut items, n, sig_value(se.rti(t)));
            }
            w.line(&format!(
                "dart.setMethodSignature({cref}, {});",
                sig(&cref, &items, "getMethods")
            ));
        }
        if !(defaults.is_empty() && no_defaults) {
            let mut items = Vec::new();
            for (n, ds) in &defaults {
                let types = ds.iter().map(|d| se.rti(d)).collect::<Vec<_>>().join(", ");
                method_entry(&mut items, n, sig_value(format!("[{types}]")));
            }
            w.line(&format!(
                "dart.setMethodsDefaultTypeArgSignature({cref}, {});",
                sig(&cref, &items, "getMethodsDefaultTypeArgs")
            ));
        }
        if !(getters.is_empty() && no_getters) {
            let mut items: Vec<String> = Vec::new();
            for (n, t) in &getters {
                let value = sig_value(se.rti(t));
                items.push(format!("{}: {value}", sig_key(n, &se, c)));
                with_dartx(&mut items, n, &value);
            }
            w.line(&format!(
                "dart.setGetterSignature({cref}, {});",
                sig(&cref, &items, "getGetters")
            ));
        }
        if !(setters.is_empty() && no_setters) {
            let mut items: Vec<String> = Vec::new();
            for (n, t) in &setters {
                let value = sig_value(se.rti(t));
                items.push(format!("{}: {value}", sig_key(n, &se, c)));
                with_dartx(&mut items, n, &value);
            }
            w.line(&format!(
                "dart.setSetterSignature({cref}, {});",
                sig(&cref, &items, "getSetters")
            ));
        }
    }
    // Production profile: only the statics that dynamic dispatch reads
    // (`dload`/`dsend` on a `Type`), like the instance signatures.
    static_methods.retain(|n| ctx.signature_live(n));
    if !static_methods.is_empty() {
        let items: Vec<String> = static_methods
            .iter()
            .map(|n| js::string_literal(&static_member_name(n)))
            .collect();
        w.line(&format!(
            "dart.setStaticMethodSignature({cref}, () => [{}]);",
            items.join(", ")
        ));
    }
    let lib_uri = js::string_literal(&ctx.program.library(class.library).uri);
    if crate::own_sdk::needs_library_uri(ctx, c) {
        crate::emit_line!(w, "dart.setLibraryUri({cref}, {lib_uri});");
    }
    if !fields_sig.is_empty() {
        let items: Vec<String> = fields_sig
            .iter()
            .map(|f| {
                let key = match &f.storage {
                    Some(s) if f.helper || f.name.starts_with('_') || f.late => format!("[{s}]"),
                    _ => js::prop_key(&crate::body::js_member_name(&f.name)),
                };
                let ty = written_type(ctx, f.vid, &f.ty);
                let ty = if f.late { ty.with_nullable(true) } else { ty };
                let final_ = f.final_ && !f.late;
                if ctx.production() {
                    // Production profile: `isConst` is only read by the
                    // debugger, and a missing `isFinal` reads as `false`.
                    let fin = if final_ { ", isFinal: true" } else { "" };
                    format!("{key}: {{type: {}{fin}}}", sig_value(se.rti(&ty)))
                } else {
                    format!(
                        "{key}: {{type: _ti => {}, isConst: false, isFinal: {final_}}}",
                        se.rti(&ty)
                    )
                }
            })
            .collect();
        w.line(&format!(
            "dart.setFieldSignature({cref}, {});",
            sig(&cref, &items, "getFields")
        ));
    }
    // The constants (and `values`) that the closed world keeps: an enum
    // constant lives one by one, only when read (`dartforge_world`).
    let enum_constant_live = |ec: &ast::EnumConstant| {
        class
            .enum_constants
            .iter()
            .find(|v| ctx.program.variable(**v).name == ec.name.sym)
            .is_none_or(|v| ctx.var_state(*v) != crate::filter::State::Dead)
    };
    let enum_values_live = ctx
        .sym("values")
        .and_then(|s| class.static_members.get(&s))
        .is_none_or(|f| ctx.fn_state(*f) != crate::filter::State::Dead);
    // Statics: fields.
    let static_fields: Vec<VariableId> = class
        .fields
        .iter()
        .copied()
        .filter(|v| {
            ctx.program.variable(*v).static_ && ctx.var_state(*v) != crate::filter::State::Dead
        })
        .collect();
    let mut static_names: Vec<String> = static_fields
        .iter()
        .map(|v| ctx.name(ctx.program.variable(*v).name).to_string())
        .collect();
    if is_enum {
        if enum_values_live {
            static_names.insert(0, "values".into());
        }
        for (_, ec) in enum_constants
            .iter()
            .filter(|(_, ec)| enum_constant_live(ec))
        {
            static_names.push(ctx.name(ec.name.sym).to_string());
        }
    }
    static_names.retain(|n| ctx.signature_live(n));
    if !static_names.is_empty() {
        let items: Vec<String> = static_names
            .iter()
            .map(|n| js::string_literal(&static_member_name(n)))
            .collect();
        w.line(&format!(
            "dart.setStaticFieldSignature({cref}, () => [{}]);",
            items.join(", ")
        ));
    }
    // Extensions (members of native interfaces).
    ext_methods.sort();
    ext_methods.dedup();
    ext_accessors.sort();
    ext_accessors.dedup();
    // Production: `Object`'s `dartx.toString` forwards to the JavaScript
    // `toString`, which is the Dart one; a class outside the prototype
    // chains of the natives, with no ancestor inside them, needs no alias
    // of its own (`object_member_forwarders`).
    if object_member_forwarders(ctx) {
        if Some(c) == ctx.object {
            if let Some(i) = ext_methods.iter().position(|n| n == "toString") {
                ext_methods.remove(i);
                w.line(&format!(
                    "{cref}.prototype[dartx.toString] = function() {{ return this.toString(); }};"
                ));
            }
        } else if !in_or_under_native_chain(ctx, c) {
            ext_methods.retain(|n| n != "toString");
        }
    }
    if !ext_methods.is_empty() {
        let items: Vec<String> = ext_methods.iter().map(|n| js::string_literal(n)).collect();
        w.line(&format!(
            "dart.defineExtensionMethods({cref}, [{}]);",
            items.join(", ")
        ));
    }
    if !ext_accessors.is_empty() {
        let items: Vec<String> = ext_accessors
            .iter()
            .map(|n| js::string_literal(n))
            .collect();
        w.line(&format!(
            "dart.defineExtensionAccessors({cref}, [{}]);",
            items.join(", ")
        ));
    }
    // SDK mode: `_installIdentityEquals`, `definePrimitiveHashCode`, `registerExtension`.
    if ctx.sdk.is_some() {
        w.push_raw(&crate::own_sdk::class_epilogue(ctx, c, &cref));
        w.push_raw(&crate::fresh_list_append::emit_helper(ctx, m, c, &cref));
    }
    // Static fields and enum constants (lazy): those that the class holds, and
    // those of its library object (`crate::static_slots`).
    let mut lazy: Vec<String> = Vec::new();
    let mut lazy_of_library: Vec<String> = Vec::new();
    let mut eager: Vec<String> = Vec::new();
    // The getters that share their property with a declared setter.
    let mut accessors: Vec<String> = Vec::new();
    if is_enum {
        let mut e = FnEmitter::new(ctx, m, unit, Some(c), true);
        e.in_const = true;
        let mut names = Vec::new();
        for (i, &(unit_k, ec)) in enum_constants.iter().enumerate() {
            if !enum_constant_live(ec) {
                continue;
            }
            // The arguments of an augmented value are read in its own unit.
            let mut e_k = (unit_k != unit).then(|| {
                let mut x = FnEmitter::new(ctx, m, unit_k, Some(c), true);
                x.in_const = true;
                x
            });
            let e = e_k.as_mut().unwrap_or(&mut e);
            let n = ctx.name(ec.name.sym).to_string();
            let slot = class
                .enum_constants
                .iter()
                .find(|v| ctx.program.variable(**v).name == ec.name.sym)
                .and_then(|&v| ctx.static_slot(crate::ctx::MemberKind::Field(v)));
            let object = if slot.is_some() { &lvar } else { &cref };
            let key = slot.map_or_else(|| static_member_name(&n), str::to_string);
            names.push(format!("{object}{}", js::prop_access(&key)));
            let ctor_name = ec
                .constructor
                .map(|c| ctx.name(c.sym).to_string())
                .unwrap_or_default();
            let mut args: Vec<String> = vec![i.to_string(), js::string_literal(&n)];
            // The type parameters of the enum, as this value has them.
            let mut types = HashMap::default();
            let jsname = if ctor_name.is_empty() {
                "new".to_string()
            } else {
                static_member_name(&ctor_name)
            };
            if generic {
                let mut tys: Vec<Ty> = ec.type_args.iter().map(|t| e.resolve_type(*t)).collect();
                // Without written arguments, those the value was inferred
                // with (its static field's type: `v1` of `E<T extends num>`
                // is an `E<num>`).
                if tys.is_empty()
                    && let Some(crate::ctx::MemberKind::Field(v)) =
                        ctx.declared_static(c, &n, false)
                    && let Ty::Iface { class, args, .. } = ctx.var_ty(v)
                    && class == c
                    && !args.iter().any(|a| a.mentions_params())
                {
                    tys = args;
                }
                // Otherwise the instantiation the common inference chose for
                // the value.
                let params = ctx.class_params[c.0 as usize].clone();
                if tys.is_empty() {
                    tys = e
                        .common_instantiation_at(ec.arguments_start(), params.len())
                        .unwrap_or_else(|| raw_enum_type(ctx, c).args().to_vec());
                }
                while tys.len() < params.len() {
                    tys.push(Ty::Dynamic);
                }
                types.extend(params.iter().map(|p| p.id).zip(tys.iter().cloned()));
                let t = Ty::Iface {
                    class: c,
                    args: tys,
                    nullable: false,
                };
                args.push(e.rti(&t));
            }
            if let Some(a) = &ec.arguments {
                // The type of the parameter says which function a generic one is.
                let signature =
                    e.initializer_signature(c, c, ctx.constructor_symbol(ec.constructor));
                let (given, _, _) = e.emit_args_for(&signature.subst(&types), a, None);
                args.extend(given);
            }
            // What the arguments need before the value.
            let temps = std::mem::take(&mut e.temps);
            let mut before = std::mem::take(&mut e.w.out);
            if !temps.is_empty() {
                before = format!("let {};\n{before}", temps.join(", "));
            }
            // Production: a value of a plain enum (no arguments, no type
            // parameters, outside the SDK) is created with the class, as
            // `dart2js` creates its constants: a data property, where a lazy
            // getter stays a call on every read (V8 makes a class whose
            // accessor is redefined a dictionary). Its constructor only
            // stores the index and the name, and module loading reads no
            // enum value before the class is defined (the static
            // initializers of the module are lazy). Without `dart.const`:
            // its canonicalization reads the reified type, whose rules the
            // module adds only at its end (with `--enable-asserts`, two enums
            // with the same index and name were one object); each value is
            // created once, here, so it is canonical by construction.
            // `DARTFORGE_JSPROD_EAGER_ENUMS=0` keeps the getters, and so does
            // a value called `length`, `caller` or `arguments`, which the
            // assignment does not define (JS119).
            //
            // Creating the value early must run no code of the program, which
            // could read what is not defined yet (another enum, a `static
            // const`, a class declared later, a library of the import cycle):
            // the enum has no instance field, no mixin, and its constructor is
            // the implicit one or an empty `const E();`
            // ([`enum_construction_runs_no_code`]).
            if ctx.production()
                && !generic
                && !owned_by_functions(&key)
                && enum_construction_runs_no_code(ctx, c)
                && ec.arguments.is_none()
                && ctor_name.is_empty()
                && !ctx.libs[class.library.0 as usize].is_sdk
                && dartforge_elements::env_switch!("DARTFORGE_JSPROD_EAGER_ENUMS")
                    .is_none_or(|v| v != "0")
            {
                eager.push(format!(
                    "{object}{} = new {cref}.{jsname}({});",
                    js::prop_access(&key),
                    args.join(", ")
                ));
                continue;
            }
            let entry = format!(
                "get {}() {{ {before}return dart.const(new {cref}.{jsname}({})); }}",
                js::prop_key(&key),
                args.join(", ")
            );
            match slot {
                Some(_) => lazy_of_library.push(entry),
                None => lazy.push(entry),
            }
        }
        if enum_values_live {
            let rti = e.rti(&raw_enum_type(ctx, c));
            let slot = ctx
                .sym("values")
                .and_then(|s| class.static_members.get(&s))
                .and_then(|&f| ctx.static_slot(crate::ctx::MemberKind::Getter(f)));
            let entry = format!(
                "get {}() {{ return dart.constList({rti}, [{}]); }}",
                slot.unwrap_or("values"),
                names.join(", ")
            );
            match slot {
                Some(_) => lazy_of_library.insert(0, entry),
                None => lazy.insert(0, entry),
            }
        }
    }
    for vid in static_fields {
        let v = ctx.program.variable(vid);
        let name = static_member_name(ctx.name(v.name));
        let slot = ctx.static_slot(crate::ctx::MemberKind::Field(vid));
        let object = if slot.is_some() { &lvar } else { &cref };
        let key = slot.unwrap_or(&name);
        let lazy = match slot {
            Some(_) => &mut lazy_of_library,
            None => &mut lazy,
        };
        if ctx.var_state(vid) == crate::filter::State::Stub {
            let r = js::string_literal(&ctx.pruned_label(class.library, Some(c), &name));
            lazy.push(format!(
                "get {}() {{ return dart_podado({r}); }}",
                js::prop_key(key)
            ));
            continue;
        }
        let VariableRef::Field {
            unit: fu,
            member,
            index,
        } = v.node
        else {
            continue;
        };
        let mem = ctx.program.unit(fu).ast.member(member);
        let MemberKind::Field(list) = &mem.kind else {
            continue;
        };
        let var = &list.variables[index];
        let ty = ctx.var_ty(vid);
        let beside_setter = static_setter_beside(ctx, c, vid);
        let mut e = FnEmitter::new(ctx, m, fu, Some(c), true);
        e.in_const = v.const_;
        e.evaluated_once = true;
        let init = match var.initializer {
            Some(i) => {
                let (js, _) = e.emit_expr(i, Some(&ty));
                let pre = if e.temps.is_empty() {
                    String::new()
                } else {
                    format!("let {};\n", e.temps.join(", "))
                };
                format!("{pre}{}return {};", e.w.out, js.code)
            }
            None => "return null;".to_string(),
        };
        if beside_setter {
            accessors.push(getter_beside_setter(&cref, &name, &init));
        } else if v.late && var.initializer.is_none() {
            w.push_raw(&late_static(ctx, m, vid, Some(c), &cref, &name, &name));
        } else if let Some(lit) = eager_literal(ctx, &init, key)
            .filter(|_| slot.is_some() || !inherits_static_accessor(ctx, c, ctx.name(v.name)))
        {
            w.line(&format!("{object}{} = {lit};", js::prop_access(key)));
        } else {
            let mut entry = format!("get {}() {{\n{}\n}}", js::prop_key(key), indent(&init));
            if !v.final_ && !v.const_ {
                entry.push_str(&format!(",\nset {}(value) {{}}", js::prop_key(key)));
            }
            lazy.push(entry);
        }
    }
    for line in &accessors {
        w.line(line);
    }
    for line in &eager {
        w.line(line);
    }
    define_lazy(w, &cref, &lazy);
    define_lazy(w, &lvar, &lazy_of_library);
}

/// `dart.defineLazy(object, {entries});`, when there is an entry.
pub(crate) fn define_lazy(w: &mut Writer, object: &str, entries: &[String]) {
    if !entries.is_empty() {
        crate::emit_line!(w, "dart.defineLazy({object}, {{");
        w.push_raw(&indent(&entries.join(",\n")));
        w.push_raw("\n});\n");
    }
}

/// Whether `c` declares a static setter with the name of its final (or const)
/// static field `vid` (`static const f = 0; static set f(v) {…}`).
pub(crate) fn static_setter_beside(ctx: &Ctx, c: ClassId, vid: VariableId) -> bool {
    crate::static_slots::setter_beside(ctx.program, ctx.interner, c, vid)
}

/// Defines the lazy getter of the static `name` of `cref` whose property also
/// has a setter that the program declares. A redefinition without `set` keeps
/// it; `init` is the body of the initializer.
pub(crate) fn getter_beside_setter(cref: &str, name: &str, init: &str) -> String {
    let key = js::string_literal(name);
    let init = indent(init);
    format!(
        "Object.defineProperty({cref}, {key}, {{get: Object.getOwnPropertyDescriptor(dart.defineLazyField({{}}, {key}, {{get() {{\n{init}\n}}}}), {key}).get, configurable: true}});"
    )
}

/// `@JS` class (`_emitJSInteropClassNonExternalMembers`): only the non-`external`
/// factories and statics, plus the constructor tear-offs (`_#name#tearOff`: an
/// object literal if `@anonymous`, otherwise `new dart.global.X`).
fn emit_js_interop_class(ctx: &Ctx, m: &ModState, c: ClassId, w: &mut Writer) {
    let class = ctx.program.class(c);
    let Some(decl) = class.decl else { return };
    let unit = decl.unit;
    let lvar = ctx.libs[class.library.0 as usize].js_var.clone();
    let cname = ctx.class_name(c).to_string();
    let cref = format!("{lvar}.{cname}");
    let d = ctx.program.unit(unit).ast.decl(decl.decl);
    let members: Vec<ast::MemberId> = match &d.kind {
        DeclKind::Class(cd) => cd.members.clone(),
        _ => vec![],
    };
    let ast = &ctx.program.unit(unit).ast;
    let anonymous = ctx.js_classes.get(&c).is_some_and(|j| j.anonymous);
    let mut cw = Writer {
        indent: 1,
        ..Writer::default()
    };
    for &mid in &members {
        let mem = ast.member(mid);
        match &mem.kind {
            MemberKind::Method(fid) => {
                let af = ast.function(*fid);
                if af.external || !af.static_ {
                    continue;
                }
                let Some(fname) = af.name else { continue };
                let name = ctx.name(fname.sym).to_string();
                let key = if af.kind == ast::FunctionKind::Setter {
                    format!("{name}_=")
                } else {
                    name.clone()
                };
                let Some(feid) = ctx
                    .sym(&key)
                    .and_then(|s| class.static_members.get(&s).copied())
                else {
                    continue;
                };
                let sk = js::prop_key(&static_member_name(&name));
                let head = match af.kind {
                    ast::FunctionKind::Getter => format!("static get {sk}"),
                    ast::FunctionKind::Setter => format!("static set {sk}"),
                    _ => format!("static {sk}"),
                };
                let (text, _) = function_text(ctx, m, feid, Some(&head), Some(c), true, None);
                for line in text.lines() {
                    cw.line(line);
                }
            }
            MemberKind::Constructor(ctor) => {
                if ctor.factory && !ctor.external && ctor.redirect.is_none() {
                    emit_factory(ctx, m, c, unit, ctor, mid, &mut cw);
                }
            }
            MemberKind::Field(_) => {}
        }
    }
    for (csym, cfid) in class.constructors() {
        let cf = ctx.program.function(cfid);
        let cn = ctx.name(csym);
        let jsname = if cn.is_empty() {
            "new".to_string()
        } else {
            static_member_name(cn)
        };
        let external = cf.external || cf.kind == FunctionKind::SyntheticConstructor;
        let call = if !external {
            format!("{cref}.{jsname}(...args)")
        } else if anonymous {
            // Named parameters become properties of the literal.
            let names: Vec<String> = ctx.outline.functions[cfid.0 as usize]
                .parameters
                .iter()
                .filter(|p| p.kind == ast::ParameterKind::Named)
                .filter_map(|p| p.name.map(|n| ctx.name(n).to_string()))
                .collect();
            // The literal's key is the JS name (interop); the read from `opts`
            // uses the call's key (`Ctx::named_key`).
            let props: Vec<String> = names
                .iter()
                .map(|n| {
                    let c = ctx.named_key(n);
                    format!(
                        "{}: opts && {} ? opts{} : null",
                        js::legacy_literal_key(n),
                        js::has_named("opts", &c),
                        js::prop_access(&c)
                    )
                })
                .collect();
            cw.line(&format!(
                "static [{}](opts) {{ return {{{}}}; }}",
                js::string_literal(&format!("_#{jsname}#tearOff")),
                props.join(", ")
            ));
            continue;
        } else {
            format!("new {}(...args)", ctx.js_class_global(c))
        };
        let checks = match external {
            true => String::new(),
            false => FnEmitter::new(ctx, m, unit, Some(c), true).tear_off_checks(
                &ctx.fn_ty(cfid),
                &[],
                &|i| format!("args[{i}]"),
            ),
        };
        cw.line(&format!(
            "static [{}](...args) {{ {checks}return {call}; }}",
            js::string_literal(&format!("_#{jsname}#tearOff"))
        ));
    }
    crate::emit_line!(w, "{cref} = class {cname} {{");
    w.push_raw(&cw.out);
    w.line("};");
    // Non-`external` static fields (package:web's `Node.ELEMENT_NODE`) are
    // plain Dart, as the static methods above.
    let static_fields: Vec<VariableId> = class
        .fields
        .iter()
        .copied()
        .filter(|v| {
            let var = ctx.program.variable(*v);
            var.static_ && !var.external && ctx.var_state(*v) != crate::filter::State::Dead
        })
        .collect();
    crate::extension_type::emit_static_fields(ctx, m, c, &cref, &static_fields, w);
}

fn fix_equals_param(text: &str) -> String {
    // Makes sure the null test uses the actual name of `_equals`'s parameter.
    // The text starts with `_equals(<param>) {` — renames the test to the real name.
    if let Some(rest) = text.strip_prefix("_equals(") {
        if let Some(end) = rest.find(')') {
            let pname = rest[..end].trim().to_string();
            if !pname.is_empty() && pname != "other" {
                return text.replacen(
                    "if (other == null) return false;",
                    &format!("if ({pname} == null) return false;"),
                    1,
                );
            }
        }
    }
    text.to_string()
}

/// Whether a supertype of `c` from another program library declares private
/// instance members (which `c` cannot implement).
fn foreign_private_supertype(ctx: &Ctx, c: ClassId) -> bool {
    let library = ctx.program.class(c).library;
    let mut seen = HashSet::default();
    let mut queue: Vec<ClassId> = ctx.class_supers[c.0 as usize]
        .iter()
        .filter_map(|s| s.class())
        .collect();
    while let Some(k) = queue.pop() {
        if Some(k) == ctx.object || !seen.insert(k) {
            continue;
        }
        let class = ctx.program.class(k);
        if class.library != library
            && !ctx.libs[class.library.0 as usize].is_sdk
            && class
                .instance_members
                .keys()
                .any(|s| ctx.interner.resolve(*s).starts_with('_'))
        {
            return true;
        }
        queue.extend(
            ctx.class_supers[k.0 as usize]
                .iter()
                .filter_map(|s| s.class()),
        );
    }
    false
}

/// Whether `c`, of another library, inherits a `noSuchMethod` forwarder for the
/// private member `name` of `library`: that of a concrete superclass of `library`
/// with a member of the name in its interface.
fn forwarded_by_superclass(
    ctx: &Ctx,
    c: ClassId,
    name: &str,
    setter: bool,
    library: LibraryId,
) -> bool {
    ctx.unfit_private_member(c, name, setter, library).is_none()
        && std::iter::successors(ctx.superclass_of(c), |&k| ctx.superclass_of(k)).any(|k| {
            ctx.lib_of_class(k) == library
                && !ctx.program.class(k).modifiers.is_abstract()
                && ctx.has_user_nsm(k)
                && std::iter::once(&k).chain(ctx.class_supers(k)).any(|&s| {
                    ctx.lib_of_class(s) == library && ctx.declared_member(s, name, setter).is_some()
                })
        })
}

/// A private `late` field without an initializer under
/// `@pragma('dart2js:late:trust')` ([`crate::checks::late_trusted_in_scope`]),
/// in the production profile: a plain property of the object, without the
/// `get`/`set` pair and without a slot in the constructor. The pragma drops
/// both checks, as `dart2js` does (an uninitialized read is undefined
/// behaviour, a `late final` may be written twice), so what is left of the
/// field is its storage. The field must be one a plain property can stand
/// for: not overridden and not overriding ([`private_field_is_virtual`]),
/// not of a mixin nor of a native or SDK class. Each generative constructor
/// of the declaring class stores `undefined` into it in declaration order
/// ([`FieldInfo::undefined_init`]): without that store the property appeared
/// on the first write, after the constructor, and the row operations of the
/// diagnosis got 2% to 3% slower (`docs/JS-PRODUCAO-VELOCIDADE.md` §16.12,
/// §16.19). `DARTFORGE_JSPROD_LATE_PLAIN=0` keeps the accessors.
/// The second write of the `late final` field `f` goes unchecked, as in
/// `dart2js`: the field has no initializer and is under
/// `@pragma('dart2js:late:trust')` (on the field, its class or its library,
/// [`crate::checks::late_trusted_in_scope`]), whose contract makes a second
/// write undefined behaviour. The setter is then the plain one (no
/// `hasOwnProperty` test). `DARTFORGE_JSPROD_LATE_TRUST=0` keeps the check.
fn trusted_write(ctx: &Ctx, f: &FieldInfo) -> bool {
    f.final_
        && f.init.is_none()
        && ctx.production()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_TRUST").is_none_or(|v| v != "0")
        && crate::checks::late_trusted_in_scope(ctx, f.vid)
}

/// How an instance field is stored. The emitter ([`emit_class`]), `super.x`
/// (`expr.rs`, `super_field_storage`), the in-place accessors
/// (`accessor_inline::plain_field`) and the checked setter
/// ([`checked_setter_key`]) all read it from [`field_form`], so no two of them
/// can decide differently.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FieldForm {
    /// A data property of the instance under the member's key (the private
    /// name, or the public name of a field nothing overrides, or an enum's).
    Plain,
    /// A `late` field stored as a plain property ([`plain_late`]).
    PlainLate { trusted: bool },
    /// A `get`/`set` pair over a storage of its own (a virtual field).
    Accessors,
    /// A `late` field's own `get`/`set` pair, with the `LateError` checks.
    LateAccessors,
    /// A private `late` field without an initializer through the
    /// `dart.lateFields` helper (own SDK only).
    LateHelper,
}

/// The [`FieldForm`] of the instance field `vid` of `c`.
///
/// A field is a plain property only when no accessor with its key can be in
/// the prototype chain of an instance: not overridden and not overriding
/// ([`private_field_is_virtual`], which also covers a mixin applied over a
/// member and a checked field of an implemented class, and
/// `own_sdk::non_virtual_field` for a public name), not under an accessor of
/// a mixin, of `_Enum` or of a `noSuchMethod` forwarder for an enum's field
/// ([`enum_field_shadowed`]), and not a member name of a native supertype
/// (`defineExtensionAccessors` copies the getter to the `dartx` key).
pub(crate) fn field_form(ctx: &Ctx, c: ClassId, vid: VariableId) -> FieldForm {
    let v = ctx.program.variable(vid);
    let name = ctx.name(v.name);
    let class = ctx.program.class(c);
    let private = name.starts_with('_');
    let native = !private && ctx.sdk.is_some() && native_member_names(ctx, c).contains(name);
    if let Some(trusted) = plain_late(ctx, c, vid).filter(|_| !native) {
        return FieldForm::PlainLate { trusted };
    }
    if v.late {
        let no_init = match v.node {
            VariableRef::Field {
                unit,
                member,
                index,
            } => match &ctx.program.unit(unit).ast.member(member).kind {
                MemberKind::Field(list) => list
                    .variables
                    .get(index)
                    .is_some_and(|d| d.initializer.is_none()),
                _ => false,
            },
            _ => false,
        };
        // A checked field of an implemented class keeps its own accessors,
        // whose setter checks ([`checked_field_of_implemented_class`]).
        // So does a virtual field (overridden or overriding): the helper's
        // pair has the member's key, so a constructor's `this[key] = v`
        // would reach an overriding setter instead of this field's storage,
        // and a write through the supertype would reach the helper's
        // setter, which does not check.
        return if no_init
            && ctx.sdk.is_some()
            && private
            && class.kind != ClassKind::Mixin
            && !checked_field_of_implemented_class(ctx, c, name)
            && !private_field_is_virtual(ctx, c, name)
        {
            FieldForm::LateHelper
        } else {
            FieldForm::LateAccessors
        };
    }
    let virtual_ = if private {
        private_field_is_virtual(ctx, c, name)
    } else if class.kind == ClassKind::Enum {
        enum_field_shadowed(ctx, c, name)
    } else {
        native || !crate::own_sdk::non_virtual_field(ctx, c, v.name)
    };
    if virtual_ {
        FieldForm::Accessors
    } else {
        FieldForm::Plain
    }
}

/// A `late` field stored as a plain property, like a field that is not
/// `late`: `Some(true)` for a trusted one ([`trusted_plain_late`]), which
/// has no slot in the constructor; `Some(false)` for one that every
/// constructor sets before the object can be seen ([`crate::late_once`]),
/// which starts as `null` like any field.
pub(crate) fn plain_late(ctx: &Ctx, c: ClassId, vid: VariableId) -> Option<bool> {
    if trusted_plain_late(ctx, c, vid) {
        Some(true)
    } else if ctx.production() && ctx.late_once().contains(&vid) {
        Some(false)
    } else {
        None
    }
}

pub(crate) fn trusted_plain_late(ctx: &Ctx, c: ClassId, vid: VariableId) -> bool {
    let v = ctx.program.variable(vid);
    if !ctx.production()
        || ctx.sdk.is_none()
        || !v.late
        || v.static_
        || dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_PLAIN").is_some_and(|x| x == "0")
        || dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_TRUST").is_some_and(|x| x == "0")
    {
        return false;
    }
    let name = ctx.name(v.name);
    let class = ctx.program.class(c);
    if class.kind != ClassKind::Class
        || ctx.libs[class.library.0 as usize].is_sdk
        || ctx.is_mixed_in(c)
        || crate::own_sdk::is_native_class(ctx, c)
    {
        return false;
    }
    // A public name: only in a class nothing outside its library can extend
    // or implement (a private or `final` class), and only when the whole
    // program shows the field non-virtual (`own_sdk::non_virtual_field`:
    // nothing overrides it, it overrides nothing, no `noSuchMethod`
    // forwarder). The property then has the public name, which every
    // access (also `dynamic` and from other libraries) reads and writes
    // (`DARTFORGE_JSPROD_LATE_PUBLIC=0` keeps the accessors).
    if !name.starts_with('_') {
        let sealed_off = ctx.name(class.name).starts_with('_') || class.modifiers.final_;
        if !sealed_off
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_PUBLIC")
                .is_some_and(|x| x == "0")
            || !crate::own_sdk::non_virtual_field(ctx, c, v.name)
        {
            return false;
        }
    }
    let VariableRef::Field {
        unit,
        member,
        index,
    } = v.node
    else {
        return false;
    };
    let MemberKind::Field(list) = &ctx.program.unit(unit).ast.member(member).kind else {
        return false;
    };
    if list
        .variables
        .get(index)
        .is_none_or(|d| d.initializer.is_some())
    {
        return false;
    }
    crate::checks::late_trusted_in_scope(ctx, vid)
        && (!name.starts_with('_') || !private_field_is_virtual(ctx, c, name))
}

/// The value type of the concrete setter that a `final` field `name` of `c`
/// inherits, instantiated for `c`: the one its forwarding setter reaches
/// with `super.name = v`. The walk follows the prototype chain above `c`:
/// `c`'s mixins, the last applied first, then each superclass with its own
/// members before its mixins (a mixin application copies only the members
/// the mixin declares). Interfaces, `on` clauses and abstract members are
/// not in that chain and do not count. A field counts when it has a setter:
/// not `final`, or `late final` without an initializer. `None` when no
/// concrete setter is above.
///
/// `below_mixin: Some(i)` starts below `c`'s mixin `i` instead (for a field
/// that mixin declares): its mixins before `i`, then the superclasses.
/// `lib` is the library of the field's declaration: a private name is the
/// same member only in that library, so classes of other libraries are
/// passed over.
fn inherited_setter_ty(
    ctx: &Ctx,
    c: ClassId,
    below_mixin: Option<usize>,
    lib: LibraryId,
    name: &str,
) -> Option<Ty> {
    use crate::{checks::Checks, ctx::MemberKind};
    let (owner, ty) = inherited_setter(ctx, c, below_mixin, lib, name)?;
    // A setter that trusts what it receives does it through this one too.
    let checks = match ctx.declared_member(owner, name, true) {
        Some(MemberKind::Setter(f)) => Some(Checks::of_function(ctx, f)),
        Some(MemberKind::Field(v)) => Some(Checks::of_variable(ctx, v)),
        _ => None,
    };
    let trusts = checks.is_some_and(|k| k.trusts_parameters(ctx));
    Some(if trusts { Ty::Dynamic } else { ty })
}

/// The value type of the concrete setter `name` that `k` itself declares
/// (its own or a field's), in `k`'s type parameters.
pub(crate) fn own_concrete_setter(ctx: &Ctx, k: ClassId, lib: LibraryId, name: &str) -> Option<Ty> {
    let class = ctx.program.class(k);
    if name.starts_with('_') && class.library != lib {
        return None;
    }
    let setter_key = ctx.sym(&format!("{name}_="));
    if let Some(fid) = setter_key.and_then(|s| class.instance_members.get(&s).copied()) {
        let f = ctx.program.function(fid);
        if f.abstract_ {
            return None;
        }
        return match f.kind {
            FunctionKind::ImplicitAccessor => Some(ctx.var_ty(f.variable?)),
            FunctionKind::Setter => Some(
                ctx.outline.functions[fid.0 as usize]
                    .parameters
                    .first()
                    .map(|p| ctx.ty_of(p.ty))
                    .unwrap_or(Ty::Dynamic),
            ),
            _ => None,
        };
    }
    // A `late final` field without an initializer accepts one write.
    let field_name = ctx.sym(name);
    let vid = class.fields.iter().copied().find(|&v| {
        let var = ctx.program.variable(v);
        Some(var.name) == field_name
            && !var.static_
            && var.late
            && var.final_
            && !field_has_initializer(ctx, v)
    })?;
    Some(ctx.var_ty(vid))
}

/// [`inherited_setter_ty`], with the class that declares the setter.
pub(crate) fn inherited_setter(
    ctx: &Ctx,
    c: ClassId,
    below_mixin: Option<usize>,
    lib: LibraryId,
    name: &str,
) -> Option<(ClassId, Ty)> {
    let concrete = |k: ClassId| own_concrete_setter(ctx, k, lib, name);
    let mut k = c;
    let (declarer, ty) = 'found: loop {
        if k != c
            && let Some(t) = concrete(k)
        {
            break 'found (k, t);
        }
        let mixins = ctx.mixins_of(k);
        let below = match below_mixin {
            Some(i) if k == c => i.min(mixins.len()),
            _ => mixins.len(),
        };
        for &mx in mixins[..below].iter().rev() {
            if let Some(t) = concrete(mx) {
                break 'found (mx, t);
            }
        }
        k = ctx.superclass_of(k)?;
    };
    // The declarer's type parameters, as `c` instantiates them.
    let params = &ctx.class_params[declarer.0 as usize];
    if params.is_empty() {
        return Some((declarer, ty));
    }
    let Some(Ty::Iface { args, .. }) = ctx.as_super(&ctx.this_ty(c), declarer) else {
        return Some((declarer, ty));
    };
    let mut map = HashMap::default();
    for (i, p) in params.iter().enumerate() {
        map.insert(p.id, args.get(i).cloned().unwrap_or(Ty::Dynamic));
    }
    Some((declarer, ty.subst(&map)))
}

/// Whether a setter `name` can be above `c` in the prototype chain of an
/// instance: what the forwarding setter of a final field of `c` reaches with
/// `super.name = v`. Besides the concrete setters ([`inherited_setter`]), the
/// ones that the emitter writes: the `noSuchMethod` forwarder of a superclass
/// that leaves the setter abstract, and the checking stub of a covariant one.
/// An abstract setter or a `final` field alone is not in that chain.
///
/// For a mixin, what is above depends on each application: any member of its
/// supertypes counts.
fn reaches_setter_above(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    let class = ctx.program.class(c);
    let declared = |k: ClassId| {
        ctx.lookup_member(&ctx.this_ty(k), name, true, class.library)
            .is_some()
    };
    let declared =
        class.supertype_class.is_some_and(declared) || ctx.mixins_of(c).into_iter().any(declared);
    let forwarded = |k: ClassId| {
        ctx.sym(name).is_some_and(|name| {
            ctx.nsm_accessor_forwarders()
                .get(&k)
                .is_some_and(|names| names.contains(&name))
        })
    };
    if ctx.is_mixed_in(c) {
        // Its own forwarders are in a class under it ([`Forwarders`]).
        return declared || forwarded(c);
    }
    if !declared || class.kind == ClassKind::Mixin {
        return declared;
    }
    inherited_setter(ctx, c, None, class.library, name).is_some()
        || ctx.setter_stubs().under(ctx, c, name).is_some()
        || std::iter::successors(ctx.superclass_of(c), |&k| ctx.superclass_of(k)).any(forwarded)
}

/// Whether the instance field `vid` is declared with an initializer.
fn field_has_initializer(ctx: &Ctx, vid: VariableId) -> bool {
    let VariableRef::Field {
        unit,
        member,
        index,
    } = ctx.program.variable(vid).node
    else {
        return false;
    };
    let MemberKind::Field(list) = &ctx.program.unit(unit).ast.member(member).kind else {
        return false;
    };
    list.variables
        .get(index)
        .is_some_and(|d| d.initializer.is_some())
}

/// Whether the instance field `vid` has a setter: not `final`, or a `late
/// final` without an initializer, which is written once.
pub(crate) fn assignable_field(ctx: &Ctx, vid: VariableId) -> bool {
    let v = ctx.program.variable(vid);
    !v.final_ || (v.late && !field_has_initializer(ctx, vid))
}

/// A covariant field of a program class (`own_sdk::covariant_field`) whose
/// setter checks the value: parameter checks are on (`-O1`/`-O2`,
/// development) and its type is not `dynamic`. From `-O3` on the check is
/// dropped, as in `dart2js`, unless the field asks for it
/// ([`explicitly_checked_field`]), and then it need not be covariant.
pub(crate) fn covariant_checked_field(ctx: &Ctx, c: ClassId, vid: VariableId) -> bool {
    !ctx.libs[ctx.program.class(c).library.0 as usize].is_sdk
        && crate::checks::Checks::of_variable(ctx, vid).parameters
        && !matches!(ctx.var_ty(vid), Ty::Dynamic)
        && (explicitly_checked_field(ctx, vid) || crate::own_sdk::covariant_field(ctx, c, vid))
}

/// The instance field `vid` has `dart2js:parameter:check` (or `types:check`) at a
/// level that leaves the implicit checks out. No write of it is proved by a static
/// type, so it is an accessor pair whose setter checks, also for a private name.
fn explicitly_checked_field(ctx: &Ctx, vid: VariableId) -> bool {
    assignable_field(ctx, vid)
        && !crate::own_sdk::is_top(ctx, &ctx.var_ty(vid))
        && !ctx.libs[ctx.program.variable(vid).library.0 as usize].is_sdk
        && crate::checks::Checks::of_variable(ctx, vid).every_parameter(ctx)
}

/// The type of a write of the field `vid`, of type `ty`, for a dynamic write: none
/// for a field that trusts what it receives.
fn written_type(ctx: &Ctx, vid: VariableId, ty: &Ty) -> Ty {
    if assignable_field(ctx, vid)
        && crate::checks::Checks::of_variable(ctx, vid).trusts_parameters(ctx)
    {
        Ty::Dynamic
    } else {
        ty.clone()
    }
}

/// The key of the checked setter method of the private field `vid` of `c`:
/// a covariant, writable field stored without a setter of its own (a plain
/// property, or the `dart.lateFields` helper's accessor, which does not check
/// the value). `dart2js -O2` checks a write of such a field through a receiver
/// other than `this` (`G<Object> g = G<int>(1); g._w = 's'` throws), and so
/// does this method, which those writes call
/// ([`crate::expr`] `checked_field_write`). Writes through `this` and reads
/// keep the plain property.
pub(crate) fn checked_setter_key(
    ctx: &Ctx,
    m: &ModState,
    c: ClassId,
    vid: VariableId,
) -> Option<String> {
    let v = ctx.program.variable(vid);
    let name = ctx.name(v.name);
    // A `late final` without an initializer is written once, and that write
    // is checked too (`dart2js -O2`; the VM 3.6.2 does not check it).
    if v.static_ || !assignable_field(ctx, vid) || !name.starts_with('_') {
        return None;
    }
    let class = ctx.program.class(c);
    let is_mixin = class.kind == ClassKind::Mixin;
    if !(class.kind == ClassKind::Class || is_mixin) || !covariant_checked_field(ctx, c, vid) {
        return None;
    }
    let stored_plain = !checks_in_setter(ctx, vid);
    // A key no member of the program can have (`_w#checkedSet` became
    // `_w$checkedSet`, a valid Dart name, and `0_w` the public `$0_w$1c`):
    // with the own SDK the private name is a property name, and `_w=`
    // (`"_w=$1c"`) has a character no Dart identifier has; otherwise it is
    // a variable holding a symbol, and no private name's variable
    // (`$P_lib__w`) has a digit after the library prefix (`$P_lib_0_w`).
    let key_name = if ctx.sdk.is_some() {
        format!("{name}=")
    } else {
        format!("0{name}")
    };
    (stored_plain && !ctx.implemented_outside_prototype(c))
        .then(|| m.private_sym(ctx, class.library, &key_name))
}

/// The setter that `c` itself declares with the name of its final field `name`
/// (`final int x; set x(int v) {…}`). The field needs a storage of its own: the
/// property of that name is the pair of the field's getter and this setter.
pub(crate) fn setter_beside_final_field(
    ctx: &Ctx,
    c: ClassId,
    name: &str,
) -> Option<FunctionElementId> {
    let key = ctx.sym(&format!("{name}_="))?;
    let &setter = ctx.program.class(c).instance_members.get(&key)?;
    // The implicit setter of the field has a variable.
    let declared = ctx.program.function(setter).variable.is_none();
    declared.then_some(setter)
}

/// A field with its own accessor pair already checks in its setter.
pub(crate) fn checks_in_setter(ctx: &Ctx, vid: VariableId) -> bool {
    let class = ctx.program.variable(vid).class;
    class.is_some_and(|c| {
        !matches!(
            field_form(ctx, c, vid),
            FieldForm::Plain | FieldForm::PlainLate { .. } | FieldForm::LateHelper
        )
    })
}

/// Whether the private field `name` of `c` is an accessor pair over its own
/// storage: it overrides an inherited member, a subtype overrides it, the
/// class has a setter of that name, or a mixin reads it with the `super` of
/// JavaScript ([`crate::field_holders::read_through_prototype`]).
pub(crate) fn private_field_is_virtual(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    setter_beside_final_field(ctx, c, name).is_some()
        || overrides_supertype_member(ctx, c, name)
        || overridden_in_library(ctx, c, name)
        || checked_field_of_implemented_class(ctx, c, name)
        || (ctx.program.class(c).fields.iter()).any(|&v| {
            let field = ctx.program.variable(v);
            !field.static_ && ctx.name(field.name) == name && explicitly_checked_field(ctx, v)
        })
        || overrides_at_mixin_application(ctx, c, name)
        || ctx.is_repeated_mixin(c)
        || ctx.sym(name).is_some_and(|name| {
            crate::own_sdk::private_nsm_field_conflict(ctx, c, name)
                || ctx.setter_stubs().overrides(c, name)
                || ctx.setter_stubs().under(ctx, c, ctx.name(name)).is_some()
                || crate::field_holders::read_through_prototype(ctx, c, name)
        })
}

/// Whether the public field `name` of the enum `c` has a member of the same
/// name (or its setter) above it in the prototype chain: in a mixin applied
/// to the enum (or above that mixin), in `_Enum`, or as one of the enum's
/// `noSuchMethod` forwarders. A plain property written by the constructor
/// would then go through that accessor. The same for a setter of the enum
/// itself.
fn enum_field_shadowed(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    if setter_beside_final_field(ctx, c, name).is_some() {
        return true;
    }
    let keys: Vec<_> = [ctx.sym(name), ctx.sym(&format!("{name}_="))]
        .into_iter()
        .flatten()
        .collect();
    let class = ctx.program.class(c);
    // `Object` too: its `runtimeType` getter would take a field's store.
    let mut stack: Vec<ClassId> = class.mixin_classes.clone();
    stack.extend(ctx.underscore_enum);
    stack.extend(ctx.object);
    let mut seen = HashSet::default();
    while let Some(k) = stack.pop() {
        if !seen.insert(k) {
            continue;
        }
        let kc = ctx.program.class(k);
        if keys.iter().any(|s| kc.instance_members.contains_key(s)) {
            return true;
        }
        stack.extend(kc.supertype_class);
        stack.extend(kc.mixin_classes.iter().copied());
    }
    ctx.has_user_nsm(c)
        && ctx
            .unimplemented_abstract(c)
            .iter()
            .any(|(n, _)| n.as_str() == name)
}

/// Whether the mixin `c` (a `mixin` or a class used as one) declares the
/// private `name` while a class it is applied to has a member of that name
/// above the application: in its superclass chain or in a mixin applied
/// before `c` (`class Z extends A with M, C`). The application then overrides
/// that member, and `c`'s field is an accessor pair; as a plain property the
/// constructor's store would go through the accessor above.
fn overrides_at_mixin_application(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    if !ctx.is_mixed_in(c) {
        return false;
    }
    let keys: Vec<_> = [ctx.sym(name), ctx.sym(&format!("{name}_="))]
        .into_iter()
        .flatten()
        .collect();
    let library = ctx.program.class(c).library;
    // A member of `k`, or one of its `noSuchMethod` forwarders (they are not
    // in `instance_members`; the interface member may come from `implements`).
    let declares = |k: ClassId| {
        let kc = ctx.program.class(k);
        let same = |lib: LibraryId| !name.starts_with('_') || lib == library;
        (same(kc.library) && keys.iter().any(|s| kc.instance_members.contains_key(s)))
            || (ctx.has_user_nsm(k)
                && ctx.unimplemented_abstract(k).iter().any(|(n, mk)| {
                    n.as_str() == name
                        && match mk {
                            crate::ctx::MemberKind::Method(f)
                            | crate::ctx::MemberKind::Getter(f)
                            | crate::ctx::MemberKind::Setter(f) => {
                                same(ctx.program.function(*f).library)
                            }
                            crate::ctx::MemberKind::Field(_) => true,
                        }
                }))
    };
    (0..ctx.program.classes.len()).any(|x| {
        let xc = ctx.program.class(ClassId(x as u32));
        let Some(pos) = xc.mixin_classes.iter().position(|&m| m == c) else {
            return false;
        };
        let mut stack: Vec<ClassId> = xc.mixin_classes[..pos].to_vec();
        stack.extend(xc.supertype_class);
        let mut seen = HashSet::default();
        while let Some(k) = stack.pop() {
            if Some(k) == ctx.object || k == c || !seen.insert(k) {
                continue;
            }
            if declares(k) {
                return true;
            }
            let kc = ctx.program.class(k);
            stack.extend(kc.supertype_class);
            stack.extend(kc.mixin_classes.iter().copied());
        }
        false
    })
}

/// Whether `name` is a writable covariant field of `c` whose setter checks
/// the value ([`covariant_checked_field`]) while some class implements `c`
/// outside its prototype chain ([`Ctx::implemented_outside_prototype`]). Its
/// instances lack the checked setter method ([`checked_setter_key`]), so the
/// field keeps an accessor pair whose setter checks, and the writes use it.
fn checked_field_of_implemented_class(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    let class = ctx.program.class(c);
    matches!(class.kind, ClassKind::Class | ClassKind::Mixin)
        && class.fields.iter().any(|&v| {
            let var = ctx.program.variable(v);
            !var.static_
                && assignable_field(ctx, v)
                && ctx.name(var.name) == name
                && covariant_checked_field(ctx, c, v)
        })
        && ctx.implemented_outside_prototype(c)
}

/// Whether another class of `c`'s library that has `c` as a supertype
/// declares an instance member `name`, which is private (a private member is
/// only overridden in its own library).
fn overridden_in_library(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    let keys: Vec<_> = [ctx.sym(name), ctx.sym(&format!("{name}_="))]
        .into_iter()
        .flatten()
        .collect();
    let library = ctx.program.class(c).library;
    // A mixin of the library applied to a subtype of `c` (`class D extends C
    // with M`) overrides `c`'s member too, though `M` is not a subtype of `c`.
    let applied_below = |m: ClassId| {
        (0..ctx.program.classes.len()).any(|x| {
            let x = ClassId(x as u32);
            ctx.program.class(x).mixin_classes.contains(&m)
                && ctx.as_super(&ctx.this_ty(x), c).is_some()
        })
    };
    keys.iter().any(|&key| {
        ctx.private_declarers(library, key).iter().any(|&k| {
            k != c
                && (ctx.as_super(&ctx.this_ty(k), c).is_some()
                    || (ctx.is_mixed_in(k) && applied_below(k)))
        })
    })
}

/// Whether a proper supertype of `c` declares an instance member `name`.
fn overrides_supertype_member(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    let keys: Vec<_> = [ctx.sym(name), ctx.sym(&format!("{name}_="))]
        .into_iter()
        .flatten()
        .collect();
    let mut seen = HashSet::default();
    let mut queue: Vec<ClassId> = ctx.class_supers[c.0 as usize]
        .iter()
        .filter_map(|s| s.class())
        .collect();
    while let Some(k) = queue.pop() {
        if Some(k) == ctx.object || !seen.insert(k) {
            continue;
        }
        let class = ctx.program.class(k);
        // A private name is only the same member within its library.
        let comparable = !name.starts_with('_') || class.library == ctx.program.class(c).library;
        if comparable && keys.iter().any(|s| class.instance_members.contains_key(s)) {
            return true;
        }
        queue.extend(
            ctx.class_supers[k.0 as usize]
                .iter()
                .filter_map(|s| s.class()),
        );
    }
    false
}

/// Separator of a signature entry that carries its own JS key,
/// `\u{1}name\u{1}key` (a thrower for a private member of another library).
const RAW_SIG_KEY: char = '\u{1}';

/// The Dart name of a signature entry.
fn signature_name(entry: &str) -> &str {
    match entry.strip_prefix(RAW_SIG_KEY) {
        Some(rest) => rest.split(RAW_SIG_KEY).next().unwrap_or(rest),
        None => entry,
    }
}

fn sig_key(name: &str, e: &FnEmitter, c: ClassId) -> String {
    if let Some((_, key)) = name
        .strip_prefix(RAW_SIG_KEY)
        .and_then(|rest| rest.split_once(RAW_SIG_KEY))
    {
        return key.to_string();
    }
    // SDK mode: for a native class, the key is the `dartx` symbol (the declaration's).
    if crate::own_sdk::is_native_class(e.ctx, c)
        && (!name.starts_with('_') || matches!(name, "_equals" | "_get" | "_set" | "_negate"))
    {
        return crate::own_sdk::native_key(e.m, name);
    }
    if name.starts_with('_') && !matches!(name, "_equals" | "_get" | "_set" | "_negate") {
        e.decl_member_key(c, name)
    } else {
        js::prop_key(&js_member_name(name))
    }
}

/// Public instance member names of supertypes that are native interfaces.
fn native_member_names(ctx: &Ctx, c: ClassId) -> HashSet<String> {
    let mut names = HashSet::default();
    let mut seen: HashSet<u32> = HashSet::default();
    let mut queue = vec![c];
    if let Some(o) = ctx.object {
        queue.push(o);
    }
    while let Some(k) = queue.pop() {
        if !seen.insert(k.0) {
            continue;
        }
        let class = ctx.program.class(k);
        if ctx.ext_set.contains(&k) {
            for (&sym, &fid) in &class.instance_members {
                let f = ctx.program.function(fid);
                let n = ctx.name(f.name);
                if !n.starts_with('_') {
                    let _ = sym;
                    names.insert(n.to_string());
                }
            }
        }
        for s in &ctx.class_supers[k.0 as usize] {
            if let Some(sc) = s.class() {
                queue.push(sc);
            }
        }
    }
    names
}

/// Unescaped names of the generative constructors a mixin application forwards.
fn forwarded_constructor_names<'a>(ctx: &'a Ctx, declares: ClassId) -> Vec<&'a str> {
    ctx.program
        .class(declares)
        .constructors()
        .into_iter()
        .filter(|(_, f)| {
            !ctx.program.function(*f).factory && ctx.fn_state(*f) != crate::filter::State::Dead
        })
        .map(|(s, _)| {
            let name = ctx.name(s);
            if name.is_empty() { "new" } else { name }
        })
        .collect()
}

/// Concrete members that need an alias at this application. Each mixin brings
/// its own aliases, and the superclass brings those of its whole chain.
fn inherited_native_members(
    ctx: &Ctx,
    c: ClassId,
    natives: &HashSet<String>,
) -> BTreeMap<(String, bool), FunctionElementId> {
    let mut result = BTreeMap::new();
    let mut seen = HashSet::default();
    let mut visit = |k: ClassId, exposed: &HashSet<String>| {
        for (&key, &fid) in &ctx.program.class(k).instance_members {
            let f = ctx.program.function(fid);
            let name = ctx.name(f.name);
            // Getter and setter have distinct keys. An abstract declaration
            // leaves the implementation below it in the prototype chain.
            if f.abstract_ || !natives.contains(name) || !seen.insert(key) {
                continue;
            }
            if !exposed.contains(name) {
                let setter = key != f.name;
                result.insert((name.to_string(), setter), fid);
            }
        }
    };
    visit(c, natives);
    for mx in ctx.applied_mixins(c).into_iter().rev() {
        visit(mx, &native_member_names(ctx, mx));
    }
    if let Some(base) = ctx.superclass_of(c).filter(|&k| Some(k) != ctx.object) {
        let exposed = native_member_names(ctx, base);
        if !natives.is_subset(&exposed) {
            for k in std::iter::successors(Some(base), |&k| ctx.superclass_of(k))
                .take_while(|&k| Some(k) != ctx.object)
            {
                visit(k, &exposed);
                for mx in ctx.applied_mixins(k).into_iter().rev() {
                    visit(mx, &exposed);
                }
            }
        }
    }
    result
}

/// Inherited fields whose descriptors `defineExtensionAccessors` must copy.
pub(crate) fn inherited_native_fields(ctx: &Ctx, c: ClassId) -> impl Iterator<Item = VariableId> {
    inherited_native_members(ctx, c, &native_member_names(ctx, c))
        .into_values()
        .filter_map(|fid| ctx.program.function(fid).variable)
}

/// The setter that `stub` gives to class `c`, or to an application of a mixin of `c`, and
/// the getter that forwards beside it. `se` emits in `c`. The implementation is in a class
/// of the program, which declares the name; its symbol of the SDK, if any, is an alias.
fn setter_stub_accessors(
    ctx: &Ctx,
    m: &ModState,
    se: &FnEmitter,
    c: ClassId,
    stub: &crate::own_sdk::SetterStub,
) -> (String, String) {
    let name = ctx.name(stub.name);
    let (key, access) = if name.starts_with('_') {
        let key = format!("[{}]", m.private_sym(ctx, stub.library, name));
        (key.clone(), key)
    } else {
        let access = js::prop_access(&js_member_name(name));
        (sig_key(name, se, c), access)
    };
    let set = format!(
        "set {key}(v) {{ {}[_as](v); super{access} = v; }}",
        se.rti(&stub.ty)
    );
    (set, format!("get {key}() {{ return super{access}; }}"))
}

/// The name in the signatures of the method that `stub` gives to class `c`, or to an
/// application of a mixin of `c`, and its code, if it needs one. `se` emits in `c`. The
/// method has the name of the declarations: its symbol of the SDK, if any, is an alias that
/// `defineExtensionMethods` copies from that name.
fn covariance_stub_method(
    ctx: &Ctx,
    se: &mut FnEmitter,
    c: ClassId,
    stub: &crate::own_sdk::CovarianceStub,
) -> (String, Option<String>) {
    let data = &ctx.outline.functions[stub.implementation.0 as usize];
    let offset = if crate::own_sdk::no_reify_generic_fn(ctx, stub.implementation) {
        0
    } else {
        data.type_params.len()
    };
    // The call gives the type arguments of the method first.
    se.fn_type_params = (data.type_params.iter().take(offset).enumerate())
        .map(|(i, &p)| (ctx.ty_param_of(p).id, format!("args[{i}]")))
        .collect();
    let positional = data
        .parameters
        .iter()
        .filter(|p| p.kind != ast::ParameterKind::Named)
        .count();
    let mut checks = String::new();
    // `==` with `null` is false before any check.
    if stub.name == "==" {
        checks.push_str("if (args[0] == null) return false; ");
    }
    for (i, bound, name) in &stub.bounds {
        checks.push_str(&format!(
            "dart.checkTypeBound(args[{i}], {}, {}); ",
            se.rti(bound),
            js::string_literal(name)
        ));
    }
    for check in stub.checks.iter().filter(|check| check.tested) {
        let rti = se.rti(&check.ty);
        match &check.param {
            crate::own_sdk::StubParam::Positional(i) => {
                let a = format!("args[{}]", offset + i);
                if data.parameters[*i].kind == ast::ParameterKind::Required {
                    checks.push_str(&format!("{rti}[_as]({a}); "));
                } else {
                    checks.push_str(&format!("if ({a} !== void 0) {rti}[_as]({a}); "));
                }
            }
            crate::own_sdk::StubParam::Named(n) => {
                let o = format!("args[{}]", offset + positional);
                let k = js::prop_access(&ctx.named_key(n));
                checks.push_str(&format!(
                    "if ({o} != null && {o}{k} !== void 0) {rti}[_as]({o}{k}); "
                ));
            }
        }
    }
    let (jsname, key, access) = if stub.name.starts_with('_') {
        let key = format!("[{}]", se.private_sym(stub.library, &stub.name));
        let name = match stub.library == ctx.lib_of_class(c) {
            true => stub.name.clone(),
            false => format!("{RAW_SIG_KEY}{}{RAW_SIG_KEY}{key}", stub.name),
        };
        (name, key.clone(), key)
    } else {
        let name = js_member_name(&stub.name);
        // A class of the browser has only the symbol.
        let native = (ctx.program.function(stub.implementation).class)
            .is_some_and(|owner| ctx.native_set.contains(&owner));
        let access = match native {
            true => se.member_access(&ctx.this_ty(c), &stub.name, false),
            false => js::prop_access(&name),
        };
        let key = js::prop_key(&name);
        (name, key, access)
    };
    // Without a test it is still another method, as in dart2js: `super.m == m` is false.
    let tests = !stub.bounds.is_empty() || stub.checks.iter().any(|check| check.tested);
    let method = if stub.copied && !tests {
        None
    } else if !tests {
        let named = usize::from(positional < data.parameters.len());
        let all: Vec<String> = (0..offset + positional + named)
            .map(|i| format!("a{i}"))
            .collect();
        let all = all.join(", ");
        Some(format!("{key}({all}) {{ return super{access}({all}); }}"))
    } else {
        Some(format!(
            "{key}(...args) {{ {checks}return super{access}(...args); }}"
        ))
    };
    (jsname, method)
}

/// The reified type of the method that `stub` gives: the parameters that it checks are
/// `Object?`, and so are those that the implementation checks (covariant there, by the
/// word or by the class).
fn covariance_stub_type(ctx: &Ctx, stub: crate::own_sdk::CovarianceStub) -> Ty {
    let object_q = ctx.t_object_q();
    match stub.signature {
        Ty::Fn {
            type_params,
            ret,
            mut pos,
            mut opt,
            mut named,
            nullable,
        } => {
            // The parameters the implementation already checks
            // (covariant there, by the word or by the class) are `Object?` too.
            let owner = ctx.program.function(stub.implementation).class;
            let mut positional = 0;
            let own: Vec<crate::own_sdk::StubParam> =
                crate::own_sdk::ast_params(ctx, stub.implementation)
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| {
                        let named = p.kind == ast::ParameterKind::Named;
                        let index = positional;
                        if !named {
                            positional += 1;
                        }
                        if !crate::own_sdk::param_covariant_in(ctx, owner?, stub.implementation, i)
                            && !crate::own_sdk::overrides_covariant(
                                ctx,
                                owner?,
                                stub.implementation,
                                i,
                                p,
                            )
                        {
                            return None;
                        }
                        Some(if named {
                            crate::own_sdk::StubParam::Named(ctx.name(p.name?.sym).to_string())
                        } else {
                            crate::own_sdk::StubParam::Positional(index)
                        })
                    })
                    .collect();
            for param in stub
                .checks
                .iter()
                .map(|check| &check.param)
                .chain(own.iter())
            {
                match param {
                    crate::own_sdk::StubParam::Positional(i) => {
                        if *i < pos.len() {
                            pos[*i] = object_q.clone();
                        } else if let Some(t) = opt.get_mut(*i - pos.len()) {
                            *t = object_q.clone();
                        }
                    }
                    crate::own_sdk::StubParam::Named(n) => {
                        if let Some(e) = named.iter_mut().find(|(m, _, _)| m == n) {
                            e.1 = object_q.clone();
                        }
                    }
                }
            }
            Ty::Fn {
                type_params,
                ret,
                pos,
                opt,
                named,
                nullable,
            }
        }
        t => t,
    }
}

/// An entry of a signature. Production profile: one that does not depend on the
/// instance's type arguments is the rti itself, not a `_ti => rti` function
/// (`rtiFromSignature` and the other readers of the runtime only call the
/// entry when it is a function); the whole object is already built lazily.
fn signature_value(ctx: &Ctx, code: String) -> String {
    if ctx.production() && !code.contains("_ti") {
        code
    } else {
        format!("_ti => {code}")
    }
}

/// Somebody reads the signature of the member `name` of `c` under its `dartx` key.
/// Production profile: outside a native peer's prototype chain the key is only read by a
/// tear-off through the symbol (`Liveness::symbol_signature`).
fn symbol_signature_read(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    !ctx.production() || ctx.in_native_chain(c) || ctx.symbol_signature_live(name)
}

/// JS reference to the superclass (with the mixin applications emitted before it).
fn superclass_js(ctx: &Ctx, m: &ModState, c: ClassId, w: &mut Writer) -> String {
    let class = ctx.program.class(c);
    let (mut base, base_class) = if class.kind == ClassKind::Enum {
        m.use_sdk("core");
        ("core._Enum".to_string(), ctx.underscore_enum)
    } else {
        match ctx.superclass_of(c) {
            Some(s) if Some(s) != ctx.object => {
                let tmp = FnEmitter::new(
                    ctx,
                    m,
                    class.decl.map(|d| d.unit).unwrap_or(UnitId(0)),
                    None,
                    true,
                );
                (tmp.class_ref(s), Some(s))
            }
            _ => {
                m.use_sdk("core");
                ("core.Object".to_string(), None)
            }
        }
    };
    let mixins = ctx.applied_mixins(c);
    for (i, &mx) in mixins.iter().enumerate() {
        let tmp = FnEmitter::new(
            ctx,
            m,
            class.decl.map(|d| d.unit).unwrap_or(UnitId(0)),
            None,
            true,
        );
        let mref = tmp.class_ref(mx);
        let app = format!("{}$mixin{}", ctx.class_name(c), i);
        // A second copy of the mixin in the chain: its fields have storages of
        // their own. The mixin's methods reach a field by its member key, so
        // the pairs over those storages go in a class above the copied ones.
        let own_fields = if ctx.repeats_mixin(c, &mixins, i) {
            instance_fields(ctx, m, mx, Some(&app))
        } else {
            Vec::new()
        };
        // The methods that check what is given to those of the application: in a class above
        // the copied ones and above those pairs. Their types are for a tear-off.
        let mut checks = Writer {
            indent: 1,
            ..Writer::default()
        };
        let (mut methods, mut accessors): (Vec<String>, Vec<String>) = Default::default();
        let mut natives: Option<HashSet<String>> = None;
        let mut native = |name: &str| {
            (natives.get_or_insert_with(|| native_member_names(ctx, c))).contains(name)
        };
        let unit = class.decl.map_or(UnitId(0), |d| d.unit);
        let mut se = FnEmitter::new(ctx, m, unit, Some(c), false);
        let mut types = FnEmitter::new(ctx, m, unit, Some(c), false);
        types.sig_mode = true;
        let mut signatures: Vec<String> = Vec::new();
        for stub in crate::own_sdk::covariance_stubs(ctx, c, Some(i)) {
            if !ctx.selector_live(&stub.name) {
                continue;
            }
            let (name, method) = covariance_stub_method(ctx, &mut se, c, &stub);
            let of_sdk = native(&stub.name);
            if let Some(method) = method {
                checks.line(&method);
                if of_sdk {
                    methods.push(js::string_literal(&name));
                }
            }
            if ctx.signature_live(signature_name(&name)) {
                let symbol = (of_sdk && symbol_signature_read(ctx, c, &stub.name))
                    .then(|| crate::own_sdk::native_key(m, &stub.name));
                let ty = covariance_stub_type(ctx, stub);
                let value = signature_value(ctx, types.rti(&ty));
                signatures.push(format!("{}: {value}", sig_key(&name, &types, c)));
                signatures.extend(symbol.map(|symbol| format!("{symbol}: {value}")));
            }
        }
        for stub in ctx.setter_stubs().of_application(c, i) {
            let (set, get) = setter_stub_accessors(ctx, m, &se, c, stub);
            checks.line(&set);
            if stub.getter {
                checks.line(&get);
            }
            if native(ctx.name(stub.name)) {
                accessors.push(js::string_literal(ctx.name(stub.name)));
            }
        }
        let checked = !checks.out.is_empty() || !signatures.is_empty();
        let copy = if own_fields.is_empty() && !checked {
            app.clone()
        } else {
            format!("{app}$copy")
        };
        // The class with the pairs, and the one under the checks.
        let pairs_class = match checked {
            true => format!("{app}$fields"),
            false => app.clone(),
        };
        let below = match own_fields.is_empty() {
            true => &copy,
            false => &pairs_class,
        };
        let fields_init = if own_fields.is_empty() {
            crate::emit_line!(w, "const {copy} = class {copy} extends {base} {{}};");
            if copy != app {
                crate::emit_line!(w, "dart.applyMixin({copy}, {mref});");
            }
            format!("if ({mref}[dart.mixinNew]) {mref}[dart.mixinNew].call(this);")
        } else {
            // `super` in these accessors is above the copied methods, which are in
            // `copy`: a helper there, with a key that is not that of one of the mixin's.
            let home = format!("t$copy${copy}$m");
            m.super_uses.start(home.clone(), "own super");
            let mut pairs = Writer {
                indent: 1,
                ..Writer::default()
            };
            let (mut late, mut aliases) = (Vec::new(), Vec::new());
            emit_field_accessors(
                ctx,
                m,
                mx,
                &own_fields,
                &native_member_names(ctx, mx),
                &mut pairs,
                &mut late,
                &mut aliases,
            );
            debug_assert!(late.is_empty(), "a repeated mixin's late field is virtual");
            let pairs = m.super_uses.suspend(&pairs.out);
            let (pairs, helpers) = m.super_uses.finish(pairs, "  ");
            let helpers = match helpers.as_str() {
                "" => helpers,
                _ => format!("\n{helpers}"),
            };
            crate::emit_line!(
                w,
                "const {copy} = class {copy} extends {base} {{{helpers}}};"
            );
            if !helpers.is_empty() {
                crate::emit_line!(w, "const {home} = {copy};");
            }
            crate::emit_line!(w, "dart.applyMixin({copy}, {mref});");
            crate::emit_line!(
                w,
                "const {pairs_class} = class {pairs_class} extends {copy} {{"
            );
            w.push_raw(&pairs);
            w.line("};");
            // The symbols that the mixin gives read the storages of the first
            // application.
            if !aliases.is_empty() {
                let names: Vec<String> = aliases.iter().map(|n| js::string_literal(n)).collect();
                crate::emit_line!(
                    w,
                    "dart.defineExtensionAccessors({pairs_class}, [{}]);",
                    names.join(", ")
                );
            }
            let mut init = Writer {
                indent: 1,
                ..Writer::default()
            };
            emit_field_inits(ctx, m, mx, &own_fields, &HashSet::default(), &mut init);
            format!("{{\n{}}}", init.out)
        };
        if checked {
            crate::emit_line!(w, "const {app} = class {app} extends {below} {{");
            w.push_raw(&checks.out);
            w.line("};");
        }
        for (names, define) in [(methods, "Methods"), (accessors, "Accessors")] {
            if !names.is_empty() {
                let names = names.join(", ");
                crate::emit_line!(w, "dart.defineExtension{define}({app}, [{names}]);");
            }
        }
        if !signatures.is_empty() {
            let signatures = signatures.join(", ");
            crate::emit_line!(
                w,
                "dart.setMethodSignature({app}, () => Object.setPrototypeOf({{{signatures}}}, dart.getMethods(Object.getPrototypeOf({app}))));"
            );
        }
        // Forwarding constructors to the superclass, which may be an
        // application too: it has the constructors that it forwards.
        let declares = base_class.map(|b| ctx.program.constructors_class(b).unwrap_or(b));
        let mut ctor_names = match declares {
            Some(b) if Some(b) != ctx.object => forwarded_constructor_names(ctx, b),
            _ => vec!["new"],
        };
        // Base with only factories: a `new` all the same (with a filter, only
        // if the base is instantiated).
        let base_without_ctor = declares.is_some_and(|b| {
            ctx.program
                .class(b)
                .constructors
                .values()
                .all(|f| ctx.program.function(*f).factory)
        });
        if ctor_names.is_empty()
            && (ctx.filter.is_none()
                || (base_without_ctor
                    && base_class
                        .is_some_and(|b| ctx.class_level(b) == crate::filter::Level::Instantiated)))
        {
            ctor_names.push("new");
        }
        for name in ctor_names {
            let n = static_member_name(name);
            let text = if base == "core.Object" {
                format!("function() {{ {fields_init} }}")
            } else {
                format!("function(...args) {{ {fields_init} {base}.{n}.apply(this, args); }}")
            };
            w.line(&constructor_assignment(ctx, c, &app, name, &n, &text));
        }
        if copy == app {
            crate::emit_line!(w, "dart.applyMixin({app}, {mref});");
        }
        base = app;
    }
    base
}

/// Initializers of declared fields (`int x = 0;` / `null`), except those already
/// initialized by `this.x` or by the initializer list.
/// Field initializations to `null`, in production chained in one statement
/// (`this.c = this.b = this.a = null;`, written backwards so that the
/// properties are still created in declaration order): the views of an ngdart
/// project initialize dozens of nullable fields in a row.
/// A trusted plain `late` field ([`FieldInfo::undefined_init`]) starts as
/// `undefined` in a chain of its own (`this.b = this.a = void 0;`), still in
/// declaration order.
#[derive(Default)]
struct NullInits {
    production: bool,
    targets: Vec<String>,
    /// The chain in `targets` is of `void 0`, not of `null`.
    undefined: bool,
}

/// Bound expression depth independently of the number of fields in a class.
const MAX_NULL_INITIALIZER_CHAIN: usize = 128;

impl NullInits {
    fn push(&mut self, target: String, undefined: bool, body: &mut Writer) {
        if undefined != self.undefined {
            self.flush(body);
            self.undefined = undefined;
        }
        if self.production {
            self.targets.push(target);
            // A single enormous assignment chain exceeds JavaScript parsers'
            // stacks. Each batch still creates properties in declaration order.
            if self.targets.len() >= MAX_NULL_INITIALIZER_CHAIN {
                self.flush(body);
            }
        } else {
            crate::emit_line!(body, "{target} = {};", self.value());
        }
    }

    fn value(&self) -> &'static str {
        if self.undefined { "void 0" } else { "null" }
    }

    fn flush(&mut self, body: &mut Writer) {
        if !self.targets.is_empty() {
            self.targets.reverse();
            crate::emit_line!(body, "{} = {};", self.targets.join(" = "), self.value());
            self.targets.clear();
        }
    }
}

fn emit_field_inits(
    ctx: &Ctx,
    m: &ModState,
    c: ClassId,
    fields: &[FieldInfo],
    skip: &HashSet<String>,
    body: &mut Writer,
) {
    let mut nulls = NullInits {
        production: ctx.production(),
        ..NullInits::default()
    };
    for f in fields {
        if skip.contains(&f.name) || f.helper {
            continue;
        }
        let target = match &f.storage {
            Some(s) => format!("this[{s}]"),
            None => format!(
                "this{}",
                js::prop_access(&crate::body::js_member_name(&f.name))
            ),
        };
        match f.init {
            Some(i) if !f.late => {
                nulls.flush(body);
                let mut e = FnEmitter::new(ctx, m, f.unit, Some(c), false);
                let (js, _) = e.emit_expr(i, Some(&f.ty));
                // Each initializer has its own emitter, whose temporaries go
                // in a block of their own.
                let block = !e.temps.is_empty();
                if block {
                    body.line(&format!("{{ let {};", e.temps.join(", ")));
                }
                for line in e.w.out.lines() {
                    body.line(line);
                }
                crate::emit_line!(body, "{target} = {};", js.code);
                if block {
                    body.line("}");
                }
            }
            _ => nulls.push(target, f.undefined_init, body),
        }
    }
    nulls.flush(body);
}

/// Whether the generative constructor `ctor` stores the class's fields for the
/// first time in their declaration order without the leading `null`s: first
/// the fields it does not `skip` (their initializers, in order, by
/// [`emit_field_inits`]), then the `this.x` parameters and the field
/// initializers of its list, in that order (what the constructor emits after
/// them).
fn const_stores_in_order(
    ctx: &Ctx,
    fields: &[FieldInfo],
    ctor: &ast::Constructor,
    skip: &HashSet<String>,
) -> bool {
    let mut order: Vec<String> = fields
        .iter()
        .filter(|f| !f.helper && !skip.contains(&f.name))
        .map(|f| f.name.clone())
        .collect();
    let mut stored = |name: String| {
        if fields.iter().any(|f| f.name == name) && !order.contains(&name) {
            order.push(name);
        }
    };
    for p in ctor.parameters.iter() {
        if p.this_
            && let Some(n) = p.name
        {
            stored(ctx.name(n.sym).to_string());
        }
    }
    for i in ctor.initializers.iter() {
        if let ast::Initializer::Field { name, .. } = i {
            stored(ctx.name(name.sym).to_string());
        }
    }
    let declared: Vec<&String> = fields
        .iter()
        .filter(|f| !f.helper)
        .map(|f| &f.name)
        .collect();
    order.iter().collect::<Vec<_>>() == declared
}

/// The body of a `mixin` shell: empty (as it always was), or its statics.
fn mixin_shell(w: &Writer) -> String {
    if w.out.is_empty() {
        String::new()
    } else {
        format!("\n{}", w.out)
    }
}

/// The class is a named mixin application (`class C = S with M;`).
fn is_mixin_application(ctx: &Ctx, c: ClassId) -> bool {
    let Some(d) = ctx.program.class(c).decl else {
        return false;
    };
    matches!(&ctx.program.unit(d.unit).ast.decl(d.decl).kind, ast::DeclKind::Class(k) if k.mixin_application)
}

/// Is `ctor` the elaborated primary constructor (Dart 3.13) of class `c`?
fn is_primary_constructor(ctx: &Ctx, c: ClassId, ctor: &ast::Constructor) -> bool {
    let Some(d) = ctx.program.class(c).decl else {
        return false;
    };
    let ast = &ctx.program.unit(d.unit).ast;
    let primary = match &ast.decl(d.decl).kind {
        ast::DeclKind::Class(k) => k.primary_constructor,
        ast::DeclKind::Enum(k) => k.primary_constructor,
        _ => None,
    };
    primary.is_some_and(|mid| matches!(&ast.member(mid).kind, ast::MemberKind::Constructor(k) if std::ptr::eq(k, ctor)))
}

/// Field initializers emitted by the constructor's own emitter (primary
/// constructor): its parameters are in scope.
fn emit_field_inits_in_constructor(
    e: &mut FnEmitter,
    fields: &[FieldInfo],
    skip: &HashSet<String>,
    body: &mut Writer,
) {
    let mut nulls = NullInits {
        production: e.ctx.production(),
        ..NullInits::default()
    };
    for f in fields {
        if skip.contains(&f.name) || f.helper {
            continue;
        }
        let target = match &f.storage {
            Some(s) => format!("this[{s}]"),
            None => format!(
                "this{}",
                js::prop_access(&crate::body::js_member_name(&f.name))
            ),
        };
        match f.init {
            Some(i) if !f.late => {
                nulls.flush(body);
                let (js, _) = e.emit_expr(i, Some(&f.ty));
                flush_stmts(e, body);
                crate::emit_line!(body, "{target} = {};", js.code);
            }
            _ => nulls.push(target, f.undefined_init, body),
        }
    }
    nulls.flush(body);
}

fn emit_super_call_default(ctx: &Ctx, m: &ModState, c: ClassId, body: &mut Writer) {
    let class = ctx.program.class(c);
    let sup = match ctx.superclass_of(c) {
        Some(s) if Some(s) != ctx.object => Some(s),
        _ => None,
    };
    if sup.is_none() && ctx.mixins_of(c).is_empty() {
        return;
    }
    let tmp = FnEmitter::new(
        ctx,
        m,
        class.decl.map(|d| d.unit).unwrap_or(UnitId(0)),
        None,
        true,
    );
    let sref = sup
        .map(|s| tmp.class_ref(s))
        .unwrap_or_else(|| "core.Object".to_string());
    let sgeneric = sup.is_some_and(|s| ctx.requires_rti(s));
    if ctx.mixins_of(c).is_empty() && sup.is_some_and(|s| trivial_constructor(ctx, c, s, None)) {
        return;
    }
    let base = mixin_base_ref(ctx, c, &sref);
    if sgeneric {
        crate::emit_line!(body, "{base}.new.call(this, null);");
    } else {
        crate::emit_line!(body, "{base}.new.call(this);");
    }
}

/// Production: whether the generative constructor `sym` of `s` does nothing
/// when its subclass `c` calls it without arguments, so the `super()` call can
/// be left out: no parameters, no initializers, an empty body, no instance
/// fields to initialize, no mixin applications, and a superclass constructor
/// (the implicit `super()`) that does nothing either. It may have type arguments
/// only when `c` does: the constructor of `c` has then recorded its own in
/// `$ti`, which those of its superclasses keep.
/// `DARTFORGE_JSPROD_EMPTY_SUPER_CALLS=0` keeps every call, but that of a class
/// whose `$ti` is a getter (`Ctx::typed_by_elements`).
fn trivial_constructor(
    ctx: &Ctx,
    c: ClassId,
    s: ClassId,
    sym: Option<dartforge_intern::SymbolId>,
) -> bool {
    fn go(ctx: &Ctx, typed: bool, s: ClassId, sym: dartforge_intern::SymbolId, depth: u32) -> bool {
        if Some(s) == ctx.object {
            return true;
        }
        let class = ctx.program.class(s);
        if depth > 64
            || class.kind != ClassKind::Class
            || !typed && ctx.requires_rti(s)
            || !ctx.mixins_of(s).is_empty()
            || ctx.is_js_class(s)
            || class
                .fields
                .iter()
                .any(|&v| !ctx.program.variable(v).static_)
        {
            return false;
        }
        let Some(&fid) = class.constructors.get(&sym) else {
            return false;
        };
        let func = ctx.program.function(fid);
        if func.factory || func.external && func.patched_by.is_none() {
            return false;
        }
        let node = func
            .patched_by
            .map_or(func.node, |p| ctx.program.function(p).node);
        let implicit_super = match node {
            FunctionRef::Constructor { unit, member } => {
                let ast = &ctx.program.unit(unit).ast;
                let MemberKind::Constructor(ctor) = &ast.member(member).kind else {
                    return false;
                };
                let empty_body = match ctor.body {
                    FunctionBody::Empty => true,
                    FunctionBody::Block(b) => {
                        matches!(&ast.stmt(b).kind, ast::StmtKind::Block(v) if v.is_empty())
                    }
                    _ => false,
                };
                if ctor.external
                    || ctor.factory
                    || !ctor.parameters.is_empty()
                    || !ctor.initializers.is_empty()
                    || ctor.redirect.is_some()
                    || !empty_body
                {
                    return false;
                }
                true
            }
            FunctionRef::None => func.kind == FunctionKind::SyntheticConstructor,
            _ => false,
        };
        implicit_super
            && match ctx.superclass_of(s) {
                None => true,
                Some(sup) => (ctx.empty_sym).is_some_and(|e| go(ctx, typed, sup, e, depth + 1)),
            }
    }
    ctx.production()
        && (ctx.typed_by_elements(c)
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_EMPTY_SUPER_CALLS")
                .is_none_or(|v| v != "0"))
        && sym
            .or(ctx.empty_sym)
            .is_some_and(|sym| go(ctx, ctx.requires_rti(c), s, sym, 0))
}

/// The interface member's type expressed in the forwarding class's parameters: that of
/// the combined member, where `c` passes the member to `noSuchMethod`.
fn forwarded_member_type(ctx: &Ctx, c: ClassId, kind: crate::ctx::MemberKind) -> Ty {
    use crate::ctx::MemberKind;
    if let MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f) = kind {
        let made = ctx.forwarder(c, f);
        if let Some(combined) = made.ty.filter(|_| made.function == f) {
            match (kind, seen_from(ctx, c, made.class, ctx.ty_of(combined))) {
                (MemberKind::Method(_), ty) => return ty,
                (MemberKind::Getter(_), Ty::Fn { ret, .. }) => return *ret,
                (_, Ty::Fn { mut pos, .. }) if pos.len() == 1 => return pos.remove(0),
                _ => {}
            }
        }
    }
    let (owner, raw) = match kind {
        MemberKind::Method(f) => (ctx.program.function(f).class, ctx.fn_ty(f)),
        MemberKind::Getter(f) => (
            ctx.program.function(f).class,
            ctx.ty_of(ctx.outline.functions[f.0 as usize].return_type),
        ),
        MemberKind::Setter(f) => (
            ctx.program.function(f).class,
            ctx.program.function(f).variable.map_or_else(
                || {
                    ctx.outline.functions[f.0 as usize]
                        .parameters
                        .first()
                        .map_or(Ty::Dynamic, |p| ctx.ty_of(p.ty))
                },
                |v| ctx.var_ty(v),
            ),
        ),
        MemberKind::Field(v) => (ctx.program.variable(v).class, ctx.var_ty(v)),
    };
    match owner {
        Some(owner) => seen_from(ctx, c, owner, raw),
        None => raw,
    }
}

/// The type of the method of `c` that forwards `fid` to `noSuchMethod`, as the CFE
/// makes it (`_createNoSuchMethodForwarder`) from the combined member of the interface:
/// an optional parameter without a default is `null` when it is omitted, so it takes
/// `null` whatever its type is, and a covariant one is `Object?`, because the method
/// checks it.
pub(crate) fn forwarder_type(ctx: &Ctx, c: ClassId, fid: FunctionElementId) -> Ty {
    let mut ty = forwarded_member_type(ctx, c, crate::ctx::MemberKind::Method(fid));
    let covariant = covariant_parameters(ctx, c, fid);
    for (i, p) in crate::own_sdk::ast_params(ctx, fid).iter().enumerate() {
        let covariant = covariant.iter().any(|(k, _)| *k == i);
        let required = p.kind == ast::ParameterKind::Required || p.required;
        if !covariant && (required || p.default_value.is_some()) {
            continue;
        }
        if let Some(t) = parameter_type(ctx, &mut ty, i, p) {
            *t = match ctx.object {
                Some(class) if covariant => Ty::Iface {
                    class,
                    args: Vec::new(),
                    nullable: true,
                },
                _ => t.with_nullable(true),
            };
        }
    }
    ty
}

/// The default type arguments of the method of `c` that forwards the generic `fid`, in
/// the type parameters of `c`. None of a method that is not generic.
fn forwarder_defaults(ctx: &Ctx, c: ClassId, fid: FunctionElementId) -> Vec<Ty> {
    let method = crate::ctx::MemberKind::Method(fid);
    let type_params = type_parameters(forwarded_member_type(ctx, c, method));
    // The bounds are in the type parameters of `c`, and the defaults that the analysis
    // recorded in those of the class that the type comes from.
    let made = ctx.forwarder(c, fid);
    let from = match made.ty {
        Some(_) if made.function == fid => made.class,
        _ => ctx.program.function(fid).class.unwrap_or(c),
    };
    let of_class = |k: ClassId, id| ctx.class_params[k.0 as usize].iter().any(|p| p.id == id);
    let keep = |id| of_class(c, id) || of_class(from, id);
    (ctx.default_arguments(&type_params, keep).into_iter())
        .map(|d| seen_from(ctx, c, from, d))
        .collect()
}

/// The checks of the method of `c` that forwards `fid`: the one that the class of the
/// method declares is that declaration, with its `dart2js` pragmas.
fn forwarder_checks(ctx: &Ctx, c: ClassId, fid: FunctionElementId) -> crate::checks::Checks {
    use crate::checks::Checks;
    let f = ctx.program.function(fid);
    if f.class != Some(ctx.forwarder(c, fid).class) {
        return Checks::level_default(ctx);
    }
    match f.variable {
        Some(v) => Checks::of_variable(ctx, v),
        None => Checks::of_function(ctx, fid),
    }
}

/// The type that the function type `ty` has for `p`, the parameter `i` of a declaration.
fn parameter_type<'t>(
    ctx: &Ctx,
    ty: &'t mut Ty,
    i: usize,
    p: &ast::Parameter,
) -> Option<&'t mut Ty> {
    let Ty::Fn {
        pos, opt, named, ..
    } = ty
    else {
        return None;
    };
    if p.kind != ast::ParameterKind::Named {
        return pos.iter_mut().chain(opt.iter_mut()).nth(i);
    }
    let name = ctx.name(p.external_name()?.sym);
    (named.iter_mut())
        .find(|(n, _, _)| n == name)
        .map(|(_, t, _)| t)
}

fn type_parameters(ty: Ty) -> Vec<crate::ty::TyParam> {
    match ty {
        Ty::Fn { type_params, .. } => type_params,
        _ => Vec::new(),
    }
}

/// The parameters of `fid` that the method of `c` forwarding it checks, by index,
/// with their types in the parameters of `c`.
fn covariant_parameters(ctx: &Ctx, c: ClassId, fid: FunctionElementId) -> Vec<(usize, Ty)> {
    let owner = ctx.program.function(fid).class.unwrap_or(c);
    let made_for = ctx.forwarder(c, fid).class;
    let mut combined = forwarded_member_type(ctx, c, crate::ctx::MemberKind::Method(fid));
    (crate::own_sdk::ast_params(ctx, fid).iter().enumerate())
        .filter(|&(i, p)| {
            crate::own_sdk::param_covariant_in(ctx, owner, fid, i)
                || crate::own_sdk::overrides_covariant(ctx, made_for, fid, i, p)
        })
        .filter_map(|(i, p)| Some((i, parameter_type(ctx, &mut combined, i, p)?.clone())))
        .collect()
}

/// The checks of the type parameters of `fid` whose bounds mention the type
/// parameters of its class, or whose bounds in a method that it overrides do, in the
/// method of `c` that forwards it: `name(i)` is the type argument `i`.
fn forwarded_bound_checks(
    e: &FnEmitter,
    c: ClassId,
    fid: FunctionElementId,
    name: impl Fn(usize) -> String,
) -> String {
    use crate::own_sdk::{is_top, occurs_covariantly, overrides_class_bounded};
    let ctx = e.ctx;
    let owner = ctx.program.function(fid).class.unwrap_or(c);
    let ids = ctx.covariant_param_ids(owner);
    let made_for = ctx.forwarder(c, fid).class;
    let mut out = String::new();
    let method = crate::ctx::MemberKind::Method(fid);
    let combined = type_parameters(forwarded_member_type(ctx, c, method));
    let type_params = &ctx.outline.functions[fid.0 as usize].type_params;
    for (i, (&p, seen)) in type_params.iter().zip(combined).enumerate() {
        let p = ctx.ty_param_of(p);
        let bound = *seen.bound;
        if !is_top(ctx, &bound)
            && (occurs_covariantly(&p.bound, &ids, true)
                || overrides_class_bounded(ctx, made_for, fid, i))
        {
            out.push_str(&format!(
                "dart.checkTypeBound({}, {}, {}); ",
                name(i),
                e.rti(&bound),
                js::string_literal(&p.name)
            ));
        }
    }
    out
}

/// The type `raw` of a declaration of `owner`, a supertype of `c`, in the
/// parameters of `c`.
fn seen_from(ctx: &Ctx, c: ClassId, owner: ClassId, raw: Ty) -> Ty {
    let Some(Ty::Iface { args, .. }) = ctx.as_super(&ctx.this_ty(c), owner) else {
        return raw;
    };
    let map: HashMap<u32, Ty> = ctx.class_params[owner.0 as usize]
        .iter()
        .map(|p| p.id)
        .zip(args.iter().cloned())
        .collect();
    raw.subst(&map)
}

/// The checks of the thrower that `c` has for `fid`, a private method of a
/// supertype of another library: the CFE's forwarder checks the covariant
/// parameters, and the bounds that mention the type parameters of the class,
/// before it throws. The thrower receives every argument in `args`: the type
/// arguments, the positional ones and the object of the named ones.
fn thrower_checks(e: &mut FnEmitter, c: ClassId, fid: FunctionElementId) -> String {
    let ctx = e.ctx;
    if !e.checks.parameters {
        return String::new();
    }
    let data = &ctx.outline.functions[fid.0 as usize];
    let outer = e.fn_type_params.len();
    let method = crate::ctx::MemberKind::Method(fid);
    let combined = type_parameters(forwarded_member_type(ctx, c, method));
    for (i, p) in combined.iter().enumerate() {
        e.fn_type_params.push((p.id, format!("args[{i}]")));
    }
    let mut out = forwarded_bound_checks(e, c, fid, |i| format!("args[{i}]"));
    let first = data.type_params.len();
    let parameters = crate::own_sdk::ast_params(ctx, fid);
    let positional = parameters
        .iter()
        .filter(|p| p.kind != ast::ParameterKind::Named)
        .count();
    for (i, ty) in covariant_parameters(ctx, c, fid) {
        if crate::own_sdk::is_top(ctx, &ty) {
            continue;
        }
        let p = &parameters[i];
        let rti = e.rti(&ty);
        let at = first + i;
        // Without a default, an omitted one is a `null` that the type refuses.
        let given = |passed: String, value: String| match p.default_value {
            Some(_) => format!("if ({passed}) {rti}[_as]({value}); "),
            None => format!("{rti}[_as]({passed} ? {value} : null); "),
        };
        out.push_str(&match p.kind {
            ast::ParameterKind::Required => format!("{rti}[_as](args[{at}]); "),
            ast::ParameterKind::Optional => {
                given(format!("args.length > {at}"), format!("args[{at}]"))
            }
            ast::ParameterKind::Named => {
                let Some(name) = p.external_name().or(p.name) else {
                    continue;
                };
                let key = ctx.named_key(ctx.name(name.sym));
                let options = format!("args[{}]", first + positional);
                given(
                    format!("{options} && {}", js::has_named(&options, &key)),
                    format!("{options}{}", js::prop_access(&key)),
                )
            }
        });
    }
    e.fn_type_params.truncate(outer);
    out
}

/// Does the class itself get `[Symbol.iterator]`, which a spread and the `for`
/// of the development profile read? It goes in the first class of the chain that
/// has an `iterator` for an `Iterable`: written there, inherited from a class
/// that is not an `Iterable`, brought by a mixin or forwarded to `noSuchMethod`.
fn declares_js_iterator(ctx: &Ctx, c: ClassId) -> bool {
    let class = ctx.program.class(c);
    let Some(iterable) = ctx.iterable_.filter(|it| ctx.is_subclass(c, *it)) else {
        return false;
    };
    // The classes that apply a `mixin` get their own.
    if class.kind == ClassKind::Mixin
        || crate::own_sdk::is_native_class(ctx, c)
        || ctx.class_level(c) != crate::filter::Level::Instantiated
    {
        return false;
    }
    let declared = (ctx.sym("iterator")).is_some_and(|s| class.instance_members.contains_key(&s));
    // An abstract class that only names the interface leaves it to its subclasses.
    (declared || !class.modifiers.is_abstract()) && !inherits_js_iterator(ctx, c, iterable)
}

/// Does a superclass or a mixin of `c` bring `[Symbol.iterator]`?
fn inherits_js_iterator(ctx: &Ctx, c: ClassId, iterable: ClassId) -> bool {
    let brings = |x: ClassId| {
        if ctx.sdk.is_none() && ctx.program.library(ctx.lib_of_class(x)).is_sdk {
            // The runtime of the development profile is the one of DDC.
            return ctx.is_subclass(x, iterable);
        }
        declares_js_iterator(ctx, x) || inherits_js_iterator(ctx, x, iterable)
    };
    ctx.superclass_of(c)
        .filter(|s| Some(*s) != ctx.object)
        .into_iter()
        .chain(ctx.program.class(c).mixin_classes.iter().copied())
        .any(brings)
}

/// Production: `Object.prototype[dartx.toString]` calls `this.toString()`
/// instead of being `Object`'s own `toString`, and the classes that cannot
/// sit in a native prototype chain drop their `dartx.toString` alias: the
/// runtime's `dart.str`/`dart.toString` read `o[dartx.toString]`, which then
/// reaches the object's own JavaScript `toString` (the Dart override, or
/// `Object`'s). A tear-off through the symbol binds the JavaScript
/// `toString` of a Dart object (`toStringTearoff`, patched), so it equals
/// the other tear-offs of the same method. `dartx._equals` and
/// `dartx.hashCode` keep their aliases: the hash collections compare
/// `o[dartx._equals]` with `Object`'s to choose identity semantics. The native chains keep their aliases, which
/// `registerExtension` copies onto the JavaScript prototypes.
/// `DARTFORGE_JSPROD_TOSTRING_FORWARDER=0` keeps every alias.
fn object_member_forwarders(ctx: &Ctx) -> bool {
    ctx.production()
        && ctx.sdk.is_some()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_TOSTRING_FORWARDER")
            .is_none_or(|v| v != "0")
        && !ctx.has_live_super_to_string()
}

/// `c`, one of its superclasses or one of their mixins (but `Object`) sits
/// in the prototype chain of a native class: its `dartx` aliases stay, and so
/// do those of its subclasses (an ancestor's alias would shadow the
/// inherited forwarder).
fn in_or_under_native_chain(ctx: &Ctx, c: ClassId) -> bool {
    let mut k = Some(c);
    let mut depth = 0;
    while let Some(x) = k {
        if Some(x) == ctx.object {
            return false;
        }
        if depth > 256
            || ctx.in_native_chain(x)
            || ctx.mixins_of(x).iter().any(|m| ctx.in_native_chain(*m))
        {
            return true;
        }
        depth += 1;
        k = ctx.superclass_of(x);
    }
    false
}

/// If the class has mixins, the constructor of the immediate superclass is that of the last application.
fn mixin_base_ref(ctx: &Ctx, c: ClassId, sref: &str) -> String {
    if ctx.mixins_of(c).is_empty() {
        sref.to_string()
    } else {
        format!("{}$mixin{}", ctx.class_name(c), ctx.mixins_of(c).len() - 1)
    }
}

/// Text `function(params) { ... }` of a generative constructor.
fn emit_constructor(
    ctx: &Ctx,
    m: &ModState,
    c: ClassId,
    unit: UnitId,
    ctor: &ast::Constructor,
    fields: &[FieldInfo],
    generic: bool,
    is_enum: bool,
) -> String {
    let class = ctx.program.class(c);
    let mut e = FnEmitter::new(ctx, m, unit, Some(c), false);
    e.explicit_super = true;
    e.in_constructor = true;
    let ctor_sym = ctx.constructor_symbol(ctor.name);
    let fid = ctor_sym.and_then(|s| class.constructors.get(&s).copied());
    if let Some(f) = fid {
        e.checks = crate::checks::Checks::of_function(ctx, f);
    }
    let sig = fid.map(|f| ctx.fn_ty(f));
    e.constructor = fid;
    let (pjs, prologue) = e.declare_params(&ctor.parameters, sig.as_ref());
    let mut params: Vec<String> = Vec::new();
    if is_enum {
        params.push("t$index".into());
        params.push("t$name".into());
    }
    if generic {
        params.push("_ti".into());
    }
    if !pjs.is_empty() {
        params.push(pjs);
    }
    let mut body = Writer {
        indent: 1,
        ..Writer::default()
    };
    for line in prologue.lines() {
        body.line(line);
    }
    if ctx.typed_by_elements(c) {
        body.line(&format!("{} = _ti;", e.type_of_the_elements()));
    } else if generic {
        body.line("this.$ti = this.$ti || _ti || dart.getReifiedType(this);");
    }
    // Redirection `: this(...)`.
    let redirect = ctor.initializers.iter().find_map(|i| match i {
        ast::Initializer::Redirect {
            constructor,
            arguments,
            ..
        } => Some((constructor, arguments)),
        _ => None,
    });
    let cref = e.class_ref(c);
    if let Some((target, args)) = redirect {
        let tname = target
            .map(|n| static_member_name(ctx.name(n.sym)))
            .unwrap_or("new".into());
        let tsym = ctx.constructor_symbol(*target);
        let tsig = e.initializer_signature(c, c, tsym);
        let (arg_js, _, _) = e.emit_args_for(&tsig, args, None);
        let mut all: Vec<String> = vec!["this".into()];
        if is_enum {
            all.push("t$index".into());
            all.push("t$name".into());
        }
        if generic {
            all.push("null".into());
        }
        all.extend(arg_js);
        for line in e.w.out.lines() {
            body.line(line);
        }
        body.line(&format!("{cref}.{tname}.call({});", all.join(", ")));
        let mut text = String::new();
        text.push_str(&format!("function({}) {{\n", params.join(", ")));
        if !e.temps.is_empty() {
            text.push_str(&format!("  let {};\n", e.temps.join(", ")));
        }
        text.push_str(&body.out);
        text.push('}');
        return text;
    }
    // Field initializers run first (even when `this.x` or the list overwrite
    // them); fields without an initializer that will be assigned do not need the
    // initial `null`.
    let mut skip: HashSet<String> = HashSet::default();
    for p in ctor.parameters.iter() {
        if p.this_ {
            if let Some(n) = p.name {
                let name = ctx.name(n.sym).to_string();
                if fields.iter().any(|f| f.name == name && f.init.is_none()) {
                    skip.insert(name);
                }
            }
        }
    }
    for i in ctor.initializers.iter() {
        if let ast::Initializer::Field { name, .. } = i {
            let name = ctx.name(name.sym).to_string();
            if fields.iter().any(|f| f.name == name && f.init.is_none()) {
                skip.insert(name);
            }
        }
    }
    // A `const` constructor stores every field in declaration order first:
    // the runtime canonicalizes constants by their properties in insertion
    // order, which must not depend on the constructor that made them.
    // Production: when this constructor's own stores already come in
    // declaration order, the `null`s add nothing to the order, and they would
    // cost: V8 gives a field first stored as `null` the general
    // representation, so every `double` stored into it afterwards is boxed
    // (`DARTFORGE_JSPROD_CONST_ORDER=0` keeps them).
    if ctor.const_
        && !(ctx.production()
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_CONST_ORDER")
                .is_none_or(|v| v != "0")
            && const_stores_in_order(ctx, fields, ctor, &skip))
    {
        skip.clear();
    }
    if is_primary_constructor(ctx, c, ctor) {
        // Primary constructor (3.13): the non-`late` field initializers are in
        // the scope of its parameters ("primary initializer scope"). Emitted by
        // the constructor's own emitter, which already declared them — that is
        // what DDC does (`this[up] = cru[$toUpperCase]()`).
        emit_field_inits_in_constructor(&mut e, fields, &skip, &mut body);
    } else {
        emit_field_inits(ctx, m, c, fields, &skip, &mut body);
    }
    // `this.x` params.
    for p in ctor.parameters.iter() {
        if p.this_ {
            if let Some(n) = p.name {
                let name = ctx.name(n.sym).to_string();
                let target = field_target(fields, &name);
                let jsn = e.param_js_name(n);
                crate::emit_line!(body, "{target} = {jsn};");
                mark_set(fields, &name, &mut body);
            }
        }
    }
    // Initializer list.
    let mut super_call: Option<String> = None;
    for i in ctor.initializers.iter() {
        match i {
            ast::Initializer::Field { name, value, .. } => {
                let n = ctx.name(name.sym).to_string();
                let fty = fields.iter().find(|f| f.name == n).map(|f| f.ty.clone());
                let (js, _) = e.emit_expr(*value, fty.as_ref());
                flush_stmts(&mut e, &mut body);
                let target = field_target(fields, &n);
                crate::emit_line!(body, "{target} = {};", js.code);
                mark_set(fields, &n, &mut body);
            }
            ast::Initializer::Assert { .. } if ctx.filter.is_some_and(|f| !f.keep_asserts()) => {}
            ast::Initializer::Assert {
                condition, message, ..
            } => {
                let cjs = e.emit_cond(*condition).0.code;
                let msg = message
                    .map(|mm| e.emit_expr(mm, None).0.code)
                    .unwrap_or("null".into());
                flush_stmts(&mut e, &mut body);
                crate::emit_line!(
                    body,
                    "if (!({cjs})) dart.assertFailed({msg}, null, 0, 0, \"\");"
                );
            }
            ast::Initializer::Super {
                constructor,
                arguments,
                ..
            } => {
                let sup = ctx.superclass_of(c);
                if let Some(s) = sup {
                    if Some(s) != ctx.object {
                        let sname = constructor
                            .map(|n| static_member_name(ctx.name(n.sym)))
                            .unwrap_or("new".into());
                        let ssym = ctx.constructor_symbol(*constructor);
                        let ssig = e.initializer_signature(c, s, ssym);
                        let (arg_js, _, _) = e.emit_args_for(&ssig, arguments, None);
                        flush_stmts(&mut e, &mut body);
                        let sref = e.class_ref(s);
                        let base = mixin_base_ref(ctx, c, &sref);
                        let mut all: Vec<String> = vec!["this".into()];
                        if is_enum {
                            all.push("t$index".into());
                            all.push("t$name".into());
                        } else if ctx.requires_rti(s) {
                            all.push("null".into());
                        }
                        // Positional `super.x` go after the explicit ones; named ones join `opts`.
                        let mut pos_js: Vec<String> = Vec::new();
                        let mut named_js: Vec<String> = Vec::new();
                        let mut opts_js: Option<String> = None;
                        for a in arg_js {
                            if a.starts_with('{') && a.ends_with('}') {
                                opts_js = Some(a);
                            } else {
                                pos_js.push(a);
                            }
                        }
                        // With a positional `super.x` the call may have no positional
                        // argument: what is there stands for those not given.
                        if (ctor.parameters.iter())
                            .any(|p| p.super_ && p.kind != ast::ParameterKind::Named)
                        {
                            pos_js.clear();
                        }
                        for p in ctor.parameters.iter().filter(|p| p.super_) {
                            let Some(n) = p.name else { continue };
                            let jsn = e.param_js_name(n);
                            if p.kind == ast::ParameterKind::Named {
                                named_js.push(format!(
                                    "{}: {jsn}",
                                    js::prop_key(&ctx.named_key(ctx.name(n.sym)))
                                ));
                            } else {
                                pos_js.push(jsn);
                            }
                        }
                        all.extend(pos_js);
                        match (opts_js, named_js.is_empty()) {
                            (Some(o), true) => all.push(o),
                            (Some(o), false) => {
                                let named = named_js.join(", ");
                                all.push(if ctx.legacy_browsers() {
                                    // `o` is a literal, a new object.
                                    format!("Object.assign({o}, {{{named}}})")
                                } else {
                                    format!("{{...{o}, {named}}}")
                                })
                            }
                            (None, false) => all.push(format!("{{{}}}", named_js.join(", "))),
                            (None, true) => {}
                        }
                        // An empty constructor called without arguments
                        // (`trivial_constructor`) needs no call.
                        let trivial = !is_enum
                            && ctx.mixins_of(c).is_empty()
                            && arguments.args.is_empty()
                            && !ctor.parameters.iter().any(|p| p.super_)
                            && trivial_constructor(ctx, c, s, constructor.map(|n| n.sym));
                        super_call = if trivial {
                            Some(String::new())
                        } else {
                            Some(format!("{base}.{sname}.call({});", all.join(", ")))
                        };
                    }
                }
            }
            ast::Initializer::Redirect { .. } => {}
        }
    }
    // `super.x` params (Dart 2.17) → passed to the super constructor.
    if super_call.is_none() {
        if is_enum {
            m.use_sdk("core");
            let base = mixin_base_ref(ctx, c, "core._Enum");
            super_call = Some(format!("{base}.new.call(this, t$index, t$name);"));
        } else if ctx.superclass_of(c).is_none_or(|s| Some(s) == ctx.object)
            && !ctx.mixins_of(c).is_empty()
        {
            let base = mixin_base_ref(ctx, c, "core.Object");
            super_call = Some(format!("{base}.new.call(this);"));
        } else if let Some(s) = ctx.superclass_of(c) {
            if Some(s) != ctx.object
                && !(ctx.mixins_of(c).is_empty()
                    && !ctor.parameters.iter().any(|p| p.super_)
                    && trivial_constructor(ctx, c, s, None))
            {
                let sref = e.class_ref(s);
                let base = mixin_base_ref(ctx, c, &sref);
                let mut super_params: Vec<String> = Vec::new();
                let mut super_named: Vec<String> = Vec::new();
                for p in ctor.parameters.iter().filter(|p| p.super_) {
                    let Some(n) = p.name else { continue };
                    let jsn = e.param_js_name(n);
                    if p.kind == ast::ParameterKind::Named {
                        let named_key = ctx.named_key(ctx.name(n.sym));
                        let key = js::prop_key(&named_key);
                        super_named.push(format!("{key}: {jsn}"));
                    } else {
                        super_params.push(jsn);
                    }
                }
                let mut all: Vec<String> = vec!["this".into()];
                if ctx.requires_rti(s) {
                    all.push("null".into());
                }
                all.extend(super_params);
                if !super_named.is_empty() {
                    // Optional positionals of the super constructor omitted before `opts`.
                    let ssym = ctx.empty_sym;
                    if let Some(sfid) =
                        ssym.and_then(|x| ctx.program.class(s).constructors.get(&x).copied())
                    {
                        let n_pos = ctx.outline.functions[sfid.0 as usize]
                            .parameters
                            .iter()
                            .filter(|p| p.kind != ast::ParameterKind::Named)
                            .count();
                        while all.len() - 1 - (if ctx.requires_rti(s) { 1 } else { 0 }) < n_pos {
                            all.push("void 0".into());
                        }
                    }
                    all.push(format!("{{{}}}", super_named.join(", ")));
                }
                super_call = Some(format!("{base}.new.call({});", all.join(", ")));
            }
        }
    }
    if let Some(sc) = super_call.filter(|sc| !sc.is_empty()) {
        body.line(&sc);
    }
    // In the body, the `x` of `this.x` refers to the field.
    for p in ctor.parameters.iter() {
        if p.this_ {
            if let Some(n) = p.name {
                for sc in e.scopes.iter_mut() {
                    sc.remove(&n.sym);
                }
            }
        }
    }
    // Body.
    e.emit_body(&ctor.body);
    flush_stmts(&mut e, &mut body);
    let mut text = String::new();
    text.push_str(&format!("function({}) {{\n", params.join(", ")));
    if !e.temps.is_empty() {
        text.push_str(&format!("  let {};\n", e.temps.join(", ")));
    }
    text.push_str(&body.out);
    text.push('}');
    text
}

pub(crate) fn flush_stmts(e: &mut FnEmitter, body: &mut Writer) {
    let out = std::mem::take(&mut e.w.out);
    for line in out.lines() {
        body.line(line);
    }
}

/// Whether a superclass of `c` has a static `name` (its Dart name, before any
/// escape) that is an accessor on its constructor function: `C.name = v` would
/// call the inherited setter, or fail without one. Methods and constructors are
/// writable data properties.
fn inherits_static_accessor(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    use crate::ctx::MemberKind::{Field, Getter, Setter};

    std::iter::successors(ctx.superclass_of(c), |&k| ctx.superclass_of(k))
        .take_while(|&k| Some(k) != ctx.object)
        .any(|k| {
            matches!(
                ctx.declared_static(k, name, false),
                Some(Field(_) | Getter(_))
            ) || matches!(
                ctx.declared_static(k, name, true),
                Some(Setter(f)) if ctx.fn_state(f) != crate::filter::State::Dead
            )
        })
}

/// `(C.name = f).prototype = C.prototype;`, or a definition of the property, as
/// in the DDC, when an assignment on `C` does not create it.
fn constructor_assignment(
    ctx: &Ctx,
    c: ClassId,
    cref: &str,
    name: &str,
    jsname: &str,
    text: &str,
) -> String {
    if matches!(jsname, "length" | "caller" | "arguments") || inherits_static_accessor(ctx, c, name)
    {
        format!(
            "dart.defineValue({cref}, {}, {text}).prototype = {cref}.prototype;",
            js::string_literal(jsname)
        )
    } else {
        format!("({cref}.{jsname} = {text}).prototype = {cref}.prototype;")
    }
}

/// A constructor's write of a nullable `late` field also records that it was
/// set.
fn mark_set(fields: &[FieldInfo], name: &str, body: &mut Writer) {
    if let Some(set) = fields
        .iter()
        .find(|f| f.name == name)
        .and_then(|f| f.is_set.as_ref())
    {
        crate::emit_line!(body, "this[{set}] = true;");
    }
}

fn field_target(fields: &[FieldInfo], name: &str) -> String {
    match fields.iter().find(|f| f.name == name) {
        Some(FieldInfo {
            storage: Some(s), ..
        }) => format!("this[{s}]"),
        _ => format!(
            "this{}",
            js::prop_access(&crate::body::js_member_name(name))
        ),
    }
}

/// `static name(params) { body }` of a factory.
fn emit_factory(
    ctx: &Ctx,
    m: &ModState,
    c: ClassId,
    unit: UnitId,
    ctor: &ast::Constructor,
    mid: ast::MemberId,
    cw: &mut Writer,
) {
    let class = ctx.program.class(c);
    let name = ctor
        .name
        .map(|n| static_member_name(ctx.name(n.sym)))
        .unwrap_or("new".into());
    let ctor_sym = ctx.constructor_symbol(ctor.name);
    let fid = ctor_sym.and_then(|s| class.constructors.get(&s).copied());
    let _ = mid;
    // `_ti` goes in when the class *or a superclass* is generic (DDC's rule, the
    // same as for the generative constructor): `static deBytes(_ti, bytes)`.
    let generic = ctx.requires_rti(c);
    let mut e = FnEmitter::new(ctx, m, unit, Some(c), true);
    // In a factory the class's type parameters come in as function parameters.
    let mut params: Vec<String> = Vec::new();
    if generic {
        params.push("_ti".into());
        e.factory_ti = true;
    }
    if let Some(redirect) = &ctor.redirect {
        if let Some(body) = e.extension_redirect_body(redirect) {
            params.push("...t$args".into());
            cw.line(&format!(
                "static {}({}) {{ {body} }}",
                js::prop_key(&name),
                params.join(", ")
            ));
            return;
        }
        // Redirection: direct calls already resolve the target; the body forwards
        // to serve the tear-offs (`C.new` as a value) and the calls of a factory
        // that redirects to a deferred library.
        let check = e.redirect_check(redirect);
        let body = match fid.and_then(|f| e.factory_body_target(f)) {
            Some((tclass, tname, is_target_factory, target_ty)) => {
                let tref = e.class_ref(tclass);
                let tjs = if tname.is_empty() {
                    "new".to_string()
                } else {
                    static_member_name(&tname)
                };
                let mut args: Vec<String> = Vec::new();
                if ctx.requires_rti(tclass) {
                    args.push(e.rti(&target_ty));
                }
                args.push("...args".into());
                if is_target_factory {
                    format!("return {tref}.{tjs}({});", args.join(", "))
                } else {
                    format!("return new {tref}.{tjs}({});", args.join(", "))
                }
            }
            None => String::new(),
        };
        let mut ps = params.clone();
        ps.push("...args".into());
        cw.line(&format!(
            "static {}({}) {{ {check}{body} }}",
            js::prop_key(&name),
            ps.join(", ")
        ));
        return;
    }
    let sig = fid.map(|f| ctx.fn_ty(f));
    let (pjs, prologue) = e.declare_params(&ctor.parameters, sig.as_ref());
    if !pjs.is_empty() {
        params.push(pjs);
    }
    let ret_ty = ctx.this_ty(c);
    e.ret_ty = ret_ty.clone();
    e.emit_body(&ctor.body);
    let body = finish_body(&mut e);
    let head = format!("static {}({}) {{", js::prop_key(&name), params.join(", "));
    let own = OwnParameters::default();
    let text = e.wrap_async_head(AsyncKind::None, &head, &prologue, &own, &body, &ret_ty);
    for line in text.lines() {
        cw.line(line);
    }
}

#[allow(dead_code)]
fn _unused(_: Js, _: HashMap<u32, u32>, _: BTreeMap<u32, u32>, _: u8) {
    let _ = P_ASSIGN;
}

#[cfg(test)]
mod symbol_tests {
    use super::*;

    #[test]
    #[ignore = "compiles the private symbols fixture against the SDK"]
    fn private_invocations_and_literals_share_a_key_in_both_profiles() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/programs/private_symbols.dart");
        crate::compile_with(&file, None, None, &Default::default(), |analysis| {
            let mut ctx = analysis.ctx();
            let lib = ctx.program.entry.unwrap();
            for own_sdk in [false, true] {
                if own_sdk {
                    ctx.sdk = Some(crate::own_sdk::SdkMode::new(&ctx).into());
                }
                let m = ModState::new(lib);
                assert_eq!(
                    m.dart_symbol(&ctx, Some(lib), "value"),
                    r#"dart.const(new _internal.Symbol.new("value"))"#
                );
                assert!(m.private_syms.borrow().is_empty());
                for name in ["_value", "_read"] {
                    let key = m.private_sym(&ctx, lib, name);
                    assert!(m.private_syms.borrow().contains_key(&key));
                    for text in [name.to_string(), format!("{name}=")] {
                        assert_eq!(
                            m.dart_symbol(&ctx, Some(lib), &text),
                            format!(
                                r#"dart.const(new _js_helper.PrivateSymbol.new("{text}", {key}))"#
                            )
                        );
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }
}

#[cfg(test)]
mod native_member_tests {
    use super::*;

    fn emitted_class(ctx: &Ctx, uri: &str, name: &str) -> String {
        let index = ctx
            .program
            .classes
            .iter()
            .position(|k| ctx.name(k.name) == name && ctx.program.library(k.library).uri == uri)
            .unwrap();
        let c = ClassId(index as u32);
        let mut w = Writer::default();
        emit_class(ctx, &ModState::new(ctx.lib_of_class(c)), c, &mut w);
        w.out
    }

    #[test]
    #[ignore = "compiles ListBase against the SDK"]
    fn generic_defaults_follow_the_method_signature_keys() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/programs/typed_native_length.dart");
        crate::compile_with_options(
            &file,
            None,
            None,
            &Default::default(),
            None,
            crate::SdkBodies::Inferred {
                legacy_browsers: false,
            },
            |a| {
                let mut ctx = a.ctx();
                ctx.sdk = Some(crate::own_sdk::SdkMode::new(&ctx).into());
                let js = emitted_class(&ctx, "dart:collection", "ListBase");
                for table in ["setMethodSignature", "setMethodsDefaultTypeArgSignature"] {
                    let line = js.lines().find(|l| l.contains(table)).unwrap();
                    for method in ["map", "fold", "expand", "whereType", "cast"] {
                        assert!(line.contains(&format!("{method}: ")), "{line}");
                        assert_eq!(line.matches(&format!("[${method}]: ")).count(), 1, "{line}");
                    }
                }
                Ok(())
            },
        )
        .unwrap();
    }

    #[test]
    #[ignore = "compiles native interfaces against the SDK"]
    fn only_new_native_members_get_inherited_aliases() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("main.dart");
        std::fs::write(
            &file,
            r#"
import 'dart:collection';
class Root<T> {
  final iterator = <T>[].iterator;
  int compareTo(T other) => 0;
}
class Middle<T> extends Root<T> {}
class Items<T> extends Middle<T> with IterableMixin<T> {}
class Ranked<T> extends Middle<T> implements Comparable<T> {}
class Child extends Items<int> {}
abstract class Local { int compareTo(int other); }
class Plain extends Root<int> implements Local {}
mixin Read { int operator [](int i) => i; }
class Parent with Read {
  int length = 2;
  void operator []=(int i, int v) {}
}
class Values extends Parent with ListMixin<int> {}
class Store<K, V> {
  final data = <K, V>{};
  Iterable<K> get keys => data.keys;
  V? operator [](Object? key) => data[key];
  void operator []=(K key, V value) => data[key] = value;
  V? remove(Object? key) => data.remove(key);
  void clear() => data.clear();
}
class Table<K, V> = Store<K, V> with MapMixin<K, V>;
void main() {}
"#,
        )
        .unwrap();
        crate::compile_with(&file, None, None, &Default::default(), |a| {
            let mut ctx = a.ctx();
            let uri = &a.program.library(a.program.entry.unwrap()).uri;
            for own_sdk in [false, true] {
                if own_sdk {
                    ctx.sdk = Some(crate::own_sdk::SdkMode::new(&ctx).into());
                }
                let emit = |name| emitted_class(&ctx, uri, name);
                assert!(emit("Root").contains("get iterator()"));
                assert!(emit("Items").contains(r#".Items, ["iterator"]"#));
                assert!(emit("Ranked").contains(r#".Ranked, ["compareTo"]"#));
                let values = emit("Values");
                assert!(values.contains(r#".Values, ["_get", "_set"]"#), "{values}");
                assert!(values.contains(r#".Values, ["length"]"#), "{values}");
                let table = emit("Table");
                assert!(
                    table.contains(r#".Table, ["_get", "_set", "clear", "remove"]"#),
                    "{table}"
                );
                assert!(table.contains(r#".Table, ["keys"]"#), "{table}");
                for name in ["Root", "Middle", "Plain", "Child", "Store"] {
                    assert!(!emit(name).contains("dart.defineExtension"), "{name}");
                }
            }
            Ok(())
        })
        .unwrap();
    }
}

#[cfg(test)]
mod const_record_cache_tests {
    use super::*;

    #[test]
    fn derived_and_reused_fragments_preserve_per_library_const_record_uses() {
        let mut module = ModState::new(LibraryId(1));
        module.group = vec![LibraryId(1), LibraryId(2)];
        let fragment_state = module.derived();
        assert!(fragment_state.const_record_libraries.borrow().is_empty());
        fragment_state.note_const_record(LibraryId(2));
        fragment_state.note_record_constant(LibraryId(1));
        fragment_state.note_tear_off(LibraryId(2));
        fragment_state.note_instantiation(LibraryId(1));
        module.merge(&fragment_state);
        assert_eq!(*module.const_record_libraries.borrow(), BTreeSet::from([2]));
        assert_eq!(
            *module.record_constant_libraries.borrow(),
            BTreeSet::from([1])
        );
        assert_eq!(*module.tear_off_libraries.borrow(), BTreeSet::from([2]));
        assert_eq!(
            *module.instantiation_libraries.borrow(),
            BTreeSet::from([1])
        );
        let fragment = Fragment::new("cached record body".into(), fragment_state);
        let fresh_module = module.derived();
        fragment.apply_to(&fresh_module);
        fragment.apply_to(&fresh_module);
        assert_eq!(
            *fresh_module.const_record_libraries.borrow(),
            BTreeSet::from([2])
        );
        assert_eq!(
            *fresh_module.record_constant_libraries.borrow(),
            BTreeSet::from([1])
        );
        assert_eq!(
            *fresh_module.tear_off_libraries.borrow(),
            BTreeSet::from([2])
        );
        assert_eq!(
            *fresh_module.instantiation_libraries.borrow(),
            BTreeSet::from([1])
        );
        let second = fresh_module.derived();
        second.note_const_record(LibraryId(1));
        fresh_module.merge(&second);
        assert_eq!(
            *fresh_module.const_record_libraries.borrow(),
            BTreeSet::from([1, 2])
        );
    }
}

#[cfg(test)]
mod typed_read_guard_cache_tests {
    use super::*;

    #[test]
    fn captured_guard_uses_survive_fragment_merge_and_reuse() {
        let module = ModState::new(LibraryId(1));
        let state = module.derived();
        state.typed_read_guard_libraries.borrow_mut().insert(1);
        module.merge(&state);
        assert_eq!(
            *module.typed_read_guard_libraries.borrow(),
            BTreeSet::from([1])
        );
        let fragment = Fragment::new("cached typed loop".into(), state);
        let reused = module.derived();
        fragment.apply_to(&reused);
        fragment.apply_to(&reused);
        let mut emitted = String::new();
        crate::typed_read_guards::emit(&reused, &mut emitted);
        assert_eq!(emitted.matches("const t$typedReadGuard1 =").count(), 1);
        let mut unused = String::new();
        crate::typed_read_guards::emit(&ModState::new(LibraryId(2)), &mut unused);
        assert!(unused.is_empty());
    }
}
