//! The tokens of a style sheet (`internal/css_lexer`). Places are byte offsets.

use std::borrow::Cow;

/// The kind of a token. `Symbol` never comes from the lexer: the parser gives it
/// to the names of animations and containers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum T {
    EndOfFile,
    AtKeyword,
    UnterminatedString,
    BadUrl,
    Cdc,
    Cdo,
    CloseBrace,
    CloseBracket,
    CloseParen,
    Colon,
    Comma,
    Delim,
    DelimAmpersand,
    DelimAsterisk,
    DelimBar,
    DelimCaret,
    DelimDollar,
    DelimDot,
    DelimEquals,
    DelimExclamation,
    DelimGreaterThan,
    DelimLessThan,
    DelimMinus,
    DelimPlus,
    DelimSlash,
    DelimTilde,
    Dimension,
    Function,
    Hash,
    Ident,
    Number,
    OpenBrace,
    OpenBracket,
    OpenParen,
    Percentage,
    Semicolon,
    String,
    Url,
    Whitespace,
    Symbol,
}

impl T {
    /// How the messages name it.
    pub fn name(self) -> &'static str {
        match self {
            T::EndOfFile => "end of file",
            T::AtKeyword => "@-keyword",
            T::UnterminatedString => "bad string token",
            T::BadUrl => "bad URL token",
            T::Cdc => "\"-->\"",
            T::Cdo => "\"<!--\"",
            T::CloseBrace => "\"}\"",
            T::CloseBracket => "\"]\"",
            T::CloseParen => "\")\"",
            T::Colon => "\":\"",
            T::Comma => "\",\"",
            T::Delim => "delimiter",
            T::DelimAmpersand => "\"&\"",
            T::DelimAsterisk => "\"*\"",
            T::DelimBar => "\"|\"",
            T::DelimCaret => "\"^\"",
            T::DelimDollar => "\"$\"",
            T::DelimDot => "\".\"",
            T::DelimEquals => "\"=\"",
            T::DelimExclamation => "\"!\"",
            T::DelimGreaterThan => "\">\"",
            T::DelimLessThan => "\"<\"",
            T::DelimMinus => "\"-\"",
            T::DelimPlus => "\"+\"",
            T::DelimSlash => "\"/\"",
            T::DelimTilde => "\"~\"",
            T::Dimension => "dimension",
            T::Function => "function token",
            T::Hash => "hash token",
            T::Ident | T::Symbol => "identifier",
            T::Number => "number",
            T::OpenBrace => "\"{\"",
            T::OpenBracket => "\"[\"",
            T::OpenParen => "\"(\"",
            T::Percentage => "percentage",
            T::Semicolon => "\";\"",
            T::String => "string token",
            T::Url => "URL token",
            T::Whitespace => "whitespace",
        }
    }

    pub fn is_numeric(self) -> bool {
        matches!(self, T::Number | T::Percentage | T::Dimension)
    }
}

/// A token and its place.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LexToken {
    pub kind: T,
    pub start: usize,
    pub end: usize,
    /// The length of the number of a dimension.
    pub unit_offset: usize,
    /// Whether a hash is an identifier.
    pub is_id: bool,
    pub warned_about_single_line_comment: bool,
}

impl LexToken {
    /// The text without quotes, delimiters and escapes.
    pub fn decoded<'a>(&self, contents: &'a str) -> Cow<'a, str> {
        let (start, end) = (self.start, self.end);
        match self.kind {
            T::Ident | T::Dimension => decode_escapes(&contents[start..end]),
            T::AtKeyword | T::Hash => decode_escapes(&contents[start + 1..end]),
            T::Function => decode_escapes(&contents[start..end - 1]),
            T::String => decode_escapes(&contents[start + 1..end - 1]),
            T::Url => {
                // One with a syntax error may not have the parenthesis.
                let text = &contents[start + 4..end];
                let text = text.strip_suffix(')').unwrap_or(text);
                decode_escapes(text.trim_matches(is_css_space))
            }
            _ => Cow::Borrowed(&contents[start..end]),
        }
    }
}

fn is_css_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c')
}

/// A comment that has to stay: `/*! ... */`, `@license` or `@preserve`.
#[derive(Clone, Debug)]
pub(crate) struct LegalComment {
    pub text: String,
    pub loc: usize,
    pub token_index_after: usize,
}

