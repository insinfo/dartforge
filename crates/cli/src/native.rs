//! Commands of the native backend (ORCv2 JIT, AOT, ABI), behind the `native` feature.
//!
//! The JavaScript path does not depend on LLVM: without the feature, the
//! commands exist but explain how to enable them. This keeps `llvm-sys` out of
//! the CLI's default build (it was what cost minutes and required `LLVM-C.dll`).
#![cfg_attr(not(feature = "native"), allow(unused))]
use crate::failure;
use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

type Outcome = Result<(), Box<dyn Error>>;

#[cfg(not(feature = "native"))]
fn disabled(command: &str) -> Outcome {
    Err(format!("`dartforge {command}` requires the native backend: build with `cargo build -p dartforge-cli --features native` (set DARTFORGE_CLANG to LLVM 22)").into())
}

#[cfg(not(feature = "native"))]
pub fn abi_info(_args: &[OsString]) -> Outcome {
    disabled("abi-info")
}
#[cfg(not(feature = "native"))]
pub fn aot(_args: &[OsString]) -> Outcome {
    disabled("aot")
}
#[cfg(not(feature = "native"))]
pub fn run_compile_native(_args: &[OsString]) -> Outcome {
    disabled("compile-native")
}
#[cfg(not(feature = "native"))]
pub fn run_compile_wasm(_args: &[OsString]) -> Outcome {
    disabled("compile-wasm")
}

#[cfg(feature = "native")]
pub fn abi_info(args: &[OsString]) -> Outcome {
    use dartforge_abi::{NativeType, Target};
    if args.len() != 2 {
        return Err("usage: dartforge abi-info <windows-x64|linux-x64|wasm32>".into());
    }
    let target = match args[1].to_str() {
        Some("windows-x64") => Target::WindowsX64,
        Some("linux-x64") => Target::LinuxX64,
        Some("wasm32") => Target::Wasm32,
        _ => return Err("unknown ABI profile".into()),
    };
    let layouts: Vec<_> = [NativeType::Int32, NativeType::Int64, NativeType::Double, NativeType::Pointer]
            .iter().map(|ty| {
                let (size, alignment) = ty.layout(target).expect("scalar type");
                serde_json::json!({"native_type":format!("{ty:?}"),"llvm":ty.llvm(),"size":size,"alignment":alignment})
            }).collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "schema_version":1,"triple":target.triple(),"pointer_bits":target.pointer_bits(),
            "native_type_layouts":layouts,"profile_supports_dynamic_libraries":target.supports_dynamic_libraries(),
            "ffi_execution_implemented":false,"native_static_scalar_bindings_implemented":true,"wasm_emission_implemented":false,
            "note":"Full FFI still pending. Host AOT accepts @Native Int32/Int64/Void with explicitly linked objects; it does not load libraries dynamically. Cross AOT uses --target and --target-bundle; abi-info profiles only describe FFI layouts."
        }))?
    );
    Ok(())
}

#[cfg(feature = "native")]
/// `--exceptions check|tables`: the exception model of the generated code
/// (docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md §13). The emitter reads it from the
/// `DARTFORGE_EXCEPTIONS` variable (`dartforge_emit_native::target::table_exceptions`),
/// which is also part of the compiled SDK's key — the program and the SDK
/// always come out in the same model; the option only sets it, for this process.
#[allow(unsafe_code)]
fn set_exception_model(value: &str) -> Result<(), String> {
    if value != "check" && value != "tables" {
        return Err(format!(
            "--exceptions={value}: the exception models are `check` and `tables`"
        ));
    }
    // SAFETY: the CLI is still reading the options, on the main thread, before
    // creating the compilation thread: no other thread reads the environment.
    unsafe { std::env::set_var("DARTFORGE_EXCEPTIONS", value) };
    Ok(())
}

