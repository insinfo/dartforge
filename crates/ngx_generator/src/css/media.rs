//! Media queries (`internal/css_parser/css_parser_media.go`).

use super::ast::*;
use super::compat::feature;
use super::lexer::T;
use super::parser::Parser;

impl Parser<'_> {
    pub fn media_queries(&mut self, stop: impl Fn(T) -> bool) -> Vec<MediaQuery> {
        let mut queries = Vec::new();
        self.eat(T::Whitespace);
        while !self.peek(T::EndOfFile) && !stop(self.current().kind) {
            let start = self.index;
            let query = match self.media_query() {
                Some(query) => query,
                None => {
                    // Any tokens.
                    self.index = start;
                    while !self.peek(T::EndOfFile)
                        && !stop(self.current().kind)
                        && !self.peek(T::Comma)
                    {
                        self.component_value();
                    }
                    MediaQuery::Tokens(self.convert_any(start, self.index))
                }
            };
            queries.push(query);
            self.eat(T::Whitespace);
            if !self.eat(T::Comma) {
                break;
            }
            self.eat(T::Whitespace);
        }
        queries
    }

    fn media_query(&mut self) -> Option<MediaQuery> {
        if self.looks_like_condition() {
            return self.media_condition(true);
        }
        let mut name = self.media_word()?;
        let op = if equal_fold(&name, "not") {
            MediaOp::Not
        } else if equal_fold(&name, "only") {
            MediaOp::Only
        } else {
            MediaOp::None
        };
        if op != MediaOp::None {
            self.advance();
            self.eat(T::Whitespace);
            name = self.media_word()?;
        }
        let is_keyword = |word: &&str| equal_fold(&name, word);
        if ["only", "not", "and", "or", "layer"].iter().any(is_keyword) {
            self.unexpected();
            return None;
        }
        self.advance();
        self.eat(T::Whitespace);
        let mut and = None;
        if self.peek_word("and") {
            self.advance();
            self.eat(T::Whitespace);
            and = Some(Box::new(self.media_condition(false)?));
        }
        Some(MediaQuery::Type { op, name, and })
    }

    /// The word at the current place, which stays the current one.
    fn media_word(&mut self) -> Option<String> {
        let name = self.decoded().into_owned();
        if !self.peek(T::Ident) {
            self.expect(T::Ident);
            return None;
        }
        Some(name)
    }

    fn looks_like_condition(&self) -> bool {
        matches!(self.current().kind, T::OpenParen | T::Function)
            || self.peek_word("not")
                && self.next().kind == T::Whitespace
                && self.at(self.index + 2).kind == T::OpenParen
    }

    fn media_condition(&mut self, allows_or: bool) -> Option<MediaQuery> {
        if self.peek_word("not") {
            self.advance();
            self.eat(T::Whitespace);
            return Some(MediaQuery::Not(Box::new(self.media_in_parentheses()?)));
        }
        let first = self.media_in_parentheses()?;
        self.eat(T::Whitespace);
        let is_or = allows_or && self.peek_word("or");
        if !is_or && !self.peek_word("and") {
            return Some(first);
        }
        let keyword = if is_or { "or" } else { "and" };
        let mut terms = vec![first];
        while self.peek_word(keyword) {
            self.advance();
            self.eat(T::Whitespace);
            terms.push(self.media_in_parentheses()?);
            self.eat(T::Whitespace);
        }
        Some(MediaQuery::Binary { is_or, terms })
    }

    fn media_in_parentheses(&mut self) -> Option<MediaQuery> {
        self.eat(T::Whitespace);
        let start = self.index;
        let is_function = self.eat(T::Function);
        if !is_function && !self.expect(T::OpenParen) {
            return None;
        }
        self.eat(T::Whitespace);
        if !is_function && self.looks_like_condition() {
            let inner = self.media_condition(true)?;
            self.eat(T::Whitespace);
            return self.expect(T::CloseParen).then_some(inner);
        }
        while !self.peek(T::CloseParen) && !self.peek(T::EndOfFile) {
            self.component_value();
        }
        let end = self.index;
        if !self.expect(T::CloseParen) {
            return None;
        }
        let mut tokens = self.convert_any(start, end);
        if !is_function
            && let [token] = tokens.as_mut_slice()
            && let Some(children) = &mut token.children
        {
            if let Some(plain) = plain_feature(children) {
                return Some(plain);
            }
            if let Some(range) = range_feature(children) {
                return Some(if self.lowers(feature::MEDIA_RANGE) {
                    lower_range(range)
                } else {
                    range.into()
                });
            }
        }
        Some(MediaQuery::Tokens(tokens))
    }
}

struct Range {
    before: Vec<Token>,
    before_cmp: Cmp,
    name: String,
    after_cmp: Cmp,
    after: Vec<Token>,
}

