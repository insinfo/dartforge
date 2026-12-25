//! File names with characters outside ASCII.
//!
//! `ã` can be written as one code point (NFC, what a keyboard gives) or as
//! `a` and a combining tilde (NFD, what HFS+ stores). macOS opens a file by
//! either spelling, so the path an editor sends, the one an `import` names
//! and the one a folder lists may differ and still be one file. On the other
//! systems the two spellings are two files, and nothing here applies.
//!
//! The spelling the disk lists is the one paths are **compared** by
//! ([`on_disk`]); what is shown and opened stays as it was given.
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};

/// Does the system open one file by both spellings of its name?
pub const SPELLINGS_ARE_ONE_FILE: bool = cfg!(target_os = "macos");

fn composed(name: &str) -> Cow<'_, str> {
    icu_normalizer::ComposingNormalizerBorrowed::new_nfc().normalize(name)
}

/// The same name, whichever spelling each side uses.
///
/// ```
/// use dartforge_elements::file_name::same_name;
/// assert!(same_name("a\u{e7}\u{e3}o", "ac\u{327}a\u{303}o"));
/// assert!(!same_name("a\u{e7}\u{e3}o", "acao"));
/// assert!(!same_name("A\u{e7}\u{e3}o", "a\u{e7}\u{e3}o"));
/// ```
pub fn same_name(a: &str, b: &str) -> bool {
    a == b || (!(a.is_ascii() && b.is_ascii()) && composed(a) == composed(b))
}

/// The known spellings: a path ending in a name outside ASCII → the disk's,
/// when it is another one. Only for names that exist.
type Known = HashMap<PathBuf, Option<PathBuf>>;

fn known() -> &'static RwLock<Known> {
    static KNOWN: OnceLock<RwLock<Known>> = OnceLock::new();
    KNOWN.get_or_init(Default::default)
}

/// Forgets the spellings read so far: files may have been renamed.
pub fn forget() {
    if SPELLINGS_ARE_ONE_FILE {
        known().write().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

/// `path` with every name spelled as its folder lists it. Symbolic links and
/// letter case stay as given. A name that is not on the disk (an unsaved
/// document, a source generated in memory) takes its composed form, so that
/// both spellings still compare equal.
///
/// Costs nothing for an ASCII path nor outside macOS; a name outside ASCII is
/// read from the disk once.
pub fn on_disk(path: &Path) -> Cow<'_, Path> {
    if !SPELLINGS_ARE_ONE_FILE || path.as_os_str().is_ascii() || !path.is_absolute() {
        return Cow::Borrowed(path);
    }
    // The names after the last one outside ASCII have a single spelling.
    let mut head = path;
    while head.file_name().is_some_and(|n| n.is_ascii()) {
        match head.parent() {
            Some(parent) => head = parent,
            None => return Cow::Borrowed(path),
        }
    }
    match head_on_disk(head) {
        None => Cow::Borrowed(path),
        Some(spelled) => match path.strip_prefix(head) {
            Ok(tail) if !tail.as_os_str().is_empty() => Cow::Owned(spelled.join(tail)),
            _ => Cow::Owned(spelled),
        },
    }
}

/// [`on_disk`] of a path whose last name is outside ASCII; `None` when it is
/// already the disk's spelling.
fn head_on_disk(head: &Path) -> Option<PathBuf> {
    if let Some(found) = known().read().unwrap_or_else(|e| e.into_inner()).get(head) {
        return found.clone();
    }
    let name = head.file_name()?.to_str()?;
    let parent = on_disk(head.parent()?);
    let listed = listed_name(head, name);
    let exists = listed.is_some();
    let spelled = parent.join(listed.unwrap_or_else(|| composed(name).into_owned()));
    let found = (spelled.as_os_str() != head.as_os_str()).then_some(spelled);
    if exists {
        known()
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(head.to_path_buf(), found.clone());
    }
    found
}

/// The name the folder of `path` lists for it, `name` being the one given.
/// `None` when there is no such file.
fn listed_name(path: &Path, name: &str) -> Option<String> {
    let link = std::fs::symlink_metadata(path).ok()?.is_symlink();
    if !link
        && let Some(real) = std::fs::canonicalize(path)
            .ok()?
            .file_name()
            .and_then(|n| n.to_str())
    {
        // Another letter case is not another spelling.
        return Some(if same_name(real, name) { real } else { name }.to_owned());
    }
    // `canonicalize` gives a link's target; the link's own name is in the
    // folder.
    let listed = std::fs::read_dir(path.parent()?)
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .find(|listed| same_name(listed, name));
    Some(listed.unwrap_or_else(|| name.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NFC: &str = "a\u{e7}\u{e3}o";
    const NFD: &str = "ac\u{327}a\u{303}o";

    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("df-file-name-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::canonicalize(folder).unwrap()
    }

    fn listed(folder: &Path) -> Vec<PathBuf> {
        let mut all: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        all.sort();
        all
    }

    #[test]
    fn both_spellings_compare_as_the_file_the_folder_lists() {
        for (created, other) in [(NFC, NFD), (NFD, NFC)] {
            let root = folder(&format!("both-{}", created.len()));
            let sub = root.join(created);
            std::fs::create_dir(&sub).unwrap();
            std::fs::write(sub.join(format!("{created}.dart")), "").unwrap();
            let sub_listed = listed(&root).remove(0);
            let file_listed = listed(&sub_listed).remove(0);
            let given = root.join(other).join(format!("{other}.dart"));
            if given.exists() {
                assert_eq!(on_disk(&given), file_listed);
                assert_eq!(on_disk(&file_listed), file_listed);
                // An ASCII name, and one that does not exist, under it.
                assert_eq!(
                    on_disk(&root.join(other).join("b/c.dart")),
                    sub_listed.join("b/c.dart")
                );
                // A missing name has one form for both spellings.
                for given in [NFC, NFD] {
                    assert_eq!(
                        on_disk(&root.join(other).join(format!("{given}-new.dart"))),
                        sub_listed.join(format!("{NFC}-new.dart"))
                    );
                }
            } else {
                // Two files here: each path stays itself.
                assert_eq!(on_disk(&given), given);
            }
            std::fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn a_name_that_appears_later_is_read_then() {
        let root = folder("later");
        let given = root.join(NFC);
        assert_eq!(on_disk(&given), given);
        std::fs::write(root.join(NFD), "").unwrap();
        if given.exists() {
            assert_eq!(on_disk(&given), listed(&root)[0]);
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn links_and_letter_case_stay() {
        let root = folder("links");
        std::fs::create_dir(root.join("target")).unwrap();
        std::os::unix::fs::symlink("target", root.join(NFC)).unwrap();
        let link = listed(&root)
            .into_iter()
            .find(|p| !p.ends_with("target"))
            .unwrap();
        assert_eq!(on_disk(&link), link);
        assert_eq!(on_disk(&link.join("a.dart")), link.join("a.dart"));
        if root.join(NFD).exists() {
            assert_eq!(on_disk(&root.join(NFD)), link);
        }
        std::fs::write(root.join("\u{e9}t\u{e9}"), "").unwrap();
        let upper = root.join("\u{e9}T\u{e9}");
        if upper.exists() {
            assert!(on_disk(&upper).to_string_lossy().contains('T'));
        }
        std::fs::remove_dir_all(&root).unwrap();
    }
}