/// A message about a place of a style sheet, in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Message {
    pub is_error: bool,
    pub offset: usize,
    pub text: String,
}

#[derive(Debug, Default)]
pub(crate) struct Log(pub Vec<Message>);

impl Log {
    pub fn warning(&mut self, offset: usize, text: impl Into<String>) {
        self.0.push(Message {
            is_error: false,
            offset,
            text: text.into(),
        });
    }

    pub fn error(&mut self, offset: usize, text: impl Into<String>) {
        self.0.push(Message {
            is_error: true,
            offset,
            text: text.into(),
        });
    }
}

pub(crate) struct Tokens {
    pub tokens: Vec<LexToken>,
    pub legal_comments: Vec<LegalComment>,
    /// The URL of the last `/*# sourceMappingURL=... */` comment.
    pub source_map_comment: Option<String>,
}

const END: i32 = -1;

pub(crate) fn tokenize(log: &mut Log, contents: &str) -> Tokens {
    let mut lexer = Lexer {
        log,
        contents,
        bytes: contents.as_bytes(),
        // A byte order mark is not white space.
        at: if contents.starts_with('\u{feff}') {
            3
        } else {
            0
        },
        start: 0,
        unit_offset: 0,
        is_id: false,
        warned: false,
        single_line_comment_end: 0,
        comments: Vec::new(),
        source_map_comment: None,
    };
    let mut tokens = Vec::new();
    let mut legal_comments = Vec::new();
    loop {
        let kind = lexer.next();
        for (text, loc) in lexer.comments.drain(..) {
            legal_comments.push(LegalComment {
                text,
                loc,
                token_index_after: tokens.len(),
            });
        }
        if kind == T::EndOfFile {
            break;
        }
        tokens.push(LexToken {
            kind,
            start: lexer.start,
            end: lexer.at,
            unit_offset: lexer.unit_offset,
            is_id: lexer.is_id,
            warned_about_single_line_comment: lexer.warned,
        });
    }
    Tokens {
        tokens,
        legal_comments,
        source_map_comment: lexer.source_map_comment,
    }
}

/// What is read is always whole characters: the bytes of those that are not ASCII
/// are part of a name, as the characters are.
struct Lexer<'a, 'l> {
    log: &'l mut Log,
    contents: &'a str,
    bytes: &'a [u8],
    at: usize,
    start: usize,
    unit_offset: usize,
    is_id: bool,
    warned: bool,
    single_line_comment_end: usize,
    /// The legal comments before the token.
    comments: Vec<(String, usize)>,
    source_map_comment: Option<String>,
}

impl Lexer<'_, '_> {
    fn peek(&self, n: usize) -> i32 {
        self.bytes.get(self.at + n).map_or(END, |b| i32::from(*b))
    }

    fn is(&self, n: usize, b: u8) -> bool {
        self.bytes.get(self.at + n) == Some(&b)
    }

    fn step(&mut self) {
        self.at = (self.at + 1).min(self.bytes.len());
    }

