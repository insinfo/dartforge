//! `dartforge run` and `dartforge reload`: the development profile of the
//! native backend, through the ORCv2 JIT (`crates/jit`), behind the `jit` feature.
//!
//! The feature is separate from `native` because it links `dartforge` to the
//! LLVM of the full distribution (on Windows, to `LLVM-C.dll`: without it the
//! executable does not start, not even for `compile-js`; on Linux and macOS,
//! statically or to the package's `libLLVM`). Whoever only wants AOT does not
//! pay for it.
//!
//! Both commands consume the **same** LLVM IR that `dartforge aot` hands to
//! Clang (`dartforge_emit_native::emit_ir`). See `docs/JIT.md`.
#![cfg_attr(not(feature = "jit"), allow(unused))]
use crate::failure;
use std::error::Error;
use std::path::{Path, PathBuf};

type Outcome = Result<(), Box<dyn Error>>;

/// Keep explicit application options outside the CLI option parser.
#[cfg(any(feature = "jit", test))]
fn split_program_arguments(args: &[std::ffi::OsString]) -> (&[std::ffi::OsString], Vec<String>) {
    match args.iter().position(|argument| argument == "--") {
        Some(separator) => (
            &args[..separator],
            args[separator + 1..]
                .iter()
                .map(|argument| argument.to_string_lossy().into_owned())
                .collect(),
        ),
        None => (args, Vec::new()),
    }
}

/// Watch sibling source directories belonging to the entry's own package.
#[cfg(any(feature = "jit", test))]
fn reload_source_root(input: &Path) -> &Path {
    let directory = input
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    directory
        .ancestors()
        .find(|path| path.join("pubspec.yaml").is_file())
        .unwrap_or(directory)
}

/// Use the loader's selection for runtime `package:` resource resolution too.
#[cfg(any(feature = "jit", test))]
fn runtime_package_config(
    input: &Path,
    packages: Option<&Path>,
) -> Result<Option<PathBuf>, std::io::Error> {
    packages
        .map(Path::to_path_buf)
        .or_else(|| dartforge_elements::config::PackageConfig::discover(input))
        .map(|path| {
            // Match PackageConfig::load: relative rootUri values use the parent in the
            // text of the path, not the target of a link.
            let path = dartforge_elements::config::lexical_absolute(&path);
            if !std::fs::metadata(&path)?.is_file() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "The package configuration must be a file",
                ));
            }
            Ok(path)
        })
        .transpose()
}

#[cfg(feature = "jit")]
use dartforge_emit_native::error::EmitError;

/// The failure of a program that does not run, with the exit code of `dart run`.
#[cfg(feature = "jit")]
fn not_run(error: EmitError) -> Box<dyn Error> {
    failure::with_code(error.run_code(), error)
}

#[cfg(feature = "jit")]
fn publish_package_config(input: &Path, packages: Option<&Path>) -> Result<(), std::io::Error> {
    let selected = runtime_package_config(input, packages)?;
    dartforge_jit::set_package_config(selected.as_deref());
    Ok(())
}

/// `--enable-asserts` / `--no-enable-asserts`, as in `dart run`: the value
/// asked for, or `None` when `option` is another one.
#[cfg(any(feature = "jit", test))]
fn asserts_option(option: &str) -> Option<bool> {
    match option {
        "--enable-asserts" => Some(true),
        "--no-enable-asserts" => Some(false),
        _ => None,
    }
}

/// The flags of `run` and `reload`: `dart run`'s (asserts off), or
/// `dart run --enable-asserts`'. `dart.vm.product` is false in both.
#[cfg(feature = "jit")]
fn jit_flags(enable_asserts: Option<bool>) -> dartforge_emit_native::DartFlags {
    dartforge_emit_native::DartFlags {
        enable_asserts: enable_asserts.unwrap_or(false),
        ..dartforge_emit_native::DartFlags::RUN
    }
}

#[cfg(not(feature = "jit"))]
fn disabled(command: &str) -> Outcome {
    Err(format!(
        "`dartforge {command}` requires the JIT: build with `cargo build -p dartforge-cli --features jit` \
         (needs the full LLVM 22.1.8 distribution; on Windows, with LLVM-C.dll on the PATH; see docs/JIT.md)"
    )
    .into())
}
#[cfg(not(feature = "jit"))]
pub fn run(_args: &[std::ffi::OsString]) -> Outcome {
    disabled("run")
}
#[cfg(not(feature = "jit"))]
pub fn reload(_args: &[std::ffi::OsString]) -> Outcome {
    disabled("reload")
}

/// Emits the IR of `input` on a large-stack thread, as `aot` does: the
/// lowering recurses over the AST.
#[cfg(feature = "jit")]
fn emit(
    input: &Path,
    sdk: Option<&Path>,
    packages: Option<&Path>,
    language: &dartforge_elements::sdk::LanguageOptions,
    flags: dartforge_emit_native::DartFlags,
) -> Result<dartforge_emit_native::EmittedIr, EmitError> {
    emit_generation(input, sdk, packages, language, flags, None, false)
}

