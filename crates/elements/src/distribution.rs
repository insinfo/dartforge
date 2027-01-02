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

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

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
/// Only an absolute path counts: another one, or an empty variable, would be a
/// place inside the current directory.
pub fn user_cache() -> Option<PathBuf> {
    let named = |variable: &str| {
        let path = PathBuf::from(std::env::var_os(variable)?);
        path.is_absolute().then_some(path)
    };
    let base = if cfg!(windows) {
        named("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        named("HOME").map(|home| home.join("Library/Caches"))
    } else {
        named("XDG_CACHE_HOME").or_else(|| named("HOME").map(|home| home.join(".cache")))
    }?;
    Some(base.join("dartforge"))
}

/// The folder of what the compiler keeps between runs and no project owns:
/// [`user_cache`], made when it is missing, or [`private_folder`] where nothing can
/// be written in it. `None` without either.
pub fn cache_folder() -> Option<&'static Path> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER
        .get_or_init(|| {
            user_cache()
                .filter(|dir| takes_files(dir))
                .or_else(private_folder)
        })
        .as_deref()
}

/// What tells backup programs that a folder can be made again
/// (<https://bford.info/cachedir/>).
const CACHE_TAG: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55\n";

/// Whether `dir`, made when it is missing, takes files of this user. The tag stays
/// open to whoever made the folder: one that `sudo` left in the user's home, or
/// that of a read-only disk, does not open.
fn takes_files(dir: &Path) -> bool {
    let tag = dir.join("CACHEDIR.TAG");
    let open = || {
        let mut options = std::fs::OpenOptions::new();
        options.append(true).create(true).open(&tag)
    };
    let opened = open().or_else(|_| std::fs::create_dir_all(dir).and_then(|()| open()));
    let Ok(mut file) = opened else {
        return false;
    };
    file.metadata().is_ok_and(|m| m.len() > 0) || file.write_all(CACHE_TAG).is_ok()
}

/// The cache of a user without a home that takes files (a container that runs with
/// any user number, a service): a folder among the temporary files, the same one
/// every time. Only this user can write in it, so nothing read from it is of
/// another one; `None` when a folder with its name is not like that.
#[cfg(unix)]
pub fn private_folder() -> Option<PathBuf> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    let temporary = std::env::temp_dir();
    if !temporary.is_absolute() {
        return None;
    }
    // The number of this user is that of the files it makes.
    let (probe, file) = (0..64).find_map(|attempt| {
        let name = format!(".dartforge-{}-{attempt}", std::process::id());
        let path = temporary.join(name);
        let file = std::fs::File::create_new(&path).ok()?;
        Some((path, file))
    })?;
    let user = file.metadata().map(|m| m.uid());
    let _ = std::fs::remove_file(probe);
    let user = user.ok()?;
    let dir = temporary.join(format!("dartforge-cache-{user}"));
    let _ = std::fs::DirBuilder::new().mode(0o700).create(&dir);
    let found = std::fs::symlink_metadata(&dir).ok()?;
    (found.is_dir() && found.uid() == user && found.mode() & 0o077 == 0).then_some(dir)
}

/// The cache of a user without a home that takes files. The temporary files of
/// Windows are already of one user.
#[cfg(not(unix))]
pub fn private_folder() -> Option<PathBuf> {
    let dir = std::env::temp_dir().join("dartforge-cache");
    (dir.is_absolute() && std::fs::create_dir_all(&dir).is_ok()).then_some(dir)
}

/// Whether `path` is in a folder with the name of [`private_folder`].
pub(crate) fn in_private_folder(path: &Path) -> bool {
    let inside = path.strip_prefix(std::env::temp_dir()).ok();
    let name = inside.and_then(|p| p.components().next()?.as_os_str().to_str());
    let user = name.and_then(|name| name.strip_prefix("dartforge-cache"));
    user.is_some_and(|user| match user.strip_prefix('-') {
        Some(number) => !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()),
        None => user.is_empty() && cfg!(not(unix)),
    })
}
