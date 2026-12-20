//! Writes the rules of a style sheet (`internal/css_printer`), without
//! minification and in ASCII.

use std::fmt::Write;

use super::ast::*;
use super::lexer::{T, is_name_continue, would_start_identifier_without_escapes};

#[derive(Clone, Copy, PartialEq)]
enum Escape {
    None,
    Backslash,
    Hex,
}

#[derive(Clone, Copy, PartialEq)]
enum Ident {
    Normal,
    Hash,
    Unit,
    UnitAfterExponent,
}

#[derive(Clone, Copy, PartialEq)]
enum Quote {
    Char(char),
    /// None, in the token of a URL.
    Url,
}

/// What surrounds a media query.
#[derive(Clone, Copy, PartialEq)]
enum Around {
    Nothing,
    NeedsParentheses,
}

/// Writes rules, and takes the legal comments out of them.
#[derive(Default)]
struct Printer<'a> {
    out: String,
    records: &'a [ImportRecord],
    /// Whether the characters that are not ASCII stay.
    unicode: bool,
    #[cfg(test)]
    inline_comments: bool,
    /// Each one once, in order.
    legal_comments: Vec<String>,
}

pub(crate) fn print(rules: &[Rule], records: &[ImportRecord]) -> (String, Vec<String>) {
    let mut printer = Printer {
        records,
        ..Printer::default()
    };
    for rule in rules {
        printer.rule(rule, 0);
    }
    (printer.out, printer.legal_comments)
}

/// Prints as the tests of esbuild do: with the comments in their place, and
/// without escapes.
#[cfg(test)]
pub(super) fn print_for_test(rules: &[Rule], records: &[ImportRecord]) -> String {
    let mut printer = Printer {
        records,
        unicode: true,
        inline_comments: true,
        ..Printer::default()
    };
    for rule in rules {
        printer.rule(rule, 0);
    }
    printer.out
}

/// The `url()` of `url`, with quotes.
pub(crate) fn print_url(url: &str) -> String {
    let mut printer = Printer {
        unicode: true,
        ..Printer::default()
    };
    printer.print("url(");
    printer.quoted(url);
    printer.print(")");
    printer.out
}

