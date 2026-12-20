//! Paths of the file system as `file:` URIs, on every system.

use std::borrow::Cow;
use std::io;
use std::path::{Path, PathBuf};

/// The start of a Windows path that the system does not interpret.
const VERBATIM: &str = r"\\?\";

/// The text of a Windows path without the prefix that `canonicalize` adds.
fn plain(text: &str) -> Cow<'_, str> {
    let Some(rest) = text.strip_prefix(VERBATIM) else {
        return Cow::Borrowed(text);
    };
    match rest.strip_prefix(r"UNC\") {
        Some(share) => Cow::Owned(format!(r"\\{share}")),
        None => Cow::Borrowed(rest),
    }
}

/// `text` with the letter of its drive in upper case, where `at` is the place of
/// the letter. Windows does not tell `c:` from `C:`, and tools write both.
fn with_upper_drive(text: String, at: usize) -> String {
    match text.as_bytes().get(at..at + 2) {
        Some([letter, b':']) if letter.is_ascii_lowercase() => {
            let letter = letter.to_ascii_uppercase() as char;
            format!("{}{letter}{}", &text[..at], &text[at + 1..])
        }
        _ => text,
    }
}

/// The only spelling of a path that this crate compares with others.
fn spelled(text: &str, windows: bool) -> String {
    if windows {
        with_upper_drive(plain(text).into_owned(), 0)
    } else {
        text.to_string()
    }
}

fn spelled_uri(uri: String, windows: bool) -> String {
    const LOCAL: &str = "file:///";
    if windows && uri.starts_with(LOCAL) {
        with_upper_drive(uri, LOCAL.len())
    } else {
        uri
    }
}

/// The path without the prefix that `canonicalize` adds on Windows and with the
/// letter of the drive in upper case.
pub fn normal(path: PathBuf) -> PathBuf {
    match path.to_str() {
        Some(text) if cfg!(windows) => PathBuf::from(spelled(text, true)),
        _ => path,
    }
}

/// A URI as [`file_uri`] writes it: with the letter of the drive in upper case.
pub fn normal_uri(uri: String) -> String {
    spelled_uri(uri, cfg!(windows))
}

/// The absolute path without symbolic links.
///
/// # Errors
///
/// Returns an error when the path does not exist.
pub fn canonical(path: &Path) -> io::Result<PathBuf> {
    path.canonicalize().map(normal)
}

fn uri_of_text(text: &str, windows: bool) -> String {
    if !windows {
        return format!("file://{text}");
    }
    let text = spelled(text, true).replace('\\', "/");
    match text.strip_prefix("//") {
        Some(share) => format!("file://{share}"),
        None => format!("file:///{text}"),
    }
}

fn text_of_uri(uri: &str, windows: bool) -> Option<String> {
    let rest = uri.strip_prefix("file://")?;
    if !windows {
        return Some(rest.to_string());
    }
    Some(match rest.strip_prefix('/') {
        Some(local) => local.to_string(),
        None => format!("//{rest}"),
    })
}

/// The `file:` URI of an absolute path, without escapes.
pub fn file_uri(path: &Path) -> String {
    uri_of_text(&path.to_string_lossy(), cfg!(windows))
}

/// The path that a URI of [`file_uri`] names, with `/` between its parts.
pub fn file_path(uri: &str) -> Option<String> {
    text_of_uri(uri, cfg!(windows))
}

/// The path of a URI with the escapes that `Uri.file` of Dart writes.
pub fn escaped(path: &str) -> Cow<'_, str> {
    let is_plain = |b: u8| b.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/".contains(&b);
    if path.bytes().all(is_plain) {
        return Cow::Borrowed(path);
    }
    let mut out = String::with_capacity(path.len() + 8);
    for b in path.bytes() {
        if is_plain(b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    Cow::Owned(out)
}

/// The path with the separators of the system.
pub fn native(path: &Path) -> PathBuf {
    path.components().collect()
}

#[cfg(test)]
mod tests {
    use super::{escaped, spelled, spelled_uri, text_of_uri, uri_of_text};

    #[test]
    fn a_path_survives_the_trip_through_its_uri() {
        for (path, uri, back, windows) in [
            ("/a/b.dart", "file:///a/b.dart", "/a/b.dart", false),
            (r"C:\a\b.dart", "file:///C:/a/b.dart", "C:/a/b.dart", true),
            (r"\\?\C:\a b", "file:///C:/a b", "C:/a b", true),
            (r"\\?\UNC\srv\s\a", "file://srv/s/a", "//srv/s/a", true),
            (r"\\srv\s\a", "file://srv/s/a", "//srv/s/a", true),
        ] {
            assert_eq!(uri_of_text(path, windows), uri);
            assert_eq!(text_of_uri(uri, windows).as_deref(), Some(back));
        }
    }

    #[test]
    fn a_path_has_the_escapes_of_dart() {
        assert_eq!(escaped("lib/a-b_c.dart"), "lib/a-b_c.dart");
        assert_eq!(
            escaped("a b/\u{e9}%[1].html"),
            "a%20b/%C3%A9%25%5B1%5D.html"
        );
    }

    #[test]
    fn the_letter_of_a_drive_has_one_spelling() {
        for path in [r"c:\a\b", r"C:\a\b", r"\\?\c:\a\b"] {
            assert_eq!(uri_of_text(path, true), "file:///C:/a/b");
            assert_eq!(spelled(path, true), r"C:\a\b");
        }
        for (uri, normal, windows) in [
            ("file:///c:/a/c:/b", "file:///C:/a/c:/b", true),
            ("file:///C:/a", "file:///C:/a", true),
            ("file://server/share", "file://server/share", true),
            ("package:c/c.dart", "package:c/c.dart", true),
            // Elsewhere it is the name of a directory.
            ("file:///c:/a", "file:///c:/a", false),
        ] {
            assert_eq!(spelled_uri(uri.to_string(), windows), normal);
        }
        assert_eq!(spelled("c:/a", false), "c:/a");
        assert_eq!(spelled("", true), "");
    }
}
