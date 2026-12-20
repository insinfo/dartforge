//! Tokens of template expressions.

/// The kind of a [`Token`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Character,
    Identifier,
    Keyword,
    Str,
    TemplatePart,
    TemplateEnd,
    Operator,
    Number,
    RegExpBody,
    RegExpFlags,
}

/// A token. `text` is the decoded value of strings and the printed value of numbers.
#[derive(Clone, Debug)]
pub struct Token {
    pub kind: Kind,
    pub text: String,
    /// Where the token starts in the input.
    pub start: usize,
    pub end: usize,
}

impl Token {
    /// Whether this is the punctuation `c`.
    pub fn is_char(&self, c: &str) -> bool {
        self.kind == Kind::Character && self.text == c
    }

    /// Whether this is the operator `op`.
    pub fn is_op(&self, op: &str) -> bool {
        self.kind == Kind::Operator && self.text == op
    }

    /// Whether this is the keyword `k`.
    pub fn is_keyword(&self, k: &str) -> bool {
        self.kind == Kind::Keyword && self.text == k
    }
}

const KEYWORDS: [&str; 14] = [
    "var",
    "let",
    "as",
    "null",
    "undefined",
    "true",
    "false",
    "if",
    "else",
    "this",
    "typeof",
    "void",
    "in",
    "instanceof",
];

struct Scanner<'a> {
    input: &'a str,
    b: &'a [u8],
    i: usize,
    /// Whether each open brace started a template interpolation.
    braces: Vec<bool>,
    tokens: Vec<Token>,
}

/// Splits an expression into tokens.
///
/// # Errors
///
/// Returns the message of the first invalid token.
pub fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut s = Scanner {
        input,
        b: input.as_bytes(),
        i: 0,
        braces: Vec::new(),
        tokens: Vec::new(),
    };
    while s.token()? {}
    Ok(s.tokens)
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'$'
}

fn is_ident_part(c: u8) -> bool {
    is_ident_start(c) || c.is_ascii_digit()
}