/// [`emit`] of a generation of the program. In a `session` that gets edits, `previous` is
/// the IR of the live generation, whose static layout the new one extends.
#[cfg(feature = "jit")]
fn emit_generation(
    input: &Path,
    sdk: Option<&Path>,
    packages: Option<&Path>,
    language: &dartforge_elements::sdk::LanguageOptions,
    flags: dartforge_emit_native::DartFlags,
    previous: Option<std::sync::Arc<String>>,
    session: bool,
) -> Result<dartforge_emit_native::EmittedIr, EmitError> {
    let (input, sdk, packages) = (
        input.to_path_buf(),
        sdk.map(Path::to_path_buf),
        packages.map(Path::to_path_buf),
    );
    let language = language.clone();
    std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            // The project's build engine, if it uses builders (DF-BUILD-009):
            // each generation of the program redoes the generation of the sources.
            crate::engine::with_generator(&input, packages.as_deref(), |generator| {
                let options = dartforge_emit_native::CompileOptions {
                    contracts: dartforge_emit_native::contracts::ContractMode::Verify,
                    sdk: sdk.as_deref(),
                    packages: packages.as_deref(),
                    timings: false,
                    optimize: false,
                    defines: language.defines.clone(),
                    language_version: language.current_version,
                    experiments: language.experiments.clone(),
                    debug: false,
                    generator,
                    cpu: None,
                };
                let emit = if session {
                    dartforge_emit_native::emit_session_ir
                } else {
                    dartforge_emit_native::emit_reloadable_ir_with_flags
                };
                let previous = previous.as_deref().map(String::as_str);
                emit(&input, &options, previous, flags)
            })
        })
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "the IR emission aborted".to_string())?
}

/// The shared library of the source-built SDK that the IR imports:
/// `DARTFORGE_SDK_DLL` if set, otherwise the cached one (compiled now if
/// missing) for the same SDK selected for emission. `None` when the IR
/// does not use the source-built SDK.
#[cfg(feature = "jit")]
fn sdk_library(ir: &str, sdk: Option<&Path>) -> Result<Option<PathBuf>, String> {
    if !dartforge_jit::ir_uses_source_sdk(ir) {
        return Ok(None);
    }
    let environment = dartforge_emit_native::ir_environment(ir)?;
    let flags = dartforge_emit_native::ir_dart_flags(ir)?;
    if let Some(d) = std::env::var_os("DARTFORGE_SDK_DLL") {
        let dll = PathBuf::from(d);
        dartforge_abi::compilation_environment::validate_sdk_identity(
            &dll,
            dartforge_abi::compilation_environment::ir_identity(ir)?,
        )?;
        return Ok(Some(dll));
    }
    if environment.is_some() && flags.is_none() {
        return Err("this LLVM IR does not record SDK execution flags; re-emit the source or select its original SDK with DARTFORGE_SDK_DLL".into());
    }
    let directory = sdk
        .map(Path::to_path_buf)
        .map_or_else(dartforge_emit_native::dart_sdk, Ok)?;
    let clang = dartforge_emit_native::driver::NativeDriverOptions::default().clang;
    dartforge_emit_native::sdk_module::compiled_sdk_for(
        &directory,
        &clang,
        dartforge_emit_native::sdk_module::SdkProfile::Development,
        flags.unwrap_or(dartforge_emit_native::DartFlags::DEVELOPMENT),
        environment.as_ref(),
    )
    .map(|sdk| Some(sdk.dll))
}

/// What `run` runs.
#[cfg(feature = "jit")]
enum Runnable {
    Source(PathBuf),
    /// `--ir`: an IR emitted before.
    Ir(PathBuf),
}

/// The arguments of `run`.
#[cfg(feature = "jit")]
struct RunOptions {
    program: Runnable,
    sdk: Option<PathBuf>,
    packages: Option<PathBuf>,
    timings: bool,
    enable_asserts: Option<bool>,
    language: dartforge_elements::sdk::LanguageOptions,
    program_args: Vec<String>,
}

