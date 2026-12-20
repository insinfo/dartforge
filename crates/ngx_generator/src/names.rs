//! Small text helpers shared by the metadata and the code generator.

use std::sync::LazyLock;

use regex::Regex;

/// Whether Dart's `String.trim` removes `c`.
pub fn is_trimmed(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

/// Whether `\s` of a Dart regular expression matches `c`.
pub fn is_space(c: char) -> bool {
    is_trimmed(c) && c != '\u{85}'
}

/// `String.trim` of Dart.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_trimmed)
}

/// Whether `c` can be part of a Dart identifier.
pub fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$'
}

/// Whether `s` is a plain ASCII identifier.
pub fn is_identifier(s: &str) -> bool {
    !s.is_empty() && !s.as_bytes()[0].is_ascii_digit() && s.bytes().all(is_word)
}

/// The text with every unqualified identifier replaced by what `f` returns.
pub fn replace_identifiers(text: &str, mut f: impl FnMut(&str) -> Option<String>) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < b.len() {
        let mut j = i;
        while j < b.len() && is_word(b[j]) {
            j += 1;
        }
        if j > i {
            let word = &text[i..j];
            match (i == 0 || b[i - 1] != b'.').then(|| f(word)).flatten() {
                Some(r) => out.push_str(&r),
                None => out.push_str(word),
            }
            i = j;
        }
        while j < b.len() && !is_word(b[j]) {
            j += 1;
        }
        out.push_str(&text[i..j]);
        i = j;
    }
    out
}

/// Whether `text` names one of `names` outside a qualified name.
pub fn mentions(text: &str, names: &[&str]) -> bool {
    let mut found = false;
    replace_identifiers(text, |w| {
        found |= names.contains(&w);
        None
    });
    found
}

/// Splits at commas that are not inside brackets.
pub fn split_top_level(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    for (i, c) in text.bytes().enumerate() {
        match c {
            b'<' | b'(' | b'[' | b'{' => depth += 1,
            b'>' | b')' | b']' | b'}' => depth -= 1,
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

/// The non-empty parts of a list of type arguments.
pub fn split_type_arguments(text: &str) -> Vec<&str> {
    split_top_level(text)
        .into_iter()
        .map(trim)
        .filter(|p| !p.is_empty())
        .collect()
}

/// The prefix and the bare name of a type.
pub fn split_type_name(ty: &str) -> (Option<&str>, &str) {
    let mut t = trim(ty);
    if let Some(s) = t.strip_suffix('?') {
        t = trim(s);
    }
    if let Some(i) = t.find('<') {
        t = trim(&t[..i]);
    }
    match t.split_once('.') {
        Some((p, n)) => (Some(p), n),
        None => (None, t),
    }
}

/// A type parameter and its bound.
#[derive(Clone, Debug)]
pub struct TypeParameter {
    pub name: String,
    pub bound: Option<String>,
}

static TYPE_PARAMETER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:(?:in|out|inout)\s+)?([A-Za-z_$](?:(?-u:\w)|\$)*)(?:\s+extends\s+((?s:.)+))?$")
        .expect("the type parameter pattern is valid")
});

/// Parses `<T, U extends V>`.
pub fn parse_type_parameters(text: Option<&str>) -> Option<Vec<TypeParameter>> {
    let inner = trim(text?);
    let body = inner.strip_prefix('<')?.strip_suffix('>')?;
    let mut params = Vec::new();
    for part in split_top_level(body) {
        let mut part = trim(part);
        while part.starts_with('@') {
            let b = part.as_bytes();
            let mut i = 1;
            while i < b.len() && (is_word(b[i]) || b[i] == b'.') {
                i += 1;
            }
            if i < b.len() && b[i] == b'(' {
                let mut depth = 0;
                let mut close = b.len() - 1;
                for (k, c) in b.iter().enumerate().skip(i) {
                    depth += i32::from(*c == b'(') - i32::from(*c == b')');
                    if depth == 0 {
                        close = k;
                        break;
                    }
                }
                i = close + 1;
            }
            part = trim(&part[i..]);
        }
        let m = TYPE_PARAMETER.captures(part)?;
        params.push(TypeParameter {
            name: m[1].to_string(),
            bound: m.get(2).map(|b| trim(b.as_str()).to_string()),
        });
    }
    Some(params)
}

