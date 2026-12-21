//! Less style sheets, as the official compiler compiles them
//! (`_compileLess` of `stylesheet_compiler.dart`, with the files of
//! `less_files.dart`): the port of less.js in `crate::less`, `rewriteUrls:
//! 'all'`, the include paths, and imports looked for by the file manager of
//! Less, then as esbuild resolves those of CSS (`node_modules`), and as
//! `package:` URLs. Every file looked for is recorded (found or missing).

use std::path::Path;

use rustc_hash::FxHashMap;

use super::node_modules;
use super::style_resources::join;
use super::{read_resource, record_resource, with_resources};
use crate::css;
use crate::emit::Compiler;
use crate::fingerprint;
use crate::less::{self, Fail, LessFiles, LessOptions, SourceMapOptions};

/// The CSS of a Less sheet, and its map when one was asked for.
pub(super) struct Compiled {
    pub css: String,
    pub map: Option<css::InputSourceMap>,
}

/// Why a Less sheet has no CSS.
pub(super) enum Failure {
    /// What the port does not do.
    Unsupported(String),
    /// The error of the compilation, at a line and column (in UTF-16 code
    /// units) of a file; the entry sheet when `path` is `None`.
    Error {
        message: String,
        path: Option<String>,
        line: usize,
        column: usize,
    },
}

/// The name of a file in a compilation, with `/` separators.
fn less_name(path: &str) -> String {
    if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path.to_string()
    }
}

/// A URL: not the drive of a Windows path (`^[a-zA-Z][a-zA-Z0-9+.-]+:`).
fn is_url(path: &str) -> bool {
    let b = path.as_bytes();
    if !b.first().is_some_and(u8::is_ascii_alphabetic) {
        return false;
    }
    let rest = b[1..]
        .iter()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'.' | b'-'))
        .count();
    rest >= 1 && b.get(1 + rest) == Some(&b':')
}

/// The files of a compilation (`LessCompilationFiles`).
struct Files<'a> {
    c: &'a Compiler,
}

impl Files<'_> {
    /// The path of the file `name` of a compilation.
    fn path_of(&self, name: &str) -> String {
        join(&self.c.root, name)
    }
}

impl LessFiles for Files<'_> {
    fn read_text(&self, path: &str) -> Option<String> {
        if is_url(path) {
            return None;
        }
        read_resource(&self.path_of(path))
    }

    fn read_bytes(&self, path: &str) -> Option<Vec<u8>> {
        if is_url(path) {
            return None;
        }
        let file = self.path_of(path);
        let (state, bytes) = fingerprint::read(Path::new(&file));
        record_resource(&file, state);
        bytes
    }

    fn canonicalize(&self, path: &str) -> String {
        less_name(&self.path_of(path))
    }

    fn require_resolve(&self, specifier: &str) -> Option<String> {
        if is_url(specifier) {
            return None;
        }
        let found = node_modules::resolve(&self.c.resources, specifier, &self.c.root)?;
        Some(less_name(&found.path))
    }

    fn resolve_import(&self, path: &str, current_directory: &str) -> Option<String> {
        if path.starts_with("package:") {
            for url in [path.to_string(), format!("{path}.less")] {
                let Some(file) = self.c.program.packages.file_path(&url) else {
                    continue;
                };
                if read_resource(&file).is_some() {
                    return Some(less_name(&file));
                }
            }
            return None;
        }
        if is_url(path) {
            return None;
        }
        // As in the CLI, also one that a `browser` map disables.
        let found =
            node_modules::resolve(&self.c.resources, path, &self.path_of(current_directory))?;
        Some(less_name(&found.path))
    }
}

