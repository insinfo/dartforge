//! Native generator for ngx_next templates.
//!
//! The crate reads the Dart sources of a package, finds the components,
//! directives, pipes and injectables they declare and writes the `.ngx.dart`
//! library of each one. The output is byte for byte the output of the official
//! `ngx build`. A library that uses something this crate does not support yet
//! is refused with the name and the location of the feature; a guess is never
//! written.
//!
//! The compiler is a port of the ngx_next compiler, which itself is a port of
//! the Angular compiler (MIT, Google LLC).

#[cfg(test)]
extern crate self as dartforge_ngx_generator;

mod application;
mod browserslist;
mod cache;
mod certain_types;
pub mod codegen;
pub mod command;
pub mod compat;
pub mod component_id;
mod constants;
mod css;
mod deferred;
pub mod diagnostics;
pub mod emit;
pub mod expr;
pub mod extended_diagnostics;
mod fingerprint;
mod global_styles;
pub mod host_directives;
pub mod incremental;
mod initializer_checks;
mod less;
pub mod media;
mod member_types;
pub mod metadata;
pub mod names;
pub mod paths;
pub mod program;
mod project;
pub mod scanner;
pub mod selector;
mod source_names;
pub mod stack;
pub mod template;
pub mod template_maps;
