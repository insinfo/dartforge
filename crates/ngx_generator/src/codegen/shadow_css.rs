//! Emulated view encapsulation: limits the rules of a style sheet to the
//! elements of one component.

use std::sync::LazyLock;

use regex::{Captures, Regex};

/// The attribute of the host element.
const HOST: &str = "_nghost-%COMP%";
/// The attribute of the elements of the component.
const CONTENT: &str = "_ngcontent-%COMP%";

const POLYFILL_HOST: &str = "-shadowcsshost";
const POLYFILL_CONTEXT: &str = "-shadowcsscontext";
const NO_COMBINATOR: &str = "-shadowcsshost-no-combinator";
const COMMENT: &str = "%COMMENT%";
const BLOCK: &str = "%BLOCK%";

/// The white space of JavaScript regular expressions, as the content of a class.
const SPACE: &str =
    r"\t-\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}";

const SCOPED_AT_RULES: [&str; 7] = [
    "@media",
    "@supports",
    "@document",
    "@layer",
    "@container",
    "@scope",
    "@starting-style",
];

const ANIMATION_KEYWORDS: [&str; 27] = [
    "inherit",
    "initial",
    "revert",
    "unset",
    "alternate",
    "alternate-reverse",
    "normal",
    "reverse",
    "backwards",
    "both",
    "forwards",
    "none",
    "paused",
    "running",
    "ease",
    "ease-in",
    "ease-in-out",
    "ease-out",
    "linear",
    "step-start",
    "step-end",
    "end",
    "jump-both",
    "jump-end",
    "jump-none",
    "jump-start",
    "start",
];

/// Compiles a pattern in which `\s` is the white space of JavaScript.
fn pattern(p: &str) -> Regex {
    Regex::new(&p.replace(r"\s", &format!("[{SPACE}]"))).expect("the pattern is valid")
}

macro_rules! patterns {
    ($($name:ident = $pattern:expr;)*) => { $(static $name: LazyLock<Regex> = LazyLock::new(|| pattern($pattern));)* };
}

/// The content of parentheses with at most two more levels inside.
const PARENTHESES: &str = r"\(((?:\((?:\([^)(]*\)|[^)(]*)+?\)|[^)(]*)+?)\)";

patterns! {
    COMMENTS = r"(?s:/\*.*?\*/)";
    SOURCE_COMMENT = r"/\*\s*#\s*source(Mapping)?URL=";
    NEW_LINES = r"\r?\n";
    COLON_HOST = &format!("(?i-u:{POLYFILL_HOST})(?:{PARENTHESES})?([^,{{]*)");
    COLON_HOST_CONTEXT = &format!(r"((?i-u::(where|is)\())?((?i-u:{POLYFILL_CONTEXT}){PARENTHESES}([^{{]*))");
    NTH = &format!(r"(:nth-[-0-9A-Za-z_]+){PARENTHESES}");
    HOST_NO_COMBINATOR = r"-shadowcsshost-no-combinator([^\s,]*)";
    POLYFILL = r"(?i-u:-shadowcsshost)";
    DEEP = r">>>|/deep/|::ng-deep";
    RULE = r"(\s*(?:%COMMENT%\s*)*)([^;{}]+?)(\s*)((?:\{%BLOCK%\}?\s*;?)|(?:\s*;)|$)";
    CSS_VARIABLE = r"(var\(\s*|@property\s+)?(--(?:[a-zA-Z0-9_-]|[^\x00-\x7F])+)(\s*:)?";
    KEYFRAMES = r"^@(?:-webkit-)?keyframes\s+";
    ANIMATION = r"((?:^|[\s;{])(?:-webkit-)?animation\s*:\s*)([^;}]+)";
    ANIMATION_NAME = r"((?:^|[\s;{])(?:-webkit-)?animation-name\s*:\s*)([^;}]+)";
    PSEUDO_FUNCTION = r"(?i-u::(where|is)\()";
    ATTRIBUTE = r"\[[^\]]*\]";
    ESCAPE = r"\\[^\n\r\x{2028}\x{2029}]";
    ESCAPED_PLACEHOLDER = r"__esc-ph-([0-9]+)__";
    PLACEHOLDER = r"__(?:ph|esc-ph)-([0-9]+)__";
}

fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t'..='\r'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// Whether `rest` continues inside parentheses that close, with at most `levels`
/// levels of parentheses before that.
fn is_inside_parentheses(rest: &str, levels: usize) -> bool {
    let mut depth = 0;
    for c in rest.bytes() {
        match c {
            b'(' if depth == levels => return false,
            b'(' => depth += 1,
            b')' if depth == 0 => return true,
            b')' => depth -= 1,
            _ => {}
        }
    }
    false
}

/// Splits a selector list at its top-level commas.
fn split_selectors(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let (mut parts, mut start, mut i) = (Vec::new(), 0, 0);
    while i < b.len() {
        if b[i] != b',' || is_inside_parentheses(&s[i + 1..], 3) {
            i += 1;
            continue;
        }
        let end = if i > start && b[i - 1] == b' ' {
            i - 1
        } else {
            i
        };
        parts.push(&s[start..end]);
        i += 1;
        if b.get(i) == Some(&b' ') {
            i += 1;
        }
        start = i;
    }
    parts.push(&s[start..]);
    parts
}

fn split_on_top_level_commas(text: &str, return_on_closing: bool) -> Vec<&str> {
    let (mut parts, mut depth, mut start) = (Vec::new(), 0i32, 0);
    for (i, c) in text.bytes().enumerate() {
        match c {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth < 0 && return_on_closing {
                    parts.push(&text[start..i]);
                    return parts;
                }
            }
            b',' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

/// Replaces `:host` and `:host-context(` by names without a colon.
fn insert_polyfill_host(css: &str) -> String {
    let b = css.as_bytes();
    let starts = |i: usize, p: &str| {
        b.len() >= i + p.len() && b[i..i + p.len()].eq_ignore_ascii_case(p.as_bytes())
    };
    let mut out = String::with_capacity(css.len());
    let mut copied = 0;
    let mut i = 0;
    while i < b.len() {
        if b[i] != b':' || !starts(i, ":host") {
            i += 1;
            continue;
        }
        let after = i + ":host".len();
        let (name, end) = if starts(after, "-context") {
            let end = after + "-context".len();
            let argument = css[end..]
                .strip_prefix('(')
                .map(|r| r.trim_start_matches(is_space));
            if argument.is_none_or(|a| a.is_empty() || a.starts_with(')')) {
                i = end;
                continue;
            }
            (POLYFILL_CONTEXT, end)
        } else {
            (POLYFILL_HOST, after)
        };
        out.push_str(&css[copied..i]);
        out.push_str(name);
        copied = end;
        i = end;
    }
    out.push_str(&css[copied..]);
    out
}

fn convert_colon_host(css: &str) -> String {
    let replace = |m: &Captures<'_>| {
        let other = &m[2];
        if let Some(hosts) = m.get(1).map(|h| h.as_str()).filter(|h| !h.is_empty()) {
            let parts = split_on_top_level_commas(hosts, true);
            if parts.len() > 1 {
                return format!(":host({hosts}){other}");
            }
            let host = trim(parts[0]);
            if !host.is_empty() {
                return format!(
                    "{NO_COMBINATOR}{}{other}",
                    host.replacen(POLYFILL_HOST, "", 1)
                );
            }
        }
        format!("{NO_COMBINATOR}{other}")
    };
    COLON_HOST.replace_all(css, replace).into_owned()
}

fn convert_colon_host_context(css: &str) -> String {
    let parts = split_on_top_level_commas(css, false);
    let parts: Vec<_> = parts
        .into_iter()
        .map(|p| COLON_HOST_CONTEXT.replace_all(p, host_context))
        .collect();
    parts.join(",")
}

fn host_context(m: &Captures<'_>) -> String {
    let mut selector = &m[0];
    let mut groups: Vec<Vec<&str>> = vec![Vec::new()];
    let mut at = selector.find(POLYFILL_CONTEXT);
    while let Some(start) = at {
        let after = &selector[start + POLYFILL_CONTEXT.len()..];
        if let Some(arguments) = after.strip_prefix('(') {
            let mut contexts = Vec::new();
            let mut end = 0;
            for s in split_on_top_level_commas(arguments, true) {
                end += s.len() + 1;
                if !trim(s).is_empty() {
                    contexts.push(trim(s));
                }
            }
            let originals = groups.clone();
            for _ in 1..contexts.len() {
                groups.extend(originals.iter().cloned());
            }
            for (group, context) in groups.chunks_mut(originals.len()).zip(&contexts) {
                group.iter_mut().for_each(|g| g.push(context));
            }
            selector = after.get(end + 1..).unwrap_or("");
        } else {
            selector = after;
        }
        at = selector.find(POLYFILL_CONTEXT);
    }
    let prefix = m.get(1).map_or("", |p| p.as_str());
    let groups: Vec<String> = groups
        .into_iter()
        .map(|g| combine_host_context(g, selector, prefix))
        .collect();
    groups.join(", ")
}

fn combine_host_context(mut contexts: Vec<&str>, other: &str, prefix: &str) -> String {
    let Some(last) = contexts.pop() else {
        return format!("{NO_COMBINATOR}{other}");
    };
    let mut combined = vec![last.to_string()];
    while let Some(context) = contexts.pop() {
        let mut next: Vec<String> = combined.iter().map(|p| format!("{context}{p}")).collect();
        next.extend(combined.iter().map(|p| format!("{context} {p}")));
        next.extend(combined.iter().map(|p| format!("{p} {context}")));
        combined = next;
    }
    let has_host = POLYFILL.is_match(other);
    let selectors: Vec<String> = combined
        .iter()
        .map(|s| {
            if has_host {
                format!("{prefix}{s}{other}")
            } else {
                format!("{prefix}{s}{NO_COMBINATOR}{other}, {prefix}{s} {NO_COMBINATOR}{other}")
            }
        })
        .collect();
    selectors.join(",")
}

/// A rule without its braces.
struct Rule {
    selector: String,
    content: String,
    is_block: bool,
}

fn process_rules(input: &str, mut f: impl FnMut(Rule) -> Rule) -> String {
    let (escaped, blocks) = escape_blocks(&escape_in_strings(input));
    let mut blocks = blocks.into_iter();
    let replace = |m: &Captures<'_>| {
        let mut suffix = &m[4];
        let (mut content, mut open, mut is_block) = (String::new(), "", false);
        if let Some(rest) = suffix.strip_prefix('{').and_then(|s| s.strip_prefix(BLOCK)) {
            content = blocks.next().unwrap_or_else(|| "undefined".to_string());
            suffix = rest;
            open = "{";
            is_block = true;
        }
        let rule = f(Rule {
            selector: m[2].to_string(),
            content,
            is_block,
        });
        format!(
            "{}{}{}{open}{}{suffix}",
            &m[1], rule.selector, &m[3], rule.content
        )
    };
    let mut out = RULE.replace_all(&escaped, replace).into_owned();
    if out.contains("_IN_PLACEHOLDER%") {
        for (c, name) in IN_STRINGS {
            out = out.replace(name, &c.to_string());
        }
    }
    out
}