#[cfg(feature = "jit")]
impl RunOptions {
    fn read(args: &[std::ffi::OsString]) -> Result<RunOptions, Box<dyn Error>> {
        crate::native::set_memory_policy("tracing")?;
        let usage = "usage: dartforge run [--sdk <lib>] [--packages <package_config.json>] [--timings] [--enable-asserts] [--memory=tracing|arc] [-Dname=value] [--language-version x.y] [--enable-experiment=a,b] <input.dart> [--] [<main arguments>…]\n       dartforge run --ir <program.ll> [--timings] [--] [<main arguments>…]\n  --enable-asserts  runs the asserts (off by default, as in `dart run`)";
        let mut language = dartforge_elements::sdk::LanguageOptions::default();
        let mut input: Option<PathBuf> = None;
        let mut ready_ir: Option<PathBuf> = None;
        let mut sdk: Option<PathBuf> = None;
        let mut packages: Option<PathBuf> = None;
        let mut timings = false;
        let mut enable_asserts: Option<bool> = None;
        // As in `dart run`: the options before the program belong to dartforge;
        // what comes after it belongs to `main(List<String> args)`.
        let mut program_args: Vec<String> = Vec::new();
        let (cli_args, explicit_args) = split_program_arguments(args);
        let mut it = cli_args.iter();
        while let Some(a) = it.next() {
            if input.is_some() || ready_ir.is_some() {
                match a.to_str() {
                    Some("--timings") if program_args.is_empty() => timings = true,
                    _ => program_args.push(a.to_string_lossy().into_owned()),
                }
                continue;
            }
            match a.to_str() {
                Some("--ir") => ready_ir = Some(PathBuf::from(it.next().ok_or(usage)?)),
                Some("--sdk") => sdk = Some(PathBuf::from(it.next().ok_or(usage)?)),
                Some("--packages") => packages = Some(PathBuf::from(it.next().ok_or(usage)?)),
                Some(option) if option.starts_with("--packages=") => {
                    packages = Some(PathBuf::from(&option["--packages=".len()..]));
                }
                Some("--timings") => timings = true,
                Some(option) if asserts_option(option).is_some() => {
                    enable_asserts = asserts_option(option);
                }
                Some("--memory") => {
                    let value = it
                        .next()
                        .and_then(|v| v.to_str())
                        .ok_or("--memory requires tracing or arc")?;
                    crate::native::set_memory_policy(value)?;
                }
                Some(option) if option.starts_with("--memory=") => {
                    crate::native::set_memory_policy(&option["--memory=".len()..])?;
                }
                Some(
                    option @ ("--language-version" | "--enable-experiment" | "--define" | "-D"),
                ) => {
                    let value = it.next().and_then(|v| v.to_str()).ok_or(usage)?;
                    language.read_option(option, &mut std::iter::once(value))?;
                }
                Some(option)
                    if option.starts_with("--language-version=")
                        || option.starts_with("--enable-experiment=")
                        || option.starts_with("--define=")
                        || option.starts_with("-D") =>
                {
                    language.read_option(option, &mut std::iter::empty::<&str>())?;
                }
                Some("--help" | "-h") => return Err(failure::help(usage)),
                Some(option) if option.starts_with('-') => {
                    return Err(failure::unknown_option(option));
                }
                _ => input = Some(PathBuf::from(a)),
            }
        }
        if ready_ir.is_some() && !language.defines.is_empty() {
            return Err(
            "environment declarations are already encoded in LLVM IR; compile the source with -D"
                .into(),
        );
        }
        program_args.extend(explicit_args);
        let program = match (input, ready_ir) {
            (Some(input), None) => Runnable::Source(input),
            (None, Some(file)) => Runnable::Ir(file),
            _ => return Err(usage.into()),
        };
        Ok(RunOptions {
            program,
            sdk,
            packages,
            timings,
            enable_asserts,
            language,
            program_args,
        })
    }
}

/// `dartforge run [--sdk <lib>] [--packages <cfg>] [--timings] <input.dart>
/// [<main arguments>…]` or `dartforge run --ir <program.ll> [--timings]
/// [<arguments>…]`. What comes after the program belongs to `main(List<String>
/// args)`, as in `dart run`; a `--timings` right after the input still
/// belongs to dartforge (the old form).
///
/// Emits the IR and runs it in an ORCv2 session of **this** process, through
/// the path without trampolines (`dartforge_jit::run_ir`): calls are direct,
/// as in the AOT executable. The stdout is the program's, and so is the exit
/// code. The runtime ends the process with 255 in the same cases as AOT and
/// the VM.
///
/// The asserts are off unless `--enable-asserts` comes before the program, as in
/// `dart run`. An IR given with `--ir` already has its flags: the option may
/// only confirm them.
///
/// `--timings` writes to stderr, after the run, a JSON object with the
/// phases of the emission and of the JIT (`docs/JIT.md`, «Medição por fase»).
#[cfg(feature = "jit")]
pub fn run(args: &[std::ffi::OsString]) -> Outcome {
    let RunOptions {
        program,
        sdk,
        packages,
        timings,
        enable_asserts,
        language,
        program_args,
    } = RunOptions::read(args).map_err(failure::usage)?;
    dartforge_jit::set_arguments(program_args);
    let prepare_started = timings.then(std::time::Instant::now);
    let (ir, emission) = match program {
        Runnable::Source(input) => {
            let ir = emit(
                &input,
                sdk.as_deref(),
                packages.as_deref(),
                &language,
                jit_flags(enable_asserts),
            )
            .map_err(not_run)?;
            // After the emission, which says what is wrong with the packages.
            publish_package_config(&input, packages.as_deref())?;
            dartforge_jit::set_script(&input);
            let times = ir.times;
            (ir.text, Some(times))
        }
        Runnable::Ir(file) => {
            let ir = std::fs::read_to_string(&file)
                .map_err(|e| format!("could not read {}: {e}", file.display()))?;
            if let (Some(asked), Some(recorded)) =
                (enable_asserts, dartforge_emit_native::ir_dart_flags(&ir)?)
                && asked != recorded.enable_asserts
            {
                return Err(format!(
                    "{} was compiled with the asserts {}; compile the source again to change them",
                    file.display(),
                    if recorded.enable_asserts { "on" } else { "off" }
                )
                .into());
            }
            (ir, None)
        }
    };
    let prepare_ir = prepare_started.map(|started| started.elapsed());
    let sdk_started = timings.then(std::time::Instant::now);
    let sdk_dll = sdk_library(&ir, sdk.as_deref())?;
    let sdk_library = sdk_started.map(|started| started.elapsed());
    let report = dartforge_jit::run_ir_with(&ir, sdk_dll.as_deref())?;
    use std::io::Write;
    let _ = std::io::stdout().flush();
    if timings {
        let (major, minor, patch) = dartforge_jit::JitSession::llvm_version();
        let phase = |d: Option<std::time::Duration>| d.map_or(0, |d| d.as_nanos());
        eprintln!(
            "{{\"llvm\":\"{major}.{minor}.{patch}\",\"frontend_ns\":{},\"hir_ns\":{},\"llvm_ir_ns\":{},\"ir_bytes\":{},\
             \"session_ns\":{},\"parse_ir_ns\":{},\"add_module_ns\":{},\"lookup_ns\":{},\"execute_ns\":{},\"jit_total_ns\":{},\
             \"prepare_ir_ns\":{},\"sdk_library_ns\":{},\"module_total_ns\":{}}}",
            phase(emission.map(|t| t.frontend)),
            phase(emission.map(|t| t.hir)),
            phase(emission.map(|t| t.llvm_ir)),
            report.module.ir_bytes,
            report.session.as_nanos(),
            report.module.parse_ir.as_nanos(),
            report.module.add_module.as_nanos(),
            report.entry.lookup.as_nanos(),
            report.entry.execute.as_nanos(),
            report.total.as_nanos(),
            phase(prepare_ir),
            phase(sdk_library),
            report.module.total.as_nanos(),
        );
    }
    if report.entry.exit_code != 0 {
        std::process::exit(report.entry.exit_code);
    }
    Ok(())
}