impl Printer<'_> {
    fn print(&mut self, text: &str) {
        self.out.push_str(text);
    }

    fn indent(&mut self, n: usize) {
        for _ in 0..n {
            self.print("  ");
        }
    }

    fn list<T>(&mut self, items: &[T], mut print: impl FnMut(&mut Self, &T)) {
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                self.print(", ");
            }
            print(self, item);
        }
    }

    fn rule(&mut self, rule: &Rule, indent: usize) {
        if let R::Comment(text) = &rule.data {
            #[cfg(test)]
            if self.inline_comments {
                self.indent(indent);
                let lines = escape_closing_tag(text, "/style");
                let separator = format!("\n{}", "  ".repeat(indent));
                self.print(&lines.replace('\n', &separator));
                self.print("\n");
                return;
            }
            if !self.legal_comments.contains(text) {
                self.legal_comments.push(text.clone());
            }
            return;
        }
        self.indent(indent);
        match &rule.data {
            R::Comment(_) => {}
            R::AtCharset(encoding) => {
                self.print("@charset ");
                self.quoted_with(encoding, Quote::Char('"'));
                self.print(";");
            }
            R::AtImport { record, conditions } => {
                self.print("@import ");
                let path = self.records[*record].path.clone();
                self.quoted(&path);
                if let Some(c) = conditions {
                    for tokens in [&c.layers, &c.supports] {
                        if !tokens.is_empty() {
                            self.print(" ");
                            self.tokens(tokens, 0, false, 0);
                        }
                    }
                    if !c.queries.is_empty() {
                        self.print(" ");
                        self.list(&c.queries, |p, q| p.media_query(q, Around::Nothing));
                    }
                }
                self.print(";");
            }
            R::AtKeyframes {
                at_token,
                name,
                blocks,
            } => {
                self.print("@");
                self.ident(at_token, Ident::Normal, true);
                self.print(" ");
                self.ident(name, Ident::Normal, false);
                self.print(" {\n");
                for block in blocks {
                    self.indent(indent + 1);
                    self.list(&block.selectors, |p, s| p.print(s));
                    self.print(" ");
                    self.block(&block.rules, indent + 1);
                    self.print("\n");
                }
                self.indent(indent);
                self.print("}");
            }
            R::KnownAt {
                at_token,
                prelude,
                rules,
            } => {
                self.print("@");
                self.ident(at_token, Ident::Normal, !prelude.is_empty());
                if rules.is_some() || !prelude.is_empty() {
                    self.print(" ");
                }
                self.tokens(prelude, 0, false, 0);
                match rules {
                    None => self.print(";"),
                    Some(rules) => {
                        if !prelude.is_empty() {
                            self.print(" ");
                        }
                        self.block(rules, indent);
                    }
                }
            }
            R::UnknownAt {
                at_token,
                prelude,
                block,
            } => {
                self.print("@");
                self.ident(at_token, Ident::Normal, !prelude.is_empty());
                let block = block.as_deref().unwrap_or_default();
                if !block.is_empty() || !prelude.is_empty() {
                    self.print(" ");
                }
                self.tokens(prelude, 0, false, 0);
                if !block.is_empty() && !prelude.is_empty() {
                    self.print(" ");
                }
                if block.is_empty() {
                    self.print(";");
                } else {
                    self.tokens(block, 0, false, 0);
                }
            }
            R::Selector { selectors, rules } => {
                self.selectors(selectors, Some(indent));
                self.print(" ");
                self.block(rules, indent);
            }
            R::Qualified { prelude, rules } => {
                if !self.tokens(prelude, 0, false, 0) {
                    self.print(" ");
                }
                self.block(rules, indent);
            }
            R::Declaration(d) => {
                self.ident(&d.key_text, Ident::Normal, false);
                self.print(":");
                let has_whitespace_after = self.tokens(&d.value, indent, true, 0);
                if d.important {
                    if !has_whitespace_after && !d.value.is_empty() {
                        self.print(" ");
                    }
                    self.print("!important");
                }
                self.print(";");
            }
            R::BadDeclaration(tokens) => {
                self.tokens(tokens, 0, false, 0);
                self.print(";");
            }
            R::AtLayer { names, rules } => {
                self.print("@layer");
                for (i, name) in names.iter().enumerate() {
                    self.print(if i == 0 { " " } else { ", " });
                    self.print(&name.join("."));
                }
                match rules {
                    None => self.print(";"),
                    Some(rules) => {
                        self.print(" ");
                        self.block(rules, indent);
                    }
                }
            }
            R::AtMedia { queries, rules } => {
                self.print("@media ");
                self.list(queries, |p, q| p.media_query(q, Around::Nothing));
                if !queries.is_empty() {
                    self.print(" ");
                }
                self.block(rules, indent);
            }
            R::AtScope { start, end, rules } => {
                self.print("@scope");
                for (word, limit) in [(" (", start), (" to (", end)] {
                    if let Some(limit) = limit.as_ref().filter(|l| !l.is_empty()) {
                        self.print(word);
                        self.selectors(limit, None);
                        self.print(")");
                    }
                }
                self.print(" ");
                self.block(rules, indent);
            }
        }
        self.print("\n");
    }

    fn block(&mut self, rules: &[Rule], indent: usize) {
        self.print("{\n");
        for rule in rules {
            self.rule(rule, indent + 1);
        }
        self.indent(indent);
        self.print("}");
    }

    fn media_query(&mut self, query: &MediaQuery, around: Around) {
        let has_parentheses = around == Around::NeedsParentheses;
        match query {
            MediaQuery::Tokens(tokens) => {
                self.tokens(tokens, 0, false, 0);
            }
            MediaQuery::Type { op, name, and } => {
                match op {
                    MediaOp::None => {}
                    MediaOp::Not => self.print("not "),
                    MediaOp::Only => self.print("only "),
                }
                self.ident(name, Ident::Normal, true);
                if let Some(and) = and {
                    self.print(" and ");
                    let is_or = matches!(**and, MediaQuery::Binary { is_or: true, .. });
                    self.media_query(
                        and,
                        if is_or {
                            Around::NeedsParentheses
                        } else {
                            Around::Nothing
                        },
                    );
                }
            }
            MediaQuery::Not(inner) => {
                if has_parentheses {
                    self.print("(");
                }
                self.print("not ");
                self.media_query(inner, Around::NeedsParentheses);
                if has_parentheses {
                    self.print(")");
                }
            }
            MediaQuery::Binary { is_or, terms } => {
                if has_parentheses {
                    self.print("(");
                }
                for (i, term) in terms.iter().enumerate() {
                    if i > 0 {
                        self.print(if *is_or { " or " } else { " and " });
                    }
                    self.media_query(term, Around::NeedsParentheses);
                }
                if has_parentheses {
                    self.print(")");
                }
            }
            MediaQuery::Plain { name, value } => {
                self.print("(");
                self.ident(name, Ident::Normal, true);
                if let Some(value) = value {
                    self.print(": ");
                    self.tokens(value, 0, false, 0);
                }
                self.print(")");
            }
            MediaQuery::Range {
                before,
                before_cmp,
                name,
                after_cmp,
                after,
            } => {
                self.print("(");
                if *before_cmp != Cmp::None {
                    self.tokens(before, 0, false, 0);
                    let _ = write!(self.out, " {} ", before_cmp.text());
                }
                self.ident(name, Ident::Normal, true);
                if *after_cmp != Cmp::None {
                    let _ = write!(self.out, " {} ", after_cmp.text());
                    self.tokens(after, 0, false, 0);
                }
                self.print(")");
            }
        }
    }

    /// Writes selectors in lines with an indentation, or in one.
    fn selectors(&mut self, selectors: &[ComplexSelector], indent: Option<usize>) {
        for (i, complex) in selectors.iter().enumerate() {
            if i > 0 {
                match indent {
                    Some(indent) => {
                        self.print(",\n");
                        self.indent(indent);
                    }
                    None => self.print(", "),
                }
            }
            for (j, compound) in complex.0.iter().enumerate() {
                self.compound_selector(compound, j == 0);
            }
        }
    }

    fn compound_selector(&mut self, sel: &CompoundSelector, is_first: bool) {
        if !is_first {
            self.print(" ");
        }
        if let Some(c) = sel.combinator {
            self.out.push(c);
            self.print(" ");
        }
        if let Some(name) = &sel.type_selector {
            self.namespaced_name(name, sel.subclasses.is_empty());
        }
        for _ in &sel.nesting_locs {
            self.print("&");
        }
        for (i, ss) in sel.subclasses.iter().enumerate() {
            // There is no white space between them.
            let whitespace = i + 1 == sel.subclasses.len();
            match &ss.data {
                SS::Hash(name) => {
                    self.print("#");
                    self.ident(name, Ident::Normal, whitespace);
                }
                SS::Class(name) => {
                    self.print(".");
                    self.ident(name, Ident::Normal, whitespace);
                }
                SS::Attribute {
                    name,
                    op,
                    value,
                    modifier,
                } => {
                    self.print("[");
                    self.namespaced_name(name, false);
                    if !op.is_empty() {
                        self.print(op);
                        if would_start_identifier_without_escapes(value)
                            && value.chars().all(|c| is_name_continue(c as i32))
                        {
                            self.ident(value, Ident::Normal, false);
                        } else {
                            self.quoted(value);
                        }
                    }
                    if let Some(c) = modifier {
                        self.print(" ");
                        self.out.push(*c);
                    }
                    self.print("]");
                }
                SS::Pseudo {
                    name,
                    args,
                    is_element,
                } => {
                    self.print(if *is_element { "::" } else { ":" });
                    self.ident(name, Ident::Normal, whitespace && args.is_none());
                    if let Some(args) = args {
                        self.print("(");
                        self.tokens(args, 0, false, 0);
                        self.print(")");
                    }
                }
                SS::PseudoList {
                    kind,
                    selectors,
                    index,
                } => {
                    let _ = write!(self.out, ":{}(", kind.name());
                    if !index.a.is_empty() || !index.b.is_empty() {
                        self.nth_index(index);
                        if !selectors.is_empty() {
                            self.print(" of ");
                        }
                    }
                    self.selectors(selectors, None);
                    self.print(")");
                }
            }
        }
    }

    fn nth_index(&mut self, index: &NthIndex) {
        if index.a.is_empty() {
            return self.print(&index.b);
        }
        match index.a.as_str() {
            "-1" => self.print("-"),
            "1" => {}
            a => self.print(a),
        }
        self.print("n");
        if !index.b.is_empty() {
            if !index.b.starts_with('-') {
                self.print("+");
            }
            self.print(&index.b);
        }
    }

    fn namespaced_name(&mut self, name: &NamespacedName, whitespace: bool) {
        if let Some(prefix) = &name.prefix {
            if prefix.kind == T::Ident {
                self.ident(&prefix.text, Ident::Normal, false);
            } else {
                self.print("*");
            }
            self.print("|");
        }
        match name.name.kind {
            T::Ident => self.ident(&name.name.text, Ident::Normal, whitespace),
            T::DelimAmpersand => self.print("&"),
            _ => self.print("*"),
        }
    }

    fn quoted(&mut self, text: &str) {
        self.quoted_with(text, best_quote(text, false));
    }

    fn escaped(&mut self, c: char, escape: Escape, rest: &str, needs_whitespace_after: bool) {
        let is_hex = c.is_ascii_hexdigit();
        match escape {
            Escape::None => self.out.push(c),
            Escape::Backslash if !is_hex => {
                self.out.push('\\');
                self.out.push(c);
            }
            _ => {
                let start = self.out.len();
                let _ = write!(self.out, "\\{:x}", c as u32);
                if self.out.len() - start < 7 {
                    // The next character must not be read as part of it.
                    let is_ambiguous = match rest.bytes().next() {
                        Some(b) => matches!(b, b' ' | b'\t') || b.is_ascii_hexdigit(),
                        None => needs_whitespace_after,
                    };
                    if is_ambiguous {
                        self.print(" ");
                    }
                }
            }
        }
    }

    fn quoted_with(&mut self, text: &str, quote: Quote) {
        if let Quote::Char(q) = quote {
            self.out.push(q);
        }
        for (i, c) in text.char_indices() {
            let escape = match c {
                '\0' | '\r' | '\n' | '\x0c' => Escape::Hex,
                '\\' => Escape::Backslash,
                '(' | ')' | ' ' | '\t' | '"' | '\'' if quote == Quote::Url => Escape::Backslash,
                // `</style` would end the element.
                '/' if text[..i].ends_with('<')
                    && text
                        .get(i + 1..i + 6)
                        .is_some_and(|s| equal_fold(s, "style")) =>
                {
                    Escape::Backslash
                }
                c if quote == Quote::Char(c) => Escape::Backslash,
                '\u{feff}' => Escape::Hex,
                c if !c.is_ascii() && !self.unicode => Escape::Hex,
                _ => Escape::None,
            };
            self.escaped(c, escape, &text[i + c.len_utf8()..], false);
        }
        if let Quote::Char(q) = quote {
            self.out.push(q);
        }
    }

    /// Writes an identifier. `whitespace` tells whether what follows may be read
    /// as part of it.
    fn ident(&mut self, text: &str, mode: Ident, whitespace: bool) {
        let mut initial = Escape::None;
        if mode != Ident::Hash {
            let b = text.as_bytes();
            let is_digit = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
            if !would_start_identifier_without_escapes(text) {
                initial = Escape::Backslash;
            } else if mode != Ident::Normal
                && (is_digit(0)
                    || mode == Ident::Unit
                        && matches!(b.first(), Some(b'e' | b'E'))
                        && (is_digit(1) || b.get(1) == Some(&b'-') && is_digit(2)))
            {
                // A unit as `e2x` would be read as an exponent.
                initial = Escape::Hex;
            }
        }
        for (i, c) in text.char_indices() {
            let rest = &text[i + c.len_utf8()..];
            let escape = if !c.is_ascii() && !self.unicode || matches!(c, '\r' | '\n' | '\x0c') {
                Escape::Hex
            } else if i == 0 && initial != Escape::None {
                initial
            } else if !is_name_continue(c as i32) {
                Escape::Backslash
            } else {
                Escape::None
            };
            let needs_whitespace_after = whitespace && escape != Escape::None && rest.is_empty();
            self.escaped(c, escape, rest, needs_whitespace_after);
        }
    }

    /// Writes tokens, and returns whether they end with white space.
    fn tokens(
        &mut self,
        tokens: &[Token],
        mut indent: usize,
        is_declaration: bool,
        mut comma_period: usize,
    ) -> bool {
        let mut has_whitespace_after = tokens
            .first()
            .is_some_and(|t| t.whitespace & WHITESPACE_BEFORE != 0);
        // A long list gets a line for each item.
        if is_declaration {
            let commas = tokens.iter().filter(|t| t.kind == T::Comma).count();
            if commas >= 2 || tokens.iter().any(|t| function_comma_period(t) > 0) {
                comma_period = 1;
            }
        }
        let mut commas = 0;
        for (i, t) in tokens.iter().enumerate() {
            commas += usize::from(t.kind == T::Comma);
            if t.kind == T::Whitespace {
                has_whitespace_after = true;
                continue;
            }
            if has_whitespace_after {
                let is_line = comma_period > 0
                    && (i == 0 || tokens[i - 1].kind == T::Comma && commas % comma_period == 0);
                if is_line {
                    self.print("\n");
                    self.indent(indent + 1);
                } else {
                    self.print(" ");
                }
            }
            has_whitespace_after = t.whitespace & WHITESPACE_AFTER != 0
                || tokens
                    .get(i + 1)
                    .is_some_and(|t| t.whitespace & WHITESPACE_BEFORE != 0);
            let whitespace = has_whitespace_after;
            match t.kind {
                T::Ident | T::Symbol => self.ident(&t.text, Ident::Normal, whitespace),
                T::Function => {
                    self.ident(&t.text, Ident::Normal, whitespace);
                    self.print("(");
                }
                T::Dimension => {
                    let value = t.dimension_value();
                    self.print(value);
                    let mode = if value.contains(['e', 'E']) {
                        Ident::UnitAfterExponent
                    } else {
                        Ident::Unit
                    };
                    self.ident(t.dimension_unit(), mode, whitespace);
                }
                T::AtKeyword => {
                    self.print("@");
                    self.ident(&t.text, Ident::Normal, whitespace);
                }
                T::Hash => {
                    self.print("#");
                    self.ident(&t.text, Ident::Hash, whitespace);
                }
                T::String => self.quoted(&t.text),
                T::Url => {
                    let record = &self.records[t.record];
                    let quote = best_quote(&record.path, !record.is_quoted);
                    let path = record.path.clone();
                    self.print("url(");
                    self.quoted_with(&path, quote);
                    self.print(")");
                }
                T::UnterminatedString => {
                    // The line end is what keeps it unterminated.
                    self.print(&t.text);
                    self.print("\n");
                    self.indent(indent);
                    has_whitespace_after = false;
                }
                _ => self.print(&t.text),
            }
            let Some(children) = &t.children else {
                continue;
            };
            let period = if comma_period > 0 && is_declaration {
                function_comma_period(t)
            } else {
                0
            };
            if period > 0 {
                indent += 1;
                self.print("\n");
                self.indent(indent + 1);
            }
            self.tokens(children, indent, false, period);
            if period > 0 {
                indent -= 1;
            }
            match t.kind {
                T::Function | T::OpenParen => self.print(")"),
                T::OpenBrace => self.print("}"),
                T::OpenBracket => self.print("]"),
                _ => {}
            }
        }
        if has_whitespace_after {
            self.print(" ");
        }
        has_whitespace_after
    }
}

