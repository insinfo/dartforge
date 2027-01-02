//! The SDK compiled from source, per library (P5, docs/NATIVO-PLANO.md §7).
//!
//! The native `dart:core` comes from the source of SDK 3.6.2 — the `vm` section of
//! `libraries.json` with its patches — and from a thin overlay of ours,
//! `native_sdk/` at the root of the repository, which replaces only the files that depend
//! on the VM's internal machinery (`_SuspendState`, `Timer`/microtasks tied to
//! `dart:isolate`, the `Finalizer` of the weak GC). The replacement is done at
//! load time (`SdkLayout::load_with_overlay`, `crates/elements`).
//!
//! This module gathers what belongs to the SDK as a compilation unit: where the
//! overlay is, which libraries come from source, and the 5a measurement — the
//! inference diagnostics in the bodies of those libraries, which must be
//! zero before the lowering compiles them.

use crate::generator::{Format, Generation, Generator};
use dartforge_elements::environment::{CompilationEnvironment, EnvironmentTarget};
use dartforge_elements::sdk::SdkLayout;
use dartforge_elements::user_cache::{Entry, Kept, is_key};
use std::path::{Path, PathBuf};

mod context_calls;
mod function_attributes;
mod shared_registration;

/// The overlay target in `native_sdk/libraries.json`.
pub const OVERLAY_TARGET: &str = "dartforge_native";
/// The overlay section of the WebAssembly target.
pub const WASM_OVERLAY_TARGET: &str = "dartforge_wasm";

/// The libraries that the native backend compiles from the SDK source (decision 1 of
/// NATIVO-PLANO §7.1), in approximate dependency order. `typed_data`
/// comes later (P9).
pub const SOURCE_LIBRARIES: &[&str] = &[
    "_internal",
    "core",
    "_compact_hash",
    "collection",
    "math",
    "convert",
    "async",
    "typed_data",
    "isolate",
    "developer",
    "nativewrappers",
    "ffi",
    "_http",
    "io",
    "mirrors",
];

/// [`SOURCE_LIBRARIES`] of the WebAssembly target: without `dart:mirrors`, which
/// dart2wasm does not have either, and with dart2wasm's JavaScript interop (the
/// `dartforge_wasm` overlay section).
pub const WASM_SOURCE_LIBRARIES: &[&str] = &[
    "_internal",
    "core",
    "_compact_hash",
    "collection",
    "math",
    "convert",
    "async",
    "typed_data",
    "isolate",
    "developer",
    "nativewrappers",
    "ffi",
    "_http",
    "io",
    "_js_helper",
    "_js_types",
    "_js_annotations",
    "js_util",
    "js_interop_unsafe",
    "js_interop",
];

/// The source libraries that the SDKs after 3.6.2 add to [`SOURCE_LIBRARIES`]:
/// `dart:_vm` (3.14), whose `ThreadLocal` the patches of `dart:core`,
/// `dart:math` and `dart:_internal` use.
const NEWER_SOURCE_LIBRARIES: &[&str] = &["_vm"];

/// The SDK libraries compiled from source for the selected destination, of the
/// SDK that has the libraries of [`NEWER_SOURCE_LIBRARIES`] that `has` tells.
fn source_libraries_with(has: impl Fn(&str) -> bool) -> Vec<&'static str> {
    if crate::target::is_wasm() {
        return WASM_SOURCE_LIBRARIES.to_vec();
    }
    let newer = NEWER_SOURCE_LIBRARIES.iter().filter(|b| has(b));
    SOURCE_LIBRARIES.iter().chain(newer).copied().collect()
}

/// Whether `name` is a library that some supported SDK compiles from source.
pub fn is_source_library(name: &str) -> bool {
    source_libraries_with(|_| true).contains(&name)
}

/// The source libraries of the SDK at `lib_dir`.
pub fn source_libraries(lib_dir: &Path) -> Vec<&'static str> {
    source_libraries_with(|b| lib_dir.join(b).is_dir())
}

/// The source libraries of the SDK that `program` loads. `dart:core` imports
/// the newer ones, so every program has them.
pub fn source_libraries_of(program: &dartforge_elements::Program) -> Vec<&'static str> {
    source_libraries_with(|b| {
        let uri = format!("dart:{b}");
        program.libraries.iter().any(|l| l.uri == uri)
    })
}

/// The layout for loading the SDK's own libraries (the synthetic entry that
/// imports all of them): the target's restrictions on what user code may import
/// (`user_import_errors`, dart2wasm's `dart:ffi`; the platform's private
/// libraries) do not apply to the SDK.
pub fn sdk_sources_layout(mut sdk: SdkLayout) -> SdkLayout {
    sdk.user_import_errors.clear();
    sdk.refuses_private_imports = false;
    sdk.without_packages = true;
    sdk
}

/// `dart.library.<name>` of a layout: each library present in it, with its
/// `supported` flag (`libraries.json`), as the CFE defines the variables.
pub fn library_support(sdk: &SdkLayout) -> std::collections::HashMap<String, bool> {
    sdk.libraries
        .iter()
        .map(|(name, library)| (name.clone(), library.supported))
        .collect()
}

/// The overlay section of the selected destination (`native_sdk/libraries.json`).
pub fn overlay_target() -> &'static str {
    if crate::target::is_wasm() {
        WASM_OVERLAY_TARGET
    } else {
        OVERLAY_TARGET
    }
}

/// Overlay directory: `DARTFORGE_NATIVE_SDK`, otherwise the `native_sdk/`
/// of the repository that compiled this binary.
pub fn overlay_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("DARTFORGE_NATIVE_SDK") {
        return PathBuf::from(d);
    }
    if let Some(d) = dartforge_elements::distribution::native_overlay() {
        return d;
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../native_sdk")
}

/// The native SDK: the `vm` section of `lib_dir` with the overlay.
pub fn load_native_sdk(lib_dir: &Path) -> Result<SdkLayout, String> {
    // By the version first: the overlay replaces files another SDK may not have.
    let unpatched = SdkLayout {
        root: lib_dir.to_path_buf(),
        version: dartforge_elements::sdk::SdkVersion::of_lib(lib_dir),
        ..SdkLayout::default()
    };
    if crate::target::is_wasm() {
        unpatched.require_supported("WebAssembly", WASM_SUPPORTED_SDKS)?;
    } else {
        unpatched.require_supported("native", SUPPORTED_SDKS)?;
    }
    load_overlaid_sdk(lib_dir)
}

/// [`load_native_sdk`] of an SDK whose version was checked.
pub(crate) fn load_overlaid_sdk(lib_dir: &Path) -> Result<SdkLayout, String> {
    SdkLayout::load_with_overlay(lib_dir, &overlay_dir(), overlay_target())
}

/// The SDKs whose libraries the native target compiles.
const SUPPORTED_SDKS: &[dartforge_frontend::LanguageVersion] =
    &[dartforge_frontend::LanguageVersion::FLOOR];
/// The WebAssembly target's own overlay is only for these.
const WASM_SUPPORTED_SDKS: &[dartforge_frontend::LanguageVersion] =
    &[dartforge_frontend::LanguageVersion::FLOOR];

/// The version of the SDK at `lib_dir` is one of the WebAssembly target's.
#[cfg(test)]
pub(crate) fn wasm_supports(lib_dir: &Path) -> bool {
    dartforge_elements::sdk::SdkVersion::of_lib(lib_dir)
        .is_none_or(|v| WASM_SUPPORTED_SDKS.contains(&v.language))
}

fn resolve_environment(
    lib_dir: &Path,
    profile: SdkProfile,
    flags: crate::DartFlags,
    environment: Option<&CompilationEnvironment>,
) -> Result<Option<CompilationEnvironment>, String> {
    if crate::target::is_wasm() {
        if environment.is_some() {
            return Err("native environment context cannot be used by a WebAssembly SDK".into());
        }
        return Ok(None);
    }
    if let Some(environment) = environment {
        if environment.target() == EnvironmentTarget::JavaScript {
            return Err("JavaScript environment context cannot be used by a native SDK".into());
        }
        return Ok(Some(environment.clone()));
    }
    let target = if profile == SdkProfile::Development {
        EnvironmentTarget::NativeJit
    } else {
        EnvironmentTarget::NativeAot
    };
    CompilationEnvironment::new(target, &load_native_sdk(lib_dir)?, flags.product, &[]).map(Some)
}

/// Inference diagnostics in the bodies of an SDK library.
#[derive(Debug, Clone)]
pub struct LibraryInference {
    pub library: String,
    /// Functions (and methods, constructors, accessors) declared in it.
    pub functions: usize,
    /// The messages, in order.
    pub diagnostics: Vec<String>,
}

/// The 5a measurement: loads a program that imports all the
/// [`SOURCE_LIBRARIES`] with the overlay, resolves the outline and infers
/// the bodies of each library **separately** (the diagnostics do not
/// carry the file; one inference per library attributes them).
///
/// Depends on the body inference (`crates/types`) inferring the requested SDK
/// libraries (requested in docs/NATIVO-PEDIDOS.md); without that, only the
/// initializers without a written type are visited and the diagnostics stay
/// near zero without saying anything.
pub fn measure_sdk_inference(lib_dir: &Path) -> Result<Vec<LibraryInference>, String> {
    use dartforge_intern::Interner;
    use dartforge_types::table::{CoreTypes, TypeTable};

    let sdk = sdk_sources_layout(load_native_sdk(lib_dir)?);
    let tmp = std::env::temp_dir().join(format!("dartforge-medir-sdk-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let entry = tmp.join("main.dart");
    let mut source = String::new();
    for b in source_libraries(lib_dir) {
        source.push_str(&format!("import 'dart:{b}';\n"));
    }
    source.push_str("void main() {}\n");
    std::fs::write(&entry, source).map_err(|e| format!("{}: {e}", entry.display()))?;

    let mut interner = Interner::new();
    let (program, load_diags) =
        dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut interner);
    let _ = std::fs::remove_dir_all(&tmp);
    if let Some(d) = load_diags.first() {
        return Err(format!(
            "loading the SDK with the overlay: {} ({} diagnostics)",
            d.message,
            load_diags.len()
        ));
    }
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, _) = dartforge_types::resolve_outline(&program, &interner, &mut table, &core);

    let mut exit = Vec::new();
    for name in source_libraries(lib_dir) {
        let uri = format!("dart:{name}");
        let Some(idx) = program.libraries.iter().position(|l| l.uri == uri) else {
            return Err(format!("{uri} did not load"));
        };
        let lib = dartforge_elements::model::LibraryId(idx as u32);
        let functions = program
            .functions
            .iter()
            .filter(|f| f.library == lib)
            .count();
        let (_bodies, diags) = dartforge_types::infer_library_bodies(
            &program,
            &interner,
            &mut table,
            &core,
            &mut outline,
            &[lib],
        );
        exit.push(LibraryInference {
            library: uri,
            functions,
            diagnostics: diags.into_iter().map(|d| d.message).collect(),
        });
    }
    Ok(exit)
}

/// The function that registers in the runtime the classes of a source SDK
/// library (names, subtypes, method tables); the program entry
/// calls it.
pub fn registration_symbol(uri: &str) -> String {
    format!("df.register.{}", crate::context::escape_str(uri))
}

/// The function of the SDK library whose record is `record` that registers
/// the names, identity keys and instantiation entries of its tear-offs
/// (`llvm/selectors.rs`, `emit_registration`): the program's startup calls it
/// after the records, so the record itself stays nominal metadata.
pub fn tearoff_registration_symbol(record: &str) -> String {
    format!("{record}.tearoffs")
}

/// The registration functions of the [`source_libraries_of`] `program`, in
/// order: on WebAssembly, only those of the libraries the program loads (its
/// imports, transitively). A library outside them has no
/// class any code of the program can name, create or receive, and its startup
/// registration only kept its class names, tables and helpers alive (`dart:io`,
/// `dart:_http`, the JavaScript types of a hello world). A native executable
/// keeps them all: its runtime starts `dart:io` by itself.
pub fn sdk_records_of(program: &dartforge_elements::Program) -> Vec<String> {
    let wasm = crate::target::is_wasm();
    source_libraries_of(program)
        .iter()
        .map(|b| format!("dart:{b}"))
        .filter(|uri| !wasm || program.libraries.iter().any(|l| &l.uri == uri))
        .map(|uri| registration_symbol(&uri))
        .collect()
}

/// The class ids (of the source SDK) of the values that the runtime represents,
/// in the order of `runtime/src/selectors.rs` (`CID_*`).
pub fn runtime_cids(ctx: &crate::context::Context) -> Vec<i64> {
    const CLASSES: &[(&str, &str)] = &[
        ("core", "Null"),
        ("core", "_Smi"),
        ("core", "_Mint"),
        ("core", "_Double"),
        ("core", "bool"),
        ("core", "_OneByteString"),
        ("core", "_TwoByteString"),
        ("core", "_GrowableList"),
        ("core", "_List"),
        ("core", "_ImmutableList"),
        ("core", "_Closure"),
        ("core", "_Record"),
        ("typed_data", "_Uint8List"),
        ("typed_data", "_Uint8ArrayView"),
        ("typed_data", "_Int64List"),
        ("typed_data", "_Float32x4"),
        ("typed_data", "_Int32x4"),
        ("typed_data", "_Float64x2"),
        ("typed_data", "_Int8List"),
        ("typed_data", "_Uint8ClampedList"),
        ("typed_data", "_Int16List"),
        ("typed_data", "_Uint16List"),
        ("typed_data", "_Int32List"),
        ("typed_data", "_Uint32List"),
        ("typed_data", "_Uint64List"),
        ("typed_data", "_Float32List"),
        ("typed_data", "_Float64List"),
        ("typed_data", "_Int32x4List"),
        ("typed_data", "_Float32x4List"),
        ("typed_data", "_Float64x2List"),
        ("isolate", "_SendPort"),
        ("isolate", "_Capability"),
    ];
    CLASSES
        .iter()
        .map(|(l, c)| {
            ctx.sdk_class(l, c)
                .and_then(|k| ctx.class_id_of(k))
                .map_or(-1, i64::from)
        })
        .collect()
}