/// The Dart sources under `root` and the package configuration used by the
/// loader, as they were when last looked at: a file that changes, appears,
/// disappears or is renamed is a change.
///
/// It is deliberately simple: R0 recompiles the whole program on every
/// change, so knowing **which** file changed is of no use yet. The root is
/// the entry's nearest package root (or its directory without a pubspec);
/// `.dart_tool`, `build` and hidden directories are
/// left out of the source scan. `package_config.json` is watched separately.
#[cfg(any(feature = "jit", test))]
#[derive(Default)]
struct Sources {
    /// In a stable order; the configuration is the last one.
    marks: Vec<(PathBuf, dartforge_elements::file_mark::FileMark)>,
    looked: bool,
}

#[cfg(any(feature = "jit", test))]
impl Sources {
    /// Looks at the disk again: whether something changed since the last look
    /// (the first one always finds a change).
    fn changed(&mut self, root: &Path, packages: Option<&Path>) -> bool {
        fn walk(dir: &Path, sources: &mut Vec<PathBuf>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for e in entries.flatten() {
                let name = e.file_name();
                let name = name.to_string_lossy();
                let Ok(kind) = e.file_type() else { continue };
                if kind.is_dir() {
                    if !name.starts_with('.') && name != "build" {
                        walk(&e.path(), sources);
                    }
                } else if kind.is_file() && name.ends_with(".dart") {
                    sources.push(e.path());
                }
            }
        }
        let mut paths = Vec::new();
        walk(root, &mut paths);
        paths.sort_unstable();
        paths.extend(
            packages
                .map(Path::to_path_buf)
                .or_else(|| dartforge_elements::config::PackageConfig::discover(root)),
        );
        let same = std::mem::replace(&mut self.looked, true)
            && self.marks.iter().map(|(p, _)| p).eq(&paths)
            && self.marks.iter_mut().all(|(p, mark)| mark.still(p));
        if !same {
            self.marks = paths
                .into_iter()
                .map(|p| {
                    let mark = dartforge_elements::file_mark::FileMark::read(&p);
                    (p, mark)
                })
                .collect();
        }
        !same
    }
}

