//! The regular expressions of `replace()`: JavaScript ones (as Dart runs
//! them), translated to the `regex` crate where both match the same. What
//! the translation cannot promise (look-arounds, back references, the `m`
//! and `u` flags, case folding of other than ASCII, captures inside
//! repeated groups) is refused.

use regex::Regex;

use super::error::LessError;
use super::{Fail, R};

fn refuse(pattern: &str, why: &str) -> Fail {
    Fail::Refused(format!(
        "replace() with the regular expression /{pattern}/ ({why})"
    ))
}

const SPACE_CLASS: &str = r"\t\n\x0B\x0C\r\x20\xA0\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}";

/// The escape of a character in the `regex` syntax (in or out of a class).
fn literal(c: char, out: &mut String) {
    if c.is_ascii_alphanumeric() || c == '_' || !c.is_ascii() {
        out.push(c);
    } else if c.is_ascii_graphic() || c == ' ' {
        out.push('\\');
        out.push(c);
    } else {
        out.push_str(&format!("\\x{{{:X}}}", c as u32));
    }
}

/// The translation of an escape (`\d`, `\n`, `\.`, ...), or a refusal.
fn escape(pattern: &str, c: char, in_class: bool, out: &mut String) -> R<()> {
    match c {
        'd' => out.push_str(if in_class { "0-9" } else { "[0-9]" }),
        'D' if !in_class => out.push_str("[^0-9]"),
        'w' => out.push_str(if in_class {
            "A-Za-z0-9_"
        } else {
            "[A-Za-z0-9_]"
        }),
        'W' if !in_class => out.push_str("[^A-Za-z0-9_]"),
        's' => {
            if in_class {
                out.push_str(SPACE_CLASS);
            } else {
                out.push('[');
                out.push_str(SPACE_CLASS);
                out.push(']');
            }
        }
        'S' if !in_class => {
            out.push_str("[^");
            out.push_str(SPACE_CLASS);
            out.push(']');
        }
        'b' if !in_class => out.push_str(r"(?-u:\b)"),
        'B' if !in_class => out.push_str(r"(?-u:\B)"),
        'n' => out.push_str(r"\n"),
        'r' => out.push_str(r"\r"),
        't' => out.push_str(r"\t"),
        'f' => out.push_str(r"\x0C"),
        'v' => out.push_str(r"\x0B"),
        _ if c.is_ascii_punctuation() => literal(c, out),
        _ => return Err(refuse(pattern, &format!("the escape \\{c}"))),
    }
    Ok(())
}

