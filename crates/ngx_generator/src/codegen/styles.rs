//! The styles of a component.

use std::borrow::Cow;
use std::path::Path;

use super::lowering::may_need_changes;
use super::sass::{self, Failure, Language};
use super::shadow_css::{ShadowCss, namespace_css_variables};
use super::style_resources::{Media, Refused, parent};
use super::{TemplateInfo, locations, read_resource};
use crate::diagnostics::Problem;
use crate::emit::Compiler;
use crate::expr::units;
use crate::metadata::{DirectiveMeta, Encapsulation};
use crate::names::trim;
use crate::program::location_in;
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

/// The styles of a component.
pub(super) struct Styles {
    pub sheets: Vec<String>,
    pub encapsulation: Encapsulation,
    /// The files that the sheets name.
    pub media: Vec<Media>,
}

/// Where the text of a sheet is, for the problems in it.
#[derive(Clone, Copy)]
enum Place {
    /// It is a file.
    File,
    /// In the file of the class, after this offset.
    After(usize),
    /// Not known: the class stands for it.
    Unknown,
}

/// A sheet as it was written.
struct Sheet<'a> {
    source: String,
    /// The file that holds it.
    file: &'a str,
    language: Language,
    place: Place,
    /// What to say when the language has no support.
    feature: &'static str,
}

/// `offset` of `text` after `units` UTF-16 units.
fn after(text: &str, offset: usize, units: usize) -> usize {
    let mut left = units;
    let mut rest = text[offset..].char_indices();
    let end = rest.find(|(_, c)| {
        let is_end = left < c.len_utf16();
        left = left.saturating_sub(c.len_utf16());
        is_end
    });
    end.map_or(text.len(), |(i, _)| offset + i)
}

struct Compilation<'a> {
    c: &'a Compiler,
    m: &'a DirectiveMeta,
    media: Vec<Media>,
    warnings: &'a mut Vec<Problem>,
}

impl Compilation<'_> {
    fn error(&self, message: String) -> Problem {
        Problem::error(self.m.class.unit(), self.m.class.info().offset, message)
    }

    fn unsupported(&self, feature: &str) -> Problem {
        Problem::unsupported(self.m.class.unit(), self.m.class.info().offset, feature)
    }

    /// The CSS of a sheet, with its URLs resolved. Refuses Sass when the compiler
    /// does not allow it.
    fn sheet(&mut self, sheet: Sheet) -> Result<String, Problem> {
        let c = self.c;
        let is_css = sheet.language == Language::Css;
        let css = if is_css {
            Cow::Borrowed(&sheet.source)
        } else if c.sass {
            let file = Path::new(sheet.file);
            let css = sass::compile(&sheet.source, file, sheet.language);
            Cow::Owned(css.map_err(|f| match f {
                Failure::Unsupported(feature) => self.unsupported(feature),
                Failure::Error(message) => self.error(message),
            })?)
        } else {
            return Err(self.unsupported(sheet.feature));
        };
        if may_need_changes(&css) {
            return Err(self.unsupported(
                "style sheet with nested rules, gradients or properties that some browser \
                 only has with a prefix",
            ));
        }
        let resolved = c
            .resources
            .resolve(&c.program.packages, &css, parent(sheet.file))
            .map_err(|refused| {
                self.unsupported(match refused {
                    Refused::Malformed => "url() or @import in a style sheet with a syntax error",
                    Refused::Import => "@import of a style sheet of the project",
                })
            })?;
        for u in &resolved.unresolved {
            let mut message = u.message.clone();
            if !is_css {
                let (line, column) = location_in(&css, u.at);
                let name = sheet.file.rsplit('/').next().unwrap_or(sheet.file);
                message +=
                    &format!(" (in the CSS compiled from {name}, line {line}, column {column})");
            }
            let unit = self.m.class.unit();
            let mut problem = match sheet.place {
                Place::File => {
                    let at = if is_css { u.at } else { 0 };
                    Problem::at(sheet.file, &sheet.source, at, message, false)
                }
                Place::After(start) if is_css => {
                    let at = after(&unit.source, start, units(&css[..u.at]));
                    Problem::error(unit, at, message)
                }
                _ => self.error(message),
            };
            problem.is_warning = true;
            self.warnings.push(problem);
        }
        self.media.extend(resolved.media);
        Ok(resolved.css.unwrap_or(css.into_owned()))
    }

    fn file(&mut self, url: &str) -> Result<String, Problem> {
        let missing = self.error(format!("Could not read style '{url}' of {}", self.m.name()));
        let packages = &self.c.program.packages;
        let Some(path) = packages.resource_path(self.m.class.unit(), url) else {
            return Err(missing);
        };
        let sheet = |source, file, language| Sheet {
            source,
            file,
            language,
            place: Place::File,
            feature: "Sass or Less style file",
        };
        let language = Language::of_path(&path);
        let text = read_resource(&path);
        if language != Language::Css {
            return self.sheet(sheet(text.ok_or(missing)?, &path, language));
        }
        if let Some(text) = text
            && !text.starts_with(GENERATED_CSS_MARKER)
        {
            return self.sheet(sheet(text, &path, language));
        }
        // A CSS file that does not exist, or that a build wrote, stands for the
        // Sass file next to it.
        let base = match path.len().checked_sub(".css".len()) {
            Some(end) if path.as_bytes()[end..].eq_ignore_ascii_case(b".css") => &path[..end],
            _ => &path,
        };
        for (extension, language) in [("scss", Language::Scss), ("sass", Language::Sass)] {
            let file = format!("{base}.{extension}");
            if let Some(text) = read_resource(&file) {
                return self.sheet(sheet(text, &file, language));
            }
        }
        Err(missing)
    }
}