#[cfg(feature = "native")]
/// `--memory tracing|arc`: the memory policy of the generated code
/// (docs/ARC-CICLOS-ESPECIFICACAO.md §18.1 and §24; docs/ARC-IMPLEMENTACAO.md).
/// Like [`set_exception_model`]: the emitter reads `DARTFORGE_MEMORY`, which
/// is part of the compiled SDK's key.
#[allow(unsafe_code)]
pub(crate) fn set_memory_policy(value: &str) -> Result<(), String> {
    if value != "tracing" && value != "arc" {
        return Err(format!(
            "--memory={value}: the memory policies are `tracing` and `arc`"
        ));
    }
    // SAFETY: the CLI is still reading the options, on the main thread, before
    // creating the compilation thread: no other thread reads the environment.
    unsafe { std::env::set_var("DARTFORGE_MEMORY", value) };
    Ok(())
}

#[cfg(feature = "native")]
/// Select the PE subsystem before compilation starts; the CLI default ignores
/// an inherited linker policy, just like the memory policy.
#[allow(unsafe_code)]
fn set_subsystem(value: &str) -> Result<(), String> {
    use dartforge_emit_native::linker_windows::Subsystem;
    let subsystem = Subsystem::from_name(value)?;
    if subsystem == Subsystem::Gui && !cfg!(windows) {
        return Err("--subsystem=gui is only supported on Windows".into());
    }
    // SAFETY: options are parsed on the main thread before the compilation thread
    // is created, and no other CLI thread reads the environment yet.
    unsafe { std::env::set_var("DARTFORGE_SUBSYSTEM", value) };
    Ok(())
}

#[cfg(feature = "native")]
/// `--roots shadow|maps`: where the collector's roots live in the generated
/// code (docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md §14.8). Like
/// [`set_exception_model`]: the emitter reads `DARTFORGE_ROOTS`.
#[allow(unsafe_code)]
fn set_roots_mode(value: &str) -> Result<(), String> {
    if value != "shadow" && value != "maps" {
        return Err(format!(
            "--roots={value}: the root modes are `shadow` and `maps`"
        ));
    }
    // SAFETY: the CLI is still reading the options, on the main thread, before
    // creating the compilation thread: no other thread reads the environment.
    unsafe { std::env::set_var("DARTFORGE_ROOTS", value) };
    Ok(())
}

#[cfg(feature = "native")]
/// `--stack-trace symbolic|none`: the stack trace in the VM's format
/// (docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md §13.14): `symbolic` emits the
/// address → (function, line, column) table and the `StackTrace` comes out
/// with the Dart frames; `none` (the default) emits no table. Like
/// [`set_exception_model`]: the emitter reads `DARTFORGE_STACK_TRACE`.
#[allow(unsafe_code)]
fn set_stack_trace(value: &str) -> Result<(), String> {
    if value != "symbolic" && value != "none" {
        return Err(format!(
            "--stack-trace={value}: the stack traces are `symbolic` and `none`"
        ));
    }
    // SAFETY: the CLI is still reading the options, on the main thread, before
    // creating the compilation thread: no other thread reads the environment.
    unsafe { std::env::set_var("DARTFORGE_STACK_TRACE", value) };
    Ok(())
}

#[cfg(feature = "native")]
/// The asserts and `dart.vm.product` of the compiled program
/// (`dartforge_emit_native::DartFlags`). `--optimize` is the profile of
/// `dart compile exe`: asserts off (unless `--enable-asserts`) and
/// `dart.vm.product` true; without it, the profile of the corpus oracle
/// `dart run --enable-asserts` (asserts on, `dart.vm.product` false), which the
/// differential harness keeps. `run` and `reload` have their own default,
/// `DartFlags::RUN` (`jit.rs`).
fn dart_flags(optimize: bool, enable_asserts: bool) -> dartforge_emit_native::DartFlags {
    use dartforge_emit_native::DartFlags;
    if optimize {
        DartFlags {
            enable_asserts,
            ..DartFlags::PRODUCTION
        }
    } else {
        DartFlags::DEVELOPMENT
    }
}

