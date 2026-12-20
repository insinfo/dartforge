//! Writes the rules of a style sheet (`internal/css_printer`), minified or not,
//! with the source mappings of what it writes when asked to.

use super::ast::*;
use super::lexer::{T, is_name_continue, would_start_identifier_without_escapes};
use super::source_map::ChunkBuilder;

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

/// Where the legal comments go (`config.LegalComments`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum LegalComments {
    /// For the global style sheets with `removeSpecialComments`, which this
    /// command does not write; the tests of the official port check it.
    #[cfg_attr(not(test), allow(dead_code))]
    None,
    Inline,
    #[default]
    EndOfFile,
}

/// What a media query is next to.
const NEEDS_PARENS: u8 = 1;
const AFTER_IDENTIFIER: u8 = 2;

/// Where the rule made of the conditions of an `@import` is: its prelude is in
/// another file, so it has no mappings (`importConditionsLoc`).
pub(crate) const IMPORT_CONDITIONS_LOC: usize = usize::MAX;

/// Writes rules. One printer can write several lists, with one output.
pub(crate) struct Printer<'a> {
    pub out: String,
    records: &'a [ImportRecord],
    minify: bool,
    /// Whether the characters that are not ASCII stay.
    unicode: bool,
    legal_comments: LegalComments,
    /// The legal comments taken out for the end of the file, each one once.
    pub extracted: Vec<String>,
    pub builder: Option<ChunkBuilder<'a>>,
    /// How much of `out` the builder has seen.
    seen: usize,
    in_conditions: bool,
}

impl<'a> Printer<'a> {
    pub fn new(records: &'a [ImportRecord], minify: bool, legal_comments: LegalComments) -> Self {
        Printer {
            out: String::new(),
            records,
            minify,
            unicode: false,
            legal_comments,
            extracted: Vec::new(),
            builder: None,
            seen: 0,
            in_conditions: false,
        }
    }

    pub fn rules(&mut self, rules: &[Rule]) {
        for rule in rules {
            self.rule(rule, 0, false);
        }
    }

    /// The mappings of what was written.
    pub fn mappings(&mut self) -> Option<String> {
        self.flush();
        Some(self.builder.as_mut()?.generate())
    }
}

/// Prints as the tests of esbuild do: with the comments in their place, and
/// without escapes.
#[cfg(test)]
pub(super) fn print_for_test(rules: &[Rule], records: &[ImportRecord], minify: bool) -> String {
    let mut printer = Printer::new(records, minify, LegalComments::Inline);
    printer.unicode = true;
    printer.rules(rules);
    printer.out
}

/// The `url()` of `url`, with quotes.
pub(crate) fn print_url(url: &str) -> String {
    let mut printer = Printer::new(&[], false, LegalComments::Inline);
    printer.unicode = true;
    printer.print("url(");
    printer.quoted(url);
    printer.print(")");
    printer.out
}

