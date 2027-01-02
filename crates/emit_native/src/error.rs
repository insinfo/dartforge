//! Why a compilation failed, with the exit code that `dart` gives to each reason.

use std::fmt;

/// The failure of a compilation; the text is what the command shows.
///
/// ```
/// use dartforge_emit_native::error::EmitError;
/// let no_main = EmitError::NoMain("no main".into());
/// assert_eq!((no_main.compile_code(), no_main.run_code()), (254, 253));
/// assert_eq!(EmitError::from("no linker").compile_code(), 1);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmitError {
    /// The file of the program is not there, or is not a file.
    Entry(String),
    /// The program or its package configuration is not valid.
    Program(String),
    /// The program is valid and has no `main`.
    NoMain(String),
    /// What the program has no part in: a construct that this compiler does not
    /// support, the SDK, Clang, the linker, a file that cannot be written.
    Internal(String),
}

impl EmitError {
    /// The error of a module whose lowering reported `errors`: of the program, when one
    /// of them is a compile error of the language.
    pub(crate) fn of_lowering(errors: &[String], text: String) -> EmitError {
        let ours = |e: &String| {
            e.starts_with(crate::UNSUPPORTED_PREFIX)
                || e.contains("is not supported by the native backend yet")
                || e.starts_with("HIR verifier (")
        };
        if errors.iter().all(ours) {
            EmitError::Internal(text)
        } else {
            EmitError::Program(text)
        }
    }

    pub fn text(&self) -> &str {
        match self {
            EmitError::Entry(text)
            | EmitError::Program(text)
            | EmitError::NoMain(text)
            | EmitError::Internal(text) => text,
        }
    }

    /// The exit code of `dart compile`. Dart has none for a failure of the compiler
    /// itself: 1, which it does not use.
    pub fn compile_code(&self) -> u8 {
        match self {
            EmitError::Entry(_) => 255,
            EmitError::Program(_) | EmitError::NoMain(_) => 254,
            EmitError::Internal(_) => 1,
        }
    }

    /// The exit code of `dart run`.
    pub fn run_code(&self) -> u8 {
        match self {
            EmitError::NoMain(_) => 253,
            _ => self.compile_code(),
        }
    }
}

impl fmt::Display for EmitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl std::error::Error for EmitError {}

impl From<String> for EmitError {
    fn from(text: String) -> EmitError {
        EmitError::Internal(text)
    }
}

impl From<&str> for EmitError {
    fn from(text: &str) -> EmitError {
        EmitError::Internal(text.to_string())
    }
}

impl From<EmitError> for String {
    fn from(error: EmitError) -> String {
        match error {
            EmitError::Entry(text)
            | EmitError::Program(text)
            | EmitError::NoMain(text)
            | EmitError::Internal(text) => text,
        }
    }
}
