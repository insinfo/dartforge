//! The CSS pipeline that the official compiler has for style sheets: a port of the
//! CSS parts of esbuild 0.28.2 (Copyright (c) 2020 Evan Wallace, MIT license; see
//! `lib/src/third_party/esbuild_css` in ngx_next). It bundles the style sheets that
//! another one imports and writes what some browsers do not have in another way.
//!
//! It also minifies and writes the source mappings of what it writes, as
//! `optimization` and `sourceMap` ask.

mod ast;
mod bundle;
mod calc;
mod color;
mod color_spaces;
mod color_tables;
mod compat;
mod decl_table;
mod decls;
mod equal;
mod go_math;
mod gradient;
mod lexer;
mod mangle;
mod media;
mod names;
mod nesting;
mod parser;
mod printer;
mod selectors;
mod source_map;
#[cfg(test)]
mod tests;

pub(crate) use bundle::{
    Bundle, BundleOptions, File, Files, Url, base64_decoded, base64_encoded, bundle,
    css_of_data_url, data_url_name, imports, lowered, percent_decoded, rewrite_urls,
    shortest_data_url,
};
pub(crate) use compat::{Engine, Targets, Version, feature};
pub(crate) use decl_table::KNOWN;
pub(crate) use lexer::Message;
pub(crate) use printer::LegalComments;
pub(crate) use source_map::{InputSourceMap, Mapping, line_starts, source_map_json};
