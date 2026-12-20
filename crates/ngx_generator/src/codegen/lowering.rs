//! Finds the style sheets that may need a change for the browsers of a project,
//! without parsing them: most of them do not (`LoweringFilter` in the
//! `browser_targets.dart` of the official compiler).
//!
//! It may name a sheet that needs no change, but never the opposite.

use regex::Regex;

use crate::css::{KNOWN, Targets, feature};

/// What tells that a style sheet may need a change.
pub(crate) struct LoweringFilter {
    /// What has to change, other than nested rules.
    pattern: Option<Regex>,
    nesting: bool,
}

impl LoweringFilter {
    pub fn new(targets: &Targets) -> Self {
        // Space, as JavaScript understands it, and comments.
        let gap = r"(?:[\t-\r \u{a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}]|/\*(?s:.)*?\*/)*";
        let mut names: Vec<&str> = targets.prefixed().collect();
        names.sort_unstable();
        debug_assert!(names.iter().all(|n| KNOWN.contains(n)));
        let mut properties = Vec::new();
        let mut words = Vec::new();
        let mut value = |name: &str, value: &str| words.push(format!("{name}{gap}:{gap}{value}"));
        for name in names {
            match name {
                // Only these values have a prefix.
                "width" | "min-width" | "max-width" | "height" | "min-height" | "max-height" => {
                    value(name, "stretch");
                }
                "position" => value(name, "sticky"),
                "background-clip" => value(name, "text"),
                _ => properties.push(name),
            }
        }
        if targets.lowers(feature::INSET_PROPERTY) {
            properties.push("inset");
        }
        let mut functions = Vec::new();
        if targets.lowers(feature::COLOR_FUNCTIONS) {
            functions.extend(["color", "lab", "lch", "oklab", "oklch"]);
        }
        if targets.lowers(feature::HWB) {
            functions.push("hwb");
        }
        if targets.lowers(feature::MODERN_RGB_HSL) {
            functions.extend(["rgba?", "hsla?"]);
        }
        let gradients = feature::GRADIENT_DOUBLE_POSITION
            | feature::GRADIENT_INTERPOLATION
            | feature::GRADIENT_MIDPOINTS;
        if targets.lowers(gradients) {
            functions.push("[-0-9a-z_]*gradient");
        }
        if !properties.is_empty() {
            words.push(format!("(?:{}){gap}:", properties.join("|")));
        }
        if !functions.is_empty() {
            words.push(format!("(?:{})\\(", functions.join("|")));
        }
        let mut patterns = Vec::new();
        if !words.is_empty() {
            patterns.push(format!("(?:^|[^-0-9a-z_])(?:{})", words.join("|")));
        }
        if targets.lowers(feature::HEX_RGBA) {
            patterns.push("#(?:[0-9a-f]{8}|[0-9a-f]{4})(?:$|[^-0-9a-z_])".to_string());
        }
        if targets.lowers(feature::REBECCA_PURPLE) {
            patterns.push("rebeccapurple".to_string());
        }
        if targets.lowers(feature::MEDIA_RANGE) {
            patterns.push("@(?:media|import)[^{;]*[<>=]".to_string());
        }
        let pattern = (!patterns.is_empty()).then(|| ascii_insensitive(&patterns.join("|")));
        LoweringFilter {
            pattern: pattern.map(|p| Regex::new(&p).expect("the pattern is valid")),
            nesting: targets.lowers(feature::NESTING),
        }
    }

    /// Whether `css` may need a change.
    pub fn matches(&self, css: &str) -> bool {
        match &self.pattern {
            None if !self.nesting => false,
            pattern => {
                pattern.as_ref().is_some_and(|p| p.is_match(css))
                    || has_nested_rules(css.as_bytes(), self.nesting)
            }
        }
    }
}

/// `pattern`, where the letters are the same in both cases. Other letters that
/// Unicode folds to them, as the Kelvin sign, are not.
fn ascii_insensitive(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len() * 4);
    let mut chars = pattern.chars().peekable();
    let mut in_class = false;
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                // An escape of the pattern, as `\t` or `\u{a0}`.
                out.push(c);
                out.extend(chars.next());
                if chars.peek() == Some(&'{') {
                    out.extend(chars.by_ref().take_while(|c| *c != '}'));
                    out.push('}');
                }
            }
            '(' if chars.peek() == Some(&'?') => {
                out.push(c);
                for c in chars.by_ref() {
                    out.push(c);
                    if c == ':' {
                        break;
                    }
                }
            }
            '[' | ']' => {
                in_class = c == '[';
                out.push(c);
            }
            // `a-z` and `a-f` are the only ranges of letters.
            'a' if in_class && chars.peek() == Some(&'-') => {
                chars.next();
                let end = chars.next().unwrap_or('z');
                out.push_str(&format!("a-{end}A-{}", end.to_ascii_uppercase()));
            }
            c if c.is_ascii_alphabetic() => {
                let (lower, upper) = (c, c.to_ascii_uppercase());
                if in_class {
                    out.extend([lower, upper]);
                } else {
                    out.extend(['[', lower, upper, ']']);
                }
            }
            c => out.push(c),
        }
    }
    out
}

