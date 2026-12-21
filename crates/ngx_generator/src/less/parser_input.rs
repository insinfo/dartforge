//! The input of the parser (port of `parser/parser_input.dart`).
//!
//! Upstream matches regular expressions against the rest of the input; the
//! port scans its characters from [`ParserInput::i`] and calls
//! [`ParserInput::advance`] where upstream skips the match, so that white
//! space and comments are absorbed, and the furthest position (that of the
//! errors) moves, at the same points. Positions are byte offsets.

use super::error::LessError;

/// What [`ParserInput::at`] returns inside a character (a UTF-8 continuation
/// byte): no character class has it.
pub(crate) const INSIDE: i32 = 0x11_0000;

#[derive(Clone, Debug)]
pub(crate) struct CommentToken {
    pub index: usize,
    pub text: String,
    pub is_line_comment: bool,
}

/// A part of the text of [`ParserInput::parse_until`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Group {
    Text(String),
    Quoted { quote: String, text: String },
}

pub(crate) enum RawText {
    Found {
        groups: Vec<Group>,
        bare_variable_index: Option<usize>,
    },
    Missing(String),
}

pub(crate) struct ParserInput {
    pub text: String,
    pub i: usize,
    pub finished: bool,
    pub auto_comment_absorb: bool,
    pub comment_store: Vec<CommentToken>,
    save_stack: Vec<usize>,
    furthest: usize,
    furthest_possible_error_message: Option<String>,
}

/// The end of a parse: see [`ParserInput::end`].
pub(crate) struct End {
    pub is_finished: bool,
    pub furthest: usize,
    pub possible_error_message: Option<String>,
    pub furthest_reached_end: bool,
    pub furthest_char: String,
}

impl ParserInput {
    pub(crate) fn new(text: String) -> ParserInput {
        let mut input = ParserInput {
            text,
            i: 0,
            finished: false,
            auto_comment_absorb: true,
            comment_store: Vec::new(),
            save_stack: Vec::new(),
            furthest: 0,
            furthest_possible_error_message: None,
        };
        input.advance(0);
        input
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.text.len()
    }

    /// The character at `position` (a byte for ASCII), -1 out of the text and
    /// [`INSIDE`] in the middle of a character.
    #[inline]
    pub(crate) fn at(&self, position: usize) -> i32 {
        let b = self.text.as_bytes();
        if position >= b.len() {
            return -1;
        }
        let c = b[position];
        if c < 0x80 {
            return c as i32;
        }
        if c < 0xC0 {
            return INSIDE;
        }
        self.text[position..]
            .chars()
            .next()
            .map_or(INSIDE, |c| c as i32)
    }

    /// `at` of a position before the current one (`i + offset` with a
    /// negative offset).
    #[inline]
    pub(crate) fn at_back(&self, back: usize) -> i32 {
        if back > self.i {
            -1
        } else {
            self.at(self.i - back)
        }
    }

    /// The character that ends at `position` (`at(position - 1)` in code
    /// units), -1 at the start.
    pub(crate) fn char_before(&self, position: usize) -> i32 {
        if position == 0 || position > self.text.len() {
            return if position == 0 {
                -1
            } else {
                self.at(position - 1)
            };
        }
        self.text[..position]
            .chars()
            .next_back()
            .map_or(-1, |c| c as i32)
    }

    /// The position after the character at `position`.
    #[inline]
    pub(crate) fn step(&self, position: usize) -> usize {
        let b = self.text.as_bytes();
        if position >= b.len() || b[position] < 0x80 {
            return position + 1;
        }
        position
            + self.text[position..]
                .chars()
                .next()
                .map_or(1, char::len_utf8)
    }

