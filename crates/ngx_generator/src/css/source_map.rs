//! Source maps (`internal/sourcemap` of esbuild, as the official compiler ports
//! it): VLQ, the maps of the files given to a bundle, and the mappings that the
//! printer makes. Lines and columns start at 0; columns count UTF-16 units.

use rustc_hash::FxHashMap;
use serde_json::Value;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_value(c: u8) -> Option<u32> {
    let index = BASE64.iter().position(|b| *b == c)?;
    u32::try_from(index).ok()
}

pub(crate) fn encode_vlq(out: &mut String, value: i64) {
    let mut vlq = if value < 0 {
        ((-value) << 1) | 1
    } else {
        value << 1
    };
    loop {
        let mut digit = vlq & 31;
        vlq >>= 5;
        if vlq != 0 {
            digit |= 32;
        }
        out.push(char::from(BASE64[digit as usize]));
        if vlq == 0 {
            break;
        }
    }
}

/// The value at `at`, and the place after it.
fn decode_vlq(text: &[u8], mut at: usize) -> (i64, usize) {
    let mut shift = 0;
    let mut result: i64 = 0;
    loop {
        let digit = i64::from(text.get(at).and_then(|c| base64_value(*c)).unwrap_or(0));
        at += 1;
        result |= (digit & 31) << shift;
        shift += 5;
        if digit & 32 == 0 {
            break;
        }
    }
    let value = result >> 1;
    (if result & 1 != 0 { -value } else { value }, at)
}

/// Whether `c` ends a line, as esbuild sees lines.
fn is_line_break(c: char) -> bool {
    matches!(c, '\n' | '\u{2028}' | '\u{2029}' | '\r')
}

/// The byte offsets where the lines of `text` start: after `\n`, `\r` (not
/// before `\n`), U+2028 and U+2029.
pub(crate) fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c == '\r' && chars.peek().is_some_and(|(_, n)| *n == '\n') {
            continue;
        }
        if is_line_break(c) {
            starts.push(i + c.len_utf8());
        }
    }
    starts
}

/// The number of UTF-16 units of `text`.
fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// Joins the mappings of the files of a bundle (`generateSourceMapForChunk` and
/// `AppendSourceMapChunk`): each chunk has the mappings of one file as if it were
/// alone, so only its first mapping and its first name are rewritten.
#[derive(Default)]
pub(crate) struct MappingsJoiner {
    out: String,
    pub names: Vec<String>,
    line: usize,
    column: usize,
    mapped_line: usize,
    generated_column: i64,
    source_index: i64,
    original_line: i64,
    original_column: i64,
    original_name: i64,
    end_column: i64,
    line_has_mapping: bool,
    last_is_null: bool,
}

impl MappingsJoiner {
    pub fn new() -> Self {
        MappingsJoiner {
            last_is_null: true,
            ..MappingsJoiner::default()
        }
    }

    pub fn mappings(self) -> (String, Vec<String>) {
        (self.out, self.names)
    }

    /// Goes past `text` in the output.
    pub fn advance(&mut self, text: &str) {
        let starts = line_starts(text);
        if starts.len() > 1 {
            self.line += starts.len() - 1;
            self.column = utf16_len(&text[starts[starts.len() - 1]..]);
        } else {
            self.column += utf16_len(text);
        }
    }

    /// Adds the mappings of `chunk`, printed here, whose first source is number
    /// `sources_index`.
    pub fn add(&mut self, chunk: &ChunkBuilder, mappings: &str, sources_index: usize) {
        let m = mappings.as_bytes();
        self.last_is_null = false;
        while self.mapped_line < self.line {
            self.out.push(';');
            self.generated_column = 0;
            self.line_has_mapping = false;
            self.mapped_line += 1;
        }
        let mut start_column = self.column as i64;
        let mut i = m.iter().take_while(|c| **c == b';').count();
        if i > 0 {
            self.out.push_str(&mappings[..i]);
            self.generated_column = 0;
            self.line_has_mapping = false;
            start_column = 0;
        }
        if self.line_has_mapping {
            self.out.push(',');
        }
        let sources_index = sources_index as i64;
        let mut value;
        (value, i) = decode_vlq(m, i);
        encode_vlq(&mut self.out, start_column + value - self.generated_column);
        (value, i) = decode_vlq(m, i);
        encode_vlq(&mut self.out, sources_index + value - self.source_index);
        (value, i) = decode_vlq(m, i);
        encode_vlq(&mut self.out, value - self.original_line);
        (value, i) = decode_vlq(m, i);
        encode_vlq(&mut self.out, value - self.original_column);
        let end = &chunk.previous;
        let names = self.names.len() as i64;
        if let Some(name) = chunk.first_name_offset {
            self.out.push_str(&mappings[i..name]);
            (value, i) = decode_vlq(m, name);
            encode_vlq(&mut self.out, value + names - self.original_name);
            self.original_name = end.original_name + names;
        }
        self.out.push_str(&mappings[i..]);
        self.names.extend(chunk.names.iter().cloned());
        let one_line = end.generated_line == 0;
        self.mapped_line += end.generated_line as usize;
        let shift = if one_line { start_column } else { 0 };
        self.generated_column = end.generated_column + shift;
        self.end_column = chunk.generated_column + shift;
        self.line_has_mapping = !mappings.ends_with(';');
        self.source_index = end.source_index + sources_index;
        self.original_line = end.original_line;
        self.original_column = end.original_column;
    }