    fn next(&mut self) -> T {
        loop {
            self.start = self.at;
            self.unit_offset = 0;
            self.is_id = false;
            self.warned = false;
            let Some(&b) = self.bytes.get(self.at) else {
                return T::EndOfFile;
            };
            let single = |lexer: &mut Self, kind| {
                lexer.step();
                kind
            };
            return match b {
                b'/' => {
                    self.step();
                    if self.is(0, b'*') {
                        self.step();
                        self.comment(self.start);
                        continue;
                    }
                    if self.is(0, b'/') && self.start >= self.single_line_comment_end {
                        let end = self.bytes[self.at..]
                            .iter()
                            .position(|b| is_newline(i32::from(*b)));
                        self.single_line_comment_end =
                            end.map_or(self.bytes.len(), |n| self.at + n);
                        let text = "Comments in CSS use \"/* ... */\" instead of \"//\"";
                        self.log.warning(self.start, text);
                        self.warned = true;
                    }
                    T::DelimSlash
                }
                b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' => {
                    self.step();
                    loop {
                        if is_whitespace(self.peek(0)) {
                            self.step();
                        } else if self.is(0, b'/') && self.is(1, b'*') {
                            let start = self.at;
                            self.at += 2;
                            self.comment(start);
                        } else {
                            break;
                        }
                    }
                    T::Whitespace
                }
                b'"' | b'\'' => self.string(b),
                b'#' => {
                    self.step();
                    if is_name_continue(self.peek(0)) || self.is_valid_escape() {
                        self.is_id = self.would_start_identifier();
                        self.name();
                        T::Hash
                    } else {
                        T::Delim
                    }
                }
                b'(' => single(self, T::OpenParen),
                b')' => single(self, T::CloseParen),
                b'[' => single(self, T::OpenBracket),
                b']' => single(self, T::CloseBracket),
                b'{' => single(self, T::OpenBrace),
                b'}' => single(self, T::CloseBrace),
                b',' => single(self, T::Comma),
                b':' => single(self, T::Colon),
                b';' => single(self, T::Semicolon),
                b'+' if self.would_start_number() => self.numeric(),
                b'+' => single(self, T::DelimPlus),
                b'.' if self.would_start_number() => self.numeric(),
                b'.' => single(self, T::DelimDot),
                b'-' if self.would_start_number() => self.numeric(),
                b'-' if self.is(1, b'-') && self.is(2, b'>') => {
                    self.at += 3;
                    T::Cdc
                }
                b'-' if self.would_start_identifier() => self.ident_like(),
                b'-' => single(self, T::DelimMinus),
                b'<' if self.bytes[self.at..].starts_with(b"<!--") => {
                    self.at += 4;
                    T::Cdo
                }
                b'<' => single(self, T::DelimLessThan),
                b'@' => {
                    self.step();
                    if self.would_start_identifier() {
                        self.name();
                        T::AtKeyword
                    } else {
                        T::Delim
                    }
                }
                b'\\' if self.is_valid_escape() => self.ident_like(),
                b'\\' => {
                    self.step();
                    self.log.error(self.start, "Invalid escape");
                    T::Delim
                }
                b'0'..=b'9' => self.numeric(),
                b'>' => single(self, T::DelimGreaterThan),
                b'~' => single(self, T::DelimTilde),
                b'&' => single(self, T::DelimAmpersand),
                b'*' => single(self, T::DelimAsterisk),
                b'|' => single(self, T::DelimBar),
                b'!' => single(self, T::DelimExclamation),
                b'=' => single(self, T::DelimEquals),
                b'^' => single(self, T::DelimCaret),
                b'$' => single(self, T::DelimDollar),
                b if is_name_start(i32::from(b)) => self.ident_like(),
                _ => single(self, T::Delim),
            };
        }
    }

    /// Reads the rest of a comment that starts at `start`.
    fn comment(&mut self, start: usize) {
        // `#` and `@` only matter for source maps.
        let is_legal = self.is(0, b'!');
        let body = self.at;
        let Some(length) = self.contents[body..].find("*/") else {
            self.at = self.bytes.len();
            let text = "Expected \"*/\" to terminate multi-line comment";
            return self.log.error(self.at, text);
        };
        self.at = body + length + 2;
        const URL: &str = " sourceMappingURL=";
        if matches!(self.bytes.get(body), Some(b'#' | b'@'))
            && self.contents[body + 1..].starts_with(URL)
        {
            let url = body + 1 + URL.len();
            let end = (body + length).max(url);
            let text = &self.contents[url..end];
            let length = text
                .bytes()
                .position(|b| is_whitespace(i32::from(b)))
                .unwrap_or(text.len());
            self.source_map_comment = Some(text[..length].to_string());
        }
        let text = &self.contents[start..self.at];
        let is_legal = is_legal
            || text.match_indices('@').any(|(i, _)| {
                let rest = &text[i + 1..];
                rest.starts_with("preserve") || rest.starts_with("license")
            });
        if is_legal {
            let text = comment_without_indent(self.contents, start, self.at);
            self.comments.push((text, start));
        }
    }

    fn is_valid_escape(&self) -> bool {
        self.is(0, b'\\') && !is_newline(self.peek(1))
    }

    fn would_start_identifier(&self) -> bool {
        let c = self.peek(0);
        if is_name_start(c) {
            return true;
        }
        if c != i32::from(b'-') {
            return self.is_valid_escape();
        }
        let next = self.peek(1);
        if is_name_start(next) || next == i32::from(b'-') {
            return true;
        }
        next == i32::from(b'\\') && !is_newline(self.peek(2))
    }

    fn would_start_number(&self) -> bool {
        let is_digit = |n: usize| is_digit(self.peek(n));
        match self.bytes[self.at] {
            b'0'..=b'9' => true,
            b'.' => is_digit(1),
            _ => is_digit(1) || self.is(1, b'.') && is_digit(2),
        }
    }

    fn name(&mut self) {
        loop {
            if is_name_continue(self.peek(0)) {
                self.step();
            } else if self.is_valid_escape() {
                self.escape();
            } else {
                break;
            }
        }
    }

    fn escape(&mut self) {
        self.step();
        if hex_value(self.peek(0)).is_some() {
            self.step();
            for _ in 0..5 {
                if hex_value(self.peek(0)).is_none() {
                    break;
                }
                self.step();
            }
            if is_whitespace(self.peek(0)) {
                self.step();
            }
            return;
        }
        // A whole character.
        self.step();
        while self.at < self.bytes.len() && !self.contents.is_char_boundary(self.at) {
            self.at += 1;
        }
    }

    fn ident_like(&mut self) -> T {
        self.name();
        if !self.is(0, b'(') {
            return T::Ident;
        }
        let name = decode_escapes(&self.contents[self.start..self.at]);
        self.step();
        if name.eq_ignore_ascii_case("url") {
            let after = self.at;
            while is_whitespace(self.peek(0)) {
                self.step();
            }
            if !self.is(0, b'"') && !self.is(0, b'\'') {
                return self.url();
            }
            self.at = after;
        }
        T::Function
    }

    fn url(&mut self) -> T {
        const EXPECTED: &str = "Expected \")\" to end URL token";
        loop {
            let c = self.peek(0);
            match u8::try_from(c) {
                Err(_) => {
                    self.log.warning(self.at, EXPECTED);
                    return T::Url;
                }
                Ok(b')') => {
                    self.step();
                    return T::Url;
                }
                Ok(b' ' | b'\t' | b'\n' | b'\r' | b'\x0c') => {
                    self.step();
                    while is_whitespace(self.peek(0)) {
                        self.step();
                    }
                    if !self.is(0, b')') {
                        self.log.warning(self.at, EXPECTED);
                        if self.peek(0) == END {
                            return T::Url;
                        }
                        break;
                    }
                    self.step();
                    return T::Url;
                }
                Ok(b'"' | b'\'' | b'(') => {
                    self.log.warning(self.at, EXPECTED);
                    break;
                }
                Ok(b'\\') => {
                    if !self.is_valid_escape() {
                        self.log.warning(self.at, "Invalid escape");
                        break;
                    }
                    self.escape();
                }
                Ok(b) => {
                    if matches!(b, 0..=8 | 0x0b | 0x0e..=0x1f | 0x7f) {
                        let text = "Unexpected non-printable character in URL token";
                        self.log.warning(self.at, text);
                        break;
                    }
                    self.step();
                }
            }
        }
        // The rest of a bad URL.
        loop {
            match self.peek(0) {
                END => return T::BadUrl,
                c if c == i32::from(b')') => {
                    self.step();
                    return T::BadUrl;
                }
                _ if self.is_valid_escape() => self.escape(),
                _ => {}
            }
            self.step();
        }
    }

    fn string(&mut self, quote: u8) -> T {
        self.step();
        loop {
            match u8::try_from(self.peek(0)) {
                Ok(b'\\') => {
                    self.step();
                    if self.is(0, b'\r') {
                        self.step();
                        if self.is(0, b'\n') {
                            self.step();
                        }
                        continue;
                    }
                    // The character after it does not count.
                }
                Err(_) | Ok(b'\n' | b'\r' | b'\x0c') => {
                    self.log.warning(self.at, "Unterminated string token");
                    return T::UnterminatedString;
                }
                Ok(b) if b == quote => {
                    self.step();
                    return T::String;
                }
                Ok(_) => {}
            }
            self.step();
        }
    }

    fn digits(&mut self) {
        while is_digit(self.peek(0)) {
            self.step();
        }
    }

    fn numeric(&mut self) -> T {
        if self.is(0, b'+') || self.is(0, b'-') {
            self.step();
        }
        self.digits();
        if self.is(0, b'.') {
            self.step();
            self.digits();
        }
        if self.is(0, b'e') || self.is(0, b'E') {
            // An exponent, and not a unit.
            let has_sign = self.is(1, b'+') || self.is(1, b'-');
            if is_digit(self.peek(1 + usize::from(has_sign))) {
                self.at += 1 + usize::from(has_sign);
                self.digits();
            }
        }
        if self.would_start_identifier() {
            self.unit_offset = self.at - self.start;
            self.name();
            return T::Dimension;
        }
        if self.is(0, b'%') {
            self.step();
            return T::Percentage;
        }
        T::Number
    }
}