    pub(crate) fn advance(&mut self, length: usize) {
        let end = self.text.len();
        let mut i = self.i + length;
        let bytes = self.text.as_bytes();
        while i < end {
            match bytes[i] {
                b' ' | b'\n' | b'\t' | b'\r' => {}
                b'/' if self.auto_comment_absorb => {
                    let next = if i + 1 < end { bytes[i + 1] } else { 0 };
                    if next == b'/' {
                        let new_line = self.text[i + 2..].find('\n').map_or(end, |p| p + i + 2);
                        self.comment_store.push(CommentToken {
                            index: i,
                            text: self.text[i..new_line].to_string(),
                            is_line_comment: true,
                        });
                        // As upstream, the line feed (or the end) is skipped too.
                        i = new_line;
                    } else if next == b'*'
                        && let Some(p) = self.text[i + 2..].find("*/")
                    {
                        let close = p + i + 2;
                        self.comment_store.push(CommentToken {
                            index: i,
                            text: self.text[i..close + 2].to_string(),
                            is_line_comment: false,
                        });
                        i = close + 1;
                    } else {
                        break;
                    }
                }
                _ => break,
            }
            i += 1;
        }
        self.i = i;
        if i >= end {
            self.finished = true;
        }
    }

    pub(crate) fn save(&mut self) {
        self.save_stack.push(self.i);
    }

    pub(crate) fn restore(&mut self, possible_error_message: Option<&str>) -> super::R<()> {
        if self.i > self.furthest
            || (self.i == self.furthest
                && possible_error_message.is_some()
                && self.furthest_possible_error_message.is_none())
        {
            self.furthest = self.i;
            self.furthest_possible_error_message = possible_error_message.map(str::to_string);
        }
        match self.save_stack.pop() {
            Some(i) => {
                self.i = i;
                Ok(())
            }
            None => Err(
                LessError::new("Cannot read properties of undefined (reading 'current')").into(),
            ),
        }
    }

    pub(crate) fn forget(&mut self) {
        self.save_stack.pop();
    }

    /// Whether the character at `i - back` is white space.
    pub(crate) fn is_whitespace_back(&self, back: usize) -> bool {
        matches!(self.at_back(back), 0x20 | 0x0D | 0x09 | 0x0A)
    }

    pub(crate) fn is_whitespace(&self) -> bool {
        matches!(self.at(self.i), 0x20 | 0x0D | 0x09 | 0x0A)
    }

    /// The text from `i` to `end`, which is skipped.
    pub(crate) fn take(&mut self, end: usize) -> String {
        let text = self.text.get(self.i..end).unwrap_or("").to_string();
        self.advance(end - self.i);
        text
    }

    pub(crate) fn char(&mut self, c: u8) -> bool {
        if self.at(self.i) != c as i32 {
            return false;
        }
        self.advance(1);
        true
    }

    pub(crate) fn peek_char(&self, c: u8) -> bool {
        self.at(self.i) == c as i32
    }

    pub(crate) fn peek(&self, token: &str) -> bool {
        self.i <= self.text.len() && self.text[self.i..].starts_with(token)
    }

    pub(crate) fn str(&mut self, token: &str) -> bool {
        if !self.peek(token) {
            return false;
        }
        self.advance(token.len());
        true
    }

    pub(crate) fn quoted_end(&self, start: usize) -> Option<usize> {
        let b = self.text.as_bytes();
        let quote = *b.get(start)?;
        if quote != b'\'' && quote != b'"' {
            return None;
        }
        let mut i = start + 1;
        while i < b.len() {
            let c = b[i];
            if c == b'\\' {
                i += 1;
            } else if c == quote {
                return Some(i + 1);
            }
            i += 1;
        }
        None
    }

    pub(crate) fn quoted(&mut self) -> Option<String> {
        let end = self.quoted_end(self.i)?;
        Some(self.take(end))
    }

