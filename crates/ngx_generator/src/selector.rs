//! CSS selectors of directives and how nodes match them.

use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::names::is_space;

/// A compound selector: element, classes, attributes and `:not()` parts.
#[derive(Clone, Debug, Default)]
pub struct CssSelector {
    pub element: Option<String>,
    pub class_names: Vec<String>,
    /// Attribute names and values.
    pub attrs: Vec<(String, String)>,
    pub not_selectors: Vec<CssSelector>,
    /// What AngularDart asks of the values of attributes that are also in
    /// `attrs`, without value.
    pub(crate) operators: Vec<AttributeOperator>,
}

/// `[name^=operand]` and the like, which Angular does not have.
#[derive(Clone, Debug)]
pub(crate) struct AttributeOperator {
    name: String,
    operator: char,
    operand: String,
}

impl AttributeOperator {
    fn accepts(&self, value: &str) -> bool {
        let operand = self.operand.as_str();
        match self.operator {
            '~' => value.split(is_space).any(|word| word == operand),
            '|' => {
                let rest = value.strip_prefix(operand);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
            }
            '^' => value.starts_with(operand),
            '$' => value.ends_with(operand),
            _ => value.contains(operand),
        }
    }
}

static OPERATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\[((?:-|(?-u:\w))+)([~|^$*])=",
        r#"(?:"([^\]"']*)"|'([^\]"']*)'|([^\]"']*))\]"#
    ))
    .expect("the operator pattern is valid")
});

