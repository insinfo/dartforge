//! The editor's spelling of a file name and the disk's.
//!
//! On macOS a name outside ASCII has two spellings that open the same file
//! ([`dartforge_elements::file_name`]). The editor sends one (`ã`), a folder
//! of an HFS+ disk lists the other (`a` and a combining tilde). The server
//! works with the disk's: [`Spellings::incoming`] rewrites the URIs of each
//! message, and [`Spellings::outgoing`] gives the editor back the ones it
//! uses, so that an answer names the document the editor has open.
//!
//! On the other systems the two spellings are two files and nothing changes.

use dartforge_elements::file_name;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// Members that hold source text, never a URI.
const TEXTS: [&str; 4] = ["text", "newText", "insertText", "query"];

/// The spellings the editor uses that are not the disk's.
#[derive(Debug, Default)]
pub(crate) struct Spellings {
    /// The disk's URI, up to a segment → the editor's, up to the same one.
    /// Never holds a pair of equal spellings.
    editor: BTreeMap<String, String>,
}

impl Spellings {
    /// Rewrites the URIs of a message from the editor to the disk's spelling.
    pub(crate) fn incoming(&mut self, message: &mut Value) {
        if !file_name::SPELLINGS_ARE_ONE_FILE {
            return;
        }
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        // What is opened now has the spelling it is opened with.
        let opened = method == "textDocument/didOpen";
        // The watcher reports the disk's events, not a choice of the editor.
        let watched = method == "workspace/didChangeWatchedFiles";
        if opened || watched {
            file_name::forget();
        }
        if opened
            && let Some(uri) = message
                .pointer("/params/textDocument/uri")
                .and_then(Value::as_str)
        {
            self.editor.remove(&on_disk(uri).unwrap_or(uri.to_owned()));
        }
        let Some(params) = message.get_mut(if method.is_empty() {
            "result"
        } else {
            "params"
        }) else {
            return;
        };
        if let Some(root) = params.get_mut("rootPath")
            && let Some(path) = root.as_str()
            && let std::borrow::Cow::Owned(listed) = file_name::on_disk(Path::new(path))
        {
            *root = Value::from(listed.to_string_lossy().into_owned());
        }
        rewrite(params, &mut |uri| {
            let listed = on_disk(uri)?;
            if !watched {
                self.record(&listed, uri);
            }
            Some(listed)
        });
    }

    /// Rewrites the URIs of a message to the editor to the spelling it uses.
    pub(crate) fn outgoing(&self, message: &mut Value) {
        if !self.editor.is_empty() {
            rewrite(message, &mut |uri| self.for_editor(uri));
        }
    }

    /// The editor's spelling of one of the server's URIs, when it is another.
    fn for_editor(&self, uri: &str) -> Option<String> {
        if uri.is_ascii() && !uri.contains('%') {
            return None;
        }
        let mut end = uri.len();
        loop {
            if let Some(editor) = self.editor.get(&uri[..end]) {
                return Some(format!("{editor}{}", &uri[end..]));
            }
            end = uri[..end].rfind('/')?;
        }
    }

    /// Remembers how the editor spells each segment of `listed`.
    fn record(&mut self, listed: &str, given: &str) {
        let ends = |uri: &str| -> Vec<usize> {
            let inner = uri.match_indices('/').map(|(i, _)| i).skip(3);
            inner.chain([uri.len()]).collect()
        };
        let (listed_ends, given_ends) = (ends(listed), ends(given));
        if listed_ends.len() != given_ends.len() {
            return;
        }
        for (l, g) in listed_ends.into_iter().zip(given_ends) {
            let (l, g) = (&listed[..l], &given[..g]);
            // A segment with one spelling adds nothing to its folder's entry.
            if last(l) != last(g) {
                self.editor.insert(l.to_owned(), g.to_owned());
            }
        }
    }
}

fn last(uri: &str) -> &str {
    uri.rsplit('/').next().unwrap_or(uri)
}

/// Replaces every `file:` URI of `value` for which `change` has another one,
/// among the member names too (the `changes` of a workspace edit).
fn rewrite(value: &mut Value, change: &mut impl FnMut(&str) -> Option<String>) {
    match value {
        Value::String(text) if text.starts_with("file:") => {
            if let Some(new) = change(text) {
                *text = new;
            }
        }
        Value::Array(items) => {
            for item in items {
                rewrite(item, change);
            }
        }
        Value::Object(members) => {
            for (name, member) in members.iter_mut() {
                if !TEXTS.contains(&name.as_str()) {
                    rewrite(member, change);
                }
            }
            if members.keys().any(|name| name.starts_with("file:")) {
                *members = std::mem::take(members)
                    .into_iter()
                    .map(|(name, member)| {
                        let new = name.starts_with("file:").then(|| change(&name)).flatten();
                        (new.unwrap_or(name), member)
                    })
                    .collect();
            }
        }
        _ => {}
    }
}

/// `uri` with its names as the disk lists them; `None` when they already are.
/// The segments that have one spelling keep the editor's encoding.
pub(crate) fn on_disk(uri: &str) -> Option<String> {
    if !file_name::SPELLINGS_ARE_ONE_FILE || (uri.is_ascii() && !uri.contains('%')) {
        return None;
    }
    let path = url::Url::parse(uri).ok()?.to_file_path().ok()?;
    let std::borrow::Cow::Owned(listed) = file_name::on_disk(&path) else {
        return None;
    };
    let listed = url::Url::from_file_path(listed).ok()?.to_string();
    let (new, old): (Vec<&str>, Vec<&str>) =
        (listed.split('/').collect(), uri.split('/').collect());
    if new.len() != old.len() {
        return Some(listed);
    }
    let decoded = |s: &str| percent_encoding::percent_decode_str(s).collect::<Vec<u8>>();
    let segments: Vec<&str> = new
        .iter()
        .zip(&old)
        .map(|(new, old)| {
            if decoded(new) == decoded(old) {
                *old
            } else {
                *new
            }
        })
        .collect();
    Some(segments.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_answer_uses_the_editors_spelling() {
        let mut s = Spellings::default();
        s.record(
            "file:///p/ac%CC%A7a%CC%83o/lib/e%CC%81.dart",
            "file:///p/a%C3%A7%C3%A3o/lib/%C3%A9.dart",
        );
        let mut m = json!({"result": {
            "uri": "file:///p/ac%CC%A7a%CC%83o/lib/e%CC%81.dart",
            "text": "file:///p/ac%CC%A7a%CC%83o",
            "changes": {"file:///p/ac%CC%A7a%CC%83o/lib/b.dart": []},
            "other": ["file:///p/ac%CC%A7a%CC%83o2/b.dart", "file:///p/a.dart"],
        }});
        s.outgoing(&mut m);
        assert_eq!(
            m,
            json!({"result": {
                "uri": "file:///p/a%C3%A7%C3%A3o/lib/%C3%A9.dart",
                "text": "file:///p/ac%CC%A7a%CC%83o",
                "changes": {"file:///p/a%C3%A7%C3%A3o/lib/b.dart": []},
                "other": ["file:///p/ac%CC%A7a%CC%83o2/b.dart", "file:///p/a.dart"],
            }})
        );
    }

    #[test]
    fn a_plain_uri_is_left_alone() {
        let mut s = Spellings::default();
        let message = json!({"method": "textDocument/hover", "params": {"textDocument": {"uri": "file:///a%20b/c.dart"}}});
        let mut m = message.clone();
        s.incoming(&mut m);
        assert_eq!(m, message);
        assert!(s.editor.is_empty());
    }
}
