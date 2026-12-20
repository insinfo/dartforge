//! Names of constant expressions copied from the source of another library.

use std::sync::Arc;

use crate::emit::import_uri;
use crate::names::{is_word, substitute_type_parameters};
use crate::program::{Declaration, Library, Program};
use crate::scanner::{Directive, DirectiveKind};

const RESERVED_WORDS: [&str; 13] = [
    "as", "const", "dynamic", "false", "Function", "is", "Never", "new", "null", "super", "this",
    "true", "void",
];

/// The end of the identifier at `start`.
fn identifier_end(text: &str, start: usize) -> usize {
    let rest = &text.as_bytes()[start..];
    start + rest.iter().take_while(|c| is_word(**c)).count()
}

fn starts_identifier(c: u8) -> bool {
    is_word(c) && !c.is_ascii_digit()
}

/// The imports that a generated library adds to name what a piece of the source
/// of another library names.
pub(crate) struct SourceNames {
    /// The library whose code is generated.
    lib: Arc<Library>,
    /// URIs of the libraries in use and their prefixes.
    imports: Vec<(String, String)>,
    /// The scopes whose names only a `dart:` library can declare and their
    /// prefixes.
    dart_scopes: Vec<(String, String)>,
    dart_imports: Vec<String>,
}

impl SourceNames {
    pub fn new(lib: &Arc<Library>) -> Self {
        SourceNames {
            lib: Arc::clone(lib),
            imports: Vec::new(),
            dart_scopes: Vec::new(),
            dart_imports: Vec::new(),
        }
    }

    /// The import directives of the names in use.
    pub fn directives(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .imports
            .iter()
            .map(|(uri, prefix)| format!("import '{uri}' as {prefix};"))
            .collect();
        if self
            .dart_imports
            .iter()
            .any(|i| i.starts_with("import 'dart:core'"))
        {
            out.push("import 'dart:core';".to_string());
        }
        out.extend(self.dart_imports.iter().cloned());
        out
    }

    /// A constant expression of the source of `unit` (the library of a superclass
    /// or of a directive), in the scope of the generated library. The names with
    /// the same meaning in the library it is generated for, whose imports it
    /// copies, stay as they are.
    pub fn source_text(&mut self, program: &Program, unit: &Arc<Library>, text: &str) -> String {
        self.in_scope_of(program, unit, text, true, &[])
    }

    /// A type written in `unit`, where a superclass is, in the scope of the
    /// generated library, with its type parameters `names` replaced. See
    /// [`crate::metadata::InheritedTypeScope::resolve`].
    pub fn inherited_type(
        &mut self,
        program: &Program,
        unit: &Arc<Library>,
        text: &str,
        names: &[(String, String)],
    ) -> String {
        // The names are replaced by placeholders (no identifier of a source has
        // them), which keep the rest of the type in the scope of `unit`.
        let marks: Vec<String> = (0..names.len()).map(|i| format!("$$ngx{i}")).collect();
        let marked: Vec<(String, String)> = names
            .iter()
            .zip(&marks)
            .map(|((name, _), mark)| (name.clone(), mark.clone()))
            .collect();
        let ty = substitute_type_parameters(text, &marked);
        let ty = self.in_scope_of(program, unit, &ty, true, &marks);
        let values: Vec<(String, String)> = names
            .iter()
            .zip(marks)
            .map(|((_, value), mark)| (mark, value.clone()))
            .collect();
        substitute_type_parameters(&ty, &values)
    }

