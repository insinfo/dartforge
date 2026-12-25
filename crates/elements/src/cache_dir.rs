//! Where the tools keep what they can make again.
//!
//! * What depends only on the Dart SDK and on this compiler goes to one
//!   folder of the user, shared by every project ([`shared`]):
//!   `~/Library/Caches/dartforge` on macOS, `$XDG_CACHE_HOME/dartforge` or
//!   `~/.cache/dartforge` on Linux, `%LOCALAPPDATA%\dartforge` on Windows.
//!   [`VARIABLE`] (or the option `--cache-dir`, which sets it) names another.
//! * What depends on a project goes to `.dart_tool/dartforge` beside its
//!   `package_config.json` ([`project`]).
//!
//! An executable of a Cargo build folder keeps its cache in that folder, so
//! the tests and scripts of the repository never touch the user's.
//!
//! Nothing here is ever an error: without a place to write, the work is done
//! again each time. Files appear whole or not at all ([`write`]), whatever
//! the number of processes, and [`tidy`] removes what older versions left.
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

/// The environment variable that names the shared folder.
pub const VARIABLE: &str = "DARTFORGE_CACHE_DIR";

/// An entry not used for this long goes, however few there are.
const UNUSED: Duration = Duration::from_secs(30 * 24 * 3600);

/// An entry used more recently than this never goes: another process may be
/// reading it.
const IN_USE: Duration = Duration::from_secs(3600);

/// The use of an entry is noted in its date at most this often: often enough
/// for [`IN_USE`] to see it.
const NOTED: Duration = Duration::from_secs(1800);

/// The shared folder, or `None` when the system names no place for it. It may
/// not exist yet, nor be writable.
pub fn shared() -> Option<PathBuf> {
    choose(&|name| std::env::var_os(name), build_folder())
}

/// The Cargo build folder the running executable is in.
pub fn build_folder() -> Option<PathBuf> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER
        .get_or_init(|| build_folder_of(&std::env::current_exe().ok()?))
        .clone()
}

/// The folder [`VARIABLE`] names.
pub fn named() -> Option<PathBuf> {
    absolute(std::env::var_os(VARIABLE)?)
}

/// Takes the option `--cache-dir <dir>` (or `--cache-dir=<dir>`) from the
/// front of the command line. The program gives its value to [`VARIABLE`], so
/// that the processes it starts follow it too.
///
/// # Errors
/// The option has no folder.
///
/// ```
/// use dartforge_elements::cache_dir::take_option;
/// let mut args: Vec<_> = ["--cache-dir", "/tmp/c", "run"].map(Into::into).into();
/// assert_eq!(take_option(&mut args).unwrap(), Some("/tmp/c".into()));
/// assert_eq!(args, ["run"]);
/// assert_eq!(take_option(&mut args).unwrap(), None);
/// ```
pub fn take_option(args: &mut Vec<OsString>) -> Result<Option<PathBuf>, String> {
    let Some(first) = args.first().and_then(|a| a.to_str()) else {
        return Ok(None);
    };
    let (given, used) = if first == "--cache-dir" {
        (args.get(1).cloned(), 2)
    } else if let Some(dir) = first.strip_prefix("--cache-dir=") {
        (Some(dir.into()), 1)
    } else {
        return Ok(None);
    };
    let dir = given
        .and_then(absolute)
        .ok_or("--cache-dir requires a folder")?;
    args.drain(..used);
    Ok(Some(dir))
}

fn absolute(path: OsString) -> Option<PathBuf> {
    if path.is_empty() {
        return None;
    }
    std::path::absolute(PathBuf::from(path)).ok()
}

fn choose(
    variable: &dyn Fn(&str) -> Option<OsString>,
    build_folder: Option<PathBuf>,
) -> Option<PathBuf> {
    if let Some(named) = variable(VARIABLE).and_then(absolute) {
        return Some(named);
    }
    if let Some(build) = build_folder {
        return Some(build.join("dartforge"));
    }
    crate::distribution::user_cache_of(variable)
}

/// `target/` of `target/release/dartforge` and `target/debug/deps/…`: Cargo
/// marks the folder; one restored by the CI without the marks is still
/// `target` beside a `Cargo.lock`.
fn build_folder_of(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .skip(1)
        .find(|dir| {
            (dir.join("CACHEDIR.TAG").is_file() && dir.join(".rustc_info.json").is_file())
                || (dir.file_name().is_some_and(|n| n == "target")
                    && dir.with_file_name("Cargo.lock").is_file())
        })
        .map(Path::to_path_buf)
}