impl Printer<'_> {
    fn print(&mut self, text: &str) {
        self.out.push_str(text);
    }

    fn push(&mut self, c: char) {
        self.out.push(c);
    }

    /// Gives the builder what was written since the last time.
    fn flush(&mut self) {
        if let Some(builder) = &mut self.builder {
            builder.output(&self.out[self.seen..]);
            self.seen = self.out.len();
        }
    }

    fn add_mapping(&mut self, loc: usize) {
        if self.in_conditions || self.builder.is_none() {
            return;
        }
        self.flush();
        if let Some(builder) = &mut self.builder {
            builder.add_source_mapping(loc, "");
        }
    }

    fn indent(&mut self, n: usize) {
        for _ in 0..n {
            self.print("  ");
        }
    }

    /// `,` between items, with a space unless minified.
    fn comma(&mut self) {
        self.print(if self.minify { "," } else { ", " });
    }

    fn rule(&mut self, rule: &Rule, indent: usize, omit_trailing_semicolon: bool) {
        if let R::Comment(text) = &rule.data {
            match self.legal_comments {
                LegalComments::None => return,
                LegalComments::EndOfFile => {
                    if !self.extracted.contains(text) {
                        self.extracted.push(text.clone());
                    }
                    return;
                }
                LegalComments::Inline => {}
            }
        }
        if self.builder.is_some() {
            let begins_with_mapping = (indent == 0 || self.minify)
                && matches!(
                    rule.data,
                    R::Selector { .. } | R::Qualified { .. } | R::BadDeclaration(_)
                );
            if !begins_with_mapping {
                let loc = if rule.loc == IMPORT_CONDITIONS_LOC {
                    0
                } else {
                    rule.loc
                };
                self.add_mapping(loc);
            }
            if rule.loc == IMPORT_CONDITIONS_LOC {
                self.in_conditions = true;
            }
        }
        if !self.minify {
            self.indent(indent);
        }
        match &rule.data {
            R::AtCharset(encoding) => {
                // The space must stay, and the quotes must be double.
                self.print("@charset ");
                self.quoted_with(encoding, Quote::Char('"'));
                self.print(";");
            }
            R::AtImport { record, conditions } => {
                self.print(if self.minify { "@import" } else { "@import " });
                let path = self.records[*record].path.clone();
                self.quoted(&path);
                if let Some(c) = conditions {
                    let mut space = !self.minify;
                    for tokens in [&c.layers, &c.supports] {
                        if !tokens.is_empty() {
                            if space {
                                self.print(" ");
                            }
                            self.tokens(tokens, 0, false, 0);
                            space = true;
                        }
                    }
                    if !c.queries.is_empty() {
                        if space {
                            self.print(" ");
                        }
                        for (i, q) in c.queries.iter().enumerate() {
                            if i > 0 {
                                self.comma();
                            }
                            self.media_query(q, 0);
                        }
                    }
                }
                self.print(";");
            }
            R::AtKeyframes {
                at_token,
                name,
                blocks,
                close,
            } => {
                self.print("@");
                self.ident(at_token, Ident::Normal, true);
                self.print(" ");
                self.add_mapping(name.loc);
                self.ident(&name.name, Ident::Normal, false);
                if !self.minify {
                    self.print(" ");
                }
                self.print(if self.minify { "{" } else { "{\n" });
                for block in blocks {
                    self.add_mapping(block.loc);
                    if !self.minify {
                        self.indent(indent + 1);
                    }
                    for (i, s) in block.selectors.iter().enumerate() {
                        if i > 0 {
                            self.comma();
                        }
                        self.print(s);
                    }
                    if !self.minify {
                        self.print(" ");
                    }
                    self.block(&block.rules, indent + 1, block.close);
                    if !self.minify {
                        self.print("\n");
                    }
                }
                if *close != 0 {
                    self.add_mapping(*close);
                }
                if !self.minify {
                    self.indent(indent);
                }
                self.print("}");
            }
            R::KnownAt {
                at_token,
                prelude,
                rules,
                close,
            } => {
                self.print("@");
                self.ident(at_token, Ident::Normal, !prelude.is_empty());
                if !self.minify && rules.is_some() || !prelude.is_empty() {
                    self.print(" ");
                }
                self.tokens(prelude, 0, false, 0);
                match rules {
                    None => {
                        self.print(";");
                        self.in_conditions = false;
                    }
                    Some(rules) => {
                        if !self.minify && !prelude.is_empty() {
                            self.print(" ");
                        }
                        self.block(rules, indent, *close);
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
                if !self.minify && !block.is_empty() || !prelude.is_empty() {
                    self.print(" ");
                }
                self.tokens(prelude, 0, false, 0);
                if !self.minify && !block.is_empty() && !prelude.is_empty() {
                    self.print(" ");
                }
                if block.is_empty() {
                    self.print(";");
                } else {
                    self.tokens(block, 0, false, 0);
                }
            }
            R::Selector {
                selectors,
                rules,
                close,
            } => {
                self.selectors(selectors, indent, true);
                if !self.minify {
                    self.print(" ");
                }
                self.block(rules, indent, *close);
            }
            R::Qualified {
                prelude,
                rules,
                close,
            } => {
                let has_whitespace_after = self.tokens(prelude, 0, false, 0);
                if !has_whitespace_after && !self.minify {
                    self.print(" ");
                }
                self.block(rules, indent, *close);
            }
            R::Declaration(d) => {
                self.ident(&d.key_text, Ident::Normal, false);
                self.print(":");
                let has_whitespace_after = self.tokens(&d.value, indent, true, 0);
                if d.important {
                    if !has_whitespace_after && !self.minify && !d.value.is_empty() {
                        self.print(" ");
                    }
                    self.print("!important");
                }
                if !omit_trailing_semicolon {
                    self.print(";");
                }
            }
            R::BadDeclaration(tokens) => {
                self.tokens(tokens, 0, false, 0);
                if !omit_trailing_semicolon {
                    self.print(";");
                }
            }
            R::Comment(text) => self.indented_comment(indent, text),
            R::AtLayer {
                names,
                rules,
                close,
            } => {
                self.print("@layer");
                for (i, name) in names.iter().enumerate() {
                    if i == 0 {
                        self.print(" ");
                    } else {
                        self.comma();
                    }
                    self.print(&name.join("."));
                }
                match rules {
                    None => self.print(";"),
                    Some(rules) => {
                        if !self.minify {
                            self.print(" ");
                        }
                        self.block(rules, indent, *close);
                    }
                }
            }
            R::AtMedia {
                queries,
                rules,
                close,
            } => {
                self.print("@media");
                let mut flags = 0;
                if self.minify {
                    flags = AFTER_IDENTIFIER;
                } else {
                    self.print(" ");
                }
                for (i, q) in queries.iter().enumerate() {
                    if i > 0 {
                        self.comma();
                    }
                    self.media_query(q, flags);
                    flags = 0;
                }
                if !self.minify && !queries.is_empty() {
                    self.print(" ");
                }
                self.block(rules, indent, *close);
            }
            R::AtScope {
                start,
                end,
                rules,
                close,
            } => {
                self.print("@scope");
                if let Some(start) = start.as_ref().filter(|l| !l.is_empty()) {
                    self.print(if self.minify { "(" } else { " (" });
                    self.selectors(start, indent, false);
                    self.print(")");
                }
                if let Some(end) = end.as_ref().filter(|l| !l.is_empty()) {
                    self.print(if self.minify { "to (" } else { " to (" });
                    self.selectors(end, indent, false);
                    self.print(")");
                }
                if !self.minify {
                    self.print(" ");
                }
                self.block(rules, indent, *close);
            }
        }
        if !self.minify {
            self.print("\n");
        }
    }

    fn indented_comment(&mut self, indent: usize, text: &str) {
        // A comment must not have `</style`.
        let text = escape_closing_tag(text, "/style");
        let mut lines = text.split('\n').peekable();
        while let Some(line) = lines.next() {
            self.print(line);
            if lines.peek().is_some() {
                self.print("\n");
                if !self.minify {
                    self.indent(indent);
                }
            }
        }
    }

    fn block(&mut self, rules: &[Rule], indent: usize, close: usize) {
        self.in_conditions = false;
        self.print(if self.minify { "{" } else { "{\n" });
        for (i, rule) in rules.iter().enumerate() {
            let omit_trailing_semicolon = self.minify && i + 1 == rules.len();
            self.rule(rule, indent + 1, omit_trailing_semicolon);
        }
        if close != 0 {
            self.add_mapping(close);
        }
        if !self.minify {
            self.indent(indent);
        }
        self.print("}");
    }

    fn media_query(&mut self, query: &MediaQuery, flags: u8) {
        match &query.data {
            MQ::Tokens(tokens) => {
                if flags & AFTER_IDENTIFIER != 0 {
                    self.print(" ");
                }
                self.tokens(tokens, 0, false, 0);
            }
            MQ::Type { op, name, and } => {
                if flags & AFTER_IDENTIFIER != 0 {
                    self.print(" ");
                }
                self.add_mapping(query.loc);
                match op {
                    MediaOp::None => {}
                    MediaOp::Not => self.print("not "),
                    MediaOp::Only => self.print("only "),
                }
                self.ident(name, Ident::Normal, true);
                if let Some(and) = and {
                    self.print(" and ");
                    let is_or = matches!(and.data, MQ::Binary { is_or: true, .. });
                    self.media_query(and, if is_or { NEEDS_PARENS } else { 0 });
                }
            }
            MQ::Not(inner) => {
                if flags & NEEDS_PARENS != 0 {
                    self.print("(");
                } else if flags & AFTER_IDENTIFIER != 0 {
                    self.print(" ");
                }
                self.add_mapping(query.loc);
                self.print("not ");
                self.media_query(inner, NEEDS_PARENS);
                if flags & NEEDS_PARENS != 0 {
                    self.print(")");
                }
            }
            MQ::Binary { is_or, terms } => {
                if flags & NEEDS_PARENS != 0 {
                    self.print("(");
                }
                for (i, term) in terms.iter().enumerate() {
                    if i > 0 {
                        if !self.minify {
                            self.print(" ");
                        }
                        self.print(if *is_or { "or " } else { "and " });
                    }
                    self.media_query(term, NEEDS_PARENS);
                }
                if flags & NEEDS_PARENS != 0 {
                    self.print(")");
                }
            }
            MQ::Plain { name, value } => {
                self.print("(");
                self.add_mapping(query.loc);
                self.ident(name, Ident::Normal, true);
                if let Some(value) = value {
                    self.print(if self.minify { ":" } else { ": " });
                    self.tokens(value, 0, false, 0);
                }
                self.print(")");
            }
            MQ::Range {
                before,
                before_cmp,
                name,
                after_cmp,
                after,
                name_loc,
            } => {
                let space = if self.minify { "" } else { " " };
                self.print("(");
                if *before_cmp != Cmp::None {
                    self.tokens(before, 0, false, 0);
                    self.print(space);
                    self.print(before_cmp.text());
                    self.print(space);
                }
                self.add_mapping(*name_loc);
                self.ident(name, Ident::Normal, true);
                if *after_cmp != Cmp::None {
                    self.print(space);
                    self.print(after_cmp.text());
                    self.print(space);
                    self.tokens(after, 0, false, 0);
                }
                self.print(")");
            }
        }
    }

    /// Writes selectors in lines with an indentation (`multi_line`), or in one.
    fn selectors(&mut self, selectors: &[ComplexSelector], indent: usize, multi_line: bool) {
        for (i, complex) in selectors.iter().enumerate() {
            if i > 0 {
                if self.minify {
                    self.print(",");
                } else if multi_line {
                    self.print(",\n");
                    self.indent(indent);
                } else {
                    self.print(", ");
                }
            }
            for (j, compound) in complex.0.iter().enumerate() {
                self.compound_selector(compound, j == 0, indent);
            }
        }
    }

    fn compound_selector(&mut self, sel: &CompoundSelector, is_first: bool, indent: usize) {
        // A space is the combinator when there is none.
        if !is_first && sel.combinator.is_none() {
            self.print(" ");
        }
        if let Some(c) = sel.combinator {
            if !is_first && !self.minify {
                self.print(" ");
            }
            self.add_mapping(sel.combinator_loc);
            self.push(c);
            if !self.minify {
                self.print(" ");
            }
        }
        if let Some(name) = &sel.type_selector {
            self.namespaced_name(name, sel.subclasses.is_empty());
        }
        for loc in &sel.nesting_locs {
            self.add_mapping(*loc);
            self.print("&");
        }
        for (i, ss) in sel.subclasses.iter().enumerate() {
            // There is no white space between them.
            let whitespace = i + 1 == sel.subclasses.len();
            self.add_mapping(ss.start);
            match &ss.data {
                SS::Hash(name) => {
                    self.print("#");
                    self.add_mapping(name.loc);
                    self.ident(&name.name, Ident::Normal, whitespace);
                }
                SS::Class(name) => {
                    self.print(".");
                    self.add_mapping(name.loc);
                    self.ident(&name.name, Ident::Normal, whitespace);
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
                        self.push(*c);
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
                    self.print(":");
                    self.print(kind.name());
                    self.print("(");
                    if !index.a.is_empty() || !index.b.is_empty() {
                        self.nth_index(index);
                        if !selectors.is_empty() {
                            let first_has_type = selectors[0].0[0].type_selector.is_some();
                            self.print(if self.minify && !first_has_type {
                                " of"
                            } else {
                                " of "
                            });
                        }
                    }
                    self.selectors(selectors, indent, false);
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
            self.add_mapping(prefix.start);
            if prefix.kind == T::Ident {
                self.ident(&prefix.text, Ident::Normal, false);
            } else {
                self.print("*");
            }
            self.print("|");
        }
        self.add_mapping(name.name.start);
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
            Escape::None => self.push(c),
            Escape::Backslash if !is_hex => {
                self.push('\\');
                self.push(c);
            }
            _ => {
                let hex = format!("\\{:x}", c as u32);
                self.print(&hex);
                if hex.len() < 7 {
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
            self.push(q);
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
            self.push(q);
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
        if !self.minify && is_declaration {
            let mut commas = 0;
            for t in tokens {
                if t.kind == T::Comma {
                    commas += 1;
                    if commas >= 2 {
                        comma_period = 1;
                        break;
                    }
                }
                if t.kind == T::Function && function_comma_period(t) > 0 {
                    comma_period = 1;
                    break;
                }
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
            self.add_mapping(t.loc);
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
                    if !self.minify {
                        self.indent(indent);
                    }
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
                if !self.minify {
                    self.print("\n");
                    self.indent(indent + 1);
                }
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
