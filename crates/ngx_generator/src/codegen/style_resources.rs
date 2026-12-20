//! The files that the `url()`s of a style sheet name.
//!
//! The official compiler does what the Angular CLI does with them
//! (`css-resource-plugin.ts` of `@angular/build`), with the names of the `file`
//! loader and the text of the `dataurl` loader of esbuild 0.28.2. In a package
//! with a `web` directory, the generated code names a copy of the file in
//! `web/media`, unless it is already in `web`. A package without one is a
//! library: the file goes inside the style sheet.

use std::borrow::Cow;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rustc_hash::FxHashMap;

use super::css_urls::{Malformed, rewrite, urls};
use super::node_modules::{self, Package};
use super::record_resource;
use crate::fingerprint::{self, FileState, Kind, xx_hash_64};
use crate::paths;
use crate::program::PackageResolver;

/// The directory of `web` with the copies.
pub(crate) const MEDIA: &str = "media";

/// A file that a style sheet names.
#[derive(Debug)]
struct Asset {
    /// Its name in the media directory.
    name: String,
    /// The file itself, in a library.
    data: Option<String>,
}

/// What was at a path, then.
type Known<T> = Mutex<FxHashMap<String, (FileState, Option<Arc<T>>)>>;

/// What is known of the files of a package that style sheets name.
pub(crate) struct StyleResources {
    /// The path of the `web` directory, if the package has it.
    web: String,
    web_state: FileState,
    assets: Known<Asset>,
    packages: Known<Package>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A copy that the media directory needs.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Media {
    /// The name of the copy.
    pub name: String,
    /// The path of the file.
    pub source: String,
}

/// A URL that names no file: its place in the style sheet and the warning.
pub(super) struct Unresolved {
    pub at: usize,
    pub message: String,
}

/// Why the URLs of a sheet are not resolved: the official compiler writes the
/// sheet again with a port of esbuild.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refused {
    Malformed,
    Import,
}

/// What a URL names.
enum Found {
    File(String, Arc<Asset>),
    /// Nothing: a package says that browsers do without the file.
    Disabled,
}

impl From<Malformed> for Refused {
    fn from(_: Malformed) -> Self {
        Refused::Malformed
    }
}

#[derive(Default)]
pub(super) struct Resolved {
    /// The new text, if it changed.
    pub css: Option<String>,
    pub media: Vec<Media>,
    pub unresolved: Vec<Unresolved>,
}

/// Whether a URL does not name a file of the project.
fn is_external(url: &str) -> bool {
    if url.is_empty() || url.starts_with(['/', '#']) {
        return true;
    }
    if url.starts_with("data:") || url.starts_with("chrome:") {
        return true;
    }
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    if let Some((scheme, rest)) = url.split_once(':') {
        if !scheme.is_empty() && scheme.chars().all(is_word) && rest.starts_with("//") {
            return true;
        }
        let mut chars = scheme.chars();
        let has_scheme = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
            && chars.all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c));
        return has_scheme && scheme != "package";
    }
    false
}

/// Where the query or the fragment of a URL starts.
fn suffix_start(url: &str) -> usize {
    let first = url.chars().next().map_or(0, char::len_utf8);
    let rest = &url[first..];
    rest.find(['?', '#']).map_or(url.len(), |i| first + i)
}

pub(super) fn is_absolute(path: &str) -> bool {
    path.starts_with('/') || Path::new(path).is_absolute()
}

/// `path` from `directory`, without `.` and `..`.
pub(super) fn join(directory: &str, path: &str) -> String {
    let text = if path.is_empty() || is_absolute(path) {
        Cow::Borrowed(if path.is_empty() { directory } else { path })
    } else {
        Cow::Owned(format!("{directory}/{path}"))
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in text.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    let root = if text.starts_with("//") {
        "//"
    } else if text.starts_with('/') {
        "/"
    } else {
        ""
    };
    format!("{root}{}", parts.join("/"))
}

/// The directory that holds `path`.
pub(super) fn parent(path: &str) -> &str {
    match path.rfind('/') {
        Some(0) => "/",
        Some(i) => &path[..i],
        None => "",
    }
}

fn is_within(directory: &str, path: &str) -> bool {
    path.strip_prefix(directory)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// The name of the file without its extension, and the extension.
fn split_name(path: &str) -> (&str, &str) {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rfind('.') {
        Some(i) if i > 0 => name.split_at(i),
        _ => (name, ""),
    }
}

/// The URL of a file of `web`, from the document.
fn url_in_web(web: &str, path: &str) -> String {
    let mut url = String::from("./");
    for c in path[web.len() + 1..].chars() {
        match c {
            '%' | '?' | '#' => url.push_str(&format!("%{:02X}", u32::from(c))),
            _ => url.push(c),
        }
    }
    url
}

/// The first characters of the hash of a file, as esbuild writes them.
pub(crate) fn asset_hash(contents: &[u8]) -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let hash = xx_hash_64(contents);
    (0..8)
        .map(|i| ALPHABET[(hash >> (59 - 5 * i) & 31) as usize] as char)
        .collect()
}

/// The hash in the name of a copy.
pub(crate) fn hash_in_name(name: &str) -> Option<&str> {
    let is_hash =
        |s: &str| s.len() == 8 && s.bytes().all(|b| matches!(b, b'A'..=b'Z' | b'2'..=b'7'));
    let hash_of = |stem: &'_ str| -> Option<usize> {
        let dash = stem.len().checked_sub(9)?;
        (stem.is_char_boundary(dash) && stem[dash..].starts_with('-') && is_hash(&stem[dash + 1..]))
            .then_some(dash + 1)
    };
    let stem = name.rfind('.').map(|i| &name[..i]);
    let at = stem.and_then(hash_of).or_else(|| hash_of(name))?;
    Some(&name[at..at + 8])
}

