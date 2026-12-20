//! Writes a style sheet and the ones that it imports as one (the CSS parts of
//! `internal/linker/linker.go`).

use rustc_hash::{FxHashMap, FxHashSet};

use super::ast::*;
use super::compat::Targets;
use super::lexer::{Log, Message, T};
use super::parser::parse;
use super::printer::{escape_closing_tag, print, print_url};

/// What a URL of a style sheet is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Url {
    /// A `url()`.
    Resource,
    /// An `@import` that stays.
    Import,
    /// A `url()` that loads nothing.
    Unused,
}

impl Url {
    fn of(r: &ImportRecord) -> Self {
        if r.is_unused {
            Url::Unused
        } else if r.is_url {
            Url::Resource
        } else {
            Url::Import
        }
    }
}

/// A style sheet of a bundle.
#[derive(Clone, Debug, Default)]
pub(crate) struct File {
    pub css: String,
    /// The name in the comment before its rules.
    pub name: Option<String>,
    /// The path in `node_modules` of one that is not of the project. Empty for the
    /// others.
    pub package: String,
}

/// The style sheets of a bundle, by index. An index always has the same one.
pub(crate) trait Files {
    fn file(&self, index: usize) -> &File;
    /// What is written for the `url` at the offset `at` of a style sheet.
    fn rewrite(&mut self, from: usize, url: &str, at: usize, kind: Url) -> String;
    /// The style sheet that the `@import` of `url` at the offset `at` names. `None`
    /// when the browser loads it.
    fn import(&mut self, from: usize, url: &str, at: usize) -> Option<usize>;
}

#[derive(Debug, Default)]
pub(crate) struct Bundle {
    pub css: String,
    /// Each one with the index of its style sheet.
    pub messages: Vec<(usize, Message)>,
}

/// The records in the order of the style sheet. The parser may read a token twice.
fn in_order(mut records: Vec<ImportRecord>) -> Vec<ImportRecord> {
    records.reverse();
    records.sort_by_key(|r| r.start);
    records.dedup_by_key(|r| r.start);
    records
}

fn records_of(css: &str) -> Vec<ImportRecord> {
    let mut records = Vec::new();
    parse(&mut Log::default(), css, None, &mut records);
    in_order(records)
}

/// The URL of each `@import` of `css` and its offset.
pub(crate) fn imports(css: &str) -> Vec<(String, usize)> {
    let records = records_of(css).into_iter().filter(|r| !r.is_url);
    records.map(|r| (r.path, r.start)).collect()
}

/// `css` with other URLs, and the rest as it is. `None` when they are the same.
pub(crate) fn rewrite_urls(
    css: &str,
    mut rewrite: impl FnMut(&str, usize, Url) -> String,
) -> Option<String> {
    let mut out: Option<String> = None;
    let mut copied = 0;
    for r in records_of(css).iter().filter(|r| r.is_url) {
        let url = rewrite(&r.path, r.start, Url::of(r));
        if url == r.path {
            continue;
        }
        let out = out.get_or_insert_default();
        out.push_str(&css[copied..r.start]);
        out.push_str(&print_url(&url));
        copied = r.end;
    }
    let mut out = out?;
    out.push_str(&css[copied..]);
    Some(out)
}

/// `css` written for the browsers of `targets`.
pub(crate) fn lowered(css: &str, targets: Option<&Targets>) -> String {
    struct One(File);
    impl Files for One {
        fn file(&self, _: usize) -> &File {
            &self.0
        }
        fn rewrite(&mut self, _: usize, url: &str, _: usize, _: Url) -> String {
            url.to_string()
        }
        fn import(&mut self, _: usize, _: &str, _: usize) -> Option<usize> {
            None
        }
    }
    let file = File {
        css: css.to_string(),
        ..File::default()
    };
    bundle(&mut One(file), 0, targets).css
}

struct Parsed {
    ast: Ast,
    /// The style sheet of each import record.
    imports: FxHashMap<usize, usize>,
}

struct Scan<'a> {
    files: &'a mut dyn Files,
    targets: Option<&'a Targets>,
    records: Vec<ImportRecord>,
    parsed: FxHashMap<usize, Parsed>,
    seen: FxHashSet<usize>,
    messages: Vec<(usize, Message)>,
}

