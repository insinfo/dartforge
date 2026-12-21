/*!
This crate provides functionality for compiling [Sass](https://sass-lang.com/) to CSS.

This crate targets compatibility with the reference implementation in Dart. If
upgrading from the [now deprecated](https://sass-lang.com/blog/libsass-is-deprecated)
`libsass`, one may have to modify their stylesheets. These changes will not differ
from those necessary to upgrade to `dart-sass`, and in general such changes should
be quite rare.

This crate is capable of compiling Bootstrap 4 and 5, bulma and bulma-scss, Bourbon,
as well as most other large Sass libraries with complete accuracy. For the vast
majority of use cases there should be no perceptible differences from the reference
implementation.

## Use as library
```
# use dartforge_sass as grass;
fn main() -> Result<(), Box<grass::Error>> {
    let css = grass::from_string(
        "a { b { color: &; } }".to_owned(),
        &grass::Options::default().style(grass::OutputStyle::Compressed)
    )?;
    assert_eq!(css, "a b{color:a b}");
    Ok(())
}
```

## Use as binary
```bash
cargo install grass
grass input.scss
```
*/

#![warn(clippy::all, clippy::cargo, clippy::dbg_macro)]
#![deny(missing_debug_implementations)]
#![allow(
    clippy::use_self,
    // filter isn't fallible
    clippy::manual_filter_map,
    renamed_and_removed_lints,
    clippy::unknown_clippy_lints,
    clippy::single_match,
    clippy::new_without_default,
    clippy::single_match_else,
    clippy::multiple_crate_versions,
    clippy::wrong_self_convention,
    clippy::comparison_chain,
    clippy::unwrap_or_default,
    clippy::manual_unwrap_or_default,

    // todo: these should be enabled
    clippy::arc_with_non_send_sync,

    // todo: unignore once we bump MSRV
    clippy::assigning_clones,

    unknown_lints,

    // Signature style inherited from grass 0.13.4 (older than this lint).
    mismatched_lifetime_syntaxes,

    // Clippy style lints newer than grass 0.13.4; the vendored code (and the
    // code ported from dart-sass, which follows the shape of the original) is
    // not rewritten for style.
    clippy::cloned_ref_to_slice_refs,
    clippy::derivable_impls,
    clippy::empty_line_after_outer_attr,
    clippy::excessive_precision,
    clippy::manual_ignore_case_cmp,
    clippy::manual_inspect,
    clippy::map_entry,
    clippy::needless_late_init,
    clippy::needless_return,
    clippy::new_ret_no_self,
    clippy::redundant_guards,
    clippy::sliced_string_as_bytes,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::unnecessary_map_or,
    clippy::unnecessary_unwrap,
    clippy::useless_borrows_in_formatting,
    clippy::useless_conversion,
)]

use std::path::Path;

use parse::{CssParser, SassParser, StylesheetParser};
use sass_ast::StyleSheet;
use serializer::Serializer;

use codemap::CodeMap;

pub use crate::error::{
    PublicSassErrorKind as ErrorKind, SassError as Error, SassResult as Result,
};
pub use crate::fs::{Fs, NullFs, StdFs};
pub use crate::logger::{Logger, NullLogger, StdLogger};
pub use crate::options::{DartSassVersion, InputSyntax, Options, OutputStyle};
pub use crate::source_map::{Mapping as SourceMapping, SingleMapping};
pub use crate::{builtin::Builtin, evaluate::Visitor};
pub(crate) use crate::{context_flags::ContextFlags, lexer::Token};
use crate::{lexer::Lexer, parse::ScssParser};

pub mod sass_value {
    pub use crate::{
        ast::ArgumentResult,
        color::Color,
        common::{BinaryOp, Brackets, ListSeparator, QuoteKind},
        unit::{ComplexUnit, Unit},
        value::{
            ArgList, CalculationArg, Number, SassCalculation, SassFunction, SassMap, SassNumber,
            Value,
        },
    };
}

pub mod sass_ast {
    pub use crate::ast::*;
}

pub use codemap;

mod ast;
mod builtin;
mod color;
mod common;
mod context_flags;
mod error;
mod evaluate;
mod fs;
pub mod importer;
mod interner;
mod lexer;
mod logger;
mod options;
mod parse;
pub mod sass_builder;
mod selector;
mod serializer;
mod source_map;
mod unit;
mod utils;
mod value;

fn raw_to_parse_error(map: &CodeMap, err: Error, unicode: bool) -> Box<Error> {
    let (message, span) = err.raw();
    Box::new(Error::from_loc(message, map.look_up_span(span), unicode))
}

