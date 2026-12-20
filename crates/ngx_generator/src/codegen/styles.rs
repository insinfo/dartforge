//! The styles of a component.

use std::path::{Path, PathBuf};

use super::record_resource;
use super::sass::{self, Failure, Language};
use super::shadow_css::{ShadowCss, namespace_css_variables};
use crate::diagnostics::Problem;
use crate::emit::{Compiler, resource_path};
use crate::metadata::{DirectiveMeta, Encapsulation};
use crate::names::trim;
use crate::program::scheme;
use crate::template::Template;

/// The start of a CSS file written by the official compiler from a Sass file.
const GENERATED_CSS_MARKER: &str = "/* GENERATED CODE - DO NOT MODIFY BY HAND.";

/// Why a custom element with a shadow root cannot have `selector`.
fn shadow_selector_error(selector: &str) -> Option<&'static str> {
    if selector.contains('.') || (selector.contains('[') && selector.contains(']')) {
        None
    } else if !selector.starts_with(|c: char| c.is_ascii_lowercase()) {
        Some("Selector of a ShadowDom-encapsulated component must start with a lower case letter.")
    } else if selector.contains(|c: char| c.is_ascii_uppercase()) {
        Some("Selector of a ShadowDom-encapsulated component must all be in lower case.")
    } else if !selector.contains('-') {
        Some("Selector of a component that uses ViewEncapsulation.ShadowDom must contain a hyphen.")
    } else {
        None
    }
}

/// The CSS of a sheet. Refuses Sass when the compiler does not allow it.
fn to_css(
    c: &Compiler,
    m: &DirectiveMeta,
    source: String,
    file: &Path,
    language: Language,
    feature: &str,
) -> Result<String, Problem> {
    let (unit, at) = (m.class.unit(), m.class.info().offset);
    if language == Language::Css {
        return Ok(source);
    }
    if !c.sass {
        return Err(Problem::unsupported(unit, at, feature));
    }
    sass::compile(&source, file, language).map_err(|f| match f {
        Failure::Unsupported(feature) => Problem::unsupported(unit, at, feature),
        Failure::Error(message) => Problem::error(unit, at, message),
    })
}

fn read_sheet(c: &Compiler, m: &DirectiveMeta, url: &str) -> Result<String, Problem> {
    const FEATURE: &str = "Sass or Less style file";
    let (unit, at) = (m.class.unit(), m.class.info().offset);
    let path = match scheme(url) {
        None => Some(resource_path(unit, url)),
        Some("package") => c.program.packages.file_path(url),
        Some(_) => None,
    };
    let missing = || {
        Problem::error(
            unit,
            at,
            format!("Could not read style '{url}' of {}", m.name()),
        )
    };
    let path = path.ok_or_else(missing)?;
    let language = Language::of_path(&path);
    record_resource(&path);
    let text = std::fs::read_to_string(&path);
    if language != Language::Css {
        let file = Path::new(&path);
        return to_css(c, m, text.map_err(|_| missing())?, file, language, FEATURE);
    }
    if let Ok(text) = text
        && !text.starts_with(GENERATED_CSS_MARKER)
    {
        return Ok(text);
    }
    // A CSS file that does not exist, or that a build wrote, stands for the
    // Sass file next to it.
    let base = match path.len().checked_sub(".css".len()) {
        Some(end) if path.as_bytes()[end..].eq_ignore_ascii_case(b".css") => &path[..end],
        _ => &path,
    };
    for (extension, language) in [("scss", Language::Scss), ("sass", Language::Sass)] {
        let file = PathBuf::from(format!("{base}.{extension}"));
        record_resource(&file.to_string_lossy());
        if let Ok(text) = std::fs::read_to_string(&file) {
            return to_css(c, m, text, &file, language, FEATURE);
        }
    }
    Err(missing())
}

/// The style sheets of a component and the encapsulation they need.
pub(super) fn compile(
    c: &Compiler,
    m: &DirectiveMeta,
    template: &Template,
    problems: &mut Vec<Problem>,
) -> (Vec<String>, Encapsulation) {
    let Some(component) = &m.component else {
        return (Vec::new(), Encapsulation::None);
    };
    let (unit, at) = (m.class.unit(), m.class.info().offset);
    let mut sheets = Vec::new();
    for url in component.style_urls.iter().chain(&template.style_urls) {
        match read_sheet(c, m, url) {
            Ok(css) => sheets.push(css),
            Err(p) => problems.push(p),
        }
    }
    // The `<style>` elements of an external template are always CSS.
    let template_language = if component.template.is_some() {
        c.inline_language
    } else {
        Language::Css
    };
    let file = Path::new(&unit.path);
    let inline = component
        .styles
        .iter()
        .map(|s| (&s.value, c.inline_language))
        .chain(template.styles.iter().map(|s| (s, template_language)));
    let mut refused = false;
    for (source, language) in inline {
        let feature = "inline styles in a language other than CSS";
        match to_css(c, m, source.clone(), file, language, feature) {
            Ok(css) => sheets.push(css),
            Err(p) if !refused => {
                refused = true;
                problems.push(p);
            }
            Err(_) => {}
        }
    }
    if let Some(option) = c.style_option
        && !sheets.is_empty()
    {
        problems.push(Problem::unsupported(
            unit,
            at,
            format!("styles with the ngx.json option '{option}'"),
        ));
    }
    let encapsulation = component.encapsulation;
    if encapsulation.is_shadow()
        && let Some(e) = m.selector.as_deref().and_then(shadow_selector_error)
    {
        problems.push(Problem::error(unit, at, e));
    }
    let mut shadow = ShadowCss::default();
    let compiled: Vec<String> = sheets
        .iter()
        .map(|s| namespace_css_variables(s))
        .map(|s| {
            if encapsulation == Encapsulation::Emulated {
                shadow.shim(&s)
            } else {
                s
            }
        })
        .filter(|s| !trim(s).is_empty())
        .collect();
    if compiled.is_empty() && encapsulation == Encapsulation::Emulated {
        return (compiled, Encapsulation::None);
    }
    (compiled, encapsulation)
}