impl Scan<'_> {
    fn parse(&mut self, index: usize) {
        if !self.seen.insert(index) {
            return;
        }
        let mut log = Log::default();
        let first = self.records.len();
        let css = &self.files.file(index).css;
        let ast = parse(&mut log, css, self.targets, &mut self.records);
        let last = self.records.len();
        let messages = log.0.into_iter().map(|m| (index, m));
        self.messages.extend(messages);
        let mut imports = FxHashMap::default();
        for i in first..last {
            let r = &self.records[i];
            let (path, start, kind) = (r.path.clone(), r.start, Url::of(r));
            if !r.is_url
                && let Some(imported) = self.files.import(index, &path, start)
            {
                self.parse(imported);
                imports.insert(i, imported);
                continue;
            }
            let url = self.files.rewrite(index, &path, start, kind);
            if url != path {
                let r = &mut self.records[i];
                r.is_quoted = !url.is_empty() && !url.starts_with("data:");
                r.path = url;
            }
        }
        self.parsed.insert(index, Parsed { ast, imports });
    }
}

/// A part of the bundle, in the conditions of the imports that lead to it.
#[derive(Clone, Debug)]
struct Entry {
    kind: Kind,
    conditions: Vec<ImportConditions>,
}

#[derive(Clone, Debug)]
enum Kind {
    Source(usize),
    Layers(Vec<Vec<String>>),
    External(String),
}

/// Writes the style sheet `entry` and the ones that it imports.
pub(crate) fn bundle(files: &mut dyn Files, entry: usize, targets: Option<&Targets>) -> Bundle {
    let mut scan = Scan {
        files,
        targets,
        records: Vec::new(),
        parsed: FxHashMap::default(),
        seen: FxHashSet::default(),
        messages: Vec::new(),
    };
    scan.parse(entry);
    let order = css_order(&scan, entry);
    let Scan {
        files,
        mut records,
        parsed,
        messages,
        ..
    } = scan;

    let mut has_charset = false;
    let mut asts: Vec<(Vec<Rule>, Option<usize>)> = Vec::new();
    for e in order {
        match e.kind {
            Kind::Layers(names) => {
                let rules = if names.is_empty() {
                    Vec::new()
                } else {
                    vec![Rule::new(0, R::AtLayer { names, rules: None })]
                };
                asts.push((wrap(rules, &e.conditions), None));
            }
            Kind::External(mut path) => {
                let mut import = |path: String, conditions: Option<&ImportConditions>| {
                    records.push(ImportRecord {
                        path,
                        start: 0,
                        end: 0,
                        is_url: false,
                        is_unused: false,
                        is_quoted: false,
                    });
                    let data = R::AtImport {
                        record: records.len() - 1,
                        conditions: conditions.cloned(),
                    };
                    let rule = Rule::new(0, data);
                    let (css, _) = print(std::slice::from_ref(&rule), &records);
                    (rule, css)
                };
                // Conditions in others are kept with style sheets in URLs.
                for conditions in e.conditions.iter().skip(1).rev() {
                    let (_, css) = import(path, Some(conditions));
                    path = shortest_data_url("text/css", css.trim().as_bytes());
                }
                let (rule, _) = import(path, e.conditions.first());
                asts.push((vec![rule], None));
            }
            Kind::Source(file) => {
                // It may be there again with other conditions.
                let rules = parsed.get(&file).map(|p| p.ast.rules.clone());
                let rules = rules.unwrap_or_default();
                let mut kept = Vec::with_capacity(rules.len());
                let mut did_find_import = false;
                for rule in rules {
                    match &rule.data {
                        R::AtCharset(_) => has_charset = true,
                        R::AtImport { .. } => {
                            if !did_find_import {
                                did_find_import = true;
                                // Those layers already are in the order.
                                kept.retain(|r: &Rule| !matches!(r.data, R::AtLayer { .. }));
                            }
                        }
                        _ => kept.push(rule),
                    }
                }
                asts.push((wrap(kept, &e.conditions), Some(file)));
            }
        }
    }

    let mut css = String::new();
    let mut newline_before_comment = false;
    if has_charset {
        css.push_str("@charset \"UTF-8\";\n");
        newline_before_comment = true;
    }
    let mut legal_comments = Vec::new();
    for (rules, file) in asts {
        let (text, comments) = print(&rules, &records);
        if let Some(file) = file.map(|i| files.file(i)) {
            if !comments.is_empty() {
                legal_comments.push((file.package.clone(), comments));
            }
            if let Some(name) = &file.name {
                if newline_before_comment {
                    css.push('\n');
                }
                css.push_str(&format!("/* {name} */\n"));
            }
        }
        newline_before_comment |= !text.is_empty();
        css.push_str(&text);
    }
    if !css.is_empty() && !css.ends_with('\n') {
        css.push('\n');
    }
    write_legal_comments(&legal_comments, &mut css);
    Bundle { css, messages }
}