#[cfg(feature = "native")]
/// `dartforge aot <input.dart> <output.exe>` — production AOT.
///
/// This command used to call `dartforge_compiler::compile_path_llvm_*`, from
/// the old track (`lexer`/`parser`/`hir`/`llvm`), which is no longer a
/// dependency of the CLI: the crate left `Cargo.toml` and the command stopped
/// compiling with the `native` feature. The live native compiler is
/// `emit_native` (frontend -> elements/types -> its own HIR -> LLVM IR ->
/// Clang), the same as `compile-native`; `aot` becomes its production alias,
/// so that there is a single native track instead of two measuring different
/// things.
///
/// The `--merge-identical-functions` and `--link-object` options belonged to
/// the old track and have no equivalent here; they are rejected explicitly
/// instead of accepted and ignored, because silently not doing what the flag
/// says is worse than not having the flag.
pub fn aot(args: &[OsString]) -> Outcome {
    let (input, output, build) = aot_arguments(&args[1..]).map_err(failure::usage)?;
    compile(input, output, build)
}

#[cfg(feature = "native")]
fn aot_arguments(args: &[OsString]) -> Result<(PathBuf, PathBuf, Build), Box<dyn Error>> {
    let usage = "usage: dartforge aot <input.dart> <output.exe> [--optimize] [--enable-asserts] [--debug] [--timings] [--cpu x86-64|x86-64-v2|x86-64-v3|x86-64-v4|native] [--exceptions check|tables] [--memory tracing|arc] [--subsystem console|gui] [--dartforge-contracts verify|ignore] [--stack-trace symbolic|none] [--sdk <lib>] [--packages <package_config.json>] [-Dname=value] [--language-version x.y] [--enable-experiment=a,b]
  --target <triple> --target-bundle <directory>  cross compilation (see export-target)
  --optimize        production: asserts off and dart.vm.product true (dart compile exe)
  --enable-asserts  keeps the asserts on with --optimize (dart compile exe --enable-asserts)";
    let mut build = Build::new()?;
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.to_str() {
            Some(option) if option.starts_with('-') => {
                if option == "--merge-identical-functions" || option == "--link-object" {
                    return Err(format!(
                        "{option} belonged to the old track and does not exist in the current native compiler"
                    )
                    .into());
                }
                build.read(option, &mut rest, usage)?;
            }
            _ if paths.len() < 2 => paths.push(PathBuf::from(a)),
            _ => return Err(usage.into()),
        }
    }
    match <[PathBuf; 2]>::try_from(paths) {
        Ok([input, output]) => Ok((input, output, build)),
        Err(_) => Err(usage.into()),
    }
}

/// How the native compiler makes a program, as the options of `aot`, `compile-native`
/// and `compile-wasm` ask.
#[cfg(feature = "native")]
struct Build {
    contracts: dartforge_emit_native::contracts::ContractMode,
    sdk: Option<PathBuf>,
    packages: Option<PathBuf>,
    cpu: Option<dartforge_emit_native::generator::Cpu>,
    timings: bool,
    optimize: bool,
    enable_asserts: bool,
    debug: bool,
    language: dartforge_elements::sdk::LanguageOptions,
}

#[cfg(feature = "native")]
impl Build {
    /// The values without options. The CLI option selects ARC and the subsystem: an
    /// inherited environment does not change the default.
    fn new() -> Result<Build, String> {
        set_memory_policy("tracing")?;
        set_subsystem("console")?;
        Ok(Build {
            contracts: dartforge_emit_native::contracts::ContractMode::Verify,
            sdk: None,
            packages: None,
            cpu: None,
            timings: false,
            optimize: false,
            enable_asserts: false,
            debug: false,
            language: dartforge_elements::sdk::LanguageOptions::default(),
        })
    }

