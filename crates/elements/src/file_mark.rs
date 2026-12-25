//! What a cache remembers of a file or folder to tell a later change.
//!
//! A date and a size do not tell every change: the clock of a file system has
//! steps (two seconds on FAT, one on HFS+ and on several network file systems,
//! a few milliseconds elsewhere), and what changes twice within one step keeps
//! its date. A mark whose date is that recent also keeps a hash of the
//! content, and is compared by it until the date is old enough — the rule of
//! git's index for its "racily clean" entries. Whatever has not changed for
//! two seconds costs one `stat`, as before.
use crate::unit_cache::FileStamp;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::time::{Duration, SystemTime};

/// The longest step of the clock of a file system (FAT's).
pub const LONGEST_STEP: Duration = Duration::from_secs(2);

/// Whether a change after `seen` always gives another date than `date_ns`
/// (nanoseconds since the epoch), which the file had at `seen`.
///
/// ```
/// use std::time::{Duration, UNIX_EPOCH};
/// use dartforge_elements::file_mark::is_settled;
/// let date = 100_000_000_000; // 100 s
/// assert!(!is_settled(date, UNIX_EPOCH + Duration::from_millis(100_700)));
/// assert!(is_settled(date, UNIX_EPOCH + Duration::from_secs(102)));
/// // A date in the future (another machine's clock) tells nothing.
/// assert!(!is_settled(date, UNIX_EPOCH + Duration::from_secs(90)));
/// ```
pub fn is_settled(date_ns: u128, seen: SystemTime) -> bool {
    let seen = seen
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    date_ns.saturating_add(LONGEST_STEP.as_nanos()) <= seen
}

/// The state of a path when it was looked at. The default is that of a path
/// with nothing in it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileMark {
    /// `None`: there was nothing (or nothing readable) there.
    stamp: Option<FileStamp>,
    /// The hash of the content (of a folder, the names in it), only while the
    /// date does not tell a later change.
    content: Option<u64>,
}

/// What [`FileMark::check`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Same,
    /// The content is the same and the date became enough to tell: the next
    /// check can use this mark, without reading the content.
    Settled(FileMark),
    Changed,
}

fn hash_of(bytes: &[u8]) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

/// The hash of what is at `path` now (`None` when it cannot be read).
fn content_of(path: &Path) -> Option<u64> {
    if !path.is_dir() {
        return std::fs::read(path).ok().map(|b| hash_of(&b));
    }
    let mut names: Vec<(std::ffi::OsString, bool)> = std::fs::read_dir(path)
        .ok()?
        .flatten()
        .map(|e| (e.file_name(), e.file_type().is_ok_and(|t| t.is_dir())))
        .collect();
    names.sort();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    names.hash(&mut h);
    Some(h.finish())
}

impl FileMark {
    /// The mark of what is at `path` now. To be taken before reading what it
    /// stands for, so that a change after it is seen.
    pub fn read(path: &Path) -> FileMark {
        FileMark::read_since(path, SystemTime::now())
    }

    /// [`FileMark::read`] for who read `path` at some moment after `since`:
    /// when the date does not tell whether what was read is what is there now,
    /// [`FileMark::is_recent`] says so.
    pub fn read_since(path: &Path, since: SystemTime) -> FileMark {
        let Some((stamp, seen)) = crate::fs_cache::dated(path) else {
            return FileMark::default();
        };
        let content = (!is_settled(stamp.mtime_ns, seen.min(since)))
            .then(|| content_of(path))
            .flatten();
        FileMark {
            stamp: Some(stamp),
            content,
        }
    }

    /// The mark of the file at `path`, whose content was read as `text` at some
    /// moment after `since`: a change after that reading is seen, even one made
    /// before this call.
    pub fn of_text(path: &Path, text: &str, since: SystemTime) -> FileMark {
        match crate::fs_cache::dated(path) {
            Some((stamp, seen)) => FileMark::with(stamp, seen.min(since), text),
            None => FileMark::default(),
        }
    }

    /// The date alone does not tell a later change.
    pub fn is_recent(&self) -> bool {
        self.content.is_some()
    }

    /// The mark of a file read as `text` after `seen`, when it had `stamp`.
    pub fn with(stamp: FileStamp, seen: SystemTime, text: &str) -> FileMark {
        FileMark {
            stamp: Some(stamp),
            content: (!is_settled(stamp.mtime_ns, seen)).then(|| hash_of(text.as_bytes())),
        }
    }

    /// Whether `path` is as the mark says.
    pub fn check(&self, path: &Path) -> Check {
        self.check_dated(path, crate::fs_cache::dated(path))
    }

