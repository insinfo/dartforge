//! Lookups in the DOM schema.

use super::schema_table::{ATTRIBUTE_PROPERTIES, ELEMENTS, EVENTS};
use crate::metadata::Schemas;
use crate::selector::{CssSelector, split_ns_name};

/// How a value must be sanitized.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecurityContext {
    None,
    Html,
    Style,
    Url,
    ResourceUrl,
    AttributeNoBinding,
}

fn find(table: &'static [(&str, &str)], key: &str) -> Option<&'static str> {
    table
        .binary_search_by(|(k, _)| (*k).cmp(key))
        .ok()
        .map(|i| table[i].1)
}

fn element(name: &str) -> Option<&'static (&'static str, &'static str, &'static [&'static str])> {
    ELEMENTS
        .binary_search_by(|(k, ..)| (*k).cmp(name))
        .ok()
        .map(|i| &ELEMENTS[i])
}

fn normalize_tag(tag: &str) -> String {
    let lower = tag.to_lowercase();
    let (ns, name) = split_ns_name(&lower);
    match ns {
        Some(ns @ ("svg" | "math")) => format!(":{ns}:{name}"),
        _ => name.to_string(),
    }
}

/// Whether the tag belongs to the templates, in any namespace.
fn is_angular_tag(tag: &str) -> bool {
    matches!(
        split_ns_name(tag).1,
        "ng-container" | "ng-content" | "ng-template"
    )
}

/// Whether `name`, a lower-case name without namespace, is an HTML element.
pub fn is_known_tag(name: &str) -> bool {
    element(name).is_some()
}

/// Whether the schema, or what `schemas` adds to it, has the element.
pub fn has_element(tag: &str, schemas: Schemas) -> bool {
    let tag = normalize_tag(tag);
    if schemas.no_errors || schemas.custom_elements && tag.contains('-') {
        return true;
    }
    is_angular_tag(&tag) || element(&tag).is_some()
}

/// Whether the element has the property.
pub fn has_property(tag: &str, property: &str, schemas: Schemas) -> bool {
    if schemas.no_errors {
        return true;
    }
    let tag = normalize_tag(tag);
    if is_angular_tag(&tag) {
        return false;
    }
    if schemas.custom_elements && tag.contains('-') {
        return true;
    }
    let mut current = element(&tag).or_else(|| element("unknown"));
    while let Some((_, parent, properties)) = current {
        if properties.binary_search(&property).is_ok() {
            return true;
        }
        current = element(parent);
    }
    false
}

/// Whether an element of the schema has the event. Events bubble, so any of
/// them can be observed on any element.
pub fn is_known_event(name: &str) -> bool {
    EVENTS.binary_search(&name.to_lowercase().as_str()).is_ok()
}

/// Whether `name` is an ARIA attribute.
pub fn is_aria_attribute(name: &str) -> bool {
    name.len() > 5 && name.starts_with("aria-")
}

/// The property an attribute name stands for.
pub fn mapped_property(name: &str) -> &str {
    find(ATTRIBUTE_PROPERTIES, name).unwrap_or(name)
}

const FRAME_ATTRIBUTES: [&str; 7] = [
    "sandbox",
    "allow",
    "allowfullscreen",
    "referrerpolicy",
    "csp",
    "fetchpriority",
    "credentialless",
];

fn in_namespace(ns: &str, tag: &str, property: &str) -> Option<SecurityContext> {
    use SecurityContext as C;
    match ns {
        "svg" => match (tag, property) {
            ("a", "href" | "xlink:href") => Some(C::Url),
            ("animate", "attributename" | "values" | "to" | "from")
            | ("set", "to" | "attributename")
            | ("animatemotion" | "animatetransform", "attributename") => {
                Some(C::AttributeNoBinding)
            }
            _ => None,
        },
        "math" => matches!(property, "href" | "xlink:href").then_some(C::Url),
        "" => match (tag, property) {
            ("iframe", "srcdoc") | (_, "innerhtml" | "outerhtml") => Some(C::Html),
            (_, "style") => Some(C::Style),
            (_, "formaction")
            | ("area", "href")
            | ("a", "href" | "xlink:href")
            | ("form", "action") => Some(C::Url),
            ("base" | "link", "href")
            | ("embed" | "frame" | "iframe", "src")
            | ("object", "codebase" | "data") => Some(C::ResourceUrl),
            ("unknown", "attributename" | "values" | "to" | "from") => Some(C::AttributeNoBinding),
            ("unknown" | "iframe", p) if FRAME_ATTRIBUTES.contains(&p) => {
                Some(C::AttributeNoBinding)
            }
            _ => None,
        },
        _ => None,
    }
}

/// The context of a property or attribute of an element.
pub fn security_context(tag: &str, property: &str, is_attribute: bool) -> SecurityContext {
    let property = if is_attribute {
        mapped_property(property)
    } else {
        property
    };
    let property = property.trim_start_matches(':').to_lowercase();
    let (ns, name) = split_ns_name(tag);
    let name = name.to_lowercase();
    let ns = ns.unwrap_or("");
    let mut context = if ns.is_empty() {
        None
    } else {
        in_namespace(ns, &name, &property)
    };
    context = context.or_else(|| in_namespace("", &name, &property));
    if context.is_none() && ns.is_empty() {
        context = in_namespace("svg", &name, &property);
    }
    context.unwrap_or(SecurityContext::None)
}

/// The contexts that `property` can have on the elements `selector` matches, in
/// order. `None` stands for any element.
pub fn possible_security_contexts(
    selector: Option<&str>,
    property: &str,
    is_attribute: bool,
) -> Vec<SecurityContext> {
    let (namespace, base) = match selector {
        Some(s) if !s.is_empty() => {
            let (ns, name) = split_ns_name(s);
            (ns, Some(name))
        }
        other => (None, other),
    };
    let context_of = |name: &str| {
        let (ns, local) = split_ns_name(name);
        match ns.or(namespace) {
            Some(ns) if !ns.is_empty() => {
                security_context(&format!(":{ns}:{local}"), property, is_attribute)
            }
            _ => security_context(local, property, is_attribute),
        }
    };
    let mut contexts = Vec::new();
    let mut add = |name: &str| {
        let c = context_of(name);
        if !contexts.contains(&c) {
            contexts.push(c);
        }
    };
    let all = || ELEMENTS.iter().map(|(n, ..)| *n);
    match base {
        None => all().for_each(&mut add),
        Some(base) => {
            // Only the elements matter: the operators of AngularDart are accepted.
            for s in CssSelector::parse_dialect(base, true).unwrap_or_default() {
                let excluded: Vec<String> = s
                    .not_selectors
                    .iter()
                    .filter_map(|n| n.element_only())
                    .map(str::to_lowercase)
                    .collect();
                let mut add = |name: &str| {
                    let lower = name.to_lowercase();
                    if !excluded
                        .iter()
                        .any(|e| *e == lower || e == split_ns_name(&lower).1)
                    {
                        add(name);
                    }
                };
                match s.element.as_deref() {
                    Some(e) if !e.is_empty() => {
                        let has = |n: &str| has_element(n, Schemas::default());
                        let spaced = |ns: &str| Some(format!(":{ns}:{e}")).filter(|n| has(n));
                        let name = if has(e) {
                            None
                        } else {
                            spaced("svg").or_else(|| spaced("math"))
                        };
                        add(name.as_deref().unwrap_or(e));
                    }
                    _ => all().for_each(add),
                }
            }
        }
    }
    if contexts.is_empty() {
        contexts.push(SecurityContext::None);
    }
    contexts.sort_unstable();
    contexts
}