/// The parts of the bundle in the order that the cascade needs.
fn css_order(scan: &Scan, entry: usize) -> Vec<Entry> {
    struct Visit<'a, 's> {
        scan: &'a Scan<'s>,
        order: Vec<Entry>,
        has_external: bool,
    }
    impl Visit<'_, '_> {
        fn visit(&mut self, index: usize, visited: &mut Vec<usize>, wrapping: &[ImportConditions]) {
            // A cycle.
            if visited.contains(&index) {
                return;
            }
            let Some(file) = self.scan.parsed.get(&index) else {
                return;
            };
            visited.push(index);
            let mut push = |kind, conditions: &[ImportConditions]| {
                self.order.push(Entry {
                    kind,
                    conditions: conditions.to_vec(),
                });
            };
            if !file.ast.layers_pre_import.is_empty() {
                push(Kind::Layers(file.ast.layers_pre_import.clone()), wrapping);
            }
            for rule in &file.ast.rules {
                let R::AtImport { record, conditions } = &rule.data else {
                    continue;
                };
                let nested = [wrapping, conditions.as_slice()].concat();
                match file.imports.get(record) {
                    Some(imported) => self.visit(*imported, visited, &nested),
                    None => {
                        let path = self.scan.records[*record].path.clone();
                        self.order.push(Entry {
                            kind: Kind::External(path),
                            conditions: nested,
                        });
                        self.has_external = true;
                    }
                }
            }
            self.order.push(Entry {
                kind: Kind::Source(index),
                conditions: wrapping.to_vec(),
            });
            visited.pop();
        }
    }
    let mut visit = Visit {
        scan,
        order: Vec::new(),
        has_external: false,
    };
    visit.visit(entry, &mut Vec::new(), &[]);
    let mut order = visit.order;

    // The browser only takes an `@import` at the start.
    if visit.has_external {
        let mut is_layer_prefix = true;
        let (hoisted, rest): (Vec<Entry>, Vec<Entry>) = order.into_iter().partition(|e| {
            let is_layers = matches!(e.kind, Kind::Layers(_));
            let is_hoisted = matches!(e.kind, Kind::External(_)) || is_layers && is_layer_prefix;
            is_layer_prefix &= is_layers;
            is_hoisted
        });
        order = [hoisted, rest].concat();
    }

    let layers_of = |index: usize| {
        let file = scan.parsed.get(&index);
        file.map(|f| f.ast.layers_post_import.clone())
            .unwrap_or_default()
    };
    // Of the copies of a file, only the last one counts. The others have its
    // layers.
    let mut sources: FxHashMap<usize, Vec<usize>> = FxHashMap::default();
    let mut externals: FxHashMap<String, Vec<usize>> = FxHashMap::default();
    for i in (0..order.len()).rev() {
        let (duplicates, layers) = match &order[i].kind {
            Kind::Layers(_) => continue,
            Kind::Source(file) => (sources.entry(*file).or_default(), layers_of(*file)),
            Kind::External(path) => (externals.entry(path.clone()).or_default(), Vec::new()),
        };
        let is_masked = |j: &usize| is_redundant(&order[i].conditions, &order[*j].conditions);
        if duplicates.iter().any(is_masked) {
            order[i].kind = Kind::Layers(layers);
        } else {
            duplicates.push(i);
        }
    }

    // `@layer` has its effect at the first copy.
    let mut out: Vec<Entry> = Vec::new();
    let mut layers_seen: Vec<(Vec<Vec<String>>, Vec<usize>)> = Vec::new();
    'entries: for mut e in order {
        if let Kind::Layers(layers) = &mut e.kind {
            let is_anonymous =
                |c: &ImportConditions| matches!(c.layers.as_slice(), [t] if t.children.is_none());
            if let Some(i) = e.conditions.iter().position(is_anonymous) {
                e.conditions.truncate(i);
                layers.clear();
            }
            if layers.is_empty() {
                let last = e.conditions.iter().rposition(|c| !c.layers.is_empty());
                e.conditions.truncate(last.map_or(0, |i| i + 1));
            }
            if e.conditions.is_empty() && layers.is_empty() {
                continue;
            }
        }
        let is_layers = matches!(e.kind, Kind::Layers(_));
        let key = match &e.kind {
            Kind::Source(file) => layers_of(*file),
            Kind::Layers(layers) => layers.clone(),
            Kind::External(_) => Vec::new(),
        };
        let known = layers_seen.iter().position(|(k, _)| *k == key);
        let known = known.unwrap_or_else(|| {
            layers_seen.push((key, Vec::new()));
            layers_seen.len() - 1
        });
        let duplicates = &mut layers_seen[known].1;
        for j in (0..duplicates.len()).rev() {
            let index = duplicates[j];
            if !is_redundant(&e.conditions, &out[index].conditions) {
                continue;
            }
            if !is_layers {
                // The same layers, just before: what follows replaces them.
                if j + 1 == duplicates.len()
                    && index + 1 == out.len()
                    && matches!(out[index].kind, Kind::Layers(_))
                    && are_equal(&e.conditions, &out[index].conditions)
                {
                    duplicates.pop();
                    out.pop();
                    break;
                }
                out.push(e);
            }
            continue 'entries;
        }
        duplicates.push(out.len());
        out.push(e);
    }

    let mut merged: Vec<Entry> = Vec::new();
    for e in out {
        if let Kind::Layers(layers) = &e.kind
            && let Some(previous) = merged.last_mut()
            && let Kind::Layers(before) = &mut previous.kind
            && are_equal(&previous.conditions, &e.conditions)
        {
            before.extend(layers.iter().cloned());
            continue;
        }
        merged.push(e);
    }
    merged
}

