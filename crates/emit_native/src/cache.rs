//! The native AOT runtime and the directory of the backend caches.
//!
//! The runtime is the `staticlib` of `crates/runtime_static`, compiled by the
//! `build.rs` of this crate with the build's `cargo` (three variants: the
//! executable one, with the C `main`, the one for the shared library of the
//! source SDK, and the production one, which is the library one with `panic=abort`). It
//! ships with dartforge: in the distribution's `lib/`, or in the build
//! directory in a development tree. Users of dartforge do not compile
//! Rust. The name carries the hash of the runtime source and of
//! `Cargo.lock`: only the runtime of this compiler matches.

use std::path::{Path, PathBuf};

/// The file that a finished directory of the cache has.
pub(crate) const READY: &str = "pronto";

/// Moves `tmp`, finished and with the [`READY`] mark, to `dir`. A directory already
/// there stays if it has the mark: another process finished first. Without it, it is
/// what is left of one that lost files, and `tmp` takes its place.
///
/// # Errors
///
/// `dir` is not there with the mark at the end.
pub(crate) fn install(tmp: &Path, dir: &Path) -> Result<(), String> {
    let ready = || dir.join(READY).is_file();
    let mut installed = std::fs::rename(tmp, dir).is_ok();
    if !installed && !ready() {
        // Aside first: between the test and a removal, another process could put a
        // finished directory there.
        let aside = dir.with_extension(format!("old.{}", std::process::id()));
        let _ = std::fs::rename(dir, &aside);
        installed = std::fs::rename(tmp, dir).is_ok();
        let _ = std::fs::remove_dir_all(&aside);
    }
    let _ = std::fs::remove_dir_all(tmp);
    if installed || ready() {
        return Ok(());
    }
    Err(format!("could not install {}", dir.display()))
}

/// The turn to generate something large in `dir`, one process at a time: each
/// generation uses every core and gigabytes, and several at once ran out of memory. The
/// caller looks at the cache again once it has the turn, since the process before may
/// have made what it needs. The turn ends with the value, and the system ends that of a
/// process that dies.
///
/// `None`: the directory cannot be written, or its file system has no locks. Each
/// process then generates by itself, and [`install`] keeps one result.
pub(crate) fn turn(dir: &Path, what: &str) -> Option<std::fs::File> {
    use std::fs::TryLockError;
    use std::time::{Duration, Instant};
    /// How long a process waits before it says so.
    const SILENT: Duration = Duration::from_secs(3);

    std::fs::create_dir_all(dir).ok()?;
    let file = (std::fs::File::options().create(true).truncate(false))
        .write(true)
        .open(dir.join("generating.lock"))
        .ok()?;
    let start = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Some(file),
            Err(TryLockError::WouldBlock) if start.elapsed() < SILENT => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(TryLockError::WouldBlock) => {
                if tells_wait() {
                    eprintln!("Waiting for another dartforge process to prepare {what}...");
                }
                return file.lock().is_ok().then_some(file);
            }
            Err(TryLockError::Error(_)) => return None,
        }
    }
}

/// Whether a process says that it waits for its turn: to a person who looks at a
/// terminal, or where `DARTFORGE_TELL_WAIT=1` asks for it. Anywhere else the text would be
/// in what a program run by `dartforge run` writes to its standard error.
fn tells_wait() -> bool {
    use std::io::IsTerminal;
    std::io::stderr().is_terminal()
        || std::env::var_os("DARTFORGE_TELL_WAIT").is_some_and(|v| v == "1")
}

/// What tells this machine from the others that use the same cache over a network,
/// where a lock may hold on one machine only: a hash of its name, for the name of a file.
/// `None`: the name is not known.
pub(crate) fn machine() -> Option<String> {
    let name = host_name().filter(|name| !name.is_empty())?;
    Some(blake3::hash(&name).to_hex()[..16].to_string())
}

#[cfg(unix)]
#[allow(unsafe_code)]
fn host_name() -> Option<Vec<u8>> {
    unsafe extern "C" {
        fn gethostname(name: *mut std::ffi::c_char, length: usize) -> i32;
    }
    let mut name = [0u8; 256];
    // SAFETY: the function writes at most the length it receives, that of the buffer.
    let result = unsafe { gethostname(name.as_mut_ptr().cast(), name.len()) };
    let end = name.iter().position(|&byte| byte == 0)?;
    (result == 0).then(|| name[..end].to_vec())
}

#[cfg(not(unix))]
fn host_name() -> Option<Vec<u8>> {
    Some(std::env::var("COMPUTERNAME").ok()?.into_bytes())
}

/// Directory of the native backend caches (objects, source SDK):
/// `DARTFORGE_NATIVE_CACHE`; in the distribution, the user cache
/// (`~/.cache/dartforge/native`…); in a development tree,
/// `$CARGO_TARGET_DIR/native_cache` or `target/native_cache` of the repository
/// that compiled this binary; outside that repository, the user cache too.
pub fn native_cache_dir() -> PathBuf {
    let base = host_cache_dir();
    if crate::target::is_cross() {
        base.join(crate::target::current().triple())
    } else {
        base
    }
}

