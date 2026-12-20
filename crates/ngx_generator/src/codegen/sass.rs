//! Sass style sheets, compiled only when the caller asks for it.
//!
//! The official compiler has a port of Dart Sass 1.108.2, and `dartforge-sass`
//! has a mode for that version that is not equal to it in every sheet (see
//! `docs/GERADOR-NGX.md`). Nothing here proves that the two agree on a given
//! one, so [`Compiler::allow_sass`] is off by default.
//!
//! [`Compiler::allow_sass`]: crate::emit::Compiler::allow_sass

use std::cell::Cell;
use std::io;
use std::path::{Path, PathBuf};

use super::record_resource;
use crate::fingerprint::FileState;
use dartforge_sass::{DartSassVersion, Fs, NullLogger, Options, StdFs};

/// The language of a style sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Language {
    Css,
    Scss,
    Sass,
    Less,
}

impl Language {
    /// The language of a file, from its extension in any case.
    pub fn of_path(path: &str) -> Self {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        match name.rsplit_once('.') {
            Some((stem, extension)) if !stem.is_empty() => {
                Self::of_name(&extension.to_ascii_lowercase()).unwrap_or(Language::Css)
            }
            _ => Language::Css,
        }
    }

    /// The language with the name that `ngx.json` uses.
    pub fn of_name(name: &str) -> Option<Self> {
        Some(match name {
            "css" => Language::Css,
            "scss" => Language::Scss,
            "sass" => Language::Sass,
            "less" => Language::Less,
            _ => return None,
        })
    }
}

/// Why a sheet has no CSS.
pub(super) enum Failure {
    Unsupported(&'static str),
    Error(String),
}

/// The files of one compilation. The entry sheet comes from memory.
#[derive(Debug)]
struct Files<'a> {
    entry: &'a Path,
    source: &'a str,
    /// Whether the official compiler would rewrite URLs of a loaded sheet.
    rebases: Cell<bool>,
}

/// Notes that the sheet depends on what is at `path`. The same file has to be
/// there the next time: another one with the same content, reached through a link,
/// may load other sheets.
fn record(path: &Path) {
    record_resource(&path.to_string_lossy(), FileState::entry(path));
}

impl Fs for Files<'_> {
    fn is_dir(&self, path: &Path) -> bool {
        record(path);
        StdFs.is_dir(path)
    }

    fn is_file(&self, path: &Path) -> bool {
        record(path);
        StdFs.is_file(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        if path == self.entry {
            return Ok(self.source.as_bytes().to_vec());
        }
        record(path);
        let bytes = StdFs.read(path)?;
        let has_url = bytes.windows(4).any(|w| w.eq_ignore_ascii_case(b"url("));
        if has_url && path.parent() != self.entry.parent() {
            self.rebases.set(true);
        }
        Ok(bytes)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        StdFs.canonicalize(path)
    }
}

/// Compiles a sheet in the directory of `file`.
pub(super) fn compile(source: &str, file: &Path, language: Language) -> Result<String, Failure> {
    // The extension selects the syntax. The name is only in messages.
    let entry = match language {
        Language::Css => return Ok(source.to_string()),
        Language::Less => return Err(Failure::Unsupported("Less style sheet")),
        Language::Scss => file.with_file_name("ngx-style.scss"),
        Language::Sass => file.with_file_name("ngx-style.sass"),
    };
    let files = Files {
        entry: &entry,
        source,
        rebases: Cell::new(false),
    };
    let options = Options::default()
        .fs(&files)
        .logger(&NullLogger)
        .version(DartSassVersion::V1_108_2)
        .allows_charset(false);
    let css = dartforge_sass::from_path(&entry, &options);
    if files.rebases.get() {
        return Err(Failure::Unsupported(
            "url() in a Sass sheet of another directory",
        ));
    }
    let mut css = css.map_err(|e| Failure::Error(format!("Sass: {e}")))?;
    if css.ends_with('\n') {
        css.pop();
    }
    Ok(css)
}

#[cfg(test)]
mod tests {
    use super::Language;

    #[test]
    fn languages_come_from_the_extension() {
        assert_eq!(Language::of_path("a/b.SCSS"), Language::Scss);
        assert_eq!(Language::of_path("a/b.sass"), Language::Sass);
        assert_eq!(Language::of_path("a.scss/b"), Language::Css);
        assert_eq!(Language::of_path("a/.scss"), Language::Css);
        assert_eq!(Language::of_path("a/b.less"), Language::Less);
        assert_eq!(Language::of_path("a/b"), Language::Css);
    }
}