pub fn parse_stylesheet<P: AsRef<Path>>(
    input: String,
    file_name: P,
    options: &Options,
) -> Result<StyleSheet> {
    // todo: much of this logic is duplicated in `from_string_with_file_name`
    let mut map = CodeMap::new();
    let path = file_name.as_ref();
    let file = map.add_file(path.to_string_lossy().into_owned(), input);
    let empty_span = file.span.subspan(0, 0);
    let lexer = Lexer::new_from_file(&file);

    let input_syntax = options
        .input_syntax
        .unwrap_or_else(|| InputSyntax::for_path(path));

    let stylesheet = match input_syntax {
        InputSyntax::Scss => {
            ScssParser::new(lexer, options, empty_span, file_name.as_ref()).__parse()
        }
        InputSyntax::Sass => {
            SassParser::new(lexer, options, empty_span, file_name.as_ref()).__parse()
        }
        InputSyntax::Css => {
            CssParser::new(lexer, options, empty_span, file_name.as_ref()).__parse()
        }
    };

    let stylesheet = match stylesheet {
        Ok(v) => v,
        Err(e) => return Err(raw_to_parse_error(&map, *e, options.unicode_error_messages)),
    };

    Ok(stylesheet)
}

fn from_string_with_file_name<P: AsRef<Path>>(
    input: String,
    file_name: P,
    options: &Options,
) -> Result<String> {
    // dart-sass's `compileResult.css` does not end in `\n`; the grass API
    // ended in `\n` in `expanded`.
    compile_with_source_map(input, &file_name.as_ref().to_string_lossy(), options, false).map(
        |(mut css, _)| {
            if !css.is_empty() && !options.is_compressed() {
                css.push('\n');
            }
            css
        },
    )
}

/// Compiles `input` (from URL/path `file_name`) and, if `with_source_map`,
/// generates the source map like dart-sass's `SourceMapBuffer`.
pub(crate) fn compile_with_source_map(
    input: String,
    file_name: &str,
    options: &Options,
    with_source_map: bool,
) -> Result<(String, Option<source_map::SourceMap>)> {
    let _version_guard = options::set_version(options.version);
    let mut map = CodeMap::new();
    let path = Path::new(file_name);
    let file = map.add_file(file_name.to_owned(), input);
    let empty_span = file.span.subspan(0, 0);
    let lexer = Lexer::new_from_file(&file);

    let input_syntax = options
        .input_syntax
        .unwrap_or_else(|| InputSyntax::for_path(path));

    let stylesheet = match input_syntax {
        InputSyntax::Scss => ScssParser::new(lexer, options, empty_span, path).__parse(),
        InputSyntax::Sass => SassParser::new(lexer, options, empty_span, path).__parse(),
        InputSyntax::Css => CssParser::new(lexer, options, empty_span, path).__parse(),
    };

    let stylesheet = match stylesheet {
        Ok(v) => v,
        Err(e) => return Err(raw_to_parse_error(&map, *e, options.unicode_error_messages)),
    };

    let mut visitor = Visitor::new(path, options, &mut map, empty_span);
    match visitor.visit_stylesheet(stylesheet) {
        Ok(_) => {}
        Err(e) => return Err(raw_to_parse_error(&map, *e, options.unicode_error_messages)),
    }
    let stmts = match visitor.finish() {
        Ok(v) => v,
        Err(e) => return Err(raw_to_parse_error(&map, *e, options.unicode_error_messages)),
    };

    let mut serializer = Serializer::new(options, &map, false, empty_span);
    if with_source_map {
        serializer.enable_source_map();
    }

    serializer
        .visit_stylesheet(stmts)
        .map_err(|e| raw_to_parse_error(&map, *e, options.unicode_error_messages))?;

    Ok(serializer.finish_with_source_map())
}

/// Compile CSS from a path
///
/// n.b. `grass` does not currently support files or paths that are not valid UTF-8
///
/// ```no_run
/// # use dartforge_sass as grass;
/// fn main() -> Result<(), Box<grass::Error>> {
///     let css = grass::from_path("input.scss", &grass::Options::default())?;
///     Ok(())
/// }
/// ```
#[inline]
pub fn from_path<P: AsRef<Path>>(p: P, options: &Options) -> Result<String> {
    from_string_with_file_name(String::from_utf8(options.fs.read(p.as_ref())?)?, p, options)
}

/// Compiles the file at `p` like [`from_path`], with the source map of
/// dart-sass (`compileToResult(sourceMap: true)`). The CSS is that of
/// `CompileResult.css`: without the final `\n` that [`from_path`] adds.
pub fn from_path_with_source_map<P: AsRef<Path>>(
    p: P,
    options: &Options,
) -> Result<(String, source_map::SingleMapping)> {
    let input = String::from_utf8(options.fs.read(p.as_ref())?)?;
    let file_name = p.as_ref().to_string_lossy();
    let (css, map) = compile_with_source_map(input, &file_name, options, true)?;
    Ok((css, map.unwrap_or_default().single_mapping()))
}

/// Compile CSS from a string
///
/// ```
/// # use dartforge_sass as grass;
/// fn main() -> Result<(), Box<grass::Error>> {
///     let css = grass::from_string("a { b { color: &; } }".to_string(), &grass::Options::default())?;
///     assert_eq!(css, "a b {\n  color: a b;\n}\n");
///     Ok(())
/// }
/// ```
#[inline]
pub fn from_string<S: Into<String>>(input: S, options: &Options) -> Result<String> {
    from_string_with_file_name(input.into(), "stdin", options)
}