/// Can files be created in `dir` (created if missing)?
pub fn writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(temporary_name("probe"));
    let created = std::fs::File::create_new(&probe).is_ok();
    let _ = std::fs::remove_file(&probe);
    created
}

/// The shared folder for the tools that cannot work without files on disk:
/// `None` in [`shared`] or no permission there gives a folder of this process
/// alone, which [`finish`] removes.
///
/// # Errors
/// There is nowhere to write, not even among the temporary files.
pub fn shared_or_private() -> Result<PathBuf, String> {
    match shared().filter(|dir| writable(dir)) {
        Some(dir) => Ok(dir),
        None => private(),
    }
}

/// `dir` when files can be created there, otherwise the folder of the same
/// use in the private one ([`shared_or_private`]).
///
/// # Errors
/// There is nowhere to write, not even among the temporary files.
pub fn writable_or_private(dir: PathBuf, name: &str) -> Result<PathBuf, String> {
    if writable(&dir) {
        Ok(dir)
    } else {
        Ok(private()?.join(name))
    }
}

static PRIVATE: OnceLock<Option<PathBuf>> = OnceLock::new();
const PRIVATE_PREFIX: &str = "dartforge-cache-";

fn private() -> Result<PathBuf, String> {
    let made = PRIVATE.get_or_init(|| {
        let temporary = std::env::temp_dir();
        // Those of processes that did not end by `finish`.
        for (path, age) in aged(&temporary, PRIVATE_PREFIX, "") {
            if age > UNUSED {
                let _ = std::fs::remove_dir_all(path);
            }
        }
        // `create_dir` refuses a name somebody else made first.
        (0..100).find_map(|_| {
            let dir = temporary.join(format!("{PRIVATE_PREFIX}{}", unique()));
            std::fs::create_dir(&dir).ok().map(|()| dir)
        })
    });
    made.clone().ok_or_else(|| {
        format!(
            "no place for temporary files in {}",
            std::env::temp_dir().display()
        )
    })
}

/// Removes this process's private folder, if there is one.
pub fn finish() {
    if let Some(Some(dir)) = PRIVATE.get() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The folder for what depends on a project: `.dart_tool/dartforge` beside the
/// `package_config` in use (or the one [`crate::config::PackageConfig`] finds
/// for `entry`). Without one, or without permission there, a folder of the
/// shared cache with the project's name in it: a lone file never gets a
/// `.dart_tool` beside it.
///
/// # Errors
/// There is nowhere to write, not even among the temporary files.
pub fn project(entry: &Path, package_config: Option<&Path>) -> Result<PathBuf, String> {
    let config = package_config
        .map(Path::to_path_buf)
        .or_else(|| crate::config::PackageConfig::discover(entry));
    let beside = config
        .as_deref()
        .and_then(|c| std::path::absolute(c).ok())
        .and_then(|c| c.parent().map(Path::to_path_buf))
        .map(|dir| {
            if dir.file_name().is_some_and(|n| n == ".dart_tool") {
                dir.join("dartforge")
            } else {
                dir.join(".dart_tool").join("dartforge")
            }
        });
    if let Some(dir) = &beside
        && writable(dir)
    {
        return Ok(dir.clone());
    }
    let place = beside.unwrap_or_else(|| {
        let entry = std::path::absolute(entry).unwrap_or_else(|_| entry.to_path_buf());
        entry.parent().map_or(entry.clone(), Path::to_path_buf)
    });
    let projects = shared_or_private()?.join("projects");
    let dir = projects.join(key_of(&place));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    used(&dir);
    tidy(&projects, "", "", 64, Some(&dir));
    Ok(dir)
}

/// A short name for `path`, for a folder of its own.
pub fn key_of(path: &Path) -> String {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    format!("{:016x}", fnv(path.as_os_str().as_encoded_bytes()))
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Text for a file name that no other thread or process uses.
pub fn unique() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    format!(
        "{}-{nanos:x}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

const TEMPORARY: &str = ".df-tmp-";

fn temporary_name(name: &str) -> String {
    format!("{TEMPORARY}{}-{name}", unique())
}

/// Writes the file whole or not at all: readers see the old content or the
/// new one, and the last of several writers wins.
///
/// # Errors
/// The folder or the file cannot be written; nothing is left behind.
pub fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(folder)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let temporary = folder.join(temporary_name(&name));
    std::fs::write(&temporary, bytes)
        .and_then(|()| std::fs::rename(&temporary, path))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&temporary);
        })
}