/// A minimal program that imports the source libraries, loaded with the
/// overlay.
fn load_source_libraries(
    lib_dir: &Path,
    environment: Option<&CompilationEnvironment>,
) -> Result<(dartforge_elements::Program, dartforge_intern::Interner), String> {
    let mut sdk = sdk_sources_layout(load_native_sdk(lib_dir)?);
    if let Some(environment) = environment {
        environment.install(&mut sdk);
    }
    let tmp = std::env::temp_dir().join(format!(
        "dartforge-sdk-fonte-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let entry = tmp.join("main.dart");
    let mut source = String::new();
    for b in source_libraries(lib_dir) {
        source.push_str(&format!("import 'dart:{b}';\n"));
    }
    source.push_str("void main() {}\n");
    std::fs::write(&entry, source).map_err(|e| format!("{}: {e}", entry.display()))?;
    let mut interner = dartforge_intern::Interner::new();
    let (program, load_diags) =
        dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut interner);
    let _ = std::fs::remove_dir_all(&tmp);
    if let Some(d) = load_diags.first() {
        return Err(format!("loading the SDK with the overlay: {}", d.message));
    }
    Ok((program, interner))
}

/// The id tables in the user's directory, of some 100 KB each, read whole.
const IDS_IN_USER_CACHE: Kept = Kept {
    most: 16,
    rest: std::time::Duration::ZERO,
    name: |name| match name.split_once('.')? {
        (key, "tsv") => is_key(key, 32).then_some(Entry::Whole),
        (key, unfinished) => {
            (is_key(key, 32) && unfinished.ends_with(".tmp")).then_some(Entry::Unfinished)
        }
    },
};

/// The id table of the source SDK classes (`context::IdTable`),
/// computed once per content of the SDK, of the overlay and of the compiler,
/// and kept in `<cache native>/sdk_ids/<key>.tsv`. The program uses it to
/// number the SDK classes as the SDK module numbers them, without loading
/// the SDK libraries it does not import.
///
/// # Errors
/// Failure to load the SDK with the overlay, or to write the cache.
pub fn sdk_class_ids(
    lib_dir: &Path,
    environment: Option<&CompilationEnvironment>,
) -> Result<std::sync::Arc<crate::context::IdTable>, String> {
    use crate::context::IdTable;
    use std::sync::{Arc, Mutex, OnceLock};
    type IdCache = std::collections::HashMap<(PathBuf, String), Arc<IdTable>>;
    static MEMO: OnceLock<Mutex<IdCache>> = OnceLock::new();
    let memo = MEMO.get_or_init(Default::default);
    let environment = resolve_environment(
        lib_dir,
        SdkProfile::Development,
        crate::DartFlags::DEVELOPMENT,
        environment,
    )?;
    let identity = environment.as_ref().map(CompilationEnvironment::identity);
    let key = sdk_key(
        lib_dir,
        "class-ids",
        &identity.as_deref().into_iter().collect::<Vec<_>>(),
        environment.as_ref(),
    )?;
    let memo_key = (lib_dir.to_path_buf(), key.clone());
    if let Some(t) = memo
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&memo_key)
    {
        return Ok(t.clone());
    }
    let dir = crate::cache::native_cache_dir().join("sdk_ids");
    let file = dir.join(format!("{key}.tsv"));
    let table = match std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| IdTable::from_string(&t))
    {
        Some(t) => {
            dartforge_elements::user_cache::used(&file);
            t
        }
        None => {
            let lib_dir_c = lib_dir.to_path_buf();
            let t = std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn(move || -> Result<IdTable, String> {
                    let (program, interner) =
                        load_source_libraries(&lib_dir_c, environment.as_ref())?;
                    let sources = source_libraries_of(&program);
                    let compiled: Vec<bool> = program
                        .libraries
                        .iter()
                        .map(|l| {
                            l.uri
                                .strip_prefix("dart:")
                                .is_some_and(|n| sources.contains(&n))
                        })
                        .collect();
                    Ok(crate::context::sdk_class_ids(
                        &program, &interner, &compiled,
                    ))
                })
                .map_err(|e| e.to_string())?
                .join()
                .map_err(|_| "panic while numbering the SDK classes".to_string())??;
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            // Atomic publication: another process may be writing the same
            // key (the content is the same).
            let tmp = dir.join(format!("{key}.{}.tmp", std::process::id()));
            std::fs::write(&tmp, t.to_text()).map_err(|e| format!("{}: {e}", tmp.display()))?;
            if std::fs::rename(&tmp, &file).is_err() {
                let _ = std::fs::remove_file(&tmp);
            }
            IDS_IN_USER_CACHE.limit(&dir, &file);
            t
        }
    };
    let t = Arc::new(table);
    memo.lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(memo_key, t.clone());
    Ok(t)
}

/// A source SDK library lowered and emitted.
#[derive(Debug, Clone)]
pub struct SdkLibrary {
    /// `dart:core`…
    pub uri: String,
    /// The LLVM IR of its module.
    pub ir: String,
    /// The rejected members: (symbol, reason).
    pub rejected: Vec<(String, String)>,
    /// The method tables that the module cites but does not define (the
    /// production profile, docs/NATIVO-PODA-DE-TABELAS.md §3.2): they go into the summary of the
    /// library. Empty in development.
    pub tables: Vec<crate::pruning::ModuleTable>,
    pub(crate) allocation_exports:
        Vec<crate::pruning::receiver_provenance::allocation_certificates::Export>,
}

/// Lowers and emits each of the [`SOURCE_LIBRARIES`] in its own module (P5c):
/// open world, stable symbols, the members that do not lower rejected one
/// by one. It is a function only of the SDK sources, the overlay and the compiler.
/// `production`: the production profile ([`SdkProfile::Production`]), which never
/// reloads. The global area descriptor goes without the slot names
/// (`LlvmEmitter::with_lean_area`), every function gets `optsize`
/// ([`with_optsize`]) and the method tables are left for the link
/// (`LlvmEmitter::with_tables_at_link`, docs/NATIVO-PODA-DE-TABELAS.md).
pub fn emit_sdk_libraries(lib_dir: &Path, production: bool) -> Result<Vec<SdkLibrary>, String> {
    emit_sdk_libraries_with(lib_dir, production, crate::DartFlags::DEVELOPMENT)
}

/// [`emit_sdk_libraries`] with the asserts and `dart.vm.product` of
/// `flags` ([`crate::DartFlags`]): the production SDK of `aot --optimize`
/// comes out without asserts and with `dart.vm.product`, like the VM's
/// product snapshot; the harness's keeps the oracle's.
pub fn emit_sdk_libraries_with(
    lib_dir: &Path,
    production: bool,
    flags: crate::DartFlags,
) -> Result<Vec<SdkLibrary>, String> {
    emit_sdk_modules(lib_dir, production, flags, false, None)
}

/// Only the compiler-owned complete bundle may delegate image registration.
/// Public per-library emission keeps independently usable startup roots.
fn emit_sdk_modules(
    lib_dir: &Path,
    production: bool,
    flags: crate::DartFlags,
    bundle: bool,
    environment: Option<&CompilationEnvironment>,
) -> Result<Vec<SdkLibrary>, String> {
    use dartforge_types::table::{CoreTypes, TypeTable};
    let profile = if production {
        SdkProfile::Production
    } else {
        SdkProfile::Development
    };
    let environment = resolve_environment(lib_dir, profile, flags, environment)?;
    let (program, interner) = load_source_libraries(lib_dir, environment.as_ref())?;
    let support = library_support(&load_native_sdk(lib_dir)?);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, _) = dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
    let sources = source_libraries_of(&program);
    let libs: Vec<_> = sources
        .iter()
        .filter_map(|b| {
            let uri = format!("dart:{b}");
            program
                .libraries
                .iter()
                .position(|l| l.uri == uri)
                .map(|i| dartforge_elements::model::LibraryId(i as u32))
        })
        .collect();
    if libs.len() != sources.len() {
        return Err("source SDK library outside the program".to_string());
    }
    let (bodies, _) = dartforge_types::infer_library_bodies(
        &program,
        &interner,
        &mut table,
        &core,
        &mut outline,
        &libs,
    );
    // The extension types of the SDK (`dart:js_interop`'s JS types): erased as in
    // the program's compilation.
    let te = crate::erasure::compute(&program, &outline, &mut table);
    let mut base =
        crate::context::Context::new(&program, &interner, &table, &core, &outline, &bodies);
    base.te = te.clone();
    let base = base.with_source_sdk();
    // The SDK comes out in the exception model of the program (`target::table_exceptions`).
    let table_exceptions = crate::target::table_exceptions()?;
    let roots_by_maps = crate::target::roots_by_maps()?;
    // The SDK comes out in the memory policy of the program (`target::arc_memory`).
    let arc_memory = crate::target::arc_memory()?;
    // The symbolic stack trace (§13.14): the positions of the SDK functions and the table.
    let symbolic_stack_trace = crate::target::symbolic_stack_trace()?;
    let arc_prepared = crate::target::arc_prepared()?;
    let mut modules = Vec::new();
    for lib in libs {
        let uri = program.library(lib).uri.clone();
        let mut ctx =
            crate::context::Context::new(&program, &interner, &table, &core, &outline, &bodies)
                .with_source_sdk()
                .only_the_library(lib);
        ctx.te = te.clone();
        ctx.arc_memory = arc_memory;
        ctx.arc_nursery_writes = arc_memory && crate::target::arc_nursery_writes();
        ctx.enable_asserts = flags.enable_asserts;
        ctx.product = flags.product;
        ctx.library_support = support.clone();
        ctx.production = production;
        if symbolic_stack_trace {
            ctx.link_debug();
            ctx.stack_trace = true;
        }
        debug_assert_eq!(ctx.class_ids, base.class_ids);
        let mut module = crate::lower::lower_program(&ctx);
        module.sdk_library = true;
        module.arc_fixed_ancestry = production;
        // The classes of `null` and of the `Smi` inline (`llvm/mod.rs`, `df.class`).
        module.runtime_cids = runtime_cids(&ctx);
        module.record = Some(registration_symbol(&uri));
        if let Some(e) = module.errors.first() {
            return Err(format!(
                "{uri}: the SDK module has a diagnostic outside a member: {e}"
            ));
        }
        // The HIR optimizer (`optimize/`) also in the SDK: that is where the
        // code of `List`, `Map`, `String`… that programs call the most lives.
        crate::optimize::prepare_for_emission(&mut module, arc_memory, table_exceptions);
        modules.push((uri, module));
    }
    // The published ARC preparation: the libraries together (the SDK does not call the
    // program directly), in the fixed order of `SOURCE_LIBRARIES`.
    if arc_prepared {
        let mut hir: Vec<_> = modules.iter_mut().map(|(_, m)| std::mem::take(m)).collect();
        let mut plans: Vec<std::collections::HashMap<_, _>> = hir
            .iter()
            .map(|m| {
                m.functions
                    .iter()
                    .map(|f| {
                        (
                            f.symbol.clone(),
                            crate::optimize::arc::DartFunctionPlan::default(),
                        )
                    })
                    .collect()
            })
            .collect();
        crate::optimize::arc::prepare_arc_dart_modules(&mut hir, &mut plans)
            .map_err(|e| format!("ARC preparation of the source SDK: {e}"))?;
        crate::optimize::arc::certify_arc_module_ports(&mut hir, &plans)
            .map_err(|e| format!("ARC ports of the source SDK: {e}"))?;
        for ((_, m), mut h) in modules.iter_mut().zip(hir) {
            h.arc_virtual_tokens = crate::target::arc_virtual_tokens();
            h.arc_prompt_death = crate::target::arc_prompt_death();
            h.arc_nursery_writes = h.arc_virtual_tokens && crate::target::arc_nursery();
            *m = h;
        }
    }
    // The witness borrows all final bodies together. No callee can be replaced
    // between proving a factory's return classes and emitting its callers.
    let provenance = if crate::pruning::receiver_provenance::enabled() {
        crate::pruning::receiver_provenance::analyze(
            &modules.iter().map(|(_, m)| m).collect::<Vec<_>>(),
        )
    } else {
        crate::pruning::receiver_provenance::Provenance::default()
    };
    let allocation_exports = if production {
        crate::pruning::receiver_provenance::allocation_certificates::export(
            &modules.iter().map(|(_, module)| module).collect::<Vec<_>>(),
            &provenance,
        )
    } else {
        Vec::new()
    };
    let mut exit = Vec::new();
    for (index, (uri, module)) in modules.iter().enumerate() {
        crate::duplicates::report(uri, module);
        // The SDK DLL stays loaded for the whole process: the literals are
        // static objects in the JIT too (docs/NATIVO-ESPACO-UNIFICADO.md §2.11).
        let ir = crate::llvm::LlvmEmitter::new(module)
            .with_receiver_provenance(provenance.for_module(module))
            .with_lean_area(production)
            .with_static_objects(true)
            // Every SOURCE_LIBRARIES module is linked into the same SDK image.
            // sdk_records_of() calls these roots in the same validated order,
            // before RTI/embedder code can use a literal from a later module.
            .with_static_image_registration(!bundle || index == 0)
            // The production SDK only goes to AOT; the development one (the DLL)
            // also serves the JIT, which migrates objects on reload.
            .with_body_without_outside(production)
            .with_production(production)
            .with_tables_at_link(production)
            .with_tables_registered_at_startup(production)
            .with_arc_ports_at_link(production)
            .with_roots_by_maps(roots_by_maps)
            .with_stack_trace(symbolic_stack_trace)
            // Both public entry ABIs belong to the same SDK image. An
            // optimized AOT module may be executed by the JIT with this DLL;
            // its explicit context must reach the actual SDK body unchanged.
            .with_context_parameter(true)
            .emit_all();
        if roots_by_maps {
            crate::llvm::verify_maps::verify(&ir).map_err(|e| format!("{uri}: {e}"))?;
        } else if crate::llvm::verify_shadow::linked() {
            crate::llvm::verify_shadow::verify(&ir).map_err(|e| format!("{uri}: {e}"))?;
        }
        let ir = if production { with_optsize(&ir) } else { ir };
        // All stack walkers need to cross SDK frames too (see `lib.rs`).
        let ir = if (table_exceptions || roots_by_maps || symbolic_stack_trace)
            && crate::target::is_unix()
        {
            with_uwtable(&ir)
        } else {
            ir
        };
        let ir = if (crate::target::is_unix() || crate::target::is_wasm())
            && !table_exceptions
            && !roots_by_maps
            && !symbolic_stack_trace
        {
            with_nounwind(&ir)
        } else {
            ir
        };
        // Only on Unix (macOS measured; Windows not), in every production
        // profile but roots by maps (`lib.rs`: the helper is not a declared leaf
        // of the statepoint pass). The production SDK only lives in the single
        // image of the executable: the slot of the context is `dso_local`.
        let ir = if (crate::target::is_unix() || crate::target::is_wasm())
            && production
            && !roots_by_maps
        {
            with_context_in_tls(&ir, ContextInTls::Free, "df.ctx.tls", true)
        } else {
            ir
        };
        let tables = if production {
            module.method_tables.clone()
        } else {
            Vec::new()
        };
        let owned: std::collections::HashSet<_> =
            module.functions.iter().map(|f| f.symbol.as_str()).collect();
        let allocation_exports = allocation_exports
            .iter()
            .filter(|export| owned.contains(export.symbol.as_str()))
            .cloned()
            .collect();
        exit.push(SdkLibrary {
            uri: uri.clone(),
            ir,
            rejected: module.rejected.clone(),
            tables,
            allocation_exports,
        });
    }
    if !production && bundle && !crate::target::is_wasm() {
        shared_registration::install(&modules, &mut exit)?;
    }
    Ok(exit)
}

