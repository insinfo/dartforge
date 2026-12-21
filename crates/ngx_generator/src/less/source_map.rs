//! Source maps: port of `source_map_output.dart` and `source_map_generator.dart`.
//! Columns are in UTF-16 code units, as in Dart.

use rustc_hash::FxHashMap;

use super::context::CssOutput;
use super::imports::ImportManager;
use super::js::utf16_len;
use super::tree::Info;

/// A mapping of a generated position to one in a source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mapping {
    pub generated_line: usize,
    pub generated_column: usize,
    pub source: usize,
    pub original_line: usize,
    pub original_column: usize,
}

/// The part of `SourceMapGenerator` (of the `source-map` package) that Less
/// uses: the mappings are added in order.
#[derive(Clone, Debug, Default)]
pub(crate) struct SourceMapGenerator {
    pub file: Option<String>,
    pub sources: Vec<String>,
    source_index: FxHashMap<String, usize>,
    contents: FxHashMap<String, String>,
    pub mappings: Vec<Mapping>,
}

impl SourceMapGenerator {
    fn new(file: Option<String>) -> SourceMapGenerator {
        SourceMapGenerator {
            file,
            ..SourceMapGenerator::default()
        }
    }

    /// The contents of the sources, in their order; `None` without any.
    pub(crate) fn sources_content(&self) -> Option<Vec<Option<String>>> {
        if self.contents.is_empty() {
            return None;
        }
        Some(
            self.sources
                .iter()
                .map(|s| self.contents.get(s).cloned())
                .collect(),
        )
    }

    fn set_source_content(&mut self, source: String, content: String) {
        self.contents.insert(source, content);
    }

    fn add_mapping(
        &mut self,
        source: &str,
        line: usize,
        column: usize,
        original_line: usize,
        original_column: usize,
    ) {
        let index = match self.source_index.get(source) {
            Some(&i) => i,
            None => {
                let i = self.sources.len();
                self.sources.push(source.to_string());
                self.source_index.insert(source.to_string(), i);
                i
            }
        };
        let mapping = Mapping {
            generated_line: line,
            generated_column: column,
            source: index,
            original_line,
            original_column,
        };
        if self.mappings.last() != Some(&mapping) {
            self.mappings.push(mapping);
        }
    }

    pub(crate) fn to_json(&self) -> String {
        let mut out = String::from("{\"version\":3,\"sources\":[");
        for (i, s) in self.sources.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            json_string(s, &mut out);
        }
        out.push_str("],\"names\":[],\"mappings\":");
        json_string(&self.encode_mappings(), &mut out);
        if let Some(file) = &self.file {
            out.push_str(",\"file\":");
            json_string(file, &mut out);
        }
        if let Some(contents) = self.sources_content() {
            out.push_str(",\"sourcesContent\":[");
            for (i, c) in contents.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                match c {
                    Some(c) => json_string(c, &mut out),
                    None => out.push_str("null"),
                }
            }
            out.push(']');
        }
        out.push('}');
        out
    }

    fn encode_mappings(&self) -> String {
        let mut out = String::new();
        let (mut line, mut column, mut source, mut original_line, mut original_column) =
            (0usize, 0i64, 0i64, 0i64, 0i64);
        let mut is_first = true;
        for m in &self.mappings {
            while line < m.generated_line {
                out.push(';');
                line += 1;
                column = 0;
                is_first = true;
            }
            if !is_first {
                out.push(',');
            }
            is_first = false;
            encode(&mut out, m.generated_column as i64 - column);
            encode(&mut out, m.source as i64 - source);
            encode(&mut out, m.original_line as i64 - original_line);
            encode(&mut out, m.original_column as i64 - original_column);
            column = m.generated_column as i64;
            source = m.source as i64;
            original_line = m.original_line as i64;
            original_column = m.original_column as i64;
        }
        out
    }
}

fn encode(out: &mut String, value: i64) {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut rest = if value < 0 {
        ((-value) << 1) | 1
    } else {
        value << 1
    };
    loop {
        let digit = rest & 31;
        rest >>= 5;
        out.push(DIGITS[(if rest > 0 { digit | 32 } else { digit }) as usize] as char);
        if rest <= 0 {
            break;
        }
    }
}