/// After how many commas a function has another line; 0 for a function in one.
fn function_comma_period(t: &Token) -> usize {
    let Some(children) = t.children.as_ref().filter(|_| t.kind == T::Function) else {
        return 0;
    };
    let commas = children.iter().filter(|t| t.kind == T::Comma).count();
    match t.text.to_lowercase().as_str() {
        "linear-gradient"
        | "radial-gradient"
        | "conic-gradient"
        | "repeating-linear-gradient"
        | "repeating-radial-gradient"
        | "repeating-conic-gradient"
            if commas >= 2 =>
        {
            1
        }
        "matrix" if commas == 5 => 2,
        "matrix3d" if commas == 15 => 4,
        _ => 0,
    }
}

fn best_quote(text: &str, for_url: bool) -> Quote {
    let (mut url, mut single, mut double) = (0, 2, 2);
    for b in text.bytes() {
        match b {
            b'\'' => {
                url += 1;
                single += 1;
            }
            b'"' => {
                url += 1;
                double += 1;
            }
            b'(' | b')' | b' ' | b'\t' => url += 1,
            b'\\' | b'\n' | b'\r' | b'\x0c' => {
                url += 1;
                single += 1;
                double += 1;
            }
            _ => {}
        }
    }
    if for_url && url < single && url < double {
        return Quote::Url;
    }
    Quote::Char(if single < double { '\'' } else { '"' })
}

/// `text` without a `</` that would end the element `tag`.
pub(crate) fn escape_closing_tag(text: &str, tag: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, part) in text.split("</").enumerate() {
        if i > 0 {
            out.push('<');
            let closes = part
                .get(..tag.len() - 1)
                .is_some_and(|s| equal_fold(s, &tag[1..]));
            out.push_str(if closes { "\\/" } else { "/" });
        }
        out.push_str(part);
    }
    out
}
