//! Component templates: HTML parser, DOM schema, syntax tree and transform.

pub mod ast;
mod defer;
mod dialect;
mod entity_table;
pub mod i18n;
mod message_id;
pub mod ml;
pub mod schema;
mod schema_table;
mod transform;

use ml::TemplateError;
pub(crate) use transform::{host_property, parse_event};

/// A parsed template.
#[derive(Debug, Default)]
pub struct Template {
    pub nodes: Vec<ast::Node>,
    /// The selectors of the content slots, in slot order.
    pub content_selectors: Vec<String>,
    /// The texts of `<style>` elements.
    pub styles: Vec<String>,
    /// The sheets of `<link rel="stylesheet">` elements.
    pub style_urls: Vec<String>,
    /// Why the component cannot be generated. The rest of the template is valid.
    pub unsupported: Vec<TemplateError>,
}

/// Parses a template. `is_compat` selects the AngularDart dialect, and
/// `normalize_icus` normalizes the line endings of the expressions of ICU
/// messages, which are part of the ids of the messages.
///
/// # Errors
///
/// Returns the first error the official compiler reports, or a feature that
/// stops the parser.
pub fn parse(
    text: &str,
    preserve_whitespace: bool,
    is_compat: bool,
    normalize_icus: bool,
) -> Result<Template, TemplateError> {
    // The official lexer takes this character for the end of the template.
    if let Some(i) = text.find('\0') {
        return Err(TemplateError::unsupported(i, "NUL character in a template"));
    }
    let mut nodes = ml::parse(text, !is_compat, normalize_icus)?;
    let mut visitor = i18n::Visitor {
        src: text,
        keep_attributes: !preserve_whitespace,
        legacy_ids: true,
        found: false,
    };
    visitor.nodes(&mut nodes, None)?;
    if is_compat {
        dialect::apply(text, &mut nodes, !preserve_whitespace)?;
    } else if !preserve_whitespace {
        ml::remove_whitespace(&mut nodes);
        if visitor.found {
            visitor.keep_attributes = false;
            visitor.legacy_ids = false;
            visitor.nodes(&mut nodes, None)?;
        }
    }
    transform::transform(text, &nodes, is_compat)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn a_nul_character_is_refused() {
        let e = parse("<p>a\0b</p>", false, false, true).unwrap_err();
        assert!(e.unsupported);
        assert_eq!(e.offset, 4);
    }
}
