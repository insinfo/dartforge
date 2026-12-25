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

use std::path::PathBuf;

/// Directory of the native backend caches (objects, source SDK):
/// `DARTFORGE_NATIVE_CACHE`; `native/` in the folder `DARTFORGE_CACHE_DIR` (or
/// `--cache-dir`) names; `native_cache/` of the Cargo build folder the
/// executable runs from; otherwise `native/` in the user cache
/// (`~/.cache/dartforge/native`…, [`dartforge_elements::cache_dir`]). Without
/// permission to write there, a folder of this process. A folder that was already
/// there and is not of this program is left alone: the cache goes inside it
/// ([`dartforge_elements::cache_dir::own`]).
pub fn native_cache_dir() -> PathBuf {
    let base = host_cache_dir();
    if crate::target::is_cross() {
        base.join(crate::target::current().triple())
    } else {
        base
    }
}

fn host_cache_dir() -> PathBuf {
    use dartforge_elements::cache_dir;
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    let dir = if let Some(d) = std::env::var_os("DARTFORGE_NATIVE_CACHE") {
        PathBuf::from(d)
    } else if cache_dir::is_named() {
        cache_dir::shared().map_or_else(PathBuf::new, |d| d.join("native"))
    } else if let Some(d) = cache_dir::build_folder() {
        d.join("native_cache")
    } else if let Some(d) = cache_dir::shared() {
        d.join("native")
    } else {
        // No home folder: `shared_or_private` finds another.
        PathBuf::new()
    };
    // Asked for every object: whether it can be written is checked once.
    static CHECKED: OnceLock<Mutex<HashMap<PathBuf, PathBuf>>> = OnceLock::new();
    let mut checked = CHECKED
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(usable) = checked.get(&dir) {
        return usable.clone();
    }
    let usable = if dir.as_os_str().is_empty() {
        cache_dir::shared_or_private().map(|d| d.join("native"))
    } else {
        cache_dir::own_or_private(&dir, "native")
    };
    let usable = usable.unwrap_or_else(|_| dir.clone());
    checked.insert(dir, usable.clone());
    usable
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
