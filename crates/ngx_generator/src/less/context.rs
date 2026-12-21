//! The contexts of parsing and evaluation (port of `contexts.dart` and
//! `constants.dart`), and what CSS is written to (`CssOutput`).

use std::cell::RefCell;
use std::rc::Rc;

use super::error::LessError;
use super::tree::{Id, Info};

/// `LessMath`.
pub(crate) mod math {
    pub(crate) const ALWAYS: i32 = 0;
    pub(crate) const PARENS_DIVISION: i32 = 1;
    #[allow(dead_code)]
    pub(crate) const PARENS: i32 = 2;
}

/// `RewriteUrls`.
pub(crate) mod rewrite_urls {
    pub(crate) const OFF: i32 = 0;
    pub(crate) const LOCAL: i32 = 1;
    #[allow(dead_code)]
    pub(crate) const ALL: i32 = 2;
}

/// The options of a parse.
#[derive(Clone, Debug, Default)]
pub(crate) struct ParseContext {
    pub rewrite_urls: i32,
    pub rootpath: String,
    pub strict_imports: bool,
    pub dump_line_numbers: Option<String>,
    pub process_imports: bool,
    pub disable_plugin_rule: bool,
    pub quiet: bool,
    pub quiet_deprecations: bool,
    /// Whether there is a logger (warnings are only built then).
    pub has_logger: bool,
}

impl ParseContext {
    /// `ParseContext.imported`.
    pub(crate) fn imported(&self) -> ParseContext {
        ParseContext {
            process_imports: false,
            disable_plugin_rule: false,
            ..self.clone()
        }
    }

    /// `ParseContext()` of `Parser.node`.
    pub(crate) fn bare() -> ParseContext {
        ParseContext {
            process_imports: true,
            ..ParseContext::default()
        }
    }
}

/// The `!important` scopes: shared by the contexts made from one another, as
/// upstream's list.
pub(crate) type ImportantScopes = Rc<RefCell<Vec<Option<String>>>>;

/// The context of an evaluation, and of the output.
#[derive(Clone, Debug)]
pub(crate) struct Context {
    pub compress: bool,
    pub math: Option<i32>,
    pub strict_units: bool,
    pub url_args: Rc<str>,
    pub javascript_enabled: bool,
    pub important_scope: ImportantScopes,
    pub rewrite_urls: Option<i32>,
    pub import_multiple: bool,
    pub frames: Vec<Id>,
    pub media_blocks: Option<Vec<Id>>,
    pub media_path: Option<Vec<Id>>,
    // Output.
    pub num_precision: Option<usize>,
    pub dump_line_numbers: Option<Rc<str>>,
    pub tab_level: i64,
    pub last_rule: bool,
    pub first_selector: bool,
    pub calc_depth: i64,
    pub parens_depth: i64,
    pub in_calc: bool,
    pub math_on: bool,
}

impl Default for Context {
    fn default() -> Self {
        Context::new()
    }
}

impl Context {
    /// `Context()`.
    pub(crate) fn new() -> Context {
        Context {
            compress: false,
            math: None,
            strict_units: false,
            url_args: Rc::from(""),
            javascript_enabled: false,
            important_scope: Rc::new(RefCell::new(Vec::new())),
            rewrite_urls: None,
            import_multiple: false,
            frames: Vec::new(),
            media_blocks: None,
            media_path: None,
            num_precision: None,
            dump_line_numbers: None,
            tab_level: 0,
            last_rule: false,
            first_selector: false,
            calc_depth: 0,
            parens_depth: 0,
            in_calc: false,
            math_on: true,
        }
    }

    /// `Context.eval(parent, frames)`.
    pub(crate) fn eval_from(parent: &Context, frames: Vec<Id>) -> Context {
        Context {
            compress: parent.compress,
            math: parent.math,
            strict_units: parent.strict_units,
            url_args: parent.url_args.clone(),
            import_multiple: parent.import_multiple,
            javascript_enabled: parent.javascript_enabled,
            important_scope: parent.important_scope.clone(),
            rewrite_urls: parent.rewrite_urls,
            frames,
            ..Context::new()
        }
    }

    pub(crate) fn enter_calc(&mut self) {
        self.calc_depth += 1;
        self.in_calc = true;
    }

    pub(crate) fn exit_calc(&mut self) {
        self.calc_depth -= 1;
        if self.calc_depth == 0 {
            self.in_calc = false;
        }
    }