impl Scanner<'_> {
    /// The byte at the cursor, 0 at the end.
    fn peek(&self) -> u8 {
        self.b.get(self.i).copied().unwrap_or(0)
    }

    fn at_end(&self) -> bool {
        self.i >= self.b.len()
    }

    fn push(&mut self, kind: Kind, start: usize, text: impl Into<String>) {
        self.tokens.push(Token {
            kind,
            text: text.into(),
            start,
            end: self.i,
        });
    }

    fn error<T>(&self, message: &str) -> Result<T, String> {
        Err(format!(
            "Lexer Error: {message} in expression [{}]",
            self.input
        ))
    }

    /// Takes `c` when it is next.
    fn eat(&mut self, c: u8) -> bool {
        let found = !self.at_end() && self.peek() == c;
        self.i += usize::from(found);
        found
    }

    fn operator(&mut self, start: usize) {
        self.push(Kind::Operator, start, &self.input[start..self.i]);
    }

    fn token(&mut self) -> Result<bool, String> {
        while !self.at_end() && (self.peek() <= b' ' || self.input[self.i..].starts_with('\u{a0}'))
        {
            self.i += if self.peek() <= b' ' { 1 } else { 2 };
            while !self.input.is_char_boundary(self.i) {
                self.i += 1;
            }
        }
        if self.at_end() {
            return Ok(false);
        }
        let start = self.i;
        let c = self.peek();
        if is_ident_start(c) {
            while is_ident_part(self.peek()) {
                self.i += 1;
            }
            let word = &self.input[start..self.i];
            let kind = if KEYWORDS.contains(&word) {
                Kind::Keyword
            } else {
                Kind::Identifier
            };
            self.push(kind, start, word);
            return Ok(true);
        }
        if c.is_ascii_digit()
            || (c == b'.' && self.b.get(self.i + 1).is_some_and(u8::is_ascii_digit))
        {
            self.number(start)?;
            return Ok(true);
        }
        match c {
            b'\'' | b'"' => return self.string(start, c).map(|()| true),
            b'`' => {
                self.i += 1;
                return self.template_part(start).map(|()| true);
            }
            b'/' if self.starts_regexp() => return self.regexp(start).map(|()| true),
            _ => {}
        }
        self.i += 1;
        match c {
            b'.' => {
                if !self.eat(b'.') {
                    self.push(Kind::Character, start, ".");
                } else if self.eat(b'.') {
                    self.operator(start);
                } else {
                    return self.error("Unexpected character [.]");
                }
            }
            b'(' | b')' | b'[' | b']' | b',' | b':' | b';' | b'{' => {
                if c == b'{' {
                    self.braces.push(false);
                }
                self.push(Kind::Character, start, (c as char).to_string());
            }
            b'}' => {
                self.push(Kind::Character, start, "}");
                if self.braces.pop() == Some(true) {
                    self.template_part(self.i)?;
                }
            }
            b'+' | b'-' => {
                if !self.eat(c) {
                    self.eat(b'=');
                }
                self.operator(start);
            }
            b'/' | b'%' | b'<' | b'>' => {
                self.eat(b'=');
                self.operator(start);
            }
            b'^' => self.operator(start),
            b'*' => {
                self.eat(b'*');
                self.eat(b'=');
                self.operator(start);
            }
            b'?' => {
                if self.eat(b'?') {
                    self.eat(b'=');
                } else {
                    self.eat(b'.');
                }
                self.operator(start);
            }
            b'!' => {
                self.eat(b'=');
                self.eat(b'=');
                self.operator(start);
            }
            b'=' => {
                if self.eat(b'=') {
                    self.eat(b'=');
                } else {
                    self.eat(b'>');
                }
                self.operator(start);
            }
            b'&' | b'|' => {
                self.eat(c);
                self.eat(b'=');
                self.operator(start);
            }
            _ => {
                return self.error(&format!(
                    "Unexpected character [{}]",
                    self.input[start..].chars().next().unwrap_or(' ')
                ));
            }
        }
        Ok(true)
    }

    fn number(&mut self, start: usize) -> Result<(), String> {
        let mut simple = self.peek() != b'.';
        self.i += 1;
        loop {
            let c = self.peek();
            if c == b'_' {
                let digit = |i: usize| self.b.get(i).is_some_and(u8::is_ascii_digit);
                if !digit(self.i - 1) || !digit(self.i + 1) {
                    return self.error("Invalid numeric separator");
                }
            } else if c == b'.' {
                simple = false;
            } else if c == b'e' || c == b'E' {
                self.i += 1;
                if matches!(self.peek(), b'+' | b'-') {
                    self.i += 1;
                }
                if !self.peek().is_ascii_digit() {
                    return self.error("Invalid exponent");
                }
                simple = false;
            } else if !c.is_ascii_digit() {
                break;
            }
            self.i += 1;
        }
        let text = self.input[start..self.i].replace('_', "");
        let value = match text.parse::<i64>() {
            Ok(v) if simple => v.to_string(),
            _ => match text.parse::<f64>() {
                Ok(v) => dart_double(v),
                // `1.2.3` and the like: the official lexer reads a prefix.
                Err(_) => return self.error("Unsupported number"),
            },
        };
        self.push(Kind::Number, start, value);
        Ok(())
    }

    /// Reads an escape at a backslash into `out`.
    fn escape(&mut self, out: &mut String) -> Result<(), String> {
        self.i += 1;
        let c = self.peek();
        if c == b'u' {
            let hex = self.input.get(self.i + 1..self.i + 5).unwrap_or("");
            let code = u32::from_str_radix(hex, 16)
                .ok()
                .filter(|_| hex.len() == 4 && !hex.starts_with('+'));
            // A lone surrogate has no UTF-8 form.
            let Some(ch) = code.and_then(char::from_u32) else {
                return self.error("Invalid unicode escape");
            };
            out.push(ch);
            self.i += 5;
            return Ok(());
        }
        let Some(ch) = self.input[self.i.min(self.b.len())..].chars().next() else {
            return self.error("Unterminated quote");
        };
        out.push(match ch {
            'n' => '\n',
            'f' => '\u{c}',
            'r' => '\r',
            't' => '\t',
            'v' => '\u{b}',
            c => c,
        });
        self.i += ch.len_utf8();
        Ok(())
    }

    fn string(&mut self, start: usize, quote: u8) -> Result<(), String> {
        self.i += 1;
        let mut out = String::new();
        let mut marker = self.i;
        while self.peek() != quote {
            if self.at_end() {
                return self.error("Unterminated quote");
            }
            if self.peek() == b'\\' {
                out.push_str(&self.input[marker..self.i]);
                self.escape(&mut out)?;
                marker = self.i;
            } else {
                self.i += 1;
            }
        }
        out.push_str(&self.input[marker..self.i]);
        self.i += 1;
        self.push(Kind::Str, start, out);
        Ok(())
    }

    fn template_part(&mut self, start: usize) -> Result<(), String> {
        let mut out = String::new();
        let mut marker = self.i;
        while self.peek() != b'`' {
            if self.at_end() {
                return self.error("Unterminated template literal");
            }
            match self.peek() {
                b'\\' => {
                    out.push_str(&self.input[marker..self.i]);
                    self.escape(&mut out)?;
                    marker = self.i;
                }
                b'$' if self.b.get(self.i + 1) == Some(&b'{') => {
                    out.push_str(&self.input[marker..self.i]);
                    self.braces.push(true);
                    self.push(Kind::TemplatePart, start, out);
                    let dollar = self.i;
                    self.i += 2;
                    self.operator(dollar);
                    return Ok(());
                }
                _ => self.i += 1,
            }
        }
        out.push_str(&self.input[marker..self.i]);
        self.i += 1;
        self.push(Kind::TemplateEnd, start, out);
        Ok(())
    }

    fn starts_regexp(&self) -> bool {
        let Some(prev) = self.tokens.last() else {
            return true;
        };
        if prev.is_op("!") {
            let before = self.tokens.len().checked_sub(2).map(|i| &self.tokens[i]);
            return before
                .is_none_or(|t| t.kind != Kind::Identifier && !t.is_char(")") && !t.is_char("]"));
        }
        prev.kind == Kind::Operator || ["(", "[", ",", ":"].iter().any(|c| prev.is_char(c))
    }

    fn regexp(&mut self, start: usize) -> Result<(), String> {
        self.i += 1;
        let body = self.i;
        let (mut escaped, mut class) = (false, false);
        loop {
            if self.at_end() {
                return self.error("Unterminated regular expression");
            }
            let c = self.peek();
            if escaped {
                escaped = false;
            } else {
                match c {
                    b'\\' => escaped = true,
                    b'[' => class = true,
                    b']' => class = false,
                    b'/' if !class => break,
                    _ => {}
                }
            }
            self.i += 1;
        }
        let text = &self.input[body..self.i];
        self.i += 1;
        self.push(Kind::RegExpBody, start, text);
        let flags = self.i;
        while self.peek().is_ascii_alphabetic() {
            self.i += 1;
        }
        if self.i > flags {
            self.push(Kind::RegExpFlags, flags, &self.input[flags..self.i]);
        }
        Ok(())
    }
}

