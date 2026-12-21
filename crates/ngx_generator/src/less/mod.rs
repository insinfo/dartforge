//! The Less compiler: a port of the port of less.js 4.9.1 that ngx_next has
//! in `lib/src/third_party/less` (Apache License 2.0, see `LICENSE` here),
//! with the same output byte for byte: CSS, source maps, errors and warnings.
//!
//! The modules follow the Dart files (and those follow less.js): `tree` and
//! `eval`/`gen_css` are `tree/*.dart`, `parser` is `parser/*.dart`, and so on.
//! What is not ported is refused with [`Fail::Refused`], never compiled
//! differently.

mod context;
mod data;
mod error;
mod eval;
mod functions;
mod gen_css;
mod image_size;
mod imports;
mod js;
mod parser;
mod parser_input;
mod regexp;
mod render;
mod ruleset;
mod source_map;
mod tree;
mod visitors;

#[cfg(test)]
mod suite;

use rustc_hash::FxHashMap;

pub(crate) use error::LessError;
#[allow(unused_imports)]
pub(crate) use render::{LessOptions, LessResult, SourceMapGenerator, SourceMapOptions, render};
use tree::Tree;

/// How a compilation fails.
#[derive(Debug)]
pub(crate) enum Fail {
    /// An error of the compilation, as upstream reports it.
    Less(Box<LessError>),
    /// What this port does not do (the message says what): the compilation
    /// is not done rather than done differently.
    Refused(String),
}

impl From<LessError> for Fail {
    fn from(e: LessError) -> Fail {
        Fail::Less(Box::new(e))
    }
}

pub(crate) type R<T> = Result<T, Fail>;

/// A JavaScript `TypeError` of upstream, which is reported as its message.
pub(crate) fn js_type_error<T>(message: &str) -> R<T> {
    Err(LessError::new(message).into())
}

/// `Cannot read properties of undefined (reading 'x')`.
pub(crate) fn js_undefined<T>(property: &str) -> R<T> {
    js_type_error(&format!(
        "Cannot read properties of undefined (reading '{property}')"
    ))
}

/// The files of a compilation (`LessFiles`): the caller reads them, and
/// resolves what upstream asks Node.js for.
pub(crate) trait LessFiles {
    fn read_text(&self, path: &str) -> Option<String>;
    fn read_bytes(&self, path: &str) -> Option<Vec<u8>>;
    fn canonicalize(&self, path: &str) -> String;
    fn require_resolve(&self, specifier: &str) -> Option<String>;
    fn resolve_import(&self, path: &str, current_directory: &str) -> Option<String>;
}

/// The messages of a compilation (`LessLogger`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum LogMessage {
    Warn(String),
    Info(String),
}

/// A function of the registry: those of the global one, and those a caller
/// adds (in Rust, as upstream's can be added in Dart).
pub(crate) type ExtraFunction = fn(&mut Session<'_>, &[tree::Id]) -> R<Option<tree::Id>>;

/// The state of a compilation: the tree, the files and what was read of them,
/// and the log.
pub(crate) struct Session<'f> {
    pub t: Tree,
    pub imports: imports::ImportManager,
    pub files: Option<&'f dyn LessFiles>,
    pub paths: Vec<String>,
    /// `None` without a logger: warnings are then not even built.
    pub log: Option<Vec<LogMessage>>,
    pub extra_functions: FxHashMap<String, ExtraFunction>,
    /// The depth of evaluation, see `eval::MAX_DEPTH`.
    pub depth: usize,
}

impl<'f> Session<'f> {
    pub(crate) fn warn(&mut self, message: String) {
        if let Some(log) = &mut self.log {
            log.push(LogMessage::Warn(message));
        }
    }

    pub(crate) fn info(&mut self, message: String) {
        if let Some(log) = &mut self.log {
            log.push(LogMessage::Info(message));
        }
    }
}