/// The source SDK compiled: a DLL with the runtime and the source
/// libraries, and the import library that the executable links.
///
/// **Why a DLL.** Linking the SDK objects (~12 MB) into each executable
/// cost ~450 ms of linking per program (measured; the previous link takes
/// ~60 ms), and the method tables, registered at startup, reach all the
/// code — `/OPT:REF` has nothing to remove. It is the "group = shared
/// code" of docs/NATIVO-PLANO §4.4: the runtime and the SDK are linked
/// **once per content**, and the executable links only the program object and the
/// import library. The DLL goes next to the executable (a hard
/// link, without a copy).
#[derive(Debug, Clone)]
pub struct CompiledSdk {
    pub objects: Vec<PathBuf>,
    pub dll: PathBuf,
    pub import: PathBuf,
    /// The pruning summaries of the method tables, one per library
    /// (`<library>.pruning`, docs/NATIVO-PODA-DE-TABELAS.md §3.3): only in the
    /// production profile.
    pub summaries: Vec<PathBuf>,
    /// How long it took to compile (the cold cost); `None` when it came from the
    /// cache.
    pub cold: Option<std::time::Duration>,
    pub(crate) key: String,
}

/// The symbols that an IR defines with external linkage (what the DLL exports).
fn defined_symbols(ir: &str, exit: &mut Vec<String>) {
    for l in ir.lines() {
        let Some(r) = l.strip_prefix("define ") else {
            continue;
        };
        if r.starts_with("internal ") || r.starts_with("private ") || r.starts_with("linkonce_odr ")
        {
            continue;
        }
        let Some(i) = r.find('@') else { continue };
        let Some(f) = r[i..].find('(') else { continue };
        exit.push(r[i + 1..i + f].to_string());
    }
}

/// The key of the compiled SDK: blake3 of the SDK sources that enter (the
/// source libraries, the `vm` patches, `libraries.json`), of the
/// overlay, of the compiler (`DARTFORGE_EMITTER_HASH`, `build.rs`), of the
/// identity of Clang and of the flags.
fn sdk_key(
    lib_dir: &Path,
    clang_id: &str,
    args: &[&str],
    environment: Option<&CompilationEnvironment>,
) -> Result<String, String> {
    sdk_key_with_overlay(lib_dir, &overlay_dir(), clang_id, args, environment)
}

fn sdk_key_with_overlay(
    lib_dir: &Path,
    overlay: &Path,
    clang_id: &str,
    args: &[&str],
    environment: Option<&CompilationEnvironment>,
) -> Result<String, String> {
    fn join(
        dir: &Path,
        files: &mut Vec<PathBuf>,
        visited: &mut std::collections::HashSet<PathBuf>,
    ) -> Result<(), String> {
        let canonical = dartforge_elements::config::canonicalize(dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?;
        if !visited.insert(canonical) {
            return Ok(());
        }
        let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
            let path = entry.path();
            if path.is_dir() {
                join(&path, files, visited)?;
            } else if path.extension().is_some_and(|x| x == "dart" || x == "json") {
                files.push(path);
            }
        }
        Ok(())
    }
    // Replacement bytes are selected by the layout, not by their physical directory.
    // Their relative dependencies still resolve from the original SDK logical paths.
    let mut sdk = sdk_sources_layout(SdkLayout::load_with_overlay(
        lib_dir,
        overlay,
        overlay_target(),
    )?);
    if let Some(environment) = environment {
        environment.install(&mut sdk);
    }
    let mut files = Vec::new();
    join(lib_dir, &mut files, &mut Default::default())?;
    join(overlay, &mut files, &mut Default::default())?;
    files.extend(sdk.replacements.values().cloned());
    // Use the same loader as native SDK compilation, without a resident or disk
    // unit cache. It selects conditional imports and resolves parts/augmentations
    // from their original logical paths, even when those paths leave lib_dir.
    let temporary = tempfile::tempdir().map_err(|e| format!("SDK key source closure: {e}"))?;
    let entry = temporary.path().join("main.dart");
    let mut source = String::new();
    for name in source_libraries(lib_dir) {
        if sdk.library(name).is_some() {
            source.push_str(&format!("import 'dart:{name}';\n"));
        }
    }
    source.push_str("void main() {}\n");
    std::fs::write(&entry, source).map_err(|e| format!("{}: {e}", entry.display()))?;
    let mut interner = dartforge_intern::Interner::new();
    let (program, diagnostics) = dartforge_elements::load::load_lenient_entries(
        &[&entry],
        &sdk,
        None,
        &mut interner,
        None,
        None,
        None,
    );
    if let Some(diagnostic) = diagnostics.first() {
        return Err(format!("SDK key source closure: {}", diagnostic.message));
    }
    // The loader canonicalizes the synthetic entry path. Exclude that library
    // by semantic identity so temp aliases and Windows path prefixes cannot
    // leak its random filename into an otherwise stable SDK key.
    let entry_library = program
        .entry
        .ok_or("SDK key source closure has no entry library")?;
    let mut selected_units: Vec<_> = program
        .units
        .iter()
        .filter(|unit| unit.library != entry_library)
        .filter_map(|unit| unit.path.as_ref().map(|path| (path, &unit.source)))
        .collect();
    selected_units.sort_by(|a, b| a.0.cmp(b.0));
    files.sort();
    files.dedup();
    let mut h = blake3::Hasher::new();
    h.update(b"dartforge-sdk-selected-source-v7\0");
    h.update(dartforge_abi::compilation_environment::IR_PREFIX.as_bytes());
    h.update(dartforge_abi::compilation_environment::SDK_IDENTITY_FILE.as_bytes());
    h.update(crate::target::current().triple().as_bytes());
    h.update(env!("CARGO_PKG_VERSION").as_bytes());
    h.update(b"\0");
    h.update(env!("DARTFORGE_EMITTER_HASH").as_bytes());
    h.update(b"\0");
    if !crate::pruning::receiver_provenance::enabled() {
        h.update(b"factory_receiver_provenance=disabled\0");
    }
    if !crate::pruning::arc_ports::enabled() {
        h.update(b"arc_port_pruning=disabled\0");
    }
    if !crate::llvm::numeric_vector_pooling_enabled() {
        h.update(b"aot_const_array_pooling=disabled_v1\0");
    }
    if !crate::llvm::context_parameter_enabled() {
        h.update(b"context_parameter=disabled_v1\0");
    }
    // The debug trace changes the code (`llvm/mod.rs`).
    h.update(
        std::env::var("DARTFORGE_CALL_TRACE")
            .unwrap_or_default()
            .as_bytes(),
    );
    h.update(b"\0");
    // The symbolic stack trace adds the labels and the table (`llvm/stack_trace.rs`);
    // the default does not enter.
    if std::env::var("DARTFORGE_STACK_TRACE").is_ok_and(|v| v == "symbolic") {
        h.update(b"stack_trace=symbolic\0");
    }
    // The exception model changes the code (`optimize/tables.rs`). The native
    // default does not enter the key: the usual SDK keeps the usual key.
    if crate::target::table_exceptions().unwrap_or(false) {
        h.update(b"exceptions=tables\0");
    }
    // ARC memory changes the code (the stores through the runtime, the activation at the
    // entry); the default does not enter. The version is that of the memory ABI.
    if std::env::var("DARTFORGE_MEMORY").is_ok_and(|v| v == "arc") {
        h.update(b"memory=arc_v1\0");
    }
    // The published ARC preparation changes the bodies (tokens, cleanup); the
    // prepared program only links with this SDK.
    if crate::target::arc_prepared().unwrap_or(false) {
        h.update(b"arc=prepared_v1\0");
        // The fast mode with virtual tokens has its own bodies; the real ARC its own
        // entry and runtime mode.
        if crate::target::arc_virtual_tokens() {
            h.update(b"arc_tokens=virtual_v1\0");
        }
        if crate::target::arc_prompt_death() {
            h.update(b"arc=prompt_v1\0");
        }
        // The audited field ABI at every access (the verification mode).
        if std::env::var("DARTFORGE_ARC_AUDITED_ABI").is_ok_and(|v| v == "1") {
            h.update(b"arc_abi=audited_v1\0");
        }
        // The prepared field reads and scalar writes come out inline.
        h.update(b"arc_fields=inline_v1\0");
    }
    // The pure ARC activates another memory mode at the entry of each isolate.
    if std::env::var("DARTFORGE_MEMORY").is_ok_and(|v| v == "arc") && !crate::target::arc_nursery()
    {
        h.update(b"arc=pure_v1\0");
    }
    // The roots mode changes the code (`llvm/mod.rs`); the default does not enter.
    if std::env::var("DARTFORGE_ROOTS").is_ok_and(|v| v == "maps") {
        // `_v2`: with the unwind table on Unix (`with_uwtable`).
        h.update(b"roots=maps_v2\0");
        // The budget ceiling decides which functions come out with a map, and the
        // checking build adds slots to the frame.
        h.update(crate::target::maps_budget().to_string().as_bytes());
        h.update(if crate::target::check_roots() {
            b"check\0"
        } else {
            b"\0\0\0\0\0\0"
        });
    }
    // The test sabotages change the code (`target::sabotage`).
    if let Ok(s) = std::env::var("DARTFORGE_SABOTAGE")
        && !s.is_empty()
    {
        h.update(b"sabotage=");
        h.update(s.as_bytes());
        h.update(b"\0");
    }
    // The check of the effects table instruments the calls to the externs.
    if crate::llvm::externs::check_effects() {
        h.update(b"effects=check\0");
    }
    // The measurement switches of the emitter (`DARTFORGE_NO_…`, which turn off an
    // optimization to compare before and after) change the code.
    let mut keys: Vec<(String, String)> = std::env::vars()
        .filter(|(k, _)| k.starts_with("DARTFORGE_NO_"))
        .chain(std::iter::once((
            "DARTFORGE_PRIMITIVE_MULTIPLY".into(),
            std::env::var("DARTFORGE_PRIMITIVE_MULTIPLY").unwrap_or_else(|_| "1".into()),
        )))
        .chain(std::iter::once((
            "DARTFORGE_CONSTANT_SPECIALIZATION".into(),
            std::env::var("DARTFORGE_CONSTANT_SPECIALIZATION").unwrap_or_else(|_| "0".into()),
        )))
        .collect();
    keys.sort();
    for (k, v) in keys {
        h.update(format!("{k}={v}\0").as_bytes());
    }
    // The comparison link (`DARTFORGE_LINK_WITH_CLANG`) gives another DLL.
    h.update(if crate::driver::link_with_clang() {
        b"clang"
    } else {
        b"lld"
    });
    h.update(b"\0");
    h.update(clang_id.as_bytes());
    for a in args {
        h.update(a.as_bytes());
        h.update(b"\0");
    }
    h.update(b"selected-logical-unit-closure\0");
    for (logical, source) in selected_units {
        h.update(logical.to_string_lossy().as_bytes());
        h.update(b"\0");
        h.update(source.as_bytes());
        h.update(b"\0");
    }
    for a in &files {
        let rel = a
            .strip_prefix(lib_dir)
            .or_else(|_| a.strip_prefix(overlay))
            .unwrap_or(a)
            .to_string_lossy()
            .replace('\\', "/");
        h.update(rel.as_bytes());
        h.update(b"\0");
        h.update(&std::fs::read(a).map_err(|e| format!("{}: {e}", a.display()))?);
        h.update(b"\0");
    }
    Ok(h.finalize().to_hex()[..32].to_string())
}

/// Generation policy changes affect compiled artifacts independently of the
/// class-ID/source namespace. Link-only packing isolates just the shared SDK.
/// The digest of the runtime library a production SDK is linked and audited
/// with (WebAssembly's on that target), once per process.
fn production_runtime_digest() -> Result<String, String> {
    static DIGESTS: std::sync::Mutex<Vec<(PathBuf, String)>> = std::sync::Mutex::new(Vec::new());
    let runtime = if crate::target::is_wasm() {
        crate::cache::RuntimeCache::for_wasm()?.lib_path
    } else {
        crate::cache::RuntimeCache::for_production()?.lib_path
    };
    let mut digests = DIGESTS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, d)) = digests.iter().find(|(p, _)| *p == runtime) {
        return Ok(d.clone());
    }
    let mut file =
        std::fs::File::open(&runtime).map_err(|e| format!("{}: {e}", runtime.display()))?;
    let mut hasher = blake3::Hasher::new();
    hasher
        .update_reader(&mut file)
        .map_err(|e| format!("{}: {e}", runtime.display()))?;
    let digest = hasher.finalize().to_hex().to_string();
    digests.push((runtime, digest.clone()));
    Ok(digest)
}

fn compiled_sdk_key_with_overlay(
    lib_dir: &Path,
    overlay: &Path,
    clang_id: &str,
    profile: SdkProfile,
    flags: crate::DartFlags,
    environment: Option<&CompilationEnvironment>,
) -> Result<String, String> {
    let description = sdk_generation(profile).description();
    let flags_tag = flags.cache_tag();
    let packed =
        crate::target::target_os() == crate::target::Os::Linux && crate::linker::relr_enabled()?;
    let mut args = vec![description.as_str(), flags_tag.as_str()];
    let environment_identity = environment.map(CompilationEnvironment::identity);
    if let Some(identity) = &environment_identity {
        args.push(identity);
    }
    if crate::optimize::disabled() {
        args.push("hir_optimization=disabled_v1");
    }
    if crate::llvm::roots_in_callee(
        crate::target::roots_by_maps()?,
        crate::target::arc_memory()?,
    ) {
        args.push("callee_argument_roots=enabled_v1");
    }
    if profile == SdkProfile::Development && packed {
        args.push("sdk_dll_relr=glibc_v1");
    }
    sdk_key_with_overlay(lib_dir, overlay, clang_id, &args, environment)
}

