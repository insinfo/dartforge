//! Indented output and Dart string literals.

use std::fmt::Write as _;

/// Text with a current indentation.
#[derive(Default)]
pub struct CodeWriter {
    out: String,
    level: usize,
}

impl CodeWriter {
    /// Writes an indented line.
    pub fn line(&mut self, text: impl AsRef<str>) {
        let text = text.as_ref();
        if !text.is_empty() {
            for _ in 0..self.level {
                self.out.push_str("  ");
            }
            self.out.push_str(text);
        }
        self.out.push('\n');
    }

    /// Writes an empty line.
    pub fn blank(&mut self) {
        self.out.push('\n');
    }

    /// Writes text as it is.
    pub fn raw(&mut self, text: &str) {
        self.out.push_str(text);
    }

    /// Writes `header {` and indents.
    pub fn open(&mut self, header: impl AsRef<str>) {
        let header = header.as_ref();
        for _ in 0..self.level {
            self.out.push_str("  ");
        }
        self.out.push_str(header);
        self.out.push_str(" {\n");
        self.level += 1;
    }

    /// Ends the block of [`CodeWriter::open`].
    pub fn close(&mut self) {
        self.close_with("}");
    }

    /// Ends a block with `text`.
    pub fn close_with(&mut self, text: &str) {
        self.level -= 1;
        self.line(text);
    }

    /// Indents the next lines.
    pub fn indent(&mut self) {
        self.level += 1;
    }

    /// Undoes [`CodeWriter::indent`].
    pub fn dedent(&mut self) {
        self.level -= 1;
    }

    /// The text written so far.
    pub fn as_str(&self) -> &str {
        &self.out
    }

    /// Returns the text.
    pub fn into_string(self) -> String {
        self.out
    }
}

/// Quotes `s` as a Dart string literal of a view.
pub fn dart_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    push_escaped(s, &mut out);
    out.push('\'');
    out
}

/// Appends the escaped content of a Dart string literal.
pub fn push_escaped(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '$' => out.push_str("\\$"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c == '\u{7f}' => {
                let _ = write!(out, "\\x{:02x}", c as u32);
            }
            c => out.push(c),
        }
    }
}

/// Quotes `s` as a Dart string literal of a definition.
pub fn definition_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        match c {
            '\'' | '\\' | '$' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}
