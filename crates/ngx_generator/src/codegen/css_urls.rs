//! The `url()`s and the `@import`s of a CSS style sheet.
//!
//! The official compiler finds them with a port of the CSS parser of esbuild
//! 0.28.2 (`internal/css_lexer`, `internal/css_parser`, MIT). This is the part
//! of it that tells which of them name a resource: those in the value of a
//! declaration or in the block of an unknown rule, but not those in the prelude
//! of a rule, such as `@import` or `@namespace`.
//!
//! esbuild goes on after a syntax error. Where it goes on is not repeated here:
//! a sheet with an error that could change the answer is [`Malformed`].

use std::borrow::Cow;

/// A `url()` that names a resource.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Url<'a> {
    /// The range of the token in the sheet.
    pub start: usize,
    pub end: usize,
    /// What is between the parentheses, without quotes and escapes.
    pub text: Cow<'a, str>,
}

/// A sheet with a syntax error.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Malformed;

/// The URLs of a sheet, in order.
#[derive(Debug, Default)]
pub(super) struct Urls<'a> {
    pub resources: Vec<Url<'a>>,
    /// Those of the `@import`s.
    pub imports: Vec<Url<'a>>,
}

fn contains(css: &str, text: &str) -> bool {
    let text = text.as_bytes();
    let mut windows = css.as_bytes().windows(text.len());
    windows.any(|w| w.eq_ignore_ascii_case(text))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    AtKeyword,
    /// `<!--` or `-->`.
    Cd,
    OpenBrace,
    CloseBrace,
    OpenBracket,
    CloseBracket,
    OpenParen,
    CloseParen,
    Function,
    Colon,
    Semicolon,
    Comma,
    Ident,
    String,
    Url,
    Whitespace,
    Other,
    End,
}

#[derive(Clone, Copy, Debug)]
struct Token {
    kind: Kind,
    start: usize,
    end: usize,
}

const fn is_newline(b: u8) -> bool {
    matches!(b, b'\n' | b'\r' | 0x0c)
}

const fn is_whitespace(b: u8) -> bool {
    matches!(b, b' ' | b'\t') || is_newline(b)
}

const fn is_name_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 0x80 || b == 0
}

const fn is_name_continue(b: u8) -> bool {
    is_name_start(b) || b.is_ascii_digit() || b == b'-'
}

const fn is_non_printable(b: u8) -> bool {
    matches!(b, 0..=8 | 0x0b | 0x0e..=0x1f | 0x7f)
}