/// `ty` with the type parameters in `names` replaced. A nullable parameter
/// (`T?`) that gets a nullable type stays nullable once.
pub fn substitute_type_parameters(ty: &str, names: &[(String, String)]) -> String {
    let b = ty.as_bytes();
    let mut out = String::with_capacity(ty.len());
    let mut i = 0;
    while i < b.len() {
        let mut j = i;
        while j < b.len() && is_word(b[j]) {
            j += 1;
        }
        let word = &ty[i..j];
        let is_name = j > i && (i == 0 || b[i - 1] != b'.');
        let value = names.iter().rfind(|(n, _)| is_name && n == word);
        if let Some((_, value)) = value {
            out.push_str(value);
            let rest = ty[j..].trim_start_matches(is_trimmed);
            if rest.starts_with('?') {
                j = ty.len() - rest.len() + 1;
                if !value.ends_with('?') && value != "dynamic" {
                    out.push('?');
                }
            }
        } else {
            out.push_str(word);
        }
        i = j;
        while i < b.len() && !is_word(b[i]) {
            i += 1;
        }
        out.push_str(&ty[j..i]);
    }
    out
}

/// The type arguments that instantiate the type parameters to their bounds.
pub fn instantiate_to_bounds(text: Option<&str>) -> Option<String> {
    instantiate(text, None)
}

/// [`instantiate_to_bounds`] with `Never`, the only type that respects every
/// bound, for the parameters of a bound cycle. `None` without a cycle.
pub fn regular_bounded_arguments(text: Option<&str>) -> Option<String> {
    let cyclic = instantiate(text, Some("Never"))?;
    (Some(&cyclic) != instantiate_to_bounds(text).as_ref()).then_some(cyclic)
}

/// `cyclic` is the argument of the parameters of a bound cycle; by default their
/// bound, with `dynamic` for the parameters that it names.
fn instantiate(text: Option<&str>, cyclic: Option<&str>) -> Option<String> {
    let params = parse_type_parameters(text)?;
    let names: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
    let mut values: Vec<String> = params
        .iter()
        .map(|p| p.bound.clone().unwrap_or_else(|| "dynamic".to_string()))
        .collect();
    let mut resolved: Vec<bool> = values.iter().map(|v| !mentions(v, &names)).collect();
    let substitute = |values: &[String], resolved: &[bool], text: &str| {
        replace_identifiers(text, |w| {
            let i = names.iter().position(|n| *n == w)?;
            Some(if resolved[i] {
                values[i].clone()
            } else {
                "dynamic".to_string()
            })
        })
    };
    loop {
        let mut progress = false;
        for n in 0..names.len() {
            if resolved[n] {
                continue;
            }
            let mut ready = true;
            replace_identifiers(&values[n], |w| {
                if let Some(i) = names.iter().position(|x| *x == w) {
                    ready &= resolved[i];
                }
                None
            });
            if ready {
                values[n] = substitute(&values, &resolved, &values[n]);
                resolved[n] = true;
                progress = true;
            }
        }
        if !progress || resolved.iter().all(|r| *r) {
            break;
        }
    }
    for n in 0..names.len() {
        if !resolved[n] {
            values[n] = match cyclic {
                Some(cyclic) => cyclic.to_string(),
                None => substitute(&values, &resolved, &values[n]),
            };
        }
    }
    Some(format!("<{}>", values.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::{instantiate_to_bounds, split_type_name};

    #[test]
    fn instantiates_type_parameters_to_bounds() {
        assert_eq!(
            instantiate_to_bounds(Some("<T>")).as_deref(),
            Some("<dynamic>")
        );
        assert_eq!(
            instantiate_to_bounds(Some("<T extends num, U extends List<T>>")).as_deref(),
            Some("<num, List<num>>")
        );
        assert_eq!(
            instantiate_to_bounds(Some("<T extends Comparable<T>>")).as_deref(),
            Some("<Comparable<dynamic>>")
        );
        assert_eq!(instantiate_to_bounds(None), None);
    }

    #[test]
    fn splits_type_names() {
        assert_eq!(split_type_name("p.Foo<int>?"), (Some("p"), "Foo"));
        assert_eq!(split_type_name("Foo"), (None, "Foo"));
    }
}
