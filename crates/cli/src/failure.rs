//! The exit codes of the commands that `dart` has too, as measured with 3.6.2
//! and 3.14.5: `run` is `dart run`; `aot`, `compile-native` and `compile-wasm`
//! are `dart compile exe` and `dart compile wasm`. The JavaScript compilers end
//! every refusal with 1, as `dart compile js`, and a program that ran ends with
//! its own code.
use std::error::Error;
#[cfg(feature = "native")]
use std::path::Path;

/// The arguments are not valid.
#[cfg(feature = "native")]
const USAGE: u8 = 64;
/// `dart run` of a program without `main`.
#[cfg(feature = "jit")]
const NO_MAIN: u8 = 253;
/// The program does not compile.
#[cfg(feature = "native")]
const COMPILATION: u8 = 254;
/// The program is not a file.
#[cfg(feature = "native")]
const NO_FILE: u8 = 255;

/// An error with the exit code of its command.
#[derive(Debug)]
pub struct Failure {
    code: u8,
    message: String,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for Failure {}

/// `error` as one of the arguments, unless it says what it is.
#[cfg(feature = "native")]
pub fn usage(error: Box<dyn Error>) -> Box<dyn Error> {
    if error.is::<Failure>() {
        return error;
    }
    failure(USAGE, error.to_string())
}

/// An error of DartForge itself, which `dart` has no code for.
#[cfg(feature = "native")]
pub fn internal(error: impl ToString) -> Box<dyn Error> {
    failure(1, error.to_string())
}

/// `message` ended the compilation of `input`.
#[cfg(feature = "native")]
pub fn compilation(input: &Path, message: String) -> Box<dyn Error> {
    let code = if input.is_file() {
        COMPILATION
    } else {
        NO_FILE
    };
    failure(code, message)
}

/// [`compilation`] for `run`, which has a code of its own for a program
/// without `main`.
#[cfg(feature = "jit")]
pub fn run(input: &Path, message: String) -> Box<dyn Error> {
    if message.contains(dartforge_emit_native::NO_MAIN) {
        return failure(NO_MAIN, message);
    }
    compilation(input, message)
}

#[cfg(feature = "native")]
fn failure(code: u8, message: String) -> Box<dyn Error> {
    Box::new(Failure { code, message })
}

/// The exit code of a command that ended with `error`: 1 unless it is a
/// [`Failure`].
pub fn code(error: &(dyn Error + 'static)) -> u8 {
    error.downcast_ref::<Failure>().map_or(1, |f| f.code)
}
