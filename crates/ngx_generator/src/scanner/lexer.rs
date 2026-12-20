//! Tokens of a Dart source, with the matching bracket of every bracket token.

use super::model::ScanError;

/// The kind of a token.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Tk {
    Eof,
    Identifier,
    String,
    Number,
    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    OpenBrace,
    CloseBrace,
    Lt,
    Gt,
    GtGt,
    GtGtGt,
    GtEq,
    GtGtEq,
    GtGtGtEq,
    Semicolon,
    Comma,
    Dot,
    DotDot,
    Ellipsis,
    EllipsisQuestion,
    Question,
    QuestionDot,
    QuestionDotDot,
    QuestionQuestion,
    Colon,
    Eq,
    Arrow,
    At,
    Hash,
    Minus,
    Star,
    Operator,
    Error,
}

impl Tk {
    /// Whether this token opens a bracket pair.
    pub fn is_open_bracket(self) -> bool {
        matches!(self, Tk::OpenParen | Tk::OpenBracket | Tk::OpenBrace)
    }

    /// The number of `>` characters the token stands for in a type argument list.
    pub fn gt_count(self) -> i32 {
        match self {
            Tk::Gt | Tk::GtEq => 1,
            Tk::GtGt | Tk::GtGtEq => 2,
            Tk::GtGtGt | Tk::GtGtGtEq => 3,
            _ => 0,
        }
    }
}

/// The tokens of a source text.
pub struct TokenStream<'a> {
    pub source: &'a str,
    pub kinds: Vec<Tk>,
    pub starts: Vec<u32>,
    pub ends: Vec<u32>,
    /// The index of the matching bracket, or `NO_MATCH`.
    pub matches: Vec<u32>,
    pub eof_index: usize,
    pub errors: Vec<ScanError>,
}

/// The value of [`TokenStream::matches`] for a bracket without a partner.
pub const NO_MATCH: u32 = u32::MAX;

impl<'a> TokenStream<'a> {
    /// The text of token `i`.
    pub fn lexeme(&self, i: usize) -> &'a str {
        &self.source[self.starts[i] as usize..self.ends[i] as usize]
    }

    /// The source text of the tokens `from..to`.
    pub fn text(&self, from: usize, to: usize) -> &'a str {
        if to <= from {
            ""
        } else {
            &self.source[self.starts[from] as usize..self.ends[to - 1] as usize]
        }
    }

    /// Whether token `i` is the identifier `word`.
    pub fn is_word(&self, i: usize, word: &str) -> bool {
        self.kinds[i] == Tk::Identifier && self.lexeme(i) == word
    }
}

pub(crate) fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'$'
}

pub(crate) fn is_ident_part(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$'
}

struct Lexer<'a> {
    src: &'a [u8],
    out: TokenStream<'a>,
    stack: Vec<usize>,
}

/// Splits `source` into tokens.
pub fn tokenize(source: &str) -> TokenStream<'_> {
    let cap = source.len() / 5 + 16;
    let mut lexer = Lexer {
        src: source.as_bytes(),
        out: TokenStream {
            source,
            kinds: Vec::with_capacity(cap),
            starts: Vec::with_capacity(cap),
            ends: Vec::with_capacity(cap),
            matches: Vec::with_capacity(cap),
            eof_index: 0,
            errors: Vec::new(),
        },
        stack: Vec::new(),
    };
    lexer.run();
    lexer.out
}

