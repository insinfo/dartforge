//! The **native** macro executor (D4, `docs/MACROS-PROTOCOLO.md` §3): the
//! same *bootstrap* and the same `package_config.json` as the VM executor
//! ([`crate::vm`]), compiled by DartForge's own native backend
//! (`dartforge compile-native`, `emit_native`) into an executable that speaks
//! `dfexec/1` over stdio. No Dart VM is involved.
//!
//! The executable is cached in the work directory, keyed by everything it
//! compiles: the compiler (path, size and date of the executable), the SDK,
//! and the contents of each file the bootstrap program loads outside the SDK
//! — the macro API, the macros' libraries and what they import. If any of
//! them changes, it is compiled again.
use crate::applications::Application;
use crate::executor::DfexecExecutor;
use crate::protocol::ProcessChannel;
use dartforge_elements::user_cache::{Entry, Kept, is_key, used_in};
use std::path::{Path, PathBuf};

/// The executables of a project. One with an old key may be of another program, or about
/// to start.
const KEPT: Kept = Kept {
    name: |name| {
        let (key, rest) = name.strip_prefix("executor-")?.split_at_checked(16)?;
        if !is_key(key, 16) {
            None
        } else if rest == std::env::consts::EXE_SUFFIX {
            Some(Entry::Whole)
        } else {
            rest.contains(".tmp").then_some(Entry::Unfinished)
        }
    },
    ..crate::vm::KEPT
};

/// Who compiles, and where.
#[derive(Debug, Clone)]
pub struct NativeConfig {
    /// The `dartforge` with the native backend (the `native` feature).
    pub compiler: PathBuf,
    /// The SDK's `lib/` (the same one `compile-native` receives in `--sdk`).
    pub sdk_lib: PathBuf,
    /// The package root of our API (`packages/macros`).
    pub api: PathBuf,
    /// Where the executable goes, and the folder with its bootstrap and its
    /// `package_config.json` ([`crate::vm::work_dir`]).
    pub work_dir: PathBuf,
}

/// Writes the bootstrap, compiles (or reuses) the native executable and
/// starts it.
///
/// # Errors
///
/// Writing to the work directory, loading the bootstrap program,
/// compilation (the compiler's message goes into the error) or starting the
/// process.
pub fn start(
    cfg: &NativeConfig,
    apps: &[Application],
    project_package_config: Option<&Path>,
) -> Result<DfexecExecutor<ProcessChannel>, String> {
    let exe = compile(cfg, apps, project_package_config)?;
    Ok(DfexecExecutor::new(ProcessChannel::start(
        std::process::Command::new(&exe),
    )?))
}

/// The native executable of the bootstrap for `apps` (compiled now or taken
/// from the cache).
///
/// # Errors
///
/// Those of [`start`], except starting the process.
pub fn compile(
    cfg: &NativeConfig,
    apps: &[Application],
    project_package_config: Option<&Path>,
) -> Result<PathBuf, String> {
    let error = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    let files = crate::vm::files(&cfg.work_dir, &cfg.api, apps, project_package_config)?;
    let key = cache_key(cfg, &files.main, &files.package_config)?;
    let exe = cfg
        .work_dir
        .join(format!("executor-{key}{}", std::env::consts::EXE_SUFFIX));
    if exe.is_file() {
        used_in(&exe);
        return Ok(exe);
    }
    // Another compilation may be making the same executable.
    let mut provisional = crate::vm::unfinished(&exe).into_os_string();
    provisional.push(std::env::consts::EXE_SUFFIX);
    let provisional = PathBuf::from(provisional);
    let output = std::process::Command::new(&cfg.compiler)
        .arg("compile-native")
        .arg(&files.main)
        .arg("-o")
        .arg(&provisional)
        .arg("--packages")
        .arg(&files.package_config)
        .arg("--sdk")
        .arg(&cfg.sdk_lib)
        // Macros belong to language 3.6 (the experiment was dropped from the
        // following versions): the program's current version is the
        // target's, 3.6.
        .arg("--language-version")
        .arg("3.6")
        .arg("--enable-experiment=macros")
        .output()
        .map_err(|e| format!("could not run {}: {e}", cfg.compiler.display()))?;
    if !output.status.success() || !provisional.is_file() {
        return Err(format!(
            "the native compilation of the macro executor failed:\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    if let Err(e) = std::fs::rename(&provisional, &exe) {
        let _ = std::fs::remove_file(&provisional);
        // Windows does not replace one that another compilation made and runs.
        if !exe.is_file() {
            return Err(error(&exe, e));
        }
    }
    KEPT.limit_in(&cfg.work_dir, &exe);
    Ok(exe)
}

/// The executable's key: the compiler, the SDK and the contents of each file
/// the bootstrap program loads outside the SDK (the load is the one from
/// `elements`, with the macros experiment, the same one `compile-native`
/// does).
fn cache_key(cfg: &NativeConfig, main: &Path, pc: &Path) -> Result<String, String> {
    let mut h = blake3::Hasher::new();
    let compiler = dartforge_elements::file_mark::identity(&cfg.compiler)
        .map_err(|e| format!("{}: {e}", cfg.compiler.display()))?;
    h.update(format!("{}|{compiler}\n", cfg.compiler.display()).as_bytes());
    h.update(cfg.sdk_lib.to_string_lossy().as_bytes());
    let mut sdk = dartforge_elements::sdk::SdkLayout::load(&cfg.sdk_lib, "vm")?;
    sdk.current_version = dartforge_frontend::LanguageVersion::new(3, 6);
    sdk.experiments.push(dartforge_frontend::Feature::Macros);
    let mut names = dartforge_intern::Interner::new();
    let (program, diags) = dartforge_elements::load::load_lenient(main, &sdk, Some(pc), &mut names);
    if let Some(d) = diags.first() {
        return Err(format!("the macro executor's bootstrap does not load: {d}"));
    }
    let mut files: Vec<&Path> = program
        .units
        .iter()
        .filter(|u| !program.library(u.library).is_sdk)
        .filter_map(|u| u.path.as_deref())
        .collect();
    files.sort();
    files.dedup();
    let canonical = |p: &Path| dartforge_elements::config::canonicalize(p).ok();
    let bootstrap = canonical(main);
    for a in files {
        let bytes = std::fs::read(a).map_err(|e| format!("{}: {e}", a.display()))?;
        // The folder of the bootstrap has the name of all the packages, and a package
        // that no macro uses changes nothing here.
        if a.file_name() != main.file_name() || canonical(a) != bootstrap {
            h.update(a.to_string_lossy().as_bytes());
        }
        h.update(b"\0");
        h.update(blake3::hash(&bytes).as_bytes());
    }
    Ok(h.finalize().to_hex()[..16].to_string())
}