fn are_equal(a: &[ImportConditions], b: &[ImportConditions]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            tokens_equal_ignoring_whitespace(&a.layers, &b.layers)
                && tokens_equal_ignoring_whitespace(&a.supports, &b.supports)
                && queries_equal_ignoring_whitespace(&a.queries, &b.queries)
        })
}

/// Whether the later of two imports of a file masks the earlier one: it applies
/// where the earlier one does.
fn is_redundant(earlier: &[ImportConditions], later: &[ImportConditions]) -> bool {
    later.len() <= earlier.len()
        && earlier.iter().zip(later).all(|(a, b)| {
            let same_supports = tokens_equal_ignoring_whitespace(&a.supports, &b.supports);
            let same_media = queries_equal_ignoring_whitespace(&a.queries, &b.queries);
            tokens_equal_ignoring_whitespace(&a.layers, &b.layers)
                && (same_supports && same_media
                    || same_media && b.supports.is_empty()
                    || same_supports && b.queries.is_empty())
        })
}

/// Puts rules in the conditions of the imports that lead to them.
fn wrap(mut rules: Vec<Rule>, conditions: &[ImportConditions]) -> Vec<Rule> {
    let known = |at_token: &str, prelude, rules| {
        let at_token = at_token.to_string();
        vec![Rule::new(
            0,
            R::KnownAt {
                at_token,
                prelude,
                rules,
            },
        )]
    };
    for item in conditions.iter().rev() {
        // An empty layer still has an effect.
        for t in &item.layers {
            if rules.is_empty() && t.children.is_none() {
                continue;
            }
            let prelude = t.children.clone().unwrap_or_default();
            let content = Some(rules).filter(|r| !r.is_empty());
            rules = known("layer", prelude, content);
        }
        if rules.is_empty() {
            continue;
        }
        for t in &item.supports {
            let prelude = Token {
                kind: T::OpenParen,
                text: "(".to_string(),
                ..t.clone()
            };
            rules = known("supports", vec![prelude], Some(rules));
        }
        if !item.queries.is_empty() {
            let queries = item.queries.clone();
            rules = vec![Rule::new(0, R::AtMedia { queries, rules })];
        }
    }
    rules
}

/// Writes the legal comments at the end, with the packages that they come from.
fn write_legal_comments(list: &[(String, Vec<String>)], out: &mut String) {
    let mut own: Vec<&String> = Vec::new();
    let mut packages: Vec<(Vec<&String>, &Vec<String>)> = Vec::new();
    for (package, comments) in list {
        if package.is_empty() {
            for comment in comments {
                if !own.contains(&comment) {
                    own.push(comment);
                }
            }
            continue;
        }
        match packages.iter_mut().find(|(_, c)| *c == comments) {
            Some((names, _)) => names.push(package),
            None => packages.push((vec![package], comments)),
        }
    }
    for comment in own {
        out.push_str(&escape_closing_tag(comment, "/style"));
        out.push('\n');
    }
    if packages.is_empty() {
        return;
    }
    out.push_str("/*! Bundled license information:\n");
    for (names, comments) in packages {
        out.push('\n');
        for name in names {
            out.push_str(&escape_closing_tag(name, "/style"));
            out.push_str(":\n");
        }
        for comment in comments {
            let comment = escape_closing_tag(comment, "/style");
            if let Some(body) = comment
                .strip_prefix("/*")
                .and_then(|c| c.strip_suffix("*/"))
            {
                let body = format!("*{body}*").replace('\n', "\n  ");
                out.push_str(&format!("  ({body})\n"));
            }
        }
    }
    out.push_str("*/\n");
}