/// Directory of the `reload` IR generations, removed on any exit that
/// unwinds (return, error through `?`, panic). `process::exit` does not
/// unwind: whoever exits that way removes it before, explicitly.
#[cfg(feature = "jit")]
struct GenerationsDir(PathBuf);
#[cfg(feature = "jit")]
impl Drop for GenerationsDir {
    /// Removes the whole directory; only this process writes to it (the name carries the pid).
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The arguments of `reload` before those of the program.
#[cfg(feature = "jit")]
struct ReloadOptions {
    input: PathBuf,
    sdk: Option<PathBuf>,
    packages: Option<PathBuf>,
    interval_ms: u64,
    once: bool,
    timings: bool,
    restart: bool,
    child: bool,
    supervisor: Option<u16>,
    language: dartforge_elements::sdk::LanguageOptions,
    flags: dartforge_emit_native::DartFlags,
}

#[cfg(feature = "jit")]
impl ReloadOptions {
    fn read(args: &[std::ffi::OsString]) -> Result<ReloadOptions, Box<dyn Error>> {
        crate::native::set_memory_policy("tracing")?;
        let usage = "usage: dartforge reload <input.dart> [--sdk <lib>] [--packages <package_config.json>] [--interval <ms>] [--once] [--timings] [--restart] [--enable-asserts] [--memory=tracing|arc] [-Dname=value] [--language-version x.y] [--enable-experiment=a,b] [-- <main arguments>…]\n  --enable-asserts  runs the asserts (off by default, as in `dart run`)";
        let mut input: Option<PathBuf> = None;
        let mut sdk: Option<PathBuf> = None;
        let mut packages: Option<PathBuf> = None;
        let mut interval_ms = 300u64;
        let mut once = false;
        let mut timings = false;
        let mut restart = false;
        let mut enable_asserts: Option<bool> = None;
        let mut child = false;
        let mut supervisor: Option<u16> = None;
        let mut language = dartforge_elements::sdk::LanguageOptions::default();
        let (cli_args, _) = split_program_arguments(args);
        let mut it = cli_args.iter();
        while let Some(a) = it.next() {
            match a.to_str() {
                Some("--sdk") => sdk = Some(PathBuf::from(it.next().ok_or(usage)?)),
                Some("--packages") => packages = Some(PathBuf::from(it.next().ok_or(usage)?)),
                Some(option) if option.starts_with("--packages=") => {
                    packages = Some(PathBuf::from(&option["--packages=".len()..]));
                }
                Some("--interval") => {
                    interval_ms = it
                        .next()
                        .and_then(|v| v.to_str())
                        .and_then(|v| v.parse().ok())
                        .filter(|v| (10..=10_000).contains(v))
                        .ok_or("--interval requires milliseconds between 10 and 10000")?;
                }
                Some("--once") => once = true,
                Some("--timings") => timings = true,
                Some(option) if asserts_option(option).is_some() => {
                    enable_asserts = asserts_option(option);
                }
                Some("--memory") => {
                    let value = it
                        .next()
                        .and_then(|v| v.to_str())
                        .ok_or("--memory requires tracing or arc")?;
                    crate::native::set_memory_policy(value)?;
                }
                Some(option) if option.starts_with("--memory=") => {
                    crate::native::set_memory_policy(&option["--memory=".len()..])?;
                }
                Some("--restart") => restart = true,
                // The old form of stateful hot reload, which is now the default.
                Some("--preserve-state") => {}
                Some("--child") => child = true,
                Some("--supervisor") => {
                    supervisor = Some(
                        it.next()
                            .and_then(|v| v.to_str())
                            .and_then(|v| v.parse().ok())
                            .ok_or(usage)?,
                    );
                }
                Some(
                    option @ ("--language-version" | "--enable-experiment" | "--define" | "-D"),
                ) => {
                    let value = it.next().and_then(|v| v.to_str()).ok_or(usage)?;
                    language.read_option(option, &mut std::iter::once(value))?;
                }
                Some(option)
                    if option.starts_with("--language-version=")
                        || option.starts_with("--enable-experiment=")
                        || option.starts_with("--define=")
                        || option.starts_with("-D") =>
                {
                    language.read_option(option, &mut std::iter::empty::<&str>())?;
                }
                Some("--help" | "-h") => return Err(failure::help(usage)),
                Some(option) if option.starts_with('-') => {
                    return Err(failure::unknown_option(option));
                }
                _ if input.is_none() => input = Some(PathBuf::from(a)),
                _ => return Err(usage.into()),
            }
        }
        let input = input.ok_or(usage)?;
        Ok(ReloadOptions {
            input,
            sdk,
            packages,
            interval_ms,
            once,
            timings,
            restart,
            child,
            supervisor,
            language,
            flags: jit_flags(enable_asserts),
        })
    }
}

/// `dartforge reload <input.dart> [--sdk] [--packages] [--interval <ms>] [--once] [--timings] [--restart]`
///
/// **Stateful hot reload (default).** The program runs on its own thread of
/// a `JitSession`; on each change to the `.dart` sources in the input's
/// directory, the program is recompiled and the new generation is published
/// at the main isolate's safepoint — between two event loop events —,
/// without running `main` again: heap, statics, timers, ports and
/// connections carry on, and the next event already calls the new code
/// (`dartforge_jit::LiveProgram`). If the program has already finished, the
/// new generation is published and `main` runs again on the same state.
///
/// An edit that does not compile brings nothing down: the diagnostic is shown
/// and the running generation carries on. An edit that the reload cannot
/// apply over the live objects (a function's signature changed, a class
/// gained fields or was renumbered) is rejected with the reason, and the
/// program **restarts** with the new code: the watcher is a supervisor, and
/// the session runs in a child process (`--child`) that it recreates.
///
/// `--restart` is R0: a hot restart on each edit, without state, each
/// generation in its own process (`dartforge run --ir`).
#[cfg(feature = "jit")]
pub fn reload(args: &[std::ffi::OsString]) -> Outcome {
    let ReloadOptions {
        input,
        sdk,
        packages,
        interval_ms,
        once,
        timings,
        restart,
        child,
        supervisor,
        language,
        flags,
    } = ReloadOptions::read(args).map_err(failure::usage)?;
    let (cli_args, program_args) = split_program_arguments(args);
    dartforge_jit::set_script(&input);
    dartforge_jit::set_arguments(program_args.clone());
    if !restart {
        if child {
            if let Some(port) = supervisor {
                watch_supervisor(port)?;
            }
            return live_reload(
                &input,
                sdk.as_deref(),
                packages.as_deref(),
                interval_ms,
                once,
                timings,
                &language,
                flags,
            );
        }
        return supervise(cli_args, &program_args);
    }
    let root = reload_source_root(&input).to_path_buf();
    let own_exe = std::env::current_exe()?;
    let temp = GenerationsDir(
        std::env::temp_dir().join(format!("dartforge-reload-{}", std::process::id())),
    );
    std::fs::create_dir_all(&temp.0)?;

    let mut generation = 0u32;
    // Why the last edit did not compile, for `--once`.
    let mut refused: Option<EmitError> = None;
    let mut child: Option<std::process::Child> = None;
    let mut end_reported = false;
    let mut sources = Sources::default();
    loop {
        if sources.changed(&root, packages.as_deref()) {
            let start = std::time::Instant::now();
            match emit(
                &input,
                sdk.as_deref(),
                packages.as_deref(),
                &language,
                flags,
            ) {
                Err(error) => {
                    eprintln!("[reload] compilation error:\n{error}");
                    if generation == 0 {
                        eprintln!("[reload] no generation running; waiting for the next edit");
                    } else {
                        eprintln!("[reload] generation {generation} carries on as it was");
                    }
                    refused = Some(error);
                }
                Ok(ir) => {
                    let emission = start.elapsed();
                    if let Some(mut previous) = child.take() {
                        if previous.try_wait()?.is_none() {
                            let _ = previous.kill();
                        }
                        let _ = previous.wait();
                    }
                    // The previous generation's process has ended: its IR is no
                    // longer needed, and a long session does not pile up one `.ll` per edit.
                    if generation > 0 {
                        let _ = std::fs::remove_file(
                            temp.0.join(format!("generation-{generation}.ll")),
                        );
                    }
                    generation += 1;
                    let file = temp.0.join(format!("generation-{generation}.ll"));
                    std::fs::write(&file, &ir.text)?;
                    eprintln!(
                        "[reload] generation {generation}: hot restart — state is NOT preserved \
                         (the program starts over from main; stateful hot reload does not exist yet)"
                    );
                    if timings {
                        eprintln!(
                            "[reload] generation {generation}: IR emission {:.1} ms ({} bytes)",
                            emission.as_secs_f64() * 1000.0,
                            ir.text.len()
                        );
                    }
                    let mut command = std::process::Command::new(&own_exe);
                    match runtime_package_config(&input, packages.as_deref())? {
                        Some(path) => {
                            command.env("DARTFORGE_PACKAGE_CONFIG", path);
                        }
                        None => {
                            command.env_remove("DARTFORGE_PACKAGE_CONFIG");
                        }
                    }
                    // The child also starts from tracing; it carries over the
                    // explicit selection to keep the same SDK variant in the cache.
                    command.arg("run").arg(format!(
                        "--memory={}",
                        std::env::var("DARTFORGE_MEMORY").unwrap_or_else(|_| "tracing".into())
                    ));
                    if let Some(sdk) = &sdk {
                        command.arg("--sdk").arg(sdk);
                    }
                    command.arg("--ir").arg(&file);
                    if timings {
                        command.arg("--timings");
                    }
                    command.arg("--").args(&program_args);
                    child = Some(command.spawn()?);
                    end_reported = false;
                }
            }
        }
        if let Some(current) = child.as_mut() {
            if !end_reported && let Some(status) = current.try_wait()? {
                end_reported = true;
                let code = status.code().unwrap_or(-1);
                eprintln!("[reload] generation {generation} ended with code {code}");
                if once {
                    if code != 0 {
                        drop(temp);
                        std::process::exit(code);
                    }
                    return Ok(());
                }
            }
        } else if once && let Some(error) = &refused {
            // The text of the error is above.
            return Err(failure::with_code(
                error.run_code(),
                "the first compilation failed",
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(interval_ms));
    }
}

/// The exit code with which the session process asks to be recreated: an
/// edit that the reload does not apply over the live objects.
#[cfg(feature = "jit")]
const RESTART_CODE: i32 = 75;

/// The hot reload supervisor: runs the session in a child process and
/// recreates it when it asks (`RESTART_CODE`); any other end is the program's.
///
/// The child connects to a local socket of the supervisor and ends when the
/// connection closes: killing the supervisor (Ctrl+C, an IDE's `kill`) does
/// not leave the program running orphaned.
#[cfg(feature = "jit")]
fn supervise(args: &[std::ffi::OsString], program_args: &[String]) -> Outcome {
    let own_exe = std::env::current_exe()?;
    let watcher = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))?;
    let port = watcher.local_addr()?.port();
    watcher.set_nonblocking(true)?;
    loop {
        let mut child = std::process::Command::new(&own_exe)
            .arg("reload")
            .args(args)
            .arg("--child")
            .arg("--supervisor")
            .arg(port.to_string())
            .arg("--")
            .args(program_args)
            .spawn()?;
        // The child's connection stays open while the supervisor lives.
        let mut _connection = None;
        let status = loop {
            if _connection.is_none()
                && let Ok((c, _)) = watcher.accept()
            {
                _connection = Some(c);
            }
            if let Some(status) = child.try_wait()? {
                break status;
            }
            std::thread::sleep(std::time::Duration::from_millis(if _connection.is_some() {
                100
            } else {
                10
            }));
        };
        match status.code() {
            Some(RESTART_CODE) => eprintln!("[reload] restarting the program with the new code"),
            Some(0) => return Ok(()),
            Some(code) => std::process::exit(code),
            None => return Err("the reload session ended by a signal".into()),
        }
    }
}

/// The child: connects to the supervisor and exits when the connection closes.
#[cfg(feature = "jit")]
fn watch_supervisor(port: u16) -> Outcome {
    use std::io::Read;
    let mut connection = std::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port))?;
    std::thread::Builder::new()
        .name("dartforge-watchdog".into())
        .spawn(move || {
            let mut byte = [0u8; 1];
            // Nothing is written on this connection: `read` only returns when it closes.
            let _ = connection.read(&mut byte);
            std::process::exit(RESTART_CODE + 1);
        })?;
    Ok(())
}

