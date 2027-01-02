//! The limit of what the compiler keeps in the user's cache
//! ([`crate::distribution::user_cache`]): each version of it, each SDK and each project
//! leaves its own entries there, and nobody looks at that folder (CLI13). What
//! `DARTFORGE_CACHE_DIR` names, and the `target/` of a build, are of who made them.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// What a name of a folder of the cache is.
pub enum Entry {
    /// A finished entry.
    Whole,
    /// The file that a process writes before it gives it the name of the entry.
    Unfinished,
}

/// The entries of one kind that a folder of the user's cache keeps.
pub struct Kept {
    /// How many stay, the last used ones.
    pub most: usize,
    /// How long nobody used one that goes. Zero where each use reads the whole entry at
    /// once; [`used`] dates an entry once a day, so less than that says nothing.
    pub rest: Duration,
    /// What the compiler calls so. `None`: the entry is not ours, and stays.
    pub name: fn(&str) -> Option<Entry>,
}

/// Whether `text` is a key of `digits` hexadecimal digits, as the compiler writes it.
pub fn is_key(text: &str, digits: usize) -> bool {
    text.len() == digits && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `path` is in the cache of the user, or in the folder that takes its place
/// ([`crate::distribution::private_folder`]), and in none that the user named. Nothing is
/// made for the question.
fn of_user(path: &Path) -> bool {
    let named = [
        "DARTFORGE_CACHE_DIR",
        "DARTFORGE_NATIVE_CACHE",
        "CARGO_TARGET_DIR",
    ];
    let named = (named.iter().filter_map(std::env::var_os))
        .any(|dir| !dir.is_empty() && path.starts_with(dir));
    !named
        && (crate::distribution::user_cache().is_some_and(|cache| path.starts_with(cache))
            || crate::distribution::in_private_folder(path))
}

/// Dates `file`, a file of the user's cache that is read, for [`Kept::limit`].
pub fn used(file: &Path) {
    if of_user(file) {
        used_in(file);
    }
}

/// [`used`] for a folder of the compiler outside the user's cache
/// ([`Kept::limit_in`]).
pub fn used_in(file: &Path) {
    date(file, SystemTime::now());
}

fn date(file: &Path, now: SystemTime) {
    let old = std::fs::metadata(file)
        .and_then(|m| m.modified())
        // A date in the future is the one of a wrong clock.
        .is_ok_and(|date| now.duration_since(date).map_or(true, |age| age > DAY));
    if old && let Ok(file) = std::fs::File::options().append(true).open(file) {
        let _ = file.set_modified(now);
    }
}

/// When `entry` was last used: the date of a file, and the newest one of the files inside a
/// folder, or its own when it has none. `None` for a link, which is not ours.
fn last_use(entry: &Path) -> Option<SystemTime> {
    let found = std::fs::symlink_metadata(entry).ok()?;
    if !found.is_dir() {
        return found.is_file().then(|| found.modified().ok())?;
    }
    let inside = std::fs::read_dir(entry).into_iter().flatten().flatten();
    (inside.filter_map(|e| last_use(&e.path())).max()).or_else(|| found.modified().ok())
}

impl Kept {
    /// Removes from `dir`, after the new entry `written`, those that are too many. Does
    /// nothing outside the user's cache. What cannot be removed stays for the next time.
    pub fn limit(&self, dir: &Path, written: &Path) {
        if of_user(dir) {
            self.limit_in(dir, written);
        }
    }

    /// [`Kept::limit`] for a folder of the compiler outside the user's cache, such as
    /// one in the `.dart_tool` of a project.
    pub fn limit_in(&self, dir: &Path, written: &Path) {
        self.limit_at(dir, written, SystemTime::now());
    }

    /// [`Kept::limit`] where a run makes many entries: only after the first one.
    pub fn limit_once(&self, dir: &Path, written: &Path) {
        static DONE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
        let mut done = DONE.lock().unwrap_or_else(PoisonError::into_inner);
        if !done.iter().any(|d| d == dir) {
            done.push(dir.to_path_buf());
            drop(done);
            self.limit(dir, written);
        }
    }

    fn limit_at(&self, dir: &Path, written: &Path, now: SystemTime) {
        let mut whole: Vec<(SystemTime, PathBuf)> = Vec::new();
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let Some(kind) = entry.file_name().to_str().and_then(self.name) else {
                continue;
            };
            let path = entry.path();
            // A clock that went back may have made it the oldest one.
            if written.starts_with(&path) {
                continue;
            }
            let Some(date) = last_use(&path) else {
                continue;
            };
            match kind {
                Entry::Whole => whole.push((date, path)),
                // A process that died left it.
                Entry::Unfinished => {
                    if now.duration_since(date).is_ok_and(|age| age > DAY) {
                        remove(&path);
                    }
                }
            }
        }
        whole.sort();
        let extra = (whole.len() + 1).saturating_sub(self.most);
        for (date, path) in whole.iter().take(extra) {
            // Another process may have used it since.
            if now.duration_since(*date).is_ok_and(|age| age >= self.rest)
                && last_use(path) == Some(*date)
            {
                remove(path);
            }
        }
    }
}