/// The shorter of the two `data:` URLs of a file: in base64 or as text.
pub(crate) fn shortest_data_url(mime: &str, contents: &[u8]) -> String {
    let encoded_len = format!("data:{mime};base64,").len() + contents.len().div_ceil(3) * 4;
    let text = std::str::from_utf8(contents).ok();
    if let Some(text) = text.filter(|t| !t.starts_with('\u{feff}')) {
        let mut out = format!("data:{mime},");
        // Trailing spaces and control characters have to be escaped.
        let is_kept = |b: &u8| *b > 0x20 || matches!(b, b'\t' | b'\n' | b'\r');
        let trailing = contents.iter().rposition(is_kept).map_or(0, |i| i + 1);
        for (i, c) in text.char_indices() {
            let is_hex = |i: usize| contents.get(i).is_some_and(u8::is_ascii_hexdigit);
            if matches!(c, '\t' | '\n' | '\r' | '#')
                || i >= trailing
                || (c == '%' && is_hex(i + 1) && is_hex(i + 2))
            {
                out.push_str(&format!("%{:02X}", u32::from(c)));
            } else {
                out.push(c);
            }
        }
        if out.len() < encoded_len {
            return out;
        }
    }
    let mut out = format!("data:{mime};base64,");
    base64(contents, &mut out);
    out
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8], out: &mut String) {
    for group in bytes.chunks(3) {
        let byte = |i: usize| u32::from(group.get(i).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            out.push(if i <= group.len() {
                BASE64[(bits >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
}

/// The style sheet in a `data:` URL. `None` for another URL, and an error for one
/// that cannot be decoded.
pub(crate) fn css_of_data_url(url: &str) -> Option<Result<String, String>> {
    let (kind, data) = url.strip_prefix("data:")?.split_once(',')?;
    if kind.split(';').next() != Some("text/css") {
        return None;
    }
    let bytes = if kind.ends_with(";base64") {
        base64_decoded(data)
    } else {
        percent_decoded(data)
    };
    Some(bytes.map(|b| String::from_utf8_lossy(&b).into_owned()))
}

fn percent_decoded(data: &str) -> Result<Vec<u8>, String> {
    let bytes = data.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        i += 1;
        if b != b'%' {
            out.push(b);
            continue;
        }
        let escape = &bytes[i - 1..bytes.len().min(i + 2)];
        let digits = std::str::from_utf8(&escape[1..]).ok();
        let digits = digits.filter(|d| d.len() == 2 && d.bytes().all(|b| b.is_ascii_hexdigit()));
        let value = digits.and_then(|d| u8::from_str_radix(d, 16).ok());
        let Some(value) = value else {
            let escape = String::from_utf8_lossy(escape);
            return Err(format!("invalid URL escape \"{escape}\""));
        };
        out.push(value);
        i += 2;
    }
    Ok(out)
}

/// The messages are those of `base64.decode` of Dart.
fn base64_decoded(data: &str) -> Result<Vec<u8>, String> {
    let digits: Vec<u32> = data
        .bytes()
        .take_while(|b| *b != b'=' && *b != b'%')
        .map(|b| {
            let b = match b {
                b'-' => b'+',
                b'_' => b'/',
                b => b,
            };
            BASE64.iter().position(|d| *d == b).map(|i| i as u32)
        })
        .collect::<Option<_>>()
        .ok_or("Invalid character")?;
    let padding = data.len() - digits.len();
    if padding > 0
        && data[digits.len()..]
            .replace("%3D", "=")
            .bytes()
            .any(|b| b != b'=')
    {
        return Err("Invalid padding character".to_string());
    }
    if digits.len() % 4 == 1 || !(digits.len() + padding).is_multiple_of(4) {
        return Err("Invalid length, must be multiple of four".to_string());
    }
    let mut out = Vec::with_capacity(digits.len() * 3 / 4);
    for group in digits.chunks(4) {
        let bits = group.iter().fold(0, |n, d| n << 6 | d) << (6 * (4 - group.len()));
        out.extend((0..group.len() - 1).map(|i| (bits >> (16 - 8 * i)) as u8));
    }
    Ok(out)
}

/// The name of the style sheet in a `data:` URL.
pub(crate) fn data_url_name(url: &str) -> String {
    let line: Vec<u16> = url.encode_utf16().take(65).collect();
    let line = String::from_utf16_lossy(&line).replace('\n', "\\n");
    let units: Vec<u16> = line.encode_utf16().collect();
    if units.len() > 64 {
        format!("<{}...>", String::from_utf16_lossy(&units[..64]))
    } else {
        format!("<{line}>")
    }
}