impl From<Range> for MediaQuery {
    fn from(r: Range) -> Self {
        MediaQuery::Range {
            before: r.before,
            before_cmp: r.before_cmp,
            name: r.name,
            after_cmp: r.after_cmp,
            after: r.after,
        }
    }
}

fn lower_range(r: Range) -> MediaQuery {
    let bound = |cmp: Cmp, value: Vec<Token>| {
        let plain = |prefix: &str| MediaQuery::Plain {
            name: format!("{prefix}{}", r.name),
            value: Some(value),
        };
        match cmp {
            Cmp::Le => plain("max-"),
            Cmp::Ge => plain("min-"),
            Cmp::Lt => MediaQuery::Not(Box::new(plain("min-"))),
            Cmp::Gt => MediaQuery::Not(Box::new(plain("max-"))),
            Cmp::Eq | Cmp::None => plain(""),
        }
    };
    let mut terms = Vec::new();
    if r.before_cmp != Cmp::None {
        terms.push(bound(r.before_cmp.reversed(), r.before));
    }
    if r.after_cmp != Cmp::None {
        terms.push(bound(r.after_cmp, r.after));
    }
    if terms.len() == 1 {
        terms.remove(0)
    } else {
        MediaQuery::Binary {
            is_or: false,
            terms,
        }
    }
}

fn plain_feature(tokens: &mut [Token]) -> Option<MediaQuery> {
    let name = tokens.first().filter(|t| t.kind == T::Ident)?.text.clone();
    if tokens.len() == 1 {
        return Some(MediaQuery::Plain { name, value: None });
    }
    if tokens.len() < 3 || tokens[1].kind != T::Colon {
        return None;
    }
    let (value, rest) = scan_value(tokens, 2);
    (rest == tokens.len()).then_some(MediaQuery::Plain {
        name,
        value: Some(value),
    })
}

fn range_feature(tokens: &mut [Token]) -> Option<Range> {
    let single = |value: &[Token]| match value {
        [t] if t.kind == T::Ident => Some(t.text.clone()),
        _ => None,
    };
    let (first, i) = scan_value(tokens, 0);
    if first.is_empty() {
        return None;
    }
    let (first_cmp, i) = scan_comparison(tokens, i);
    if first_cmp == Cmp::None {
        return None;
    }
    let (second, i) = scan_value(tokens, i);
    if second.is_empty() {
        return None;
    }
    if i == tokens.len() {
        if let Some(name) = single(&first) {
            return Some(Range {
                before: Vec::new(),
                before_cmp: Cmp::None,
                name,
                after_cmp: first_cmp,
                after: second,
            });
        }
        return Some(Range {
            before: first,
            before_cmp: first_cmp,
            name: single(&second)?,
            after_cmp: Cmp::None,
            after: Vec::new(),
        });
    }
    let name = single(&second)?;
    let (second_cmp, i) = scan_comparison(tokens, i);
    if second_cmp == Cmp::None || first_cmp.direction() * second_cmp.direction() != 1 {
        return None;
    }
    let (third, i) = scan_value(tokens, i);
    (!third.is_empty() && i == tokens.len()).then_some(Range {
        before: first,
        before_cmp: first_cmp,
        name,
        after_cmp: second_cmp,
        after: third,
    })
}

/// The comparison at `start`, and the place after it.
fn scan_comparison(tokens: &[Token], start: usize) -> (Cmp, usize) {
    let (with_equal, alone) = match tokens.get(start).map(|t| t.kind) {
        Some(T::DelimEquals) => return (Cmp::Eq, start + 1),
        Some(T::DelimLessThan) => (Cmp::Le, Cmp::Lt),
        Some(T::DelimGreaterThan) => (Cmp::Ge, Cmp::Gt),
        _ => return (Cmp::None, start),
    };
    let has_equal = tokens.get(start + 1).is_some_and(|t| {
        t.kind == T::DelimEquals
            && tokens[start].whitespace & WHITESPACE_AFTER == 0
            && t.whitespace & WHITESPACE_BEFORE == 0
    });
    if has_equal {
        (with_equal, start + 2)
    } else {
        (alone, start + 1)
    }
}

/// The value at `start`, and the place after it. The white space around it is
/// removed from `tokens` too, whatever they are in the end.
fn scan_value(tokens: &mut [Token], start: usize) -> (Vec<Token>, usize) {
    let kind = |i: usize| tokens.get(i).map(|t| t.kind);
    let n = match kind(start) {
        Some(T::Dimension | T::Ident) => 1,
        // `16 / 9`.
        Some(T::Number) => {
            let is_ratio =
                kind(start + 1) == Some(T::DelimSlash) && kind(start + 2) == Some(T::Number);
            if is_ratio { 3 } else { 1 }
        }
        _ => return (Vec::new(), start),
    };
    tokens[start].whitespace &= !WHITESPACE_BEFORE;
    tokens[start + n - 1].whitespace &= !WHITESPACE_AFTER;
    (tokens[start..start + n].to_vec(), start + n)
}
