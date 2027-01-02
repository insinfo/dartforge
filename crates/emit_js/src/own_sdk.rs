//! The emitter's SDK mode: the `dart:` libraries compiled through our own
//! pipeline (`docs/JS-PRODUCAO-SDK-PROPRIO.md` §5).
//!
//! User code never exercises what DDC does specially when compiling the SDK: the
//! `dart:_foreign_helper` intrinsics (`JS('', '#.x', o)`, `JS_GET_FLAG`,
//! `TYPE_REF<T>()`…), the native classes (members with a `dartx` symbol,
//! `registerExtension`), the runtime library (`dart:_runtime`, which **is** the
//! `dart` object) and the SDK module with its *bootstrap*. This module brings all
//! of that together; the rest of the emitter only consults it through small
//! hooks, all behind `Ctx::sdk`.
//!
//! Without `Ctx::sdk` no hook fires: the development profile and the production
//! path that links against `dart_sdk.js` emit byte for byte what they did before.
//!
//! The `compiler.dart:N` references are to DDC **3.6.2**.

use crate::body::{FnEmitter, js_member_name};
use crate::ctx::Ctx;
use crate::js::{self, Js, P_ADD, P_PRIMARY, P_REL};
use crate::module::{FragmentKey, ModState};
use crate::ty::Ty;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionKind, FunctionRef, LibraryId, UnitId,
    VariableId, VariableRef,
};
use dartforge_frontend::ast::{self, ExprId, ExprKind, StringPart};
use dartforge_intern::SymbolId;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::collections::BTreeSet;

type FieldVirtuality = (
    HashMap<ClassId, HashSet<dartforge_intern::SymbolId>>,
    HashSet<ClassId>,
    HashMap<ClassId, HashSet<dartforge_intern::SymbolId>>,
);

/// A call that DDC resolves at compile time, without calling any function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intrinsic {
    /// `JS(type, 'template', a…)` (`compiler.dart:6421-6479`).
    Js,
    GetFlag,
    GetName,
    EmbeddedGlobal,
    ClassRef,
    TypeRef,
    LegacyTypeRef,
    RawFunctionRef,
    StringConcat,
    Builtin,
    RawException,
    RtiParameter,
    RuntimeLibrary,
    GetInterceptor,
    /// The runtime's `extensionSymbol('x')` → the `dartx.x` symbol.
    ExtensionSymbol,
    /// The runtime's `_jsInstanceOf(x, T)` → `x instanceof T`.
    InstanceOf,
    GetPrototypeOf,
    SetPrototypeOf,
    /// `staticInteropGlobalContext` (a `dart:_js_helper` getter) → `dart.global`.
    GlobalContext,
    UnsafeCast,
    ExtractTypeArguments,
    Spread,
}

/// What SDK mode knows about the program, computed once (`SdkMode::new`).
pub struct SdkMode {
    /// `@patch class X` declarations of each SDK class: their members (those
    /// that replace the `external` ones and the new ones) go into the class.
    pub patches: HashMap<ClassId, Vec<(UnitId, ast::DeclId)>>,
    /// `dart:_runtime`: the library whose object **is** `dart`.
    pub runtime: Option<LibraryId>,
    /// `dart:_rti`, for the `_as`/`_is` symbols of `JS_GET_NAME`.
    pub rti: Option<LibraryId>,
    pub intrinsics: HashMap<FunctionElementId, Intrinsic>,
    /// `@JSExportName('x')` of functions (top-level and members).
    pub export_names: HashMap<FunctionElementId, String>,
    /// `@JSExportName('x')` of top-level variables (`global_` → `dart.global`).
    pub var_export_names: HashMap<VariableId, String>,
    /// Tags of `@Native('A,B')`/`@JsPeerInterface(name: 'A')` per class
    /// (without those starting with `!`, `native_types.dart:143-155`).
    pub peers: HashMap<ClassId, Vec<String>>,
    /// Libraries with `@ReifyFunctionTypes(false)` on the `library` directive.
    pub no_reify_libs: HashSet<LibraryId>,
    /// Functions with `@ReifyFunctionTypes(false)`.
    pub no_reify_fns: HashSet<FunctionElementId>,
    /// Functions with `@NoReifyGeneric()`: no type parameters in the JS
    /// (`compiler.dart:3596-3598, 6394`).
    pub no_reify_generic: HashSet<FunctionElementId>,
    /// Parameters with `@nullCheck`, by the start of the name in the source (unit, byte).
    pub null_checked_params: HashSet<(u32, u32)>,
    /// Classes that are primitive in JS (`JSBool`, `JSNumber`, `JSString`): they
    /// get `definePrimitiveHashCode` (`compiler.dart:1114-1117`).
    pub primitives: HashSet<ClassId>,
    /// Dynamic selectors whose keys can escape through `Invocation.memberName`.
    pub private_invocation_keys: HashMap<LibraryId, HashSet<String>>,
    /// The SDK's `assert`s are not emitted (dart2js does not emit the SDK's
    /// either; the program's stay, as in the development profile).
    pub no_sdk_asserts: bool,
    /// Member names declared by descendants of each class (through the chain of
    /// superclasses and mixins) and the classes used as mixins:
    /// [`non_virtual_field`], computed on the first query.
    pub virtuality: std::sync::OnceLock<FieldVirtuality>,
    /// Simple class names that repeat in the program ([`needs_library_uri`]).
    pub repeated_names: std::sync::OnceLock<HashSet<dartforge_intern::SymbolId>>,
    /// Complete SDK source certificate for confined fresh-list appends.
    pub fresh_list_append_certified: std::sync::OnceLock<bool>,
    /// Complete canonical Number modulo certificate, independent of emit order.
    pub number_modulo_certified: std::sync::OnceLock<bool>,
}

/// DDC builds a private symbol only if dynamic dispatch passes an ES symbol.
/// Declarations and accesses must agree on the key across emission rounds.
fn private_invocation_keys(ctx: &Ctx) -> HashMap<LibraryId, HashSet<String>> {
    use dartforge_types::resolved::Resolved;

    let mut keys: HashMap<LibraryId, HashSet<String>> = HashMap::default();
    if !ctx
        .user_nsm_classes()
        .iter()
        .any(|&c| !ctx.libs[ctx.lib_of_class(c).0 as usize].is_sdk)
    {
        return keys;
    }
    for (unit, body) in ctx.program.units.iter().zip(&ctx.bodies.units) {
        if ctx.program.library(unit.library).is_sdk {
            continue;
        }
        for (i, expr) in unit.ast.exprs.iter().enumerate() {
            if let ExprKind::Property { name, .. } | ExprKind::Identifier(name) = &expr.kind
                && matches!(body.get_resolved(ExprId(i as u32)), Some(Resolved::Dynamic))
                && ctx.name(name.sym).starts_with('_')
            {
                keys.entry(unit.library)
                    .or_default()
                    .insert(ctx.name(name.sym).to_string());
            }
        }
    }
    keys
}

/// `dart.setLibraryUri(C, uri)` is only read by the error message of `as` when
/// both types have the same name (`errors.dart:110-117`): in the production
/// profile it is emitted only for the classes whose simple name repeats.
pub fn needs_library_uri(ctx: &Ctx, c: ClassId) -> bool {
    let Some(s) = ctx.sdk.as_ref() else {
        return true;
    };
    let p = ctx.program;
    let repeated = s.repeated_names.get_or_init(|| {
        let mut seen: HashSet<dartforge_intern::SymbolId> = HashSet::default();
        let mut rep: HashSet<dartforge_intern::SymbolId> = HashSet::default();
        for k in p.classes.iter() {
            if !seen.insert(k.name) {
                rep.insert(k.name);
            }
        }
        rep
    });
    repeated.contains(&p.class(c).name)
}

/// Cache declared and synthetic accessors before choosing field storage.
fn field_virtuality<'a>(ctx: &Ctx, sdk: &'a SdkMode) -> &'a FieldVirtuality {
    let p = ctx.program;
    sdk.virtuality.get_or_init(|| {
        let mut desc: HashMap<ClassId, HashSet<dartforge_intern::SymbolId>> = HashMap::default();
        let mut mixins: HashSet<ClassId> = HashSet::default();
        // Synthetic noSuchMethod accessors are emitted after fields and are
        // absent from instance_members. A final field must not use their
        // public property as its constructor storage.
        let forwarders = ctx.nsm_accessor_forwarders().clone();
        for (i, k) in p.classes.iter().enumerate() {
            mixins.extend(k.mixin_classes.iter().copied());
            let c = ClassId(i as u32);
            if !ctx.libs[k.library.0 as usize].is_sdk
                && k.kind == ClassKind::Class
                && ctx.superclass_of(c).is_some_and(|s| Some(s) != ctx.object)
            {
                for vid in crate::module::inherited_native_fields(ctx, c) {
                    let v = p.variable(vid);
                    if let Some(owner) = v.class {
                        desc.entry(owner).or_default().insert(v.name);
                    }
                }
            }
            // The ancestors of `k` through the superclass and the applied mixins.
            let mut seen: HashSet<ClassId> = HashSet::default();
            // (ancestor, applied as a mixin)
            let mut stack: Vec<(ClassId, bool)> = k
                .supertype_class
                .map(|a| (a, false))
                .into_iter()
                .chain(k.mixin_classes.iter().map(|&a| (a, true)))
                .collect();
            let mut ancestors: Vec<ClassId> = Vec::new();
            let mut applied: Vec<ClassId> = Vec::new();
            while let Some((a, mixin)) = stack.pop() {
                if mixin {
                    applied.push(a);
                }
                if a.0 as usize == i || !seen.insert(a) {
                    continue;
                }
                ancestors.push(a);
                let ka = p.class(a);
                stack.extend(ka.supertype_class.map(|s| (s, false)));
                stack.extend(ka.mixin_classes.iter().map(|&m| (m, true)));
            }
            // What an instance of `k` answers in place of an ancestor's member:
            // `k`'s own members, its forwarders, and the members of every mixin
            // applied in its chain (`class D extends C with M` overrides C's
            // `x` with M's). A mixin applied above an ancestor `a` does not
            // override `a`; counting it changes nothing, because `a`'s member
            // then overrides the mixin's, which keeps it virtual anyway.
            let mut members: HashSet<dartforge_intern::SymbolId> =
                k.instance_members.keys().copied().collect();
            members.extend(forwarders.get(&c).into_iter().flatten().copied());
            for a in applied {
                members.extend(p.class(a).instance_members.keys().copied());
            }
            for a in ancestors {
                desc.entry(a).or_default().extend(members.iter().copied());
            }
        }
        (desc, mixins, forwarders)
    })
}

/// Private noSuchMethod accessors collide only within their declaring library,
/// and with the throwers of [`dartforge_types::OutlineTypes::unfit_private_members`].
/// The same in both SDK modes: the forwarders are emitted in development too.
pub(crate) fn private_nsm_field_conflict(
    ctx: &Ctx,
    c: ClassId,
    name: dartforge_intern::SymbolId,
) -> bool {
    ctx.nsm_accessor_forwarders().iter().any(|(&k, names)| {
        names.contains(&name)
            && ctx.lib_of_class(k) == ctx.lib_of_class(c)
            && (k == c || ctx.as_super(&ctx.this_ty(k), c).is_some())
    }) || (ctx.outline.unfit_private_members)
        .keys()
        .any(|&(k, key, library)| {
            // The class of another library that answers it with a thrower.
            library == ctx.lib_of_class(c)
                && ctx.name(key).strip_suffix("_=").unwrap_or(ctx.name(key)) == ctx.name(name)
                && ctx.as_super(&ctx.this_ty(k), c).is_some()
        })
}

/// A public instance field that no class of the program overrides and that does
/// not override an inherited concrete member: in the production profile (closed
/// world) it becomes a plain property of the object, without the `get`/`set` pair
/// over a storage symbol that DDC writes for every public field because, being
/// modular, it does not know whether some module will override it
/// (`docs/JS-PRODUCAO-TAMANHO.md` §3.4). Native classes, mixins and classes used
/// as mixins stay as before.
pub fn non_virtual_field(ctx: &Ctx, c: ClassId, name: dartforge_intern::SymbolId) -> bool {
    let Some(s) = ctx.sdk.as_ref() else {
        return false;
    };
    let p = ctx.program;
    // Only in program code: the SDK classes have accesses the emitter does not
    // see (`JS()`, *patches*, the runtime reading fields by name).
    if is_native_class(ctx, c)
        || ctx.libs[p.class(c).library.0 as usize].is_sdk
        || p.class(c).kind != dartforge_elements::model::ClassKind::Class
    {
        return false;
    }
    let (desc, mixins, forwarders) = field_virtuality(ctx, s);
    if mixins.contains(&c) {
        return false;
    }
    if forwarders
        .get(&c)
        .is_some_and(|names| names.contains(&name))
    {
        return false;
    }
    if ctx.setter_stubs().overrides(c, name)
        || crate::field_holders::read_through_prototype(ctx, c, name)
    {
        return false;
    }
    let text = ctx.interner.resolve(name);
    if crate::module::setter_beside_final_field(ctx, c, text).is_some() {
        return false;
    }
    let setter = ctx.interner.lookup(&format!("{text}_="));
    let has = |k: ClassId| {
        let m = &p.class(k).instance_members;
        m.contains_key(&name)
            || setter.is_some_and(|s| m.contains_key(&s))
            || forwarders
                .get(&k)
                .is_some_and(|names| names.contains(&name))
    };
    // Overridden by a descendant.
    if desc
        .get(&c)
        .is_some_and(|ns| ns.contains(&name) || setter.is_some_and(|s| ns.contains(&s)))
    {
        return false;
    }
    // Overrides a member of an ancestor (superclass or applied mixin).
    let mut seen: HashSet<ClassId> = HashSet::default();
    let k = p.class(c);
    let mut stack: Vec<ClassId> = k
        .supertype_class
        .into_iter()
        .chain(k.mixin_classes.iter().copied())
        .collect();
    while let Some(a) = stack.pop() {
        if a == c || !seen.insert(a) {
            continue;
        }
        if has(a) {
            return false;
        }
        let ka = p.class(a);
        stack.extend(ka.supertype_class);
        stack.extend(ka.mixin_classes.iter().copied());
    }
    // A covariant field keeps its setter, which checks the value, and so does one
    // that asks for the check.
    let field = p
        .class(c)
        .fields
        .iter()
        .copied()
        .find(|&v| p.variable(v).name == name && !p.variable(v).static_);
    !field.is_some_and(|v| {
        covariant_field(ctx, c, v) || crate::module::covariant_checked_field(ctx, c, v)
    })
}

/// The instance field `vid` of class `c` is covariant: written `covariant`,
/// or of a type that mentions a type parameter of the class covariantly. Its
/// implicit setter checks the value, as the DDC's (`T.as(value)`).
pub fn covariant_field(ctx: &Ctx, c: ClassId, vid: VariableId) -> bool {
    declares_covariant_field(ctx, c, vid)
        || overrides_covariant_setter(ctx, c, ctx.program.variable(vid).name, ctx.lib_of_class(c))
}

/// The field `vid` is written with the word `covariant`.
fn has_covariant_word(ctx: &Ctx, vid: VariableId) -> bool {
    matches!(
        ctx.program.variable(vid).node,
        VariableRef::Field { unit, member, .. }
            if matches!(
                &ctx.program.unit(unit).ast.member(member).kind,
                ast::MemberKind::Field(list) if list.covariant
            )
    )
}

/// The declaration of the field `vid` of `c` alone makes it covariant.
fn declares_covariant_field(ctx: &Ctx, c: ClassId, vid: VariableId) -> bool {
    if has_covariant_word(ctx, vid) {
        return true;
    }
    let ids: HashSet<u32> = ctx.covariant_param_ids(c);
    occurs_covariantly(&ctx.var_ty(vid), &ids, true)
}

/// The setter `name=` of some supertype of `c` has a covariant parameter:
/// that of a field written `covariant` or mentioning the class's type
/// parameters covariantly, or a parameter written `covariant`. `library` is that
/// of a private name.
pub(crate) fn overrides_covariant_setter(
    ctx: &Ctx,
    c: ClassId,
    name: dartforge_intern::SymbolId,
    library: LibraryId,
) -> bool {
    let Some(key) = ctx.sym(&format!("{}_=", ctx.interner.resolve(name))) else {
        return false;
    };
    let mut seen: HashSet<ClassId> = HashSet::default();
    let mut stack: Vec<ClassId> = ctx.class_supers[c.0 as usize]
        .iter()
        .filter_map(|s| s.class())
        .collect();
    while let Some(k) = stack.pop() {
        if !seen.insert(k) || Some(k) == ctx.object {
            continue;
        }
        stack.extend(
            ctx.class_supers[k.0 as usize]
                .iter()
                .filter_map(|s| s.class()),
        );
        let Some(g) = ctx.declared_for(k, key, library) else {
            continue;
        };
        if let Some(v) = ctx.program.function(g).variable
            && covariant_field(ctx, k, v)
        {
            return true;
        }
        let Some(p) = ctx.outline.functions[g.0 as usize].parameters.first() else {
            continue;
        };
        let ids: HashSet<u32> = ctx.covariant_param_ids(k);
        if occurs_covariantly(&ctx.ty_of(p.ty), &ids, true) {
            return true;
        }
        if let dartforge_elements::model::FunctionRef::Function { unit, function } =
            ctx.program.function(g).node
            && ctx
                .program
                .unit(unit)
                .ast
                .function(function)
                .parameters
                .as_deref()
                .and_then(|ps| ps.first())
                .is_some_and(|q| q.covariant)
        {
            return true;
        }
    }
    false
}

fn annotation_name<'a>(ctx: &'a Ctx, a: &ast::Annotation) -> &'a str {
    a.name
        .last()
        .map(|n| ctx.interner.resolve(n.sym))
        .unwrap_or("")
}