impl Lexer<'_> {
    fn at(&self, p: usize) -> u8 {
        self.src.get(p).copied().unwrap_or(0)
    }

    fn add(&mut self, kind: Tk, start: usize, end: usize) {
        self.out.kinds.push(kind);
        self.out.starts.push(start as u32);
        self.out.ends.push(end as u32);
        self.out.matches.push(NO_MATCH);
    }

    fn error(&mut self, message: String, start: usize, end: usize) {
        self.out.errors.push(ScanError {
            message,
            offset: start,
            end,
        });
    }

    fn open(&mut self, kind: Tk, pos: usize) {
        self.stack.push(self.out.kinds.len());
        self.add(kind, pos, pos + 1);
    }

    fn close(&mut self, kind: Tk, open_kind: Tk, pos: usize) {
        let idx = self.out.kinds.len();
        self.add(kind, pos, pos + 1);
        let Some(s) = self
            .stack
            .iter()
            .rposition(|&o| self.out.kinds[o] == open_kind)
        else {
            self.error("Unmatched bracket".into(), pos, pos + 1);
            return;
        };
        for k in (s + 1..self.stack.len()).rev() {
            let o = self.out.starts[self.stack[k]] as usize;
            self.error("Unmatched bracket".into(), o, o + 1);
        }
        let open = self.stack[s];
        self.stack.truncate(s);
        self.out.matches[open] = idx as u32;
        self.out.matches[idx] = open as u32;
    }

    fn run(&mut self) {
        let len = self.src.len();
        let mut pos = 0;
        if self.src.starts_with(b"#!") {
            while pos < len && self.src[pos] != b'\n' {
                pos += 1;
            }
        }
        if pos == 0 && self.src.starts_with("\u{feff}".as_bytes()) {
            pos = 3;
        }
        loop {
            while pos < len {
                let c = self.src[pos];
                if matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c) {
                    pos += 1;
                } else if c == b'/' && self.at(pos + 1) == b'/' {
                    pos += 2;
                    while pos < len && !matches!(self.src[pos], b'\n' | b'\r') {
                        pos += 1;
                    }
                } else if c == b'/' && self.at(pos + 1) == b'*' {
                    pos = self.skip_block_comment(pos);
                } else {
                    break;
                }
            }
            if pos >= len {
                break;
            }
            pos = self.token(pos);
        }
        self.out.eof_index = self.out.kinds.len();
        for _ in 0..9 {
            self.add(Tk::Eof, len, len);
        }
        while let Some(open) = self.stack.pop() {
            let o = self.out.starts[open] as usize;
            self.error("Unmatched bracket".into(), o, o + 1);
        }
    }

    fn op(&mut self, kind: Tk, pos: usize, n: usize) -> usize {
        self.add(kind, pos, pos + n);
        pos + n
    }

    fn token(&mut self, start: usize) -> usize {
        let c = self.src[start];
        let mut pos = start;
        if is_ident_start(c) {
            while pos < self.src.len() && is_ident_part(self.src[pos]) {
                pos += 1;
            }
            if c == b'r' && pos == start + 1 && matches!(self.at(pos), b'\'' | b'"') {
                pos = scan_string_literal(self.src, pos, true, &mut self.out.errors);
                self.add(Tk::String, start, pos);
                return pos;
            }
            self.add(Tk::Identifier, start, pos);
            return pos;
        }
        if c.is_ascii_digit() || (c == b'.' && self.at(pos + 1).is_ascii_digit()) {
            pos = self.scan_number(pos);
            self.add(Tk::Number, start, pos);
            return pos;
        }
        let (c1, c2) = (self.at(pos + 1), self.at(pos + 2));
        match c {
            b'\'' | b'"' => {
                pos = scan_string_literal(self.src, pos, false, &mut self.out.errors);
                self.add(Tk::String, start, pos);
                pos
            }
            b'(' => {
                self.open(Tk::OpenParen, pos);
                pos + 1
            }
            b'[' => {
                self.open(Tk::OpenBracket, pos);
                pos + 1
            }
            b'{' => {
                self.open(Tk::OpenBrace, pos);
                pos + 1
            }
            b')' => {
                self.close(Tk::CloseParen, Tk::OpenParen, pos);
                pos + 1
            }
            b']' => {
                self.close(Tk::CloseBracket, Tk::OpenBracket, pos);
                pos + 1
            }
            b'}' => {
                self.close(Tk::CloseBrace, Tk::OpenBrace, pos);
                pos + 1
            }
            b';' => self.op(Tk::Semicolon, pos, 1),
            b',' => self.op(Tk::Comma, pos, 1),
            b':' => self.op(Tk::Colon, pos, 1),
            b'@' => self.op(Tk::At, pos, 1),
            b'#' => self.op(Tk::Hash, pos, 1),
            b'.' => match (c1, c2, self.at(pos + 3)) {
                (b'.', b'.', b'?') => self.op(Tk::EllipsisQuestion, pos, 4),
                (b'.', b'.', _) => self.op(Tk::Ellipsis, pos, 3),
                (b'.', _, _) => self.op(Tk::DotDot, pos, 2),
                _ => self.op(Tk::Dot, pos, 1),
            },
            b'?' => match (c1, c2) {
                (b'.', b'.') => self.op(Tk::QuestionDotDot, pos, 3),
                (b'.', _) => self.op(Tk::QuestionDot, pos, 2),
                (b'?', b'=') => self.op(Tk::Operator, pos, 3),
                (b'?', _) => self.op(Tk::QuestionQuestion, pos, 2),
                _ => self.op(Tk::Question, pos, 1),
            },
            b'=' => match c1 {
                b'>' => self.op(Tk::Arrow, pos, 2),
                b'=' => self.op(Tk::Operator, pos, 2),
                _ => self.op(Tk::Eq, pos, 1),
            },
            b'<' => match c1 {
                b'=' => self.op(Tk::Operator, pos, 2),
                b'<' => self.op(Tk::Operator, pos, if c2 == b'=' { 3 } else { 2 }),
                _ => self.op(Tk::Lt, pos, 1),
            },
            b'>' => {
                let mut n = 1;
                while n < 3 && self.at(pos + n) == b'>' {
                    n += 1;
                }
                let has_eq = self.at(pos + n) == b'=';
                let kind = match (n, has_eq) {
                    (1, false) => Tk::Gt,
                    (1, true) => Tk::GtEq,
                    (2, false) => Tk::GtGt,
                    (2, true) => Tk::GtGtEq,
                    (_, false) => Tk::GtGtGt,
                    (_, true) => Tk::GtGtGtEq,
                };
                self.op(kind, pos, n + usize::from(has_eq))
            }
            b'-' if c1 == b'-' || c1 == b'=' => self.op(Tk::Operator, pos, 2),
            b'-' => self.op(Tk::Minus, pos, 1),
            b'*' if c1 == b'=' => self.op(Tk::Operator, pos, 2),
            b'*' => self.op(Tk::Star, pos, 1),
            b'+' => self.op(
                Tk::Operator,
                pos,
                if c1 == b'+' || c1 == b'=' { 2 } else { 1 },
            ),
            b'/' | b'%' | b'^' | b'!' => self.op(Tk::Operator, pos, if c1 == b'=' { 2 } else { 1 }),
            b'~' if c1 == b'/' => self.op(Tk::Operator, pos, if c2 == b'=' { 3 } else { 2 }),
            b'~' => self.op(Tk::Operator, pos, 1),
            b'&' | b'|' => {
                let n = if c1 == c {
                    if c2 == b'=' { 3 } else { 2 }
                } else if c1 == b'=' {
                    2
                } else {
                    1
                };
                self.op(Tk::Operator, pos, n)
            }
            _ => {
                let mut e = pos + 1;
                while e < self.src.len() && (self.src[e] & 0xC0) == 0x80 {
                    e += 1;
                }
                self.error("Unexpected character".into(), pos, e);
                self.add(Tk::Error, pos, e);
                e
            }
        }
    }

    fn skip_block_comment(&mut self, start: usize) -> usize {
        match block_comment_end(self.src, start) {
            Some(e) => e,
            None => {
                self.error("Unterminated block comment".into(), start, self.src.len());
                self.src.len()
            }
        }
    }

    fn scan_number(&self, mut pos: usize) -> usize {
        if self.src[pos] == b'0' && self.at(pos + 1) | 0x20 == b'x' {
            pos += 2;
            while self.at(pos) == b'_' || self.at(pos).is_ascii_hexdigit() {
                pos += 1;
            }
            return pos;
        }
        pos = self.digits(pos);
        if self.at(pos) == b'.' && self.at(pos + 1).is_ascii_digit() {
            pos = self.digits(pos + 1);
        }
        if self.at(pos) | 0x20 == b'e' {
            let mut p = pos + 1;
            if matches!(self.at(p), b'+' | b'-') {
                p += 1;
            }
            if self.at(p).is_ascii_digit() {
                pos = self.digits(p);
            }
        }
        pos
    }

    fn digits(&self, mut pos: usize) -> usize {
        loop {
            let c = self.at(pos);
            if c.is_ascii_digit() {
                pos += 1;
            } else if c == b'_' {
                let mut p = pos + 1;
                while self.at(p) == b'_' {
                    p += 1;
                }
                if !self.at(p).is_ascii_digit() {
                    return pos;
                }
                pos = p;
            } else {
                return pos;
            }
        }
    }
}

