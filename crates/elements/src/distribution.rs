//! The layout of the dartforge distribution: everything the compiler needs
//! at run time, next to the executable itself — dartforge users do not
//! install Rust, LLVM or the Dart SDK.
//!
//! ```text
//! <root>/bin/dartforge[.exe]
//! <root>/lib/dartforge-distribution.json   distribution marker and version
//! <root>/lib/dart-sdk/lib/…                the Dart SDK libraries (source)
//! <root>/lib/native_sdk/…                  the native backend overlay
//! <root>/lib/runtime/…                     the precompiled runtime (staticlib)
//! <root>/lib/ddc/dart_sdk.js               the DDC runtime of development JavaScript
//! <root>/lib/llvm/bin/…                    the LLVM linker (and Clang, without the embedded generator)
//! <root>/lib/sysroot/<triple>/…            what linking needs from the system
//! ```
//!
//! In a development tree there is no marker, and each query falls back to
//! the environment variables and the repository (see the callers).

use std::path::PathBuf;

/// The name of the file that marks the root of a distribution.
pub const MARKER: &str = "dartforge-distribution.json";

/// The distribution root of the running executable: `DARTFORGE_HOME`, or
/// the directory above the executable's `bin/` when `lib/` has the
/// [`MARKER`]. `None` in a development tree.
pub fn root() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("DARTFORGE_HOME").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    let exe = std::env::current_exe().ok()?;
    let exe = crate::config::canonicalize(&exe).unwrap_or(exe);
    let root = exe.parent()?.parent()?;
    root.join("lib")
        .join(MARKER)
        .is_file()
        .then(|| root.to_path_buf())
}

/// `<root>/lib/<rel>`, if the distribution exists and so does the path.
pub fn in_lib(rel: &str) -> Option<PathBuf> {
    let p = root()?.join("lib").join(rel);
    p.exists().then_some(p)
}

/// The Dart SDK libraries the distribution carries.
pub fn dart_sdk() -> Option<PathBuf> {
    in_lib("dart-sdk/lib").filter(|p| p.join("libraries.json").is_file())
}

/// The native backend overlay (`native_sdk/`).
pub fn native_overlay() -> Option<PathBuf> {
    in_lib("native_sdk").filter(|p| p.join("libraries.json").is_file())
}

/// An LLVM executable of the distribution (`clang`, `ld.lld`…), with the
/// system's extension.
pub fn llvm_tool(name_: &str) -> Option<PathBuf> {
    let file = if cfg!(windows) {
        format!("{name_}.exe")
    } else {
        name_.to_string()
    };
    in_lib(&format!("llvm/bin/{file}")).filter(|p| p.is_file())
}

/// The user's cache directory for dartforge: `%LOCALAPPDATA%` on Windows,
/// `~/Library/Caches` on macOS, `$XDG_CACHE_HOME` or `~/.cache` elsewhere.
pub fn user_cache() -> Option<PathBuf> {
    user_cache_of(&|name| std::env::var_os(name))
}

/// [`user_cache`] with the given environment.
pub(crate) fn user_cache_of(
    variable: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    // A relative path is not a place of the user's (the XDG rules ignore it).
    let folder = |name: &str| {
        variable(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let base = if cfg!(windows) {
        folder("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        folder("HOME").map(|h| h.join("Library/Caches"))
    } else {
        folder("XDG_CACHE_HOME").or_else(|| folder("HOME").map(|h| h.join(".cache")))
    }?;
    Some(base.join("dartforge"))
}