/// Replaces the top-level blocks by a placeholder.
fn escape_blocks(input: &str) -> (String, Vec<String>) {
    let b = input.as_bytes();
    let (mut out, mut blocks) = (String::new(), Vec::new());
    let (mut depth, mut outside, mut block, mut i) = (0, 0, None, 0);
    while i < b.len() {
        match b[i] {
            b'\\' => i += 1,
            b'}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    blocks.push(input[block.take().unwrap_or(i)..i].to_string());
                    out.push_str(BLOCK);
                    outside = i;
                }
            }
            b'{' => {
                depth += 1;
                if depth == 1 {
                    block = Some(i + 1);
                    out.push_str(&input[outside..=i]);
                }
            }
            _ => {}
        }
        i += 1;
    }
    if let Some(start) = block {
        blocks.push(input[start..].to_string());
        out.push_str(BLOCK);
    } else {
        out.push_str(&input[outside..]);
    }
    (out, blocks)
}

const IN_STRINGS: [(char, &str); 5] = [
    (',', "%COMMA_IN_PLACEHOLDER%"),
    (';', "%SEMI_IN_PLACEHOLDER%"),
    (':', "%COLON_IN_PLACEHOLDER%"),
    ('{', "%LBRACE_IN_PLACEHOLDER%"),
    ('}', "%RBRACE_IN_PLACEHOLDER%"),
];