/// Ends the session asking the supervisor to recreate it. Exits right away:
/// the running program (a session thread) has no way to be interrupted, and
/// the process is the unit of restart — open ports and files close with it.
#[cfg(feature = "jit")]
fn request_restart() -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    std::process::exit(RESTART_CODE);
}

/// Milliseconds, for the reports.
#[cfg(feature = "jit")]
fn ms(d: std::time::Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// The hot reload session (the supervisor's child process).
#[cfg(feature = "jit")]
#[allow(clippy::too_many_arguments)]
fn live_reload(
    input: &Path,
    sdk: Option<&Path>,
    packages: Option<&Path>,
    interval_ms: u64,
    once: bool,
    timings: bool,
    language: &dartforge_elements::sdk::LanguageOptions,
    flags: dartforge_emit_native::DartFlags,
) -> Outcome {
    let root = reload_source_root(input);
    let interval = std::time::Duration::from_millis(interval_ms);
    // The first generation: the session depends on the IR (the embedded
    // runtime or the source-built SDK library). A first compilation that
    // fails waits for the next edit.
    let mut sources = Sources::default();
    let (mut session, ir) = loop {
        if sources.changed(root, packages) {
            match emit_generation(input, sdk, packages, language, flags, None, true) {
                Ok(ir) => {
                    // After the emission, which says what is wrong with the packages.
                    publish_package_config(input, packages)?;
                    let sdk_dll = sdk_library(&ir.text, sdk)?;
                    let session =
                        dartforge_jit::JitSession::new_for_ir_with(&ir.text, sdk_dll.as_deref())?;
                    break (session, ir);
                }
                Err(error) if once => return Err(not_run(error)),
                Err(error) => {
                    eprintln!("[reload] compilation error:\n{error}");
                    eprintln!("[reload] no generation running; waiting for the next edit");
                }
            }
        }
        std::thread::sleep(interval);
    };
    let from_source = session.uses_source_sdk();
    let mut live_ir = std::sync::Arc::new(ir.text);
    let result = session.with_live_program(|live| -> Result<i32, Box<dyn std::error::Error>> {
        live.on_safepoint_wait(|isolates| {
            eprintln!("[reload] waiting for the program to reach a safepoint (between two events); still computing: {isolates}");
        });
        let report = live.publish("app", &live_ir)?;
        eprintln!("[reload] generation {}: state preserved in the same session", report.generation);
        live.run_main()?;
        loop {
            if let Some(end) = live.finished() {
                if once {
                    return Ok(end.exit_code);
                }
                eprintln!("[reload] the program ended with code {}; waiting for edits", end.exit_code);
            }
            if sources.changed(root, packages) {
                let start = std::time::Instant::now();
                let ir = match emit_generation(input, sdk, packages, language, flags, Some(live_ir.clone()), true) {
                    Ok(ir) => ir,
                    Err(error) => {
                        eprintln!("[reload] compilation error:\n{error}");
                        eprintln!("[reload] the running version carries on as it was");
                        std::thread::sleep(interval);
                        continue;
                    }
                };
                let emission = start.elapsed();
                let times = ir.times;
                if dartforge_jit::ir_uses_source_sdk(&ir.text) != from_source {
                    eprintln!("[reload] the edit changed the program's runtime profile");
                    request_restart();
                }
                let refused = dartforge_emit_native::reload_guards::changes(&live_ir, &ir.text);
                if !refused.is_empty() {
                    for change in &refused {
                        eprintln!("[reload] the edit needs a restart: {change}");
                    }
                    eprintln!("[reload] the running version carries on as it was; stop it and start it again to run the new code");
                    std::thread::sleep(interval);
                    continue;
                }
                let running = live.running();
                match live.publish("app", &ir.text) {
                    Ok(report) => {
                        live_ir = std::sync::Arc::new(ir.text);
                        if running {
                            eprintln!(
                                "[reload] generation {}: published into the running program (state preserved)",
                                report.generation
                            );
                        } else {
                            eprintln!("[reload] generation {}: state preserved in the same session", report.generation);
                        }
                        if timings {
                            eprintln!(
                                "[reload] generation {}: emission {:.1} ms (front-end {:.1}, HIR {:.1}, IR {:.1}; {} bytes of IR); \
                                 reload {:.1} ms (parse {:.1}, contract {:.1}, module {:.1}, \
                                 trampolines {:.1}, link {:.1}, publish {:.1}, safepoint wait {:.1}); \
                                 functions compiled {}, kept {}; generations retained {}",
                                report.generation,
                                ms(emission),
                                ms(times.frontend),
                                ms(times.hir),
                                ms(times.llvm_ir),
                                live_ir.len(),
                                ms(report.total),
                                ms(report.parse_ir),
                                ms(report.contract),
                                ms(report.add_module),
                                ms(report.stubs),
                                ms(report.link),
                                ms(report.publish),
                                ms(report.safepoint_wait),
                                report.entries,
                                report.kept,
                                report.retained_generations
                            );
                        }
                        if !live.running() {
                            // The program had ended: it runs again, on the
                            // same state.
                            live.run_main()?;
                        }
                    }
                    Err(error) if matches!(error.stage, "contract" | "poisoned") => {
                        eprintln!("[reload] the edit cannot be applied to the running program: {error}");
                        request_restart();
                    }
                    Err(error) => {
                        eprintln!("[reload] the reload failed: {error}");
                        eprintln!("[reload] the running version carries on as it was");
                    }
                }
            }
            std::thread::sleep(interval);
        }
    })?;
    let code = result?;
    use std::io::Write;
    let _ = std::io::stdout().flush();
    if code != 0 {
        std::process::exit(code);
    }
    Ok(())
}

#[cfg(test)]
mod argument_tests {
    use super::{Sources, reload_source_root, runtime_package_config, split_program_arguments};

    #[test]
    fn asserts_options_are_those_of_dart_run() {
        assert_eq!(super::asserts_option("--enable-asserts"), Some(true));
        assert_eq!(super::asserts_option("--no-enable-asserts"), Some(false));
        assert_eq!(super::asserts_option("--enable-asserts=true"), None);
    }
    use std::ffi::OsString;

    #[test]
    fn explicit_program_options_empty_arguments_and_separator_are_not_cli_options() {
        let args: Vec<OsString> = [
            "app.dart",
            "--sdk",
            "selected/lib",
            "--",
            "--timings",
            "--child",
            "",
            "é folder",
            "--",
        ]
        .into_iter()
        .map(OsString::from)
        .collect();
        let (cli, program) = split_program_arguments(&args);
        assert_eq!(cli, &args[..3]);
        assert_eq!(program, ["--timings", "--child", "", "é folder", "--"]);
        let (cli, program) = split_program_arguments(&args[..3]);
        assert_eq!(cli, &args[..3]);
        assert!(program.is_empty());
    }

    #[test]
    fn reload_watches_nearest_package_siblings_instead_of_entry_bin_only() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("dartforge-reload-source-root-{unique}"));
        std::fs::create_dir_all(root.join("example/bin")).unwrap();
        std::fs::write(root.join("pubspec.yaml"), "name: outer\n").unwrap();
        std::fs::write(root.join("example/pubspec.yaml"), "name: example\n").unwrap();
        let input = root.join("example/bin/main.dart");
        std::fs::write(&input, "void main() {}\n").unwrap();
        std::fs::create_dir_all(root.join("example/lib")).unwrap();
        let library = root.join("example/lib/view.dart");
        std::fs::write(&library, "int value() => 1;\n").unwrap();
        assert_eq!(reload_source_root(&input), root.join("example"));
        let mut sources = Sources::default();
        assert!(sources.changed(reload_source_root(&input), None));
        assert!(!sources.changed(reload_source_root(&input), None));
        std::fs::write(&library, "int value() => 123456;\n").unwrap();
        assert!(
            sources.changed(reload_source_root(&input), None),
            "ordinary bin entry must notice sibling lib edits"
        );
        // Two edits of one length within the second of a coarse file system.
        let set_date = |date| {
            let file = std::fs::File::options().write(true).open(&library).unwrap();
            file.set_modified(date).unwrap();
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap();
        let second = std::time::UNIX_EPOCH + std::time::Duration::from_secs(now.as_secs() + 600);
        set_date(second);
        assert!(sources.changed(reload_source_root(&input), None));
        std::fs::write(&library, "int value() => 654321;\n").unwrap();
        set_date(second);
        assert!(sources.changed(reload_source_root(&input), None));
        std::fs::remove_file(root.join("example/pubspec.yaml")).unwrap();
        assert_eq!(reload_source_root(&input), root);
        std::fs::remove_file(root.join("pubspec.yaml")).unwrap();
        assert_eq!(reload_source_root(&input), root.join("example/bin"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn runtime_package_selection_matches_explicit_and_nearest_loader_config() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = dartforge_elements::config::canonicalize(&std::env::temp_dir()).unwrap();
        let root = root.join(format!("dartforge-runtime-packages-{unique}"));
        std::fs::create_dir_all(root.join("project/bin")).unwrap();
        std::fs::create_dir_all(root.join("project/.dart_tool")).unwrap();
        let input = root.join("project/bin/main.dart");
        std::fs::write(&input, "void main() {}\n").unwrap();
        assert!(runtime_package_config(&input, None).unwrap().is_none());
        let discovered = root.join("project/.dart_tool/package_config.json");
        std::fs::write(&discovered, "{\"configVersion\":2,\"packages\":[]}\n").unwrap();
        assert_eq!(
            runtime_package_config(&input, None).unwrap(),
            Some(dartforge_elements::config::canonicalize(&discovered).unwrap())
        );
        let explicit = root.join("explicit.json");
        std::fs::write(&explicit, "{\"configVersion\":2,\"packages\":[]}\n").unwrap();
        assert_eq!(
            runtime_package_config(&input, Some(&explicit)).unwrap(),
            Some(dartforge_elements::config::canonicalize(&explicit).unwrap())
        );
        assert!(runtime_package_config(&input, Some(&root.join("missing.json"))).is_err());
        assert!(runtime_package_config(&input, Some(&root)).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn runtime_package_config_preserves_symlink_selected_relative_uri_base() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = dartforge_elements::config::canonicalize(&std::env::temp_dir()).unwrap();
        let root = root.join(format!("dartforge-runtime-package-symlink-{unique}"));
        std::fs::create_dir_all(root.join("project/.dart_tool")).unwrap();
        std::fs::create_dir_all(root.join("shared")).unwrap();
        std::fs::create_dir_all(root.join("dependency/lib")).unwrap();
        let target = root.join("shared/config.json");
        std::fs::write(&target, r#"{"configVersion":2,"packages":[{"name":"resource_package","rootUri":"../../dependency/","packageUri":"lib/"}]}"#).unwrap();
        let selected = root.join("project/.dart_tool/package_config.json");
        std::os::unix::fs::symlink(&target, &selected).unwrap();
        let published = runtime_package_config(&root.join("project/main.dart"), Some(&selected))
            .unwrap()
            .unwrap();
        assert_eq!(
            published,
            dartforge_elements::config::canonicalize(selected.parent().unwrap())
                .unwrap()
                .join("package_config.json")
        );
        assert_ne!(
            published,
            dartforge_elements::config::canonicalize(&selected).unwrap()
        );
        let packages = dartforge_elements::config::PackageConfig::load(&published).unwrap();
        assert_eq!(
            packages.packages["resource_package"]
                .package_uri
                .to_file_path()
                .unwrap(),
            dartforge_elements::config::canonicalize(&root.join("dependency/lib")).unwrap()
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