struct Lexer<'a> {
    css: &'a str,
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Lexer<'a> {
    fn peek(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.at + ahead).copied()
    }

    /// Whether the byte `ahead` starts an escape. One at the end of the sheet
    /// counts.
    fn is_escape(&self, ahead: usize) -> bool {
        self.peek(ahead) == Some(b'\\') && !self.peek(ahead + 1).is_some_and(is_newline)
    }

    fn starts_identifier(&self, ahead: usize) -> bool {
        match self.peek(ahead) {
            Some(b'-') => match self.peek(ahead + 1) {
                Some(b'-') => true,
                Some(b'\\') => self.is_escape(ahead + 1),
                Some(b) => is_name_start(b),
                None => false,
            },
            Some(b) => is_name_start(b) || self.is_escape(ahead),
            None => false,
        }
    }

    fn starts_number(&self) -> bool {
        let is_digit = |ahead| self.peek(ahead).is_some_and(|b: u8| b.is_ascii_digit());
        let is_fraction = |ahead| self.peek(ahead) == Some(b'.') && is_digit(ahead + 1);
        match self.peek(0) {
            Some(b'+' | b'-') => is_digit(1) || is_fraction(1),
            _ => is_digit(0) || is_fraction(0),
        }
    }

    /// Skips the whole character at `at`.
    fn skip_char(&mut self) {
        self.at += self.css[self.at..].chars().next().map_or(0, char::len_utf8);
    }

    fn escape(&mut self) {
        self.at += 1;
        let digits = self.bytes[self.at..].iter().take(6);
        let digits = digits.take_while(|b| b.is_ascii_hexdigit()).count();
        if digits == 0 {
            self.skip_char();
            return;
        }
        self.at += digits;
        if self.peek(0).is_some_and(is_whitespace) {
            self.at += 1;
        }
    }

    fn name(&mut self) {
        loop {
            if self.peek(0).is_some_and(is_name_continue) {
                self.at += 1;
            } else if self.is_escape(0) {
                self.escape();
            } else {
                return;
            }
        }
    }

    fn skip_digits(&mut self) {
        while self.peek(0).is_some_and(|b| b.is_ascii_digit()) {
            self.at += 1;
        }
    }

    fn number(&mut self) {
        if matches!(self.peek(0), Some(b'+' | b'-')) {
            self.at += 1;
        }
        self.skip_digits();
        if self.peek(0) == Some(b'.') {
            self.at += 1;
            self.skip_digits();
        }
        if matches!(self.peek(0), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(self.peek(1), Some(b'+' | b'-')));
            if self.peek(1 + sign).is_some_and(|b| b.is_ascii_digit()) {
                self.at += 1 + sign;
                self.skip_digits();
            }
        }
        if self.starts_identifier(0) {
            self.name();
        } else if self.peek(0) == Some(b'%') {
            self.at += 1;
        }
    }

    fn string(&mut self, quote: u8) -> Result<Kind, Malformed> {
        self.at += 1;
        loop {
            match self.peek(0).ok_or(Malformed)? {
                b if b == quote => {
                    self.at += 1;
                    return Ok(Kind::String);
                }
                b'\\' => {
                    self.at += 1;
                    if self.bytes[self.at..].starts_with(b"\r\n") {
                        self.at += 2;
                    } else {
                        self.skip_char();
                    }
                }
                b if is_newline(b) => return Err(Malformed),
                _ => self.at += 1,
            }
        }
    }

    fn skip_whitespace(&mut self) {
        while self.peek(0).is_some_and(is_whitespace) {
            self.at += 1;
        }
    }

    /// The rest of a token after `url(`.
    fn url(&mut self) -> Result<Kind, Malformed> {
        loop {
            match self.peek(0).ok_or(Malformed)? {
                b')' => {
                    self.at += 1;
                    return Ok(Kind::Url);
                }
                b'"' | b'\'' | b'(' => return Err(Malformed),
                b'\\' if self.is_escape(0) => self.escape(),
                b'\\' => return Err(Malformed),
                b if is_whitespace(b) => {
                    self.skip_whitespace();
                    if self.peek(0) != Some(b')') {
                        return Err(Malformed);
                    }
                }
                b if is_non_printable(b) => return Err(Malformed),
                _ => self.at += 1,
            }
        }
    }

    fn identifier(&mut self) -> Result<Kind, Malformed> {
        let start = self.at;
        self.name();
        if self.peek(0) != Some(b'(') {
            return Ok(Kind::Ident);
        }
        let is_url = decoded(&self.css[start..self.at]).eq_ignore_ascii_case("url");
        self.at += 1;
        if is_url {
            let after = self.at;
            self.skip_whitespace();
            if !matches!(self.peek(0), Some(b'"' | b'\'')) {
                return self.url();
            }
            self.at = after;
        }
        Ok(Kind::Function)
    }

    /// Skips a comment, if there is one.
    fn comment(&mut self) -> Result<bool, Malformed> {
        if !self.bytes[self.at..].starts_with(b"/*") {
            return Ok(false);
        }
        let end = self.css[self.at + 2..].find("*/").ok_or(Malformed)?;
        self.at += end + 4;
        Ok(true)
    }

    fn token(&mut self) -> Result<Token, Malformed> {
        while self.comment()? {}
        let start = self.at;
        let Some(b) = self.peek(0) else {
            let end = start;
            return Ok(Token {
                kind: Kind::End,
                start,
                end,
            });
        };
        let single = match b {
            b'(' => Some(Kind::OpenParen),
            b')' => Some(Kind::CloseParen),
            b'[' => Some(Kind::OpenBracket),
            b']' => Some(Kind::CloseBracket),
            b'{' => Some(Kind::OpenBrace),
            b'}' => Some(Kind::CloseBrace),
            b',' => Some(Kind::Comma),
            b':' => Some(Kind::Colon),
            b';' => Some(Kind::Semicolon),
            _ => None,
        };
        let kind = if let Some(kind) = single {
            self.at += 1;
            kind
        } else if is_whitespace(b) {
            while self.peek(0).is_some_and(is_whitespace) || self.comment()? {
                self.skip_whitespace();
            }
            Kind::Whitespace
        } else if matches!(b, b'"' | b'\'') {
            self.string(b)?
        } else if b == b'#' {
            self.at += 1;
            self.name();
            Kind::Other
        } else if self.starts_number() {
            self.number();
            Kind::Other
        } else if self.bytes[start..].starts_with(b"-->") {
            self.at += 3;
            Kind::Cd
        } else if self.bytes[start..].starts_with(b"<!--") {
            self.at += 4;
            Kind::Cd
        } else if b == b'@' && self.starts_identifier(1) {
            self.at += 1;
            self.name();
            Kind::AtKeyword
        } else if self.starts_identifier(0) {
            self.identifier()?
        } else {
            self.at += 1;
            Kind::Other
        };
        Ok(Token {
            kind,
            start,
            end: self.at,
        })
    }
}

