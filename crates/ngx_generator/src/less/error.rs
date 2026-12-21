//! The errors of a compilation (port of `less_error.dart` and of the
//! `getLocation` of `utils.dart`).

use rustc_hash::FxHashMap;

use super::js::utf16_len;

/// An error of a compilation.
///
/// Upstream throws plain objects (`{type, message, index, filename}`), gives
/// them a location on their way up, and wraps them in a `LessError` at the end.
/// Both are this struct: [`LessError::wrap`] is upstream's constructor.
#[derive(Clone, Debug, Default)]
pub(crate) struct LessError {
    pub type_: Option<String>,
    pub message: String,
    /// The file the error is in, and its (byte) offset there.
    pub filename: Option<String>,
    pub index: Option<usize>,
    /// Whether the location is final.
    pub has_location: bool,
    /// 1-based; `None` when unknown.
    pub line: Option<usize>,
    /// 0-based, in UTF-16 code units; -1 at a line feed.
    pub column: i64,
    /// The lines before, at and after [`LessError::line`].
    pub extract: Vec<Option<String>>,
}

impl LessError {
    pub(crate) fn new(message: impl Into<String>) -> LessError {
        LessError {
            message: message.into(),
            column: -1,
            ..LessError::default()
        }
    }

    pub(crate) fn typed(type_: &str, message: impl Into<String>) -> LessError {
        LessError {
            type_: Some(type_.into()),
            ..LessError::new(message)
        }
    }

    pub(crate) fn at(mut self, index: Option<usize>, filename: Option<String>) -> LessError {
        self.index = index;
        self.filename = filename;
        self
    }

    /// `e` with its location in the file it names (or in `current_filename`),
    /// whose text is in `contents`.
    pub(crate) fn wrap(
        e: &LessError,
        contents: Option<&FxHashMap<String, String>>,
        current_filename: Option<&str>,
    ) -> LessError {
        let mut out = LessError {
            type_: Some(e.type_.clone().unwrap_or_else(|| "Syntax".into())),
            message: e.message.clone(),
            column: -1,
            ..LessError::default()
        };
        let filename = match e.filename.as_deref() {
            Some(f) if !f.is_empty() => Some(f),
            _ => current_filename,
        };
        let (Some(contents), Some(filename)) = (contents, filename) else {
            return out;
        };
        let input = contents.get(filename).map(String::as_str).unwrap_or("");
        let (line, column) = get_location(e.index, input);
        out.filename = Some(filename.to_string());
        out.index = e.index;
        out.has_location = true;
        out.column = column;
        let Some(at) = line else {
            return out;
        };
        out.line = Some(at + 1);
        let lines: Vec<&str> = input.split('\n').collect();
        let text = |i: i64| -> Option<String> {
            if i >= 0 && (i as usize) < lines.len() {
                Some(lines[i as usize].to_string())
            } else {
                None
            }
        };
        let at = at as i64;
        out.extract = vec![text(at - 1), text(at), text(at + 1)];
        out
    }

    pub(crate) fn is_warning(&self) -> bool {
        self.type_
            .as_deref()
            .unwrap_or("")
            .to_lowercase()
            .contains("warning")
    }
}

impl std::fmt::Display for LessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let is_warning = self.is_warning();
        let type_ = self.type_.as_deref().unwrap_or("null");
        let mut out = if is_warning {
            format!("{type_}: {}", self.message)
        } else {
            format!("{type_}Error: {}", self.message)
        };
        if let Some(filename) = &self.filename {
            out.push_str(" in ");
            out.push_str(filename);
        }
        if let Some(line) = self.line {
            out.push_str(&format!(" on line {line}, column {}:", self.column + 1));
        }
        out.push('\n');
        // Without a file upstream has an undefined line (not a null one).
        if self.line.is_none() && self.has_location {
            return f.write_str(&out);
        }
        let mut lines: Vec<String> = Vec::new();
        if !self.extract.is_empty() {
            let line = self.line.unwrap_or(0) as i64;
            if !is_warning && let Some(text) = &self.extract[0] {
                lines.push(format!("{} {text}", line - 1));
            }
            if let Some(text) = &self.extract[1] {
                lines.push(format!("{line} {text}"));
            }
            if !is_warning && let Some(text) = &self.extract[2] {
                lines.push(format!("{} {text}", line + 1));
            }
        }
        out.push_str(&lines.join("\n"));
        out.push('\n');
        f.write_str(&out)
    }
}

/// The 0-based line and column (in UTF-16 code units) of the byte offset
/// `index` in `input`; `None` and -1 when there is no index.
pub(crate) fn get_location(index: Option<usize>, input: &str) -> (Option<usize>, i64) {
    let Some(index) = index else {
        return (None, -1);
    };
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut column: i64 = -1;
    // Upstream walks back from `index` to the line feed before it, counting the
    // positions past the end of the input too.
    let mut n = index;
    if n >= len {
        column += (n - len + 1) as i64;
        n = len;
    } else if bytes[n] == b'\n' {
        n = usize::MAX;
    } else {
        // The code unit at `index` itself.
        column += 1;
    }
    if n != usize::MAX {
        let line_start = bytes[..n]
            .iter()
            .rposition(|b| *b == b'\n')
            .map_or(0, |p| p + 1);
        column += utf16_len(&input[line_start..n]) as i64;
    }
    let end = index.min(len);
    let line = bytes[..end].iter().filter(|b| **b == b'\n').count();
    (Some(line), column)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locations_count_code_units() {
        assert_eq!(get_location(Some(0), "ab\ncd"), (Some(0), 0));
        assert_eq!(get_location(Some(4), "ab\ncd"), (Some(1), 1));
        assert_eq!(get_location(Some(2), "ab\ncd"), (Some(0), -1));
        assert_eq!(get_location(Some(7), "ab\ncd"), (Some(1), 4));
        assert_eq!(get_location(Some(4), "\u{e9}\u{e9}a"), (Some(0), 2));
        assert_eq!(get_location(None, "x"), (None, -1));
    }
}