    /// What follows the last chunk has no source.
    pub fn add_null_mapping(&mut self) {
        if self.last_is_null {
            return;
        }
        self.last_is_null = true;
        if self.line_has_mapping {
            self.out.push(',');
        }
        encode_vlq(&mut self.out, self.end_column - self.generated_column);
        self.generated_column = self.end_column;
        self.line_has_mapping = true;
    }
}

/// One mapping of a source map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mapping {
    pub generated_line: i64,
    pub generated_column: i64,
    pub source_index: i64,
    pub original_line: i64,
    pub original_column: i64,
    /// An index in the names, or -1.
    pub original_name: i64,
}

/// A source map that a style sheet comes with.
#[derive(Clone, Debug)]
pub(crate) struct InputSourceMap {
    pub sources: Vec<String>,
    /// Like `sources`; `None` for a source without its content.
    pub sources_content: Vec<Option<String>>,
    pub mappings: Vec<Mapping>,
    pub names: Vec<String>,
}

impl InputSourceMap {
    /// The mapping of a place of the output, as Mozilla's library finds it: the
    /// closest one before it on its line.
    pub fn find(&self, line: i64, column: i64) -> Option<&Mapping> {
        let index = self.mappings.partition_point(|m| {
            m.generated_line < line || m.generated_line == line && m.generated_column <= column
        });
        let mapping = self.mappings.get(index.checked_sub(1)?)?;
        (mapping.generated_line == line).then_some(mapping)
    }

    /// Reads a source map of version 3 without sections; `None` when it is not
    /// valid or has no mappings, as in esbuild.
    pub fn parse(json: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(json).ok()?;
        let map = value.as_object()?;
        let sources = map.get("sources")?.as_array()?;
        let raw_mappings = map.get("mappings")?.as_str()?;
        let mut prefix = String::new();
        if let Some(root) = map
            .get("sourceRoot")
            .and_then(Value::as_str)
            .filter(|r| !r.is_empty())
        {
            prefix = match root.rfind('/') {
                Some(slash) => root[..=slash].to_string(),
                None => format!("{root}/"),
            };
        }
        let sources: Vec<String> = sources
            .iter()
            .map(|s| s.as_str().map_or(String::new(), |s| format!("{prefix}{s}")))
            .collect();
        let content = map.get("sourcesContent").and_then(Value::as_array);
        let sources_content = (0..sources.len())
            .map(|i| content.and_then(|c| c.get(i)?.as_str().map(str::to_string)))
            .collect();
        let names: Vec<String> = match map.get("names").and_then(Value::as_array) {
            Some(names) => names
                .iter()
                .map(|n| n.as_str().unwrap_or("").to_string())
                .collect(),
            None => Vec::new(),
        };
        let mappings = decode_mappings(raw_mappings.as_bytes(), sources.len(), names.len())?;
        if sources.is_empty() || mappings.is_empty() {
            return None;
        }
        Some(InputSourceMap {
            sources,
            sources_content,
            mappings,
            names,
        })
    }
}