    pub(crate) fn in_parenthesis(&mut self) {
        self.parens_depth += 1;
    }

    pub(crate) fn out_of_parenthesis(&mut self) {
        self.parens_depth -= 1;
    }

    pub(crate) fn is_math_on(&self, op: Option<&str>) -> bool {
        if !self.math_on {
            return false;
        }
        if op == Some("/") && self.math != Some(math::ALWAYS) && self.parens_depth == 0 {
            return false;
        }
        if self.math.unwrap_or(math::ALWAYS) > math::PARENS_DIVISION {
            return self.parens_depth > 0;
        }
        true
    }

    pub(crate) fn path_requires_rewrite(&self, path: &str) -> bool {
        if self.rewrite_urls == Some(rewrite_urls::LOCAL) {
            is_path_local_relative(path)
        } else {
            is_path_relative(path)
        }
    }

    pub(crate) fn rewrite_path(&self, path: &str, rootpath: Option<&str>) -> String {
        let rootpath = rootpath.unwrap_or("");
        let mut new_path = normalize_path(&format!("{rootpath}{path}"));
        // If a path was explicit relative and the rootpath was not an absolute path
        // we must ensure that the new path is also explicit relative.
        if is_path_local_relative(path)
            && is_path_relative(rootpath)
            && !is_path_local_relative(&new_path)
        {
            new_path = format!("./{new_path}");
        }
        new_path
    }
}

/// `normalizePathOf` of a value that is not a string.
pub(crate) fn normalize_path_error(is_null: bool) -> LessError {
    if is_null {
        LessError::new("Cannot read properties of undefined (reading 'split')")
    } else {
        LessError::new("path.split is not a function")
    }
}

pub(crate) fn normalize_path(path: &str) -> String {
    if !path.contains('.') {
        return path.to_string();
    }
    let mut out: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "." => {}
            ".." => {
                if out.is_empty() || out.last() == Some(&"..") {
                    out.push(segment);
                } else {
                    out.pop();
                }
            }
            _ => out.push(segment),
        }
    }
    out.join("/")
}

/// `^(?:[a-z-]+:|/|#)` (case-insensitive) does not match.
fn is_path_relative(path: &str) -> bool {
    let b = path.as_bytes();
    if b.first().is_some_and(|c| *c == b'/' || *c == b'#') {
        return false;
    }
    let scheme = b
        .iter()
        .take_while(|c| c.is_ascii_alphabetic() || **c == b'-')
        .count();
    !(scheme > 0 && b.get(scheme) == Some(&b':'))
}

fn is_path_local_relative(path: &str) -> bool {
    path.starts_with('.')
}

/// Where CSS is written to.
pub(crate) trait CssOutput {
    /// `add(chunk, fileInfo, index, mapLines)`; a `None` chunk only makes the
    /// output not empty.
    fn add(
        &mut self,
        chunk: Option<&str>,
        file_info: Option<&Info>,
        index: Option<usize>,
        map_lines: bool,
    );

    fn is_empty(&self) -> bool;

    fn push(&mut self, chunk: &str) {
        self.add(Some(chunk), None, None, false);
    }

    fn push_at(&mut self, chunk: &str, file_info: Option<&Info>, index: Option<usize>) {
        self.add(Some(chunk), file_info, index, false);
    }
}

/// The output of `toCSS`.
#[derive(Default)]
pub(crate) struct StringOutput {
    pub out: String,
    /// As upstream, adding an empty string counts.
    pub empty: bool,
}

impl StringOutput {
    pub(crate) fn new() -> StringOutput {
        StringOutput {
            out: String::new(),
            empty: true,
        }
    }
}

impl CssOutput for StringOutput {
    fn add(&mut self, chunk: Option<&str>, _: Option<&Info>, _: Option<usize>, _: bool) {
        self.empty = false;
        if let Some(chunk) = chunk {
            self.out.push_str(chunk);
        }
    }

    fn is_empty(&self) -> bool {
        self.empty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_normalize() {
        assert_eq!(normalize_path("a/./b/../c"), "a/c");
        assert_eq!(normalize_path("../a"), "../a");
        assert_eq!(normalize_path("a/../../b"), "../b");
        assert!(is_path_relative("a/b"));
        assert!(!is_path_relative("http://x"));
        assert!(!is_path_relative("/a"));
        assert!(!is_path_relative("data:x"));
        assert!(is_path_relative("1:x"));
    }
}