/// `pattern` with the `flags` of JavaScript, as a `regex`.
pub(crate) fn translate(pattern: &str, flags: &str) -> R<Regex> {
    if flags.contains('m') || flags.contains('u') {
        return Err(refuse(pattern, "its flags"));
    }
    let ignore_case = flags.contains('i');
    let dot_all = flags.contains('s');
    if ignore_case && !pattern.is_ascii() {
        return Err(refuse(
            pattern,
            "case folding of characters other than ASCII",
        ));
    }
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    if ignore_case {
        out.push_str("(?i)");
    }
    // For each open group: whether it captures, and whether one of its
    // groups captures.
    let mut groups: Vec<(bool, bool)> = Vec::new();
    // Whether the last item was a group with captures in it.
    let mut last_group_captures = false;
    let mut can_quantify = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let mut item_group_captures = false;
        match c {
            '\\' => {
                let Some(&next) = chars.get(i + 1) else {
                    return Err(LessError::new(format!(
                        "Invalid regular expression: /{pattern}/: \\ at end of pattern"
                    ))
                    .into());
                };
                if next.is_ascii_digit() && next != '0' || next == 'k' {
                    return Err(refuse(pattern, "a back reference"));
                }
                if matches!(next, 'c' | 'x' | 'u' | 'p' | 'P' | '0') {
                    return Err(refuse(pattern, &format!("the escape \\{next}")));
                }
                escape(pattern, next, false, &mut out)?;
                i += 2;
                can_quantify = !matches!(next, 'b' | 'B');
            }
            '.' => {
                out.push_str(if dot_all {
                    "(?s:.)"
                } else {
                    r"[^\n\r\x{2028}\x{2029}]"
                });
                i += 1;
                can_quantify = true;
            }
            '[' => {
                i += 1;
                out.push('[');
                let negated = chars.get(i) == Some(&'^');
                if negated {
                    out.push('^');
                    i += 1;
                }
                let mut empty = true;
                while i < chars.len() && chars[i] != ']' {
                    let c = chars[i];
                    if c == '\\' {
                        let Some(&next) = chars.get(i + 1) else {
                            return Err(refuse(pattern, "an unterminated class"));
                        };
                        if next.is_ascii_digit()
                            || matches!(next, 'c' | 'x' | 'u' | 'p' | 'P' | 'b' | 'D' | 'W' | 'S')
                        {
                            return Err(refuse(
                                pattern,
                                &format!("the escape \\{next} in a class"),
                            ));
                        }
                        escape(pattern, next, true, &mut out)?;
                        i += 2;
                    } else if c == '-' && !empty && chars.get(i + 1).is_some_and(|n| *n != ']') {
                        out.push('-');
                        i += 1;
                    } else {
                        literal(c, &mut out);
                        i += 1;
                    }
                    empty = false;
                }
                if i >= chars.len() {
                    return Err(refuse(pattern, "an unterminated class"));
                }
                if empty {
                    // `[]` never matches, `[^]` matches anything.
                    out.truncate(out.len() - if negated { 2 } else { 1 });
                    if negated {
                        out.push_str("(?s:.)");
                    } else {
                        out.push_str(r"[^\x{0}-\x{10FFFF}]");
                    }
                } else {
                    out.push(']');
                }
                i += 1;
                can_quantify = true;
            }
            '(' => {
                if chars.get(i + 1) == Some(&'?') {
                    match (chars.get(i + 2), chars.get(i + 3)) {
                        (Some(':'), _) => {
                            out.push_str("(?:");
                            groups.push((false, false));
                            i += 3;
                        }
                        (Some('<'), Some(n)) if *n != '=' && *n != '!' => {
                            let close = chars[i + 3..].iter().position(|c| *c == '>');
                            let Some(close) = close else {
                                return Err(refuse(pattern, "a group name"));
                            };
                            let name: String = chars[i + 3..i + 3 + close].iter().collect();
                            if name.is_empty()
                                || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                            {
                                return Err(refuse(pattern, "a group name"));
                            }
                            out.push_str(&format!("(?P<{name}>"));
                            groups.push((true, false));
                            i += 4 + close;
                        }
                        _ => return Err(refuse(pattern, "a look-around")),
                    }
                } else {
                    out.push('(');
                    groups.push((true, false));
                    i += 1;
                }
                can_quantify = false;
            }
            ')' => {
                let Some((captures, inner)) = groups.pop() else {
                    return Err(refuse(pattern, "unbalanced parentheses"));
                };
                item_group_captures = captures || inner;
                if let Some(parent) = groups.last_mut() {
                    parent.1 = parent.1 || item_group_captures;
                }
                out.push(')');
                i += 1;
                can_quantify = true;
            }
            '*' | '+' | '?' | '{' => {
                // A quantifier, or (for `{` that is not one) a literal.
                let mut end = i + 1;
                let mut quantifier = c != '{';
                if c == '{' {
                    let mut j = i + 1;
                    let digits = |j: &mut usize| {
                        let start = *j;
                        while *j < chars.len() && chars[*j].is_ascii_digit() {
                            *j += 1;
                        }
                        *j > start
                    };
                    if digits(&mut j) {
                        if chars.get(j) == Some(&',') {
                            j += 1;
                            digits(&mut j);
                        }
                        if chars.get(j) == Some(&'}') {
                            quantifier = true;
                            end = j + 1;
                        }
                    }
                }
                if !quantifier {
                    literal('{', &mut out);
                    i += 1;
                    can_quantify = true;
                } else {
                    if !can_quantify {
                        return Err(refuse(pattern, "a quantifier without an item"));
                    }
                    if last_group_captures {
                        return Err(refuse(pattern, "captures in a repeated group"));
                    }
                    let text: String = chars[i..end].iter().collect();
                    out.push_str(&text);
                    i = end;
                    if chars.get(i) == Some(&'?') {
                        out.push('?');
                        i += 1;
                    }
                    can_quantify = false;
                }
            }
            '|' => {
                out.push('|');
                i += 1;
                can_quantify = false;
            }
            '^' | '$' => {
                out.push(c);
                i += 1;
                can_quantify = false;
            }
            ']' | '}' => {
                literal(c, &mut out);
                i += 1;
                can_quantify = true;
            }
            _ => {
                literal(c, &mut out);
                i += 1;
                can_quantify = true;
            }
        }
        last_group_captures = item_group_captures;
    }
    if !groups.is_empty() {
        return Err(refuse(pattern, "unbalanced parentheses"));
    }
    Regex::new(&out).map_err(|_| refuse(pattern, "a construct the translation does not know"))
}

/// The matches of a `replace()`: all of them for `global`, the first one
/// otherwise; after an empty match the search goes on one character later.
pub(crate) fn matches<'t>(regex: &Regex, text: &'t str, global: bool) -> Vec<regex::Captures<'t>> {
    let mut out = Vec::new();
    let mut start = 0;
    while start <= text.len() {
        let Some(captures) = regex.captures_at(text, start) else {
            break;
        };
        let whole = captures
            .get(0)
            .map_or((start, start), |m| (m.start(), m.end()));
        out.push(captures);
        if !global {
            break;
        }
        start = if whole.1 == whole.0 {
            whole.1 + text[whole.1..].chars().next().map_or(1, char::len_utf8)
        } else {
            whole.1
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replace_all(pattern: &str, flags: &str, text: &str, with: &str) -> String {
        let regex = translate(pattern, flags).unwrap_or_else(|_| panic!("{pattern}"));
        let mut out = String::new();
        let mut last = 0;
        for c in matches(&regex, text, flags.contains('g')) {
            let m = c.get(0).unwrap_or_else(|| panic!());
            out.push_str(&text[last..m.start()]);
            out.push_str(with);
            last = m.end();
        }
        out.push_str(&text[last..]);
        out
    }

    #[test]
    fn javascript_patterns_translate() {
        assert_eq!(replace_all("a*", "g", "baaac", "-"), "-b--c-");
        assert_eq!(replace_all("x*", "g", "abc", "-"), "-a-b-c-");
        assert_eq!(replace_all("\\d+", "", "a12b34", "#"), "a#b34");
        assert_eq!(replace_all("[.]", "g", "a.b.c", "_"), "a_b_c");
        assert_eq!(replace_all("A", "gi", "aAa", "x"), "xxx");
        assert_eq!(replace_all("a{2}|{", "g", "aaa{", "-"), "-a-");
        assert!(translate("(?=a)", "").is_err());
        assert!(translate("(a)\\1", "").is_err());
        assert!(translate("(?:(a)|b)+", "").is_err());
        assert!(translate("a", "m").is_err());
    }
}