/// The end of the (nestable) block comment starting at `start`.
fn block_comment_end(src: &[u8], start: usize) -> Option<usize> {
    let mut depth = 1;
    let mut pos = start + 2;
    while pos < src.len() {
        if src[pos..].starts_with(b"*/") {
            pos += 2;
            depth -= 1;
            if depth == 0 {
                return Some(pos);
            }
        } else if src[pos..].starts_with(b"/*") {
            pos += 2;
            depth += 1;
        } else {
            pos += 1;
        }
    }
    None
}

/// Returns the end of the string literal whose opening quote is at `pos`.
pub(crate) fn scan_string_literal(
    src: &[u8],
    mut pos: usize,
    raw: bool,
    errors: &mut Vec<ScanError>,
) -> usize {
    let len = src.len();
    let start = if raw { pos - 1 } else { pos };
    let q = src[pos];
    let triple = pos + 2 < len && src[pos + 1] == q && src[pos + 2] == q;
    pos += if triple { 3 } else { 1 };
    while pos < len {
        let c = src[pos];
        if c == q {
            if !triple {
                return pos + 1;
            }
            if pos + 2 < len && src[pos + 1] == q && src[pos + 2] == q {
                return pos + 3;
            }
            pos += 1;
        } else if !triple && (c == b'\n' || c == b'\r') {
            errors.push(ScanError {
                message: "Unterminated string literal".into(),
                offset: start,
                end: pos,
            });
            return pos;
        } else if c == b'\\' && !raw {
            pos += 2;
        } else if c == b'$' && !raw {
            pos = skip_interpolation(src, pos, errors);
        } else {
            pos += 1;
        }
    }
    errors.push(ScanError {
        message: "Unterminated string literal".into(),
        offset: start,
        end: len,
    });
    len
}