    /// Reads `option`, whose value may be the next one of `rest`.
    fn read(
        &mut self,
        option: &str,
        rest: &mut std::slice::Iter<'_, OsString>,
        usage: &str,
    ) -> Result<(), Box<dyn Error>> {
        match option {
            "--help" | "-h" => return Err(failure::help(usage)),
            "--optimize" => self.optimize = true,
            "--enable-asserts" => self.enable_asserts = true,
            "--debug" => self.debug = true,
            "--timings" => self.timings = true,
            "--sdk" => self.sdk = Some(rest.next().ok_or("--sdk requires a path")?.into()),
            "--packages" => {
                self.packages = Some(rest.next().ok_or("--packages requires a path")?.into());
            }
            _ if option.starts_with("--packages=") => {
                self.packages = Some(option["--packages=".len()..].into());
            }
            "--cpu" => {
                let name = rest
                    .next()
                    .and_then(|v| v.to_str())
                    .ok_or("--cpu requires the CPU name")?;
                self.cpu = Some(dartforge_emit_native::generator::Cpu::from_name(name)?);
            }
            "--language-version" | "--enable-experiment" | "--define" | "-D" => {
                let value = rest.next().and_then(|v| v.to_str()).ok_or(usage)?;
                (self.language).read_option(option, &mut std::iter::once(value))?;
            }
            _ if option.starts_with("--language-version=")
                || option.starts_with("--enable-experiment=")
                || option.starts_with("--define=")
                || option.starts_with("-D") =>
            {
                (self.language).read_option(option, &mut std::iter::empty::<&str>())?;
            }
            _ => return self.setting(option, rest),
        }
        Ok(())
    }

    /// Reads a `--name value` or `--name=value` that chooses between two values.
    fn setting(
        &mut self,
        option: &str,
        rest: &mut std::slice::Iter<'_, OsString>,
    ) -> Result<(), Box<dyn Error>> {
        let (name, inline) = match option.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (option, None),
        };
        let values = match name {
            "--memory" => "tracing or arc",
            "--dartforge-contracts" => "verify or ignore",
            "--subsystem" => "console or gui",
            "--roots" => "shadow or maps",
            "--exceptions" => "check or tables",
            "--stack-trace" => "symbolic or none",
            _ => return Err(failure::unknown_option(option)),
        };
        let value = match inline {
            Some(value) => value,
            None => (rest.next().and_then(|v| v.to_str()))
                .ok_or_else(|| format!("{name} requires {values}"))?,
        };
        match name {
            "--memory" => set_memory_policy(value)?,
            "--subsystem" => set_subsystem(value)?,
            "--roots" => set_roots_mode(value)?,
            "--exceptions" => set_exception_model(value)?,
            "--stack-trace" => set_stack_trace(value)?,
            _ => {
                self.contracts = dartforge_emit_native::contracts::ContractMode::from_name(value)?;
            }
        }
        Ok(())
    }

    fn flags(&self) -> dartforge_emit_native::DartFlags {
        dart_flags(self.optimize, self.enable_asserts)
    }

    /// Runs `emit` over `input` with these options and the project's build engine, if it
    /// uses builders (DF-BUILD-009). On a thread with a large stack: the lowering
    /// recurses over the AST, and real programs overflow the 8 MiB of the main thread.
    fn run<R: Send + 'static>(
        self,
        input: PathBuf,
        aborted: &'static str,
        emit: impl FnOnce(
            &Path,
            &dartforge_emit_native::CompileOptions<'_>,
        ) -> Result<R, dartforge_emit_native::error::EmitError>
        + Send
        + 'static,
    ) -> Result<R, Box<dyn Error>> {
        std::thread::Builder::new()
            .stack_size(1 << 30)
            .spawn(move || {
                crate::engine::with_generator(&input, self.packages.as_deref(), |generator| {
                    let options = dartforge_emit_native::CompileOptions {
                        contracts: self.contracts,
                        sdk: self.sdk.as_deref(),
                        packages: self.packages.as_deref(),
                        timings: self.timings,
                        optimize: self.optimize,
                        defines: self.language.defines.clone(),
                        language_version: self.language.current_version,
                        experiments: self.language.experiments.clone(),
                        debug: self.debug,
                        generator,
                        cpu: self.cpu,
                    };
                    emit(&input, &options)
                })
            })
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|_| aborted)?
            .map_err(|e| failure::with_code(e.compile_code(), e))
    }
}