/// Replaces the CSS syntax inside quotes.
fn escape_in_strings(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut quote = None;
    let mut chars = input.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            out.push(c);
            out.extend(chars.next());
            continue;
        }
        if quote == Some(c) {
            quote = None;
        } else if quote.is_none() {
            quote = Some(c).filter(|c| matches!(c, '\'' | '"'));
        } else if let Some((_, name)) = IN_STRINGS.iter().find(|(s, _)| *s == c) {
            out.push_str(name);
            continue;
        }
        out.push(c);
    }
    out
}

/// Removes the backslash of escaped quotes in a quoted name.
fn unescape_quotes(s: &str, quote: &str) -> String {
    if quote.is_empty() {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut slashes = 0;
    for c in s.chars() {
        if c == '\\' {
            slashes += 1;
        } else {
            if matches!(c, '\'' | '"') && slashes % 2 == 1 {
                out.pop();
            }
            slashes = 0;
        }
        out.push(c);
    }
    out
}

/// Splits a name that can have quotes into the quote, the name and the space
/// that follows.
fn quoted_name(s: &str) -> Option<(&str, &str, &str)> {
    let valid = |n: &str| !n.is_empty() && !n.contains(is_line_end);
    let trimmed = s.trim_end_matches(is_space);
    let spaces = &s[trimmed.len()..];
    if s.starts_with(['\'', '"'])
        && trimmed.len() > 2
        && trimmed.ends_with(&s[..1])
        && valid(&trimmed[1..trimmed.len() - 1])
    {
        return Some((&s[..1], &trimmed[1..trimmed.len() - 1], spaces));
    }
    valid(trimmed).then_some(("", trimmed, spaces))
}

fn scope_keyframes(css: &str) -> String {
    let mut names: Vec<String> = Vec::new();
    let css = process_rules(css, |mut rule| {
        if let Some(m) = KEYFRAMES.find(&rule.selector)
            && let Some((quote, name, spaces)) = quoted_name(&rule.selector[m.end()..])
        {
            names.push(unescape_quotes(name, quote));
            rule.selector = format!("{}{quote}{CONTENT}_{name}{quote}{spaces}", m.as_str());
        }
        rule
    });
    process_rules(&css, |mut rule| {
        let content = ANIMATION.replace_all(&rule.content, |m: &Captures<'_>| {
            format!("{}{}", &m[1], scope_animations(&m[2], &names))
        });
        let content = ANIMATION_NAME.replace_all(&content, |m: &Captures<'_>| {
            let list: Vec<String> = m[2]
                .split(',')
                .map(|k| scope_animation_name(k, &names))
                .collect();
            format!("{}{}", &m[1], list.join(","))
        });
        rule.content = content.into_owned();
        rule
    })
}

fn scope_animation_name(keyframe: &str, names: &[String]) -> String {
    let name = keyframe.trim_start_matches(is_space);
    match quoted_name(name) {
        Some((quote, n, spaces)) if names.contains(&unescape_quotes(n, quote)) => {
            format!(
                "{}{quote}{CONTENT}_{n}{quote}{spaces}",
                &keyframe[..keyframe.len() - name.len()]
            )
        }
        _ => keyframe.to_string(),
    }
}

/// Scopes the names in the value of an `animation` property.
fn scope_animations(value: &str, names: &[String]) -> String {
    let mut out = String::with_capacity(value.len());
    let mut i = 0;
    while i < value.len() {
        let rest = &value[i..];
        let spaces = rest.len() - rest.trim_start_matches(is_space).len();
        let leads = [
            (i == 0).then_some(0),
            (spaces > 0).then_some(spaces),
            rest.starts_with(',').then_some(1),
        ];
        let found = leads
            .into_iter()
            .flatten()
            .find_map(|lead| Some((lead, declaration_end(value, i + lead)?)));
        let Some((lead, end)) = found else {
            let c = rest.chars().next().unwrap_or(' ');
            out.push(c);
            i += c.len_utf8();
            continue;
        };
        let name = &value[i + lead..end];
        out.push_str(&rest[..lead]);
        if ANIMATION_KEYWORDS.contains(&name) {
            out.push_str(name);
        } else {
            out.push_str(&scope_animation_name(name, names));
        }
        i = end;
    }
    out
}

