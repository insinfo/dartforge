//! Where the tools keep what they can make again.
//!
//! * What depends only on the Dart SDK and on this compiler goes to one
//!   folder of the user, shared by every project ([`shared`]):
//!   `~/Library/Caches/dartforge` on macOS, `$XDG_CACHE_HOME/dartforge` or
//!   `~/.cache/dartforge` on Linux, `%LOCALAPPDATA%\dartforge` on Windows.
//!   [`VARIABLE`] (or the option `--cache-dir`, which sets it) names another
//!   place for the folder `dartforge`.
//! * What depends on a project goes to `.dart_tool/dartforge` beside its
//!   `package_config.json` ([`project`]).
//!
//! An executable of a Cargo build folder keeps its cache in that folder, so
//! the tests and scripts of the repository never touch the user's.
//!
//! Nothing here is ever an error: without a place to write, the work is done
//! again each time. Files appear whole or not at all ([`write`]), whatever
//! the number of processes, and [`tidy`] removes what older versions left.
//!
//! # What may be removed
//!
//! The place is chosen by the user, who may have anything there. So an entry
//! is removed only when all of this holds:
//!
//! * it is in a folder this program made: one that got [`MARK`] in the same
//!   step that created it, or one below it ([`ours`]). A folder that was
//!   already there is never marked: the cache goes to a new one inside it
//!   ([`own`]);
//! * its name is exactly one that this program makes ([`Names`], with at least
//!   16 hexadecimal digits of a key), and it is a file or a folder as that
//!   name says;
//! * it is not a symbolic link (or a Windows junction), nor is it reached
//!   through one below the marked folder.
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

/// 2026-01-01, before the first cache of this kind: an earlier date was
/// written with a wrong clock, and says nothing about the use.
const EARLIEST: Duration = Duration::from_secs(1_767_225_600);

/// The file that marks a folder as made by this program. Its first line is the
/// one backup tools know (<https://bford.info/cachedir/>).
pub const MARK: &str = "CACHEDIR.TAG";
const MARK_TEXT: &str = "Signature: 8a477f597d28d172789f06886806bc55
# Made by dartforge, which removes from this folder what it no longer uses.
";

const FOLDER: &str = "dartforge";

/// The shared folder, made now if it is missing ([`own`]). `None` when the
/// system names no place for it or it cannot be made.
pub fn shared() -> Option<PathBuf> {
    own(&choose(&|name| std::env::var_os(name), build_folder())?)
}

/// The Cargo build folder the running executable is in.
pub fn build_folder() -> Option<PathBuf> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER
        .get_or_init(|| build_folder_of(&std::env::current_exe().ok()?))
        .clone()
}