    pub(crate) fn parse_until(
        &mut self,
        is_end: &dyn Fn(i32) -> bool,
        detect_bare_variable: bool,
    ) -> Option<RawText> {
        let mut in_comment = false;
        let mut block_depth = 0i64;
        let mut paren_depth = 0i64;
        let mut bare_variable: Option<usize> = None;
        let mut block_stack: Vec<u8> = Vec::new();
        let mut groups: Vec<Group> = Vec::new();
        let start = self.i;
        let mut last = start;
        let len = self.text.len();
        let mut i = start;
        while i <= len {
            let c = self.at(i);
            if block_depth == 0 && c != -1 && is_end(c) {
                groups.push(Group::Text(if i > last {
                    self.text[last..i].to_string()
                } else {
                    " ".into()
                }));
                self.advance(i - start);
                return Some(RawText::Found {
                    groups,
                    bare_variable_index: bare_variable,
                });
            }
            if in_comment {
                if c == 0x2A && self.at(i + 1) == 0x2F {
                    i += 1;
                    block_depth -= 1;
                    in_comment = false;
                }
                i += 1;
                continue;
            }
            if detect_bare_variable
                && bare_variable.is_none()
                && c == 0x40
                && paren_depth == 0
                && super::js::is_name_char(self.at(i + 1))
            {
                // A bare `@ident` (not `@{interpolation}`) outside any `(...)`.
                bare_variable = Some(i);
            }
            match c {
                0x5C => {
                    i += 1;
                    let end = if i < len { self.step(i).min(len) } else { len };
                    groups.push(Group::Text(if last < end {
                        self.text[last..end].to_string()
                    } else {
                        String::new()
                    }));
                    last = end;
                    i = end.max(i + 1) - 1;
                }
                0x2F => {
                    if self.at(i + 1) == 0x2A {
                        i += 1;
                        in_comment = true;
                        block_depth += 1;
                    }
                }
                0x27 | 0x22 => {
                    let Some(end) = self.quoted_end(i) else {
                        self.advance(i - start);
                        return Some(RawText::Missing(char::from(c as u8).to_string()));
                    };
                    groups.push(Group::Text(self.text[last..i].to_string()));
                    groups.push(Group::Quoted {
                        quote: char::from(c as u8).to_string(),
                        text: self.text[i..end].to_string(),
                    });
                    i = end - 1;
                    last = end;
                }
                0x7B => {
                    block_stack.push(b'}');
                    block_depth += 1;
                }
                0x28 => {
                    block_stack.push(b')');
                    block_depth += 1;
                    paren_depth += 1;
                }
                0x5B => {
                    block_stack.push(b']');
                    block_depth += 1;
                }
                0x7D | 0x29 | 0x5D => {
                    let expected = block_stack.pop();
                    if Some(c as u8) != expected {
                        // move the parser to the error and return expected
                        self.advance(i - start);
                        return expected.map(|e| RawText::Missing(char::from(e).to_string()));
                    }
                    block_depth -= 1;
                    if c == 0x29 && paren_depth > 0 {
                        paren_depth -= 1;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        None
    }

    pub(crate) fn current_char(&self) -> String {
        if self.i < self.text.len() {
            self.text[self.i..]
                .chars()
                .next()
                .map(|c| c.to_string())
                .unwrap_or_default()
        } else {
            String::new()
        }
    }

    pub(crate) fn peek_not_numeric(&self) -> bool {
        let c = self.at(self.i);
        // Is the first char of the dimension 0-9, '.', '+' or '-'
        c != -1 && (!(0x2B..=0x39).contains(&c) || c == 0x2F || c == 0x2C)
    }

    pub(crate) fn end(&mut self) -> End {
        let is_finished = self.i >= self.text.len();
        let mut message = None;
        if self.i < self.furthest {
            message = self.furthest_possible_error_message.clone();
            self.i = self.furthest;
        }
        // `i >= text.length - 1` in code units.
        let len = self.text.len();
        let furthest_reached_end = match self.text.chars().next_back() {
            None => true,
            Some(last) if last.len_utf16() == 2 => self.i >= len,
            Some(last) => self.i + last.len_utf8() >= len,
        };
        End {
            is_finished,
            furthest: self.i,
            possible_error_message: message,
            furthest_reached_end,
            furthest_char: self.current_char(),
        }
    }
}