/// The generation of the SDK modules in the requested profile.
///
/// Development: `-O0` objects for the shared library (position-independent
/// code outside Windows). Production: `-O2` bitcode for the
/// cross-module optimization in the link of the executable
/// (docs/PESQUISA-LLVM-DART-AOT.md §5: development in separate modules,
/// production with LTO).
///
/// ```
/// use dartforge_emit_native::generator::Format;
/// use dartforge_emit_native::sdk_module::{SdkProfile, sdk_generation};
/// assert_eq!(sdk_generation(SdkProfile::Production).format, Format::Bitcode);
/// assert!(!sdk_generation(SdkProfile::Development).optimize);
/// ```
pub fn sdk_generation(profile: SdkProfile) -> Generation {
    match profile {
        SdkProfile::Development => Generation {
            optimize: false,
            format: Format::Object,
            shared: true,
            cpu: None,
            prelink: 2,
        },
        SdkProfile::Production => Generation {
            optimize: true,
            format: Format::Bitcode,
            shared: false,
            cpu: None,
            prelink: 2,
        },
    }
}

/// The profile in which the source SDK is compiled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SdkProfile {
    /// `-O0` objects and the DLL (runtime + SDK) that the executable imports.
    Development,
    /// ThinLTO `-O2` bitcode, statically linked into the executable.
    Production,
}

/// The source SDK DLL (development profile) for the installed SDK and
/// the usual Clang: it is what the JIT loads (`crates/jit`, `DARTFORGE_SDK_DLL`).
pub fn source_sdk_dll() -> Result<PathBuf, String> {
    let dir = crate::dart_sdk()?;
    let clang = crate::driver::NativeDriverOptions::default().clang;
    Ok(compiled_sdk(&dir, &clang)?.dll)
}

/// The source SDK objects: from the cache (`<cache native>/sdk/<key>/`), or
/// compiled now — once per content, the libraries in parallel.
pub fn compiled_sdk(lib_dir: &Path, clang: &Path) -> Result<CompiledSdk, String> {
    compiled_sdk_in_profile(lib_dir, clang, SdkProfile::Development)
}

/// Checks that a source SDK DLL was compiled with the program's declarations.
/// Legacy IR without an environment header retains its previous loading contract.
///
/// # Errors
/// Missing, invalid or mismatched SDK context metadata.
///
/// ```
/// use std::path::Path;
/// use dartforge_emit_native::{DartFlags, sdk_module::validate_sdk_environment};
/// assert!(validate_sdk_environment(Path::new("legacy.dll"), None, DartFlags::DEVELOPMENT).is_ok());
/// ```
pub fn validate_sdk_environment(
    dll: &Path,
    environment: Option<&CompilationEnvironment>,
    flags: crate::DartFlags,
) -> Result<(), String> {
    let identity =
        environment.map(|environment| crate::native_context::identity(environment, flags));
    dartforge_abi::compilation_environment::validate_sdk_identity(dll, identity.as_deref())
}

/// [`compiled_sdk`] in the requested profile, with the oracle's
/// [`crate::DartFlags`] (asserts on, `dart.vm.product` false).
pub fn compiled_sdk_in_profile(
    lib_dir: &Path,
    clang: &Path,
    profile: SdkProfile,
) -> Result<CompiledSdk, String> {
    compiled_sdk_for(lib_dir, clang, profile, crate::DartFlags::DEVELOPMENT, None)
}

/// [`compiled_sdk_in_profile`] with explicit [`crate::DartFlags`]: the flags
/// enter the key, so the production SDK without asserts and the one of the
/// harness (asserts on) are two entries of the cache.
pub fn compiled_sdk_for(
    lib_dir: &Path,
    clang: &Path,
    profile: SdkProfile,
    flags: crate::DartFlags,
    environment: Option<&CompilationEnvironment>,
) -> Result<CompiledSdk, String> {
    let environment = resolve_environment(lib_dir, profile, flags, environment)?;
    // A WebAssembly module links everything statically: no shared library.
    if crate::target::is_wasm() && profile == SdkProfile::Development {
        return Err(
            "internal error: the development SDK (a shared library) was requested for WebAssembly"
                .into(),
        );
    }
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // In production, the SDK bitcode comes out of Clang, with the ThinLTO summary
    // (like the parts of the program, `driver.rs`): from the embedded generator it
    // does not have the summary, and `lld` did the full LTO of the SDK in a single
    // module, in one thread, before the parts (docs/NATIVO-PRODUCAO-GRANDE.md).
    // `DARTFORGE_GENERATOR` chooses by hand. Without Clang (the distribution without the
    // system toolchain), the embedded generator.
    let generator =
        if profile == SdkProfile::Production && std::env::var_os("DARTFORGE_GENERATOR").is_none() {
            Generator::clang_if_any(clang)
        } else {
            Generator::choose(clang)
        };
    let generation = sdk_generation(profile);
    let mut key = compiled_sdk_key_with_overlay(
        lib_dir,
        &overlay_dir(),
        &generator.identity()?,
        profile,
        flags,
        environment.as_ref(),
    )?;
    // The production SDK's allocation inventory binds the runtime library it was
    // audited against (`allocation_inventory::publication`): another build of the
    // runtime (the debug one of `cargo test`, the release one of the CLI) gets an
    // SDK of its own, whose inventory it can verify, instead of a cached one whose
    // inventory it must refuse.
    if profile == SdkProfile::Production {
        let digest = production_runtime_digest()?;
        key = blake3::hash(format!("{key}\nproduction_runtime={digest}").as_bytes()).to_hex()[..32]
            .to_string();
    }
    let root = crate::cache::native_cache_dir().join("sdk");
    let dir = root.join(&key);
    let dll_name = format!("dfsdk_{}", &key[..16]);
    // The shared library of the development profile, which WebAssembly never has.
    let dll_file = if crate::target::is_wasm() {
        String::new()
    } else {
        crate::target::shared_name(&dll_name)
    };
    let ext_obj = crate::target::ext_object();
    let sources = source_libraries(lib_dir);
    let ready = |d: &Path, cold| CompiledSdk {
        objects: sources
            .iter()
            .map(|b| d.join(format!("{b}.{ext_obj}")))
            .collect(),
        // Both profiles: production prunes at link time (`pruning::assemble`), and
        // both prune the HIR of the program (`pruning::prune_hir`).
        summaries: sources
            .iter()
            .map(|b| d.join(format!("{b}.poda")))
            .collect(),
        dll: d.join(&dll_file),
        // On Windows it links against the import library; on ELF and on
        // Mach-O, against the shared library itself.
        import: if crate::target::target_os() == crate::target::Os::Windows {
            d.join(format!("{dll_name}.lib"))
        } else {
            d.join(&dll_file)
        },
        cold,
        key: key.clone(),
    };
    let cached = || {
        let mark = dir.join("pronto");
        // The mark records the last use (the cache pruning respects it).
        if let Ok(f) = std::fs::File::options().write(true).open(&mark) {
            let _ = f.set_modified(std::time::SystemTime::now());
        }
        mark.is_file().then(|| ready(&dir, None))
    };
    if let Some(sdk) = cached() {
        return Ok(sdk);
    }
    let turn = crate::cache::turn(&root, "the Dart SDK");
    let mut tmp = root.join(format!("{key}.tmp.{}", std::process::id()));
    if turn.is_some() {
        if let Some(sdk) = cached() {
            return Ok(sdk);
        }
        if let Some(machine) = crate::cache::machine() {
            remove_unfinished(&root, &machine);
            tmp = root.join(name_in_turn(&key, &machine, std::process::id()));
        }
    }
    let runtime_dll = if crate::target::is_wasm() {
        None
    } else {
        Some(crate::cache::RuntimeCache::for_dll()?)
    };
    let t0 = std::time::Instant::now();
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let libs = std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn({
            let lib_dir = lib_dir.to_path_buf();
            let environment = environment.clone();
            move || {
                emit_sdk_modules(
                    &lib_dir,
                    profile == SdkProfile::Production,
                    flags,
                    true,
                    environment.as_ref(),
                )
            }
        })
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "panic while emitting the source SDK".to_string())??;
    let mut exported = Vec::new();
    for lib in &libs {
        defined_symbols(&lib.ir, &mut exported);
    }
    exported.extend(
        dartforge_runtime::symbols::NAMES
            .iter()
            .filter(|n| **n != "main")
            .map(|n| n.to_string()),
    );
    let mut def = format!("LIBRARY {dll_name}.dll\nEXPORTS\n");
    for s in &exported {
        def.push_str(&format!("  {s}\n"));
    }
    std::fs::write(tmp.join("exportados.def"), def).map_err(|e| e.to_string())?;
    let keep_ir = std::env::var_os("DARTFORGE_KEEP_IR").is_some();
    let mut summary = String::new();
    for (b, lib) in sources.iter().zip(&libs) {
        if keep_ir {
            std::fs::write(tmp.join(format!("{b}.ll")), &lib.ir).map_err(|e| e.to_string())?;
        }
        for (s, m) in &lib.rejected {
            summary.push_str(&format!("{}\t{s}\t{m}\n", lib.uri));
        }
        // The pruning summary: from the IR that becomes the bitcode (production) or the object
        // of the DLL (development).
        let mut pruning = crate::pruning::summarize(&lib.ir, &lib.uri, &lib.tables);
        crate::pruning::allocation_inventory::audit_emitted(&lib.ir, &mut pruning);
        std::fs::write(tmp.join(format!("{b}.poda")), pruning.to_text())
            .map_err(|e| e.to_string())?;
    }
    std::fs::write(tmp.join("recusados.tsv"), summary).map_err(|e| e.to_string())?;
    // Each library in a generator, at most 4 at the same time (the memory of
    // a large LLVM module is the measure, not the cores).
    let queue = std::sync::Mutex::new(sources.iter().zip(&libs).collect::<Vec<_>>());
    let errors = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            // The stack of Clang (8 MB): recursive LLVM passes on a large
            // module overflow the default stack of a Rust thread.
            let r = std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(s, || {
                    loop {
                        let Some((b, lib)) = queue.lock().unwrap().pop() else {
                            break;
                        };
                        if let Err(e) = generator.generate(
                            &lib.ir,
                            generation,
                            &tmp.join(format!("{b}.{ext_obj}")),
                        ) {
                            errors.lock().unwrap().push(format!("dart:{b}: {e}"));
                        }
                    }
                });
            if let Err(e) = r {
                errors
                    .lock()
                    .unwrap()
                    .push(format!("generator thread: {e}"));
            }
        }
    });
    if let Some(e) = errors.into_inner().unwrap().into_iter().next() {
        return Err(e);
    }
    // Complete allocation inventories support fixed-image production analysis.
    // Development keeps its existing direct summaries and return witnesses.
    if profile == SdkProfile::Production {
        let inventory = crate::pruning::allocation_inventory::closure::audit(
            &libs
                .iter()
                .map(|lib| (lib.uri.as_str(), lib.ir.as_str()))
                .collect::<Vec<_>>(),
        );
        let inventory_runtime = if crate::target::is_wasm() {
            crate::cache::RuntimeCache::for_wasm()?.lib_path
        } else {
            crate::cache::RuntimeCache::for_production()?.lib_path
        };
        let inventory_artifacts: Vec<_> = sources
            .iter()
            .flat_map(|library| [format!("{library}.{ext_obj}"), format!("{library}.poda")])
            .collect();
        crate::pruning::allocation_inventory::publication::publish(
            &tmp,
            &key,
            true,
            &inventory_artifacts,
            &inventory_runtime,
            &inventory,
        )?;
        if !crate::pruning::allocation_inventory::publication::verify(
            &tmp,
            &key,
            true,
            &inventory_artifacts,
            &inventory_runtime,
        ) {
            return Err("published SDK allocation inventory failed integrity verification".into());
        }
    }
    let allocation_exports: Vec<_> = libs
        .iter()
        .flat_map(|lib| lib.allocation_exports.iter().cloned())
        .collect();
    let allocation_exports =
        crate::pruning::receiver_provenance::allocation_certificates::bind_final_ir(
            allocation_exports,
            &libs,
        );
    let allocation_tables: Vec<_> = libs
        .iter()
        .flat_map(|lib| lib.tables.iter().cloned())
        .collect();
    let allocation_artifacts: Vec<_> = sources
        .iter()
        .flat_map(|b| [format!("{b}.{ext_obj}"), format!("{b}.poda")])
        .collect();
    let allocation_proof = crate::pruning::receiver_provenance::allocation_certificates::publish(
        &tmp,
        &key,
        profile == SdkProfile::Production,
        &allocation_artifacts,
        &allocation_exports,
        &allocation_tables,
    )?;
    // The DLL (development): the SDK objects and the runtime (the variant without
    // `main`). In production, the objects (bitcode) go directly into the
    // executable.
    if profile == SdkProfile::Production {
        // Nothing to link: the bitcode enters the link of each executable.
    } else if crate::target::target_os() == crate::target::Os::Linux {
        // `ld.lld` directly with the link sysroot (`linker.rs`).
        let exported: Vec<String> = dartforge_runtime::symbols::NAMES
            .iter()
            .filter(|n| **n != "main")
            .map(|n| n.to_string())
            .collect();
        let mut entries: Vec<PathBuf> = sources
            .iter()
            .map(|b| tmp.join(format!("{b}.{ext_obj}")))
            .collect();
        entries.push(
            runtime_dll
                .as_ref()
                .expect("native SDK DLL")
                .lib_path
                .clone(),
        );
        crate::linker::link(
            &crate::linker::ld_lld(clang),
            crate::linker::SysrootLinux::locate(clang)?,
            &crate::linker::Linkage {
                product: crate::linker::Product::Shared {
                    soname: &dll_file,
                    exported: &exported,
                },
                entries,
                origin_rpath: false,
                lto: false,
                cpu: None,
                prune: false,
                keep_debug_info: false,
                exit: &tmp.join(&dll_file),
            },
        )
        .map_err(|e| format!("linking the source SDK DLL failed: {e}"))?;
    } else if crate::target::target_os() == crate::target::Os::Windows
        && crate::driver::link_with_clang()
    {
        // The link from before N15 (the Clang driver, `link.exe` and the
        // Visual C++ CRT), only for comparison (`DARTFORGE_LINK_WITH_CLANG`).
        let exit = std::process::Command::new(clang)
            .current_dir(&tmp)
            .arg("-shared")
            .args(sources.iter().map(|b| format!("{b}.{ext_obj}")))
            .arg(&runtime_dll.as_ref().expect("native SDK DLL").lib_path)
            .arg("-Wl,/DEF:exportados.def")
            .args(crate::target::link_arguments())
            .arg("-o")
            .arg(&dll_file)
            .output()
            .map_err(|e| format!("Clang: {e}"))?;
        if !exit.status.success() {
            let text = String::from_utf8_lossy(&exit.stderr);
            let lines: Vec<&str> = text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .take(40)
                .collect();
            return Err(format!(
                "linking the source SDK DLL failed ({}):\n{}",
                exit.status,
                lines.join("\n")
            ));
        }
    } else if crate::target::target_os() == crate::target::Os::Windows {
        // `lld-link` directly, with the import libraries and dartforge's minimal
        // CRT (`linker_windows.rs`); the `.def` exports the
        // runtime and the SDK, and the import library comes out next to the DLL.
        use crate::linker_windows as lw;
        let mut entries: Vec<PathBuf> = sources
            .iter()
            .map(|b| tmp.join(format!("{b}.{ext_obj}")))
            .collect();
        entries.push(
            runtime_dll
                .as_ref()
                .expect("native SDK DLL")
                .lib_path
                .clone(),
        );
        lw::link(
            &lw::lld_link(clang),
            lw::SysrootWindows::locate(clang)?,
            &lw::Linkage {
                product: lw::Product::Dll {
                    def: &tmp.join("exportados.def"),
                },
                entries,
                lto: false,
                cpu: None,
                prune: false,
                debug_info: false,
                exit: &tmp.join(&dll_file),
            },
        )
        .map_err(|e| format!("linking the source SDK DLL failed: {e}"))?;
    } else {
        // `ld64.lld` directly with the `.tbd`s of the sysroot (`linker_macos.rs`):
        // each runtime name enters as undefined, so that the linker brings
        // from the `staticlib` also what the SDK does not use (the program does).
        use crate::linker_macos as lm;
        let exported: Vec<String> = dartforge_runtime::symbols::NAMES
            .iter()
            .filter(|n| **n != "main")
            .map(|n| n.to_string())
            .collect();
        let mut entries: Vec<PathBuf> = sources
            .iter()
            .map(|b| tmp.join(format!("{b}.{ext_obj}")))
            .collect();
        entries.push(
            runtime_dll
                .as_ref()
                .expect("native SDK DLL")
                .lib_path
                .clone(),
        );
        let install_name = format!("@rpath/{dll_file}");
        lm::link(
            &lm::ld64_lld(clang),
            lm::SysrootMacos::locate()?,
            &lm::Linkage {
                product: lm::Product::Dynamic {
                    install_name: &install_name,
                    exported: &exported,
                },
                entries,
                executable_rpath: false,
                lto: false,
                cpu: None,
                prune: false,
                keep_debug_info: false,
                exit: &tmp.join(&dll_file),
            },
        )
        .map_err(|e| format!("linking the source SDK DLL failed: {e}"))?;
    }
    if let Some(environment) = &environment {
        std::fs::write(
            tmp.join(dartforge_abi::compilation_environment::SDK_IDENTITY_FILE),
            crate::native_context::identity(environment, flags),
        )
        .map_err(|error| error.to_string())?;
    }
    std::fs::write(tmp.join("compilation-environment.json"), serde_json::to_vec(&serde_json::json!({
        "format": 2, "cache_key": key, "environment": environment.as_ref().map(CompilationEnvironment::identity),
        "context": environment.as_ref().map(|environment| crate::native_context::identity(environment, flags)),
        "flags": flags.cache_tag()
    })).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::write(
        tmp.join("pronto"),
        serde_json::to_vec(
            &serde_json::json!({"cache_key":key,"allocation_proof":allocation_proof}),
        )
        .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    crate::cache::install(&tmp, &dir)?;
    prune_old_sdks(&root, &dir);
    Ok(ready(&dir, Some(t0.elapsed())))
}

/// The name of the directory of an SDK that is generated under a
/// [`crate::cache::turn`]. Only the one that has the turn makes such a directory.
fn name_in_turn(key: &str, machine: &str, process: u32) -> String {
    format!("{key}.turn.{machine}.{process}")
}

/// Removes what processes of this machine that died left of the SDKs they generated,
/// each one up to 1 GB. The caller has the turn, so nobody works in them here. Another
/// machine may: a lock in a network directory may not reach it.
fn remove_unfinished(root: &Path, machine: &str) {
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let ours = match name.split('.').collect::<Vec<_>>()[..] {
            [key, "turn", owner, process] => {
                owner == machine
                    && key.len() == 32
                    && key.bytes().all(|b| b.is_ascii_hexdigit())
                    && process.parse::<u32>().is_ok()
            }
            _ => false,
        };
        if ours && entry.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Removes from the cache the compiled SDKs of previous dartforge versions
/// (each one exceeds 1 GB): the four most recent ones stay (the development
/// and production profiles of this version and of the previous one), and none
/// used in the last hour (the `ready` mark keeps the last use) — another
/// process may be linking against it. A
/// removal that fails (the library open on Windows) is left for the next time.
fn prune_old_sdks(root: &Path, current: &Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut dirs: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        // The folder may be one of the user's: only a real directory whose name
        // is a key, as [`sdk_key`] writes it, is ours.
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                n.len() == 32
                    && n.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            }) && std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir())
        })
        .filter(|p| p != current && p.join("pronto").is_file())
        .filter_map(|p| {
            Some((
                std::fs::metadata(p.join("pronto")).ok()?.modified().ok()?,
                p,
            ))
        })
        .collect();
    dirs.sort_by_key(|entry| std::cmp::Reverse(entry.0));
    let hour = std::time::Duration::from_secs(3600);
    for (when, dir) in dirs.into_iter().skip(3) {
        if when.elapsed().is_ok_and(|d| d > hour) {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// The result of the lowering of a source SDK member.
#[derive(Debug, Clone)]
pub struct SdkMember {
    pub library: String,
    pub symbol: String,
    /// Lowering diagnostics (empty: it lowered), or the panic.
    pub diagnostics: Vec<String>,
}

/// P5c measurement: lowers each function of the [`SOURCE_LIBRARIES`] (open
/// world) and returns, per member, the lowering diagnostics.
pub fn measure_sdk_lowering(lib_dir: &Path) -> Result<Vec<SdkMember>, String> {
    use dartforge_intern::Interner;
    use dartforge_types::table::{CoreTypes, TypeTable};

    let sdk = sdk_sources_layout(load_native_sdk(lib_dir)?);
    let tmp = std::env::temp_dir().join(format!("dartforge-lower-sdk-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let entry = tmp.join("main.dart");
    let mut source = String::new();
    for b in source_libraries(lib_dir) {
        source.push_str(&format!("import 'dart:{b}';\n"));
    }
    source.push_str("void main() {}\n");
    std::fs::write(&entry, source).map_err(|e| format!("{}: {e}", entry.display()))?;
    let mut interner = Interner::new();
    let (program, load_diags) =
        dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut interner);
    let _ = std::fs::remove_dir_all(&tmp);
    if let Some(d) = load_diags.first() {
        return Err(format!("loading the SDK with the overlay: {}", d.message));
    }
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (mut outline, _) = dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
    let sources = source_libraries(lib_dir);
    let libs: Vec<_> = program
        .libraries
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            l.uri
                .strip_prefix("dart:")
                .is_some_and(|n| sources.contains(&n))
        })
        .map(|(i, _)| dartforge_elements::model::LibraryId(i as u32))
        .collect();
    let (bodies, _) = dartforge_types::infer_library_bodies(
        &program,
        &interner,
        &mut table,
        &core,
        &mut outline,
        &libs,
    );
    let te = crate::erasure::compute(&program, &outline, &mut table);
    let mut ctx =
        crate::context::Context::new(&program, &interner, &table, &core, &outline, &bodies)
            .with_source_sdk();
    ctx.te = te;
    let mut exit = Vec::new();
    for f in 0..program.functions.len() {
        if !libs.contains(&program.functions[f].library) {
            continue;
        }
        let symbol = crate::lower::symbol_of(&ctx, f);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut m = crate::hir::Module::new();
            crate::lower::lower_function(&ctx, &mut m, f);
            m.errors
        }));
        let diagnostics = match r {
            Ok(e) => e,
            Err(p) => {
                let msg = p
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                vec![format!("panic: {msg}")]
            }
        };
        exit.push(SdkMember {
            library: program.library(program.functions[f].library).uri.clone(),
            symbol,
            diagnostics,
        });
    }
    Ok(exit)
}