/// The style sheets of a component and the encapsulation they need.
pub(super) fn compile(
    c: &Compiler,
    m: &DirectiveMeta,
    info: &TemplateInfo,
    template: &Template,
    (problems, warnings): (&mut Vec<Problem>, &mut Vec<Problem>),
) -> Styles {
    let mut styles = Styles {
        sheets: Vec::new(),
        encapsulation: Encapsulation::None,
        media: Vec::new(),
    };
    let Some(component) = &m.component else {
        return styles;
    };
    let (unit, at) = (m.class.unit(), m.class.info().offset);
    let mut compilation = Compilation {
        c,
        m,
        media: Vec::new(),
        warnings,
    };
    let mut sheets = Vec::new();
    for url in component.style_urls.iter().chain(&template.style_urls) {
        match compilation.file(url) {
            Ok(css) => sheets.push(css),
            Err(p) => problems.push(p),
        }
    }
    let content = |literal: usize| literal + locations::content_offset(&unit.source[literal..]);
    let inline = |source: &str, language, place| Sheet {
        source: source.to_string(),
        file: &unit.path,
        language,
        place,
        feature: "inline styles in a language other than CSS",
    };
    let mut sources: Vec<Sheet> = component
        .styles
        .iter()
        .map(|s| {
            let place = s.literal.map(content).map_or(Place::Unknown, Place::After);
            inline(&s.text, c.inline_language, place)
        })
        .collect();
    let literal = component.template.as_ref().map(|t| content(t.offset));
    let mut cursor = 0;
    for source in &template.styles {
        sources.push(match (literal, &info.path) {
            (Some(start), _) => {
                // The text of the element, as it is in the template.
                let found = info.text[cursor..]
                    .find(source.as_str())
                    .map(|i| cursor + i);
                let place = found.map_or(Place::Unknown, |at| {
                    cursor = at + source.len();
                    Place::After(after(&unit.source, start, units(&info.text[..at])))
                });
                inline(source, c.inline_language, place)
            }
            // Those of an external template are always CSS.
            (None, file) => Sheet {
                file: file.as_deref().unwrap_or(&unit.path),
                ..inline(source, Language::Css, Place::Unknown)
            },
        });
    }
    let mut refused = false;
    for sheet in sources {
        match compilation.sheet(sheet) {
            Ok(css) => sheets.push(css),
            Err(p) if !refused => {
                refused = true;
                problems.push(p);
            }
            Err(_) => {}
        }
    }
    styles.media = compilation.media;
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
    let mut shadow = ShadowCss::new(m.is_compat);
    styles.sheets = sheets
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
    if !styles.sheets.is_empty() || encapsulation != Encapsulation::Emulated {
        styles.encapsulation = encapsulation;
    }
    styles
}