/// Stands for an operator in the text of a selector, with its index.
const OPERATOR_MARK: &str = "ngx-operator:";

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
        Self::parse_with(selector, &[])
    }

    /// Parses a selector list of an AngularDart class when `is_compat`: its
    /// attributes may have the operators `~=`, `|=`, `^=`, `$=` and `*=`.
    ///
    /// # Errors
    ///
    /// Returns the reason when the selector is not supported.
    pub fn parse_dialect(selector: &str, is_compat: bool) -> Result<Vec<CssSelector>, String> {
        if !is_compat {
            return Self::parse(selector);
        }
        let mut operators = Vec::new();
        let marked = OPERATOR.replace_all(selector, |m: &Captures<'_>| {
            let operand = m.get(3).or(m.get(4)).or(m.get(5));
            let operand = operand.map_or("", |o| o.as_str());
            // Nothing is selected by an empty value, which is then ignored.
            if operand.is_empty() {
                return String::new();
            }
            operators.push(AttributeOperator {
                name: m[1].to_string(),
                operator: m[2].chars().next().unwrap_or('*'),
                operand: operand.to_lowercase(),
            });
            format!("[{}={OPERATOR_MARK}{}]", &m[1], operators.len() - 1)
        });
        Self::parse_with(&marked, &operators)
    }

    fn parse_with(
        selector: &str,
        operators: &[AttributeOperator],
    ) -> Result<Vec<CssSelector>, String> {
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
                let operator = value.strip_prefix(OPERATOR_MARK);
                let operator = operator.and_then(|i| operators.get(i.parse::<usize>().ok()?));
                if let Some(operator) = operator {
                    current.add_attribute(&operator.name, "");
                    current.operators.push(operator.clone());
                } else {
                    let name = unescape_attribute(attr.as_str())?;
                    current.add_attribute(&name, value);
                }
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

    /// Whether the attributes of `node` have the values that the operators ask
    /// for.
    fn matches_operators(&self, node: &CssSelector) -> bool {
        self.operators.iter().all(|o| {
            let mut values = node.attrs.iter().filter(|(name, _)| *name == o.name);
            values.any(|(_, value)| o.accepts(value))
        })
    }

    fn matches_positive(&self, node: &CssSelector) -> bool {
        if !self.matches_operators(node) {
            return false;
        }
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

/// What a selector asks of a node, in the order in which the official compiler
/// looks at it.
#[derive(Clone, Copy, PartialEq)]
enum Part<'a> {
    Element(&'a str),
    Class(&'a str),
    Attribute(&'a str, &'a str),
}

impl CssSelector {
    fn parts(&self) -> Vec<Part<'_>> {
        let element = self.element.as_deref().filter(|e| !e.is_empty());
        let classes = self.class_names.iter().map(|c| Part::Class(c));
        let attributes = self.attrs.iter().map(|(n, v)| Part::Attribute(n, v));
        element
            .map(Part::Element)
            .into_iter()
            .chain(classes)
            .chain(attributes)
            .collect()
    }
}

/// The lists of selectors that match a node, in the order in which the official
/// compiler finds them. A list of one selector is found each time the node has
/// what it asks for.
pub fn matches_in_order(lists: &[&[CssSelector]], node: &CssSelector) -> Vec<usize> {
    let selectors: Vec<(usize, &CssSelector)> = lists
        .iter()
        .enumerate()
        .flat_map(|(i, list)| list.iter().map(move |s| (i, s)))
        .collect();
    let parts: Vec<(usize, Vec<Part<'_>>)> = selectors
        .iter()
        .enumerate()
        .map(|(i, (_, s))| (i, s.parts()))
        .collect();
    let candidates: Vec<(usize, &[Part<'_>])> =
        parts.iter().map(|(i, p)| (*i, p.as_slice())).collect();
    let mut found = Vec::new();
    visit(&candidates, node, &mut |i| {
        let (list, selector) = selectors[i];
        let is_once = lists[list].len() > 1;
        if !(is_once && found.contains(&list))
            && selector.matches_operators(node)
            && !selector
                .not_selectors
                .iter()
                .any(|n| n.matches_positive(node))
        {
            found.push(list);
        }
    });
    found
}

/// Calls `found` with each of `candidates` whose parts `node` has.
fn visit(candidates: &[(usize, &[Part<'_>])], node: &CssSelector, found: &mut impl FnMut(usize)) {
    let mut steps: Vec<(Vec<Part<'_>>, Vec<Part<'_>>)> = Vec::new();
    if let Some(e) = node.element.as_deref() {
        steps.push((
            vec![Part::Element(e), Part::Element("*")],
            vec![Part::Element(e)],
        ));
    }
    for c in &node.class_names {
        steps.push((vec![Part::Class(c)], vec![Part::Class(c)]));
    }
    for (name, value) in &node.attrs {
        // The last attribute of a selector may have any value.
        let any = Part::Attribute(name, "*");
        let mut last = Vec::new();
        let mut others = Vec::new();
        if !value.is_empty() {
            last.extend([Part::Attribute(name, ""), any]);
            others.push(Part::Attribute(name, ""));
        }
        last.extend([Part::Attribute(name, value), any]);
        others.push(Part::Attribute(name, value));
        steps.push((last, others));
    }
    for (last, others) in steps {
        for part in last {
            for (i, parts) in candidates {
                if **parts == [part] {
                    found(*i);
                }
            }
        }
        for part in others {
            let inner: Vec<(usize, &[Part<'_>])> = candidates
                .iter()
                .filter(|(_, p)| p.len() > 1 && p[0] == part)
                .map(|(i, p)| (*i, &p[1..]))
                .collect();
            if !inner.is_empty() {
                visit(&inner, node, found);
            }
        }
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
    use super::{CssSelector, matches_in_order, split_ns_name};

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

    #[test]
    fn angular_dart_selects_with_operators() {
        let n = node("a", &[("href", "https://X.org/a.PDF"), ("k", "one two-x")]);
        let matches = |selector: &str| {
            let list = CssSelector::parse_dialect(selector, true).expect("valid selector");
            let lists: [&[CssSelector]; 1] = [&list];
            let found = list.iter().any(|s| s.matches(&n));
            assert_eq!(matches_in_order(&lists, &n).len(), usize::from(found));
            found
        };
        for selector in [
            "[href^=https]",
            "a[href$='.pdf']",
            "[href*=\"X.ORG\"][k]",
            "[k~=one]",
            "[k|='one two']",
            "b, [k~=two-x]",
            "a:not([k~=two])",
            // An empty value is ignored.
            "a[k^='']",
        ] {
            assert!(matches(selector), "{selector}");
        }
        for selector in [
            "[href^=http:]",
            "[href$=pd]",
            "[k~=two]",
            "[k|=one]",
            "[z*=a]",
            "a:not([k^=one])",
        ] {
            assert!(!matches(selector), "{selector}");
        }
        assert!(CssSelector::parse("[href$=pdf]").is_err());
    }

    #[test]
    fn finds_lists_in_the_order_of_the_official_matcher() {
        let n = node("div", &[("class", "c"), ("a", "1")]);
        let lists: Vec<Vec<CssSelector>> = [
            "[a]",
            "div",
            ":not(b)",
            ".c",
            "div[a]",
            "[a], div",
            "[a]:not(.c)",
            "b",
        ]
        .iter()
        .map(|s| CssSelector::parse(s).expect("valid selector"))
        .collect();
        let lists: Vec<&[CssSelector]> = lists.iter().map(Vec::as_slice).collect();
        // The element first, then the classes and the attributes. A list is found
        // once.
        assert_eq!(matches_in_order(&lists, &n), [1, 5, 2, 4, 3, 0]);
    }
}
