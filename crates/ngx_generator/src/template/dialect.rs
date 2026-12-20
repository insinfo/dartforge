//! The HTML of AngularDart templates: `<template>` and the white space rules.
//!
//! White space next to inline elements stays as one space, `<pre>` and elements
//! with `@preserveWhitespace` keep theirs, and `&ngsp;` is never removed.

use std::sync::LazyLock;

use regex::Regex;

use super::i18n::is_marker;
use super::ml::{Element, NGSP, Node, Parsed, Token, text_tokens};
use crate::names::is_trimmed;

const NBSP: char = '\u{a0}';

/// What a JavaScript pattern calls white space, without the fixed space.
static RUN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"[\t\n\x0B\x0C\r \x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]{2,}",
    )
    .expect("the pattern is valid")
});

fn is_space(c: char) -> bool {
    is_trimmed(c) && c != NBSP
}

fn is_inline(element: &str) -> bool {
    matches!(
        element,
        "a" | "abbr"
            | "acronym"
            | "b"
            | "bdo"
            | "big"
            | "br"
            | "button"
            | "cite"
            | "code"
            | "dfn"
            | "em"
            | "i"
            | "img"
            | "input"
            | "kbd"
            | "label"
            | "map"
            | "object"
            | "q"
            | "samp"
            | "script"
            | "select"
            | "small"
            | "span"
            | "strong"
            | "sub"
            | "sup"
            | "textarea"
            | "time"
            | "tt"
            | "var"
    )
}

/// Applies the dialect to the nodes of the template `src`.
pub(super) fn apply(src: &str, nodes: &mut Vec<Node>, minimize: bool) -> Parsed<()> {
    nodes.retain(|n| !matches!(n, Node::Comment));
    // Each text is compared with the node before it, as kept, and the node
    // after it, as written.
    let mut removed = vec![false; nodes.len()];
    for i in 0..nodes.len() {
        let left = i == 0 || removed[i - 1] || is_collapsible(&nodes[i - 1], true);
        let right = nodes.get(i + 1).is_none_or(|n| is_collapsible(n, false));
        let Node::Text { value, source, .. } = &mut nodes[i] else {
            continue;
        };
        let has_ngsp = value.contains(NGSP);
        if minimize && left && right && value.chars().all(is_space) {
            removed[i] = true;
            continue;
        }
        if !minimize && !has_ngsp {
            continue;
        }
        let Some(mut tokens) = text_tokens(src, source)? else {
            continue;
        };
        if minimize {
            for t in &mut tokens {
                if let Token::Text(t) = t {
                    *t = RUN.replace_all(t, " ").into_owned();
                }
            }
            if left && let Some(Token::Text(t)) = tokens.first_mut() {
                *t = t.trim_start_matches(is_space).to_string();
            }
            if right && let Some(Token::Text(t)) = tokens.last_mut() {
                *t = t.trim_end_matches(is_space).to_string();
            }
        }
        // The official compiler joins the tokens again without decoding the
        // entities of the interpolations.
        *value = tokens
            .iter()
            .map(|t| match t {
                Token::Text(t) | Token::Interpolation(t) | Token::Entity(t, _) => t.as_str(),
            })
            .collect();
        removed[i] = value.is_empty();
    }
    let mut index = 0;
    nodes.retain(|_| {
        index += 1;
        !removed[index - 1]
    });
    for n in nodes {
        let Node::Element(e) = n else { continue };
        if e.name == "template" {
            e.name = "ng-template".to_string();
        }
        let mut minimize =
            minimize && !matches!(e.name.as_str(), "pre" | "textarea" | "script" | "style");
        if let Some(i) = e.attrs.iter().position(|a| a.name == "@preserveWhitespace") {
            e.attrs.remove(i);
            minimize = false;
        }
        // The official compiler keeps these markers in the tree, and all that
        // reads them is the selector of a projected `<ng-content>`.
        if e.name != "ng-content" {
            e.attrs.retain(|a| !is_marker(&a.name));
        }
        apply(src, &mut e.children, minimize)?;
    }
    Ok(())
}

/// Whether the white space beside a node can go. `last` is the side of a
/// wrapper that touches it.
fn is_collapsible(n: &Node, last: bool) -> bool {
    let Node::Element(e) = n else { return false };
    match e.name.as_str() {
        "ng-content" => false,
        "ng-template" | "template" | "ng-container" => {
            edge(e, last).is_some_and(|n| is_collapsible(n, false))
        }
        name => !is_inline(name),
    }
}

/// The first or last child of a wrapper that is not white space.
fn edge(e: &Element, last: bool) -> Option<&Node> {
    let mut children = e.children.iter().filter(|n| !matches!(n, Node::Comment));
    let mut next = || {
        if last {
            children.next_back()
        } else {
            children.next()
        }
    };
    let first = next()?;
    if first.is_blank_text() {
        next()
    } else {
        Some(first)
    }
}