/// Does [`VARIABLE`] name the place of the shared folder?
pub fn is_named() -> bool {
    std::env::var_os(VARIABLE).and_then(absolute).is_some()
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
/// let dir = std::env::temp_dir().join("c");
/// let mut args = vec!["--cache-dir".into(), dir.clone().into(), "run".into()];
/// assert_eq!(take_option(&mut args).unwrap(), Some(dir));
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
        // Whatever else the user has there is not among our files.
        return Some(if named.file_name().is_some_and(|n| n == FOLDER) {
            named
        } else {
            named.join(FOLDER)
        });
    }
    if let Some(build) = build_folder {
        return Some(build.join(FOLDER));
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

fn exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// A folder, and not a link to one.
fn is_real_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

fn is_marked(dir: &Path) -> bool {
    let mark = dir.join(MARK);
    std::fs::symlink_metadata(&mark).is_ok_and(|m| m.is_file())
        && std::fs::read(&mark).is_ok_and(|text| text == MARK_TEXT.as_bytes())
}

/// Did this program make `dir`: does it, or a folder above it with no link in
/// between, have [`MARK`]?
pub fn ours(dir: &Path) -> bool {
    let Ok(dir) = std::path::absolute(dir) else {
        return false;
    };
    for at in dir.ancestors() {
        if is_marked(at) {
            return true;
        }
        if !is_real_folder(at) {
            return false;
        }
    }
    false
}

/// Makes the folder `dir`, with [`MARK`] unless one above it has it. One that
/// is already there stays as it is.
pub fn make(dir: &Path) -> std::io::Result<()> {
    if exists(dir) {
        return Ok(());
    }
    let Some(parent) = dir.parent() else {
        return std::fs::create_dir(dir);
    };
    if dir.ancestors().find(|a| exists(a)).is_some_and(ours) {
        return std::fs::create_dir_all(dir);
    }
    std::fs::create_dir_all(parent)?;
    // The folder and its mark appear together: a process that saw the folder
    // without the mark would take it for one of the user's.
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let temporary = parent.join(temporary_name(&name));
    let mark = temporary.join(MARK);
    std::fs::create_dir(&temporary)?;
    let made = std::fs::write(&mark, MARK_TEXT).and_then(|()| {
        if exists(dir) {
            return Ok(false); // another process made it first
        }
        // On Windows a scanner may still have the new file open.
        rename(&temporary, dir).map(|()| true)
    });
    if !matches!(made, Ok(true)) {
        let _ = std::fs::remove_file(&mark);
        let _ = std::fs::remove_dir(&temporary);
    }
    match made {
        Err(e) if !exists(dir) => Err(e),
        _ => Ok(()),
    }
}

/// The folder of this program at `dir`, made if it is missing. If something
/// that this program did not make is there, it is left alone and the folder is
/// `dartforge` inside it. `None` when it cannot be made.
pub fn own(dir: &Path) -> Option<PathBuf> {
    let mut dir = std::path::absolute(dir).ok()?;
    for _ in 0..8 {
        make(&dir).ok()?;
        if ours(&dir) {
            return Some(dir);
        }
        dir.push(FOLDER);
    }
    None
}

/// The exact names of one kind of entry: `prefix`, the hexadecimal digits of a
/// key, `suffix`. In the suffix `#` stands for a decimal number, `?` for one
/// hexadecimal digit and `*` for any text.
#[derive(Debug, Clone, Copy)]
pub struct Names {
    prefix: &'static str,
    digits: usize,
    suffix: &'static str,
    folders: bool,
    uppercase: bool,
}

impl Names {
    /// Files.
    pub const fn files(prefix: &'static str, digits: usize, suffix: &'static str) -> Self {
        assert!(digits >= 16, "too short to tell our names from the user's");
        Self {
            prefix,
            digits,
            suffix,
            folders: false,
            uppercase: false,
        }
    }

    /// Folders.
    pub const fn folders(prefix: &'static str, digits: usize, suffix: &'static str) -> Self {
        Self {
            folders: true,
            ..Self::files(prefix, digits, suffix)
        }
    }

    /// The key in `name`, if it is one of these names.
    ///
    /// ```
    /// use dartforge_elements::cache_dir::Names;
    /// const SDK: Names = Names::files("sdk-", 16, ".bin");
    /// assert_eq!(SDK.key("sdk-0123456789abcdef.bin"), Some("0123456789abcdef"));
    /// for other in ["sdk-1.bin", "sdk-0123456789ABCDEF.bin", "sdk-0123456789abcdef0.bin"] {
    ///     assert_eq!(SDK.key(other), None);
    /// }
    /// const PATCHED: Names = Names::files("", 16, "-*.dart");
    /// assert!(PATCHED.key("0123456789abcdef-array.dart").is_some());
    /// assert!(PATCHED.key("0123456789abcdef.dart").is_none());
    /// const UNFINISHED: Names = Names::folders("", 16, "-??.tmp.#");
    /// assert!(UNFINISHED.key("0123456789abcdef-0a.tmp.120").is_some());
    /// for other in ["-0a.tmp.", "-0a.tmp.old", "-0a.tmp.1x", "-0x.tmp.1", "-0a.tmp.1.2"] {
    ///     assert_eq!(UNFINISHED.key(&format!("0123456789abcdef{other}")), None);
    /// }
    /// ```
    pub fn key<'n>(&self, name: &'n str) -> Option<&'n str> {
        self.read(name).map(|(key, _)| key)
    }

    /// The key in `name` and the first number after it.
    fn read<'n>(&self, name: &'n str) -> Option<(&'n str, Option<&'n str>)> {
        let (key, rest) = name
            .strip_prefix(self.prefix)?
            .split_at_checked(self.digits)?;
        let letters = if self.uppercase {
            b'A'..=b'F'
        } else {
            b'a'..=b'f'
        };
        let hexadecimal = key
            .bytes()
            .all(|b| b.is_ascii_digit() || letters.contains(&b));
        let number = fits(self.suffix.as_bytes(), rest.as_bytes()).filter(|_| hexadecimal)?;
        Some((key, number.and_then(|n| std::str::from_utf8(n).ok())))
    }
}

/// Is `text` one that the suffix `pattern` of [`Names`] describes? Gives the
/// first number (`#`) in it, if there is one.
fn fits<'t>(pattern: &[u8], text: &'t [u8]) -> Option<Option<&'t [u8]>> {
    match pattern {
        [] => text.is_empty().then_some(None),
        [b'*', rest @ ..] => (1..=text.len()).find_map(|n| fits(rest, &text[n..])),
        [b'#', rest @ ..] => {
            let digits = text.iter().take_while(|b| b.is_ascii_digit()).count();
            let (number, after) = text.split_at(digits);
            fits(rest, after).filter(|_| digits > 0)?;
            Some(Some(number))
        }
        [b'?', rest @ ..] => {
            let (b'0'..=b'9' | b'a'..=b'f', after) = text.split_first()? else {
                return None;
            };
            fits(rest, after)
        }
        [byte, rest @ ..] => fits(rest, text.strip_prefix(&[*byte])?),
    }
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

/// The folder of this program at `dir` ([`own`]) when files can be created
/// there, otherwise the folder of the same use in the private one
/// ([`shared_or_private`]).
///
/// # Errors
/// There is nowhere to write, not even among the temporary files.
pub fn own_or_private(dir: &Path, name: &str) -> Result<PathBuf, String> {
    match own(dir).filter(|dir| writable(dir)) {
        Some(dir) => Ok(dir),
        None => Ok(private()?.join(name)),
    }
}

static PRIVATE: OnceLock<Option<PathBuf>> = OnceLock::new();
const PRIVATE_PREFIX: &str = "dartforge-cache-";

fn private() -> Result<PathBuf, String> {
    let made = PRIVATE.get_or_init(|| {
        let temporary = std::env::temp_dir();
        // `create_dir` refuses a name somebody else made first.
        let dir = (0..100).find_map(|_| {
            let dir = temporary.join(format!("{PRIVATE_PREFIX}{}", unique()));
            create_private_dir(&dir).ok().map(|()| dir)
        })?;
        let _ = std::fs::write(dir.join(MARK), MARK_TEXT);
        remove_abandoned(&temporary, &dir);
        Some(dir)
    });
    if let Some(dir) = made {
        used(dir);
    }
    made.clone().ok_or_else(|| {
        format!(
            "no place for temporary files in {}",
            std::env::temp_dir().display()
        )
    })
}

