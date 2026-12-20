//! The style sheets that may need a change for the browsers of Angular 22.
//!
//! The official compiler converts what those browsers do not have (nested rules,
//! some gradients) and adds the vendor prefixes that they need, with a port of
//! esbuild. That is not repeated here: a sheet with something to convert is
//! refused. This is the filter with which the official compiler finds them
//! (`LoweringFilter` in its `browser_targets.dart`), for the only targets that it
//! can have: Chrome, Edge and Firefox 119, Safari and iOS 17.
//!
//! It may name a sheet that needs no change, but never the opposite.

use std::sync::LazyLock;

use regex::Regex;

/// The properties that need a prefix in some of the browsers.
const PROPERTIES: &str = "backdrop-filter|box-decoration-break|initial-letter|mask\
    |mask-composite|mask-image|mask-origin|mask-position|mask-repeat|mask-size\
    |print-color-adjust|text-size-adjust|user-select";

/// The properties that only need a prefix with the value `stretch`.
const SIZES: &str = "height|max-height|max-width|min-height|min-width|width";

static PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    // Space, as JavaScript understands it, and comments.
    let gap = r"(?:[\t-\r \u{a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}]|/\*(?s:.)*?\*/)*";
    // Only ASCII letters are the same in both cases.
    let pattern = format!(
        "(?:^|[^-0-9A-Za-z_])(?:\
         (?i-u:{PROPERTIES}){gap}:\
         |(?i-u:{SIZES}){gap}:{gap}(?i-u:stretch)\
         |(?i-u:background-clip){gap}:{gap}(?i-u:text)\
         |(?i-u:[-0-9a-z_]*gradient)\\()"
    );
    Regex::new(&pattern).expect("the pattern is valid")
});

/// Whether `css` may need a change.
pub(super) fn may_need_changes(css: &str) -> bool {
    PATTERN.is_match(css) || has_nested_rules(css.as_bytes())
}

/// Whether `css` has nested rules, `&` or relative selectors, or an escape in an
/// identifier, which could hide a name from [`PATTERN`].
fn has_nested_rules(css: &[u8]) -> bool {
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
            b'&' => return true,
            b'>' | b'+' | b'~' if first == 0 || last == b',' => return true,
            b'{' => {
                if style_rules > 0 {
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
    use super::may_need_changes;

    #[test]
    fn finds_what_may_need_a_change() {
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
            assert!(may_need_changes(css), "{css}");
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
            assert!(!may_need_changes(css), "{css}");
        }
    }
}