/// The comment in `start..end` without the indentation that its lines share.
fn comment_without_indent(contents: &str, start: usize, end: usize) -> String {
    let is_line_end = |c: char| matches!(c, '\r' | '\n' | '\u{2028}' | '\u{2029}');
    let before = contents[..start].chars().rev();
    let mut indent = before.take_while(|c| !is_line_end(*c)).count();
    let text = &contents[start..end];
    let mut lines: Vec<&str> = Vec::new();
    let mut line_start = 0;
    for (i, c) in text.char_indices() {
        match c {
            '\r' | '\n' => {
                // `\r\n` is one line end.
                if line_start <= i {
                    lines.push(&text[line_start..i]);
                }
                line_start = i + 1;
                if c == '\r' && text[line_start..].starts_with('\n') {
                    line_start += 1;
                }
            }
            '\u{2028}' | '\u{2029}' => {
                lines.push(&text[line_start..i]);
                line_start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    lines.push(&text[line_start..]);
    for line in &lines[1..] {
        let spaces = line.bytes().take_while(|b| matches!(b, b' ' | b'\t'));
        indent = indent.min(spaces.count());
    }
    for line in &mut lines[1..] {
        *line = &line[indent..];
    }
    lines.join("\n")
}

fn is_digit(c: i32) -> bool {
    u8::try_from(c).is_ok_and(|c| c.is_ascii_digit())
}

pub(crate) fn is_name_start(c: i32) -> bool {
    c >= 0x80 || u8::try_from(c).is_ok_and(|c| c.is_ascii_alphabetic() || c == b'_' || c == 0)
}

pub(crate) fn is_name_continue(c: i32) -> bool {
    is_name_start(c) || is_digit(c) || c == i32::from(b'-')
}

fn is_newline(c: i32) -> bool {
    matches!(u8::try_from(c), Ok(b'\n' | b'\r' | b'\x0c'))
}

fn is_whitespace(c: i32) -> bool {
    is_newline(c) || matches!(u8::try_from(c), Ok(b' ' | b'\t'))
}

fn hex_value(c: i32) -> Option<u32> {
    char::from(u8::try_from(c).ok()?).to_digit(16)
}

/// Whether `text` is an identifier from its first characters.
pub(crate) fn would_start_identifier_without_escapes(text: &str) -> bool {
    let mut chars = text.chars();
    let is_start = |c: char| is_name_start(c as i32);
    match chars.next() {
        Some('-') => chars.next().is_some_and(|c| is_start(c) || c == '-'),
        Some(c) => is_start(c),
        None => false,
    }
}

/// The text without escapes.
pub(crate) fn decode_escapes(inner: &str) -> Cow<'_, str> {
    if !inner.bytes().any(|b| b == b'\\' || b == 0) {
        return Cow::Borrowed(inner);
    }
    const ERROR: char = char::REPLACEMENT_CHARACTER;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(if c == '\0' { ERROR } else { c });
            continue;
        }
        let Some(c) = chars.next() else {
            out.push(ERROR);
            continue;
        };
        let Some(mut hex) = c.to_digit(16) else {
            match c {
                '\n' | '\x0c' => {}
                '\r' => {
                    chars.next_if_eq(&'\n');
                }
                // Not a valid escape: the backslash does not count.
                c => out.push(c),
            }
            continue;
        };
        for _ in 0..5 {
            let Some(digit) = chars.peek().and_then(|c| c.to_digit(16)) else {
                break;
            };
            chars.next();
            hex = hex * 16 + digit;
        }
        chars.next_if(|c| is_css_space(*c));
        out.push(char::from_u32(hex).filter(|c| *c != '\0').unwrap_or(ERROR));
    }
    Cow::Owned(out)
}
