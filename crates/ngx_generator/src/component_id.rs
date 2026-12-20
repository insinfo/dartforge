//! The id of a component, the hash Angular uses for its scope attributes.

use crate::metadata::{DirectiveMeta, Encapsulation, OrderedMap};
use crate::selector::CssSelector;

const NOT: u32 = 0x01;
const ATTRIBUTE: u32 = 0x02;
const ELEMENT: u32 = 0x04;
const CLASS: u32 = 0x08;

fn push_rest(s: &CssSelector, out: &mut Vec<String>) {
    out.extend(s.attrs.iter().flat_map(|(n, v)| [n.clone(), v.clone()]));
}

fn push_classes(s: &CssSelector, out: &mut Vec<String>) {
    if !s.class_names.is_empty() {
        out.push(CLASS.to_string());
        out.extend(s.class_names.iter().cloned());
    }
}

/// The selector as Angular's runtime lists it, joined by commas.
fn runtime_selector(selector: Option<&str>, is_compat: bool) -> Result<String, String> {
    let Some(selector) = selector.filter(|s| !s.is_empty()) else {
        return Ok(String::new());
    };
    let mut out = Vec::new();
    for s in CssSelector::parse_dialect(selector, is_compat)? {
        out.push(s.element.clone().filter(|e| e != "*").unwrap_or_default());
        push_rest(&s, &mut out);
        push_classes(&s, &mut out);
        for n in &s.not_selectors {
            if let Some(e) = n.element.as_ref().filter(|e| !e.is_empty()) {
                out.push((NOT | ELEMENT).to_string());
                out.push(e.clone());
                push_rest(n, &mut out);
                push_classes(n, &mut out);
            } else if !n.attrs.is_empty() {
                out.push((NOT | ATTRIBUTE).to_string());
                push_rest(n, &mut out);
                push_classes(n, &mut out);
            } else if !n.class_names.is_empty() {
                out.push((NOT | CLASS).to_string());
                out.extend(n.class_names.iter().cloned());
            }
        }
    }
    Ok(out.join(","))
}

fn json_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\{}{:04x}", 'u', c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn json_map(map: &OrderedMap) -> String {
    let mut out = String::from("{");
    for (i, (k, v)) in map.0.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        json_string(k, &mut out);
        out.push(':');
        json_string(v, &mut out);
    }
    out.push('}');
    out
}

/// Computes the id of a component. `identity` tells the classes of the
/// AngularDart dialect apart.
///
/// # Errors
///
/// Returns the reason when the selector is invalid.
pub fn compute_component_id(m: &DirectiveMeta, identity: Option<&str>) -> Result<String, String> {
    let Some(c) = &m.component else {
        return Err("not a component".to_string());
    };
    let mut inputs = OrderedMap::default();
    for i in &m.inputs {
        inputs.set(&i.binding_property_name, i.class_property_name.clone());
    }
    let mut outputs = OrderedMap::default();
    for o in &m.outputs {
        outputs.set(&o.binding_property_name, o.class_property_name.clone());
    }
    let mut names = vec!["constructor"];
    names.extend(
        m.class
            .info()
            .methods
            .iter()
            .filter(|x| !x.is_static)
            .map(|x| x.name.as_str()),
    );
    let attributes: Vec<&str> = m
        .host
        .attributes
        .0
        .iter()
        .flat_map(|(k, v)| [k.as_str(), v.as_str()])
        .collect();
    let template = c
        .template
        .as_ref()
        .map(|t| t.value.as_str())
        .or(c.template_url.as_deref())
        .unwrap_or("");
    let encapsulation = match c.encapsulation {
        Encapsulation::Emulated => "0",
        Encapsulation::None => "2",
        Encapsulation::ShadowDom => "3",
        Encapsulation::ExperimentalIsolatedShadowDom => "4",
    };
    let mut text = [
        runtime_selector(m.selector.as_deref(), m.is_compat)?,
        template.to_string(),
        m.host.properties.0.len().to_string(),
        attributes.join(","),
        encapsulation.to_string(),
        "true".to_string(),
        m.export_as.join(","),
        json_map(&inputs),
        json_map(&outputs),
        names.join(","),
        (!m.content_queries.is_empty()).to_string(),
        (!m.view_queries.is_empty()).to_string(),
    ]
    .join("|");
    if let Some(i) = identity {
        text.push('|');
        text.push_str(i);
    }
    let mut hash = 0i32;
    for r in text.chars().map(|c| c as u32) {
        let unit = if r > 0xFFFF {
            0xD800 + ((r - 0x1_0000) >> 10)
        } else {
            r
        };
        hash = hash.wrapping_mul(31).wrapping_add(unit.cast_signed());
    }
    Ok(format!("c{}", i64::from(hash) + 2_147_483_648))
}