/// The IR of an SDK library with `optsize` on every defined function (the
/// production profile): LLVM weighs size in the inlining,
/// unrolling and vectorization decisions. Measured on 2026-09-29: −453 KB in hello
/// world and −532 KB in the HTTP server, with no difference beyond noise in
/// `bench/performance/json.dart` and `bench/simd/bin/blend.dart`
/// (docs/PLANO-TAMANHO-DESEMPENHO.md §1). The SDK code that LTO
/// inlines into the program follows the attributes of the caller.
///
/// ```
/// use dartforge_emit_native::sdk_module::with_optsize;
/// let ir = "define i64 @f(i64 %x) comdat {\n  ret i64 %x\n}\ndefine internal void @g() alwaysinline {\n";
/// assert_eq!(
///     with_optsize(ir),
///     "define i64 @f(i64 %x) optsize comdat {\n  ret i64 %x\n}\ndefine internal void @g() alwaysinline optsize {\n"
/// );
/// ```
pub fn with_optsize(ir: &str) -> String {
    function_attributes::apply(ir, " optsize")
}

/// The IR with `uwtable` on every defined function: with exceptions by tables on
/// Itanium targets (ELF, Mach-O) the unwinder only crosses a frame that
/// has an unwind table, and LLVM only emits it for the marked function
/// (docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md §13.11). On x64 COFF every
/// function already has its own.
pub fn with_uwtable(ir: &str) -> String {
    function_attributes::apply(ir, " uwtable")
}

/// The IR with `nounwind` on every defined function that does not have it yet: with
/// exceptions by check with the shadow stack (the default), nothing unwinds a
/// frame of Dart code — the exception is a flag in the context, the stack trace
/// is disabled and the production runtime aborts on panic. Without the
/// attribute, LLVM emits the CFI of every non-leaf function and, on
/// Mach-O arm64 without a frame pointer, that becomes DWARF in `__eh_frame`
/// (1.4 MB of `new_sali/backend`). Exceptions by tables
/// ([`with_uwtable`]), symbolic traces and roots by maps (`_Unwind_Backtrace`)
/// cross the frames and do not go through here.
///
/// ```
/// use dartforge_emit_native::sdk_module::with_nounwind;
/// let ir = "define i64 @f(i64 %x) {\n  ret i64 %x\n}\ndefine internal void @g() alwaysinline nounwind {\n";
/// assert_eq!(
///     with_nounwind(ir),
///     "define i64 @f(i64 %x) nounwind {\n  ret i64 %x\n}\ndefine internal void @g() alwaysinline nounwind {\n"
/// );
/// ```
pub fn with_nounwind(ir: &str) -> String {
    function_attributes::apply(ir, " nounwind")
}

/// How Dart code finds the thread context in [`with_context_in_tls`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextInTls {
    /// The helper copied into each function (`alwaysinline`): performance.
    Inline,
    /// LLVM decides.
    Free,
    /// A call (`noinline`): size, in the large program.
    PerCall,
}

/// The IR with the thread context (`dartforge_context`, a Rust function with a
/// frame, the `thread_local!` variable and the stack limit check)
/// read inline by the prologue of each function: on Linux, from a
/// `thread_local` variable of the module itself (the `tlv_get_addr` of Mach-O
/// does not touch the other registers), filled by the runtime on the first call
/// of each thread; on macOS arm64, from the `pthread` slot that the runtime
/// publishes before any Dart code of the thread (`context_in_tsd`). The
/// address of the context of a thread does not change while it lives
/// (`runtime/src/gc_roots.rs`). Only in AOT: the JIT has no `thread_local` in
/// its modules. The `fib(32)` of `bench/comparison` spent 1/3 of the time in
/// the runtime function.
///
/// ```
/// use dartforge_emit_native::sdk_module::{with_context_in_tls, ContextInTls};
/// let ir = "define i64 @f() {\n  %ctx = call ptr @dartforge_context()\n  ret i64 0\n}\n";
/// let new_ir = with_context_in_tls(ir, ContextInTls::Inline, "df.ctx.tls", false);
/// assert!(new_ir.contains("%ctx = call ptr @df.context()"));
/// // On macOS arm64 the slot of a `pthread` key (`context_in_tsd`) replaces the variable.
/// let variable = new_ir.contains("@df.ctx.tls = internal thread_local global ptr null");
/// assert_eq!(variable, !cfg!(all(target_os = "macos", target_arch = "aarch64")));
/// let without = "define void @g() {\n  ret void\n}\n";
/// assert_eq!(with_context_in_tls(without, ContextInTls::Inline, "df.ctx.tls", false), without);
/// ```
///
/// `variable` is the name of the variable: the program in parts promotes it to
/// external (`partition.rs`), and its name cannot be that of the internal one of an
/// SDK module (like `@df.area_id.program`). `single_image`: the runtime is
/// linked statically into the executable (production), so the slot global of
/// macOS arm64 is `dso_local` (no GOT); the development executable reads the
/// slot of the SDK DLL's runtime through the GOT.
pub fn with_context_in_tls(
    ir: &str,
    mode: ContextInTls,
    variable: &str,
    single_image: bool,
) -> String {
    let Some(mut s) = context_calls::rewrite(ir) else {
        return ir.to_string();
    };
    let attribute = match mode {
        ContextInTls::Inline => " alwaysinline",
        ContextInTls::Free => "",
        ContextInTls::PerCall => " noinline",
    };
    if crate::target::is_wasm() {
        s.push_str(&context_in_wasm_global(attribute));
        return s;
    }
    if crate::target::target_os() == crate::target::Os::MacOs && crate::target::is_aarch64() {
        s.push_str(&context_in_tsd(attribute, single_image));
        return s;
    }
    s.push_str(&context_in_native_tls(variable, attribute));
    if !s.contains("declare ptr @llvm.threadlocal.address.p0(ptr") {
        s.push_str("declare nonnull ptr @llvm.threadlocal.address.p0(ptr nonnull)\n");
    }
    s
}