/// The map of a Less compilation as an esbuild input source map.
fn input_map(map: &less::SourceMapGenerator) -> css::InputSourceMap {
    css::InputSourceMap {
        sources: map
            .sources
            .iter()
            .map(|s| crate::paths::file_uri(Path::new(s)))
            .collect(),
        sources_content: map.sources_content().unwrap_or_default(),
        mappings: map
            .mappings
            .iter()
            .map(|m| css::Mapping {
                generated_line: m.generated_line as i64,
                generated_column: m.generated_column as i64,
                source_index: m.source as i64,
                original_line: m.original_line as i64,
                original_column: m.original_column as i64,
                original_name: -1,
            })
            .collect(),
        names: Vec::new(),
    }
}

/// The stack of a compilation: the evaluation of Less recurses (up to the
/// depth it refuses, `less::eval::MAX_DEPTH`).
const STACK: usize = 256 << 20;

/// Compiles the Less sheet `source`, the file `entry_path` (or the one that
/// declares an inline sheet), with a source map when `map`.
pub(super) fn compile(
    c: &Compiler,
    source: &str,
    entry_path: &str,
    map: bool,
) -> Result<Compiled, Failure> {
    let options = LessOptions {
        filename: Some(less_name(entry_path)),
        paths: c
            .include_paths
            .iter()
            .map(|p| less_name(&join(&c.root, p)))
            .collect(),
        rewrite_urls: 2,
        source_map: map.then(|| SourceMapOptions {
            basepath: Some(String::new()),
            output_source_files: true,
            disable_annotation: true,
            ..SourceMapOptions::default()
        }),
        ..LessOptions::default()
    };
    let run = || {
        with_resources(|| {
            let files = Files { c };
            let mut log = None;
            less::render(
                source,
                &options,
                Some(&files),
                &mut log,
                &FxHashMap::default(),
            )
        })
    };
    let (result, reads) = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, run)
            .map(|handle| handle.join())
    })
    .map_err(|e| Failure::Unsupported(format!("a thread for Less ({e})")))?
    .map_err(|_| Failure::Unsupported("a Less compilation that failed unexpectedly".into()))?;
    for (path, state) in reads {
        record_resource(&path, state);
    }
    finish(c, result)
}

fn finish(c: &Compiler, result: Result<less::LessResult, Fail>) -> Result<Compiled, Failure> {
    match result {
        Ok(result) => Ok(Compiled {
            css: result.css,
            map: result.map.as_ref().map(input_map),
        }),
        Err(Fail::Refused(feature)) => Err(Failure::Unsupported(feature)),
        Err(Fail::Less(e)) => {
            let (line, column) = match e.line {
                Some(line) => (line - 1, e.column.max(0) as usize),
                None => (0, 0),
            };
            let files = Files { c };
            let path = e.filename.as_deref().map(|f| files.path_of(f));
            Err(Failure::Error {
                message: e.message.clone(),
                path,
                line,
                column,
            })
        }
    }
}

/// The byte offset of the 0-based `line` and `column` (in UTF-16 code units)
/// of `text`, clamped to the line (`_CollectingLogger._offset`).
pub(super) fn offset_of(text: &str, line: usize, column: usize) -> usize {
    let mut start = 0;
    for _ in 0..line {
        match text[start..].find('\n') {
            Some(p) => start += p + 1,
            None => return text.len(),
        }
    }
    let line_end = text[start..].find('\n').map_or(text.len(), |p| start + p);
    let mut left = column;
    for (i, ch) in text[start..line_end].char_indices() {
        if left == 0 {
            return start + i;
        }
        left = left.saturating_sub(ch.len_utf16());
    }
    line_end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_and_offsets() {
        assert!(is_url("http://x"));
        assert!(is_url("data:x"));
        assert!(!is_url("C:/x"));
        assert!(!is_url("/a/b"));
        assert_eq!(offset_of("ab\ncd", 1, 1), 4);
        assert_eq!(offset_of("ab\ncd", 1, 9), 5);
        assert_eq!(offset_of("ab\ncd", 3, 0), 5);
        assert_eq!(offset_of("\u{e9}b", 0, 1), 2);
    }
}