/// Makes the executable or the module `output`.
#[cfg(feature = "native")]
fn compile(input: PathBuf, output: PathBuf, build: Build) -> Outcome {
    let flags = build.flags();
    build.run(
        input,
        "the native compilation aborted",
        move |input, options| {
            dartforge_emit_native::compile_with_flags(input, &output, options, flags)
        },
    )?;
    Ok(())
}

#[cfg(feature = "native")]
pub fn run_compile_native(args: &[OsString]) -> Outcome {
    let usage = "usage: dartforge compile-native <input.dart> -o <output.exe> [--sdk <lib>] [--packages <package_config.json>] [--timings] [--optimize] [--enable-asserts] [--debug] [--cpu <cpu>] [--exceptions check|tables] [--memory tracing|arc] [--subsystem console|gui] [--dartforge-contracts verify|ignore] [--stack-trace symbolic|none] [-Dname=value] [--language-version x.y] [--enable-experiment=a,b]
       dartforge compile-native <input.dart> --emit-ir -o <output.ll> [--digest] [...]
       dartforge compile-native <input.dart> --digest [...]
  --target <triple> --target-bundle <directory>  cross compilation (see export-target)
  --optimize  production: asserts off and dart.vm.product true, as `dart compile exe`;
             without it, asserts on and dart.vm.product false, as `dart run --enable-asserts`
  --enable-asserts  keeps the asserts on with --optimize
  --debug  line tables for the native debugger (gdb, lldb, Visual Studio)
  --cpu      target CPU: x86-64 (the baseline, SSE2), x86-64-v2, x86-64-v3, x86-64-v4 or native
             (the executable only runs on machines that have it)
  --roots   where the collector's roots live: shadow (the default: each function's
             root frame) or maps (LLVM stack maps, Windows x86-64 only)
  --exceptions exception model of the generated code: check (the default: the pending
             exception checked after each call) or tables (table-based unwinding,
             Windows x86-64 only; docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md)
  --stack-trace   the StackTrace: none (the default: today's fixed text) or symbolic (the
             Dart frames in the VM's format, `#0      f (url:line:column)`, through
             the address table the executable carries; §13.14)
  --dartforge-contracts verify (default) or ignore: known requests require proof; ignore produces no certificate
  --subsystem console (default) or gui: Windows PE subsystem, set by the linker
             (gui starts without allocating a console; Windows only)
  --emit-ir  writes the LLVM IR to -o, without Clang or linking
  --digest   prints `<32-digit hash>  <bytes>` of the LLVM IR (the same digest
             as `dartforge-differential determinism --native`), without Clang";
    let command = NativeCommand::read(args, usage).map_err(failure::usage)?;
    command.run()
}

/// The arguments of `compile-native` and of `compile-wasm`.
#[cfg(feature = "native")]
struct NativeCommand {
    input: PathBuf,
    /// The executable; with `emit_ir`, the IR.
    out: Option<PathBuf>,
    emit_ir: bool,
    digest: bool,
    build: Build,
}

#[cfg(feature = "native")]
impl NativeCommand {
    fn read(args: &[OsString], usage: &str) -> Result<NativeCommand, Box<dyn Error>> {
        let mut build = Build::new()?;
        let mut input: Option<PathBuf> = None;
        let mut out: Option<PathBuf> = None;
        let mut emit_ir = false;
        let mut digest = false;
        let mut rest = args.iter();
        while let Some(a) = rest.next() {
            match a.to_str() {
                Some("-o") => out = Some(rest.next().ok_or(usage)?.into()),
                Some("--emit-ir") => emit_ir = true,
                Some("--digest") => digest = true,
                Some(option) if option.starts_with('-') => build.read(option, &mut rest, usage)?,
                _ if input.is_none() => input = Some(PathBuf::from(a)),
                _ => return Err(usage.into()),
            }
        }
        if out.is_none() && (emit_ir || !digest) {
            return Err(usage.into());
        }
        Ok(NativeCommand {
            input: input.ok_or(usage)?,
            out,
            emit_ir,
            digest,
            build,
        })
    }