/// Removes the private folders of processes that did not end by [`finish`].
/// Other users of the machine may have theirs in the same place: only those of
/// the owner of `mine` go.
fn remove_abandoned(temporary: &Path, mine: &Path) {
    let named = |name: &str| name.strip_prefix(PRIVATE_PREFIX).is_some_and(is_unique);
    for (path, metadata) in listed(temporary, true, &named) {
        if path != mine
            && metadata.modified().is_ok_and(|date| age(date) > UNUSED)
            && same_owner(mine, &metadata)
            && is_marked(&path)
        {
            remove(&path);
        }
    }
}

#[cfg(unix)]
fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(0o700).create(dir)
}

#[cfg(not(unix))]
fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir(dir)
}

/// Does `other` belong to the user who owns `mine`? On Windows each user has a
/// folder of temporary files.
#[cfg(unix)]
fn same_owner(mine: &Path, other: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(mine).is_ok_and(|m| m.uid() == other.uid())
}

#[cfg(not(unix))]
fn same_owner(_: &Path, _: &std::fs::Metadata) -> bool {
    true
}

/// Removes this process's private folder, if there is one.
pub fn finish() {
    if let Some(Some(dir)) = PRIVATE.get()
        && is_real_folder(dir)
    {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The names of the folders of [`key_of`].
pub const KEYS: Names = Names::folders("", 16, "");

/// The folder for what depends on a project: `.dart_tool/dartforge` beside the
/// `package_config` in use (or the one [`crate::config::PackageConfig`] finds
/// for `entry`). Without one, or without permission there, a folder of the
/// shared cache with the project's name in it: a lone file never gets a
/// `.dart_tool` beside it. Other tools of this program keep their state there
/// too: what is to be tidied goes to a folder of its own ([`own`]) inside it.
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
    let projects = own_or_private(&shared_or_private()?.join("projects"), "projects")?;
    let dir = projects.join(key_of(&place));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    used(&dir);
    tidy(&projects, &KEYS, 64, Some(&dir));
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

fn is_unique(text: &str) -> bool {
    let decimal = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let hexadecimal = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_hexdigit());
    matches!(text.split('-').collect::<Vec<_>>()[..], [pid, nanos, next]
        if decimal(pid) && hexadecimal(nanos) && decimal(next))
}

const TEMPORARY: &str = ".df-tmp-";

fn temporary_name(name: &str) -> String {
    format!("{TEMPORARY}{}-{name}", unique())
}

fn is_temporary(name: &str) -> bool {
    let end = |rest: &str| rest.match_indices('-').nth(2).map(|(at, _)| at);
    name.strip_prefix(TEMPORARY)
        .and_then(|rest| rest.get(..end(rest)?))
        .is_some_and(is_unique)
}

/// `rename` that waits, up to a second, for the processes that have the file
/// at `to` open: Windows refuses to replace it meanwhile.
fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut wait = 1;
    loop {
        match std::fs::rename(from, to) {
            Err(e)
                if cfg!(windows)
                    && wait < 512
                    && (e.kind() == std::io::ErrorKind::PermissionDenied
                        // ERROR_SHARING_VIOLATION
                        || e.raw_os_error() == Some(32)) =>
            {
                std::thread::sleep(Duration::from_millis(wait));
                wait *= 2;
            }
            result => return result,
        }
    }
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
        .and_then(|()| rename(&temporary, path))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&temporary);
        })
}

/// Notes that an entry (a file, or a folder) is in use, for [`tidy`]. One
/// `stat` on most uses.
pub fn used(path: &Path) {
    let noted = std::fs::metadata(path).and_then(|m| m.modified());
    if noted.is_ok_and(|date| is_wrong(date) || age(date) > NOTED) {
        date_now(path);
    }
}

fn date_now(path: &Path) {
    let mut options = std::fs::File::options();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_WRITE_ATTRIBUTES; FILE_FLAG_BACKUP_SEMANTICS opens a folder.
        options.access_mode(0x100).custom_flags(0x0200_0000);
    }
    #[cfg(not(windows))]
    options.write(true);
    let _ = options
        .open(path)
        .or_else(|_| std::fs::File::open(path))
        .and_then(|f| f.set_modified(SystemTime::now()));
}

/// Was `date` written with a wrong clock (or is the clock wrong now)?
fn is_wrong(date: SystemTime) -> bool {
    date < SystemTime::UNIX_EPOCH + EARLIEST
        || date
            .duration_since(SystemTime::now())
            .is_ok_and(|ahead| ahead > IN_USE)
}

/// The time since `date`: none when the date is of no use, so that no entry
/// goes because of it.
fn age(date: SystemTime) -> Duration {
    if is_wrong(date) {
        return Duration::ZERO;
    }
    date.elapsed().unwrap_or_default()
}

/// The files or the folders of `dir` with a name of ours. Links are neither.
fn listed(
    dir: &Path,
    folders: bool,
    name_is_ours: &dyn Fn(&str) -> bool,
) -> Vec<(PathBuf, std::fs::Metadata)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(name_is_ours))
        // Of the entry itself: links are not followed.
        .filter_map(|e| Some((e.path(), e.metadata().ok()?)))
        .filter(|(_, m)| if folders { m.is_dir() } else { m.is_file() })
        .collect()
}

