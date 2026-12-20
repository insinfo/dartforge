//! Why a library is refused, and what looks wrong in one that is not.

use crate::program::{Library, location_in};

/// A feature that cannot be generated, or an error the official compiler reports.
#[derive(Clone, Debug)]
pub struct Problem {
    /// The name of the unsupported feature, or the error message.
    pub message: String,
    /// The file that holds the problem.
    pub path: String,
    pub line: usize,
    pub column: usize,
    /// Whether the message names a feature this crate does not support yet. The
    /// official compiler reports the other problems as errors.
    pub unsupported: bool,
    /// The code of an extended diagnostic, as in `NG8113`.
    pub code: Option<&'static str>,
    /// Whether the library is generated all the same.
    pub is_warning: bool,
}

impl Problem {
    /// An error at a byte offset of a Dart file.
    pub fn error(unit: &Library, offset: usize, message: impl Into<String>) -> Self {
        Self::at(&unit.path, &unit.source, offset, message.into(), false)
    }

    /// An error with a code, as in `NG1010`, at a byte offset of a Dart file.
    pub fn coded(
        unit: &Library,
        offset: usize,
        code: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Problem {
            code: Some(code),
            ..Self::error(unit, offset, message)
        }
    }

    /// An unsupported feature at a byte offset of a Dart file.
    pub fn unsupported(unit: &Library, offset: usize, feature: impl Into<String>) -> Self {
        Self::at(&unit.path, &unit.source, offset, feature.into(), true)
    }

    /// A problem at a byte offset of `text`, the content of `path`.
    pub fn at(path: &str, text: &str, offset: usize, message: String, unsupported: bool) -> Self {
        let (line, column) = location_in(text, offset);
        Problem {
            message,
            path: path.to_string(),
            line,
            column,
            unsupported,
            code: None,
            is_warning: false,
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}:{}: ", self.path, self.line, self.column)?;
        if let Some(code) = self.code {
            let kind = if self.is_warning { "warning" } else { "error" };
            write!(f, "{kind} {code}: ")?;
        } else if self.unsupported {
            f.write_str("unsupported: ")?;
        } else if self.is_warning {
            f.write_str("warning: ")?;
        }
        f.write_str(&self.message)
    }
}

/// The message of NGX0003 for a query: the generated code assigns its member.
pub(crate) fn private_query_message(query: &str, class: &str) -> String {
    format!(
        "Query '{query}' of {class} must be a public member: \
         ngx generates the code assigning it in a separate library"
    )
}

/// The message of `NGX0003`: `place` uses the private member `name`.
pub(crate) fn private_member_message(name: &str, place: &str) -> String {
    format!(
        "'{name}' is private to its library and cannot be used in {place}: ngx generates the code \
         using it in a separate library. Make it a public member."
    )
}

/// The message of `NGX2339` (TypeScript's error 2339).
pub(crate) fn missing_member_message(name: &str, ty: &str) -> String {
    format!("Property '{name}' does not exist on type '{ty}'.")
}
