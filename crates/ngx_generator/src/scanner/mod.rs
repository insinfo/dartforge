//! A small Dart declaration scanner, ported from the scanner of the ngx compiler.
//!
//! It reads directives, top-level declarations and class members, and parses only
//! the constant expressions found in annotations and initializers. Function bodies
//! are skipped by bracket matching. All offsets are UTF-8 byte offsets.

pub mod lexer;
pub mod model;
pub mod parser;

pub use model::*;
pub use parser::{might_contain_angular_annotations, scan_dart_library};