/// Notes that an entry (a file, or a folder) is in use, for [`tidy`]. One
/// `stat` on most uses.
pub fn used(path: &Path) {
    let noted = std::fs::metadata(path).and_then(|m| m.modified());
    if noted.is_ok_and(|date| date.elapsed().is_ok_and(|age| age > NOTED)) {
        let _ = std::fs::File::options()
            .write(true)
            .open(path)
            .or_else(|_| std::fs::File::open(path))
            .and_then(|f| f.set_modified(SystemTime::now()));
    }
}

/// The entries of `dir` named `prefix…suffix`, with the time since their last
/// use.
fn aged(dir: &Path, prefix: &str, suffix: &str) -> Vec<(PathBuf, Duration)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            name.len() >= prefix.len() + suffix.len()
                && name.starts_with(prefix)
                && name.ends_with(suffix)
        })
        .filter_map(|e| {
            let date = e.metadata().ok()?.modified().ok()?;
            Some((e.path(), date.elapsed().unwrap_or_default()))
        })
        .collect()
}

/// Removes from `dir` the entries named `prefix…suffix` that nobody uses any
/// more: those past `most`, the least recently used first, and those unused
/// for a month. Never `keep` nor one used within the hour. Also the
/// temporary files of interrupted writes. Called when an entry is added, so
/// reading the cache costs nothing.
pub fn tidy(dir: &Path, prefix: &str, suffix: &str, most: usize, keep: Option<&Path>) {
    let remove = |path: &Path| {
        if path.is_dir() {
            let _ = std::fs::remove_dir_all(path);
        } else {
            let _ = std::fs::remove_file(path);
        }
    };
    for (path, age) in aged(dir, TEMPORARY, "") {
        if age > IN_USE {
            remove(&path);
        }
    }
    let mut entries = aged(dir, prefix, suffix);
    entries.retain(|(path, _)| {
        !path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with(TEMPORARY))
    });
    entries.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    for (i, (path, age)) in entries.into_iter().enumerate() {
        if keep != Some(path.as_path()) && age > IN_USE && (i >= most || age > UNUSED) {
            remove(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("df-cache-dir-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        crate::config::canonicalize(&dir).unwrap()
    }

    #[test]
    fn the_place_is_the_named_one_then_the_build_folder_then_the_users() {
        let root = folder("place");
        let exe = root.join("out/release/deps/t");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        let home = root.join("home");
        let named = root.join("named");
        let variables = |name: &str| -> Option<OsString> {
            match name {
                "HOME" | "LOCALAPPDATA" => Some(home.clone().into()),
                _ => None,
            }
        };
        let users = choose(&variables, build_folder_of(&exe)).unwrap();
        assert!(
            users.starts_with(&home) && users.ends_with("dartforge"),
            "{users:?}"
        );
        // Cargo's marks.
        std::fs::write(root.join("out/CACHEDIR.TAG"), "").unwrap();
        std::fs::write(root.join("out/.rustc_info.json"), "").unwrap();
        assert_eq!(
            choose(&variables, build_folder_of(&exe)),
            Some(root.join("out/dartforge"))
        );
        let with_name = |name: &str| match name {
            VARIABLE => Some(named.clone().into()),
            _ => variables(name),
        };
        assert_eq!(
            choose(&with_name, build_folder_of(&exe)),
            Some(named.clone())
        );
        // A project of the user with a folder called `target`.
        let other = root.join("app/target/release/dartforge");
        std::fs::create_dir_all(other.parent().unwrap()).unwrap();
        assert_eq!(choose(&variables, build_folder_of(&other)), Some(users));
        std::fs::write(root.join("app/Cargo.lock"), "").unwrap();
        assert_eq!(
            choose(&variables, build_folder_of(&other)),
            Some(root.join("app/target/dartforge"))
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_project_keeps_its_own_beside_the_package_config() {
        let root = folder("project");
        std::fs::create_dir_all(root.join("app/.dart_tool")).unwrap();
        std::fs::create_dir_all(root.join("app/bin")).unwrap();
        std::fs::create_dir_all(root.join("lone")).unwrap();
        let config = root.join("app/.dart_tool/package_config.json");
        std::fs::write(&config, r#"{"configVersion":2,"packages":[]}"#).unwrap();
        let entry = root.join("app/bin/main.dart");
        std::fs::write(&entry, "").unwrap();
        let beside = root.join("app/.dart_tool/dartforge");
        assert_eq!(project(&entry, None).unwrap(), beside);
        assert_eq!(
            project(&root.join("lone/a.dart"), Some(&config)).unwrap(),
            beside
        );
        assert!(!root.join("app/bin/.dart_tool").exists());
        // A file with no package: nothing appears beside it.
        std::fs::write(root.join("lone/a.dart"), "").unwrap();
        let dir = project(&root.join("lone/a.dart"), None).unwrap();
        assert!(!dir.starts_with(&root), "{dir:?}");
        assert_eq!(std::fs::read_dir(root.join("lone")).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(dir);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn several_writers_leave_one_whole_file() {
        let root = folder("writers");
        let file = root.join("sub/entry.bin");
        write(&file, &[0; 1 << 16]).unwrap();
        std::thread::scope(|s| {
            for k in 0..8u8 {
                let file = &file;
                s.spawn(move || {
                    for _ in 0..20 {
                        write(file, &vec![k; 1 << 16]).unwrap();
                        let read = std::fs::read(file).unwrap();
                        assert_eq!(read.len(), 1 << 16);
                        assert!(read.iter().all(|b| *b == read[0]));
                    }
                });
            }
        });
        let left = std::fs::read_dir(root.join("sub")).unwrap().count();
        assert_eq!(left, 1, "temporary files left behind");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn old_entries_go_and_those_in_use_stay() {
        let root = folder("tidy");
        let day = Duration::from_secs(24 * 3600);
        let make = |name: &str, age: Duration| {
            let path = root.join(name);
            std::fs::write(&path, "").unwrap();
            let file = std::fs::File::options().write(true).open(&path).unwrap();
            file.set_modified(SystemTime::now() - age).unwrap();
            path
        };
        for k in 1..=4 {
            make(&format!("sdk-{k}.bin"), day * k);
        }
        let ancient = make("sdk-ancient.bin", day * 40);
        make("sdk-now.bin", Duration::ZERO);
        make("other-9.bin", day * 40);
        make(&format!("{TEMPORARY}1-x"), day);
        make(&format!("{TEMPORARY}2-x"), Duration::ZERO);
        let names = || {
            let mut names: Vec<_> = std::fs::read_dir(&root)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        };
        // Few entries: only the unused one goes.
        tidy(&root, "sdk-", ".bin", 10, None);
        let young = format!("{TEMPORARY}2-x");
        assert_eq!(
            names(),
            [
                &young,
                "other-9.bin",
                "sdk-1.bin",
                "sdk-2.bin",
                "sdk-3.bin",
                "sdk-4.bin",
                "sdk-now.bin"
            ]
        );
        // The use is noted, so `sdk-4` is now the second most recent.
        used(&root.join("sdk-4.bin"));
        tidy(&root, "sdk-", ".bin", 2, Some(&root.join("sdk-3.bin")));
        assert_eq!(
            names(),
            [
                &young,
                "other-9.bin",
                "sdk-3.bin",
                "sdk-4.bin",
                "sdk-now.bin"
            ]
        );
        assert!(!ancient.exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn without_permission_the_work_goes_on_elsewhere() {
        use std::os::unix::fs::PermissionsExt;
        let root = folder("permission");
        let closed = root.join("closed");
        std::fs::create_dir(&closed).unwrap();
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o500)).unwrap();
        if std::fs::File::create(closed.join("root-user")).is_ok() {
            return; // the superuser writes anywhere
        }
        assert!(!writable(&closed) && !writable(&closed.join("sub")));
        assert!(write(&closed.join("a"), b"x").is_err());
        let dir = writable_or_private(closed.join("sub"), "sub").unwrap();
        assert!(!dir.starts_with(&root));
        write(&dir.join("a"), b"x").unwrap();
        // The project's folder without permission: the shared cache.
        let config = closed.join("package_config.json");
        assert!(
            !project(&closed.join("a.dart"), Some(&config))
                .unwrap()
                .starts_with(&root)
        );
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }
}