fn mime_type(extension: &str) -> &'static str {
    match extension.to_ascii_lowercase().as_str() {
        ".css" => "text/css;charset=utf-8",
        ".htm" | ".html" => "text/html;charset=utf-8",
        ".js" | ".mjs" => "text/javascript;charset=utf-8",
        ".json" => "application/json;charset=utf-8",
        ".markdown" | ".md" => "text/markdown;charset=utf-8",
        ".xhtml" => "application/xhtml+xml;charset=utf-8",
        ".xml" => "text/xml;charset=utf-8",
        ".avif" => "image/avif",
        ".gif" => "image/gif",
        ".ico" => "image/x-icon",
        ".jpeg" | ".jpg" => "image/jpeg",
        ".png" => "image/png",
        ".svg" => "image/svg+xml",
        ".webp" => "image/webp",
        ".eot" => "application/vnd.ms-fontobject",
        ".otf" => "font/otf",
        ".sfnt" => "font/sfnt",
        ".ttf" => "font/ttf",
        ".woff" => "font/woff",
        ".woff2" => "font/woff2",
        ".pdf" => "application/pdf",
        ".wasm" => "application/wasm",
        ".webmanifest" => "application/manifest+json",
        _ => "application/octet-stream",
    }
}

fn base64(bytes: &[u8], out: &mut String) {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for group in bytes.chunks(3) {
        let byte = |i: usize| u32::from(group.get(i).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            out.push(if i <= group.len() {
                ALPHABET[(bits >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
}

/// The shorter of the two `data:` URLs of a file: in base64 or as text.
fn data_url(path: &str, contents: &[u8]) -> String {
    let mime = mime_type(split_name(path).1);
    let encoded_len = format!("data:{mime};base64,").len() + contents.len().div_ceil(3) * 4;
    let text = std::str::from_utf8(contents).ok();
    if let Some(text) = text.filter(|t| !t.starts_with('\u{feff}')) {
        let mut out = format!("data:{mime},");
        // Trailing spaces and control characters have to be escaped.
        let is_kept = |b: &u8| *b > 0x20 || matches!(b, b'\t' | b'\n' | b'\r');
        let trailing = contents.iter().rposition(is_kept).map_or(0, |i| i + 1);
        for (i, c) in text.char_indices() {
            let is_hex = |i: usize| contents.get(i).is_some_and(u8::is_ascii_hexdigit);
            if matches!(c, '\t' | '\n' | '\r' | '#')
                || i >= trailing
                || (c == '%' && is_hex(i + 1) && is_hex(i + 2))
            {
                out.push_str(&format!("%{:02X}", u32::from(c)));
            } else {
                out.push(c);
            }
        }
        if out.len() < encoded_len {
            return out;
        }
    }
    let mut out = format!("data:{mime};base64,");
    base64(contents, &mut out);
    out
}

impl StyleResources {
    /// The resources of the package at `root`.
    pub fn of(root: &Path) -> Self {
        let web = root.join("web");
        StyleResources {
            web_state: FileState::entry(&web),
            web: paths::file_path(&paths::file_uri(&web)).unwrap_or_default(),
            assets: Mutex::default(),
            packages: Mutex::default(),
        }
    }

    /// The `web` directory, when the package has one.
    pub fn web(&self) -> Option<&str> {
        (self.web_state.kind == Kind::Directory).then_some(self.web.as_str())
    }

    /// Whether the package came to be an application, or a library.
    pub fn is_stale(&self) -> bool {
        FileState::entry(self.web.as_ref()) != self.web_state
    }

    /// Forgets the files.
    pub fn forget(&mut self) {
        *lock(&self.assets) = FxHashMap::default();
        *lock(&self.packages) = FxHashMap::default();
    }

    /// What `read` makes of the file at `path`. The style sheet depends on it.
    fn known<T>(
        &self,
        known: &Known<T>,
        path: &str,
        read: impl FnOnce() -> (FileState, Option<T>),
    ) -> Option<Arc<T>> {
        let found = lock(known).get(path).cloned();
        let (state, value) = found.unwrap_or_else(|| {
            let (state, value) = read();
            let mut known = lock(known);
            let entry = known.entry(path.to_string());
            entry.or_insert((state, value.map(Arc::new))).clone()
        });
        record_resource(path, state);
        value
    }

    fn asset(&self, path: &str) -> Option<Arc<Asset>> {
        self.known(&self.assets, path, || {
            let (state, contents) = fingerprint::read(path.as_ref());
            let asset = contents.map(|contents| {
                let (stem, extension) = split_name(path);
                Asset {
                    name: format!("{stem}-{}{extension}", asset_hash(&contents)),
                    data: self.web().is_none().then(|| data_url(path, &contents)),
                }
            });
            (state, asset)
        })
    }

    /// The `package.json` of `directory`.
    pub(super) fn package(&self, directory: &str) -> Option<Arc<Package>> {
        let path = join(directory, "package.json");
        self.known(&self.packages, &path, || {
            let (state, text) = fingerprint::read_text(path.as_ref());
            (state, text.and_then(|text| Package::read(&text)))
        })
    }

    /// Whether there is a file at `path`. The style sheet depends on the answer.
    pub(super) fn is_file(&self, path: &str) -> bool {
        self.asset(path).is_some()
    }

    /// The file that `url` names in a style sheet of `directory`.
    fn find(&self, packages: &PackageResolver, directory: &str, url: &str) -> Option<Found> {
        let file = |path: String| self.asset(&path).map(|asset| Found::File(path, asset));
        if url.starts_with("package:") {
            return file(join("/", &packages.file_path(url)?));
        }
        let path = join(directory, url);
        if !node_modules::is_remapped(self, &path) {
            let found = file(path);
            if found.is_some() || url.starts_with(['.', '~', '^']) {
                return found;
            }
        }
        let found = node_modules::resolve(self, url, directory)?;
        if found.disabled {
            return Some(Found::Disabled);
        }
        file(found.path)
    }

    /// Whether the server finds the URL: in `web`, or in a package by the path
    /// that development servers give it.
    fn is_published(&self, packages: &PackageResolver, url: &str) -> bool {
        let path = &url[..suffix_start(url)];
        let path = decode_component(path).unwrap_or_else(|| path.to_string());
        if let Some(rest) = path.strip_prefix("packages/")
            && let Some(file) = packages.file_path(&format!("package:{rest}"))
            && self.is_file(&join("/", &file))
        {
            return true;
        }
        self.web()
            .is_some_and(|web| self.is_file(&join(web, &path)))
    }

    /// Resolves the URLs of a style sheet of `directory`.
    pub(super) fn resolve(
        &self,
        packages: &PackageResolver,
        css: &str,
        directory: &str,
    ) -> Result<Resolved, Refused> {
        let mut out = Resolved::default();
        let urls = urls(css)?;
        if !urls.imports.is_empty() || !urls.resources.is_empty() {
            record_resource(&self.web, self.web_state);
        }
        for u in &urls.imports {
            let url = u.text.as_ref();
            if let Some(data) = url.strip_prefix("data:") {
                let kind = data.split_once(',').map(|(kind, _)| kind);
                if kind.is_some_and(|k| k.split(';').next() == Some("text/css")) {
                    return Err(Refused::Import);
                }
                continue;
            }
            // `#name` can be in the `imports` of a `package.json`.
            if is_external(url) && !url.starts_with('#') {
                continue;
            }
            let path = &url[..suffix_start(url)];
            if self.find(packages, directory, url).is_some()
                || self.find(packages, directory, path).is_some()
            {
                return Err(Refused::Import);
            }
            if !self.is_published(packages, url) {
                let message = unresolved(url);
                out.unresolved.push(Unresolved {
                    at: u.start,
                    message,
                });
            }
        }
        out.css = rewrite(css, &urls.resources, |u| {
            let url = u.text.as_ref();
            if is_external(url) {
                return None;
            }
            let mut suffix = "";
            let mut found = self.find(packages, directory, url);
            if found.is_none() {
                let (path, rest) = url.split_at(suffix_start(url));
                if !rest.is_empty() {
                    suffix = rest;
                    found = self.find(packages, directory, path);
                }
            }
            let (path, asset) = match found {
                Some(Found::File(path, asset)) => (path, asset),
                Some(Found::Disabled) => return Some(String::new()),
                None => {
                    if !self.is_published(packages, url) {
                        let message = unresolved(url);
                        out.unresolved.push(Unresolved {
                            at: u.start,
                            message,
                        });
                    }
                    return None;
                }
            };
            let Some(web) = self.web() else {
                let data = asset.data.clone().unwrap_or_default();
                return Some(if suffix.starts_with('#') {
                    data + suffix
                } else {
                    data
                });
            };
            if is_within(web, &path) {
                let written = &url[..url.len() - suffix.len()];
                // It may already be relative to the document.
                if join(web, written) == path {
                    return None;
                }
                return Some(url_in_web(web, &path) + suffix);
            }
            let copy = url_in_web(web, &format!("{web}/{MEDIA}/{}", asset.name));
            if !out.media.iter().any(|m| m.name == asset.name) {
                out.media.push(Media {
                    name: asset.name.clone(),
                    source: path,
                });
            }
            Some(copy + suffix)
        });
        Ok(out)
    }
}

fn unresolved(url: &str) -> String {
    let hint = match url.as_bytes()[0] {
        b'~' => " You can remove the tilde and use a relative path to reference it.",
        b'^' => " You can remove the caret.",
        _ => "",
    };
    format!(
        "Could not resolve \"{url}\": it is not a file relative to the stylesheet or in a package, \
         and the URL is left as it is.{hint}"
    )
}

/// `Uri.decodeComponent` of Dart. `None` when an escape is wrong.
pub(super) fn decode_component(text: &str) -> Option<String> {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        if b != b'%' {
            out.push(b);
            continue;
        }
        let mut digit = || char::from(bytes.next()?).to_digit(16);
        out.push((digit()? * 16 + digit()?) as u8);
    }
    Some(String::from_utf8_lossy(&out).into_owned())
}

#[cfg(test)]
mod tests {
    use super::{asset_hash, data_url, hash_in_name, is_external, join, suffix_start};

    /// The values are those of the tests of the official compiler, which come from
    /// esbuild.
    #[test]
    fn hashes_files_as_esbuild_does() {
        for (n, hash) in [
            (0, "55DNWN2R"),
            (3, "K3TJK5RS"),
            (4, "YYGRLMPD"),
            (8, "HWS4PKRG"),
            (31, "JJ2PHIND"),
            (32, "RVL5NJDH"),
            (33, "MLE72IPN"),
            (100, "56QK2LJ6"),
        ] {
            let bytes: Vec<u8> = (0..n).map(|i: u32| (i * 31 + 7) as u8).collect();
            assert_eq!(asset_hash(&bytes), hash, "{n} bytes");
        }
        assert_eq!(asset_hash(b"<svg/>"), "YOVI65JH");
    }

    #[test]
    fn finds_the_hash_in_a_name() {
        for (name, hash) in [
            ("font.min-3KIEXZKG.woff2", Some("3KIEXZKG")),
            ("LICENSE-3KIEXZKG", Some("3KIEXZKG")),
            ("icon.svg", None),
            ("my-icon.svg", None),
            ("é-3KIEXZK.svg", None),
        ] {
            assert_eq!(hash_in_name(name), hash, "{name}");
        }
    }

    #[test]
    fn writes_the_shortest_data_url() {
        for (path, contents, url) in [
            (
                "a.svg",
                b"<p fill=\"#f00\" d=\"0%20 0%\"/>\n ".as_slice(),
                "data:image/svg+xml,<p fill=\"%23f00\" d=\"0%2520 0%\"/>%0A%20",
            ),
            ("a.PNG", &[0x89, 0x50, 0x4e], "data:image/png;base64,iVBO"),
            ("a.gif", &[0x89, 0x50], "data:image/gif;base64,iVA="),
            ("a.xyz", b"", "data:application/octet-stream,"),
        ] {
            assert_eq!(data_url(path, contents), url);
        }
    }

    #[test]
    fn tells_the_urls_that_name_a_file() {
        for url in [
            "", "/x", "//x/y", "http://x", "data:,", "#a", "blob:x", "a-b:c",
        ] {
            assert!(is_external(url), "{url}");
        }
        for url in ["x.png", "./x:y", "package:a/b.png", "1:x", "~a"] {
            assert!(!is_external(url), "{url}");
        }
        assert_eq!(suffix_start("a.eot?#iefix"), 5);
        assert_eq!(suffix_start("?a"), 2);
        assert_eq!(join("/a/b", "../c/./d.png"), "/a/c/d.png");
        assert_eq!(join("C:/a", "b//c"), "C:/a/b/c");
        assert_eq!(join("/a", "/../b"), "/b");
    }
}
