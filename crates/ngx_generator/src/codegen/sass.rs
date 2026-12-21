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

use std::sync::LazyLock;

use regex::Regex;

use super::record_resource;
use crate::css;
use crate::fingerprint::FileState;
use dartforge_sass::{DartSassVersion, Fs, NullLogger, Options, SingleMapping, StdFs};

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
    /// Whether a source map is written.
    maps: bool,
    /// Whether a loaded sheet is reached through a symbolic link, with `maps`.
    links: Cell<bool>,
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
        let canonical = StdFs.canonicalize(path)?;
        // The official compiler names a sheet by its path, not by the target of
        // its links: the URL in the map would be another one.
        if self.maps && canonical != lexical(path) {
            self.links.set(true);
        }
        Ok(canonical)
    }
}

/// `path` without its `.` and `..` parts, as `package:path` normalizes it.
fn lexical(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            part => out.push(part),
        }
    }
    out
}

/// The CSS of a compiled sheet, and its map when one was asked for.
pub(super) struct Compiled {
    pub css: String,
    pub map: Option<css::InputSourceMap>,
}

/// Compiles a sheet in the directory of `file`, with its source map when `map`.
pub(super) fn compile(
    source: &str,
    file: &Path,
    language: Language,
    map: bool,
) -> Result<Compiled, Failure> {
    // The extension selects the syntax. The name is only in messages.
    let entry = match language {
        Language::Css => {
            let css = source.to_string();
            return Ok(Compiled { css, map: None });
        }
        Language::Less => return Err(Failure::Unsupported("Less style sheet")),
        Language::Scss => file.with_file_name("ngx-style.scss"),
        Language::Sass => file.with_file_name("ngx-style.sass"),
    };
    let files = Files {
        entry: &entry,
        source,
        rebases: Cell::new(false),
        maps: map,
        links: Cell::new(false),
    };
    let options = Options::default()
        .fs(&files)
        .logger(&NullLogger)
        .version(DartSassVersion::V1_108_2)
        .allows_charset(false);
    let compiled = if map {
        let compiled = dartforge_sass::from_path_with_source_map(&entry, &options);
        compiled.map(|(css, map)| (css, Some(map)))
    } else {
        dartforge_sass::from_path(&entry, &options).map(|css| (css, None))
    };
    if files.rebases.get() {
        return Err(Failure::Unsupported(
            "url() in a Sass sheet of another directory",
        ));
    }
    if files.links.get() {
        return Err(Failure::Unsupported(
            "source maps of a Sass sheet loaded through a symbolic link",
        ));
    }
    let (mut css, map) = compiled.map_err(|e| Failure::Error(format!("Sass: {e}")))?;
    if map.is_none() && css.ends_with('\n') {
        css.pop();
    }
    let map = match map {
        Some(map) => Some(input_map(map, &entry, file)?),
        None => None,
    };
    Ok(Compiled { css, map })
}

/// The map of a Sass compilation as an esbuild input source map, as the
/// official compiler converts its `SingleMapping`: the sources are the URLs of
/// the sheets (the entry one is `file`) and their text.
fn input_map(
    map: SingleMapping,
    entry: &Path,
    file: &Path,
) -> Result<css::InputSourceMap, Failure> {
    let entry = entry.to_string_lossy();
    let mut sources = Vec::with_capacity(map.sources.len());
    let mut sources_content = Vec::with_capacity(map.sources.len());
    for (path, text) in map.sources {
        // `SourceFile` of Dart also ends a line at a lone `\r`.
        let bytes = text.as_bytes();
        let lone_cr =
            (0..bytes.len()).any(|i| bytes[i] == b'\r' && bytes.get(i + 1) != Some(&b'\n'));
        if lone_cr {
            return Err(Failure::Unsupported(
                "source maps of a Sass sheet with a carriage return that does not end a line with a line feed",
            ));
        }
        let path = if path == entry {
            file
        } else {
            Path::new(&path)
        };
        sources.push(crate::paths::file_uri(path));
        sources_content.push(Some(join_rebased_urls(&text)));
    }
    let mappings = map.mappings.into_iter().map(|m| css::Mapping {
        generated_line: m.generated_line as i64,
        generated_column: m.generated_column as i64,
        source_index: m.source as i64,
        original_line: m.source_line as i64,
        original_column: m.source_column as i64,
        original_name: -1,
    });
    Ok(css::InputSourceMap {
        sources,
        sources_content,
        mappings: mappings.collect(),
        names: Vec::new(),
    })
}

/// `joinRebasedUrls` of the official compiler: the markers that its importer
/// leaves between the directory of a partial and a URL become `/`.
fn join_rebased_urls(css: &str) -> String {
    static REBASED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"([^"'()]*)\|\|file:"#).expect("valid regex"));
    if !css.contains("||file:") {
        return css.to_string();
    }
    REBASED.replace_all(css, "${1}/").into_owned()
}

#[cfg(test)]
mod tests {
    use super::Language;

    #[test]
    fn rebased_urls_are_joined_as_in_the_official_compiler() {
        let css = "a { b: url(\"x||file:y.png\") url(z) }\n/* p||file:q */";
        let joined = super::join_rebased_urls(css);
        assert_eq!(joined, "a { b: url(\"x/y.png\") url(z) }\n/* p/q */");
    }

    #[test]
    fn the_map_follows_variables_into_the_sheets_that_declare_them() {
        let dir = tempfile::tempdir().unwrap();
        // The project root has no links, as `Compiler` makes it.
        let root = crate::paths::canonical(dir.path()).unwrap();
        let partial = "$g: 4px;\n@mixin m($p: $g) { padding: $p; }\n";
        std::fs::write(root.join("_b.scss"), partial).unwrap();
        let file = root.join("a.scss");
        let source = "@use 'b';\n.x { @include b.m; }\n";
        let compiled = super::compile(source, &file, Language::Scss, true)
            .ok()
            .unwrap();
        assert_eq!(compiled.css, ".x {\n  padding: 4px;\n}");
        let map = compiled.map.unwrap();
        let partial_path = root.join("_b.scss");
        let sources = [file.as_path(), partial_path.as_path()].map(crate::paths::file_uri);
        assert_eq!(map.sources, sources);
        let contents = [Some(source.to_string()), Some(partial.to_string())];
        assert_eq!(map.sources_content, contents);
        let at = |m: &crate::css::Mapping| {
            let generated = (m.generated_line, m.generated_column);
            (
                generated,
                m.source_index,
                m.original_line,
                m.original_column,
            )
        };
        let mappings: Vec<_> = map.mappings.iter().map(at).collect();
        // `.x`, `padding` in the mixin, and `4px` where `$g` is declared.
        assert_eq!(
            mappings,
            [((0, 0), 0, 1, 0), ((1, 2), 1, 1, 19), ((1, 11), 1, 0, 4)]
        );
    }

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