    fn run(self) -> Outcome {
        match self.out {
            Some(out) if !self.emit_ir && !self.digest => compile(self.input, out, self.build),
            out => emit_native_ir(
                self.input,
                out.filter(|_| self.emit_ir),
                self.digest,
                self.build,
            ),
        }
    }
}

/// The options of `compile-native` that only mean something for a native
/// executable, refused by `compile-wasm` instead of ignored.
#[cfg(feature = "native")]
const NATIVE_ONLY_OPTIONS: [&str; 5] = [
    "--cpu",
    "--memory",
    "--roots",
    "--stack-trace",
    "--subsystem",
];

#[cfg(feature = "native")]
/// `dartforge compile-wasm <input.dart> -o <module.wasm>`: the AOT compilation of a
/// Dart program to a `wasm32-linear` WebAssembly module (docs/PLANO-WASM-MVP.md),
/// the counterpart of `dart compile wasm`. The destination was selected before
/// (`select_destination`); the pipeline is `compile-native`'s, without the
/// options of a native executable.
pub fn run_compile_wasm(args: &[OsString]) -> Outcome {
    let usage = "usage: dartforge compile-wasm <input.dart> -o <module.wasm> [--optimize] [--enable-asserts] [--debug] [--timings] [--exceptions check|tables] [--sdk <lib>] [--packages <package_config.json>] [--dartforge-contracts verify|ignore] [-Dname=value] [--language-version x.y] [--enable-experiment=a,b]
       dartforge compile-wasm <input.dart> --emit-ir -o <output.ll> [--digest] [...]
  WebAssembly over a 32-bit linear memory with DartForge's own collector, no
  WasmGC (the wasm32-linear profile); the module runs in browsers and in
  dartforge-wasm-run through host ABI v1 (docs/WASM-HOST-ABI-V1.md).
  --optimize    production: asserts off and dart.vm.product true, as `dart compile wasm`
  --exceptions  check: the caller tests a pending exception after each call;
                tables (the default): native Wasm exceptions (exnref, try_table/throw)";
    for a in args {
        let text = a.to_string_lossy();
        let key = text.split_once('=').map_or(&*text, |(k, _)| k);
        if NATIVE_ONLY_OPTIONS.contains(&key) {
            let text =
                format!("{key} configures a native executable and does not apply to compile-wasm");
            return Err(failure::usage(text.into()));
        }
    }
    // `dart compile wasm` compiles for production: asserts off and
    // `dart.vm.product` true unless `--enable-asserts`; the module links its SDK
    // statically, through the production pipeline, in every case.
    let mut command = NativeCommand::read(args, usage).map_err(failure::usage)?;
    command.build.optimize = true;
    command.run()
}

#[cfg(feature = "native")]
/// Writes to `out` the IR of the executable, and prints its digest when asked: the same
/// generated sources, without linking. Production IR includes static literals and
/// per-call helpers; link-time pruning still belongs to executable compilation.
fn emit_native_ir(input: PathBuf, out: Option<PathBuf>, digest: bool, build: Build) -> Outcome {
    let (flags, timings) = (build.flags(), build.timings);
    let ir = build.run(
        input,
        "the LLVM IR emission aborted",
        move |input, options| dartforge_emit_native::emit_ir_with_flags(input, options, flags),
    )?;
    if timings {
        eprintln!("--- Native Emission Timings ---");
        ir.print_times();
    }
    if let Some(out) = out {
        fs::write(&out, &ir.text).map_err(|e| format!("failed to write {}: {e}", out.display()))?;
        let mut report = ir.contracts.json().clone();
        report["artifact"] = serde_json::json!({
            "kind": "llvm_ir", "path": out.display().to_string(),
            "ir_digest": dartforge_emit_native::summary::IrSummary::of(&ir.text).hex(),
        });
        let manifest = dartforge_emit_native::contracts::manifest_path(&out);
        fs::write(&manifest, serde_json::to_vec_pretty(&report)?)
            .map_err(|e| format!("failed to write {}: {e}", manifest.display()))?;
    }
    if digest {
        let r = dartforge_emit_native::summary::IrSummary::of(&ir.text);
        println!("{}  {}", r.hex(), r.bytes);
    }
    Ok(())
}

