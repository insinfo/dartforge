//! The JavaScript semantics Less relies on (port of the `js.dart` of the
//! ngx_next port): number formatting and coercion, `Math.round`, the character
//! classes of the regular expressions, and the templates of `replace`.
//!
//! Offsets are byte offsets in UTF-8 text here, where Dart counts UTF-16 code
//! units: the conversions are at the edges ([`utf16_len`]).

/// `String(value)` of a JavaScript number (and of Dart's `double.toString`,
/// which the port uses): the shortest digits that round-trip, in exponential
/// form from 1e21 and below 1e-6.
pub(crate) fn js_number(value: f64) -> String {
    if value == 0.0 {
        return "0".into(); // Also -0.
    }
    if value.is_nan() {
        return "NaN".into();
    }
    if value.is_infinite() {
        return if value > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    // `{:e}` prints the shortest digits that round-trip: `d.ddde[-]x`.
    let formatted = format!("{:e}", value.abs());
    let (mantissa, exponent) = formatted.split_once('e').unwrap_or((&formatted, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exponent + 1;
    let mut out = String::new();
    if value < 0.0 {
        out.push('-');
    }
    if k <= n && n <= 21 {
        out.push_str(&digits);
        for _ in 0..(n - k) {
            out.push('0');
        }
    } else if 0 < n && n <= 21 {
        out.push_str(&digits[..n as usize]);
        out.push('.');
        out.push_str(&digits[n as usize..]);
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        for _ in 0..(-n) {
            out.push('0');
        }
        out.push_str(&digits);
    } else {
        out.push_str(&digits[..1]);
        if k > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        let e = n - 1;
        out.push(if e < 0 { '-' } else { '+' });
        out.push_str(&e.abs().to_string());
    }
    out
}

/// `Math.round(value)`: halves round up (also the negative ones).
pub(crate) fn js_round(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    let rounded = value.round();
    if value - rounded == 0.5 {
        rounded + 1.0
    } else {
        rounded
    }
}

/// Dart's `double.tryParse` of an already trimmed text.
pub(crate) fn dart_parse_double(text: &str) -> Option<f64> {
    match text {
        "NaN" => return Some(f64::NAN),
        "Infinity" | "+Infinity" => return Some(f64::INFINITY),
        "-Infinity" => return Some(f64::NEG_INFINITY),
        _ => {}
    }
    let b = text.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let digits_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut digits = i - digits_start;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let fraction = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        digits += i - fraction;
    }
    if digits == 0 {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let exponent = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == exponent {
            return None;
        }
    }
    if i != b.len() {
        return None;
    }
    text.parse::<f64>().ok()
}

/// `Number(value)` of a string, as the port has it.
pub(crate) fn js_to_number(value: &str) -> f64 {
    let text = dart_trim(value);
    if text.is_empty() {
        return 0.0;
    }
    dart_parse_double(text).unwrap_or(f64::NAN)
}

/// `parseFloat(value)`: the number `value` starts with, or NaN
/// (`^\s*([+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?)`).
pub(crate) fn js_parse_float(value: &str) -> f64 {
    let start = value.len() - value.trim_start_matches(|c: char| is_space(c as u32)).len();
    let b = value.as_bytes();
    let mut i = start;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let int_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i > int_start {
        if i < b.len() && b[i] == b'.' {
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    } else if i < b.len() && b[i] == b'.' && i + 1 < b.len() && b[i + 1].is_ascii_digit() {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    } else {
        return f64::NAN;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let exponent = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > exponent {
            i = j;
        }
    }
    value[start..i].parse::<f64>().unwrap_or(f64::NAN)
}

/// `[0-9]`.
pub(crate) fn is_digit(c: i32) -> bool {
    (0x30..=0x39).contains(&c)
}

/// `[A-Za-z]`.
pub(crate) fn is_letter(c: i32) -> bool {
    (0x61..=0x7A).contains(&c) || (0x41..=0x5A).contains(&c)
}

/// `\w`.
pub(crate) fn is_word_char(c: i32) -> bool {
    is_letter(c) || is_digit(c) || c == 0x5F
}

/// `[\w-]`.
pub(crate) fn is_name_char(c: i32) -> bool {
    is_letter(c) || is_digit(c) || c == 0x5F || c == 0x2D
}

/// `[A-Fa-f0-9]`.
pub(crate) fn is_hex_digit(c: i32) -> bool {
    is_digit(c) || (0x61..=0x66).contains(&c) || (0x41..=0x46).contains(&c)
}

/// `\s` of a code point.
pub(crate) fn is_space(c: u32) -> bool {
    if c <= 0x20 {
        return c == 0x20 || (0x09..=0x0D).contains(&c);
    }
    if c < 0xA0 {
        return false;
    }
    c == 0xA0
        || c == 0xFEFF
        || c == 0x1680
        || (0x2000..=0x200A).contains(&c)
        || c == 0x2028
        || c == 0x2029
        || c == 0x202F
        || c == 0x205F
        || c == 0x3000
}

/// What Dart's `String.trim` removes.
pub(crate) fn is_dart_whitespace(c: char) -> bool {
    let c = c as u32;
    (0x09..=0x0D).contains(&c)
        || c == 0x20
        || c == 0x85
        || c == 0xA0
        || c == 0x1680
        || (0x2000..=0x200A).contains(&c)
        || c == 0x2028
        || c == 0x2029
        || c == 0x202F
        || c == 0x205F
        || c == 0x3000
        || c == 0xFEFF
}

/// Dart's `String.trim`.
pub(crate) fn dart_trim(text: &str) -> &str {
    text.trim_matches(is_dart_whitespace)
}

/// The number of UTF-16 code units of `text` (Dart's `length`).
pub(crate) fn utf16_len(text: &str) -> usize {
    if text.is_ascii() {
        return text.len();
    }
    text.chars().map(char::len_utf16).sum()
}

/// The order of two strings by their UTF-16 code units (Dart's `compareTo`).
pub(crate) fn utf16_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// A group of a regular expression match, as the templates of `replace` see it.
pub(crate) struct ReplaceMatch<'a> {
    pub start: usize,
    pub end: usize,
    /// The groups, the whole match first; `None` when a group did not take part.
    pub groups: Vec<Option<&'a str>>,
    /// The names of the groups (index into `groups`).
    pub names: Vec<(String, usize)>,
}

/// The expansion of a `replace` template (`$$`, `$&`, `` $` ``, `$'`,
/// `$<name>`, `$n`, `$nn`) for one match of `text`.
pub(crate) fn js_expand(text: &str, m: &ReplaceMatch<'_>, template: &str) -> String {
    let t = template.as_bytes();
    let mut out = String::new();
    let has_names = !m.names.is_empty();
    let group_count = m.groups.len() - 1;
    let mut i = 0;
    let mut literal_start = 0;
    while i < t.len() {
        if t[i] != b'$' || i + 1 == t.len() {
            i += 1;
            continue;
        }
        out.push_str(&template[literal_start..i]);
        match t[i + 1] {
            b'$' => {
                out.push('$');
                i += 2;
            }
            b'&' => {
                out.push_str(m.groups[0].unwrap_or(""));
                i += 2;
            }
            b'`' => {
                out.push_str(&text[..m.start]);
                i += 2;
            }
            b'\'' => {
                out.push_str(&text[m.end..]);
                i += 2;
            }
            b'<' if has_names && template[i..].contains('>') => {
                let end = i + template[i..].find('>').unwrap_or(0);
                let name = &template[i + 2..end];
                if let Some((_, index)) = m.names.iter().find(|(n, _)| n == name) {
                    out.push_str(m.groups[*index].unwrap_or(""));
                }
                i = end + 1;
            }
            _ => {
                let mut end = i + 1;
                while end < t.len() && end < i + 3 && t[end].is_ascii_digit() {
                    end += 1;
                }
                while end > i + 1 {
                    let group: usize = template[i + 1..end].parse().unwrap_or(0);
                    if group >= 1 && group <= group_count {
                        out.push_str(m.groups[group].unwrap_or(""));
                        break;
                    }
                    end -= 1;
                }
                if end == i + 1 {
                    out.push('$');
                }
                i = end;
            }
        }
        literal_start = i;
    }
    out.push_str(&template[literal_start.min(t.len())..]);
    out
}

/// Dart's `math.max`: NaN when either is NaN.
pub(crate) fn dmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// Dart's `math.min`: NaN when either is NaN.
pub(crate) fn dmin(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// Dart's `toStringAsFixed`: exact digits, ties away from zero, the sign of
/// a negative zero kept, and the exponential form from 1e21.
pub(crate) fn to_fixed(x: f64, precision: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    let ax = x.abs();
    if ax >= 1e21 {
        return js_number(x);
    }
    let sign = if x.is_sign_negative() { "-" } else { "" };
    // Rust rounds exact ties to even: find them with more digits.
    let long = format!("{:.*}", precision + 30, ax);
    let point = long.find('.').unwrap_or(long.len());
    let tail = &long[point + 1 + precision..];
    if tail.starts_with('5') && tail[1..].bytes().all(|b| b == b'0') {
        // A tie: round the magnitude up.
        let kept = &long[..point + 1 + precision];
        let mut digits: Vec<u8> = kept.bytes().filter(|b| *b != b'.').collect();
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            if digits[i] == b'9' {
                digits[i] = b'0';
            } else {
                digits[i] += 1;
                break;
            }
        }
        let int_len = digits.len() - precision;
        let mut out = String::from(sign);
        out.push_str(std::str::from_utf8(&digits[..int_len]).unwrap_or("0"));
        if precision > 0 {
            out.push('.');
            out.push_str(std::str::from_utf8(&digits[int_len..]).unwrap_or(""));
        }
        return out;
    }
    format!("{sign}{:.*}", precision, ax)
}

/// Dart's `toUpperCase` (as far as one character maps to one).
pub(crate) fn dart_upper(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_uppercase();
    }
    text.chars()
        .map(|c| {
            let mut upper = c.to_uppercase();
            match (upper.next(), upper.next()) {
                (Some(u), None) => u,
                _ => c,
            }
        })
        .collect()
}

/// Dart's `toLowerCase` (as far as one character maps to one).
pub(crate) fn dart_lower(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.chars()
        .map(|c| {
            let mut lower = c.to_lowercase();
            match (lower.next(), lower.next()) {
                (Some(l), None) => l,
                _ => c,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_print_as_javascript_does() {
        assert_eq!(js_number(1.0), "1");
        assert_eq!(js_number(-0.0), "0");
        assert_eq!(js_number(0.1), "0.1");
        assert_eq!(js_number(1.5e-7), "1.5e-7");
        assert_eq!(js_number(0.000001), "0.000001");
        assert_eq!(js_number(1e21), "1e+21");
        assert_eq!(js_number(123456789012345680000.0), "123456789012345680000");
        assert_eq!(js_number(-12.25), "-12.25");
        assert_eq!(js_number(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(js_number(f64::NAN), "NaN");
    }

    #[test]
    fn rounding_and_parsing() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(-2.6), -3.0);
        assert!(js_to_number("1px").is_nan());
        assert_eq!(js_to_number(" 12 "), 12.0);
        assert_eq!(js_parse_float("12.5px"), 12.5);
        assert_eq!(js_parse_float(" .5e2x"), 50.0);
        assert!(js_parse_float("px").is_nan());
    }

    #[test]
    fn fixed_rounds_as_dart() {
        assert_eq!(to_fixed(-0.0, 2), "-0.00");
        assert_eq!(to_fixed(2.001953125, 8), "2.00195313");
        assert_eq!(to_fixed(0.125, 2), "0.13");
        assert_eq!(to_fixed(-0.125, 2), "-0.13");
        assert_eq!(to_fixed(1e21, 2), "1e+21");
        assert_eq!(to_fixed(1.5e-7, 20), "0.00000015000000000000");
        assert_eq!(to_fixed(123.456, 20), "123.45600000000000306954");
        assert_eq!(to_fixed(9.995, 2), "9.99");
        assert_eq!(to_fixed(99.5, 0), "100");
    }

    #[test]
    fn templates_expand() {
        let text = "abc";
        let m = ReplaceMatch {
            start: 1,
            end: 2,
            groups: vec![Some("b"), Some("b")],
            names: vec![],
        };
        assert_eq!(js_expand(text, &m, "[$1|$&|$`|$'|$$|$2]"), "[b|b|a|c|$|$2]");
    }
}