/// The text of a token without its escapes.
fn decoded(text: &str) -> Cow<'_, str> {
    if !text.contains(['\\', '\0']) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(if c == '\0' {
                char::REPLACEMENT_CHARACTER
            } else {
                c
            });
            continue;
        }
        let Some(c) = chars.next() else {
            out.push(char::REPLACEMENT_CHARACTER);
            break;
        };
        let Some(mut code) = c.to_digit(16) else {
            match c {
                '\n' | '\x0c' => {}
                '\r' => {
                    chars.next_if_eq(&'\n');
                }
                _ => out.push(c),
            }
            continue;
        };
        for _ in 0..5 {
            let Some(digit) = chars.peek().and_then(|c| c.to_digit(16)) else {
                break;
            };
            chars.next();
            code = code * 16 + digit;
        }
        chars.next_if(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c'));
        let c = char::from_u32(code).filter(|c| *c != '\0');
        out.push(c.unwrap_or(char::REPLACEMENT_CHARACTER));
    }
    Cow::Owned(out)
}

/// What the block of a rule holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Block {
    Declarations,
    /// Rules or declarations, as around the rule.
    Inherited,
    Unknown,
}

fn block_of(name: &str) -> Block {
    match name {
        "media" | "supports" | "document" | "-moz-document" | "layer" | "scope" | "container"
        | "starting-style" => Block::Inherited,
        "font-face"
        | "page"
        | "viewport"
        | "-ms-viewport"
        | "font-palette-values"
        | "counter-style"
        | "font-feature-values"
        | "annotation"
        | "character-variant"
        | "historical-forms"
        | "ornaments"
        | "styleset"
        | "stylistic"
        | "swash"
        | "position-try"
        | "view-transition"
        | "bottom-center"
        | "bottom-left-corner"
        | "bottom-left"
        | "bottom-right-corner"
        | "bottom-right"
        | "left-bottom"
        | "left-middle"
        | "left-top"
        | "right-bottom"
        | "right-middle"
        | "right-top"
        | "top-center"
        | "top-left-corner"
        | "top-left"
        | "top-right-corner"
        | "top-right" => Block::Declarations,
        _ => Block::Unknown,
    }
}

struct Parser<'a> {
    css: &'a str,
    tokens: Vec<Token>,
    /// For each token that opens a block, the one that closes it.
    matching: Vec<usize>,
    at: usize,
    urls: Urls<'a>,
}

impl<'a> Parser<'a> {
    fn kind(&self) -> Kind {
        self.tokens[self.at].kind
    }

