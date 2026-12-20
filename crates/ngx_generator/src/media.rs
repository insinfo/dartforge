//! The copies of the files that styles name, in `web/media`.
//!
//! The application can have files of its own there, so the official compiler keeps
//! the names that it wrote in `.dart_tool/ngx/media.txt`, and only deletes a file
//! that is listed and still has the content that its name tells. Both compilers
//! use the same list.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use crate::codegen::style_resources::{MEDIA, Media, asset_hash, hash_in_name};
use crate::fingerprint::{self, FileState, Kind};

/// All the files that `web/media` needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MediaFiles {
    root: PathBuf,
    /// The path of each file, by the name of the copy.
    files: BTreeMap<String, String>,
    /// Whether a library is refused: the official compiler knows what it needs.
    is_partial: bool,
}

/// What a write did.
#[derive(Debug, Default)]
pub(crate) struct Copied {
    pub written: Vec<PathBuf>,
    pub deleted: Vec<PathBuf>,
    /// The list and the copies, as they are now.
    pub states: Vec<(PathBuf, FileState)>,
}

/// Whether the name is one that a compiler may have written. It must not name a
/// file of another directory.
fn is_copy(name: &str) -> bool {
    let is_reserved = |c: char| c == '/' || cfg!(windows) && matches!(c, '\\' | ':');
    hash_in_name(name).is_some() && !name.contains(is_reserved) && !name.contains('\0')
}

/// Whether there is a Sass or Less sheet in `directory`. The official compiler makes a CSS
/// file of it, which can name files too.
fn has_preprocessed(directory: &Path) -> bool {
    let Ok(entries) = fs::read_dir(directory) else {
        return false;
    };
    entries.flatten().any(|e| {
        let path = e.path();
        match e.file_type() {
            Ok(ty) if ty.is_dir() => has_preprocessed(&path),
            _ => {
                let is_one = |e: &OsStr| {
                    let names = ["scss", "sass", "less"];
                    names.iter().any(|name| e.eq_ignore_ascii_case(name))
                };
                path.extension().is_some_and(is_one)
            }
        }
    })
}