fn decode_mappings(raw: &[u8], sources: usize, names: usize) -> Option<Vec<Mapping>> {
    let mut mappings = Vec::new();
    let n = raw.len();
    let (mut line, mut column, mut source, mut original_line, mut original_column, mut name) =
        (0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    let mut needs_sort = false;
    let mut at = 0;
    let vlq = |at: &mut usize| -> Option<i64> {
        let mut shift = 0;
        let mut result: i64 = 0;
        loop {
            let digit = i64::from(base64_value(*raw.get(*at)?)?);
            *at += 1;
            result |= (digit & 31) << shift;
            shift += 5;
            if digit & 32 == 0 {
                break;
            }
        }
        let negate = result & 1 != 0;
        result >>= 1;
        Some(if negate { -result } else { result })
    };
    while at < n {
        if raw[at] == b';' {
            line += 1;
            column = 0;
            at += 1;
            continue;
        }
        let delta = vlq(&mut at)?;
        if delta < 0 {
            needs_sort = true;
        }
        column += delta;
        if column < 0 {
            return None;
        }
        // A mapping without a source.
        if at == n {
            break;
        }
        match raw[at] {
            b',' => {
                at += 1;
                continue;
            }
            b';' => continue,
            _ => {}
        }
        source += vlq(&mut at)?;
        if source < 0 || source >= sources as i64 {
            return None;
        }
        original_line += vlq(&mut at)?;
        if original_line < 0 {
            return None;
        }
        original_column += vlq(&mut at)?;
        if original_column < 0 {
            return None;
        }
        let mut optional_name = -1;
        if at < n && raw[at] != b',' && raw[at] != b';' {
            name += vlq(&mut at)?;
            if name < 0 || name >= names as i64 {
                return None;
            }
            optional_name = name;
        }
        if at < n {
            match raw[at] {
                b',' => at += 1,
                b';' => {}
                _ => return None,
            }
        }
        mappings.push(Mapping {
            generated_line: line,
            generated_column: column,
            source_index: source,
            original_line,
            original_column,
            original_name: optional_name,
        });
    }
    if needs_sort {
        // A stable sort, as in esbuild.
        mappings.sort_by_key(|m| (m.generated_line, m.generated_column));
    }
    Some(mappings)
}

#[derive(Clone, Copy, Default)]
struct State {
    generated_line: i64,
    generated_column: i64,
    source_index: i64,
    original_line: i64,
    original_column: i64,
    original_name: i64,
}

/// The mappings of the output of one style sheet (`sourcemap.ChunkBuilder`).
pub(crate) struct ChunkBuilder<'a> {
    source: &'a str,
    line_starts: Vec<usize>,
    input: Option<&'a InputSourceMap>,
    mappings: String,
    last_byte: u8,
    /// Where the first name is in the mappings.
    first_name_offset: Option<usize>,
    pub names: Vec<String>,
    names_map: FxHashMap<String, i64>,
    previous_name: String,
    previous: State,
    generated_column: i64,
    previous_generated_len: Option<usize>,
    previous_loc: Option<usize>,
    has_previous: bool,
    line_starts_with_mapping: bool,
    cover_lines_without_mappings: bool,
    /// What was printed and not read yet for line breaks, and its length.
    pending: String,
    output_len: usize,
}

impl<'a> ChunkBuilder<'a> {
    pub fn new(source: &'a str, input: Option<&'a InputSourceMap>) -> Self {
        ChunkBuilder {
            source,
            line_starts: line_starts(source),
            input,
            mappings: String::new(),
            last_byte: 0,
            first_name_offset: None,
            names: Vec::new(),
            names_map: FxHashMap::default(),
            previous_name: String::new(),
            previous: State::default(),
            generated_column: 0,
            previous_generated_len: None,
            previous_loc: None,
            has_previous: false,
            line_starts_with_mapping: false,
            cover_lines_without_mappings: input.is_none(),
            pending: String::new(),
            output_len: 0,
        }
    }

    /// Takes what the printer writes.
    pub fn output(&mut self, text: &str) {
        self.pending.push_str(text);
        self.output_len += text.len();
    }

    /// Maps the place of the output to `loc`, a byte offset in the source.
    pub fn add_source_mapping(&mut self, loc: usize, name: &str) {
        // No mapping twice in a row.
        if self.previous_loc == Some(loc)
            && (self.previous_generated_len == Some(self.output_len) || self.previous_name == name)
        {
            return;
        }
        self.previous_loc = Some(loc);
        self.previous_generated_len = Some(self.output_len);
        self.previous_name = name.to_string();
        let line = self.line_starts.partition_point(|start| *start <= loc) - 1;
        let start = self.line_starts[line];
        let column = utf16_len(self.source.get(start..loc.max(start)).unwrap_or(""));
        self.update_generated_line_and_column();
        if self.cover_lines_without_mappings
            && !self.line_starts_with_mapping
            && self.generated_column > 0
            && self.has_previous
        {
            let p = self.previous;
            self.append_without_remapping(
                p.generated_line,
                0,
                p.source_index,
                p.original_line,
                p.original_column,
                -1,
            );
        }
        let generated_line = self.previous.generated_line;
        let generated_column = self.generated_column;
        self.append(
            name,
            generated_line,
            generated_column,
            line as i64,
            column as i64,
        );
        self.line_starts_with_mapping = true;
    }

