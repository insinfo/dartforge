//! The failures with an exit code of their own: those of the commands that answer as
//! `dart run` and `dart compile`. Any other failure is 1.
use std::error::Error;
use std::fmt;

/// What a command that does not run as asked prints, and its exit code.
#[derive(Debug)]
pub struct Failure {
    code: u8,
    text: String,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Error for Failure {}

/// A failure whose exit code is `code`.
pub fn with_code(code: u8, text: impl fmt::Display) -> Box<dyn Error> {
    Box::new(Failure {
        code,
        text: text.to_string(),
    })
}

/// `--help`: the text goes to the standard output, and the command succeeds.
pub fn help(text: &str) -> Box<dyn Error> {
    with_code(0, text)
}

/// Arguments that the command does not take: 64, as `dart`. A failure that already has
/// a code keeps it.
pub fn usage(error: Box<dyn Error>) -> Box<dyn Error> {
    if error.is::<Failure>() {
        return error;
    }
    with_code(64, error)
}

/// An argument that starts with `-` and is none of the options of the command.
pub fn unknown_option(option: &str) -> Box<dyn Error> {
    with_code(64, format_args!("unknown option: {option}"))
}

/// Prints `error`; the exit code of the command.
pub fn report(error: &(dyn Error + 'static)) -> u8 {
    match error.downcast_ref::<Failure>() {
        Some(Failure { code: 0, text }) => {
            println!("{text}");
            0
        }
        own => {
            eprintln!("error: {error}");
            own.map_or(1, |failure| failure.code)
        }
    }
}
