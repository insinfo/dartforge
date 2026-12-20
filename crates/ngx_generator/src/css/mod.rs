//! The CSS pipeline that the official compiler has for style sheets: a port of the
//! CSS parts of esbuild 0.28.2 (Copyright (c) 2020 Evan Wallace, MIT license; see
//! `lib/src/third_party/esbuild_css` in ngx_next). It bundles the style sheets that
//! another one imports and writes what some browsers do not have in another way.
//!
//! Only what a build without `optimization` and `sourceMap` needs is here: no
//! minification and no source maps. A project that asks for them is refused.

mod ast;
mod bundle;
mod color;
mod color_spaces;
mod color_tables;
mod compat;
mod decl_table;
mod decls;
mod go_math;
mod gradient;
mod lexer;
mod media;
mod names;
mod nesting;
mod parser;
mod printer;
mod selectors;
#[cfg(test)]
mod tests;

pub(crate) use bundle::{
    File, Files, Url, bundle, css_of_data_url, data_url_name, imports, lowered, rewrite_urls,
    shortest_data_url,
};
pub(crate) use compat::{Engine, Targets, Version, feature};
pub(crate) use decl_table::KNOWN;
pub(crate) use lexer::Message;