/// The entries of `dir` that may be removed: none unless `dir` is of this
/// program ([`ours`]).
pub fn entries(dir: &Path, names: &Names) -> Vec<(PathBuf, std::fs::Metadata)> {
    if !ours(dir) {
        return Vec::new();
    }
    entries_of_tool(dir, names)
}

/// [`entries`] without looking for the mark: for a folder inside one already
/// known to be [`ours`], and for those whose place nobody can choose
/// (`.dart_tool/dartforge/build`).
pub fn entries_of_tool(dir: &Path, names: &Names) -> Vec<(PathBuf, std::fs::Metadata)> {
    if !is_real_folder(dir) {
        return Vec::new();
    }
    listed(dir, names.folders, &|name| names.key(name).is_some())
}

/// Removes a file or a whole folder that this program made ([`ours`]). A link
/// stays, and so does what it leads to.
pub fn remove(path: &Path) {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return;
    };
    if metadata.is_dir() && ours(path) {
        let _ = std::fs::remove_dir_all(path);
    } else if metadata.is_file() && path.parent().is_some_and(ours) {
        let _ = std::fs::remove_file(path);
    }
}

/// Removes from `dir` the entries with these names that nobody uses any more:
/// those past `most`, the least recently used first, and those unused for a
/// month. Never `keep` nor one used within the hour. Also the temporary files
/// of interrupted writes. Nothing in a folder this program did not make.
/// Called when an entry is added, so reading the cache costs nothing.
pub fn tidy(dir: &Path, names: &Names, most: usize, keep: Option<&Path>) {
    if !ours(dir) {
        return;
    }
    tidy_older_versions();
    for (path, metadata) in listed(dir, false, &is_temporary) {
        if metadata.modified().is_ok_and(|date| age(date) > IN_USE) {
            remove(&path);
        }
    }
    let mut found = Vec::new();
    for (path, metadata) in entries(dir, names) {
        let Ok(date) = metadata.modified() else {
            continue;
        };
        if is_wrong(date) {
            // Its month starts now.
            date_now(&path);
        }
        found.push((age(date), path));
    }
    found.sort();
    for (i, (age, path)) in found.into_iter().enumerate() {
        if keep != Some(path.as_path()) && age > IN_USE && (i >= most || age > UNUSED) {
            remove(&path);
        }
    }
}

/// Removes from `dir` the folders of results that a process was still making
/// when it ended: up to a gigabyte each, and no process takes over the work of
/// another. The first `#` of `names` is the number of the process. Only
/// when that process is no more, and nothing in the folder changed within the
/// hour: in a container or on another machine with the same folder, the
/// numbers of the processes are others. Nothing in a folder this program did
/// not make.
pub fn remove_unfinished(dir: &Path, names: &Names) {
    for (path, metadata) in entries(dir, names) {
        let name = path.file_name().and_then(|n| n.to_str());
        let process = name.and_then(|n| names.read(n)?.1);
        if process.is_some_and(has_ended) && unchanged_for(&path, &metadata) > IN_USE {
            remove(&path);
        }
    }
}

/// The time since the last change of a folder or of a file in it. A date from
/// a wrong clock becomes today's, and the time starts now.
fn unchanged_for(folder: &Path, metadata: &std::fs::Metadata) -> Duration {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    std::iter::once((folder.to_path_buf(), metadata.modified().ok()))
        .chain(files.map(|e| {
            let date = e.metadata().ok().and_then(|m| m.modified().ok());
            (e.path(), date)
        }))
        .map(|(path, date)| match date {
            Some(date) if is_wrong(date) => {
                if std::fs::symlink_metadata(&path).is_ok_and(|m| !m.is_symlink()) {
                    date_now(&path);
                }
                Duration::ZERO
            }
            Some(date) => age(date),
            None => Duration::ZERO,
        })
        .min()
        .unwrap_or_default()
}

/// Is there no process with this number? When the system does not tell (on
/// Windows, one that cannot be asked about), there may be one. The number may
/// also be that of a new program by now: then the folder only stays longer,
/// until that program ends too.
#[cfg(unix)]
#[allow(unsafe_code)]
fn has_ended(process: &str) -> bool {
    unsafe extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    const ESRCH: i32 = 3;
    // Zero and the negative numbers are groups of processes.
    let Some(pid) = process.parse::<i32>().ok().filter(|pid| *pid > 0) else {
        return false;
    };
    // SAFETY: signal 0 sends nothing: only the existence of the process is
    // checked, and no memory is passed.
    let answer = unsafe { kill(pid, 0) };
    answer == -1 && std::io::Error::last_os_error().raw_os_error() == Some(ESRCH)
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn has_ended(process: &str) -> bool {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> RawHandle;
        fn GetExitCodeProcess(process: RawHandle, code: *mut u32) -> i32;
    }
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const ERROR_INVALID_PARAMETER: i32 = 87;
    const STILL_ACTIVE: u32 = 259;
    let Some(pid) = process.parse::<u32>().ok().filter(|pid| *pid > 0) else {
        return false;
    };
    // SAFETY: no memory is passed; the result is null or a handle that is ours
    // to close.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return std::io::Error::last_os_error().raw_os_error() == Some(ERROR_INVALID_PARAMETER);
    }
    // SAFETY: a valid handle that nothing else owns.
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    // A process that ended still has its number while somebody holds a handle.
    let mut code = STILL_ACTIVE;
    // SAFETY: a valid handle and the address of a `u32`.
    let known = unsafe { GetExitCodeProcess(handle.as_raw_handle(), &mut code) } != 0;
    known && code != STILL_ACTIVE
}