/// The end of the quoted string or the name at `start` of the value of an
/// `animation` property.
fn declaration_end(value: &str, start: usize) -> Option<usize> {
    let ends = |i: usize| {
        value[i..]
            .chars()
            .next()
            .is_none_or(|c| c == ',' || is_space(c))
    };
    let rest = &value[start..];
    let Some(quote) = rest.chars().next().filter(|c| matches!(c, '\'' | '"')) else {
        let name = rest.strip_prefix('-').unwrap_or(rest);
        if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
            return None;
        }
        let tail =
            name.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'));
        let end = value.len() - tail.len();
        return ends(end).then_some(end);
    };
    enum Step {
        Visit(usize),
        Close(usize),
    }
    let first = start + 1;
    let mut seen = vec![false; value.len() + 1];
    let mut stack = vec![Step::Visit(first)];
    while let Some(step) = stack.pop() {
        match step {
            Step::Close(i) => {
                if value[i..].starts_with(quote) && ends(i + 1) {
                    return Some(i + 1);
                }
            }
            Step::Visit(i) => {
                if std::mem::replace(&mut seen[i], true) {
                    continue;
                }
                if i > first {
                    stack.push(Step::Close(i));
                }
                let mut chars = value[i..].chars();
                let Some(c) = chars.next() else { continue };
                if c != quote && !is_line_end(c) {
                    stack.push(Step::Visit(i + c.len_utf8()));
                }
                if c == '\\' && chars.next().is_some_and(|n| n == quote || n == '\\') {
                    stack.push(Step::Visit(i + 2));
                }
            }
        }
    }
    None
}

/// A selector whose attributes, escapes and `:nth-*()` arguments are replaced.
#[derive(Default)]
struct SafeSelector {
    placeholders: Vec<String>,
}

impl SafeSelector {
    fn new(selector: &str) -> (Self, String) {
        let mut placeholders: Vec<String> = Vec::new();
        let s = ATTRIBUTE.replace_all(selector, |m: &Captures<'_>| {
            placeholders.push(m[0].to_string());
            format!("__ph-{}__", placeholders.len() - 1)
        });
        let s = ESCAPE.replace_all(&s, |m: &Captures<'_>| {
            placeholders.push(m[0].to_string());
            format!("__esc-ph-{}__", placeholders.len() - 1)
        });
        let s = NTH.replace_all(&s, |m: &Captures<'_>| {
            placeholders.push(format!("({})", &m[2]));
            format!("{}__ph-{}__", &m[1], placeholders.len() - 1)
        });
        let s = s.into_owned();
        (SafeSelector { placeholders }, s)
    }

    fn restore(&self, s: &str) -> String {
        let restore = |m: &Captures<'_>| {
            m[1].parse::<usize>()
                .ok()
                .and_then(|i| self.placeholders.get(i))
                .map_or_else(|| "undefined".to_string(), String::clone)
        };
        PLACEHOLDER.replace_all(s, restore).into_owned()
    }
}

/// Scopes the sheets of one component, in order.
#[derive(Default)]
pub(super) struct ShadowCss {
    safe: SafeSelector,
    should_scope: bool,
    /// Whether the names of `@keyframes` stay as they are, as in AngularDart.
    has_global_keyframes: bool,
}

impl ShadowCss {
    pub fn new(has_global_keyframes: bool) -> Self {
        ShadowCss {
            has_global_keyframes,
            ..Default::default()
        }
    }