fn skip_interpolation(src: &[u8], pos: usize, errors: &mut Vec<ScanError>) -> usize {
    let next = src.get(pos + 1).copied().unwrap_or(0);
    if next == b'{' {
        return skip_brace_expression(src, pos + 2, errors);
    }
    if next != b'$' && is_ident_start(next) {
        let mut p = pos + 2;
        while p < src.len() && src[p] != b'$' && is_ident_part(src[p]) {
            p += 1;
        }
        return p;
    }
    pos + 1
}

/// Returns the end of the `${...}` whose body starts at `pos`.
pub(crate) fn skip_brace_expression(
    src: &[u8],
    mut pos: usize,
    errors: &mut Vec<ScanError>,
) -> usize {
    let len = src.len();
    let start = pos;
    let mut depth = 1;
    while pos < len {
        let c = src[pos];
        match c {
            b'{' => {
                depth += 1;
                pos += 1;
            }
            b'}' => {
                pos += 1;
                depth -= 1;
                if depth == 0 {
                    return pos;
                }
            }
            b'\'' | b'"' => pos = scan_string_literal(src, pos, false, errors),
            b'/' if src.get(pos + 1) == Some(&b'/') => {
                while pos < len && !matches!(src[pos], b'\n' | b'\r') {
                    pos += 1;
                }
            }
            b'/' if src.get(pos + 1) == Some(&b'*') => {
                pos = block_comment_end(src, pos).unwrap_or(len)
            }
            _ if is_ident_start(c) => {
                let s = pos;
                while pos < len && is_ident_part(src[pos]) {
                    pos += 1;
                }
                if c == b'r' && pos == s + 1 && pos < len && matches!(src[pos], b'\'' | b'"') {
                    pos = scan_string_literal(src, pos, true, errors);
                }
            }
            _ => pos += 1,
        }
    }
    errors.push(ScanError {
        message: "Unterminated string interpolation".into(),
        offset: start - 2,
        end: len,
    });
    len
}