#[cfg(not(any(unix, windows)))]
fn has_ended(_: &str) -> bool {
    false
}

/// What the versions up to 24/12/2026 kept in the user's cache folder, which
/// they made without [`MARK`]: the indexes of the language server and the
/// native back end's files, these also below the name of a target.
const OLDER: [(&str, Names); 1] = [("lsp", Names::files("reference-index-", 16, ".bin"))];
const OLDER_NATIVE: [(&str, Names); 13] = [
    ("obj/tmp", Names::folders("", 32, ".#.#")),
    ("sdk", Names::folders("", 32, "")),
    ("sdk", Names::folders("", 32, ".tmp.#")),
    ("sdk_ids", Names::files("", 32, ".tsv")),
    ("sdk_ids", Names::files("", 32, ".#.tmp")),
    ("ligacao-macos", Names::folders("arm64-", 16, "")),
    ("ligacao-macos", Names::folders("arm64-", 16, ".tmp.#")),
    ("ligacao-macos", Names::folders("x86_64-", 16, "")),
    ("ligacao-macos", Names::folders("x86_64-", 16, ".tmp.#")),
    ("ligacao-windows", Names::folders("", 16, "-????????")),
    ("ligacao-windows", Names::folders("", 16, "-????????.tmp.#")),
    // Of the linker (LLVM), which tidies them only while it uses the folder.
    (
        "thinlto",
        Names {
            uppercase: true,
            ..Names::files("llvmcache-", 40, "")
        },
    ),
    ("thinlto", Names::files("llvmcache-", 40, "")),
];
const OLDER_TARGETS: [&str; 7] = [
    "",
    "x86_64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "wasm32-unknown-unknown",
];

/// Removes what older versions left in the user's cache folder and nobody has
/// used for a month: gigabytes, with the native back end. Only there, where no
/// user chose the place: never in a folder given to us nor in one of a build.
/// Called when an entry is added; at most once a day, by the date of the mark
/// of the folder that took its place.
pub fn tidy_older_versions() {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| {
        if is_named() || build_folder().is_some() {
            return;
        }
        let Some(older) = crate::distribution::user_cache() else {
            return;
        };
        let mark = older.join(FOLDER).join(MARK);
        let noted = std::fs::symlink_metadata(&mark).and_then(|m| m.modified());
        if !is_marked(&older)
            && ours(&older.join(FOLDER))
            && noted.is_ok_and(|date| is_wrong(date) || age(date) > Duration::from_secs(24 * 3600))
        {
            date_now(&mark);
            sweep_older_versions(&older);
        }
    });
}