    /// Scopes a style sheet.
    pub fn shim(&mut self, css: &str) -> String {
        let mut comments = Vec::new();
        let css = COMMENTS.replace_all(css, |m: &Captures<'_>| {
            comments.push(if SOURCE_COMMENT.is_match(&m[0]) {
                m[0].to_string()
            } else {
                NEW_LINES.find_iter(&m[0]).map(|l| l.as_str()).collect()
            });
            COMMENT
        });
        let css = convert_colon_host(&insert_polyfill_host(&css));
        let mut css = convert_colon_host_context(&css);
        if !self.has_global_keyframes {
            css = scope_keyframes(&css);
        }
        let css = self.scope_selectors(&css);
        let mut out = String::with_capacity(css.len());
        let mut comments = comments.into_iter();
        for (i, part) in trim(&css).split(COMMENT).enumerate() {
            if i > 0 {
                out.push_str(comments.next().as_deref().unwrap_or("undefined"));
            }
            out.push_str(part);
        }
        out
    }

    fn scope_selectors(&mut self, css: &str) -> String {
        process_rules(css, |mut rule| {
            if !rule.selector.starts_with('@') {
                if rule.is_block {
                    let contains_deep = DEEP.is_match(&rule.selector);
                    rule.selector = self.scope_selector(&rule.selector, true);
                    rule.content = if !contains_deep && rule.content.contains('{') {
                        self.scope_selectors(&rule.content)
                    } else {
                        strip_scoping_selectors(&rule.content)
                    };
                }
            } else if SCOPED_AT_RULES.iter().any(|r| rule.selector.starts_with(r)) {
                rule.content = self.scope_selectors(&rule.content);
            } else if rule.selector.starts_with("@font-face") || rule.selector.starts_with("@page")
            {
                rule.content = strip_scoping_selectors(&rule.content);
            }
            rule
        })
    }

    fn scope_selector(&mut self, selector: &str, is_parent: bool) -> String {
        let mut out = String::new();
        for (i, part) in split_selectors(selector).into_iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let mut deep = DEEP.split(part);
            let shallow = deep.next().unwrap_or("");
            if is_scoped(shallow) {
                out.push_str(shallow);
            } else {
                out.push_str(&self.apply_scope(shallow, is_parent));
            }
            for d in deep {
                out.push(' ');
                out.push_str(d);
            }
        }
        out
    }

    fn apply_scope(&mut self, selector: &str, is_parent: bool) -> String {
        let mut selector = selector.to_string();
        if is_parent {
            (self.safe, selector) = SafeSelector::new(&selector);
        }
        if is_parent || self.should_scope {
            self.should_scope = !selector.contains(NO_COMBINATOR);
        }
        let mut out = String::new();
        let (mut start, mut i) = (0, 0);
        let b = selector.as_bytes();
        while i < b.len() {
            let is_separator = match b[i] {
                b' ' | b'>' | b'+' => true,
                b'~' => b.get(i + 1) != Some(&b'='),
                _ => false,
            };
            if !is_separator || is_inside_parentheses(&selector[i + 1..], 4) {
                i += 1;
                continue;
            }
            let tail = &selector[i + 1..];
            let end = selector.len() - tail.trim_start_matches(is_space).len();
            let part = &selector[start..i];
            // A space can end a hexadecimal escape instead of separating.
            if ESCAPED_PLACEHOLDER.is_match(part) && b.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
            {
                i = end;
                continue;
            }
            out.push_str(&self.scope_compound(part));
            out.push(' ');
            out.push(char::from(b[i]));
            out.push(' ');
            start = end;
            i = end;
        }
        let last = self.scope_compound(&selector[start..]);
        out.push_str(&last);
        self.safe.restore(&out)
    }

    /// Scopes a part of a selector that has no combinator outside parentheses.
    fn scope_compound(&mut self, part: &str) -> String {
        let mut functions: Vec<(&str, &str)> = Vec::new();
        let mut joined = 0;
        let mut at = 0;
        while let Some(m) = PSEUDO_FUNCTION.find_at(part, at) {
            let mut depth = 1;
            let mut end = part.len();
            for (i, c) in part.bytes().enumerate().skip(m.end()) {
                depth += i32::from(c == b'(') - i32::from(c == b')');
                if depth == 0 {
                    end = i + 1;
                    break;
                }
            }
            functions.push((m.as_str(), &part[m.end()..end]));
            joined += end - m.start();
            at = end;
        }
        if joined == part.len() {
            let mut out = String::new();
            for (function, arguments) in functions {
                let mut inner = arguments.chars();
                inner.next_back();
                let inner = inner.as_str();
                if inner.contains(NO_COMBINATOR) {
                    self.should_scope = true;
                }
                out.push_str(function);
                out.push_str(&self.scope_selector(inner, false));
                out.push(')');
            }
            return out;
        }
        self.should_scope = self.should_scope || part.contains(NO_COMBINATOR);
        if self.should_scope {
            scope_part(part)
        } else {
            part.to_string()
        }
    }
}