/// The `@df.context` of [`with_context_in_tls`] on WebAssembly: one load of the
/// address the runtime publishes in `dartforge_wasm_context`
/// (`runtime/src/gc_roots.rs`) before any generated code runs. A module has a
/// single thread and a single context, so the load is invariant and has no
/// slow path; before, every prologue called `dartforge_context`.
pub(crate) fn context_in_wasm_global(attribute: &str) -> String {
    format!(
        "\n@dartforge_wasm_context = external global ptr, align 4\n\
         define internal ptr @df.context() nounwind{attribute} {{\n\
         \x20 %c = load ptr, ptr @dartforge_wasm_context, align 4, !invariant.load !{{}}\n\
         \x20 ret ptr %c\n\
         }}\n"
    )
}

/// Exact native TLS cache emitted for a module's thread context.
pub(crate) fn context_in_native_tls(variable: &str, attribute: &str) -> String {
    const CALL: &str = "call ptr @dartforge_context()";
    format!(
        "\n@{variable} = internal thread_local global ptr null, align 8\n\
         define internal ptr @df.context() nounwind{attribute} {{\n\
         \x20 %p = call ptr @llvm.threadlocal.address.p0(ptr @{variable})\n\
         \x20 %c = load ptr, ptr %p, align 8\n\
         \x20 %z = icmp eq ptr %c, null\n\
         \x20 br i1 %z, label %lento, label %pronto\n\
         lento:\n\
         \x20 %n = {CALL}\n\
         \x20 store ptr %n, ptr %p, align 8\n\
         \x20 ret ptr %n\n\
         pronto:\n\
         \x20 ret ptr %c\n\
         }}\n"
    )
}

/// Exact section-neutral ARM64 instruction used by the macOS TSD lookup.
pub(crate) const MACOS_ARM64_TSD_READ: &str =
    "%t = call i64 asm \"mrs $0, TPIDRRO_EL0\", \"=r\"() nounwind memory(none)";

/// The `@df.context` of [`with_context_in_tls`] on macOS arm64: the thread
/// pointer (`TPIDRRO_EL0`, the base of the thread's TSD) plus the offset of the
/// runtime's `pthread` key slot (`dartforge_context_slot`), read inline, like Go
/// reads its `g`. A `thread_local` variable costs a call to `tlv_get_addr` in each
/// prologue (2–8% of `bench/comparison` trees and strings). No null check and
/// no slow path: the runtime publishes the context of every thread that runs
/// Dart code before its first generated prologue — `dartforge_init` (the main
/// thread) and `run_isolate` (each `Isolate.spawn`) call `dartforge_context`
/// first, which creates the key once per process (or aborts the process) and
/// fills the slot of the thread (`runtime/src/gc_roots.rs`, `publish_in_tsd`)
/// —, so when a prologue reads them the offset is never 0 and the slot never
/// empty. Before, every prologue tested both (`cmp; ccmp; b.eq`) and each
/// inlined copy kept a cold block calling the runtime (4,867 blocks in the
/// `bench/comparison` binary, ~20 bytes each). Like the declaration of
/// `dartforge_context` (`llvm/externs.rs`), the helper is `memory(none)` and
/// its loads `!invariant.load`: the answer is the same in the whole thread, so
/// LLVM merges the reads of the inlined callees (a sort with its comparisons
/// inlined had 197 calls to `@df.context` in one function). `single_image`
/// (production: the runtime linked statically) declares the slot global
/// `dso_local`: `adrp; ldr` instead of the GOT load.
///
/// ```
/// let ir = dartforge_emit_native::sdk_module::with_context_in_tls(
///     "define i64 @f() {\n  %ctx = call ptr @dartforge_context()\n  ret i64 0\n}\n",
///     dartforge_emit_native::sdk_module::ContextInTls::Inline,
///     "df.ctx.tls",
///     true,
/// );
/// if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
///     assert!(ir.contains("mrs $0, TPIDRRO_EL0") && !ir.contains("thread_local"));
///     assert!(!ir.contains("@df.context.slow") && !ir.contains("icmp eq ptr %c, null"));
///     assert!(ir.contains("@dartforge_context_slot = external dso_local global i64"));
/// }
/// ```
pub(crate) fn context_in_tsd(attribute: &str, single_image: bool) -> String {
    let preemption = if single_image { "dso_local " } else { "" };
    format!(
        "\n@dartforge_context_slot = external {preemption}global i64, align 8\n\
         define internal ptr @df.context() nounwind willreturn memory(none){attribute} {{\n\
         \x20 %o = load i64, ptr @dartforge_context_slot, align 8, !invariant.load !{{}}\n\
         \x20 {MACOS_ARM64_TSD_READ}\n\
         \x20 %b = and i64 %t, -8\n\
         \x20 %a = add i64 %b, %o\n\
         \x20 %p = inttoptr i64 %a to ptr\n\
         \x20 %c = load ptr, ptr %p, align 8, !invariant.load !{{}}\n\
         \x20 ret ptr %c\n\
         }}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_this_machine_left_in_its_turn_is_removed() {
        let root = tempfile::tempdir().unwrap();
        let machine = crate::cache::machine().expect("the name of this machine");
        let other = "0123456789abcdef";
        assert_ne!(machine, other);
        let (key, old) = ("a1".repeat(16), "b2".repeat(16));
        let left = [
            name_in_turn(&key, &machine, 7),
            name_in_turn(&old, &machine, 8),
        ];
        let mut kept = [
            key.clone(),
            format!("{key}.tmp.7"),
            name_in_turn(&key, other, 7),
            name_in_turn("notes", &machine, 7),
            format!("{}.old", name_in_turn(&key, &machine, 7)),
        ];
        for name in left.iter().chain(&kept) {
            std::fs::create_dir(root.path().join(name)).unwrap();
            std::fs::write(root.path().join(name).join("part.o"), "").unwrap();
        }
        remove_unfinished(root.path(), &machine);
        let entries = std::fs::read_dir(root.path()).unwrap();
        let mut names: Vec<_> = entries
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        kept.sort();
        assert_eq!(names, kept);
        for name in &names {
            assert!(root.path().join(name).join("part.o").is_file());
        }
    }

    /// With debug info the attribute goes before the `!dbg` attachment,
    /// which LLVM only accepts after the attributes.
    #[test]
    fn attribute_before_debug_attachment() {
        let ir = "define i64 @f(i64 %x) !dbg !3 {\n  ret i64 %x\n}\n";
        assert_eq!(
            with_nounwind(ir),
            "define i64 @f(i64 %x) nounwind !dbg !3 {\n  ret i64 %x\n}\n"
        );
    }

    /// The overlay exists, replaces the four files and points to files
    /// that exist.
    #[test]
    fn overlay_loads() {
        crate::sdk_tests();
        let sdk = load_native_sdk(crate::sdk_tests()).unwrap();
        // 26 with `mirrors_patch.dart` (the `reflectClass` of the builders
        // runner, corpus/native/45); 29 with `double.dart`, `integers.dart`
        // and `convert_patch.dart` (JSON, docs/NATIVO-PLANO.md); 30 with
        // `convert/json.dart` (writing in UTF-8, §13.2); 31 with
        // `record_patch.dart` (N218).
        assert_eq!(sdk.replacements.len(), 31);
        for b in source_libraries(crate::sdk_tests()) {
            assert!(sdk.library(b).is_some(), "dart:{b} outside the layout");
        }
    }

    #[test]
    fn developer_lowers_post_event_and_selects_service_metadata_by_profile() {
        use crate::hir::Instruction;
        use dartforge_elements::model::LibraryId;
        use dartforge_types::table::{CoreTypes, TypeTable};

        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(|| {
                let (program, interner) = load_source_libraries(crate::sdk_tests(), None).unwrap();
                let index = program
                    .libraries
                    .iter()
                    .position(|l| l.uri == "dart:developer")
                    .unwrap();
                let lib = LibraryId(index as u32);
                let mut table = TypeTable::new();
                let core = CoreTypes::init(&mut table, &program, &interner);
                let (mut outline, _) =
                    dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
                let (bodies, _) = dartforge_types::infer_library_bodies(
                    &program,
                    &interner,
                    &mut table,
                    &core,
                    &mut outline,
                    &[lib],
                );
                let te = crate::erasure::compute(&program, &outline, &mut table);
                let mut ctx = crate::context::Context::new(
                    &program, &interner, &table, &core, &outline, &bodies,
                )
                .with_source_sdk()
                .only_the_library(lib);
                ctx.te = te;
                for product in [false, true] {
                    ctx.product = product;
                    let module = crate::lower::lower_program(&ctx);
                    assert!(module.errors.is_empty(), "{:?}", module.errors);
                    for (member, native) in [
                        ("postEvent", None),
                        ("registerExtension", Some("Developer_lookupExtension")),
                        ("registerExtension", Some("Developer_registerExtension")),
                        ("getIsolateId", Some("Developer_getIsolateIdFromSendPort")),
                        ("getIsolateID", Some("Developer_getIsolateIdFromSendPort")),
                    ] {
                        let function = module.functions.iter().find(|f| f.name == member).unwrap();
                        assert!(
                            !module.rejected.iter().any(|(s, _)| s == &function.symbol),
                            "{:?}",
                            module.rejected
                        );
                        if let Some(native) = native {
                            let symbol = crate::natives::symbol(native);
                            let calls_native =
                                function.blocks.iter().flat_map(|b| &b.instructions).any(
                                    |(_, inst, _)| {
                                        matches!(inst, Instruction::CallRuntime { name, .. }
                                    if name == &symbol)
                                    },
                                );
                            assert_eq!(calls_native, !product, "{member}: {native}");
                        }
                    }
                }
            })
            .unwrap()
            .join()
            .unwrap();
    }

    /// The 5a measurement (docs/NATIVO-PLANO.md §7.4): prints, per library,
    /// the functions and the inference diagnostics of the bodies. Slow (infers the
    /// whole SDK); runs separately:
    /// `cargo test -p dartforge-emit-native measure_source_library_inference -- --ignored --nocapture`.
    #[test]
    #[ignore = "measurement; runs separately"]
    fn measure_source_library_inference() {
        crate::sdk_tests();
        let table = std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(|| measure_sdk_inference(crate::sdk_tests()).unwrap())
            .unwrap()
            .join()
            .unwrap();
        let mut total = 0;
        for b in &table {
            println!(
                "{:<18} functions {:>5}  diagnostics {:>5}",
                b.library,
                b.functions,
                b.diagnostics.len()
            );
            total += b.diagnostics.len();
            let mut by_code: std::collections::BTreeMap<String, usize> =
                std::collections::BTreeMap::new();
            for d in &b.diagnostics {
                let key: String = d.split(':').next().unwrap_or(d).chars().take(60).collect();
                *by_code.entry(key).or_default() += 1;
            }
            let mut v: Vec<_> = by_code.into_iter().collect();
            v.sort_by_key(|entry| std::cmp::Reverse(entry.1));
            for (c, n) in v.iter().take(8) {
                println!("    {n:>5}  {c}");
            }
        }
        println!("total diagnostics: {total}");
    }

    /// P5c: emits the source SDK modules and shows, per library, the
    /// IR size and the rejected members (by reason). With
    /// `DARTFORGE_SDK_COMPILE=1`, compiles and installs the objects in the cache.
    /// `cargo test -p dartforge-emit-native emit_the_sdk -- --ignored --nocapture`.
    #[test]
    #[ignore = "measurement; runs separately"]
    fn emit_the_sdk() {
        crate::sdk_tests();
        let t = std::time::Instant::now();
        let libs = std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(|| emit_sdk_libraries(crate::sdk_tests(), false).unwrap())
            .unwrap()
            .join()
            .unwrap();
        let image_owners: Vec<_> = libs
            .iter()
            .filter(|library| {
                library
                    .ir
                    .contains("  call void @dartforge_register_image(")
            })
            .map(|library| library.uri.as_str())
            .collect();
        assert_eq!(
            image_owners,
            libs.iter()
                .map(|library| library.uri.as_str())
                .collect::<Vec<_>>(),
            "public per-library emission retains standalone registration"
        );
        assert_eq!(
            libs.iter()
                .map(|library| registration_symbol(&library.uri))
                .collect::<Vec<_>>(),
            source_libraries(crate::sdk_tests())
                .iter()
                .map(|library| registration_symbol(&format!("dart:{library}")))
                .collect::<Vec<_>>()
        );
        println!("emission: {:?}", t.elapsed());
        let mut reasons: std::collections::BTreeMap<String, usize> = Default::default();
        let mut total = 0;
        for l in &libs {
            println!(
                "{:<18} IR {:>9} bytes  rejected {:>5}",
                l.uri,
                l.ir.len(),
                l.rejected.len()
            );
            total += l.rejected.len();
            for (_, m) in &l.rejected {
                *reasons.entry(m.chars().take(100).collect()).or_default() += 1;
            }
        }
        println!("rejected: {total}");
        let mut v: Vec<_> = reasons.into_iter().collect();
        v.sort_by_key(|entry| std::cmp::Reverse(entry.1));
        for (m, n) in v.iter().take(60) {
            println!("{n:>5}  {m}");
        }
        if let Ok(dir) = std::env::var("DARTFORGE_SDK_IR_DIR") {
            let sources = source_libraries(crate::sdk_tests());
            for (b, l) in sources.iter().zip(&libs) {
                std::fs::write(Path::new(&dir).join(format!("{b}.ll")), &l.ir).unwrap();
                let r: String = l
                    .rejected
                    .iter()
                    .map(|(s, m)| format!("{s}\t{m}\n"))
                    .collect();
                std::fs::write(Path::new(&dir).join(format!("{b}.recusados.tsv")), r).unwrap();
            }
        }
        if std::env::var("DARTFORGE_SDK_COMPILE").is_ok_and(|v| v == "1") {
            let clang = crate::driver::NativeDriverOptions::default().clang;
            let s = compiled_sdk(crate::sdk_tests(), &clang).unwrap();
            println!("dll: {:?} (frio: {:?})", s.dll, s.cold);
        }
    }

    /// Compiles and runs `DARTFORGE_PROGRAM` with the source SDK (P5c):
    /// `cargo test -p dartforge-emit-native compile_with_source_sdk -- --ignored --nocapture`.
    #[test]
    #[ignore = "manual; runs separately"]
    fn compile_with_source_sdk() {
        let Ok(p) = std::env::var("DARTFORGE_PROGRAM") else {
            return;
        };
        let entry = PathBuf::from(p);
        let exit = entry.with_extension("exe");
        let r = std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(move || {
                let optimize = std::env::var("DARTFORGE_OPTIMIZE").is_ok_and(|v| v == "1");
                let options = crate::CompileOptions {
                    contracts: crate::contracts::ContractMode::Verify,
                    sdk: Some(crate::sdk_tests()),
                    packages: None,
                    timings: true,
                    optimize,
                    defines: Vec::new(),
                    language_version: None,
                    experiments: Vec::new(),
                    debug: false,
                    generator: None,
                    cpu: None,
                };
                crate::compile(&entry, &exit, &options).map(|_| exit)
            })
            .unwrap()
            .join()
            .unwrap();
        match r {
            Ok(exe) => {
                let o = std::process::Command::new(&exe).output().unwrap();
                println!(
                    "--- code {:?}\n--- stdout\n{}--- stderr\n{}",
                    o.status.code(),
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                );
            }
            Err(e) => println!("ERROR: {e}"),
        }
    }

    /// Production profile with the source SDK: ONE self-contained executable. The
    /// `.exe` is copied alone into an empty folder and runs without any DartForge
    /// DLL (docs/NATIVO-PLANO.md §7.9).
    #[test]
    #[ignore = "compiles the source SDK (slow when cold); runs in CI"]
    fn production_is_a_self_contained_executable() {
        // The installed SDK (in CI, that of `DART_HOME`); without it, the test is only
        // skipped outside CI — in CI, absence is a failure, not an empty success.
        let sdk_dir = crate::sdk_tests().to_path_buf();
        if !sdk_dir.join("libraries.json").is_file() {
            assert!(
                std::env::var_os("CI").is_none(),
                "Dart SDK missing in CI ({})",
                sdk_dir.display()
            );
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join("main.dart");
        std::fs::write(&entry, "void main() {\n  print('oi');\n  print([1, 2, 3].map((x) => x * 2).toList());\n  print({'a': 1});\n}\n").unwrap();
        let exe = dir.path().join(crate::target::executable_name("prog"));
        let (e2, x2) = (entry.clone(), exe.clone());
        let r = std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(move || {
                let options = crate::CompileOptions {
                    contracts: crate::contracts::ContractMode::Verify,
                    sdk: Some(&sdk_dir),
                    packages: None,
                    timings: false,
                    optimize: true,
                    defines: Vec::new(),
                    language_version: None,
                    experiments: Vec::new(),
                    debug: false,
                    generator: None,
                    cpu: None,
                };
                crate::compile_with(&e2, &x2, &options)
            })
            .unwrap()
            .join()
            .unwrap();
        r.expect("compile in production");
        let alone = tempfile::tempdir().unwrap();
        let copy_inst = alone.path().join(crate::target::executable_name("prog"));
        std::fs::copy(&exe, &copy_inst).unwrap();
        let only_one: Vec<_> = std::fs::read_dir(alone.path()).unwrap().collect();
        assert_eq!(only_one.len(), 1, "the folder has only the executable");
        let o = std::process::Command::new(&copy_inst)
            .current_dir(alone.path())
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "code {:?}; stderr: {}",
            o.status.code(),
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"),
            "oi\n[2, 4, 6]\n{a: 1}\n"
        );
    }

    /// The code absence test (docs/NATIVO-PODA-DE-TABELAS.md §4, scriptc's
    /// `deadstrip.test.ts`): `corpus/native/81_poda_de_tabelas.dart`
    /// has an instantiated class with members that nothing uses. In the production
    /// executable (the link map) no symbol of them remains — neither the
    /// body nor the `$c`/`$tc`/`$g`/`$s`/`$tearm` entries —, the entries of the
    /// used ones remain, and the output is the VM's.
    #[test]
    #[ignore = "compiles the source SDK (slow when cold); runs in CI"]
    fn pruning_removes_unused_members() {
        let sdk_dir = crate::sdk_tests().to_path_buf();
        if !sdk_dir.join("libraries.json").is_file() {
            assert!(
                std::env::var_os("CI").is_none(),
                "Dart SDK missing in CI ({})",
                sdk_dir.display()
            );
            return;
        }
        let entry = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../corpus/native/81_poda_de_tabelas.dart");
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join(crate::target::executable_name("poda"));
        crate::linker::request_link_maps();
        let (e2, x2) = (entry.clone(), exe.clone());
        std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(move || {
                let options = crate::CompileOptions {
                    contracts: crate::contracts::ContractMode::Verify,
                    sdk: Some(&sdk_dir),
                    packages: None,
                    timings: false,
                    optimize: true,
                    defines: Vec::new(),
                    language_version: None,
                    experiments: Vec::new(),
                    debug: false,
                    generator: None,
                    cpu: None,
                };
                crate::compile_with(&e2, &x2, &options)
            })
            .unwrap()
            .join()
            .unwrap()
            .expect("compile in production");
        let map = std::fs::read_to_string(exe.with_extension("map")).expect("the link map");
        let remained: Vec<&str> = map.lines().filter(|l| l.contains("naoUsadoPoda")).collect();
        assert!(
            remained.is_empty(),
            "unused members in the executable:\n{}",
            remained.join("\n")
        );
        // The entries of the used ones, one of each form (the setter `x=` has the
        // `=` escaped; the static tear-off is `$tearm`, the dynamic one goes
        // through `$g`).
        let used_set = [
            "Poda.usadoDinamicoPoda$c",
            "PodaFilha.usadoDinamicoPoda$c",
            "lidoPorGetterPoda$g",
            "gravadoPorSetterPoda$3d$s",
            "tearoffUsadoPoda$tearm",
            "tearoffDinamicoPoda$g",
            "genericoUsadoPoda$c",
        ];
        for used in used_set {
            assert!(map.contains(used), "{used} outside the link map");
        }
        let o = std::process::Command::new(&exe).output().unwrap();
        assert!(
            o.status.success(),
            "code {:?}; stderr: {}",
            o.status.code(),
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n"),
            "7\n13\n13\n7\n101\nt\nPoda(3, 9)\n4\n102\n13\n7\nnsm Symbol(\"qualquerCoisaPoda\") [1, 2] 1\nNoSuchMethodError\n"
        );
    }

    /// The P5c measurement: how many source SDK members the lowering lowers.
    /// `cargo test -p dartforge-emit-native measure_source_library_lowering -- --ignored --nocapture`.
    #[test]
    #[ignore = "measurement; runs separately"]
    fn measure_source_library_lowering() {
        crate::sdk_tests();
        // Without replacing the panic hook of the process: a silent hook
        // here (as it was) silenced the panic of ALL the tests that run together
        // — in the macOS job, `production_is_a_self_contained_executable` and
        // `pruning_removes_unused_members` failed without any message. The
        // lowering panics caught by `catch_unwind` only make noise.
        let members = std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(|| measure_sdk_lowering(crate::sdk_tests()).unwrap())
            .unwrap()
            .join()
            .unwrap();
        let mut by_lib: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
        let mut by_construct: std::collections::BTreeMap<String, (usize, usize)> =
            Default::default();
        for m in &members {
            let e = by_lib.entry(&m.library).or_default();
            e.0 += 1;
            if m.diagnostics.is_empty() {
                e.1 += 1;
            }
            let mut seen_set = std::collections::BTreeSet::new();
            for d in &m.diagnostics {
                let d = d.strip_prefix(crate::UNSUPPORTED_PREFIX).unwrap_or(d);
                let key: String = d
                    .rsplit_once(" (")
                    .map_or(d, |(a, _)| a)
                    .chars()
                    .take(90)
                    .collect();
                let c = by_construct.entry(key.clone()).or_default();
                c.1 += 1;
                if seen_set.insert(key) {
                    c.0 += 1;
                }
            }
        }
        for (l, (n, ok)) in &by_lib {
            println!("{l:<20} membros {n:>5}  baixados {ok:>5}");
        }
        let mut v: Vec<_> = by_construct.into_iter().collect();
        v.sort_by_key(|entry| std::cmp::Reverse(entry.1.0));
        for (c, (members, occ)) in v.iter().take(80) {
            println!("{members:>5} {occ:>6}  {c}");
        }
        if let Ok(file) = std::env::var("DARTFORGE_MEASURE_OUTPUT") {
            let mut t = String::new();
            for m in &members {
                t.push_str(&format!(
                    "{}\t{}\t{}\n",
                    m.library,
                    m.symbol,
                    m.diagnostics.join(" | ")
                ));
            }
            std::fs::write(file, t).unwrap();
        }
    }
}