/// First positional argument of an annotation, when it is a constant string
/// (or the named argument `name:` in `@JsPeerInterface(name: 'X')`).
pub(crate) fn annotation_text(ctx: &Ctx, unit: UnitId, a: &ast::Annotation) -> Option<String> {
    let args = a.arguments.as_ref()?;
    for arg in args.args.iter() {
        if let Some(n) = arg.name {
            if ctx.interner.resolve(n.sym) != "name" {
                continue;
            }
        }
        if let ExprKind::String(lit) = &ctx.program.unit(unit).ast.expr(arg.value).kind {
            return lit.constant_value().map(|v| v.to_string_lossy());
        }
    }
    None
}

fn annotation_bool(ctx: &Ctx, unit: UnitId, a: &ast::Annotation) -> Option<bool> {
    let args = a.arguments.as_ref()?;
    let first = args.args.first()?;
    match &ctx.program.unit(unit).ast.expr(first.value).kind {
        ExprKind::Bool(b) => Some(*b),
        _ => None,
    }
}

impl SdkMode {
    /// Reads from the program what SDK mode needs: intrinsics, DDC annotations,
    /// native classes.
    pub fn new(ctx: &Ctx) -> SdkMode {
        let p = ctx.program;
        let lib_by_uri = |uri: &str| {
            p.libraries
                .iter()
                .position(|l| l.uri == uri)
                .map(|i| LibraryId(i as u32))
        };
        let runtime = lib_by_uri("dart:_runtime");
        let rti = lib_by_uri("dart:_rti");
        let foreign = lib_by_uri("dart:_foreign_helper");
        let js_helper = lib_by_uri("dart:_js_helper");
        let internal = lib_by_uri("dart:_internal");
        let mut m = SdkMode {
            runtime,
            rti,
            intrinsics: HashMap::default(),
            export_names: HashMap::default(),
            var_export_names: HashMap::default(),
            peers: HashMap::default(),
            no_reify_libs: HashSet::default(),
            no_reify_fns: HashSet::default(),
            no_reify_generic: HashSet::default(),
            null_checked_params: HashSet::default(),
            primitives: [ctx.jsbool, ctx.jsnumber, ctx.jsstring]
                .into_iter()
                .flatten()
                .collect(),
            no_sdk_asserts: true,
            private_invocation_keys: private_invocation_keys(ctx),
            patches: HashMap::default(),
            virtuality: std::sync::OnceLock::new(),
            repeated_names: std::sync::OnceLock::new(),
            fresh_list_append_certified: std::sync::OnceLock::new(),
            number_modulo_certified: std::sync::OnceLock::new(),
        };
        // Intrinsics, by (library, name).
        for (i, f) in p.functions.iter().enumerate() {
            let fid = FunctionElementId(i as u32);
            if f.class.is_some() || f.extension.is_some() {
                continue;
            }
            let n = ctx.interner.resolve(f.name);
            let lib = Some(f.library);
            let k = if lib == foreign {
                match n {
                    "JS" => Some(Intrinsic::Js),
                    "JS_GET_FLAG" => Some(Intrinsic::GetFlag),
                    "JS_GET_NAME" => Some(Intrinsic::GetName),
                    "JS_EMBEDDED_GLOBAL" => Some(Intrinsic::EmbeddedGlobal),
                    "JS_CLASS_REF" => Some(Intrinsic::ClassRef),
                    "TYPE_REF" => Some(Intrinsic::TypeRef),
                    "LEGACY_TYPE_REF" => Some(Intrinsic::LegacyTypeRef),
                    "RAW_DART_FUNCTION_REF" => Some(Intrinsic::RawFunctionRef),
                    "JS_STRING_CONCAT" => Some(Intrinsic::StringConcat),
                    "JS_BUILTIN" => Some(Intrinsic::Builtin),
                    "JS_RAW_EXCEPTION" => Some(Intrinsic::RawException),
                    "JS_RTI_PARAMETER" => Some(Intrinsic::RtiParameter),
                    "DART_RUNTIME_LIBRARY" => Some(Intrinsic::RuntimeLibrary),
                    "getInterceptor" => Some(Intrinsic::GetInterceptor),
                    "spread" => Some(Intrinsic::Spread),
                    _ => None,
                }
            } else if lib == runtime {
                match n {
                    "extensionSymbol" => Some(Intrinsic::ExtensionSymbol),
                    "_jsInstanceOf" => Some(Intrinsic::InstanceOf),
                    "extractTypeArguments" => Some(Intrinsic::ExtractTypeArguments),
                    _ => None,
                }
            } else if lib == js_helper {
                match n {
                    "jsObjectGetPrototypeOf" => Some(Intrinsic::GetPrototypeOf),
                    "jsObjectSetPrototypeOf" => Some(Intrinsic::SetPrototypeOf),
                    "staticInteropGlobalContext" => Some(Intrinsic::GlobalContext),
                    "spread" => Some(Intrinsic::Spread),
                    _ => None,
                }
            } else if lib == internal {
                match n {
                    "unsafeCast" => Some(Intrinsic::UnsafeCast),
                    "extractTypeArguments" => Some(Intrinsic::ExtractTypeArguments),
                    _ => None,
                }
            } else {
                None
            };
            if let Some(k) = k {
                m.intrinsics.insert(fid, k);
            }
        }
        // Annotations, scanning the SDK units.
        let mut fn_by_node: HashMap<(u32, u32), FunctionElementId> = HashMap::default();
        for (i, f) in p.functions.iter().enumerate() {
            if !p.library(f.library).is_sdk {
                continue;
            }
            if let FunctionRef::Function { unit, function } = f.node {
                fn_by_node.insert((unit.0, function.0), FunctionElementId(i as u32));
            }
        }
        let mut var_by_node: HashMap<(u32, u32, usize), VariableId> = HashMap::default();
        for (i, v) in p.variables.iter().enumerate() {
            if !p.library(v.library).is_sdk {
                continue;
            }
            if let VariableRef::TopLevel { unit, decl, index } = v.node {
                var_by_node.insert((unit.0, decl.0, index), VariableId(i as u32));
            }
        }
        let mut class_by_decl: HashMap<(u32, u32), ClassId> = HashMap::default();
        for (i, c) in p.classes.iter().enumerate() {
            if let Some(d) = c.decl {
                if p.library(c.library).is_sdk {
                    class_by_decl.insert((d.unit.0, d.decl.0), ClassId(i as u32));
                }
            }
        }
        for (li, lib) in p.libraries.iter().enumerate() {
            if !lib.is_sdk {
                continue;
            }
            let lid = LibraryId(li as u32);
            for (ui, &uid) in lib.units.iter().enumerate() {
                let unit = p.unit(uid);
                if ui == 0 {
                    for d in &unit.unit.directives {
                        if let ast::DirectiveKind::Library { .. } = d.kind {
                            for a in &d.metadata {
                                if annotation_name(ctx, a) == "ReifyFunctionTypes"
                                    && annotation_bool(ctx, uid, a) == Some(false)
                                {
                                    m.no_reify_libs.insert(lid);
                                }
                            }
                        }
                    }
                }
                let ast = &unit.ast;
                for (di, decl) in ast.decls.iter().enumerate() {
                    let did = di as u32;
                    match &decl.kind {
                        ast::DeclKind::Function(fid) => {
                            let Some(&fe) = fn_by_node.get(&(uid.0, fid.0)) else {
                                continue;
                            };
                            m.function_annotations(ctx, uid, &decl.metadata, fe);
                            m.params(uid, ctx, ast.function(*fid));
                        }
                        ast::DeclKind::Variables(l) => {
                            for a in decl.metadata.iter() {
                                if annotation_name(ctx, a) == "JSExportName" {
                                    if let Some(n) = annotation_text(ctx, uid, a) {
                                        for idx in 0..l.variables.len() {
                                            if let Some(&v) = var_by_node.get(&(uid.0, did, idx)) {
                                                m.var_export_names.insert(v, n.clone());
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        ast::DeclKind::Class(cd) => {
                            // `@patch class X`: the members go to the original class.
                            let is_patch = decl
                                .metadata
                                .iter()
                                .any(|a| annotation_name(ctx, a) == "patch");
                            if is_patch {
                                if let Some(Element::Class(orig)) =
                                    lib.declared.get(&cd.name.sym).and_then(|b| b.getter)
                                {
                                    if p.class(orig).decl.is_some_and(|d| {
                                        (d.unit, d.decl) != (uid, ast::DeclId(did))
                                    }) {
                                        m.patches
                                            .entry(orig)
                                            .or_default()
                                            .push((uid, ast::DeclId(did)));
                                    }
                                }
                            }
                            if let Some(&c) = class_by_decl.get(&(uid.0, did)) {
                                if let Some(tags) = ctx.native_tags(c) {
                                    m.peers.insert(c, tags);
                                }
                            }
                            for &mid in cd.members.iter() {
                                m.member(ctx, uid, &fn_by_node, ast.member(mid));
                            }
                        }
                        ast::DeclKind::Mixin(md) => {
                            for &mid in md.members.iter() {
                                m.member(ctx, uid, &fn_by_node, ast.member(mid));
                            }
                        }
                        ast::DeclKind::Extension(ed) => {
                            for &mid in ed.members.iter() {
                                m.member(ctx, uid, &fn_by_node, ast.member(mid));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        m
    }

    fn member(
        &mut self,
        ctx: &Ctx,
        uid: UnitId,
        fn_by_node: &HashMap<(u32, u32), FunctionElementId>,
        mem: &ast::Member,
    ) {
        match &mem.kind {
            ast::MemberKind::Method(fid) => {
                if let Some(&fe) = fn_by_node.get(&(uid.0, fid.0)) {
                    self.function_annotations(ctx, uid, &mem.metadata, fe);
                }
                self.params(uid, ctx, ctx.program.unit(uid).ast.function(*fid));
            }
            ast::MemberKind::Constructor(k) => {
                for p in k.parameters.iter() {
                    self.param(uid, ctx, p);
                }
            }
            ast::MemberKind::Field(_) => {}
        }
    }

    fn function_annotations(
        &mut self,
        ctx: &Ctx,
        uid: UnitId,
        metadata: &[ast::Annotation],
        fe: FunctionElementId,
    ) {
        for a in metadata {
            match annotation_name(ctx, a) {
                "JSExportName" => {
                    if let Some(n) = annotation_text(ctx, uid, a) {
                        self.export_names.insert(fe, n);
                    }
                }
                "ReifyFunctionTypes" if annotation_bool(ctx, uid, a) == Some(false) => {
                    self.no_reify_fns.insert(fe);
                }
                "NoReifyGeneric" => {
                    self.no_reify_generic.insert(fe);
                }
                _ => {}
            }
        }
    }

    fn params(&mut self, uid: UnitId, ctx: &Ctx, f: &ast::Function) {
        for p in f.parameters.iter().flat_map(|ps| ps.iter()) {
            self.param(uid, ctx, p);
        }
    }

    fn param(&mut self, uid: UnitId, ctx: &Ctx, p: &ast::Parameter) {
        if p.metadata
            .iter()
            .any(|a| annotation_name(ctx, a) == "nullCheck")
        {
            if let Some(n) = p.name {
                self.null_checked_params
                    .insert((uid.0, n.span.start as u32));
            }
        }
    }

    /// Value of `JS_GET_FLAG('X')` (`compiler.dart:6147-6177`), with sound null
    /// safety and DDC as the compiler.
    pub fn flag(name: &str) -> Option<bool> {
        match name {
            "DEV_COMPILER" | "SOUND_NULL_SAFETY" | "VARIANCE" => Some(true),
            "MINIFIED" | "LEGACY" | "EXTRA_NULL_SAFETY_CHECKS" | "PRINT_LEGACY_STARS" => {
                Some(false)
            }
            _ => None,
        }
    }
}

// --------------------------------------------------------------------- queries

/// The members of a class together with those of its `@patch` declarations (in
/// SDK mode); outside it, the usual ones
/// ([`dartforge_elements::model::Program::class_members`]).
pub fn class_members(ctx: &Ctx, c: ClassId) -> Vec<(UnitId, ast::MemberId)> {
    let mut out = ctx.program.class_members(c);
    if let Some(ps) = ctx.sdk.as_ref().and_then(|s| s.patches.get(&c)) {
        for &(u, d) in ps {
            if let ast::DeclKind::Class(cd) = &ctx.program.unit(u).ast.decl(d).kind {
                out.extend(cd.members.iter().map(|&m| (u, m)));
            }
        }
    }
    out
}

/// The class is native in DDC's sense (`isNativeClass`): `int`, `double`,
/// `bool`, `String` and the `@Native` ones of the interceptors, typed data and
/// web libraries. SDK mode only.
pub fn is_native_class(ctx: &Ctx, c: ClassId) -> bool {
    ctx.sdk.is_some() && ctx.native_set.contains(&c)
}

/// The emitter is compiling code of an SDK library in SDK mode.
pub fn in_sdk(ctx: &Ctx, lib: LibraryId) -> bool {
    ctx.sdk.is_some() && ctx.libs[lib.0 as usize].is_sdk
}

/// Property name of a top-level (or static) function with `@JSExportName`:
/// `throw_` → `throw`.
pub fn export_name<'c>(ctx: &'c Ctx, fid: FunctionElementId) -> Option<&'c str> {
    ctx.sdk.as_ref()?.export_names.get(&fid).map(String::as_str)
}

/// Property name of a top-level variable with `@JSExportName`.
pub fn export_name_var<'c>(ctx: &'c Ctx, vid: VariableId) -> Option<&'c str> {
    ctx.sdk
        .as_ref()?
        .var_export_names
        .get(&vid)
        .map(String::as_str)
}

/// Functions of this library/function get no `dart.fn` (`@ReifyFunctionTypes(false)`,
/// `compiler.dart:7306-7338`).
pub fn no_reify(ctx: &Ctx, lib: LibraryId) -> bool {
    ctx.sdk
        .as_ref()
        .is_some_and(|s| s.no_reify_libs.contains(&lib))
}

pub fn function_without_reify(ctx: &Ctx, fid: FunctionElementId) -> bool {
    ctx.sdk.as_ref().is_some_and(|s| {
        s.no_reify_fns.contains(&fid)
            || s.no_reify_libs.contains(&ctx.program.function(fid).library)
    })
}

/// The function has `@NoReifyGeneric()`.
pub fn no_reify_generic_fn(ctx: &Ctx, fid: FunctionElementId) -> bool {
    ctx.sdk
        .as_ref()
        .is_some_and(|s| s.no_reify_generic.contains(&fid))
}

/// The `assert` is not emitted: SDK mode and the unit belongs to the SDK.
pub fn omit_assert(ctx: &Ctx, lib: LibraryId) -> bool {
    // The only `assert` of `dart:_runtime` is the one in `assertInterop` (a Dart
    // function passed to JS without `allowInterop`), observable behavior that
    // DDC's `dart_sdk.js` keeps: it stays.
    (ctx.sdk
        .as_ref()
        .is_some_and(|s| s.no_sdk_asserts && s.runtime != Some(lib))
        && ctx.libs[lib.0 as usize].is_sdk)
        || ctx.filter.is_some_and(|f| !f.keep_asserts())
}

/// `@nullCheck` checks of the already declared parameters (`compiler.dart:3855`):
/// `if (p == null) dart.argumentError(p);`.
pub fn null_checks(e: &FnEmitter, params: &[ast::Parameter]) -> String {
    let Some(s) = e.ctx.sdk.as_ref() else {
        return String::new();
    };
    if s.null_checked_params.is_empty() || !e.ctx.libs[e.lib.0 as usize].is_sdk {
        return String::new();
    }
    let mut out = String::new();
    for p in params {
        let Some(n) = p.name else { continue };
        if !s
            .null_checked_params
            .contains(&(e.unit.0, n.span.start as u32))
        {
            continue;
        }
        if let Some(l) = e.param_local(n) {
            out.push_str(&format!(
                "if ({0} == null) dart.argumentError({0});\n",
                l.js
            ));
        }
    }
    out
}

/// Initializer that DDC folds at the use site (`kernel/constants.dart:105-120`,
/// `shouldInlineConstant`): a numeric, boolean or null literal, or a *string*
/// with fewer than 32 units. The same criterion is in `crates/world`
/// (`is_inlinable_constant`), which does not keep a variable read this way alive.
pub fn inlinable_literal(ast: &ast::Ast, x: ExprId) -> bool {
    match &ast.expr(x).kind {
        ExprKind::Int(_) | ExprKind::Double(_) | ExprKind::Bool(_) | ExprKind::Null => true,
        ExprKind::String(lit) => lit.constant_value().is_some_and(|v| v.utf16_len() < 32),
        ExprKind::Unary {
            op: ast::UnaryOp::Neg,
            operand,
        } => matches!(
            ast.expr(*operand).kind,
            ExprKind::Int(_) | ExprKind::Double(_)
        ),
        ExprKind::Parenthesized(i) => inlinable_literal(ast, *i),
        _ => false,
    }
}

/// Reading a primitive constant becomes the value itself (SDK mode, which is the
/// production profile): `dart_rti.interfaceTypeRecipePropertyName` comes out as
/// `"$interfaceRecipe"`, and the variable no longer exists in the file.
pub fn inline_constant(e: &FnEmitter, vid: VariableId) -> Option<Js> {
    inline_constant_depth(e, vid, 0)
}

/// [`inline_constant`], following aliases (`static const String
/// separatorString = _commaString;`): the alias folds to the value of the
/// constant it names. The same rule is `dartforge_world::is_inlinable_constant`.
fn inline_constant_depth(e: &FnEmitter, vid: VariableId, depth: usize) -> Option<Js> {
    e.ctx.sdk.as_ref()?;
    let v = e.ctx.program.variable(vid);
    if !v.const_ || v.extension.is_some() || depth > 8 {
        return None;
    }
    let (unit, init) = match v.node {
        VariableRef::TopLevel { unit, decl, index } => {
            match &e.ctx.program.unit(unit).ast.decl(decl).kind {
                ast::DeclKind::Variables(l) => (unit, l.variables.get(index)?.initializer?),
                _ => return None,
            }
        }
        VariableRef::Field {
            unit,
            member,
            index,
        } => match &e.ctx.program.unit(unit).ast.member(member).kind {
            ast::MemberKind::Field(l) => (unit, l.variables.get(index)?.initializer?),
            _ => return None,
        },
        _ => return None,
    };
    if let Some(s) = const_string_value(e.ctx.program, vid).filter(|s| s.len() < 32) {
        return Some(Js::prim(js::string_literal(&s)));
    }
    if let Some(n) = const_int_value(e.ctx.program, vid) {
        return Some(Js::prim(n.to_string()));
    }
    if !inlinable_literal(&e.ctx.program.unit(unit).ast, init) {
        let target = const_alias(e.ctx.program, vid, &e.ctx.program.unit(unit).ast, init)?;
        return inline_constant_depth(e, target, depth + 1);
    }
    let mut sub = FnEmitter::new(e.ctx, e.m, unit, None, true);
    let ty = e.ctx.var_ty(vid);
    let (js, _) = sub.emit_expr(init, Some(&ty));
    Some(js)
}

/// The value of a `const` string whose initializer only interpolates `int`
/// constants written as decimal or hexadecimal literals (`'$pushNeverExtension'`
/// in `dart:_recipe_syntax`), with ASCII text around them: Dart's
/// `int.toString()` of such a value is its decimal digits, on every
/// platform. `None` for anything else. `DARTFORGE_JSPROD_FOLD_CONST_STRINGS=0`
/// leaves them alone. The same rule is `dartforge_world::const_string_value`.
pub fn const_string_value(p: &dartforge_elements::model::Program, v: VariableId) -> Option<String> {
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

/// The value of a `const` int computed from int literals and other such
/// constants with `<<`, `>>`, `|`, `&`, `^`, `+`, `-` and `*`
/// (`_FutureListener.maskValue = 1 << 0`, `stateThenAwait =
/// stateThenOnerror | maskAwait`), when every operand and the result are in
/// `0..2^30`, where the VM and the web compute the same: the use site reads
/// the number instead of a lazy static. `None` for anything else, and with
/// `DARTFORGE_JSPROD_FOLD_CONST_INTS=0`. The same rule is
/// `dartforge_world::const_int_value`.
pub fn const_int_value(p: &dartforge_elements::model::Program, v: VariableId) -> Option<i64> {
    if dartforge_elements::env_switch!("DARTFORGE_JSPROD_FOLD_CONST_INTS").is_some_and(|x| x == "0")
    {
        return None;
    }
    const_int_depth(p, v, 0)
}

fn const_int_depth(
    p: &dartforge_elements::model::Program,
    v: VariableId,
    depth: usize,
) -> Option<i64> {
    let var = p.variable(v);
    if !var.const_ || var.extension.is_some() || depth > 8 {
        return None;
    }
    let (unit, x) = const_initializer(p, v)?;
    const_int_expr(p, v, unit, x, depth)
}

fn const_int_expr(
    p: &dartforge_elements::model::Program,
    v: VariableId,
    unit: dartforge_elements::model::UnitId,
    x: ExprId,
    depth: usize,
) -> Option<i64> {
    const LIMIT: i64 = 1 << 30;
    let a = &p.unit(unit).ast;
    let value = match &a.expr(x).kind {
        ExprKind::Int(span) => int_literal_value(&p.unit(unit).source[span.start..span.end])?,
        ExprKind::Parenthesized(i) => const_int_expr(p, v, unit, *i, depth)?,
        ExprKind::Identifier(_) => const_int_depth(p, const_alias(p, v, a, x)?, depth + 1)?,
        ExprKind::Binary { op, left, right } => {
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

/// The unit and initializer of the `const` variable `v`, which is not of an
/// extension.
pub(crate) fn const_initializer(
    p: &dartforge_elements::model::Program,
    v: VariableId,
) -> Option<(dartforge_elements::model::UnitId, ast::ExprId)> {
    if p.variable(v).extension.is_some() {
        return None;
    }
    any_const_initializer(p, v)
}

/// The unit and initializer of the `const` variable `v`.
pub(crate) fn any_const_initializer(
    p: &dartforge_elements::model::Program,
    v: VariableId,
) -> Option<(dartforge_elements::model::UnitId, ast::ExprId)> {
    let var = p.variable(v);
    if !var.const_ {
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
pub(crate) fn int_literal_value(text: &str) -> Option<i64> {
    let v = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(h) => i64::from_str_radix(h, 16).ok()?,
        None => text.parse::<i64>().ok()?,
    };
    (v < (1i64 << 53)).then_some(v)
}

/// The constant variable that the initializer `x` of `v` names with a plain
/// identifier: a static of `v`'s class or a declaration of its library (the
/// same lookup as `dartforge_world::const_alias`).
fn const_alias(
    p: &dartforge_elements::model::Program,
    v: VariableId,
    a: &ast::Ast,
    x: ExprId,
) -> Option<VariableId> {
    let ExprKind::Identifier(n) = &a.expr(x).kind else {
        return None;
    };
    let var = p.variable(v);
    let as_variable = |el: Element| match el {
        Element::Variable(t) => Some(t),
        Element::Function(f) => p.function(f).variable,
        _ => None,
    };
    if let Some(c) = var.class {
        if let Some(f) = p.class(c).static_members.get(&n.sym) {
            return p.function(*f).variable;
        }
    }
    let lib = p.library(var.library);
    lib.declared
        .get(&n.sym)
        .or_else(|| lib.scope.get(&n.sym))
        .and_then(|b| b.getter)
        .and_then(as_variable)
}

/// No covariance checks when the body trusts its parameters (`-O3`, or
/// a `dart2js:parameter:trust` pragma).
fn checks_omitted(e: &FnEmitter) -> bool {
    !e.checks.parameters
}

/// Covariance checks of the parameters of an instance method of a generic SDK
/// class (`compiler.dart:3848-3856`): a parameter whose type references a type
/// parameter of the class, that is marked `covariant` or that overrides such a
/// parameter of a supertype is checked on entry — `List<num> l = <int>[];
/// l.add(2.5)` throws `TypeError` in `JSArray.add`, and `Comparable.compare(1,
/// 'a')` in `JSNumber.compareTo(num b)`, which overrides `compareTo(T other)`.
pub fn covariance_checks(
    e: &FnEmitter,
    fid: dartforge_elements::model::FunctionElementId,
    params: &[ast::Parameter],
) -> String {
    let Some(c) = e.class else {
        return String::new();
    };
    if e.ctx.sdk.is_none()
        || e.is_static
        || !e.ctx.libs[e.lib.0 as usize].is_sdk
        || checks_omitted(e)
    {
        return String::new();
    }
    let class_param_ids: HashSet<u32> = e.ctx.covariant_param_ids(c);
    let mut out = String::new();
    for (i, p) in params.iter().enumerate() {
        let Some(n) = p.name else { continue };
        let Some(l) = e.param_local(n) else {
            continue;
        };
        if is_top(e.ctx, &l.ty) {
            continue;
        }
        // Only a **covariant** occurrence of the type parameter calls for a check
        // (`void Function(T)` is contravariant in `T`: always safe).
        let covariant = p.covariant
            || occurs_covariantly(&l.ty, &class_param_ids, true)
            || overrides_covariant(e.ctx, c, fid, i, p);
        if !covariant {
            continue;
        }
        // Checked against the declared type of the outline, which keeps the
        // `?` that the local type may have lost (`E Function()? orElse`). A
        // `null` is checked too: a typed call does not prove it, `List<Object?>
        // l = <String>[]; l.add(null)` throws `TypeError` as in the DDC.
        match e.ctx.outline.functions[fid.0 as usize].parameters.get(i) {
            Some(declared) => out.push_str(&format!(
                "{1}[_as]({0});\n",
                l.js,
                e.rti(&e.ctx.ty_of(declared.ty))
            )),
            None => out.push_str(&format!(
                "if ({0} != null) {1}[_as]({0});\n",
                l.js,
                e.rti(&l.ty)
            )),
        }
    }
    out
}

/// The check of the number of arguments and of their names, on entry of a method that
/// `super` in a mixin reaches where the mixin sees more parameters
/// ([`dartforge_types::OutlineTypes::reached_with_more`]): JavaScript would leave the others
/// out. As in the VM, no `noSuchMethod` of the class sees the call.
pub(crate) fn arguments_check(
    e: &FnEmitter,
    fid: dartforge_elements::model::FunctionElementId,
    names: &[crate::body::ParameterName],
) -> String {
    let ctx = e.ctx;
    let f = ctx.program.function(fid);
    if !ctx.outline.reached_with_more.contains(&fid) || f.kind != FunctionKind::Function {
        return String::new();
    }
    let (named, positional): (Vec<_>, Vec<_>) =
        (names.iter()).partition(|(kind, _, _)| *kind == ast::ParameterKind::Named);
    let types = match no_reify_generic_fn(ctx, fid) {
        true => 0,
        false => e.fn_type_params.len(),
    };
    let parameters = types + positional.len() + usize::from(!named.is_empty());
    let mut wrong = vec![format!("arguments.length > {parameters}")];
    let required = (positional.iter()).rfind(|(kind, _, _)| *kind == ast::ParameterKind::Required);
    if let Some((_, _, js)) = required {
        wrong.push(format!("{js} === void 0"));
    }
    if !named.is_empty() {
        let keys: Vec<String> = (named.iter())
            .map(|(_, name, _)| js::string_literal(&ctx.named_key(name)))
            .collect();
        wrong.push(format!(
            "opts && Object.keys(opts).some(k => ![{}].includes(k))",
            keys.join(", ")
        ));
    }
    let name = e.m.dart_symbol(ctx, Some(f.library), ctx.name(f.name));
    format!(
        "if ({}) dart.throw(new core.NoSuchMethodError._withInvocation(this, \
         new core._Invocation.method({name}, null, [...arguments], null)));\n",
        wrong.join(" || ")
    )
}

/// Covariance checks of the parameters of an instance method of a program
/// class, as the DDC emits them (`T.as(x)` on entry): a parameter written
/// `covariant`, one whose type mentions a type parameter of the class in a
/// covariant position, and one that overrides such a parameter of a
/// supertype (`m(int x)` overriding `m(T t)` of `C<T>`), checked against its
/// own declared type — the static type of a call through a supertype does not
/// guarantee it (`C<Object> c = C<int>(); c.f('s')` throws `TypeError`).
///
/// With `dart2js:parameter:check` at `-O3` and `-O4`, every parameter
/// ([`crate::checks::Checks::every_parameter`]), also of a static function that the
/// program reads as a value.
///
/// A function or a method that JavaScript may call checks every parameter too, at the
/// levels that check them ([`FnEmitter::checks_entry`]), and so does one that `super` in a
/// mixin reaches with a wider type ([`dartforge_types::OutlineTypes::reached_with_more`]).
pub fn user_covariance_checks(
    e: &FnEmitter,
    fid: dartforge_elements::model::FunctionElementId,
    params: &[ast::Parameter],
) -> String {
    let ctx = e.ctx;
    if ctx.libs[e.lib.0 as usize].is_sdk || checks_omitted(e) {
        return String::new();
    }
    let class = e.class.filter(|_| !e.is_static);
    let every = e.checks.every_parameter(ctx);
    let torn_off = || {
        let f = ctx.program.function(fid);
        f.extension.is_none() && (f.class.is_none() || f.static_) && ctx.torn_off(fid)
    };
    let callable = crate::filter::Callable::Member(fid);
    let called_by_javascript = e.checks_entry(callable);
    if class.is_none() && !called_by_javascript && !(every && torn_off()) {
        return String::new();
    }
    let class_param_ids: HashSet<u32> =
        class.map_or_else(HashSet::default, |c| ctx.covariant_param_ids(c));
    let mut out = String::new();
    // A type parameter whose bound mentions the class's type parameters is
    // checked against the bound of the receiver's instantiation.
    if !no_reify_generic_fn(ctx, fid) {
        let type_params = &ctx.outline.functions[fid.0 as usize].type_params;
        for (i, &tp) in type_params.iter().enumerate() {
            let param = ctx.ty_param_of(tp);
            let checked = !is_top(ctx, &param.bound)
                && (every || class.is_some_and(|c| overrides_class_bounded(ctx, c, fid, i)))
                || occurs_covariantly(&param.bound, &class_param_ids, true);
            let Some((_, js)) = e.fn_type_params.iter().find(|(id, _)| *id == param.id) else {
                continue;
            };
            if checked {
                out.push_str(&format!(
                    "dart.checkTypeBound({js}, {}, {});\n",
                    e.rti(&param.bound),
                    crate::js::string_literal(&param.name)
                ));
            }
        }
    }
    for (i, p) in params.iter().enumerate() {
        let Some(n) = p.name else { continue };
        let Some(l) = e.param_local(n) else {
            continue;
        };
        if is_top(ctx, &l.ty) {
            continue;
        }
        let checked = every
            || called_by_javascript
            || ctx.outline.reached_with_more.contains(&fid)
            || p.covariant
            || occurs_covariantly(&l.ty, &class_param_ids, true)
            || class.is_some_and(|c| overrides_covariant(ctx, c, fid, i, p));
        if checked {
            // The type of the outline keeps the `?` of `void f()?`, which the one of the
            // local does not have.
            let declared = &ctx.outline.functions[fid.0 as usize].parameters;
            let ty = (declared.get(i)).map_or_else(|| l.ty.clone(), |d| ctx.ty_of(d.ty));
            if called_by_javascript {
                out.push_str(&e.member_entry_check(callable, &ty, &l.js));
                out.push_str(";\n");
            } else {
                out.push_str(&format!("{1}[_as]({0});\n", l.js, e.rti(&ty)));
            }
        }
    }
    out
}

/// Whether the method `fid` of `c` overrides a supertype method in which the
/// bound of the type parameter `i` mentions that supertype's type parameters (the
/// override keeps the CFE's check of that bound).
pub(crate) fn overrides_class_bounded(
    ctx: &Ctx,
    c: ClassId,
    fid: dartforge_elements::model::FunctionElementId,
    i: usize,
) -> bool {
    let f = ctx.program.function(fid);
    let mut seen = HashSet::default();
    let mut queue: Vec<ClassId> = ctx.class_supers[c.0 as usize]
        .iter()
        .filter_map(|s| s.class())
        .collect();
    while let Some(k) = queue.pop() {
        if Some(k) == ctx.object || !seen.insert(k) {
            continue;
        }
        if let Some(g) = ctx.declared_for(k, f.name, f.library) {
            let ids: HashSet<u32> = ctx.covariant_param_ids(k);
            if ctx.outline.functions[g.0 as usize]
                .type_params
                .get(i)
                .is_some_and(|&tp| occurs_covariantly(&ctx.ty_param_of(tp).bound, &ids, true))
            {
                return true;
            }
        }
        queue.extend(
            ctx.class_supers[k.0 as usize]
                .iter()
                .filter_map(|s| s.class()),
        );
    }
    false
}

/// A parameter checked by a covariance forwarding stub
/// ([`covariance_stubs`]): positional by index, or named.
pub enum StubParam {
    Positional(usize),
    Named(String),
}

/// A forwarding stub the CFE inserts in a program class `c`, or in an application of one
/// of its mixins, for a method whose implementation does not check a parameter that the
/// interface there makes covariant (`class C2 extends CC2<int>` with
/// `CC2<X>.m(covariant X x)` abstract over `B2.m(num x)`): the stub checks
/// the parameter against the type of the implementation and calls `super`.
pub struct CovarianceStub {
    pub name: String,
    /// The library of the declaration, for a private name.
    pub library: LibraryId,
    pub implementation: FunctionElementId,
    pub signature: Ty,
    pub checks: Vec<StubCheck>,
    /// The type parameters whose type arguments the stub checks, with their bounds in the
    /// parameters of `c` and their names.
    pub bounds: Vec<(usize, Ty, String)>,
    /// The implementation is that of the mixin of the application: its copy there is the
    /// member, and the stub only tests for it.
    pub copied: bool,
}

/// A parameter of a [`CovarianceStub`], reified as `Object?`.
pub struct StubCheck {
    pub param: StubParam,
    /// The type of the implementation, in the parameters of `c`.
    pub ty: Ty,
    /// The stub tests the value. Without parameter checks (`-O3`, `-O4`) `dart2js` keeps
    /// only the cast that the front end writes in the stub: of an argument that may not
    /// have the type of the implementation (`_createForwardingImplIfNeeded`).
    pub tested: bool,
}

pub(crate) fn ast_params<'a>(ctx: &Ctx<'a>, fid: FunctionElementId) -> &'a [ast::Parameter] {
    match ctx.program.function(fid).node {
        FunctionRef::Function { unit, function } => ctx
            .program
            .unit(unit)
            .ast
            .function(function)
            .parameters
            .as_deref()
            .unwrap_or(&[]),
        _ => &[],
    }
}

/// Index in `params` of the parameter matching `p` of another declaration
/// (same position, or same name for a named one).
fn matching_param(
    params: &[dartforge_types::ParameterTypeData],
    p: &dartforge_types::ParameterTypeData,
    i: usize,
) -> Option<usize> {
    if p.kind == ast::ParameterKind::Named {
        params
            .iter()
            .position(|q| q.kind == ast::ParameterKind::Named && q.external_name == p.external_name)
    } else {
        params
            .get(i)
            .is_some_and(|q| q.kind != ast::ParameterKind::Named)
            .then_some(i)
    }
}

/// The setter `fid` (named `name`) of class `c` checks its value on entry:
/// its parameter is covariant (written `covariant`, or mentioning the class's
/// type parameters covariantly), overrides a covariant setter parameter of
/// a supertype, or is checked by the pragma of the setter. Writing in place what
/// it writes would skip that check ([`crate::accessor_inline`]).
pub(crate) fn setter_param_checked(
    ctx: &Ctx,
    c: ClassId,
    fid: dartforge_elements::model::FunctionElementId,
    name: dartforge_intern::SymbolId,
) -> bool {
    param_covariant_in(ctx, c, fid, 0)
        || overrides_covariant_setter(ctx, c, name, ctx.lib_of_class(c))
        || crate::checks::Checks::of_function(ctx, fid).every_parameter(ctx)
            && (ctx.outline.functions[fid.0 as usize].parameters.first())
                .is_some_and(|p| !is_top(ctx, &ctx.ty_of(p.ty)))
}

/// Parameter `j` of method `g` declared in `k` is covariant there.
pub(crate) fn param_covariant_in(ctx: &Ctx, k: ClassId, g: FunctionElementId, j: usize) -> bool {
    let ps = &ctx.outline.functions[g.0 as usize].parameters;
    let ids: HashSet<u32> = ctx.covariant_param_ids(k);
    occurs_covariantly(&ctx.ty_of(ps[j].ty), &ids, true)
        || ast_params(ctx, g).get(j).is_some_and(|q| q.covariant)
}

/// `c` and its supertypes, without `Object`.
fn with_supertypes(ctx: &Ctx, c: ClassId) -> Vec<ClassId> {
    let mut closure: Vec<ClassId> = Vec::new();
    let mut stack = vec![c];
    while let Some(k) = stack.pop() {
        if closure.contains(&k) || Some(k) == ctx.object {
            continue;
        }
        closure.push(k);
        stack.extend(
            ctx.class_supers[k.0 as usize]
                .iter()
                .filter_map(|s| s.class()),
        );
    }
    closure
}

/// The [`CovarianceStub`]s of `c` or, with `application`, of the application of that
/// mixin of `c` ([`Ctx::applied_mixins`]), which is a class of its own in the CFE: `super`
/// in a later mixin and in `c` reaches the stubs there. What is below (the superclass, or
/// the application of the mixin before) has its own, and a method that it checks already is
/// the same function in `c`: `super.m == m`.
pub fn covariance_stubs(ctx: &Ctx, c: ClassId, application: Option<usize>) -> Vec<CovarianceStub> {
    let class = ctx.program.class(c);
    let is_sdk = |k: ClassId| ctx.libs[ctx.lib_of_class(k).0 as usize].is_sdk;
    if is_sdk(c) || class.kind == dartforge_elements::model::ClassKind::Mixin {
        return Vec::new();
    }
    let implicit = crate::checks::Checks::level_default(ctx).parameters;
    // An enum extends a class of the SDK, whose members are checked.
    let sc = ctx.superclass_of(c).filter(|&s| Some(s) != ctx.object);
    if sc.is_none() && class.mixin_classes.is_empty() {
        return Vec::new();
    }
    let mut applied = ctx.applied_mixins(c);
    applied.truncate(application.map_or(applied.len(), |i| i + 1));
    // The mixin whose members the application has.
    let here = application.and_then(|_| applied.last().copied());
    let under = &applied[..applied.len() - usize::from(here.is_some())];
    let closure = match here {
        None => with_supertypes(ctx, c),
        Some(_) => application_types(ctx, c, &applied),
    };
    let below = (!under.is_empty() || sc.is_some_and(|s| !is_sdk(s)))
        .then(|| application_types(ctx, c, under));
    // Where the implementation is, in the order of the search.
    let chain = application_chain(ctx, c, &applied);
    // A private name is a member of each library that declares it.
    let mut names: Vec<(SymbolId, LibraryId)> = Vec::new();
    for &k in &closure {
        for (&sym, &g) in &ctx.program.class(k).instance_members {
            let f = ctx.program.function(g);
            if matches!(f.kind, FunctionKind::Function | FunctionKind::Operator) && !f.static_ {
                let private = ctx.name(sym).starts_with('_');
                let member = (sym, ctx.lib_of_class(if private { k } else { c }));
                if !names.contains(&member) {
                    names.push(member);
                }
            }
        }
    }
    names.sort_by_key(|(s, library)| (s.as_u32(), library.0));
    let mut out = Vec::new();
    for (sym, library) in names {
        let name = ctx.interner.resolve(sym).to_string();
        let declared = (ctx.declared_for(c, sym, library)).filter(|_| here.is_none());
        if declared.is_some_and(|g| !ctx.program.function(g).abstract_) {
            continue;
        }
        // The implementation, with its types in the parameters of `c` (`class H<T>
        // extends G<T>`: `G<H.T>`). An abstract declaration on the way does not hide it.
        let Some(imp) = chain.iter().find_map(|&k| {
            let g = ctx.declared_for(k, sym, library)?;
            let f = ctx.program.function(g);
            if f.abstract_ || !matches!(f.kind, FunctionKind::Function | FunctionKind::Operator) {
                return None;
            }
            let sup = ctx.as_super(&ctx.this_ty(c), k)?;
            let subst: HashMap<u32, Ty> = ctx.class_params[k.0 as usize]
                .iter()
                .map(|q| q.id)
                .zip(sup.args().iter().cloned())
                .collect();
            Some(crate::ctx::Member {
                class: k,
                kind: crate::ctx::MemberKind::Method(g),
                subst,
            })
        }) else {
            continue;
        };
        let crate::ctx::MemberKind::Method(imp_fid) = imp.kind else {
            continue;
        };
        let owner = imp.class;
        // `Object` has no parameter to check: `==` takes `null` before its call.
        if Some(owner) == ctx.object {
            continue;
        }
        let imp_params = &ctx.outline.functions[imp_fid.0 as usize].parameters;
        // `c`'s member signature: its own (abstract) declaration, or the
        // combined signature of the direct supertypes' members (the one that
        // is a subtype of all the others).
        let own = declared.map(|g| ctx.fn_ty(g));
        let signature = || match own {
            Some(t) => t,
            None => {
                let supers: Vec<Ty> = match here {
                    None => ctx.class_supers[c.0 as usize].clone(),
                    Some(_) => (ctx.superclass_of(c).iter().chain(&applied))
                        .filter_map(|&k| ctx.as_super(&ctx.this_ty(c), k))
                        .collect(),
                };
                let sigs: Vec<Ty> = (supers.iter())
                    .filter_map(|st| ctx.lookup_member(st, &name, false, library))
                    .map(|m| ctx.member_ty(&m))
                    .collect();
                let proved = |t: &Ty, u: &Ty| {
                    let (t, u) = Ty::with_same_params(t, u);
                    ctx.proves_subtype(&t, &u)
                };
                sigs.iter()
                    .find(|t| sigs.iter().all(|u| proved(t, u)))
                    .or_else(|| {
                        sigs.iter()
                            .find(|t| sigs.iter().all(|u| ctx.fits_with_check(t, u)))
                    })
                    .or_else(|| sigs.first())
                    .cloned()
                    .unwrap_or(Ty::Dynamic)
            }
        };
        // The implementation's own parameter types, in `c`.
        let Ty::Fn {
            type_params: itypes,
            pos: ipos,
            opt: iopt,
            named: inamed,
            ..
        } = ctx.member_ty(&imp)
        else {
            continue;
        };
        // Some declaration of the parameter in `classes` has the word
        // `covariant`.
        let written = |classes: &[ClassId], p: &dartforge_types::ParameterTypeData, i: usize| {
            classes.iter().any(|&k| {
                ctx.declared_for(k, sym, library).is_some_and(|g| {
                    let gp = &ctx.outline.functions[g.0 as usize].parameters;
                    matching_param(gp, p, i)
                        .is_some_and(|j| ast_params(ctx, g).get(j).is_some_and(|q| q.covariant))
                })
            })
        };
        let above = with_supertypes(ctx, owner);
        let below = (below.as_deref()).filter(|_| here != Some(owner));
        // Some declaration of the parameter in `classes` has a type parameter of its class.
        let by_class = |classes: &[ClassId], p: &dartforge_types::ParameterTypeData, i: usize| {
            classes.iter().any(|&k| {
                ctx.declared_for(k, sym, library).is_some_and(|g| {
                    let gp = &ctx.outline.functions[g.0 as usize].parameters;
                    let ids = ctx.covariant_param_ids(k);
                    matching_param(gp, p, i)
                        .is_some_and(|j| occurs_covariantly(&ctx.ty_of(gp[j].ty), &ids, true))
                })
            })
        };
        // Why `classes` make the parameter covariant: the front end compares both reasons
        // with those of the superclass (`ForwardingNode.finalize`).
        let reasons = |classes: &[ClassId], p: &dartforge_types::ParameterTypeData, i: usize| {
            [written(classes, p, i), by_class(classes, p, i)]
        };
        let mut checks = Vec::new();
        // The parameters that the implementation already has covariant.
        let mut others = Vec::new();
        // A parameter that takes anything needs no check, but the front end makes the
        // method: `super.m == m` is false.
        let mut made = false;
        let mut inherited = true;
        for (i, p) in imp_params.iter().enumerate() {
            let own_reasons = reasons(&above, p, i);
            let already = own_reasons.contains(&true);
            let all = reasons(&closure, p, i);
            let added = [0, 1].map(|r| all[r] && !own_reasons[r]);
            if !all.contains(&true) {
                continue;
            }
            if added.contains(&true) {
                made = true;
                inherited &= below.is_some_and(|below| {
                    let there = reasons(below, p, i);
                    (0..2).all(|r| !added[r] || there[r])
                });
            }
            // Checked against the implementation's type (in `c`): the
            // interface only makes the parameter covariant.
            let (param, ty) = if p.kind == ast::ParameterKind::Named {
                let Some(n) = p.external_name else { continue };
                let n = ctx.interner.resolve(n).to_string();
                let Some(t) = inamed.iter().find(|(m, _, _)| *m == n).map(|e| e.1.clone()) else {
                    continue;
                };
                (StubParam::Named(n), t)
            } else {
                let Some(t) = ipos.iter().chain(iopt.iter()).nth(i).cloned() else {
                    continue;
                };
                (StubParam::Positional(i), t)
            };
            if is_top(ctx, &ty) {
                continue;
            }
            let check = StubCheck {
                param,
                ty,
                tested: implicit && !already,
            };
            match already {
                true => others.push(check),
                false => checks.push(check),
            }
        }
        // The bounds of the type parameters, as the parameters.
        let bounded = |classes: &[ClassId], i: usize| {
            classes.iter().any(|&k| {
                ctx.declared_for(k, sym, library).is_some_and(|g| {
                    let ids = ctx.covariant_param_ids(k);
                    (ctx.outline.functions[g.0 as usize].type_params.get(i))
                        .is_some_and(|&p| occurs_covariantly(&ctx.ty_param_of(p).bound, &ids, true))
                })
            })
        };
        let mut bounds = Vec::new();
        for (i, p) in itypes.into_iter().enumerate() {
            if bounded(&above, i) || !bounded(&closure, i) {
                continue;
            }
            made = true;
            inherited &= below.is_some_and(|below| bounded(below, i));
            if implicit && !is_top(ctx, &p.bound) && !no_reify_generic_fn(ctx, imp_fid) {
                bounds.push((i, *p.bound, p.name));
            }
        }
        // The front end passes no call on to a method that cannot take all the arguments of
        // the one of the interface: a class below has its own.
        let more = || {
            (closure.iter())
                .filter_map(|&k| ctx.declared_for(k, sym, library))
                .any(|g| ctx.outline.takes_more_than(g, imp_fid))
        };
        if made && !inherited && !more() {
            let signature = signature();
            // No cast in an abstract declaration of `c` itself: the front end gives it a body
            // and the types of the implementation. The member of a mixin is copied into
            // the application, and has no stub over it there.
            if !implicit && declared.is_none() && here != Some(owner) {
                let (_, given) = Ty::with_same_params(&ctx.member_ty(&imp), &signature);
                for check in checks.iter_mut().chain(&mut others) {
                    check.tested = (given.parameter(&check.param))
                        .is_some_and(|given| !ctx.proves_subtype(given, &check.ty));
                }
                checks.extend(others.into_iter().filter(|check| check.tested));
            }
            out.push(CovarianceStub {
                name,
                library,
                implementation: imp_fid,
                signature,
                checks,
                bounds,
                copied: here == Some(owner),
            });
        }
    }
    out
}

impl Ty {
    /// The type that the function type has for `param`.
    fn parameter(&self, param: &StubParam) -> Option<&Ty> {
        let Ty::Fn {
            pos, opt, named, ..
        } = self
        else {
            return None;
        };
        match param {
            StubParam::Positional(i) => pos.iter().chain(opt).nth(*i),
            StubParam::Named(name) => (named.iter().find(|(n, _, _)| n == name)).map(|p| &p.1),
        }
    }
}

/// The superclass of `c` with the mixins `applied`, in the order of the search for an
/// implementation.
fn application_chain(ctx: &Ctx, c: ClassId, applied: &[ClassId]) -> Vec<ClassId> {
    let mut chain: Vec<ClassId> = applied.iter().rev().copied().collect();
    for k in std::iter::successors(ctx.superclass_of(c), |&k| ctx.superclass_of(k)) {
        chain.push(k);
        chain.extend(ctx.applied_mixins(k).into_iter().rev());
    }
    chain
}

/// Every type of the superclass of `c` with the mixins `applied`, without `Object`.
fn application_types(ctx: &Ctx, c: ClassId, applied: &[ClassId]) -> Vec<ClassId> {
    (ctx.superclass_of(c).iter().chain(applied))
        .flat_map(|&k| with_supertypes(ctx, k))
        .collect()
}

/// A setter that a program class inherits from a superclass or an applied
/// mixin that does not check its value, although a supertype of the class
/// makes it covariant (`class S extends F implements G<num>`, with `num g` in
/// `F` and `T g` in `G<T>`): the class gets a setter that checks the value
/// against the type of the implementation and calls `super`, as the
/// forwarding stub of the CFE does (`ForwardingNode.finalize`,
/// front_end/lib/src/kernel/forwarding_node.dart: the covariance of the
/// superclass's member is not that of the combined signature).
pub(crate) struct SetterStub {
    pub name: SymbolId,
    /// The library of the declaration, for a private name.
    pub library: LibraryId,
    /// The type of the value, in the parameters of the class.
    pub ty: Ty,
    /// The class inherits the getter of the pair, which the setter alone
    /// would hide.
    pub getter: bool,
}

/// The [`SetterStub`]s of the program ([`Ctx::setter_stubs`]).
#[derive(Default)]
pub(crate) struct SetterStubs {
    by_class: HashMap<ClassId, Vec<SetterStub>>,
    /// Those of the applications of a class: by its index in [`Ctx::applied_mixins`].
    by_application: HashMap<(ClassId, usize), Vec<SetterStub>>,
    /// The implementations under a stub: their class and their name.
    overridden: HashSet<(ClassId, SymbolId)>,
    /// The classes with a stub, by the name of the member.
    classes: HashMap<SymbolId, Vec<ClassId>>,
}

impl SetterStubs {
    pub fn of(&self, c: ClassId) -> &[SetterStub] {
        self.by_class.get(&c).map_or(&[], Vec::as_slice)
    }
    /// The stubs that `super` reaches in `c`, or in the mixins after its application `i`.
    pub fn of_application(&self, c: ClassId, i: usize) -> &[SetterStub] {
        self.by_application.get(&(c, i)).map_or(&[], Vec::as_slice)
    }
    /// The stub of `c` over the member that a declaration `name` of `c`
    /// overrides: a private name of another library is another member.
    pub fn under(&self, ctx: &Ctx, c: ClassId, name: &str) -> Option<&SetterStub> {
        self.of(c).iter().find(|stub| {
            ctx.name(stub.name) == name
                && (!name.starts_with('_') || stub.library == ctx.lib_of_class(c))
        })
    }
    /// A stub overrides the member `name` of `c`: a field is then an accessor
    /// pair over its own storage.
    pub fn overrides(&self, c: ClassId, name: SymbolId) -> bool {
        self.overridden.contains(&(c, name))
    }
    pub fn classes_with(&self, name: SymbolId) -> &[ClassId] {
        self.classes.get(&name).map_or(&[], Vec::as_slice)
    }
}

/// The members with a setter that the declarations of `k` alone make
/// covariant.
fn declared_covariant_setters(ctx: &Ctx, k: ClassId) -> Vec<SymbolId> {
    let class = ctx.program.class(k);
    let mut out = Vec::new();
    for (&key, &g) in &class.instance_members {
        let f = ctx.program.function(g);
        if f.kind != FunctionKind::Setter || f.static_ {
            continue;
        }
        if param_covariant_in(ctx, k, g, 0)
            && let Some(name) = ctx.name(key).strip_suffix("_=")
        {
            out.extend(ctx.sym(name));
        }
    }
    for &v in &class.fields {
        if !ctx.program.variable(v).static_
            && crate::module::assignable_field(ctx, v)
            && declares_covariant_field(ctx, k, v)
        {
            out.push(ctx.program.variable(v).name);
        }
    }
    out
}

/// Why `classes` make the setter `name` covariant: the word, and a type parameter of the
/// class. The front end compares each with that of the superclass
/// (`ForwardingNode.finalize`).
fn setter_reasons(ctx: &Ctx, classes: &[ClassId], name: SymbolId, library: LibraryId) -> [bool; 2] {
    let key = ctx.sym(&format!("{}_=", ctx.name(name)));
    let private = ctx.name(name).starts_with('_');
    let mut out = [false; 2];
    for &k in classes {
        if private && ctx.lib_of_class(k) != library {
            continue;
        }
        let mut add = |word: bool, ty: &Ty| {
            out[0] |= word;
            out[1] |= occurs_covariantly(ty, &ctx.covariant_param_ids(k), true);
        };
        if let Some(g) = key.and_then(|key| ctx.declared_for(k, key, library))
            && ctx.program.function(g).kind == FunctionKind::Setter
            && let Some(p) = ctx.outline.functions[g.0 as usize].parameters.first()
        {
            let word = ast_params(ctx, g).first().is_some_and(|p| p.covariant);
            add(word, &ctx.ty_of(p.ty));
        }
        for &v in &ctx.program.class(k).fields {
            let field = ctx.program.variable(v);
            if field.name == name && !field.static_ && crate::module::assignable_field(ctx, v) {
                add(has_covariant_word(ctx, v), &ctx.var_ty(v));
            }
        }
    }
    out
}

/// A type of the SDK that the class `c` has lets a value of another type reach the setter
/// `name`, by its own type arguments: `first` of a `List<num>` that is a `List<int>`. That
/// write uses the symbol of the name.
pub(crate) fn sdk_setter_varies(ctx: &Ctx, c: ClassId, name: SymbolId) -> bool {
    let mut types = with_supertypes(ctx, c);
    types.retain(|&k| ctx.libs[ctx.lib_of_class(k).0 as usize].is_sdk);
    setter_reasons(ctx, &types, name, ctx.lib_of_class(c))[1]
}

/// The setter `name` that the class `c` inherits, its class and its type in `c`, where the
/// front end writes a cast over it in `c` itself or, without `whole`, in the application of
/// the last mixin of `applied`. Without parameter checks (`-O3`, `-O4`) `dart2js` keeps that
/// cast only, as for a method ([`covariance_stubs`]).
fn setter_cast(
    ctx: &Ctx,
    c: ClassId,
    applied: &[ClassId],
    whole: bool,
    name: SymbolId,
    library: LibraryId,
) -> Option<(ClassId, Ty)> {
    let text = ctx.name(name);
    let key = ctx.sym(&format!("{text}_="))?;
    // No cast in an abstract declaration of `c` itself: the front end gives it a body and
    // the types of the implementation.
    if whole && ctx.declared_for(c, key, library).is_some() {
        return None;
    }
    let under = &applied[..applied.len() - usize::from(!whole)];
    let closure = match whole {
        true => with_supertypes(ctx, c),
        false => application_types(ctx, c, applied),
    };
    let all = setter_reasons(ctx, &closure, name, library);
    // Without the word, the types of the supertypes let through no value of another type.
    if !all[0] {
        return None;
    }
    let (owner, ty) = (application_chain(ctx, c, applied).into_iter()).find_map(|k| {
        let ty = crate::module::own_concrete_setter(ctx, k, library, text)?;
        Some((k, ty))
    })?;
    // The member of a mixin is copied into the application, with no stub over it there.
    if !whole && applied.last() == Some(&owner) {
        return None;
    }
    // How a field of the SDK is stored does not depend on the program.
    if ctx.libs[ctx.lib_of_class(owner).0 as usize].is_sdk
        && ctx
            .program
            .function(ctx.declared_for(owner, key, library)?)
            .kind
            != FunctionKind::Setter
    {
        return None;
    }
    let own = setter_reasons(ctx, &with_supertypes(ctx, owner), name, library);
    let there = setter_reasons(ctx, &application_types(ctx, c, under), name, library);
    if !(0..2).any(|r| all[r] && !own[r] && !there[r]) {
        return None;
    }
    let this = ctx.this_ty(c);
    let seen = ctx.as_super(&this, owner)?;
    let ids = ctx.class_params[owner.0 as usize].iter().map(|q| q.id);
    let ty = ty.subst(&ids.zip(seen.args().iter().cloned()).collect());
    // The type of the setter in the interface: the one that takes the values of all.
    let supers: Vec<Ty> = match whole {
        true => ctx.class_supers[c.0 as usize].clone(),
        false => (ctx.superclass_of(c).iter().chain(applied))
            .filter_map(|&k| ctx.as_super(&this, k))
            .collect(),
    };
    let given: Vec<Ty> = (supers.iter())
        .filter_map(|st| ctx.lookup_member(st, text, true, library))
        .map(|m| ctx.member_ty(&m))
        .collect();
    let given = (given.iter())
        .find(|t| given.iter().all(|u| ctx.proves_subtype(u, t)))
        .or_else(|| (given.iter()).find(|t| given.iter().all(|u| ctx.fits_with_check(u, t))))
        .or_else(|| given.first())?;
    (!ctx.proves_subtype(given, &ty)).then_some((owner, ty))
}

/// The [`setter_cast`] that a write of the setter `name` of `c` reaches first: in `c`, or in
/// the application of one of its `mixins` with no setter of its own over it.
fn inherited_setter_cast(
    ctx: &Ctx,
    c: ClassId,
    mixins: &[ClassId],
    name: SymbolId,
    library: LibraryId,
) -> Option<(ClassId, Ty)> {
    let own = |k| crate::module::own_concrete_setter(ctx, k, library, ctx.name(name)).is_some();
    setter_cast(ctx, c, mixins, true, name, library).or_else(|| {
        // The mixins from the last one, down to the one whose setter is the implementation.
        let over = mixins.iter().rev().take_while(|&&k| !own(k)).count();
        (0..over)
            .find_map(|i| setter_cast(ctx, c, &mixins[..mixins.len() - i], false, name, library))
    })
}

/// A member of the class `c` uses `super.name`.
fn uses_through_super(ctx: &Ctx, c: ClassId, name: SymbolId) -> bool {
    let mut members: HashMap<u32, Vec<Span>> = HashMap::default();
    for (unit, member) in class_members(ctx, c) {
        let span = ctx.program.unit(unit).ast.member(member).span;
        members.entry(unit.0).or_default().push(span);
    }
    members.iter().any(|(&unit, spans)| {
        let ast = &ctx.program.units[unit as usize].ast;
        ast.exprs.iter().any(|e| {
            let ExprKind::Property {
                target, name: n, ..
            } = &e.kind
            else {
                return false;
            };
            n.sym == name
                && matches!(ast.expr(*target).kind, ExprKind::Super)
                && (spans.iter()).any(|s| s.start <= e.span.start && e.span.end <= s.end)
        })
    })
}

pub(crate) fn compute_setter_stubs(ctx: &Ctx) -> SetterStubs {
    let mut out = SetterStubs::default();
    let implicit = crate::checks::Checks::level_default(ctx).parameters;
    let classes = || (0..ctx.program.classes.len() as u32).map(ClassId);
    let covariant: HashMap<ClassId, Vec<SymbolId>> = classes()
        .map(|k| (k, declared_covariant_setters(ctx, k)))
        .filter(|(_, names)| !names.is_empty())
        .collect();
    let is_sdk = |k: ClassId| ctx.libs[ctx.lib_of_class(k).0 as usize].is_sdk;
    // The member `name`, of the library `lib` when private, is covariant in
    // `k`: its concrete setter there checks the value.
    let covers = |k: ClassId, name: SymbolId, lib: LibraryId, private: bool| {
        std::iter::once(&k).chain(ctx.class_supers(k)).any(|x| {
            covariant.get(x).is_some_and(|names| names.contains(&name))
                && (!private || ctx.lib_of_class(*x) == lib)
        })
    };
    for c in classes() {
        let class = ctx.program.class(c);
        if matches!(class.kind, ClassKind::Mixin | ClassKind::ExtensionType)
            || is_sdk(c)
            || ctx.is_js_class(c)
        {
            continue;
        }
        let mut names: Vec<(SymbolId, LibraryId)> = Vec::new();
        for k in std::iter::once(&c).chain(ctx.class_supers(c)) {
            for &name in covariant.get(k).into_iter().flatten() {
                let private = ctx.name(name).starts_with('_');
                let lib = ctx.lib_of_class(if private { *k } else { c });
                if !names.contains(&(name, lib)) {
                    names.push((name, lib));
                }
            }
        }
        names.sort_unstable_by_key(|(name, lib)| (ctx.name(*name), lib.0));
        let mixins = ctx.applied_mixins(c);
        for (name, library) in names {
            let text = ctx.name(name);
            let private = text.starts_with('_');
            if crate::module::own_concrete_setter(ctx, c, library, text).is_some() {
                continue;
            }
            let found = match implicit {
                true => crate::module::inherited_setter(ctx, c, None, library, text),
                false => inherited_setter_cast(ctx, c, &mixins, name, library),
            };
            let Some((owner, ty)) = found else {
                continue;
            };
            if implicit
                && (is_sdk(owner) || is_top(ctx, &ty) || covers(owner, name, library, private))
            {
                continue;
            }
            // The superclass has the stub already.
            if implicit
                && !ctx.mixins_of(c).contains(&owner)
                && ctx
                    .superclass_of(c)
                    .is_some_and(|sc| !is_sdk(sc) && covers(sc, name, library, private))
            {
                continue;
            }
            let getter = ctx
                .lookup_member(&ctx.this_ty(c), text, false, library)
                .is_some_and(|m| match m.kind {
                    crate::ctx::MemberKind::Getter(f) => !ctx.program.function(f).abstract_,
                    _ => true,
                });
            out.overridden.insert((owner, name));
            out.classes.entry(name).or_default().push(c);
            out.by_class.entry(c).or_default().push(SetterStub {
                name,
                library,
                ty,
                getter,
            });
        }
        // The applications under a mixin whose `super` may write the member, or under `c`,
        // where its own does.
        for i in 0..mixins.len() {
            let (applied, later) = mixins.split_at(i + 1);
            let own = application_types(ctx, c, applied);
            let mut names: Vec<(SymbolId, LibraryId)> = Vec::new();
            for k in &own {
                for &name in covariant.get(k).into_iter().flatten() {
                    let private = ctx.name(name).starts_with('_');
                    names.push((name, ctx.lib_of_class(if private { *k } else { c })));
                }
            }
            names.sort_unstable_by_key(|(name, lib)| (ctx.name(*name), lib.0));
            names.dedup();
            if names.is_empty() {
                continue;
            }
            let below = application_types(ctx, c, &applied[..i]);
            let chain = application_chain(ctx, c, applied);
            for (name, library) in names {
                let text = ctx.name(name);
                let private = text.starts_with('_');
                let key = ctx.sym(&format!("{text}_="));
                let setter = |k: ClassId| ctx.declared_for(k, key?, library);
                // Only the word makes the setter take less than `super.name = v` lets
                // through: the type arguments of the superclass, and of the `on` types of
                // the later mixins, are those of `c`.
                let word = |k: ClassId| {
                    setter(k).is_some_and(|g| match ctx.program.function(g).variable {
                        Some(field) => has_covariant_word(ctx, field),
                        None => ast_params(ctx, g).first().is_some_and(|p| p.covariant),
                    })
                };
                if !own.iter().any(|&k| word(k))
                    || !(later.iter()).any(|&m| {
                        (with_supertypes(ctx, m).into_iter()).any(|k| k != m && setter(k).is_some())
                    }) && !uses_through_super(ctx, c, name)
                {
                    continue;
                }
                let found = match implicit {
                    false => setter_cast(ctx, c, applied, false, name, library),
                    true => (chain.iter())
                        .find_map(|&k| {
                            let ty = crate::module::own_concrete_setter(ctx, k, library, text)?;
                            Some((k, ty))
                        })
                        // Under the mixin `i` the stub is there already.
                        .filter(|&(owner, _)| {
                            !is_sdk(owner)
                                && !covers(owner, name, library, private)
                                && (owner == applied[i] || !below.iter().any(|&k| word(k)))
                        })
                        .and_then(|(owner, ty)| {
                            let seen = ctx.as_super(&ctx.this_ty(c), owner)?;
                            let ids = ctx.class_params[owner.0 as usize].iter().map(|q| q.id);
                            let ty = ty.subst(&ids.zip(seen.args().iter().cloned()).collect());
                            (!is_top(ctx, &ty)).then_some((owner, ty))
                        }),
                };
                let Some((owner, ty)) = found else {
                    continue;
                };
                let getter = chain.iter().any(|&k| {
                    ctx.declared_for(k, name, library).is_some_and(|g| {
                        let g = ctx.program.function(g);
                        let read = matches!(
                            g.kind,
                            FunctionKind::Getter | FunctionKind::ImplicitAccessor
                        );
                        read && !g.abstract_
                    })
                });
                // `c` inherits this check: it needs none of its own over it.
                let declares = |k: ClassId| {
                    setter(k).is_some() || ctx.declared_for(k, name, library).is_some()
                };
                if !private
                    && !later.iter().chain([&c]).any(|&k| declares(k))
                    && let Some(stubs) = out.by_class.get_mut(&c)
                {
                    stubs.retain(|stub| stub.name != name);
                }
                out.overridden.insert((owner, name));
                out.classes.entry(name).or_default().push(c);
                out.by_application
                    .entry((c, i))
                    .or_default()
                    .push(SetterStub {
                        name,
                        library,
                        ty,
                        getter,
                    });
            }
        }
    }
    out
}

/// The reified type of the method `fid` of the class `c` (its signature for
/// tear-offs and dynamic calls): a covariant parameter is `Object?`, as the VM,
/// dart2js and the DDC reify it. The method checks it on entry
/// (`user_covariance_checks`, and `covariance_checks` for a method of the SDK).
pub fn reified_method_type(
    ctx: &Ctx,
    c: ClassId,
    fid: dartforge_elements::model::FunctionElementId,
    ty: Ty,
) -> Ty {
    let f = ctx.program.function(fid);
    if f.static_ {
        return ty;
    }
    let FunctionRef::Function { unit, function } = f.node else {
        return ty;
    };
    let params = ctx
        .program
        .unit(unit)
        .ast
        .function(function)
        .parameters
        .as_deref()
        .unwrap_or(&[]);
    let Some(object) = ctx.object else { return ty };
    let class_param_ids: HashSet<u32> = ctx.covariant_param_ids(c);
    let Ty::Fn {
        type_params,
        ret,
        mut pos,
        mut opt,
        mut named,
        nullable,
    } = ty
    else {
        return ty;
    };
    let top = Ty::Iface {
        class: object,
        args: Vec::new(),
        nullable: true,
    };
    let data = &ctx.outline.functions[fid.0 as usize];
    let mut k = 0;
    for (i, p) in params.iter().enumerate() {
        let declared = data
            .parameters
            .get(i)
            .map(|q| ctx.ty_of(q.ty))
            .unwrap_or(Ty::Dynamic);
        let covariant = p.covariant
            || occurs_covariantly(&declared, &class_param_ids, true)
            || overrides_covariant(ctx, c, fid, i, p);
        if p.kind == ast::ParameterKind::Named {
            if covariant && let Some(n) = p.name {
                let name = ctx.name(n.sym);
                if let Some(entry) = named.iter_mut().find(|(m, _, _)| m == name) {
                    entry.1 = top.clone();
                }
            }
            continue;
        }
        if covariant {
            if k < pos.len() {
                pos[k] = top.clone();
            } else if let Some(t) = opt.get_mut(k - pos.len()) {
                *t = top.clone();
            }
        }
        k += 1;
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

/// `dynamic`, `void` or `Object?`: nothing to check.
pub(crate) fn is_top(ctx: &Ctx, t: &Ty) -> bool {
    match t {
        Ty::Dynamic | Ty::Void => true,
        Ty::Iface {
            class,
            nullable: true,
            ..
        } => Some(*class) == ctx.object,
        _ => false,
    }
}

/// Parameter `i` (`p`) of the method `fid` of class `c` overrides a covariant
/// parameter of a same-named member of some supertype: written `covariant`
/// there, or mentioning that class's type parameters covariantly.
pub(crate) fn overrides_covariant(
    ctx: &Ctx,
    c: ClassId,
    fid: dartforge_elements::model::FunctionElementId,
    i: usize,
    p: &ast::Parameter,
) -> bool {
    let function = ctx.program.function(fid);
    // A setter has the name of its getter, and another key in the class.
    let is_setter = function.kind == FunctionKind::Setter;
    let name = match is_setter {
        true => ctx.sym(&format!("{}_=", ctx.name(function.name))),
        false => Some(function.name),
    };
    let Some(name) = name else { return false };
    let library = function.library;
    let mut seen: HashSet<ClassId> = HashSet::default();
    let mut stack: Vec<ClassId> = ctx.class_supers[c.0 as usize]
        .iter()
        .filter_map(|s| s.class())
        .collect();
    while let Some(k) = stack.pop() {
        if !seen.insert(k) || Some(k) == ctx.object {
            continue;
        }
        stack.extend(
            ctx.class_supers[k.0 as usize]
                .iter()
                .filter_map(|s| s.class()),
        );
        let Some(g) = ctx.declared_for(k, name, library) else {
            continue;
        };
        // The setter of a field.
        if let Some(v) = ctx.program.function(g).variable
            && is_setter
            && declares_covariant_field(ctx, k, v)
        {
            return true;
        }
        let gp = &ctx.outline.functions[g.0 as usize].parameters;
        let j = if p.kind == ast::ParameterKind::Named {
            gp.iter().position(|q| {
                q.kind == ast::ParameterKind::Named && q.external_name == p.name.map(|n| n.sym)
            })
        } else {
            (gp.get(i)
                .is_some_and(|q| q.kind != ast::ParameterKind::Named))
            .then_some(i)
        };
        let Some(j) = j else { continue };
        let ids: HashSet<u32> = ctx.covariant_param_ids(k);
        if occurs_covariantly(&ctx.ty_of(gp[j].ty), &ids, true) {
            return true;
        }
        if let dartforge_elements::model::FunctionRef::Function { unit, function } =
            ctx.program.function(g).node
            && ctx
                .program
                .unit(unit)
                .ast
                .function(function)
                .parameters
                .as_deref()
                .and_then(|ps| ps.get(j))
                .is_some_and(|q| q.covariant)
        {
            return true;
        }
    }
    false
}

/// A type parameter in `ids` occurs in a covariant position of `t` (`positive`
/// is the current polarity; a function parameter flips it).
pub(crate) fn occurs_covariantly(t: &Ty, ids: &HashSet<u32>, positive: bool) -> bool {
    match t {
        Ty::Param { id, .. } => positive && ids.contains(id),
        Ty::Iface { args, .. } => args.iter().any(|a| occurs_covariantly(a, ids, positive)),
        Ty::FutureOr { arg, .. } => occurs_covariantly(arg, ids, positive),
        Ty::Fn {
            type_params,
            ret,
            pos,
            opt,
            named,
            ..
        } => {
            // A bound is an invariant position.
            type_params.iter().any(|p| {
                occurs_covariantly(&p.bound, ids, true) || occurs_covariantly(&p.bound, ids, false)
            }) || occurs_covariantly(ret, ids, positive)
                || pos
                    .iter()
                    .chain(opt.iter())
                    .any(|p| occurs_covariantly(p, ids, !positive))
                || named
                    .iter()
                    .any(|(_, p, _)| occurs_covariantly(p, ids, !positive))
        }
        Ty::Record { pos, named, .. } => {
            pos.iter().any(|p| occurs_covariantly(p, ids, positive))
                || named
                    .iter()
                    .any(|(_, p)| occurs_covariantly(p, ids, positive))
        }
        _ => false,
    }
}

/// `@rest` on the last positional parameter (`compiler.dart:3722-3726`): the JS
/// parameter becomes `...name` — `gbind(f, @rest typeArgs)` receives all the
/// following arguments in an array.
pub fn with_rest(e: &FnEmitter, params: &[ast::Parameter], js: String) -> String {
    if e.ctx.sdk.is_none() || !e.ctx.libs[e.lib.0 as usize].is_sdk {
        return js;
    }
    let Some(last) = params
        .iter()
        .rev()
        .find(|p| p.kind != ast::ParameterKind::Named)
    else {
        return js;
    };
    if !last
        .metadata
        .iter()
        .any(|a| annotation_name(e.ctx, a) == "rest")
    {
        return js;
    }
    let Some(n) = last.name else { return js };
    let Some(l) = e.param_local(n) else {
        return js;
    };
    let name = l.js.clone();
    // The name is the last item of the positional parameter list.
    match js.rfind(name.as_str()) {
        Some(p) if js[p..].trim_end() == name => format!("{}...{}", &js[..p], &js[p..]),
        _ => js,
    }
}

// --------------------------------------------------------------------- intrinsics

/// The intrinsic that `fid` is, if it is one.
pub fn intrinsic_of(ctx: &Ctx, fid: FunctionElementId) -> Option<Intrinsic> {
    ctx.sdk.as_ref()?.intrinsics.get(&fid).copied()
}

/// Constant string value of an expression: a literal without interpolation or an
/// identifier of a top-level constant with a literal initializer (the
/// `JS_EMBEDDED_GLOBAL('', RTI_UNIVERSE)` of `rti.dart`).
fn constant_string(e: &FnEmitter, x: ExprId) -> Option<String> {
    match &e.expr(x).kind {
        ExprKind::String(lit) => lit.constant_value().map(|v| v.to_string_lossy()),
        ExprKind::Identifier(id) => {
            if let crate::expr::IdentTarget::Element(Element::Variable(v)) =
                e.ident_target(id.sym, x)
            {
                return variable_string(e.ctx, v);
            }
            None
        }
        ExprKind::Property { target, name, .. } => {
            // `prefix.CONST`
            if let ExprKind::Identifier(id) = &e.expr(*target).kind {
                if let crate::expr::IdentTarget::Prefix(pf) = e.ident_target(id.sym, *target) {
                    let b = e
                        .ctx
                        .program
                        .lookup_prefixed_in_unit(e.unit, pf, name.sym)?;
                    if let Some(Element::Variable(v)) = b.getter {
                        return variable_string(e.ctx, v);
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn variable_string(ctx: &Ctx, v: VariableId) -> Option<String> {
    let var = ctx.program.variable(v);
    if !var.const_ {
        return None;
    }
    let VariableRef::TopLevel { unit, decl, index } = var.node else {
        return None;
    };
    let ast = &ctx.program.unit(unit).ast;
    let ast::DeclKind::Variables(l) = &ast.decl(decl).kind else {
        return None;
    };
    let init = l.variables.get(index)?.initializer?;
    match &ast.expr(init).kind {
        ExprKind::String(lit) => lit.constant_value().map(|v| v.to_string_lossy()),
        _ => None,
    }
}

/// Name of the referenced enum member (`JsGetName.RTI_NAME` → `RTI_NAME`).
fn enum_member_name(e: &FnEmitter, x: ExprId) -> Option<String> {
    match &e.expr(x).kind {
        ExprKind::Property { name, .. } => Some(e.name(name.sym).to_string()),
        ExprKind::Identifier(id) => Some(e.name(id.sym).to_string()),
        _ => None,
    }
}

/// The class of a type literal (`Foo` or `prefix.Foo`).
fn literal_class(e: &FnEmitter, x: ExprId) -> Option<ClassId> {
    match &e.expr(x).kind {
        ExprKind::Identifier(id) => match e.ident_target(id.sym, x) {
            crate::expr::IdentTarget::Element(Element::Class(c)) => Some(c),
            crate::expr::IdentTarget::Element(Element::Typedef(td)) => match e
                .ctx
                .ty_of(e.ctx.outline.typedefs[td.0 as usize].target_type)
            {
                Ty::Iface { class, .. } => Some(class),
                _ => None,
            },
            _ => None,
        },
        ExprKind::Property { target, name, .. } => {
            let ExprKind::Identifier(id) = &e.expr(*target).kind else {
                return None;
            };
            let crate::expr::IdentTarget::Prefix(pf) = e.ident_target(id.sym, *target) else {
                return None;
            };
            let b = e
                .ctx
                .program
                .lookup_prefixed_in_unit(e.unit, pf, name.sym)?;
            match b.getter {
                Some(Element::Class(c)) => Some(c),
                _ => None,
            }
        }
        ExprKind::TypeArguments { target, .. } => literal_class(e, *target),
        _ => None,
    }
}

/// Static type of a call to a generic intrinsic (`JS<T>`, `unsafeCast<T>`): the
/// explicit type argument, otherwise the context's (downward inference, as the
/// CFE does), otherwise `dynamic`.
fn generic_call_type(e: &FnEmitter, args: &ast::Arguments, expected: Option<&Ty>) -> Ty {
    if let Some(t) = args.type_args.first() {
        return e.resolve_type(*t);
    }
    match expected {
        Some(t) if !matches!(t, Ty::Void) => t.clone(),
        _ => Ty::Dynamic,
    }
}

/// Emits an argument of `JS()` (`_isInForeignJS`, `compiler.dart:6460-6463`).
fn foreign_arg(e: &mut FnEmitter, x: ExprId) -> Js {
    let saved = std::mem::replace(&mut e.in_foreign_js, true);
    let (js, _) = e.emit_expr(x, None);
    e.in_foreign_js = saved;
    js
}

/// A piece of the *template*: JS text or a hole.
enum Piece {
    Text(String),
    Hole(ExprId),
}

/// The pieces of the `JS()` *template*: a literal with `#` (holes for the
/// following arguments) or with Dart interpolations (each `$x` becomes a hole,
/// in order).
fn template_pieces(e: &FnEmitter, tpl: ExprId, rest: &[ExprId]) -> Option<Vec<Piece>> {
    let ExprKind::String(lit) = &e.expr(tpl).kind else {
        return None;
    };
    let mut text = String::new();
    let mut interp: Vec<ExprId> = Vec::new();
    for part in lit.parts.iter() {
        match part {
            StringPart::Text(t) => text.push_str(&t.to_string_lossy()),
            StringPart::Interpolation(x) => {
                // Interpolation of a string constant: DDC folds the constant and
                // the value goes in as JS text (`compiler.dart:6435`).
                if let Some(s) = constant_string(e, *x) {
                    text.push_str(&s);
                } else {
                    text.push('#');
                    interp.push(*x);
                }
            }
        }
    }
    let holes: Vec<ExprId> = if interp.is_empty() {
        rest.to_vec()
    } else {
        interp
    };
    let mut out = Vec::new();
    let mut i = 0usize;
    let b = text.as_bytes();
    let mut start = 0usize;
    let mut n = 0usize;
    while i < b.len() {
        match b[i] {
            b'\'' | b'"' | b'`' => {
                let q = b[i];
                i += 1;
                while i < b.len() && b[i] != q {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                i += 1;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    i += 1;
                }
                i += 2;
            }
            b'#' => {
                out.push(Piece::Text(text[start..i].to_string()));
                let x = *holes.get(n)?;
                n += 1;
                out.push(Piece::Hole(x));
                i += 1;
                start = i;
            }
            _ => i += 1,
        }
    }
    out.push(Piece::Text(text[start.min(text.len())..].to_string()));
    Some(out)
}

fn is_plain_js_ident(s: &str) -> bool {
    js::is_js_ident(s)
}

/// Builds the text of `JS(type, 'template', a…)`. `None` if the call does not
/// have the expected shape (then it is emitted as a plain call, and the error
/// shows up).
pub fn js_text(e: &mut FnEmitter, args: &ast::Arguments) -> Option<String> {
    let list: Vec<ExprId> = args.args.iter().map(|a| a.value).collect();
    if list.len() < 2 {
        return None;
    }
    let pieces = template_pieces(e, list[1], &list[2..])?;
    // The arguments are emitted in the order they appear (effects and temps).
    let mut emitted: HashMap<u32, (Js, Option<String>)> = HashMap::default();
    for p in &pieces {
        if let Piece::Hole(x) = p {
            // A string literal that is an identifier: it may become a property
            // name (`#.#` with `'foo'` gives `.foo`, `compiler.dart` via the
            // `js_ast` printer).
            let lit = match &e.expr(*x).kind {
                ExprKind::String(l) => l.constant_value().map(|v| v.to_string_lossy()),
                _ => None,
            };
            let js = foreign_arg(e, *x);
            emitted.insert(x.0, (js, lit));
        }
    }
    let mut out = String::new();
    for p in &pieces {
        match p {
            Piece::Text(t) => out.push_str(t),
            Piece::Hole(x) => {
                let (js, lit) = &emitted[&x.0];
                let before = out.trim_end();
                // Only a dot on the same line: one ending a comment does not count.
                let trimmed = out.trim_end_matches([' ', '\t']);
                let after_dot = trimmed.ends_with('.') && !trimmed.ends_with("..");
                if after_dot {
                    match lit {
                        Some(s) if is_plain_js_ident(s) => out.push_str(s),
                        _ => {
                            // `a.#` with an expression: `a[expr]`.
                            let cut = trimmed.len() - 1;
                            out.truncate(cut);
                            out.push('[');
                            out.push_str(&js.code);
                            out.push(']');
                        }
                    }
                    continue;
                }
                let is_key = (before.ends_with('{') || before.ends_with(','))
                    && next_non_blank_is(&pieces, x, ':');
                if is_key {
                    match lit {
                        Some(s) if is_plain_js_ident(s) => out.push_str(s),
                        _ => {
                            out.push('[');
                            out.push_str(&js.code);
                            out.push(']');
                        }
                    }
                    continue;
                }
                let after_new = before.ends_with("new")
                    && before.len() >= 3
                    && !before[..before.len() - 3]
                        .ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$');
                if after_new {
                    out.push('(');
                    out.push_str(&js.code);
                    out.push(')');
                } else {
                    out.push_str(&js.at(P_PRIMARY));
                }
            }
        }
    }
    Some(out)
}

/// The text following hole `x` starts with `c` (after whitespace).
fn next_non_blank_is(pieces: &[Piece], x: &ExprId, c: char) -> bool {
    let mut found = false;
    for p in pieces {
        match p {
            Piece::Hole(y) if y.0 == x.0 => found = true,
            Piece::Text(t) if found => return t.trim_start().starts_with(c),
            Piece::Hole(_) if found => return false,
            _ => {}
        }
    }
    false
}

/// `JS()` whose *template* is a statement (`throw …`, `compiler.dart` via
/// `parseForeignJS`): the text, to be written in statement position.
pub fn js_statement(e: &mut FnEmitter, x: ExprId) -> Option<String> {
    e.ctx.sdk.as_ref()?;
    let ExprKind::Call { target, arguments } = &e.expr(x).kind else {
        return None;
    };
    let fid = called_function(e, *target)?;
    if intrinsic_of(e.ctx, fid) != Some(Intrinsic::Js) {
        return None;
    }
    let tpl = arguments.args.get(1)?.value;
    let ExprKind::String(lit) = &e.expr(tpl).kind else {
        return None;
    };
    let starts = match lit.parts.first() {
        Some(StringPart::Text(t)) => t.to_string_lossy().trim_start().starts_with("throw "),
        _ => false,
    };
    if !starts {
        return None;
    }
    js_text(e, arguments)
}

/// The top-level function `f` takes `count` type arguments, without bounds to check,
/// and nothing else.
fn takes_only_types(ctx: &Ctx, f: FunctionElementId, count: usize) -> bool {
    let function = ctx.program.function(f);
    let FunctionRef::Function { unit, function: of } = function.node else {
        return false;
    };
    let node = ctx.program.unit(unit).ast.function(of);
    function.class.is_none()
        && function.extension.is_none()
        && !function.external
        && function.patched_by.is_none()
        && !no_reify_generic_fn(ctx, f)
        && node.type_params.len() == count
        && node.type_params.iter().all(|p| p.bound.is_none())
        && (node.parameters.as_ref()).is_some_and(|parameters| parameters.is_empty())
}

/// The top-level function called by `callee(...)` (`f` or `prefix.f`).
pub(crate) fn called_function(e: &FnEmitter, callee: ExprId) -> Option<FunctionElementId> {
    match &e.expr(callee).kind {
        ExprKind::Identifier(id) => match e.ident_target(id.sym, callee) {
            crate::expr::IdentTarget::Element(Element::Function(f)) => Some(f),
            _ => None,
        },
        ExprKind::Property { target, name, .. } => {
            let ExprKind::Identifier(id) = &e.expr(*target).kind else {
                return None;
            };
            let crate::expr::IdentTarget::Prefix(pf) = e.ident_target(id.sym, *target) else {
                return None;
            };
            match e
                .ctx
                .program
                .lookup_prefixed_in_unit(e.unit, pf, name.sym)?
                .getter
            {
                Some(Element::Function(f)) => Some(f),
                _ => None,
            }
        }
        ExprKind::TypeArguments { target, .. } => called_function(e, *target),
        _ => None,
    }
}

/// Emits the call to an intrinsic. `None`: it is not an intrinsic (or the shape
/// does not match) — the caller emits the plain call.
pub fn emit_intrinsic(
    e: &mut FnEmitter,
    fid: FunctionElementId,
    args: &ast::Arguments,
    expected: Option<&Ty>,
) -> Option<(Js, Ty)> {
    let k = intrinsic_of(e.ctx, fid)?;
    let pos: Vec<ExprId> = args
        .args
        .iter()
        .filter(|a| a.name.is_none())
        .map(|a| a.value)
        .collect();
    let declared_ret = || match e.ctx.fn_ty(fid) {
        Ty::Fn { ret, .. } if !ret.mentions_params() => (*ret).clone(),
        _ => Ty::Dynamic,
    };
    match k {
        Intrinsic::Js => {
            let ty = generic_call_type(e, args, expected);
            // `Function.apply` (`core_patch.dart:96-101`) builds the object of
            // named arguments with `JS('', '#[#] = #', map, _symbolToString(symbol), arg)`:
            // with the short keys of named parameters
            // (`emit_js_production/src/nomeados.rs`), the source name is translated
            // at run time by `dart.nomeadoJS`.
            if e.class.is_some()
                && e.class == e.ctx.function_
                && e.ctx.filter.is_some_and(|f| f.named_table().is_some())
            {
                let tpl = pos.get(1).and_then(|t| constant_string(e, *t));
                if tpl.as_deref() == Some("#[#] = #") && pos.len() == 5 {
                    let a = foreign_arg(e, pos[2]).code;
                    let k = foreign_arg(e, pos[3]).code;
                    let v = foreign_arg(e, pos[4]).code;
                    return Some((Js::prim(format!("({a}[dart.nomeadoJS({k})] = {v})")), ty));
                }
            }
            let statement_template = pos.get(1).is_some_and(|t| match &e.expr(*t).kind {
                ExprKind::String(lit) => matches!(lit.parts.first(), Some(StringPart::Text(x)) if x.to_string_lossy().trim_start().starts_with("throw ")),
                _ => false,
            });
            let text = js_text(e, args)?;
            if statement_template {
                // A statement in expression position: inside an arrow function.
                return Some((Js::prim(format!("(() => {{ {text}; }})()")), ty));
            }
            // In parentheses: the *template* is free-form JS, and not every place
            // in the emitter checks precedence (`!JS('', '# || #', a, b)`).
            let simple = text
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$' | b'.'));
            if e.ctx.is_web_library(e.lib) && e.ctx.adopts_result(&ty) {
                return Some((Js::prim(format!("dart.adoptNative(({text}))")), ty));
            }
            if ty.is_dynamic() && !args.type_args.is_empty() && gives_page_value(e) {
                return Some((Js::prim(format!("dart.adoptHost(({text}))")), ty));
            }
            Some((
                if simple {
                    Js::prim(text)
                } else {
                    Js::prim(format!("({text})"))
                },
                ty,
            ))
        }
        Intrinsic::GetFlag => {
            let name = constant_string(e, *pos.first()?)?;
            // Omit variance-aware RTI only when no class declares variance.
            // The world's constants model uses the same semantic predicate;
            // the override can retain this machinery for diagnostic controls.
            let v = if name == "VARIANCE"
                && e.ctx.production()
                && !e.ctx.outline.has_declared_class_variance(e.ctx.table)
                && dartforge_elements::env_switch!("DARTFORGE_JSPROD_VARIANCE")
                    .is_none_or(|v| v != "1")
            {
                false
            } else if name == "OMIT_IMPLICIT_CHECKS" {
                // The production patches' flags (`crate::sdk_patches`): the
                // level's `--omit-implicit-checks`, and the table of the
                // shortened named keys.
                e.ctx.production() && e.ctx.filter.is_some_and(|f| f.omit_implicit_checks())
            } else if name == "NAMED_SOURCE_NAMES" {
                e.ctx.production()
                    && e.ctx
                        .filter
                        .is_some_and(|f| f.named_source_table().is_some())
            } else if name == "WEB_PEERS" {
                e.ctx.production() && e.ctx.program.needs_native_dispatch()
            } else if name == "HOST_VALUES" {
                e.ctx.production()
                    && e.ctx.native_dispatch
                    && e.ctx.filter.is_none_or(|f| f.host_values())
            } else if name == "JAVASCRIPT_FUNCTIONS" {
                e.ctx.javascript_functions
            } else if name == "EXTERNAL_TO_STRING" {
                e.ctx.program.declares_external_to_string(e.ctx.interner)
            } else {
                SdkMode::flag(&name)?
            };
            Some((Js::prim(if v { "true" } else { "false" }), e.ctx.t_bool()))
        }
        Intrinsic::GetName => {
            let n = enum_member_name(e, *pos.first()?)?;
            let js = match n.as_str() {
                "OPERATOR_IS_PREFIX" => "\"$is_\"".to_string(),
                "SIGNATURE_NAME" => "dart._functionRti".to_string(),
                "RTI_NAME" => "\"$ti\"".to_string(),
                "FUTURE_CLASS_TYPE_NAME" => {
                    js::string_literal(&e.ctx.recipe_of("dart:async", "Future", "async|Future"))
                }
                "LIST_CLASS_TYPE_NAME" => {
                    js::string_literal(&e.ctx.recipe_of("dart:core", "List", "core|List"))
                }
                "RTI_FIELD_AS" | "RTI_FIELD_IS" => {
                    let rti = e.ctx.sdk.as_ref()?.rti?;
                    e.private_sym(rti, if n == "RTI_FIELD_AS" { "_as" } else { "_is" })
                }
                _ => return None,
            };
            Some((Js::prim(js), declared_ret()))
        }
        Intrinsic::EmbeddedGlobal => {
            let name = constant_string(e, *pos.get(1)?)?;
            let js = if name == "arrayRti" {
                e.dartx("arrayRti")
            } else {
                format!("dart{}", js::prop_access(&name))
            };
            Some((Js::prim(js), generic_call_type(e, args, expected)))
        }
        Intrinsic::ClassRef => {
            let x = *pos.first()?;
            if let ExprKind::Identifier(id) = &e.expr(x).kind {
                if e.name(id.sym) == "Null" {
                    return Some((Js::prim("core.Null"), declared_ret()));
                }
            }
            let c = literal_class(e, x)?;
            Some((Js::prim(e.class_ref(c)), declared_ret()))
        }
        Intrinsic::TypeRef | Intrinsic::LegacyTypeRef => {
            let t = e.resolve_type(*args.type_args.first()?);
            let mut rti = e.rti(&t);
            if k == Intrinsic::LegacyTypeRef {
                // `T*`: the closed recipe gets the star.
                let pre = "dart_rti._Universe.eval(dart_rti._theUniverse(), \"";
                if let Some(r) = rti
                    .strip_prefix(pre)
                    .and_then(|r| r.strip_suffix("\", true)"))
                {
                    rti = format!("{pre}{r}*\", true)");
                }
            }
            Some((Js::prim(rti), declared_ret()))
        }
        Intrinsic::RawFunctionRef => {
            let js = foreign_arg(e, *pos.first()?);
            Some((js, declared_ret()))
        }
        Intrinsic::StringConcat => {
            let a = foreign_arg(e, *pos.first()?);
            let b = foreign_arg(e, *pos.get(1)?);
            Some((
                Js::new(format!("{} + {}", a.at(P_ADD), b.at(P_ADD + 1)), P_ADD),
                e.ctx.t_string(),
            ))
        }
        Intrinsic::Builtin => {
            let n = enum_member_name(e, *pos.get(1)?)?;
            let js = match n.as_str() {
                "dartClosureConstructor" => "Function",
                "dartObjectConstructor" => "core.Object",
                _ => return None,
            };
            Some((Js::prim(js), generic_call_type(e, args, expected)))
        }
        Intrinsic::RawException => {
            let v = e.rethrow_var.last().cloned()?;
            Some((Js::prim(v), Ty::Dynamic))
        }
        Intrinsic::RtiParameter => Some((Js::prim("_ti"), Ty::Dynamic)),
        Intrinsic::RuntimeLibrary => Some((Js::prim("dart"), Ty::Dynamic)),
        Intrinsic::GetInterceptor => {
            let a = foreign_arg(e, *pos.first()?);
            Some((
                Js::prim(format!("dart.getInterceptorForRti({})", a.code)),
                Ty::Dynamic,
            ))
        }
        Intrinsic::ExtensionSymbol => {
            let x = *pos.first()?;
            let ExprKind::String(lit) = &e.expr(x).kind else {
                return None;
            };
            let n = lit.constant_value()?.to_string_lossy();
            Some((Js::prim(e.dartx(&js_member_name(&n))), Ty::Dynamic))
        }
        Intrinsic::InstanceOf => {
            let c = literal_class(e, *pos.get(1)?)?;
            if !e.ctx.class_params[c.0 as usize].is_empty() {
                return None;
            }
            let a = foreign_arg(e, *pos.first()?);
            Some((
                Js::new(
                    format!("{} instanceof {}", a.at(P_REL), e.class_ref(c)),
                    P_REL,
                ),
                e.ctx.t_bool(),
            ))
        }
        Intrinsic::GetPrototypeOf => {
            let a = foreign_arg(e, *pos.first()?);
            Some((
                Js::prim(format!("Object.getPrototypeOf({})", a.code)),
                Ty::Dynamic,
            ))
        }
        Intrinsic::SetPrototypeOf => {
            let a = foreign_arg(e, *pos.first()?);
            let b = foreign_arg(e, *pos.get(1)?);
            Some((
                Js::prim(format!("Object.setPrototypeOf({}, {})", a.code, b.code)),
                Ty::Dynamic,
            ))
        }
        Intrinsic::GlobalContext => Some((Js::prim("dart.global"), Ty::Dynamic)),
        Intrinsic::UnsafeCast => {
            let ty = generic_call_type(e, args, expected);
            let (js, _) = e.emit_expr(*pos.first()?, None);
            Some((js, ty))
        }
        Intrinsic::ExtractTypeArguments => {
            let t = e.resolve_type(*args.type_args.first()?);
            let Ty::Iface { class, .. } = t else {
                return None;
            };
            let params: Vec<String> = e.ctx.class_params[class.0 as usize]
                .iter()
                .map(|p| p.name.clone())
                .collect();
            let (inst, _) = e.emit_expr(*pos.first()?, None);
            // A known function that takes only these type arguments: the call is
            // direct, without its type and the dynamic calls.
            let callee = *pos.get(1)?;
            let direct = called_function(e, callee)
                .is_some_and(|f| takes_only_types(e.ctx, f, params.len()));
            let f = if direct {
                foreign_arg(e, callee)
            } else {
                e.emit_expr(callee, None).0
            };
            let tmp = e.temp();
            let extracted: Vec<String> = params
                .iter()
                .map(|p| {
                    format!(
                        "dart_rti.evalInInstance({tmp}, {})",
                        js::string_literal(&e.ctx.type_var_key(class, p))
                    )
                })
                .collect();
            let call = if direct {
                format!("{}({})", f.code, extracted.join(", "))
            } else {
                format!("dart.dgcall({}, [{}], [])", f.code, extracted.join(", "))
            };
            Some((
                Js::prim(format!("({tmp} = {}, {call})", inst.code)),
                Ty::Dynamic,
            ))
        }
        Intrinsic::Spread => {
            let a = foreign_arg(e, *pos.first()?);
            Some((Js::prim(format!("...{}", a.at(P_PRIMARY))), Ty::Dynamic))
        }
    }
}

// --------------------------------------------------------------------- native classes

/// Declaration key of a public instance member of a native class: the `dartx`
/// symbol (`compiler.dart:2766-2773`).
pub fn native_key(m: &ModState, name: &str) -> String {
    format!("[{}]", m.dartx(&js_member_name(name)))
}

/// Body of an `external` (or `native`) instance member of a native class
/// (`_emitNativeFunctionBody`, `compiler.dart:2322-2343`): the JS property with
/// the same name (or the `@JSName` one), through [`native_value`].
pub fn native_external_member(
    ctx: &Ctx,
    head: &str,
    fid: FunctionElementId,
    dart_name: &str,
    kind: ast::FunctionKind,
) -> String {
    let jsn = ctx
        .js_names
        .get(&fid.0)
        .cloned()
        .unwrap_or_else(|| dart_name.to_string());
    let access = format!("this{}", js::prop_access(&jsn));
    match kind {
        ast::FunctionKind::Getter => format!(
            "{head}() {{\n  return {};\n}}",
            native_value(ctx, fid, access)
        ),
        ast::FunctionKind::Setter => format!("{head}(v) {{\n  {access} = v;\n}}"),
        _ => format!(
            "{head}(...args) {{\n  return {};\n}}",
            native_value(ctx, fid, format!("{access}.apply(this, args)"))
        ),
    }
}

/// `x`, what the native member `fid` of JavaScript gives, as the program gets it. Of a
/// web library: a result that cannot be `null` is checked, except where the level
/// trusts the types (`-O3` and `-O4`, as in dart2js), and a list gets its class
/// ([`Ctx::adopts_result`]).
pub fn native_value(ctx: &Ctx, fid: FunctionElementId, x: String) -> String {
    if !ctx.is_web_library(ctx.program.function(fid).library) {
        return x;
    }
    let ret = ctx.ty_of(ctx.outline.functions[fid.0 as usize].return_type);
    let checked = ctx.filter.is_none_or(|f| !f.omit_implicit_checks());
    let x = if checked && !ret.is_nullable() && !matches!(ret, Ty::Void | Ty::Dynamic) {
        format!("dart.checkNativeNonNull({x})")
    } else {
        x
    };
    if ctx.adopts_result(&ret) {
        format!("dart.adoptNative({x})")
    } else if ctx.admits_any_object(&ret) {
        format!("dart.adoptHost({x})")
    } else {
        x
    }
}

/// Whether a `JS<dynamic>(...)` of the library of `e` is a value of the page that the
/// program gets: the reads and calls of `dart:js_interop_unsafe` and `dart:js_util`. The
/// unchecked conversion of the second to its `T` finds the class already
/// ([`Ctx::adoption`]), and a checked one does not when `T` is `Object?`.
fn gives_page_value(e: &FnEmitter) -> bool {
    e.ctx.admits_any_object(&Ty::Dynamic)
        && match e.ctx.program.library(e.lib).uri.as_str() {
            "dart:js_interop_unsafe" => true,
            "dart:js_util" => e.checks.downcasts,
            _ => false,
        }
}

/// Lines that close the declaration of an SDK class (`compiler.dart:1108-1117`):
/// `Object` installs identity equality; each native *peer* is registered.
pub fn class_epilogue(ctx: &Ctx, c: ClassId, cref: &str) -> String {
    let Some(s) = ctx.sdk.as_ref() else {
        return String::new();
    };
    let mut out = String::new();
    if Some(c) == ctx.object {
        // Only `dart.equals` reads what it installs.
        if ctx.filter.is_none_or(|f| f.runtime_equals()) {
            out.push_str("dart._installIdentityEquals();\n");
        }
        return out;
    }
    if let Some(tags) = s.peers.get(&c) {
        // Only `identityHashCode` reads the property it copies: without it,
        // the primitives' `hashCode` getters need not exist.
        if !tags.is_empty()
            && s.primitives.contains(&c)
            && ctx.filter.is_none_or(|f| f.identity_hash_code())
        {
            out.push_str(&format!(
                "dart.definePrimitiveHashCode({cref}.prototype);\n"
            ));
        }
        for t in tags {
            out.push_str(&format!(
                "dart.registerExtension({}, {cref});\n",
                js::string_literal(t)
            ));
        }
    }
    out
}

/// Extra body of special classes (`compiler.dart:2163-2183`).
pub fn special_constructor(ctx: &Ctx, c: ClassId) -> Option<&'static str> {
    ctx.sdk.as_ref()?;
    if Some(c) == ctx.object {
        // The guard only fires on a JavaScript `new` of a Dart class, which
        // compiled code never does (it calls `C.new`). In production it does
        // not name the class: reifying the type kept the rti alive in every
        // program, and reading `constructor.name` would make `name` a live
        // selector.
        // `DARTFORGE_JSPROD_OBJECT_GUARD=0` keeps DDC's text.
        if ctx.filter.is_some_and(|f| f.production())
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_OBJECT_GUARD")
                .is_none_or(|v| v != "0")
        {
            return Some(
                "constructor() {\n  throw Error(\"use `new C.new(...)` to create a Dart object\");\n}",
            );
        }
        return Some(
            "constructor() {\n  throw Error(\"use `new \" + dart.typeName(dart.getReifiedType(this)) + \".new(...)` to create a Dart object\");\n}",
        );
    }
    if Some(c) == ctx.js_array {
        return Some("constructor() {\n  return [];\n}");
    }
    None
}

// --------------------------------------------------------------------- the SDK module

/// SDK libraries with source, in program order.
pub fn sdk_libraries(ctx: &Ctx) -> Vec<LibraryId> {
    (0..ctx.program.libraries.len() as u32)
        .map(LibraryId)
        .filter(|l| ctx.libs[l.0 as usize].is_sdk && !ctx.program.library(*l).units.is_empty())
        .collect()
}

/// The *bootstrap* (`compiler.dart:7934-7989`): the `dart` object, one namespace
/// per library, `dartx`, `dart.privateName` and the `dartx` symbols used by any
/// module of the file — **one** `Symbol()` per name.
pub fn bootstrap(ctx: &Ctx, dartx: &BTreeSet<String>, late_fields: bool) -> String {
    let mut out = String::new();
    out.push_str("const _library = Object.create(null);\nconst dart = Object.create(_library);\ndart.library = _library;\n");
    for l in sdk_libraries(ctx) {
        let v = &ctx.libs[l.0 as usize].js_var;
        if v != "dart" {
            out.push_str(&format!("var {v} = Object.create(dart.library);\n"));
        }
    }
    out.push_str("var dartx = Object.create(dart.library);\n");
    out.push_str(
        "const _privateNames = Symbol(\"_privateNames\");\ndart.privateName = function(library, name) {\n  let names = library[_privateNames];\n  if (names == null) names = library[_privateNames] = new Map();\n  let symbol = names.get(name);\n  if (symbol == null) names.set(name, symbol = Symbol(name));\n  return symbol;\n};\n",
    );
    if let Some(t) = ctx.filter.and_then(|f| f.named_source_table()) {
        out.push_str(&format!(
            "dart.namedSourceName = (function () {{\n  const t = JSON.parse({});\n  return k => t[k] !== void 0 ? t[k] : k;\n}})();\n",
            js::string_literal(&t)
        ));
    }
    // What a dynamic access finds on a JavaScript object that no Dart class
    // describes (JS158): the runtime's `_foreignMember` (`sdk_patches`).
    if ctx.production()
        && let Some(t) = ctx.foreign_member_table()
    {
        out.push_str(&format!(
            "dart.foreignMembers = JSON.parse({});\n",
            js::string_literal(&t)
        ));
    }
    if let Some(t) = ctx.filter.and_then(|f| f.named_table()) {
        out.push_str(&format!(
            "dart.nomeadoJS = (function () {{\n  const t = JSON.parse({});\n  return n => t[n] !== void 0 ? t[n] : n;\n}})();\n",
            js::string_literal(&t)
        ));
    }
    if late_fields {
        // `late` without an initializer (`module.rs`, `late_fields`): the same
        // `get`/`set` pair the class would write, defined once per field.
        // A present storage property can contain null; absence is the only
        // uninitialized state, including for a late final field. The getter
        // reads the storage first: any value but `undefined` is present (the
        // symbol is this field's own, so `in` sees only the instance), which
        // spares the `hasOwnProperty` call of every read.
        out.push_str("dart.lateFields = function(p, fin, others) {
  for (const [o, f] of [[fin, true], [others, false]]) {
    for (const k of typeof o == 'string' ? (o ? o.split(' ') : []) : Reflect.ownKeys(o)) {
      const n = typeof o == 'string' ? '' : o[k] || '', s = Symbol(n);
      Object.defineProperty(p, k, {
        get() { const v = this[s]; return v !== void 0 || s in this ? v : dart.throw(new _internal.LateError.fieldNI(n)); },
        set: f ? function(v) { if (Object.prototype.hasOwnProperty.call(this, s)) dart.throw(new _internal.LateError.fieldAI(n)); this[s] = v; } : function(v) { this[s] = v; },
        configurable: true
      });
    }
  }
};
");
    }
    // One loop instead of a `dartx.n = Symbol("dartx.n");` line per name
    // (65 in the smallest program). The names stay *strings* of the runtime,
    // which the property renaming keeps (`minify::IdentifierStrings`).
    let names: Vec<String> = dartx.iter().map(|n| js::string_literal(n)).collect();
    if !names.is_empty() {
        out.push_str(&format!(
            "for (const n of [{}]) dartx[n] = Symbol(\"dartx.\" + n);\n",
            names.join(", ")
        ));
    }
    out
}

/// A runtime top-level field emitted in place (`compiler.dart:2635-2681`): a null
/// initializer, a literal, `JS()` or the construction of a runtime class.
fn eager_field(e: &FnEmitter, init: Option<ExprId>) -> bool {
    let Some(x) = init else { return true };
    match &e.expr(x).kind {
        ExprKind::Null
        | ExprKind::Bool(_)
        | ExprKind::Int(_)
        | ExprKind::Double(_)
        | ExprKind::String(_) => true,
        ExprKind::Call { target, .. } => called_function(e, *target)
            .is_some_and(|f| intrinsic_of(e.ctx, f) == Some(Intrinsic::Js)),
        _ => false,
    }
}

/// The SDK module: everything the filter leaves live of the `dart:` libraries, in
/// the order loading requires (`docs/JS-PRODUCAO-SDK-PROPRIO.md` §5.6): the
/// runtime's functions and eager fields → classes (superclass first) → the rest
/// of each library → rti rules. Returns the text and the `dartx` names it uses
/// (for the *bootstrap*).
///
/// The fragments of `cache` ([`crate::module::FragmentCache::of_one_emission`])
/// are not emitted again.
pub(crate) fn emit_sdk_module(
    ctx: &Ctx,
    cache: Option<&std::cell::RefCell<crate::module::FragmentCache>>,
) -> (String, BTreeSet<String>) {
    let libs = sdk_libraries(ctx);
    let Some(&first) = libs.first() else {
        return (String::new(), BTreeSet::new());
    };
    let mut m = ModState::new(first);
    m.group = libs.clone();
    let runtime = ctx.sdk.as_ref().and_then(|s| s.runtime);
    let mut body = crate::js::Writer::default();
    let fragment = |key: FragmentKey, body: &mut crate::js::Writer| {
        crate::module::push_fragment(ctx, &m, key, cache, body);
    };

    // 1. The runtime: the type universe, the functions and the fields.
    if runtime.is_some() {
        fragment(FragmentKey::Runtime, &mut body);
    }

    // 2. Top-level functions and variables of all libraries (definitions only:
    // the variables are lazy): the definition of a class runs code
    // (`addRtiResources`, `registerExtension`) that may read them.
    for &l in &libs {
        if Some(l) != runtime {
            fragment(FragmentKey::Rest(l.0), &mut body);
        }
    }

    // 3. Classes of all libraries, superclass first.
    let classes = sdk_classes(ctx, &libs);
    // `core.Object` first: all the others extend it, including the runtime's.
    let ordered = crate::module::order_classes(ctx, &classes);
    let trace = dartforge_elements::env_switch!("DARTFORGE_SDK_TRACE").is_some();
    for c in ordered {
        if trace {
            eprintln!(
                "[sdk] class {}::{}",
                ctx.program.library(ctx.program.class(c).library).uri,
                ctx.class_name(c)
            );
        }
        m.note_class(c);
        fragment(FragmentKey::Class(c.0), &mut body);
    }

    // 5. rti rules of the SDK classes.
    let rules = crate::module::emit_rules_with(ctx, &m, true);
    body.push_raw(&rules);

    // Module prelude: `dartx` aliases, private names, the rti and async symbols
    // the emitter references unqualified, constant caches.
    let mut out = String::new();
    let dartx_names: BTreeSet<String> = m.dartx_used.borrow().values().cloned().collect();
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
    crate::module::emit_const_caches(ctx, &m, &libs, &mut out);
    crate::typed_read_guards::emit(&m, &mut out);
    out.push_str(&body.out);
    let object_recipe = ctx.recipe_of("dart:core", "Object", "core|Object");
    // DDC warms the universe with `Object*`, `Object?` and `Never*` at load.
    // `Object?` must come first (evaluating a nullable type tests it); the
    // legacy two are left out when the production world proved no legacy
    // type exists (`Liveness::legacy_types`). The runtime of 3.14 has no legacy
    // types and refuses the `*` of a recipe.
    let legacy_types = !ctx
        .program
        .platform_since(dartforge_frontend::LanguageVersion::DART_3_14)
        && ctx.filter.is_none_or(|f| f.legacy_types());
    if ctx.filter.is_some_and(|f| !f.rti_live()) {
        // No recipe is ever evaluated: nothing to warm up.
    } else if legacy_types {
        out.push_str(&format!("dart_rti.findType(\"{object_recipe}*\");\ndart_rti.findType(\"{object_recipe}?\");\ndart_rti.findType(\"0&*\");\n"));
    } else {
        out.push_str(&format!("dart_rti.findType(\"{object_recipe}?\");\n"));
    }
    (out, dartx_names)
}

/// The classes of the SDK module, in declaration order.
fn sdk_classes(ctx: &Ctx, libs: &[LibraryId]) -> Vec<ClassId> {
    let libs: HashSet<LibraryId> = libs.iter().copied().collect();
    (ctx.program.classes.iter().enumerate())
        .map(|(i, c)| (ClassId(i as u32), c))
        .filter(|(id, c)| {
            libs.contains(&c.library)
                && c.decl.is_some()
                && ctx.class_level(*id) != crate::filter::Level::Dead
        })
        .map(|(id, _)| id)
        .collect()
}

/// The SDK module's group and its fragments ([`emit_sdk_module`]).
pub(crate) fn sdk_fragments(ctx: &Ctx) -> (Vec<LibraryId>, Vec<FragmentKey>) {
    let libs = sdk_libraries(ctx);
    let runtime = ctx.sdk.as_ref().and_then(|s| s.runtime);
    let keys = (runtime.iter().map(|_| FragmentKey::Runtime))
        .chain((libs.iter().filter(|l| Some(**l) != runtime)).map(|l| FragmentKey::Rest(l.0)))
        .chain(
            sdk_classes(ctx, &libs)
                .into_iter()
                .map(|c| FragmentKey::Class(c.0)),
        )
        .collect();
    (libs, keys)
}

/// The top-level functions and variables of `dart:_runtime`, whose library
/// object is `dart` ([`FragmentKey::Runtime`]).
pub(crate) fn emit_runtime(ctx: &Ctx, m: &ModState, body: &mut crate::js::Writer) {
    let runtime = ctx.sdk.as_ref().and_then(|s| s.runtime);
    // 1. The runtime: the type universe, the functions and the eager fields.
    let mut runtime_lazy_vars: Vec<VariableId> = Vec::new();
    if let Some(rt) = runtime {
        body.line("dart.typeUniverse = {eC: new Map(), tR: {}, eT: {}, tPV: {}, sEA: []};");
        let mut accessors: Vec<(String, String)> = Vec::new();
        for (i, f) in ctx.program.functions.iter().enumerate() {
            let fid = FunctionElementId(i as u32);
            if f.library != rt
                || f.class.is_some()
                || f.extension.is_some()
                || f.kind == FunctionKind::ImplicitAccessor
            {
                continue;
            }
            if ctx.fn_state(fid) == crate::filter::State::Dead || external_without_body(ctx, fid) {
                continue;
            }
            crate::module::emit_top_function(ctx, m, fid, body, &mut accessors);
        }
        if !accessors.is_empty() {
            body.line("dart.copyProperties(dart, {");
            let texts: Vec<String> = accessors
                .iter()
                .map(|(_, t)| crate::module::indent(t))
                .collect();
            body.push_raw(&texts.join(",\n"));
            body.push_raw("\n});\n");
        }
        for (i, v) in ctx.program.variables.iter().enumerate() {
            let vid = VariableId(i as u32);
            if v.library != rt
                || v.class.is_some()
                || v.extension.is_some()
                || ctx.var_state(vid) == crate::filter::State::Dead
            {
                continue;
            }
            let VariableRef::TopLevel { unit, decl, index } = v.node else {
                continue;
            };
            let d = ctx.program.unit(unit).ast.decl(decl);
            let ast::DeclKind::Variables(list) = &d.kind else {
                continue;
            };
            let var = &list.variables[index];
            let mut e = FnEmitter::new(ctx, m, unit, None, true);
            if v.late || !eager_field(&e, var.initializer) {
                runtime_lazy_vars.push(vid);
                continue;
            }
            let name = export_name_var(ctx, vid)
                .map(str::to_string)
                .unwrap_or_else(|| ctx.name(v.name).to_string());
            let ty = ctx.var_ty(vid);
            let value = match var.initializer {
                Some(x) => {
                    let (js, _) = e.emit_expr(x, Some(&ty));
                    let pre = crate::module::finish_body(&mut e);
                    body.push_raw(&pre);
                    js.code
                }
                None => "null".to_string(),
            };
            body.line(&format!("dart{} = {value};", js::prop_access(&name)));
        }
    }

    // 1b. The runtime's lazy fields.
    if let Some(rt) = runtime {
        if !runtime_lazy_vars.is_empty() {
            crate::module::emit_top_variables(ctx, m, rt, &runtime_lazy_vars, body);
        }
    }
}

/// `external` with neither a body nor a *patch*: never emitted (`compiler.dart:3096-3099`).
pub fn external_without_body(ctx: &Ctx, fid: FunctionElementId) -> bool {
    let f = ctx.program.function(fid);
    if !f.external {
        return false;
    }
    match f.node {
        FunctionRef::Function { unit, function } => matches!(
            ctx.program.unit(unit).ast.function(function).body,
            ast::FunctionBody::Empty
        ),
        _ => true,
    }
}

/// Certify only the positive-result comparison in the SDK's Euclidean modulo.
///
/// The canonical Number peer, operator identity and complete body shape must
/// match. The emitted typeof guard retains symbol dispatch for foreign BigInt
/// borrowing; the divisor comparison is deliberately left unchanged.
pub(crate) fn modulo_number_comparison(
    e: &mut FnEmitter,
    fid: FunctionElementId,
) -> Option<ExprId> {
    use ast::{BinaryOp, FunctionBody, StmtKind};
    if !e.ctx.production()
        || dartforge_elements::env_switch!("DARTFORGE_JSPROD_NUMBER_MODULO")
            .is_some_and(|v| v == "0")
    {
        return None;
    }
    let ctx = e.ctx;
    let sdk = ctx.sdk.as_ref()?;
    let c = ctx.jsnumber?;
    let class = ctx.program.class(c);
    let f = ctx.program.function(fid);
    if f.class != Some(c)
        || f.static_
        || e.ctx.name(f.name) != "%"
        || f.kind != FunctionKind::Operator
        || !class.modifiers.final_
        || e.ctx.program.library(class.library).uri != "dart:_interceptors"
        || !sdk.primitives.contains(&c)
        || !sdk
            .peers
            .get(&c)
            .is_some_and(|p| p.len() == 1 && p[0] == "Number")
    {
        return None;
    }
    let FunctionRef::Function { unit, function } = f.node else {
        return None;
    };
    if unit != e.unit {
        return None;
    }
    let af = e.ast().function(function);
    let [param] = af.parameters.as_deref()? else {
        return None;
    };
    let other = param.name?;
    if param.kind != ast::ParameterKind::Required
        || !e.ctx.is_num_like(&e.param_local(other)?.ty)
        || !sdk
            .null_checked_params
            .contains(&(unit.0, other.span.start as u32))
        || af.modifier != ast::AsyncModifier::None
    {
        return None;
    }
    let FunctionBody::Block(body) = af.body else {
        return None;
    };
    let StmtKind::Block(stmts) = &e.ast().stmt(body).kind else {
        return None;
    };
    let [declaration, zero, positive, negative] = stmts.as_ref() else {
        return None;
    };
    let StmtKind::Variables(list) = &e.ast().stmt(*declaration).kind else {
        return None;
    };
    let [result] = list.variables.as_ref() else {
        return None;
    };
    if list.late || list.external {
        return None;
    }
    let result_ty = e.resolve_type(list.ty?);
    if result_ty.class() != Some(c) || result_ty.is_nullable() || e.ret_ty.class() != Some(c) {
        return None;
    }
    let init = modulo_js_arguments(e, result.initializer?, "# % #")?;
    if init.len() != 2
        || !matches!(e.expr(init[0]).kind, ExprKind::This)
        || !modulo_identifier(e, init[1], other.sym)
    {
        return None;
    }
    let StmtKind::If {
        condition: z,
        then: zret,
        else_: None,
        case_pattern: None,
        guard: None,
    } = e.ast().stmt(*zero).kind
    else {
        return None;
    };
    if !modulo_binary_zero(e, z, BinaryOp::Eq, result.name.sym)
        || !modulo_js_arguments(e, modulo_return(e, zret)?, "0")?.is_empty()
    {
        return None;
    }
    let StmtKind::If {
        condition,
        then,
        else_: None,
        case_pattern: None,
        guard: None,
    } = e.ast().stmt(*positive).kind
    else {
        return None;
    };
    if !modulo_binary_zero(e, condition, BinaryOp::Gt, result.name.sym)
        || !modulo_identifier(e, modulo_return(e, then)?, result.name.sym)
    {
        return None;
    }
    let StmtKind::If {
        condition: n,
        then: sub,
        else_: Some(add),
        case_pattern: None,
        guard: None,
    } = e.ast().stmt(*negative).kind
    else {
        return None;
    };
    let ExprKind::Binary {
        op: BinaryOp::Lt,
        left,
        right,
    } = e.expr(n).kind
    else {
        return None;
    };
    if !modulo_zero(e, right) {
        return None;
    }
    let args = modulo_js_arguments(e, left, "#")?;
    if args.len() != 1 || !modulo_identifier(e, args[0], other.sym) {
        return None;
    }
    for (st, template) in [(sub, "# - #"), (add, "# + #")] {
        let args = modulo_js_arguments(e, modulo_return(e, st)?, template)?;
        if args.len() != 2
            || !modulo_identifier(e, args[0], result.name.sym)
            || !modulo_identifier(e, args[1], other.sym)
        {
            return None;
        }
    }
    // Also certify the dispatched comparison being replaced. SDK changes or a
    // patched/custom comparator must not silently lose behavior.
    let gt = *class.instance_members.get(&e.ctx.sym(">")?)?;
    let gf = e.ctx.program.function(gt);
    let FunctionRef::Function {
        unit: gu,
        function: gn,
    } = gf.node
    else {
        return None;
    };
    if gu != unit
        || gf.class != Some(c)
        || gf.patched_by.is_some()
        || gf.static_
        || gf.kind != FunctionKind::Operator
    {
        return None;
    }
    let Ty::Fn {
        pos,
        opt,
        named,
        ret,
        ..
    } = ctx.fn_ty(gt)
    else {
        return None;
    };
    if pos.len() != 1
        || !ctx.is_num_like(&pos[0])
        || !opt.is_empty()
        || !named.is_empty()
        || !ctx.is_bool(&ret)
    {
        return None;
    }
    let ga = e.ast().function(gn);
    let [gp] = ga.parameters.as_deref()? else {
        return None;
    };
    let gname = gp.name?;
    if !sdk
        .null_checked_params
        .contains(&(gu.0, gname.span.start as u32))
    {
        return None;
    }
    let FunctionBody::Block(gbody) = ga.body else {
        return None;
    };
    let args = modulo_js_arguments(e, modulo_return(e, gbody)?, "# > #")?;
    if args.len() != 2
        || !matches!(e.expr(args[0]).kind, ExprKind::This)
        || !modulo_identifier(e, args[1], gname.sym)
    {
        return None;
    }
    Some(condition)
}

fn modulo_identifier(e: &FnEmitter, x: ExprId, name: dartforge_intern::SymbolId) -> bool {
    matches!(e.expr(x).kind, ExprKind::Identifier(n) if n.sym == name)
}

fn modulo_zero(e: &FnEmitter, x: ExprId) -> bool {
    matches!(e.expr(x).kind, ExprKind::Int(s) if e.text(s) == "0")
}

fn modulo_binary_zero(
    e: &FnEmitter,
    x: ExprId,
    op: ast::BinaryOp,
    name: dartforge_intern::SymbolId,
) -> bool {
    matches!(e.expr(x).kind, ExprKind::Binary { op: o, left, right } if o == op && modulo_identifier(e, left, name) && modulo_zero(e, right))
}

fn modulo_return(e: &FnEmitter, s: ast::StmtId) -> Option<ExprId> {
    match &e.ast().stmt(s).kind {
        ast::StmtKind::Return(Some(x)) => Some(*x),
        ast::StmtKind::Block(stmts) if stmts.len() == 1 => modulo_return(e, stmts[0]),
        _ => None,
    }
}

fn modulo_js_arguments(e: &FnEmitter, x: ExprId, template: &str) -> Option<Vec<ExprId>> {
    let ExprKind::Call { target, arguments } = &e.expr(x).kind else {
        return None;
    };
    if intrinsic_of(e.ctx, called_function(e, *target)?) != Some(Intrinsic::Js)
        || arguments.args.iter().any(|a| a.name.is_some())
    {
        return None;
    }
    let [tag, text, rest @ ..] = arguments.args.as_ref() else {
        return None;
    };
    let ExprKind::String(t) = &e.expr(tag.value).kind else {
        return None;
    };
    let ExprKind::String(s) = &e.expr(text.value).kind else {
        return None;
    };
    if t.constant_value()?.to_string_lossy() != "!"
        || s.constant_value()?.to_string_lossy() != template
    {
        return None;
    }
    Some(rest.iter().map(|a| a.value).collect())
}

/// Certify the actual SDK helper in its own lexical/type environment.
pub(crate) fn certified_number_modulo(ctx: &Ctx) -> bool {
    let Some(sdk) = &ctx.sdk else { return false };
    *sdk.number_modulo_certified.get_or_init(|| {
        let Some(class) = ctx.jsnumber else {
            return false;
        };
        let Some(name) = ctx.sym("%") else {
            return false;
        };
        let Some(fid) = ctx
            .program
            .class(class)
            .instance_members
            .get(&name)
            .copied()
        else {
            return false;
        };
        let f = ctx.program.function(fid);
        let FunctionRef::Function { unit, function } = f.node else {
            return false;
        };
        let state = ModState::new(f.library);
        let mut e = FnEmitter::new(ctx, &state, unit, Some(class), false);
        let af = ctx.program.unit(unit).ast.function(function);
        e.ret_ty = ctx.ty_of(ctx.outline.functions[fid.0 as usize].return_type);
        let signature = ctx.fn_ty(fid);
        e.declare_params(af.parameters.as_deref().unwrap_or(&[]), Some(&signature));
        modulo_number_comparison(&mut e, fid).is_some()
    })
}
