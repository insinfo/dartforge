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

/// The absolute path without symbolic links.
///
/// # Errors
///
/// Returns an error when the path does not exist.
pub fn canonical(path: &Path) -> io::Result<PathBuf> {
    let path = path.canonicalize()?;
    Ok(match path.to_str() {
        Some(text) if cfg!(windows) => PathBuf::from(&*plain(text)),
        _ => path,
    })
}

fn uri_of_text(text: &str, windows: bool) -> String {
    if !windows {
        return format!("file://{text}");
    }
    let text = plain(text).replace('\\', "/");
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

/// The path with the separators of the system.
pub fn native(path: &Path) -> PathBuf {
    path.components().collect()
}

#[cfg(test)]
mod tests {
    use super::{text_of_uri, uri_of_text};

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
}