#[cfg(test)]
mod selected_source_cache_tests {
    use super::*;

    fn policy_keys(directory: &Path) -> serde_json::Value {
        let lib = directory.join("lib");
        let overlay = directory.join("overlay");
        std::fs::create_dir_all(lib.join("core")).unwrap();
        std::fs::create_dir_all(&overlay).unwrap();
        std::fs::write(
            lib.join("libraries.json"),
            r#"{"vm":{"libraries":{"core":{"uri":"core/core.dart"}}}}"#,
        )
        .unwrap();
        std::fs::write(lib.join("core/core.dart"), "library dart.core;").unwrap();
        std::fs::write(
            overlay.join("libraries.json"),
            r#"{"dartforge_native":{"base":"vm","replaces":{}}}"#,
        )
        .unwrap();
        serde_json::json!({
            "source": sdk_key_with_overlay(&lib, &overlay, "test-clang", &[], None).unwrap(),
            "production": compiled_sdk_key_with_overlay(&lib, &overlay, "test-clang", SdkProfile::Production, crate::DartFlags::PRODUCTION, None).unwrap(),
            "development": compiled_sdk_key_with_overlay(&lib, &overlay, "test-clang", SdkProfile::Development, crate::DartFlags::DEVELOPMENT, None).unwrap(),
        })
    }