fn sweep_older_versions(older: &Path) {
    // Every folder on the way is a real one: a link leads to other places.
    let below = |relative: &str| {
        let mut dir = older.to_path_buf();
        for part in relative.split('/').filter(|p| !p.is_empty()) {
            if !is_real_folder(&dir) {
                return None;
            }
            dir.push(part);
        }
        is_real_folder(&dir).then_some(dir)
    };
    let sweep = |relative: &str, names: &Names| {
        let Some(dir) = below(relative) else { return };
        for (path, metadata) in entries_of_tool(&dir, names) {
            // A compiled SDK notes its use in its file `pronto`.
            let dates = [Ok(metadata), std::fs::symlink_metadata(path.join("pronto"))];
            let unused = dates
                .into_iter()
                .filter_map(|m| m.ok()?.modified().ok())
                .all(|date| age(date) > UNUSED);
            if !unused {
                continue;
            }
            let _ = if names.folders {
                std::fs::remove_dir_all(&path)
            } else {
                std::fs::remove_file(&path)
            };
        }
    };
    for (dir, names) in &OLDER {
        sweep(dir, names);
    }
    for target in OLDER_TARGETS {
        let native = format!("native/{target}");
        if below(&native).is_none() {
            continue;
        }
        for (dir, names) in &OLDER_NATIVE {
            sweep(&format!("{native}/{dir}"), names);
        }
        for first in 0..=0xffu8 {
            sweep(
                &format!("{native}/obj/{first:02x}"),
                &Names::files("", 32, ".obj"),
            );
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
        // The folder of temporary files may itself be in a build folder.
        let none = |exe: &Path| build_folder_of(exe).is_none_or(|dir| !dir.starts_with(&root));
        assert!(none(&exe));
        let users = choose(&variables, None).unwrap();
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
            Some(named.join("dartforge"))
        );
        // One that is already called so is not nested again.
        let direct = |_: &str| Some(named.join("dartforge").into());
        assert_eq!(choose(&direct, None), Some(named.join("dartforge")));
        // A project of the user with a folder called `target`.
        let other = root.join("app/target/release/dartforge");
        std::fs::create_dir_all(other.parent().unwrap()).unwrap();
        assert!(none(&other));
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

    /// The old dates below are of at most 200 days: earlier ones could be before
    /// [`EARLIEST`], and would prove nothing.
    const DAY: Duration = Duration::from_secs(24 * 3600);
    const SDK: Names = Names::files("sdk-", 16, ".bin");

    fn date(path: &Path, date: SystemTime) {
        date_now(path);
        let mut options = std::fs::File::options();
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.access_mode(0x100).custom_flags(0x0200_0000);
        }
        #[cfg(not(windows))]
        options.read(true);
        options.open(path).unwrap().set_modified(date).unwrap();
    }

    fn file(path: PathBuf, age: Duration) -> PathBuf {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, path.to_string_lossy().as_bytes()).unwrap();
        date(&path, SystemTime::now() - age);
        path
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|n| n != MARK)
            .collect();
        names.sort();
        names
    }

    fn sdk(k: usize) -> String {
        format!("sdk-{k:016x}.bin")
    }

    /// A link to a folder: a junction on Windows, which needs no permission.
    fn link(to: &Path, at: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(to, at).unwrap();
        #[cfg(windows)]
        assert!(
            std::process::Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                // A `/` in a path would be an option.
                .args([at, to].map(|p| p.components().collect::<PathBuf>()))
                .output()
                .unwrap()
                .status
                .success()
        );
    }

    #[test]
    fn old_entries_go_and_those_in_use_stay() {
        let base = folder("tidy");
        let root = own(&base.join("cache")).unwrap();
        for k in 1..=4 {
            file(root.join(sdk(k)), DAY * k as u32);
        }
        let ancient = file(root.join(sdk(5)), DAY * 40);
        file(root.join(sdk(6)), Duration::ZERO);
        file(root.join("other-9.bin"), DAY * 40);
        file(root.join(format!("{TEMPORARY}1-a-0-x")), DAY);
        let young = format!("{TEMPORARY}2-b-0-x");
        file(root.join(&young), Duration::ZERO);
        // Few entries: only the unused one goes.
        tidy(&root, &SDK, 10, None);
        assert_eq!(
            names(&root),
            [
                young.clone(),
                "other-9.bin".into(),
                sdk(1),
                sdk(2),
                sdk(3),
                sdk(4),
                sdk(6)
            ]
        );
        // The use is noted, so `sdk(4)` is now the second most recent.
        used(&root.join(sdk(4)));
        tidy(&root, &SDK, 2, Some(&root.join(sdk(3))));
        assert_eq!(
            names(&root),
            [young, "other-9.bin".into(), sdk(3), sdk(4), sdk(6)]
        );
        assert!(!ancient.exists());
        // Folders too, with what is in them.
        let keys = own(&root.join("projects")).unwrap();
        for (k, age) in [(1, DAY * 40), (2, DAY), (3, DAY * 40)] {
            file(keys.join(format!("{k:016x}/sub/file")), age);
            date(&keys.join(format!("{k:016x}")), SystemTime::now() - age);
        }
        used(&keys.join(format!("{:016x}", 3)));
        tidy(&keys, &KEYS, 64, None);
        assert_eq!(names(&keys), [format!("{:016x}", 2), format!("{:016x}", 3)]);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn a_folder_that_was_there_is_never_ours() {
        let base = folder("found");
        // One of the user's with our name, an empty one, and a file.
        let found = base.join("dartforge");
        let old = file(found.join(sdk(1)), DAY * 200);
        let empty = base.join("empty");
        std::fs::create_dir(&empty).unwrap();
        let plain = file(base.join("plain"), Duration::ZERO);
        assert!(!ours(&found) && !ours(&empty));
        tidy(&found, &SDK, 0, None);
        remove(&old);
        remove(&found);
        assert!(old.exists());
        // Ours goes inside, and is found there the next time.
        let inside = own(&found).unwrap();
        assert_eq!(inside, found.join("dartforge"));
        assert_eq!(own(&found), Some(inside.clone()));
        assert_eq!(own(&empty), Some(empty.join("dartforge")));
        assert_eq!(own(&plain), None);
        assert!(!found.join(MARK).exists() && !empty.join(MARK).exists());
        // A folder below one of ours needs no mark of its own.
        let below = own(&inside.join("a/b")).unwrap();
        assert!(ours(&below) && !below.join(MARK).exists());
        // Somebody else's mark says nothing about us.
        std::fs::write(
            empty.join(MARK),
            "Signature: 8a477f597d28d172789f06886806bc55",
        )
        .unwrap();
        assert!(!ours(&empty));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn many_processes_make_one_marked_folder() {
        let base = folder("race");
        for round in 0..20 {
            let dir = base.join(round.to_string());
            std::thread::scope(|s| {
                for _ in 0..8 {
                    s.spawn(|| assert_eq!(own(&dir), Some(dir.clone())));
                }
            });
            assert!(names(&dir).is_empty());
        }
        assert_eq!(names(&base).len(), 20, "temporary folders left behind");
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn links_are_not_followed() {
        let base = folder("links");
        let outside = base.join("outside");
        let kept = [
            file(outside.join(format!("{:016x}/mine", 1)), DAY * 200),
            file(outside.join(sdk(1)), DAY * 200),
        ];
        date(
            &outside.join(format!("{:016x}", 1)),
            SystemTime::now() - DAY * 200,
        );
        let root = own(&base.join("cache")).unwrap();
        // The whole folder of a kind is a link...
        link(&outside, &root.join("projects"));
        assert!(!ours(&root.join("projects")));
        tidy(&root.join("projects"), &KEYS, 0, None);
        tidy(&root.join("projects"), &SDK, 0, None);
        // ... or one entry in it, with an old date of its own on Unix.
        let macros = own(&root.join("macros")).unwrap();
        let entry = macros.join(format!("{:016x}", 2));
        link(&outside, &entry);
        #[cfg(unix)]
        std::os::unix::fs::symlink(&kept[1], macros.join(sdk(2))).unwrap();
        assert!(entries(&macros, &KEYS).is_empty() && entries(&macros, &SDK).is_empty());
        tidy(&macros, &KEYS, 0, None);
        tidy(&macros, &SDK, 0, None);
        remove(&entry);
        assert!(std::fs::symlink_metadata(&entry).is_ok());
        // ... or a link inside an old entry: it goes, not what it leads to.
        let holder = macros.join(format!("{:016x}", 3));
        std::fs::create_dir(&holder).unwrap();
        link(&outside, &holder.join("away"));
        date(&holder, SystemTime::now() - DAY * 40);
        tidy(&macros, &KEYS, 64, None);
        assert!(!holder.exists());
        assert!(kept.iter().all(|k| k.is_file()), "{kept:?}");
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn what_older_versions_left_goes_after_a_month() {
        let base = folder("older");
        let (key, upper) = (
            "0123456789abcdef".repeat(2),
            "0123456789ABCDEF01234567".repeat(2),
        );
        let upper = &upper[..40];
        let ours = [
            "lsp/reference-index-0123456789abcdef.bin".to_string(),
            format!("native/obj/01/{key}.obj"),
            format!("native/obj/tmp/{key}.12.0/part.ll"),
            format!("native/sdk/{key}/pronto"),
            format!("native/sdk/{key}.tmp.46232/core.o"),
            format!("native/sdk_ids/{key}.tsv"),
            format!("native/sdk_ids/{key}.46232.tmp"),
            "native/ligacao-macos/arm64-0123456789abcdef/x.tbd".into(),
            "native/ligacao-windows/0123456789abcdef-01234567/x.lib".into(),
            format!("native/thinlto/llvmcache-{upper}"),
            format!("native/aarch64-unknown-linux-gnu/obj/01/{key}.obj"),
        ];
        let theirs = [
            "notes.txt".to_string(),
            "lsp/reference-index-old.bin".into(),
            "native/readme".into(),
            format!("native/{key}.obj"),
            format!("native/obj/zz/{key}.obj"),
            "native/obj/tmp/build/x".into(),
            format!("native/obj/tmp/{key}.old/x"),
            "native/sdk/3.6.2/pronto".into(),
            format!("native/sdk/{key}.tmp.old/pronto"),
            "native/ligacao-windows/0123456789abcdef-my-copy/x.lib".into(),
            "native/thinlto/other".into(),
            "projects/0123456789abcdef/main.dart".into(),
        ];
        let fill = |root: &str, age: Duration| -> PathBuf {
            let root = base.join(root);
            for name in ours.iter().chain(&theirs) {
                let path = file(root.join(name), age);
                for dir in path.ancestors().skip(1).take_while(|d| *d != root) {
                    date(dir, SystemTime::now() - age);
                }
            }
            root
        };
        let there =
            |root: &Path, names: &[String]| names.iter().filter(|n| root.join(n).is_file()).count();
        let old = fill("old", DAY * 40);
        sweep_older_versions(&old);
        assert_eq!(
            (there(&old, &ours), there(&old, &theirs)),
            (0, theirs.len())
        );
        let recent = fill("recent", DAY * 20);
        sweep_older_versions(&recent);
        assert_eq!(there(&recent, &ours), ours.len());
        // A compiled SDK that is old but in use.
        let used_sdk = fill("used", DAY * 40);
        let sdk = format!("native/sdk/{key}/pronto");
        date(&used_sdk.join(&sdk), SystemTime::now() - DAY);
        // Links on the way.
        let away = fill("away", DAY * 40);
        std::fs::remove_dir_all(used_sdk.join("lsp")).unwrap();
        std::fs::remove_dir_all(used_sdk.join("native/obj/01")).unwrap();
        link(&away.join("lsp"), &used_sdk.join("lsp"));
        link(&away.join("native/obj/01"), &used_sdk.join("native/obj/01"));
        sweep_older_versions(&used_sdk);
        assert!(used_sdk.join(&sdk).is_file());
        assert_eq!(there(&away, &ours), ours.len());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn unfinished_results_go_when_their_process_is_no_more() {
        const UNFINISHED: Names = Names::folders("", 32, ".tmp.#");
        let base = folder("unfinished");
        let root = own(&base.join("sdk")).unwrap();
        // A process that ended, and one that did not: this one.
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--list")
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let ended = child.id();
        child.wait().unwrap();
        drop(child);
        let alive = std::process::id();
        assert!(has_ended(&ended.to_string()) && !has_ended(&alive.to_string()));
        for number in ["", "0", "-5", "99999999999999"] {
            assert!(!has_ended(number), "{number}");
        }
        // Always there (the system's own on Windows), and as a rule one that
        // this user may not ask about.
        assert!(!has_ended(if cfg!(windows) { "4" } else { "1" }));
        const LINK: Names = Names::folders("", 16, "-????????.tmp.#");
        let name = "0123456789abcdef-01234567.tmp.89";
        assert_eq!(LINK.read(name), Some((&name[..16], Some("89"))));
        let key = |k: u32| format!("{k:032x}");
        let make = |name: String, age: Duration, newest: Duration| {
            let dir = root.join(name);
            file(dir.join("core.o"), age);
            file(dir.join("async.o"), newest);
            date(&dir, SystemTime::now() - age);
            dir
        };
        let hour = DAY / 24;
        let gone = [
            make(format!("{}.tmp.{ended}", key(1)), hour * 2, hour * 2),
            make(format!("{}.tmp.{ended}", key(2)), DAY * 200, DAY),
        ];
        let kept = [
            // In use: its process is there, or it changed within the hour.
            make(format!("{}.tmp.{alive}", key(3)), DAY * 200, DAY * 200),
            make(format!("{}.tmp.{ended}", key(4)), hour / 2, hour * 2),
            make(format!("{}.tmp.{ended}", key(5)), DAY * 200, hour / 2),
            // Not names of ours.
            make(key(6), DAY * 200, DAY * 200),
            make(format!("{}.tmp.old", key(7)), DAY * 200, DAY * 200),
            make(format!("{}.tmp.{ended}.1", key(8)), DAY * 200, DAY * 200),
            make(format!("mine.tmp.{ended}"), DAY * 200, DAY * 200),
        ];
        let away = file(base.join("away/core.o"), DAY * 200);
        let linked = root.join(format!("{}.tmp.{ended}", key(9)));
        link(&base.join("away"), &linked);
        let plain = file(root.join(format!("{}.tmp.{ended}", key(10))), DAY * 200);
        // The clock was wrong when it was made: its hour starts now.
        let wrong = make(format!("{}.tmp.{ended}", key(11)), DAY * 200, DAY * 200);
        date(&wrong.join("core.o"), SystemTime::now() + DAY * 200);
        for _ in 0..2 {
            remove_unfinished(&root, &UNFINISHED);
            assert!(gone.iter().all(|d| !d.exists()));
            assert!(
                kept.iter()
                    .chain([&wrong])
                    .all(|d| d.join("core.o").is_file())
            );
            assert!(away.is_file() && plain.is_file());
            assert!(std::fs::symlink_metadata(&linked).is_ok());
        }
        let redated = std::fs::metadata(wrong.join("core.o")).unwrap().modified();
        assert!(!is_wrong(redated.unwrap()));
        // In a folder that this program did not make, nothing.
        let found = base.join("found");
        std::fs::create_dir(&found).unwrap();
        let theirs = make(format!("../found/{}.tmp.{ended}", key(1)), DAY, DAY);
        remove_unfinished(&found, &UNFINISHED);
        assert!(theirs.join("core.o").is_file());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn only_abandoned_private_folders_go() {
        let base = folder("private");
        let private = |name: &str, marked: bool, age: Duration| {
            let dir = base.join(format!("{PRIVATE_PREFIX}{name}"));
            if marked {
                assert_eq!(own(&dir), Some(dir.clone()));
            }
            file(dir.join("projects/x"), age);
            date(&dir, SystemTime::now() - age);
            dir
        };
        let mine = private("1-a-0", true, DAY * 40);
        let abandoned = private("2-a-0", true, DAY * 40);
        let kept = [
            private("3-a-0", true, DAY),
            private("4-a-0", false, DAY * 40),
            private("notes", true, DAY * 40),
        ];
        let away = base.join(format!("{PRIVATE_PREFIX}5-a-0"));
        link(&kept[2], &away);
        remove_abandoned(&base, &mine);
        assert!(!abandoned.exists());
        assert!(mine.join("projects/x").is_file());
        assert!(kept.iter().all(|k| k.join("projects/x").is_file()));
        assert!(std::fs::symlink_metadata(&away).is_ok());
        #[cfg(unix)]
        {
            // What the system has there belongs to another user.
            let root = std::fs::symlink_metadata("/").unwrap();
            let own_uid = same_owner(&mine, &std::fs::symlink_metadata(&kept[0]).unwrap());
            use std::os::unix::fs::MetadataExt;
            let me = std::fs::symlink_metadata(&mine).unwrap().uid();
            assert!(own_uid && same_owner(&mine, &root) == (me == root.uid()));
        }
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn a_wrong_clock_removes_nothing() {
        let base = folder("clock");
        let root = own(&base.join("cache")).unwrap();
        let now = SystemTime::now();
        let epoch = SystemTime::UNIX_EPOCH;
        let dates = [
            now + DAY * 4000,
            now + DAY,
            now + DAY / 48,
            epoch + DAY,
            epoch + DAY * 9000,
        ];
        for (k, d) in dates.into_iter().enumerate() {
            date(&file(root.join(sdk(k)), Duration::ZERO), d);
        }
        let temporary = file(root.join(format!("{TEMPORARY}1-a-0-x")), Duration::ZERO);
        date(&temporary, now + DAY * 4000);
        for _ in 0..2 {
            tidy(&root, &SDK, 0, None);
            assert_eq!(names(&root).len(), dates.len() + 1);
        }
        // From now on they have a date to grow old from.
        for k in [0, 1, 3, 4] {
            let date = std::fs::metadata(root.join(sdk(k))).unwrap().modified();
            assert!(!is_wrong(date.unwrap()), "{k}");
        }
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn only_whole_temporary_names_are_ours() {
        assert!(is_temporary(&temporary_name("a-b.bin")));
        for other in [".df-tmp-", ".df-tmp-notes", ".df-tmp-1-2-x-3"] {
            assert!(!is_temporary(other), "{other}");
        }
        assert!(is_unique(&unique()) && !is_unique("1-2") && !is_unique("backup-a-1"));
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
        let dir = own_or_private(&closed.join("sub"), "sub").unwrap();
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
        // The only test with a private folder: nothing of it stays.
        finish();
        assert!(!dir.exists());
    }
}