/// Dart's `jsonEncode` of a string.
pub(crate) fn json_string(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// The options of the source map of a compilation (`SourceMapOptions`).
#[derive(Clone, Debug, Default)]
pub(crate) struct SourceMapOptions {
    pub url: Option<String>,
    pub filename: Option<String>,
    pub output_filename: Option<String>,
    pub basepath: Option<String>,
    pub rootpath: Option<String>,
    pub output_source_files: bool,
    pub is_file_inline: bool,
    pub disable_annotation: bool,
}

/// A file of the output, and where its lines start.
struct Source {
    name: String,
    text: String,
    ignored: usize,
    lines: Vec<usize>,
}

impl Source {
    fn new(name: String, text: String, ignored: usize) -> Source {
        let mut lines = vec![ignored];
        let mut from = ignored.min(text.len());
        while let Some(p) = text[from..].find('\n') {
            lines.push(from + p + 1);
            from += p + 1;
        }
        Source {
            name,
            text,
            ignored,
            lines,
        }
    }

    fn locate(&self, index: Option<usize>) -> (usize, usize) {
        // As upstream, without an offset it is the end of the file.
        let length = self.text.len();
        let mut offset = index.unwrap_or(if self.ignored > 0 {
            self.ignored
        } else {
            length
        });
        offset = if offset < self.ignored {
            self.ignored
        } else {
            offset.min(length)
        };
        let line = self
            .lines
            .partition_point(|&start| start <= offset)
            .saturating_sub(1);
        let start = self.lines[line];
        let column = if offset >= start {
            utf16_len(self.text.get(start..offset).unwrap_or(""))
        } else {
            0
        };
        (line, column)
    }
}

/// The output of `genCSS` with a source map (`_SourceMapOutput`).
pub(crate) struct SourceMapOutput<'a> {
    imports: &'a ImportManager,
    pub generator: SourceMapGenerator,
    basepath: String,
    rootpath: String,
    pub css: String,
    sources: FxHashMap<String, Option<Source>>,
    line: usize,
    column: usize,
}

fn slashes(path: &str) -> String {
    path.replace('\\', "/")
}

impl<'a> SourceMapOutput<'a> {
    pub(crate) fn new(
        imports: &'a ImportManager,
        file: String,
        basepath: String,
        rootpath: String,
        output_source_files: bool,
    ) -> SourceMapOutput<'a> {
        let mut output = SourceMapOutput {
            imports,
            generator: SourceMapGenerator::new(Some(file)),
            basepath,
            rootpath,
            css: String::new(),
            sources: FxHashMap::default(),
            line: 0,
            column: 0,
        };
        if output_source_files {
            let mut entries: Vec<(&String, &String)> = imports.contents.iter().collect();
            entries.sort();
            for (filename, text) in entries {
                let ignored = imports
                    .contents_ignored_chars
                    .get(filename)
                    .copied()
                    .unwrap_or(0);
                let content = if ignored > 0 {
                    text.get(ignored..).unwrap_or("").to_string()
                } else {
                    text.clone()
                };
                let name = output.normalize_filename(filename);
                output.generator.set_source_content(name, content);
            }
        }
        output
    }

    pub(crate) fn remove_basepath(&self, path: &str) -> String {
        if self.basepath.is_empty() || !path.starts_with(&self.basepath) {
            return path.to_string();
        }
        let rest = &path[self.basepath.len()..];
        if rest.starts_with('/') || rest.starts_with('\\') {
            rest[1..].to_string()
        } else {
            rest.to_string()
        }
    }

    fn normalize_filename(&self, filename: &str) -> String {
        format!(
            "{}{}",
            self.rootpath,
            self.remove_basepath(&slashes(filename))
        )
    }
}

impl CssOutput for SourceMapOutput<'_> {
    fn add(
        &mut self,
        chunk: Option<&str>,
        file_info: Option<&Info>,
        index: Option<usize>,
        map_lines: bool,
    ) {
        // ignore adding empty strings
        let Some(chunk) = chunk.filter(|c| !c.is_empty()) else {
            return;
        };
        let filename = file_info
            .and_then(|i| i.filename.as_deref())
            .filter(|f| !f.is_empty());
        if let Some(filename) = filename {
            if !self.sources.contains_key(filename) {
                let source = self.imports.contents.get(filename).map(|text| {
                    let ignored = self
                        .imports
                        .contents_ignored_chars
                        .get(filename)
                        .copied()
                        .unwrap_or(0);
                    Source::new(self.normalize_filename(filename), text.clone(), ignored)
                });
                self.sources.insert(filename.to_string(), source);
            }
            if let Some(Some(source)) = self.sources.get(filename) {
                let (line, column) = source.locate(index);
                let name = source.name.clone();
                self.generator
                    .add_mapping(&name, self.line, self.column, line, column);
                if map_lines {
                    let count = chunk.matches('\n').count();
                    for i in 1..=count {
                        self.generator
                            .add_mapping(&name, self.line + i, 0, line + i, 0);
                    }
                }
            }
        }
        self.css.push_str(chunk);
        let mut line_start = 0;
        while let Some(p) = chunk[line_start..].find('\n') {
            self.line += 1;
            self.column = 0;
            line_start += p + 1;
        }
        self.column += utf16_len(&chunk[line_start..]);
    }

    fn is_empty(&self) -> bool {
        self.css.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mappings_encode_as_vlq() {
        let mut g = SourceMapGenerator::new(Some("out.css".into()));
        g.add_mapping("a.less", 0, 0, 0, 0);
        g.add_mapping("a.less", 0, 0, 0, 0);
        g.add_mapping("a.less", 1, 2, 3, 4);
        assert_eq!(g.encode_mappings(), "AAAA;EAGI");
        let source = Source::new("a".into(), "ab\n\u{e9}x\n".into(), 0);
        assert_eq!(source.locate(Some(6)), (1, 2));
        assert_eq!(source.locate(None), (2, 0));
    }
}