/// Prints a double as Dart does.
pub fn dart_double(v: f64) -> String {
    if v.is_infinite() {
        return if v > 0.0 {
            "double.infinity"
        } else {
            "double.negativeInfinity"
        }
        .to_string();
    }
    let scientific = format!("{v:e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let e: i32 = exponent.parse().unwrap_or(0);
    if v != 0.0 && !(-6..21).contains(&e) {
        return format!("{mantissa}e{}{}", if e > 0 { "+" } else { "-" }, e.abs());
    }
    let plain = format!("{v}");
    if plain.contains('.') {
        plain
    } else {
        format!("{plain}.0")
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, dart_double, tokenize};

    #[test]
    fn prints_doubles_like_dart() {
        assert_eq!(dart_double(1.5), "1.5");
        assert_eq!(dart_double(1000.0), "1000.0");
        assert_eq!(dart_double(1e21), "1e+21");
        assert_eq!(dart_double(1.5e-7), "1.5e-7");
        assert_eq!(dart_double(0.000_001), "0.000001");
    }

    #[test]
    fn reads_strings_templates_and_regular_expressions() {
        let t = tokenize(r"a('x\n') + `p${b}q` / 2 == /[/]x/gi").expect("valid");
        let kinds: Vec<Kind> = t.iter().map(|t| t.kind).collect();
        assert_eq!(t[2].text, "x\n");
        assert!(kinds.contains(&Kind::TemplatePart) && kinds.contains(&Kind::TemplateEnd));
        assert_eq!(t[t.len() - 2].text, "[/]x");
        assert_eq!(t[t.len() - 1].text, "gi");
    }
}
