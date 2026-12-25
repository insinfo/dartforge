//! The classes that the SDK binds to JavaScript ones (`getNativeClasses`).

use super::Check;
use rustc_hash::FxHashMap as HashMap;
use std::path::Path;

/// The files of `dart2js`'s platform with `@Native` classes, in the order in
/// which one name wins over another.
const FILES: [(&str, &str); 7] = [
    (
        "dart:_native_typed_data",
        "_internal/js_runtime/lib/native_typed_data.dart",
    ),
    ("dart:html", "html/dart2js/html_dart2js.dart"),
    (
        "dart:indexed_db",
        "indexed_db/dart2js/indexed_db_dart2js.dart",
    ),
    ("dart:svg", "svg/dart2js/svg_dart2js.dart"),
    ("dart:web_audio", "web_audio/dart2js/web_audio_dart2js.dart"),
    ("dart:web_gl", "web_gl/dart2js/web_gl_dart2js.dart"),
    ("dart:web_sql", "web_sql/dart2js/web_sql_dart2js.dart"),
];

impl Check<'_> {
    /// The class of the SDK bound to the JavaScript class `name`, and its
    /// library. The whole platform counts, imported or not, so the files are
    /// read, at the first class that needs to know.
    pub(super) fn native_class(&mut self, name: &str) -> Option<(String, String)> {
        let p = self.eval.program;
        let natives = self.natives.get_or_insert_with(|| {
            let mut natives = HashMap::default();
            let core = p.core.map(|c| p.library(c).units[0]);
            // `<lib>/core/core.dart`.
            let Some(lib) = core
                .and_then(|u| p.unit(u).path.as_deref())
                .and_then(Path::parent)
                .and_then(Path::parent)
            else {
                return natives;
            };
            for (uri, file) in FILES {
                if let Ok(text) = std::fs::read_to_string(lib.join(file)) {
                    scan(uri, &text, &mut natives);
                }
            }
            natives
        });
        natives.get(name).cloned()
    }
}

/// Reads `@Native("A,B")` and the class declared after it.
fn scan(uri: &str, text: &str, natives: &mut HashMap<String, (String, String)>) {
    for (at, _) in text.match_indices("\n@Native(") {
        let rest = &text[at + "\n@Native(".len()..];
        let Some(quote) = rest.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
            continue;
        };
        let Some((names, rest)) = rest[1..].split_once(quote) else {
            continue;
        };
        let class = rest.lines().find_map(|line| {
            let (_, after) = line.split_once("class ")?;
            let end = after
                .find(|c: char| !c.is_alphanumeric() && c != '_' && c != '$')
                .unwrap_or(after.len());
            (end > 0 && !line.trim_start().starts_with('/')).then(|| &after[..end])
        });
        if let Some(class) = class {
            for name in names.split(',') {
                natives.insert(name.to_owned(), (class.to_owned(), uri.to_owned()));
            }
        }
    }
}