fn remove(entry: &Path) {
    let _ = if entry.is_dir() {
        std::fs::remove_dir_all(entry)
    } else {
        std::fs::remove_file(entry)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEPT: Kept = Kept {
        most: 3,
        rest: Duration::from_secs(7 * 24 * 60 * 60),
        name: |name| match name.split_once('.') {
            None => is_key(name, 16).then_some(Entry::Whole),
            Some((key, "tmp")) => is_key(key, 16).then_some(Entry::Unfinished),
            Some(_) => None,
        },
    };

    /// A folder of the test with files, each one as old as it says, in days.
    fn folder(name: &str, now: SystemTime, files: &[(&str, u32)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("df-kept-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (file, days) in files {
            let path = root.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let written = std::fs::File::create(&path).unwrap();
            written.set_modified(now - DAY * *days).unwrap();
        }
        root
    }

    fn names(root: &Path) -> Vec<String> {
        let entries = std::fs::read_dir(root).unwrap();
        let mut names: Vec<_> = entries
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn the_last_used_entries_stay_and_only_ours_go() {
        let now = SystemTime::now();
        let root = folder(
            "old",
            now,
            &[
                ("0000000000000001/a/b.dart", 40),
                ("0000000000000002/b.dart", 30),
                ("0000000000000003/b.dart", 50),
                ("0000000000000004/b.dart", 10),
                ("0000000000000005", 400),
                // Not names of the compiler.
                ("000000000000000A/b.dart", 90),
                ("00000000000000001/b.dart", 90),
                ("photos/b.jpg", 90),
                ("0000000000000001.dart", 90),
                // Another file with the same text, used today.
                ("0000000000000003/c.dart", 0),
                // A process that died, and one that writes now.
                ("0000000000000006.tmp", 2),
                ("0000000000000007.tmp", 0),
            ],
        );
        // The new one is the oldest for a clock that went back.
        KEPT.limit_at(&root, &root.join("0000000000000005"), now);
        let left = [
            "00000000000000001",
            "0000000000000001.dart",
            "0000000000000003",
            "0000000000000004",
            "0000000000000005",
            "0000000000000007.tmp",
            "000000000000000A",
            "photos",
        ];
        assert_eq!(names(&root), left);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn what_was_used_in_the_last_days_stays() {
        let now = SystemTime::now();
        let keys: Vec<String> = (0..9).map(|n| format!("{n:016x}")).collect();
        let files: Vec<(&str, u32)> = keys.iter().map(|k| (k.as_str(), 6)).collect();
        let root = folder("recent", now, &files);
        let written = root.join(&keys[0]);
        KEPT.limit_at(&root, &written, now);
        assert_eq!(names(&root), keys);
        // The use of one of them dates it, and two days later the others are too old.
        date(&root.join(&keys[4]), now);
        KEPT.limit_at(&root, &written, now + DAY * 2);
        let left = names(&root);
        assert_eq!(left.len(), 3);
        assert!(left.contains(&keys[0]) && left.contains(&keys[4]));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn nothing_goes_through_a_link() {
        let now = SystemTime::now();
        let root = folder("link", now, &[("elsewhere/b.dart", 90)]);
        let cache = root.join("cache");
        std::fs::create_dir(&cache).unwrap();
        let links: Vec<String> = (0..5).map(|n| format!("{n:016x}")).collect();
        for link in &links {
            std::os::unix::fs::symlink(root.join("elsewhere"), cache.join(link)).unwrap();
        }
        KEPT.limit_at(&cache, &root, now);
        assert_eq!(names(&cache), links);
        assert_eq!(names(&root.join("elsewhere")), ["b.dart"]);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