    /// Rewrites the names in a piece of the source of `unit` so that they mean
    /// the same in the generated library. With `keep_visible`, see
    /// [`Self::source_text`]. The names in `except` stay as they are.
    pub fn in_scope_of(
        &mut self,
        program: &Program,
        unit: &Arc<Library>,
        text: &str,
        keep_visible: bool,
        except: &[String],
    ) -> String {
        let owner = unit.owner();
        if owner.uri == self.lib.uri {
            return text.to_string();
        }
        let b = text.as_bytes();
        let mut out = String::new();
        // The last byte written that is not white space.
        let mut previous = 0u8;
        let mut i = 0;
        while i < b.len() {
            let c = b[i];
            if matches!(c, b'\'' | b'"') {
                let mut j = i + 1;
                while j < b.len() && b[j] != c {
                    j += 1 + usize::from(b[j] == b'\\');
                }
                let j = (j + 1).min(b.len());
                out.push_str(&text[i..j]);
                (previous, i) = (c, j);
                continue;
            }
            if !starts_identifier(c) || previous == b'.' || i > 0 && is_word(b[i - 1]) {
                let end = (i + 1..=b.len())
                    .find(|n| text.is_char_boundary(*n))
                    .unwrap_or(b.len());
                out.push_str(&text[i..end]);
                if !matches!(c, b' ' | b'\n' | b'\t' | b'\r') {
                    previous = c;
                }
                i = end;
                continue;
            }
            let mut j = identifier_end(text, i);
            let mut name = &text[i..j];
            let mut prefix = None;
            if b.get(j) == Some(&b'.')
                && b.get(j + 1).is_some_and(|c| starts_identifier(*c))
                && owner
                    .info
                    .directives
                    .iter()
                    .any(|d| d.kind == DirectiveKind::Import && d.prefix.as_deref() == Some(name))
            {
                let end = identifier_end(text, j + 1);
                prefix = Some(name);
                name = &text[j + 1..end];
                j = end;
            }
            let is_label = prefix.is_none()
                && matches!(previous, b'(' | b',')
                && text[j..].trim_start_matches(' ').starts_with(':');
            let scoped = if except.iter().any(|e| e == name) {
                Some(name.to_string())
            } else if is_label {
                None
            } else {
                self.scoped_name(program, &owner, name, prefix, keep_visible)
            };
            out.push_str(scoped.as_deref().unwrap_or(&text[i..j]));
            (previous, i) = (b'a', j);
        }
        out
    }

    /// Whether `name`, which is `decl` in the scope of `owner`, is the same in the
    /// scope of the library whose code is generated.
    fn means_the_same_here(
        &self,
        program: &Program,
        owner: &Library,
        name: &str,
        prefix: Option<&str>,
        decl: Option<&Declaration>,
    ) -> bool {
        let Ok(here) = program.resolve(&self.lib, name, prefix) else {
            return false;
        };
        match (decl, here) {
            (Some(decl), Some(here)) => {
                here.name == decl.name && here.library.uri == decl.library.uri
            }
            // A name of dart:core, unless another `dart:` library may declare it.
            (None, None) => {
                let may_declare = |d: &Directive| {
                    d.kind == DirectiveKind::Import
                        && d.prefix.is_none()
                        && d.uri.starts_with("dart:")
                };
                prefix.is_none() && !owner.info.directives.iter().any(may_declare)
            }
            _ => false,
        }
    }

    /// The name that reaches `name` of the scope of `owner`. `None` when it is the
    /// one in the source.
    fn scoped_name(
        &mut self,
        program: &Program,
        owner: &Arc<Library>,
        name: &str,
        prefix: Option<&str>,
        keep_visible: bool,
    ) -> Option<String> {
        if prefix.is_none() && RESERVED_WORDS.contains(&name) {
            return None;
        }
        let decl = program.resolve(owner, name, prefix).ok().flatten();
        if keep_visible && self.means_the_same_here(program, owner, name, prefix, decl.as_ref()) {
            return None;
        }
        if let Some(decl) = decl {
            let declaring = decl.library.owner();
            if declaring.uri == self.lib.uri {
                return Some(name.to_string());
            }
            let uri = import_uri(&self.lib, &declaring);
            let p = match self.imports.iter().find(|(u, _)| *u == uri) {
                Some((_, p)) => p.clone(),
                None => {
                    let p = format!("_ngxs{}", self.imports.len());
                    self.imports.push((uri, p.clone()));
                    p
                }
            };
            return Some(format!("{p}.{name}"));
        }
        let key = format!("{}|{}", owner.uri, prefix.unwrap_or(""));
        if let Some((_, p)) = self.dart_scopes.iter().find(|(k, _)| *k == key) {
            return Some(format!("{p}.{name}"));
        }
        let p = format!("_ngxl{}", self.dart_scopes.len());
        if prefix.is_none() {
            self.dart_imports
                .push(format!("import 'dart:core' as {p};"));
        }
        for d in &owner.info.directives {
            if d.kind != DirectiveKind::Import
                || d.prefix.as_deref() != prefix
                || !d.uri.starts_with("dart:")
            {
                continue;
            }
            let names = |keyword: &str, l: &[String]| {
                if l.is_empty() {
                    String::new()
                } else {
                    format!(" {keyword} {}", l.join(", "))
                }
            };
            self.dart_imports.push(format!(
                "import '{}' as {p}{}{};",
                d.uri,
                names("show", &d.show),
                names("hide", &d.hide)
            ));
        }
        self.dart_scopes.push((key, p.clone()));
        Some(format!("{p}.{name}"))
    }
}