/// Whether `css` has nested rules, `&` or relative selectors, or an escape in an
/// identifier, which could hide a name from the pattern.
fn has_nested_rules(css: &[u8], nesting: bool) -> bool {
    let find = |from: usize, end: &[u8]| {
        let rest = css.get(from..)?;
        rest.windows(end.len())
            .position(|w| w == end)
            .map(|i| from + i)
    };
    // Whether each open block is the one of a style rule.
    let mut blocks: Vec<bool> = Vec::new();
    let mut style_rules = 0;
    // The first byte of the statement being read, and the last one.
    let (mut first, mut last) = (0, 0);
    let mut i = 0;
    while i < css.len() {
        let c = css[i];
        match c {
            b' ' | b'\n' | b'\r' | b'\t' | 0x0c => {
                i += 1;
                continue;
            }
            b'/' if css.get(i + 1) == Some(&b'*') => {
                let Some(end) = find(i + 2, b"*/") else {
                    return false;
                };
                i = end + 2;
                continue;
            }
            b'"' | b'\'' => {
                i += 1;
                while i < css.len() {
                    match css[i] {
                        b'\\' => i += 1,
                        s if s == c || s == b'\n' => break,
                        _ => {}
                    }
                    i += 1;
                }
            }
            b'\\' => {
                if css.get(i + 1).is_some_and(u8::is_ascii_hexdigit) {
                    return true;
                }
                i += 1;
            }
            b'(' if i >= 3 && css[i - 3..i].eq_ignore_ascii_case(b"url") => {
                // An unquoted URL can have quotes, and what looks like a comment.
                let mut j = i + 1;
                while css.get(j).is_some_and(|b| *b <= b' ') {
                    j += 1;
                }
                match css.get(j) {
                    None => return false,
                    Some(b'"' | b'\'') => {}
                    Some(_) => match find(j, b")") {
                        None => return false,
                        Some(end) => i = end,
                    },
                }
            }
            b'&' if nesting => return true,
            b'>' | b'+' | b'~' if nesting && (first == 0 || last == b',') => return true,
            b'{' => {
                if nesting && style_rules > 0 {
                    return true;
                }
                let is_style = first != b'@';
                blocks.push(is_style);
                style_rules += usize::from(is_style);
                first = 0;
                i += 1;
                continue;
            }
            b'}' => {
                style_rules -= usize::from(blocks.pop() == Some(true));
                first = 0;
                i += 1;
                continue;
            }
            b';' => {
                first = 0;
                i += 1;
                continue;
            }
            _ => {}
        }
        if first == 0 {
            first = c;
        }
        last = c;
        i += 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::LoweringFilter;
    use crate::css::Targets;

    #[test]
    fn finds_what_may_need_a_change() {
        let filter = LoweringFilter::new(&Targets::angular());
        for css in [
            "a { user-select: none }",
            "a{USER-SELECT/* */ :none}",
            "a { color: red; mask: none }",
            "a { width: stretch }",
            "a { min-width : /*;*/ stretch }",
            "a { background-clip: text }",
            "a { background: linear-gradient(red, blue) }",
            "a { background: -webkit-repeating-radial-gradient(red, blue) }",
            "a { b { c: d } }",
            "a { &:hover { c: d } }",
            "a { > b { c: d } }",
            "a { b: c; + d { e: f } }",
            "@media x { a { @media y { b: c } } }",
            "> a { b: c }",
            "a, > b { c: d }",
            "a { w\\69 dth: 1px }",
            "a { b: url('x') } c { d: e; & f { g: h } }",
        ] {
            assert!(filter.matches(css), "{css}");
        }
        for css in [
            "",
            "a { color: red }",
            "a { width: 100%; my-mask: 1; --mask-x: 1; masks: 2 }",
            "a { border-width: stretch }",
            "a > b + c ~ d { e: f }",
            "a, b > c { d: e }",
            "@media (a > b) { a { b: c } d { e: f } }",
            "@media x { @supports (a: b) { c { d: e } } }",
            "a { b: '&{'; c: url(x&{'/*) } d { e: f }",
            "/* a { b { } */ a { b: c } /* & ",
            "a { content: '\\201c' } b { c: d }",
            "a\\:b { c: d }",
            "@font-face { font-family: x; src: url(a), url( b ) }",
        ] {
            assert!(!filter.matches(css), "{css}");
        }
    }
}
