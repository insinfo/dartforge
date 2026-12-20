//! Why a library is refused.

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
}

impl Problem {
    /// An error at a byte offset of a Dart file.
    pub fn error(unit: &Library, offset: usize, message: impl Into<String>) -> Self {
        Self::at(&unit.path, &unit.source, offset, message.into(), false)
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
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = if self.unsupported {
            "unsupported: "
        } else {
            ""
        };
        write!(
            f,
            "{}:{}:{}: {kind}{}",
            self.path, self.line, self.column, self.message
        )
    }
}