    /// The mappings of the chunk.
    pub fn generate(&mut self) -> String {
        self.update_generated_line_and_column();
        self.mappings.clone()
    }

    fn update_generated_line_and_column(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let pending = std::mem::take(&mut self.pending);
        let mut chars = pending.chars().peekable();
        while let Some(c) = chars.next() {
            if is_line_break(c) {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    continue;
                }
                if self.cover_lines_without_mappings
                    && !self.line_starts_with_mapping
                    && self.has_previous
                {
                    let p = self.previous;
                    self.append_without_remapping(
                        p.generated_line,
                        0,
                        p.source_index,
                        p.original_line,
                        p.original_column,
                        -1,
                    );
                }
                self.previous.generated_line += 1;
                self.previous.generated_column = 0;
                self.generated_column = 0;
                self.mappings.push(';');
                self.last_byte = b';';
                self.line_starts_with_mapping = false;
            } else {
                self.generated_column += c.len_utf16() as i64;
            }
        }
    }

    fn append(
        &mut self,
        name: &str,
        generated_line: i64,
        generated_column: i64,
        mut original_line: i64,
        mut original_column: i64,
    ) {
        let mut source_index = 0;
        let mut name = name.to_string();
        // Back to the source of the source.
        if let Some(input) = self.input {
            let Some(mapping) = input.find(original_line, original_column) else {
                return;
            };
            source_index = mapping.source_index;
            original_line = mapping.original_line;
            original_column = mapping.original_column;
            if mapping.original_name >= 0 {
                name.clone_from(&input.names[mapping.original_name as usize]);
            }
        }
        let mut name_index = -1;
        if !name.is_empty() {
            let next = self.names.len() as i64;
            name_index = *self.names_map.entry(name.clone()).or_insert_with(|| {
                self.names.push(name);
                next
            });
        }
        self.append_without_remapping(
            generated_line,
            generated_column,
            source_index,
            original_line,
            original_column,
            name_index,
        );
    }

    fn append_without_remapping(
        &mut self,
        generated_line: i64,
        generated_column: i64,
        source_index: i64,
        original_line: i64,
        original_column: i64,
        name_index: i64,
    ) {
        if self.last_byte != 0 && self.last_byte != b';' {
            self.mappings.push(',');
        }
        let p = &mut self.previous;
        encode_vlq(&mut self.mappings, generated_column - p.generated_column);
        encode_vlq(&mut self.mappings, source_index - p.source_index);
        encode_vlq(&mut self.mappings, original_line - p.original_line);
        encode_vlq(&mut self.mappings, original_column - p.original_column);
        if name_index >= 0 {
            if self.first_name_offset.is_none() {
                self.first_name_offset = Some(self.mappings.len());
            }
            encode_vlq(&mut self.mappings, name_index - p.original_name);
            p.original_name = name_index;
        }
        self.last_byte = b'A';
        p.generated_line = generated_line;
        p.generated_column = generated_column;
        p.source_index = source_index;
        p.original_line = original_line;
        p.original_column = original_column;
        self.has_previous = true;
    }
}

/// A source map of version 3, written as esbuild writes it.
pub(crate) fn source_map_json(
    sources: &[String],
    sources_content: Option<&[Option<String>]>,
    mappings: &str,
    names: &[String],
    ignore_list: &[usize],
) -> String {
    let quote = |s: &str| serde_json::to_string(s).unwrap_or_default();
    let mut out = String::from("{\n  \"version\": 3,\n  \"sources\": [");
    let list = |items: Vec<String>| items.join(", ");
    out += &list(sources.iter().map(|s| quote(s)).collect());
    out.push(']');
    if let Some(content) = sources_content {
        out += ",\n  \"sourcesContent\": [";
        out += &list(
            content
                .iter()
                .map(|c| c.as_deref().map_or_else(|| "null".to_string(), quote))
                .collect(),
        );
        out.push(']');
    }
    out += ",\n  \"mappings\": ";
    out += &quote(mappings);
    out += ",\n  \"names\": [";
    out += &list(names.iter().map(|n| quote(n)).collect());
    out.push(']');
    if !ignore_list.is_empty() {
        let indexes: Vec<String> = ignore_list.iter().map(ToString::to_string).collect();
        out += &format!(",\n  \"x_google_ignoreList\": [{}]", indexes.join(", "));
    }
    out += "\n}\n";
    out
}