    /// [`FileMark::check`] with what the disk says of `path` already asked, and
    /// when.
    pub fn check_dated(&self, path: &Path, now: Option<(FileStamp, SystemTime)>) -> Check {
        if now.map(|(s, _)| s) != self.stamp {
            return Check::Changed;
        }
        let (Some(content), Some((stamp, seen))) = (self.content, now) else {
            return Check::Same;
        };
        if content_of(path) != Some(content) {
            Check::Changed
        } else if is_settled(stamp.mtime_ns, seen) {
            Check::Settled(FileMark {
                content: None,
                ..*self
            })
        } else {
            Check::Same
        }
    }

    /// Whether `path` is as the mark says; the mark settles when it can.
    pub fn still(&mut self, path: &Path) -> bool {
        self.settle(self.check(path))
    }

    /// Whether `check` found the same; the mark becomes the settled one.
    pub fn settle(&mut self, check: Check) -> bool {
        match check {
            Check::Same => true,
            Check::Settled(mark) => {
                *self = mark;
                true
            }
            Check::Changed => false,
        }
    }
}

/// What identifies the file at `path` in a key kept between runs: its size and
/// date, and its content while a date in whole seconds is too recent to tell a
/// later change (a finer clock has no two versions of a file with one date).
///
/// # Errors
/// That of reading the file or its metadata.
pub fn identity(path: &Path) -> std::io::Result<String> {
    let seen = SystemTime::now();
    let metadata = std::fs::metadata(path)?;
    identity_of(path, &metadata, seen)
}

/// [`identity`] with the metadata already read, after `seen`.
///
/// # Errors
/// That of reading the file.
pub fn identity_of(
    path: &Path,
    metadata: &std::fs::Metadata,
    seen: SystemTime,
) -> std::io::Result<String> {
    let FileStamp { mtime_ns, size } = FileStamp::of(metadata);
    if mtime_ns.is_multiple_of(1_000_000_000) && !is_settled(mtime_ns, seen) {
        let content = hash_of(&std::fs::read(path)?);
        return Ok(format!("{size}|{mtime_ns}|{content:016x}"));
    }
    Ok(format!("{size}|{mtime_ns}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes `text` with the date a file system of whole seconds would give.
    fn write_at(path: &Path, text: &str, second: SystemTime) {
        std::fs::write(path, text).unwrap();
        std::fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(second)
            .unwrap();
    }

    fn this_second() -> SystemTime {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();
        SystemTime::UNIX_EPOCH + Duration::from_secs(now.as_secs())
    }

    #[test]
    fn a_second_write_within_the_second_is_a_change() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.dart");
        let second = this_second();
        write_at(&file, "int a = 1;", second);
        let mut mark = FileMark::read(&file);
        assert!(mark.still(&file));
        write_at(&file, "int a = 2;", second);
        assert_eq!(mark.check(&file), Check::Changed);
    }

    #[test]
    fn a_write_between_the_reading_and_the_mark_is_a_change() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.dart");
        let since = SystemTime::now();
        std::fs::write(&file, "int a = 2;").unwrap();
        // The text was read before that write, and the mark comes after it.
        let mark = FileMark::of_text(&file, "int a = 1;", since);
        assert_eq!(mark.check(&file), Check::Changed);
    }

    #[test]
    fn an_old_date_needs_no_content() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.dart");
        write_at(&file, "1", this_second() - Duration::from_secs(10));
        let mark = FileMark::read(&file);
        assert_eq!(mark.content, None);
        assert_eq!(mark.check(&file), Check::Same);
        // One that was recent settles once its date is old.
        let mut recent = FileMark {
            content: content_of(&file),
            ..mark
        };
        assert_eq!(recent.check(&file), Check::Settled(mark));
        assert!(recent.still(&file));
        assert_eq!(recent, mark);
    }

    #[test]
    fn a_file_created_within_the_second_changes_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("lib");
        std::fs::create_dir(&folder).unwrap();
        let second = this_second();
        let set_date = || {
            std::fs::File::open(&folder)
                .and_then(|f| f.set_modified(second))
                .is_ok()
        };
        // Windows opens no folder this way: there the date changes by itself.
        set_date();
        let mark = FileMark::read(&folder);
        assert_eq!(mark.check(&folder), Check::Same);
        std::fs::write(folder.join("b.dart"), "").unwrap();
        set_date();
        assert_eq!(mark.check(&folder), Check::Changed);
    }

    #[test]
    fn a_missing_file_changes_when_created() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.dart");
        let mark = FileMark::read(&file);
        assert_eq!(mark.check(&file), Check::Same);
        std::fs::write(&file, "").unwrap();
        assert_eq!(mark.check(&file), Check::Changed);
    }

    #[test]
    fn a_key_tells_two_versions_of_one_second() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("tool");
        let second = this_second();
        write_at(&file, "one", second);
        let one = identity(&file).unwrap();
        write_at(&file, "two", second);
        assert_ne!(one, identity(&file).unwrap());
    }
}