    fn text(&self, token: usize) -> &'a str {
        let t = self.tokens[token];
        &self.css[t.start..t.end]
    }

    fn skip_whitespace(&mut self) {
        while self.kind() == Kind::Whitespace {
            self.at += 1;
        }
    }

    /// Skips a token, or a whole block. Never goes past the end.
    fn skip_value(&mut self) {
        self.at = match self.kind() {
            Kind::End => self.at,
            _ => self.matching[self.at] + 1,
        };
    }

    /// Adds the URLs of some tokens.
    fn collect(&mut self, from: usize, to: usize) {
        let mut i = from;
        while i < to {
            let t = self.tokens[i];
            match t.kind {
                Kind::Url => {
                    let text = &self.css[t.start..t.end - 1];
                    let text = &text[text.find('(').map_or(0, |i| i + 1)..];
                    let text = text.trim_matches(|c: char| c.is_ascii() && is_whitespace(c as u8));
                    self.add(t.start, t.end, text);
                }
                Kind::Function if decoded(self.text(i)).eq_ignore_ascii_case("url(") => {
                    let end = self.matching[i];
                    let mut inner =
                        (i + 1..end).filter(|i| self.tokens[*i].kind != Kind::Whitespace);
                    if let (Some(only), None) = (inner.next(), inner.next())
                        && self.tokens[only].kind == Kind::String
                    {
                        let text = self.text(only);
                        self.add(t.start, self.tokens[end].end, &text[1..text.len() - 1]);
                        i = end;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn add(&mut self, start: usize, end: usize, text: &'a str) {
        let text = decoded(text);
        self.urls.resources.push(Url { start, end, text });
    }

    /// The URL of the `@import` whose name was read.
    fn import(&mut self) -> Result<(), Malformed> {
        self.skip_whitespace();
        let t = self.tokens[self.at];
        if t.kind == Kind::String {
            let text = decoded(&self.css[t.start + 1..t.end - 1]);
            let (start, end) = (t.start, t.end);
            self.urls.imports.push(Url { start, end, text });
            return Ok(());
        }
        // Other functions and tokens are errors.
        let known = self.urls.resources.len();
        self.collect(self.at, self.at + 1);
        match self.urls.resources.pop() {
            Some(mut url) if self.urls.resources.len() == known => {
                if t.kind == Kind::Function {
                    // It is where the string is.
                    let end = self.matching[self.at];
                    let inner = &self.tokens[self.at + 1..end];
                    if let Some(string) = inner.iter().find(|t| t.kind == Kind::String) {
                        (url.start, url.end) = (string.start, string.end);
                    }
                }
                self.urls.imports.push(url);
            }
            _ => return Err(Malformed),
        }
        Ok(())
    }

    /// A list of rules, up to the brace that closes it.
    fn rules(&mut self, is_top_level: bool) -> Result<(), Malformed> {
        // The imports come first. A layer can only be named before all of them.
        let mut can_import = is_top_level;
        let mut has_import = false;
        loop {
            match self.kind() {
                Kind::End | Kind::CloseBrace => return Ok(()),
                Kind::Whitespace => self.at += 1,
                Kind::Cd if is_top_level => self.at += 1,
                Kind::AtKeyword => {
                    let name = self.at_name();
                    if name == "import" && can_import {
                        let at = self.at;
                        self.at += 1;
                        self.import()?;
                        self.at = at;
                        has_import = true;
                    }
                    self.at_rule(false)?;
                    let is_block = self.tokens[self.at - 1].kind == Kind::CloseBrace;
                    can_import &= match name.as_str() {
                        "import" | "charset" => true,
                        "layer" => !is_block && !has_import,
                        _ => false,
                    };
                }
                _ => {
                    can_import = false;
                    if !is_top_level && let Some(end) = self.end_of_declaration() {
                        self.at = end + 1;
                        continue;
                    }
                    while !matches!(self.kind(), Kind::End | Kind::CloseBrace | Kind::OpenBrace) {
                        self.skip_value();
                    }
                    self.block(Self::declarations)?;
                }
            }
        }
    }

    /// The block at the current token, if there is one.
    fn block(
        &mut self,
        contents: impl FnOnce(&mut Self) -> Result<(), Malformed>,
    ) -> Result<(), Malformed> {
        if self.kind() != Kind::OpenBrace {
            return Err(Malformed);
        }
        let end = self.matching[self.at];
        self.at += 1;
        contents(self)?;
        debug_assert_eq!(self.at, end);
        self.at = end + 1;
        Ok(())
    }

    /// The semicolon that ends what starts here, unless a block comes first.
    fn end_of_declaration(&self) -> Option<usize> {
        let mut i = self.at;
        loop {
            match self.tokens[i].kind {
                Kind::Semicolon => return Some(i),
                Kind::OpenBrace if !self.is_custom_property() => return None,
                Kind::CloseBrace | Kind::End => return None,
                _ => i = self.matching[i] + 1,
            }
        }
    }

    /// Whether `--name:` starts here: its value may have blocks.
    fn is_custom_property(&self) -> bool {
        let rest = self.tokens[self.at..].iter().enumerate();
        let mut rest = rest.filter(|(_, t)| t.kind != Kind::Whitespace);
        let name = rest.next().is_some_and(|(i, t)| {
            t.kind == Kind::Ident && self.text(self.at + i).starts_with("--")
        });
        name && rest.next().is_some_and(|(_, t)| t.kind == Kind::Colon)
    }

    /// Whether a block comes before the end of what starts here.
    fn starts_nested_rule(&self) -> bool {
        let mut i = self.at;
        loop {
            match self.tokens[i].kind {
                Kind::OpenBrace if !self.is_custom_property() => return true,
                Kind::Semicolon | Kind::CloseBrace | Kind::End => return false,
                _ => i = self.matching[i] + 1,
            }
        }
    }

    fn declarations(&mut self) -> Result<(), Malformed> {
        loop {
            match self.kind() {
                Kind::End | Kind::CloseBrace => return Ok(()),
                Kind::Whitespace | Kind::Semicolon => self.at += 1,
                Kind::AtKeyword => self.at_rule(true)?,
                _ if self.starts_nested_rule() => {
                    while self.kind() != Kind::OpenBrace {
                        self.skip_value();
                    }
                    self.block(Self::declarations)?;
                }
                _ => self.declaration(),
            }
        }
    }

    fn declaration(&mut self) {
        let mut is_valid = self.kind() == Kind::Ident;
        if is_valid {
            self.at += 1;
            self.skip_whitespace();
            is_valid = self.kind() == Kind::Colon;
        }
        let value = self.at;
        while !matches!(self.kind(), Kind::End | Kind::Semicolon | Kind::CloseBrace) {
            self.skip_value();
        }
        if is_valid {
            self.collect(value, self.at);
        }
    }

    fn at_name(&self) -> String {
        decoded(&self.text(self.at)[1..]).to_lowercase()
    }

    fn at_rule(&mut self, in_declarations: bool) -> Result<(), Malformed> {
        let name = self.at_name();
        self.at += 1;
        let mut has_comma = false;
        while !matches!(
            self.kind(),
            Kind::End | Kind::Semicolon | Kind::CloseBrace | Kind::OpenBrace
        ) {
            has_comma |= self.kind() == Kind::Comma;
            self.skip_value();
        }
        if self.kind() != Kind::OpenBrace {
            // A media query goes on to the next block.
            if name == "media" {
                return Err(Malformed);
            }
            if self.kind() == Kind::Semicolon {
                self.at += 1;
            }
            return Ok(());
        }
        if matches!(name.as_str(), "import" | "charset") || name == "layer" && has_comma {
            return Err(Malformed);
        }
        match block_of(&name) {
            Block::Declarations => self.block(Self::declarations),
            Block::Inherited if in_declarations => self.block(Self::declarations),
            Block::Inherited => self.block(|p| p.rules(false)),
            Block::Unknown => {
                let end = self.matching[self.at];
                self.collect(self.at, end);
                self.at = end + 1;
                Ok(())
            }
        }
    }
}

/// The URLs of `css` that name a file.
pub(super) fn urls(css: &str) -> Result<Urls<'_>, Malformed> {
    let has_imports = contains(css, "@import");
    if !has_imports && !contains(css, "url(") {
        return Ok(Urls::default());
    }
    let mut lexer = Lexer {
        css,
        bytes: css.as_bytes(),
        at: if css.starts_with('\u{feff}') { 3 } else { 0 },
    };
    let mut tokens = Vec::new();
    let mut matching = Vec::new();
    let mut open: Vec<(Kind, usize)> = Vec::new();
    loop {
        let token = lexer.token()?;
        let i = tokens.len();
        tokens.push(token);
        matching.push(i);
        let close = match token.kind {
            Kind::OpenBrace => Some(Kind::CloseBrace),
            Kind::OpenBracket => Some(Kind::CloseBracket),
            Kind::OpenParen | Kind::Function => Some(Kind::CloseParen),
            _ => None,
        };
        match token.kind {
            Kind::End if open.is_empty() => break,
            Kind::End => return Err(Malformed),
            Kind::CloseBrace | Kind::CloseBracket | Kind::CloseParen => match open.pop() {
                Some((kind, start)) if kind == token.kind => matching[start] = i,
                _ => return Err(Malformed),
            },
            _ => open.extend(close.map(|kind| (kind, i))),
        }
    }
    let mut parser = Parser {
        css,
        tokens,
        matching,
        at: 0,
        urls: Urls::default(),
    };
    parser.rules(true)?;
    if !has_imports {
        // One written with an escape is not looked at.
        parser.urls.imports.clear();
    }
    Ok(parser.urls)
}

/// `css` with the text of each of `urls` replaced by `rewrite`. What stays the
/// same keeps the way it was written. `None` when all does.
pub(super) fn rewrite(
    css: &str,
    urls: &[Url],
    mut rewrite: impl FnMut(&Url) -> Option<String>,
) -> Option<String> {
    let mut out = String::new();
    let mut copied = 0;
    for url in urls {
        let Some(text) = rewrite(url).filter(|t| *t != url.text) else {
            continue;
        };
        out.push_str(&css[copied..url.start]);
        out.push_str(&quoted(&text));
        copied = url.end;
    }
    if copied == 0 {
        return None;
    }
    out.push_str(&css[copied..]);
    Some(out)
}

/// The `url()` of `text`, with the quotes that make it shorter.
fn quoted(text: &str) -> String {
    let count = |c: char| text.matches(c).count();
    let quote = if count('\'') < count('"') { '\'' } else { '"' };
    let mut out = format!("url({quote}");
    for (i, c) in text.char_indices() {
        let is_closing_tag = c == '/'
            && text[..i].ends_with('<')
            && text.as_bytes()[i + 1..]
                .get(..5)
                .is_some_and(|t| t.eq_ignore_ascii_case(b"style"));
        match c {
            '\0' | '\r' | '\n' | '\x0c' | '\u{feff}' => {
                out.push_str(&format!("\\{:x}", u32::from(c)));
                let next = text[i + c.len_utf8()..].chars().next();
                if next.is_some_and(|c| c.is_ascii_hexdigit() || matches!(c, ' ' | '\t')) {
                    out.push(' ');
                }
            }
            '\\' => out.push_str("\\\\"),
            _ if c == quote || is_closing_tag => out.extend(['\\', c]),
            _ => out.push(c),
        }
    }
    out.extend([quote, ')']);
    out
}

#[cfg(test)]
mod tests {
    use super::{Malformed, quoted, rewrite, urls};

    fn texts(css: &str) -> Vec<String> {
        let urls = urls(css).unwrap().resources;
        urls.into_iter().map(|u| u.text.into_owned()).collect()
    }

    #[test]
    fn finds_the_imports() {
        for (css, expected) in [
            (
                "@import 'a'; @import url(b) x; @IMPORT url( \"c\" );",
                &["a", "b", "c"][..],
            ),
            (
                "@charset \"z\"; @layer x; @import 'a' supports(b: url(c))",
                &["a"],
            ),
            ("<!-- @import 'a'; a {} @import 'b';", &["a"]),
            ("@import 'a'; @layer x; @import 'b';", &["a"]),
            ("@layer x {} @import 'a';", &[]),
            ("@namespace url(x); @import 'a';", &[]),
            ("@media x { @import 'a'; } a { @import 'b'; }", &[]),
            ("@\\69mport 'a';", &[]),
            ("/* @import */ @\\69mport 'a';", &["a"]),
        ] {
            let found = urls(css).unwrap().imports;
            let found: Vec<&str> = found.iter().map(|u| u.text.as_ref()).collect();
            assert_eq!(found, expected, "{css}");
        }
        for css in [
            "@import x;",
            "@import a('b');",
            "@import;",
            "@import 'a' {}",
        ] {
            assert_eq!(urls(css).unwrap_err(), Malformed, "{css}");
        }
    }

    #[test]
    fn finds_the_urls_of_resources() {
        for (css, expected) in [
            ("a { b: url(x.png) }", &["x.png"][..]),
            (
                "a { b: URL( \"x y\" ), u\\72l( 'z' ) url( w ) }",
                &["x y", "z", "w"],
            ),
            ("a { b: url(a\\)b) f(url(c)) [url(d)] }", &["a)b", "c", "d"]),
            ("a { b: url() }", &[""]),
            ("a { b: url('x' 'y') url(/**/) src('x') }", &["/**/"]),
            ("a { --v: { b: url(x) }; c: url(y) }", &["x", "y"]),
            ("a { b: 'url(x)' /* url(y) */ }", &[]),
            ("a { url(x); b url(y); c: url(z) }", &["z"]),
            ("a { &:hover { b: url(x) } c: url(y) }", &["x", "y"]),
            ("a:hover { b: c } d { e: url(x) }", &["x"]),
            ("@import url(x); @namespace url(y); @charset \"z\";", &[]),
            ("@media url(x) { a { b: url(y) } }", &["y"]),
            ("a { @media (b: c) { d: url(x) } }", &["x"]),
            (
                "@font-face { src: url(x) format('y'), url(z) }",
                &["x", "z"],
            ),
            (
                "@keyframes a { from { b: url(x) } to { b: url(y) } }",
                &["x", "y"],
            ),
            ("@other url(x) { url(y); a: url(z) }", &["y", "z"]),
            ("@layer a, b; @layer c { d { e: url(x) } }", &["x"]),
            ("@supports (a: url(x)) { b { c: url(y) } }", &["y"]),
            ("<!-- a { b: url(x) } -->", &["x"]),
            ("\u{feff}a { b: url(x) !important }", &["x"]),
            ("a { b: -1.5e3px +2% #fff url(x); c: d\\\n }", &["x"]),
        ] {
            assert_eq!(texts(css), expected, "{css}");
        }
        for css in [
            "a { b: url(x",
            "a { b: url(x }",
            "a { b: url(x y) }",
            "a { b: url(x) ",
            "a { b: url(x) ) }",
            "a { b: url(x) } }",
            "a { b: url(x) 'y\n' }",
            "a { b: url(x) } /* c",
            "@media a; b { c: url(x) }",
            "@import url(x) { a: url(y) }",
        ] {
            assert_eq!(urls(css).unwrap_err(), Malformed, "{css}");
        }
    }

    #[test]
    fn writes_the_urls_again() {
        let change = |css: &str| {
            let urls = urls(css).unwrap().resources;
            rewrite(css, &urls, |u| Some(u.text.replace("x", "./y")))
        };
        assert_eq!(
            change("a { b: url( 'x' ) url(z) url(x) } /* x */").unwrap(),
            "a { b: url(\"./y\") url(z) url(\"./y\") } /* x */"
        );
        assert_eq!(change("a { b: url(z) }"), None);
        assert_eq!(quoted("a\"b"), "url('a\"b')");
        assert_eq!(quoted("a\"b'"), "url(\"a\\\"b'\")");
        assert_eq!(quoted("a\nb\\</style"), "url(\"a\\a b\\\\<\\/style\")");
    }
}