/// Remove destination flags before the per-command option parser. Selection is
/// process-wide and happens before compiler workers or target-dependent caches.
#[cfg(feature = "native")]
pub fn select_destination(args: &mut Vec<OsString>) -> Outcome {
    use dartforge_emit_native::target;
    let as_dart = ["aot", "compile-native", "compile-wasm", "run", "reload"];
    let as_dart = (args.first()).is_some_and(|a| as_dart.iter().any(|command| a == command));
    if cfg!(windows)
        && !cfg!(target_arch = "x86_64")
        && args.first().is_some_and(|a| {
            a == "aot"
                || a == "compile-native"
                || a == "run"
                || a == "reload"
                || a == "pack"
                || a == "export-target"
        })
    {
        return Err("the native Windows compiler/runtime currently requires x64; build DartForge with --target x86_64-pc-windows-msvc (runs on Windows ARM64 through x64 compatibility)".into());
    }
    let (target, bundle) =
        destination(args).map_err(|e| if as_dart { failure::usage(e) } else { e })?;
    if let Some(bundle) = bundle {
        dartforge_emit_native::cross::select_bundle(&bundle, target)?;
    }
    target::select(target)?;
    Ok(())
}

/// The target of `args` and its bundle, whose flags leave `args`.
#[cfg(feature = "native")]
fn destination(
    args: &mut Vec<OsString>,
) -> Result<(dartforge_emit_native::target::NativeTarget, Option<PathBuf>), Box<dyn Error>> {
    use dartforge_emit_native::target::NativeTarget;
    let allowed = args
        .first()
        .is_some_and(|a| a == "aot" || a == "compile-native");
    let wasm = args.first().is_some_and(|a| a == "compile-wasm");
    let mut target = None;
    let mut bundle = None;
    let mut index = 1;
    while index < args.len() {
        if args[index] == "--" {
            break;
        }
        let text = args[index].to_str().unwrap_or("");
        let (key, inline) = text
            .split_once('=')
            .map_or((text, None), |(k, v)| (k, Some(v.to_string())));
        if key != "--target" && key != "--target-bundle" {
            index += 1;
            continue;
        }
        if wasm {
            return Err(
                "compile-wasm always targets wasm32; --target and --target-bundle do not apply"
                    .into(),
            );
        }
        if !allowed {
            return Err("--target and --target-bundle are only valid for aot and compile-native; JIT runs on its host".into());
        }
        let key = key.to_string();
        args.remove(index);
        let value = match inline {
            Some(value) => OsString::from(value),
            None if index < args.len() => args.remove(index),
            None => return Err(format!("{key} requires a value").into()),
        };
        if key == "--target" {
            if target.is_some() {
                return Err("--target specified twice".into());
            }
            target = Some(NativeTarget::parse(
                value.to_str().ok_or("target must be UTF-8")?,
            )?);
        } else {
            if bundle.is_some() {
                return Err("--target-bundle specified twice".into());
            }
            bundle = Some(PathBuf::from(value));
        }
    }
    if target.is_some_and(NativeTarget::is_wasm) {
        return Err("WebAssembly modules are compiled with `dartforge compile-wasm`".into());
    }
    let target = if wasm {
        NativeTarget::Wasm32
    } else {
        target.unwrap_or_else(NativeTarget::host)
    };
    Ok((target, bundle))
}