/// Whether a line of the selector starts with the scope attribute.
fn is_scoped(selector: &str) -> bool {
    selector.split(is_line_end).any(|l| {
        l.strip_prefix(CONTENT).is_some_and(|rest| {
            rest.chars().next().is_none_or(|c| {
                is_space(c) || matches!(c, '>' | '~' | '+' | '[' | '.' | ',' | '{' | ':')
            })
        })
    })
}

/// Splits before the first run of colons and after it.
fn split_at_colons(s: &str) -> (&str, &str) {
    s.split_at(s.find(':').unwrap_or(s.len()))
}

fn scope_part(p: &str) -> String {
    let t = trim(p);
    if t.is_empty() || t == "&" || t.replace(COMMENT, "").is_empty() {
        return p.to_string();
    }
    let insert = |s: &str| {
        let (before, after) = split_at_colons(s);
        format!("{before}[{CONTENT}]{after}")
    };
    if p.contains(NO_COMBINATOR) {
        let scoped = scope_host(p);
        return if has_host_outside_function(p) {
            scoped
        } else {
            insert(&scoped)
        };
    }
    let without_host = POLYFILL.replace_all(p, "");
    if without_host.is_empty() {
        t.to_string()
    } else {
        insert(&without_host)
    }
}

/// Whether the host stands outside the parentheses of a function.
fn has_host_outside_function(s: &str) -> bool {
    s.match_indices(NO_COMBINATOR).any(|(i, m)| {
        let rest = &s[i + m.len()..];
        !rest[..rest.find('(').unwrap_or(rest.len())].contains(')')
    })
}

fn scope_host(selector: &str) -> String {
    let host = format!("[{HOST}]");
    let mut out = selector.to_string();
    while let Some(m) = HOST_NO_COMBINATOR.captures(&out) {
        let (range, rest) = (m.get(0).map_or(0..0, |m| m.range()), &m[1]);
        let at = rest.find([':', ')']).unwrap_or(rest.len());
        let replaced = format!("{}{host}{}", &rest[..at], &rest[at..]);
        out.replace_range(range, &replaced);
    }
    POLYFILL
        .replace_all(&out, regex::NoExpand(&host))
        .into_owned()
}

fn strip_scoping_selectors(css: &str) -> String {
    process_rules(css, |mut rule| {
        let selector = DEEP.replace_all(&rule.selector, " ");
        rule.selector = HOST_NO_COMBINATOR.replace(&selector, " ").into_owned();
        rule
    })
}

/// Gives the custom properties of a sheet a name that belongs to the application.
pub(super) fn namespace_css_variables(css: &str) -> String {
    let replace = |m: &Captures<'_>| {
        let (prefix, colon) = (
            m.get(1).map_or("", |p| p.as_str()),
            m.get(3).map_or("", |c| c.as_str()),
        );
        if prefix.is_empty() && colon.is_empty() {
            return m[0].to_string();
        }
        let name = match m[2].strip_prefix("--global--") {
            Some(global) => format!("--{global}"),
            None => format!("--%NS%{}", &m[2][2..]),
        };
        format!("{prefix}{name}{colon}")
    };
    CSS_VARIABLE.replace_all(css, replace).into_owned()
}

#[cfg(test)]
mod tests {
    use super::{ShadowCss, namespace_css_variables};

    /// The inputs are those of the tests of the official compiler, and the
    /// outputs what it returned for them.
    #[test]
    fn output_is_identical_to_the_official_compiler() {
        let cases: Vec<(String, String)> =
            serde_json::from_str(include_str!("../../tests/shadow_css.json")).unwrap();
        assert!(cases.len() > 200, "only {} cases were found", cases.len());
        for (css, expected) in cases {
            assert_eq!(
                ShadowCss::default().shim(&namespace_css_variables(&css)),
                expected,
                "{css}"
            );
        }
    }
}