impl MediaFiles {
    pub(crate) fn new<'m>(
        root: &Path,
        media: impl Iterator<Item = &'m Media>,
        is_partial: bool,
    ) -> Self {
        MediaFiles {
            root: root.to_path_buf(),
            files: media.map(|m| (m.name.clone(), m.source.clone())).collect(),
            is_partial,
        }
    }

    /// Copies the files that are not there and deletes the copies that nothing
    /// needs any more.
    pub(crate) fn write(&self) -> io::Result<Copied> {
        let mut done = Copied::default();
        let list = self.root.join(".dart_tool/ngx/media.txt");
        let known: BTreeSet<String> = match fs::read_to_string(&list) {
            Ok(text) => {
                let names = text.lines().filter(|name| is_copy(name));
                names.map(str::to_string).collect()
            }
            Err(_) => BTreeSet::new(),
        };
        let directory = self.root.join("web").join(MEDIA);
        for (name, source) in &self.files {
            let copy = directory.join(name);
            if self.copy(&copy, name, source)? {
                done.written.push(copy);
            }
        }
        let mut unused: Vec<&String> = known
            .iter()
            .filter(|name| !self.files.contains_key(*name))
            .collect();
        // Something else may need them.
        if !unused.is_empty() && (self.is_partial || has_preprocessed(&self.root.join("web"))) {
            unused.clear();
        }
        for name in &unused {
            let copy = directory.join(name);
            match fs::read(&copy) {
                Ok(bytes) if Some(asset_hash(&bytes).as_str()) == hash_in_name(name) => {}
                _ => continue,
            }
            fs::remove_file(&copy)?;
            // It only goes away when it is empty.
            let _ = fs::remove_dir(&directory);
            done.deleted.push(copy);
        }
        let mut names = known.clone();
        names.retain(|name| !unused.contains(&name));
        names.extend(self.files.keys().cloned());
        if names != known {
            if names.is_empty() {
                fs::remove_file(&list)?;
            } else {
                let text: String = names.iter().map(|name| format!("{name}\n")).collect();
                fs::create_dir_all(list.parent().unwrap_or(&list))?;
                fs::write(&list, text)?;
            }
        }
        let copies = self.files.keys().map(|name| directory.join(name));
        for path in [list].into_iter().chain(copies) {
            let mut state = FileState::entry(&path);
            if state.kind == Kind::Entry && state.stat == [0; 4] {
                // It was just written: the content tells whether it changes.
                state = fingerprint::read(&path).0;
            }
            done.states.push((path, state));
        }
        Ok(done)
    }

    /// Writes a copy that is not there. Returns whether it was written.
    fn copy(&self, copy: &Path, name: &str, source: &str) -> io::Result<bool> {
        // The copy has its content in its name.
        let size = |path: &Path| fs::metadata(path).ok().filter(fs::Metadata::is_file);
        if let (Some(a), Some(b)) = (size(copy), size(source.as_ref()))
            && a.len() == b.len()
        {
            return Ok(false);
        }
        let bytes = match fs::read(source) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
        };
        // It changed after the styles were compiled: the next generation gives it
        // another name.
        if Some(asset_hash(&bytes).as_str()) != hash_in_name(name) {
            return Ok(false);
        }
        fs::create_dir_all(copy.parent().unwrap_or(copy))?;
        fs::write(copy, bytes)?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{MediaFiles, is_copy};
    use crate::codegen::style_resources::{Media, asset_hash};

    #[test]
    fn a_name_of_the_list_is_one_of_a_copy() {
        for (name, is) in [
            ("a-3KIEXZKG.png", true),
            ("a.png", false),
            ("../a-3KIEXZKG.png", false),
            ("a/b-3KIEXZKG.png", false),
        ] {
            assert_eq!(is_copy(name), is, "{name}");
        }
    }

    #[test]
    fn only_the_copies_that_nothing_needs_are_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("web")).unwrap();
        let media = |name: &str, text: &str| {
            let source = root.join(name);
            fs::write(&source, text).unwrap();
            Media {
                name: format!("{name}-{}", asset_hash(text.as_bytes())),
                source: source.to_str().unwrap().to_string(),
            }
        };
        let all = [media("a", "1"), media("b", "2"), media("c", "3")];
        let write = |n: usize, is_partial| {
            let files = MediaFiles::new(root, all[n..].iter(), is_partial);
            let done = files.write().unwrap();
            assert_eq!(done.states.len(), all.len() - n + 1);
            (done.written.len(), done.deleted.len())
        };
        let list = || fs::read_to_string(root.join(".dart_tool/ngx/media.txt"));
        let copy = |i: usize| root.join("web/media").join(&all[i].name);
        assert_eq!(write(0, false), (3, 0));
        assert_eq!(write(0, false), (0, 0));
        // A refused library may need it.
        assert_eq!(write(1, true), (0, 0));
        assert_eq!(list().unwrap().lines().count(), 3);
        // So may a global sheet.
        for name in ["web/styles.scss", "web/styles.less"] {
            fs::write(root.join(name), "").unwrap();
            assert_eq!(write(1, false), (0, 0));
            fs::remove_file(root.join(name)).unwrap();
        }
        assert_eq!(write(1, false), (0, 1));
        assert!(!copy(0).exists() && copy(1).exists());
        // This one is not a copy any more.
        fs::write(copy(1), "edited").unwrap();
        assert_eq!(write(2, false), (0, 0));
        assert!(copy(1).exists());
        assert_eq!(list().unwrap(), format!("{}\n", all[2].name));
        fs::remove_file(copy(1)).unwrap();
        assert_eq!(write(3, false), (0, 1));
        assert!(list().is_err() && !root.join("web/media").exists());
    }
}