    #[test]
    fn sdk_keys_follow_rooting_policy_but_ignore_program_only_controls() {
        const OUTPUT: &str = "DARTFORGE_TEST_ROOT_POLICY_OUTPUT";
        const ROOT: &str = "DARTFORGE_TEST_ROOT_POLICY_ROOT";
        const TARGET: &str = "DARTFORGE_TEST_ROOT_POLICY_TARGET";
        if let Some(output) = std::env::var_os(OUTPUT) {
            use crate::hir::{
                BasicBlock, BlockId, Function, Instruction, Module, Operand, Terminator, Type,
                ValueId,
            };
            let target =
                crate::target::NativeTarget::parse(&std::env::var(TARGET).unwrap()).unwrap();
            crate::target::select(target).unwrap();
            let directory = PathBuf::from(std::env::var_os(ROOT).unwrap());
            let mut keys = policy_keys(&directory);
            let mut module = Module::new();
            module.sdk_library = true;
            module.arc_memory = crate::target::arc_memory().unwrap();
            module.functions.push(Function {
                symbol: "sdk_policy_probe".into(),
                name: "probe".into(),
                params: vec![(ValueId(0), "argument".into(), Type::Ref)],
                return_ty: Type::Void,
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![(
                        ValueId(1),
                        Instruction::CallStatic {
                            symbol: "df.dart$3acore.consume".into(),
                            args: vec![Operand::Val(ValueId(0))],
                            ret_ty: Type::Void,
                        },
                        Type::Void,
                    )],
                    terminator: Terminator::Return(None),
                }],
                debug_info: None,
            });
            let ir = crate::llvm::LlvmEmitter::new(&module)
                .with_outlined_helpers(crate::llvm::out_of_line_helpers(true, true))
                .emit_all();
            let body = ir
                .split("define void @sdk_policy_probe(")
                .nth(1)
                .expect("probe body")
                .split("\n}\n")
                .next()
                .unwrap();
            keys["probe_body"] = body.into();
            assert!(!crate::llvm::roots_in_callee(true, false));
            assert!(!crate::llvm::roots_in_callee(false, true));
            std::fs::write(output, serde_json::to_vec(&keys).unwrap()).unwrap();
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let controls = [
            "DARTFORGE_ROOTS_IN_CALLEE",
            "DARTFORGE_OUTLINED_HELPERS",
            "DARTFORGE_FIELDS_BY_CALL",
            "DARTFORGE_PRIMITIVE_CLAMP",
        ];
        for target in ["linux-arm64", "macos-arm64", "windows-x64"] {
            for arc in [false, true] {
                for control in controls {
                    let mut keys = Vec::new();
                    for (index, mode) in [None, Some("0"), Some("1")].into_iter().enumerate() {
                        let output = directory
                            .path()
                            .join(format!("{target}-{arc}-{control}-{index}"));
                        let mut command =
                            std::process::Command::new(std::env::current_exe().unwrap());
                        command.args(["--exact", "sdk_module::selected_source_cache_tests::sdk_keys_follow_rooting_policy_but_ignore_program_only_controls", "--nocapture"])
                        .env(OUTPUT, &output).env(ROOT, directory.path()).env(TARGET, target)
                        .env_remove("DARTFORGE_OPTIMIZE_HIR").env_remove("DARTFORGE_PACK_RELR").env_remove("DARTFORGE_MEMORY");
                        if arc {
                            command.env("DARTFORGE_MEMORY", "arc");
                        }
                        for name in controls {
                            command.env_remove(name);
                        }
                        if let Some(mode) = mode {
                            command.env(control, mode);
                        }
                        let result = command.output().unwrap();
                        assert!(
                            result.status.success(),
                            "{}{}",
                            String::from_utf8_lossy(&result.stdout),
                            String::from_utf8_lossy(&result.stderr)
                        );
                        keys.push(
                            serde_json::from_slice::<serde_json::Value>(
                                &std::fs::read(output).unwrap(),
                            )
                            .unwrap(),
                        );
                    }
                    println!(
                        "{}",
                        serde_json::json!({"target":target,"arc_memory":arc,"control":control,"keys":keys})
                    );
                    assert_eq!(keys[0], keys[1]);
                    assert_eq!(keys[0]["source"], keys[2]["source"]);
                    if control == "DARTFORGE_ROOTS_IN_CALLEE" && !arc {
                        assert_ne!(keys[0]["probe_body"], keys[2]["probe_body"]);
                        for profile in ["production", "development"] {
                            assert_ne!(
                                keys[0][profile], keys[2][profile],
                                "{target}, {control}, {profile}"
                            );
                        }
                    } else {
                        assert_eq!(
                            keys[0], keys[2],
                            "{target}, {control}: SDK emission ignores program-only controls"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn hir_policy_separates_both_sdk_profiles_without_changing_source_keys() {
        const OUTPUT: &str = "DARTFORGE_TEST_HIR_POLICY_OUTPUT";
        const ROOT: &str = "DARTFORGE_TEST_HIR_POLICY_ROOT";
        const TARGET: &str = "DARTFORGE_TEST_HIR_POLICY_TARGET";
        if let Some(output) = std::env::var_os(OUTPUT) {
            let target =
                crate::target::NativeTarget::parse(&std::env::var(TARGET).unwrap()).unwrap();
            crate::target::select(target).unwrap();
            let directory = PathBuf::from(std::env::var_os(ROOT).unwrap());
            std::fs::write(
                output,
                serde_json::to_vec(&policy_keys(&directory)).unwrap(),
            )
            .unwrap();
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        for target in ["linux-arm64", "macos-arm64", "windows-x64"] {
            for packed in [false, true] {
                let mut keys = Vec::new();
                for (index, mode) in [None, Some("1"), Some("0")].into_iter().enumerate() {
                    let output = directory.path().join(format!("{target}-{packed}-{index}"));
                    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
                    command.args(["--exact", "sdk_module::selected_source_cache_tests::hir_policy_separates_both_sdk_profiles_without_changing_source_keys", "--nocapture"])
                        .env(OUTPUT, &output).env(ROOT, directory.path()).env(TARGET, target)
                        .env_remove("DARTFORGE_OPTIMIZE_HIR").env_remove("DARTFORGE_PACK_RELR");
                    if let Some(mode) = mode {
                        command.env("DARTFORGE_OPTIMIZE_HIR", mode);
                    }
                    if packed {
                        command.env("DARTFORGE_PACK_RELR", "1");
                    }
                    let result = command.output().unwrap();
                    assert!(
                        result.status.success(),
                        "{}{}",
                        String::from_utf8_lossy(&result.stdout),
                        String::from_utf8_lossy(&result.stderr)
                    );
                    keys.push(
                        serde_json::from_slice::<serde_json::Value>(
                            &std::fs::read(output).unwrap(),
                        )
                        .unwrap(),
                    );
                }
                println!(
                    "{}",
                    serde_json::json!({"target":target,"packed":packed,"keys":keys})
                );
                assert_eq!(keys[0], keys[1]);
                assert_eq!(keys[0]["source"], keys[2]["source"]);
                for profile in ["production", "development"] {
                    assert_ne!(
                        keys[0][profile], keys[2][profile],
                        "{target}, packed={packed}, {profile}"
                    );
                }
            }
        }
    }
    #[test]
    fn relr_link_policy_changes_only_the_linux_shared_sdk_key() {
        const OUTPUT: &str = "DARTFORGE_TEST_RELR_KEY_OUTPUT";
        const TARGET: &str = "DARTFORGE_TEST_RELR_KEY_TARGET";
        const ROOT: &str = "DARTFORGE_TEST_RELR_KEY_ROOT";
        if let Some(output) = std::env::var_os(OUTPUT) {
            let target =
                crate::target::NativeTarget::parse(&std::env::var(TARGET).unwrap()).unwrap();
            crate::target::select(target).unwrap();
            let directory = PathBuf::from(std::env::var_os(ROOT).unwrap());
            let keys = policy_keys(&directory);
            std::fs::write(output, serde_json::to_vec(&keys).unwrap()).unwrap();
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let mut keys = Vec::new();
        for (index, (target, mode)) in [
            ("linux-arm64", None),
            ("linux-arm64", Some("0")),
            ("linux-arm64", Some("1")),
            ("macos-arm64", None),
            ("macos-arm64", Some("1")),
        ]
        .into_iter()
        .enumerate()
        {
            let output = directory.path().join(index.to_string());
            let mut command = std::process::Command::new(std::env::current_exe().unwrap());
            command.args(["--exact", "sdk_module::selected_source_cache_tests::relr_link_policy_changes_only_the_linux_shared_sdk_key", "--nocapture"])
                .env(OUTPUT, &output).env(TARGET, target).env(ROOT, directory.path()).env_remove("DARTFORGE_PACK_RELR");
            if let Some(mode) = mode {
                command.env("DARTFORGE_PACK_RELR", mode);
            }
            let result = command.output().unwrap();
            assert!(
                result.status.success(),
                "{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            keys.push(
                serde_json::from_slice::<serde_json::Value>(&std::fs::read(output).unwrap())
                    .unwrap(),
            );
        }
        assert_eq!(keys[0], keys[1]);
        assert_eq!(keys[0]["source"], keys[2]["source"]);
        assert_eq!(keys[0]["production"], keys[2]["production"]);
        assert_ne!(keys[0]["development"], keys[2]["development"]);
        assert_eq!(keys[3], keys[4]);
    }

    #[test]
    fn environment_selects_external_sources_and_separates_sdk_namespaces() {
        let directory = tempfile::tempdir().unwrap();
        let lib = directory.path().join("sdk/lib");
        let overlay = directory.path().join("overlay");
        std::fs::create_dir_all(lib.join("core")).unwrap();
        std::fs::create_dir_all(lib.join("mirrors")).unwrap();
        std::fs::create_dir_all(&overlay).unwrap();
        std::fs::write(lib.join("libraries.json"), r#"{"vm":{"libraries":{"core":{"uri":"core/core.dart"},"mirrors":{"uri":"mirrors/mirrors.dart"}}}}"#).unwrap();
        std::fs::write(
            overlay.join("libraries.json"),
            r#"{"dartforge_native":{"base":"vm"}}"#,
        )
        .unwrap();
        std::fs::write(lib.join("core/core.dart"), "library dart.core; import '../../../fallback.dart' if (dart.library.mirrors) '../../../selected.dart';").unwrap();
        std::fs::write(lib.join("mirrors/mirrors.dart"), "library dart.mirrors;").unwrap();
        let fallback = directory.path().join("fallback.dart");
        let selected = directory.path().join("selected.dart");
        std::fs::write(&fallback, "library fallback; const value = 1;").unwrap();
        std::fs::write(&selected, "library selected; const value = 1;").unwrap();
        let layout = SdkLayout::load_with_overlay(&lib, &overlay, OVERLAY_TARGET).unwrap();
        let jit = CompilationEnvironment::new(
            EnvironmentTarget::NativeJit,
            &layout,
            false,
            &["flag=first".into()],
        )
        .unwrap();
        let aot = CompilationEnvironment::new(
            EnvironmentTarget::NativeAot,
            &layout,
            true,
            &["flag=first".into()],
        )
        .unwrap();
        let key = |env: &CompilationEnvironment| {
            compiled_sdk_key_with_overlay(
                &lib,
                &overlay,
                "test-clang",
                SdkProfile::Development,
                crate::DartFlags::DEVELOPMENT,
                Some(env),
            )
            .unwrap()
        };
        let initial_jit = key(&jit);
        let initial_aot = key(&aot);
        assert_ne!(initial_jit, initial_aot);
        std::fs::write(&selected, "library selected; const value = 2;").unwrap();
        assert_ne!(initial_jit, key(&jit));
        assert_eq!(initial_aot, key(&aot));
        std::fs::write(&selected, "library selected; const value = 1;").unwrap();
        assert_eq!(initial_jit, key(&jit));
        std::fs::write(&fallback, "library fallback; const value = 2;").unwrap();
        assert_eq!(initial_jit, key(&jit));
        assert_ne!(initial_aot, key(&aot));
        let changed = CompilationEnvironment::new(
            EnvironmentTarget::NativeJit,
            &layout,
            false,
            &["flag=second".into()],
        )
        .unwrap();
        assert_ne!(key(&jit), key(&changed));
    }

    #[test]
    fn external_replacement_and_logical_parts_change_sdk_key() {
        let directory = tempfile::tempdir().unwrap();
        let lib = directory.path().join("sdk/lib");
        let overlay = directory.path().join("overlay");
        std::fs::create_dir_all(lib.join("core")).unwrap();
        std::fs::create_dir_all(&overlay).unwrap();
        std::fs::write(
            lib.join("libraries.json"),
            r#"{"vm":{"libraries":{"core":{"uri":"core/core.dart"}}}}"#,
        )
        .unwrap();
        std::fs::write(
            lib.join("core/core.dart"),
            "library dart.core; part 'helper.dart';",
        )
        .unwrap();
        std::fs::write(
            lib.join("core/helper.dart"),
            "part of dart.core; const value = 1;",
        )
        .unwrap();
        let replacement = directory.path().join("external-core.dart");
        let original = "library dart.core; part 'helper.dart'; const marker = 1;";
        std::fs::write(&replacement, original).unwrap();
        std::fs::write(overlay.join("libraries.json"),
            r#"{"dartforge_native":{"base":"vm","replaces":{"core/core.dart":"../external-core.dart"}}}"#).unwrap();
        let key = || sdk_key_with_overlay(&lib, &overlay, "test-clang", &[], None).unwrap();
        let baseline = key();
        std::fs::write(&replacement, original.replace("marker = 1", "marker = 2")).unwrap();
        assert_ne!(baseline, key());
        std::fs::write(&replacement, original).unwrap();
        assert_eq!(baseline, key());
        // A replacement's part resolves beside core/core.dart, not external-core.dart.
        std::fs::write(
            lib.join("core/helper.dart"),
            "part of dart.core; const value = 2;",
        )
        .unwrap();
        assert_ne!(baseline, key());
        std::fs::write(
            lib.join("core/helper.dart"),
            "part of dart.core; const value = 1;",
        )
        .unwrap();
        assert_eq!(baseline, key());
        std::fs::remove_file(&replacement).unwrap();
        assert!(sdk_key_with_overlay(&lib, &overlay, "test-clang", &[], None).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn generated_entry_temp_alias_does_not_contaminate_sdk_key() {
        let directory = tempfile::tempdir().unwrap();
        let actual = directory.path().join("actual temp directory");
        let alias = directory.path().join("temp alias");
        std::fs::create_dir(&actual).unwrap();
        std::os::unix::fs::symlink(&actual, &alias).unwrap();
        // Isolate the temp-directory environment from concurrently running
        // tests. The existing fixture checks key equality after restoring the
        // exact SDK bytes, across multiple generated entry filenames.
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "sdk_module::selected_source_cache_tests::external_replacement_and_logical_parts_change_sdk_key", "--nocapture"])
            .env("TMPDIR", &alias).env("TMP", &alias).env("TEMP", &alias)
            .output().unwrap();
        assert!(
            result.status.success(),
            "aliased temp SDK key failed: {}\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    #[test]
    fn selected_library_outside_historical_directory_list_changes_sdk_key() {
        let directory = tempfile::tempdir().unwrap();
        let lib = directory.path().join("sdk/lib");
        let overlay = directory.path().join("overlay");
        std::fs::create_dir_all(lib.join("ffi")).unwrap();
        std::fs::create_dir_all(&overlay).unwrap();
        std::fs::write(
            lib.join("libraries.json"),
            r#"{"vm":{"libraries":{"ffi":{"uri":"ffi/ffi.dart"}}}}"#,
        )
        .unwrap();
        std::fs::write(
            overlay.join("libraries.json"),
            r#"{"dartforge_native":{"base":"vm"}}"#,
        )
        .unwrap();
        std::fs::write(
            lib.join("ffi/ffi.dart"),
            "library dart.ffi; const value = 1;",
        )
        .unwrap();
        let original = sdk_key_with_overlay(&lib, &overlay, "test-clang", &[], None).unwrap();
        std::fs::write(
            lib.join("ffi/ffi.dart"),
            "library dart.ffi; const value = 2;",
        )
        .unwrap();
        assert_ne!(
            original,
            sdk_key_with_overlay(&lib, &overlay, "test-clang", &[], None).unwrap()
        );
    }
    #[test]
    fn external_original_entry_and_patch_track_selected_parts() {
        let directory = tempfile::tempdir().unwrap();
        let lib = directory.path().join("lib");
        let overlay = directory.path().join("overlay");
        let external = directory.path().join("external");
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::create_dir_all(&overlay).unwrap();
        std::fs::create_dir_all(&external).unwrap();
        std::fs::write(lib.join("libraries.json"),
            r#"{"vm":{"libraries":{"core":{"uri":"../external/core.dart","patches":"../external/patch.dart"}}}}"#).unwrap();
        std::fs::write(overlay.join("libraries.json"),
            r#"{"dartforge_native":{"base":"vm","replaces":{"../external/nested.dart":"../selected-nested.dart"}}}"#).unwrap();
        std::fs::write(
            external.join("core.dart"),
            "library dart.core; part 'helper.dart';",
        )
        .unwrap();
        std::fs::write(
            external.join("helper.dart"),
            "part of dart.core; const x = 1;",
        )
        .unwrap();
        std::fs::write(
            external.join("patch.dart"),
            "part 'nested.dart'; const patchValue = 1;",
        )
        .unwrap();
        std::fs::write(
            external.join("nested.dart"),
            "part of dart.core; const y = 1;",
        )
        .unwrap();
        let nested = directory.path().join("selected-nested.dart");
        std::fs::write(&nested, "part of dart.core; const y = 2;").unwrap();
        let key = || sdk_key_with_overlay(&lib, &overlay, "test-clang", &[], None).unwrap();
        let baseline = key();
        for (path, original, changed) in [
            (
                external.join("helper.dart"),
                "part of dart.core; const x = 1;",
                "part of dart.core; const x = 3;",
            ),
            (
                nested.clone(),
                "part of dart.core; const y = 2;",
                "part of dart.core; const y = 4;",
            ),
        ] {
            std::fs::write(&path, changed).unwrap();
            assert_ne!(baseline, key());
            std::fs::write(&path, original).unwrap();
            assert_eq!(baseline, key());
        }
        std::fs::remove_file(external.join("helper.dart")).unwrap();
        assert!(sdk_key_with_overlay(&lib, &overlay, "test-clang", &[], None).is_err());
    }

    #[test]
    fn installed_native_sdk_selected_closure_is_accepted() {
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(|| {
                let key = sdk_key(crate::sdk_tests(), "test-clang", &[], None).unwrap();
                assert_eq!(key.len(), 32);
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