fn host_cache_dir() -> PathBuf {
    // An empty variable would be the current directory.
    let named = |variable: &str| std::env::var_os(variable).filter(|d| !d.is_empty());
    let of_user = || Some(dartforge_elements::distribution::cache_folder()?.join("native"));
    if let Some(d) = named("DARTFORGE_NATIVE_CACHE") {
        return PathBuf::from(d);
    }
    if dartforge_elements::distribution::root().is_some()
        && let Some(c) = of_user()
    {
        return c;
    }
    if let Some(t) = named("CARGO_TARGET_DIR") {
        return PathBuf::from(t).join("native_cache");
    }
    let sources = Path::new(env!("CARGO_MANIFEST_DIR"));
    let of_build = || sources.join("../../target/native_cache");
    if sources.is_dir() {
        of_build()
    } else {
        of_user().unwrap_or_else(of_build)
    }
}

pub struct RuntimeCache {
    pub lib_path: PathBuf,
}

/// The refusal of every native runtime variant for WebAssembly: a module links
/// [`RuntimeCache::for_wasm`], never the compiler host's runtime.
fn refuse_for_wasm() -> Result<(), String> {
    if crate::target::is_wasm() {
        return Err(
            "internal error: a native runtime was requested for a WebAssembly module".into(),
        );
    }
    Ok(())
}

impl RuntimeCache {
    /// The executable runtime (with the C `main`).
    pub fn get_or_compile() -> Result<Self, String> {
        refuse_for_wasm()?;
        if let Some(lib_path) = crate::cross::runtime("main")? {
            return Ok(Self { lib_path });
        }
        precompiled_runtime(env!("DARTFORGE_RUNTIME_MAIN")).map(|lib_path| Self { lib_path })
    }

    /// The runtime variant that goes into the DLL of the source SDK (P5c): without the
    /// C `main` (cfg `dartforge_runtime_dll`); the `main` is the executable's.
    pub fn for_dll() -> Result<Self, String> {
        refuse_for_wasm()?;
        if let Some(lib_path) = crate::cross::runtime("dll")? {
            return Ok(Self { lib_path });
        }
        precompiled_runtime(env!("DARTFORGE_RUNTIME_DLL")).map(|lib_path| Self { lib_path })
    }

    /// The variant of [`RuntimeCache::for_dll`] that the production executable
    /// with the source SDK links statically: compiled with `panic=abort`
    /// (`build.rs`, `ABORT`). The DLL one, which the JIT also loads, unwinds.
    pub fn for_production() -> Result<Self, String> {
        refuse_for_wasm()?;
        if let Some(lib_path) = crate::cross::runtime("production")? {
            return Ok(Self { lib_path });
        }
        precompiled_runtime(env!("DARTFORGE_RUNTIME_PRODUCTION")).map(|lib_path| Self { lib_path })
    }
}

impl RuntimeCache {
    /// The `wasm32-unknown-unknown` runtime of WebAssembly modules (built with
    /// the compiler, the same on every host: no target bundle).
    pub fn for_wasm() -> Result<Self, String> {
        precompiled_runtime(env!("DARTFORGE_RUNTIME_WASM")).map(|lib_path| Self { lib_path })
    }
}

/// Where the distribution keeps the precompiled runtime: `lib/runtime/`
/// (`dartforge_elements::distribution`), or `DARTFORGE_LIB`.
pub fn distribution_lib_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("DARTFORGE_LIB") {
        return Some(PathBuf::from(d));
    }
    dartforge_elements::distribution::in_lib("runtime")
}

/// The precompiled runtime `name`: in the distribution, otherwise in the build
/// directory.
fn precompiled_runtime(name: &str) -> Result<PathBuf, String> {
    let candidates: Vec<PathBuf> = [
        distribution_lib_dir(),
        Some(PathBuf::from(env!("DARTFORGE_RUNTIME_BUILD_DIR"))),
    ]
    .into_iter()
    .flatten()
    .collect();
    candidates.iter().map(|d| d.join(name)).find(|p| p.is_file()).ok_or_else(|| {
        let location: Vec<String> = candidates.iter().map(|d| d.display().to_string()).collect();
        format!(
            "the runtime {name} is not in the distribution (looked in {}); was this dartforge compiled with DARTFORGE_RUNTIME_NO_PRECOMPILE=1?",
            location.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{READY, install, turn};

    #[test]
    fn a_directory_without_the_mark_is_replaced() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("0123-4567");
        let make = |name: &str, text: &str| {
            let tmp = root.path().join(name);
            std::fs::create_dir(&tmp).unwrap();
            std::fs::write(tmp.join("a.lib"), text).unwrap();
            std::fs::write(tmp.join(READY), "").unwrap();
            tmp
        };
        let text = || std::fs::read_to_string(dir.join("a.lib")).unwrap();

        install(&make("first", "first"), &dir).unwrap();
        assert_eq!(text(), "first");
        // A finished one stays.
        install(&make("second", "second"), &dir).unwrap();
        assert_eq!(text(), "first");
        // One that lost the mark does not.
        std::fs::remove_file(dir.join(READY)).unwrap();
        install(&make("third", "third"), &dir).unwrap();
        assert_eq!(text(), "third");
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_turn_waits_for_the_one_before() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("sdk");
        let first = turn(&dir, "a test").expect("the first turn");
        let done = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|s| {
            let second = s.spawn(|| {
                let second = turn(&dir, "a test");
                assert!(done.load(std::sync::atomic::Ordering::SeqCst));
                second.is_some()
            });
            std::thread::sleep(std::time::Duration::from_millis(300));
            assert!(!second.is_finished());
            done.store(true, std::sync::atomic::Ordering::SeqCst);
            drop(first);
            assert!(second.join().unwrap());
        });
    }

    #[test]
    fn a_directory_that_cannot_be_made_gives_no_turn() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("file");
        std::fs::write(&file, "").unwrap();
        assert!(turn(&file.join("sdk"), "a test").is_none());
    }
}
