//! CSS selectors of directives and how nodes match them.

use std::sync::LazyLock;

use regex::Regex;

/// A compound selector: element, classes, attributes and `:not()` parts.
#[derive(Clone, Debug, Default)]
pub struct CssSelector {
    pub element: Option<String>,
    pub class_names: Vec<String>,
    /// Attribute names and values.
    pub attrs: Vec<(String, String)>,
    pub not_selectors: Vec<CssSelector>,
}

static SELECTOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(:not\()|",
        r"(([.#]?)(?:-|(?-u:\w))+)|",
        r#"\[((?:[-.*\\$]|(?-u:\w))+)(?:="([^\]"']*)"|='([^\]"']*)'|=([^\]"']*))?\]|"#,
        r"(\))|",
        r"(\s*,\s*)"
    ))
    .expect("the selector pattern is valid")
});

impl CssSelector {
    /// Parses a selector list.
    ///
    /// # Errors
    ///
    /// Returns the reason when the selector is not supported.
    pub fn parse(selector: &str) -> Result<Vec<CssSelector>, String> {
        let mut results = Vec::new();
        let mut main = CssSelector::default();
        let mut not: Option<CssSelector> = None;
        let finish = |mut s: CssSelector, results: &mut Vec<CssSelector>| {
            if !s.not_selectors.is_empty()
                && s.element.as_deref().is_none_or(str::is_empty)
                && s.class_names.is_empty()
                && s.attrs.is_empty()
            {
                s.element = Some("*".to_string());
            }
            results.push(s);
        };
        for m in SELECTOR.captures_iter(selector) {
            if m.get(1).is_some() {
                if not.is_some() {
                    return Err("Nesting :not in a selector is not allowed".to_string());
                }
                not = Some(CssSelector::default());
            }
            let current = not.as_mut().unwrap_or(&mut main);
            if let Some(tag) = m.get(2) {
                let tag = tag.as_str();
                match &m[3] {
                    "#" => current.add_attribute("id", &tag[1..]),
                    "." => current.add_class_name(&tag[1..]),
                    _ => current.element = Some(tag.to_string()),
                }
            }
            if let Some(attr) = m.get(4) {
                let value = m
                    .get(5)
                    .or(m.get(6))
                    .or(m.get(7))
                    .map_or("", |v| v.as_str());
                let name = unescape_attribute(attr.as_str())?;
                current.add_attribute(&name, value);
            }
            if m.get(8).is_some()
                && let Some(n) = not.take()
            {
                main.not_selectors.push(n);
            }
            if m.get(9).is_some() {
                if not.is_some() {
                    return Err("Multiple selectors in :not are not supported".to_string());
                }
                finish(std::mem::take(&mut main), &mut results);
            }
        }
        // An unclosed `:not(` still belongs to the selector.
        if let Some(n) = not.take() {
            main.not_selectors.push(n);
        }
        finish(main, &mut results);
        Ok(results)
    }

    /// Adds an attribute; values match in lower case.
    pub fn add_attribute(&mut self, name: &str, value: &str) {
        self.attrs.push((name.to_string(), value.to_lowercase()));
    }

    /// Adds a class; classes match in lower case.
    pub fn add_class_name(&mut self, name: &str) {
        self.class_names.push(name.to_lowercase());
    }

    /// The element when the selector names nothing else.
    pub fn element_only(&self) -> Option<&str> {
        let only =
            self.class_names.is_empty() && self.attrs.is_empty() && self.not_selectors.is_empty();
        self.element.as_deref().filter(|e| only && !e.is_empty())
    }

    /// Whether the node described by `node` matches this selector.
    pub fn matches(&self, node: &CssSelector) -> bool {
        self.matches_positive(node) && !self.not_selectors.iter().any(|n| n.matches_positive(node))
    }

    fn matches_positive(&self, node: &CssSelector) -> bool {
        let element = self.element.as_deref().filter(|e| !e.is_empty());
        if element.is_none() && self.class_names.is_empty() && self.attrs.is_empty() {
            return false;
        }
        if let Some(e) = element {
            let Some(node_element) = node.element.as_deref() else {
                return false;
            };
            let terminal = self.class_names.is_empty() && self.attrs.is_empty();
            if node_element != e && !(terminal && e == "*") {
                return false;
            }
        }
        if !self
            .class_names
            .iter()
            .all(|c| node.class_names.contains(c))
        {
            return false;
        }
        let last = self.attrs.len().wrapping_sub(1);
        self.attrs.iter().enumerate().all(|(i, (name, value))| {
            node.attrs.iter().any(|(n, v)| {
                n == name && (value.is_empty() || v == value || (i == last && value == "*"))
            })
        })
    }
}

fn unescape_attribute(attr: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut escaping = false;
    for c in attr.chars() {
        if c == '\\' {
            escaping = true;
            continue;
        }
        if c == '$' && !escaping {
            return Err(format!(
                "Error in attribute selector \"{attr}\". Unescaped \"$\" is not supported. Please escape with \"\\$\"."
            ));
        }
        escaping = false;
        out.push(c);
    }
    Ok(out)
}

/// Splits `:ns:name` into its namespace and local name. Another text, such as
/// `:name`, has no namespace.
pub fn split_ns_name(name: &str) -> (Option<&str>, &str) {
    match name.strip_prefix(':').and_then(|rest| rest.split_once(':')) {
        Some((ns, local)) if !ns.is_empty() => (Some(ns), local),
        _ => (None, name),
    }
}

#[cfg(test)]
mod tests {
    use super::{CssSelector, split_ns_name};

    fn node(element: &str, attrs: &[(&str, &str)]) -> CssSelector {
        let mut s = CssSelector {
            element: Some(element.to_string()),
            ..Default::default()
        };
        for (n, v) in attrs {
            s.add_attribute(n, v);
            if *n == "class" {
                v.split_whitespace().for_each(|c| s.add_class_name(c));
            }
        }
        s
    }

    fn matches(selector: &str, n: &CssSelector) -> bool {
        CssSelector::parse(selector)
            .expect("valid selector")
            .iter()
            .any(|s| s.matches(n))
    }

    #[test]
    fn splits_only_complete_namespaces() {
        assert_eq!(split_ns_name(":svg:path"), (Some("svg"), "path"));
        assert_eq!(split_ns_name(":a"), (None, ":a"));
        assert_eq!(split_ns_name("::a"), (None, "::a"));
        assert_eq!(split_ns_name("a:b"), (None, "a:b"));
    }

    #[test]
    fn nodes_without_a_tag_match_only_negations() {
        let n = node("", &[]);
        assert!(matches(":not(span)", &n));
        assert!(matches(":not([a]):not(.b)", &n));
        assert!(!matches("span", &n));
        assert!(!matches("[a]", &n));
    }

    #[test]
    fn matches_elements_classes_and_attributes() {
        let n = node("input", &[("type", "text"), ("class", "a b")]);
        assert!(matches("input", &n));
        assert!(matches("input[type=text].b", &n));
        assert!(matches("[type='text']", &n));
        assert!(matches("[type]", &n));
        assert!(matches("span, .a", &n));
        assert!(matches("input:not([type=checkbox])", &n));
        assert!(!matches("input:not([type=text])", &n));
        assert!(matches(":not(span)", &n));
        assert!(!matches("[type=radio]", &n));
    }
}
