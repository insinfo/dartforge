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

use super::node_modules::{self, Package};
use super::record_resource;
use crate::css::{Url, css_of_data_url, shortest_data_url};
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
    /// Whether the condition `production` of packages is taken instead of
    /// `development`.
    pub production: bool,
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

/// What a URL names.
enum Found {
    File(String, Arc<Asset>),
    /// Nothing: a package says that browsers do without the file.
    Disabled,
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
pub(crate) fn join(directory: &str, path: &str) -> String {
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

pub(crate) fn is_within(directory: &str, path: &str) -> bool {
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

/// `relativeUrl` of the official compiler: the URL of the file at `path` from
/// the directory `from`, with `%`, `?` and `#` escaped.
fn relative_url(path: &str, from: &str) -> String {
    let relative = relative(path, from);
    let mut url = String::with_capacity(relative.len() + 2);
    for c in relative.chars() {
        match c {
            '%' | '?' | '#' => url.push_str(&format!("%{:02X}", u32::from(c))),
            _ => url.push(c),
        }
    }
    if url.starts_with("../") {
        url
    } else {
        format!("./{url}")
    }
}

/// The first characters of the hash of a file, as esbuild writes them.
pub(crate) fn asset_hash(contents: &[u8]) -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let hash = xx_hash_64(contents);
    (0..8)
        .map(|i| ALPHABET[(hash >> (59 - 5 * i) & 31) as usize] as char)
        .collect()
}

/// The name of a copy without its hash (`unhashedMediaFileName`).
pub(crate) fn unhashed_name(name: &str) -> String {
    let Some(hash) = hash_in_name(name) else {
        return name.to_string();
    };
    let marker = format!("-{hash}");
    match name.rfind(&marker) {
        Some(at) => format!("{}{}", &name[..at], &name[at + marker.len()..]),
        None => name.to_string(),
    }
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

fn data_url(path: &str, contents: &[u8]) -> String {
    shortest_data_url(mime_type(split_name(path).1), contents)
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
            production: false,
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

    /// Notes that a style sheet depends on whether the package is an application.
    pub(super) fn record_web(&self) {
        record_resource(&self.web, self.web_state);
    }
}

/// The directories of a style sheet, for its URLs.
#[derive(Clone, Debug)]
pub(super) struct Base {
    pub directory: String,
    /// Whether the style sheet is in a `data:` URL: nothing is relative to it.
    pub in_data_url: bool,
}

/// What an `@import` names.
pub(super) enum Import {
    File(String),
    /// Nothing: a package says that browsers do without the file.
    Disabled,
    /// The URL has the style sheet.
    Data(String),
}

/// Resolves the URLs of a style sheet, and of the ones that it imports.
pub(super) struct Resolver<'a> {
    pub resources: &'a StyleResources,
    /// How the URLs of the media are written (`deployUrl`, `outputPath.media`,
    /// `outputHashing` of the application output).
    pub urls: &'a crate::application::MediaUrls,
    pub packages: &'a PackageResolver,
    /// The directory of the style sheet that is not imported.
    pub directory: &'a str,
    /// Whether that style sheet is a global one of `web/`: its URLs are relative
    /// to its own file, and not to the document.
    pub global: bool,
    pub media: Vec<Media>,
}

impl Resolver<'_> {
    /// `url` of a style sheet of `base`, as the first style sheet would write it.
    fn rebased(&self, base: &Base, url: &str) -> String {
        if base.directory == self.directory {
            return url.to_string();
        }
        format!("{}/{url}", relative(&base.directory, self.directory))
    }

    fn find(&self, base: &Base, url: &str) -> Option<Found> {
        if base.in_data_url && !url.starts_with("package:") {
            return None;
        }
        self.resources.find(self.packages, &base.directory, url)
    }

    fn is_published(&self, base: &Base, url: &str) -> bool {
        !base.in_data_url && self.resources.is_published(self.packages, url)
    }

    /// The style sheet that an `@import` names. `None` when the browser loads it.
    /// `warn` gets what is wrong.
    pub fn import(&self, base: &Base, url: &str, warn: impl FnOnce(String)) -> Option<Import> {
        if url.starts_with("data:") {
            return match css_of_data_url(url)? {
                Ok(_) => Some(Import::Data(url.to_string())),
                Err(message) => {
                    warn(format!("Could not load data URL: {message}"));
                    None
                }
            };
        }
        // `#name` can be in the `imports` of a `package.json`.
        if is_external(url) && !url.starts_with('#') {
            return None;
        }
        let path = &url[..suffix_start(url)];
        match self.find(base, url).or_else(|| self.find(base, path)) {
            Some(Found::File(path, _)) => Some(Import::File(path)),
            Some(Found::Disabled) => Some(Import::Disabled),
            None => {
                if !self.is_published(base, &self.rebased(base, url)) {
                    warn(unresolved(url));
                }
                None
            }
        }
    }

    /// The URL of the file at `path`, a file of `web`, from the document, or from
    /// the CSS file of a global style sheet.
    fn url_from_css(&self, web: &str, path: &str) -> String {
        if self.global {
            relative_url(path, self.directory)
        } else {
            url_in_web(web, path)
        }
    }

    /// What is written for `url`.
    pub fn rewrite(
        &mut self,
        base: &Base,
        url: &str,
        kind: Url,
        warn: impl FnOnce(String),
    ) -> String {
        if kind == Url::Unused || is_external(url) {
            return url.to_string();
        }
        let rebased = self.rebased(base, url);
        if kind == Url::Import {
            return rebased;
        }
        let mut suffix = "";
        let mut found = self.find(base, url);
        if found.is_none() {
            let (path, rest) = url.split_at(suffix_start(url));
            if !rest.is_empty() {
                suffix = rest;
                found = self.find(base, path);
            }
        }
        let (path, asset) = match found {
            Some(Found::File(path, asset)) => (path, asset),
            Some(Found::Disabled) => return String::new(),
            None => {
                if !self.is_published(base, &rebased) {
                    warn(unresolved(url));
                }
                return rebased;
            }
        };
        let Some(web) = self.resources.web() else {
            let data = asset.data.clone().unwrap_or_default();
            return if suffix.starts_with('#') {
                data + suffix
            } else {
                data
            };
        };
        let deploy_url = self.urls.deploy_url.as_deref();
        let base = if self.global { self.directory } else { web };
        if is_within(web, &path) {
            // With a deploy URL, the files of `web/` are under it.
            if let Some(deploy) = deploy_url {
                return format!("{deploy}{}{suffix}", &url_in_web(web, &path)[2..]);
            }
            let written = &rebased[..rebased.len() - suffix.len()];
            // It may already be relative to the document (or to the CSS file).
            if rebased == url && join(base, written) == path {
                return url.to_string();
            }
            return self.url_from_css(web, &path) + suffix;
        }
        // The copy in `web/media` always has its hash; the URL is that of the
        // published file.
        let name = if self.urls.hashing {
            asset.name.clone()
        } else {
            unhashed_name(&asset.name)
        };
        let published = format!("{web}/{}/{name}", self.urls.directory);
        let copy = match deploy_url {
            Some(deploy) => format!("{deploy}{}", &url_in_web(web, &published)[2..]),
            None => self.url_from_css(web, &published),
        };
        if !self.media.iter().any(|m| m.name == asset.name) {
            self.media.push(Media {
                name: asset.name.clone(),
                source: path,
            });
        }
        copy + suffix
    }
}

/// `path` from `directory`.
pub(crate) fn relative(path: &str, directory: &str) -> String {
    let parts = |p: &'_ str| -> Vec<String> {
        let parts = p.split('/').filter(|s| !s.is_empty());
        parts.map(str::to_string).collect()
    };
    let (path, from) = (parts(path), parts(directory));
    let shared = path.iter().zip(&from).take_while(|(a, b)| a == b).count();
    let up = from[shared..].iter().map(|_| "..");
    let down = path[shared..].iter().map(String::as_str);
    let out: Vec<&str> = up.chain(down).collect();
    if out.is_empty() {
        ".".to_string()
    } else {
        out.join("/")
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
