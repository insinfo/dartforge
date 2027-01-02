//! The address of a directive, read as `dart analyze` reads it.
//!
//! The analyzer parses the text with `Uri`, resolves it against the address of the file
//! that has the directive, and asks the `file:` and `package:` resolvers for the file
//! (`_buildDirectiveUri`, `file_state.dart:804-837`; `package_map_resolver.dart:68-88`;
//! `util/uri.dart:9-13`). [`Address`] is `Uri` (`sdk/lib/core/uri.dart`) with only what
//! decides the file. A compilation has other rules, in [`crate::load`].
use crate::config::PackageConfig;
use std::borrow::Cow;
use std::path::{Path, PathBuf};

/// What the address of a directive names in `dart analyze`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressTarget {
    /// `Uri.tryParse` refuses the text.
    Invalid,
    /// No resolver of the analyzer has a file for the address: another scheme, a
    /// fragment, an unknown package. The `dart:` addresses are here too.
    NoFile,
    /// A file, which may not exist, as [`crate::generated::key`] writes it: the one that
    /// `build_runner` wrote when there is no other. With it, when it was asked for by a
    /// `package:` address, the one of the loader: the path as it is on the disk.
    File {
        path: PathBuf,
        package: Option<String>,
    },
}

impl AddressTarget {
    /// The file, if the address names one.
    pub fn path(self) -> Option<PathBuf> {
        match self {
            Self::File { path, .. } => Some(path),
            Self::Invalid | Self::NoFile => None,
        }
    }
}

/// The target of the address `uri`, written in a directive of `file`.
///
/// ```
/// use dartforge_elements::address::{AddressTarget, analyzed_address};
/// use std::path::Path;
/// let of = |uri| analyzed_address(uri, Path::new("/p/bin/a.dart"), None);
/// assert_eq!(of("1:c.dart"), AddressTarget::Invalid);
/// assert_eq!(of("http://a.b/c.dart"), AddressTarget::NoFile);
/// assert_eq!(of("c.dart#f"), AddressTarget::NoFile);
/// # #[cfg(unix)]
/// assert_eq!(of("z a.dart?q").path(), Some("/p/bin/z a.dart".into()));
/// ```
pub fn analyzed_address(uri: &str, file: &Path, packages: Option<&PackageConfig>) -> AddressTarget {
    target(uri, packages, || Address::of_file(file, packages))
}

/// [`analyzed_address`] in the library or part `base_uri`, read from `file`: a file that
/// two packages reach has two addresses.
pub(crate) fn analyzed_address_in(
    uri: &str,
    base_uri: &str,
    file: &Path,
    packages: &PackageConfig,
) -> AddressTarget {
    target(uri, Some(packages), || {
        Address::of_package(base_uri).unwrap_or_else(|| Address::of_file(file, Some(packages)))
    })
}

fn target(
    uri: &str,
    packages: Option<&PackageConfig>,
    base: impl FnOnce() -> Address,
) -> AddressTarget {
    let Some(mut address) = Address::parse(uri) else {
        return AddressTarget::Invalid;
    };
    if address.scheme.is_empty() {
        address = address.resolved(&base());
    }
    match address.file(packages) {
        Some((path, package)) => AddressTarget::File {
            path: crate::generated::key(&path),
            package,
        },
        None => AddressTarget::NoFile,
    }
}

/// A `Uri` of `dart:core`.
#[derive(Debug)]
struct Address {
    /// In lower case; empty in a relative address.
    scheme: String,
    host: Option<String>,
    /// With `/` for `\`, and with escapes only where the character would mean something
    /// else or is not ASCII. An absolute one has no `.` and no `..`.
    path: String,
    /// What comes after `#`.
    fragment: Option<String>,
    /// It is a `_SimpleUri`: the text needed no correction. In this kind an empty
    /// fragment counts.
    simple: bool,
}

/// `Uri` takes `\` for `/`.
const SLASHES: [char; 2] = ['/', '\\'];

impl Address {
    /// `Uri.tryParse`.
    fn parse(text: &str) -> Option<Self> {
        let end = text.find([':', '/', '\\', '?', '#']);
        let scheme = end
            .filter(|&at| text[at..].starts_with(':'))
            .map(|at| &text[..at]);
        let mut rest = text;
        if let Some(scheme) = scheme {
            let mut letters = scheme.bytes();
            if !letters.next().is_some_and(|b| b.is_ascii_alphabetic())
                || !letters.all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
            {
                return None;
            }
            rest = &text[scheme.len() + 1..];
        }
        let mut simple = scheme.is_none_or(|s| !s.contains(|c: char| c.is_ascii_uppercase()));
        let scheme = scheme.unwrap_or("").to_ascii_lowercase();
        if scheme == "data" {
            return valid_data(rest).then(|| Self {
                scheme,
                host: None,
                path: String::new(),
                fragment: None,
                simple: false,
            });
        }
        let (rest, fragment) = match rest.split_once('#') {
            Some((rest, fragment)) => (rest, Some(fragment)),
            None => (rest, None),
        };
        let (mut path, query) = rest.split_once('?').unwrap_or((rest, ""));
        let mut host = None;
        if path.starts_with(SLASHES) && path[1..].starts_with(SLASHES) {
            simple &= path.starts_with("//");
            let end = path[2..].find(SLASHES).map_or(path.len(), |at| at + 2);
            let (name, plain) = host_of(&path[2..end])?;
            simple &= plain;
            host = Some(name);
            path = &path[end..];
        }
        simple &= is_plain(path, "/") && is_plain(query, "?");
        simple &= is_plain(fragment.unwrap_or(""), "?");
        let absolute = !scheme.is_empty() || host.is_some() || path.starts_with(SLASHES);
        // A relative path may start with `..`, not end there.
        let mut segments = path.split('/').peekable();
        while !absolute && segments.next_if_eq(&"..").is_some() {}
        simple &= segments.peek().is_some() && !segments.any(|s| matches!(s, "." | ".."));
        let mut path = with_plain_escapes(path);
        let is_file = scheme == "file";
        if (is_file || host.is_some() && !path.is_empty()) && !path.starts_with('/') {
            path.insert(0, '/');
        }
        if absolute {
            path = without_dots(&path).into_owned();
        }
        Some(Self {
            scheme,
            host,
            path,
            fragment: fragment.map(str::to_string),
            simple,
        })
    }

    /// The address of the library or part that the loader calls `uri`, which has the path
    /// as it is on the disk.
    fn of_package(uri: &str) -> Option<Self> {
        let path = uri.strip_prefix("package:")?;
        Some(Self {
            scheme: "package".to_string(),
            host: None,
            path: path.replace('%', "%25"),
            fragment: None,
            simple: is_plain(path, "/"),
        })
    }

    /// The address of a file that has directives, as the analyzer writes it: the
    /// `package:` one of a file of a package. A file of `build_runner` has the address
    /// of its place in the project.
    fn of_file(file: &Path, packages: Option<&PackageConfig>) -> Self {
        let named = packages.map(|c| crate::load::canonical_file_uri(file, c));
        if let Some(address) = named.and_then(|uri| Self::of_package(&uri)) {
            return address;
        }
        let origin = packages.and_then(|c| c.generated_origin(file));
        let path = with_slashes(origin.as_deref().unwrap_or(file)).replace('%', "%25");
        // `\\server\share\a.dart` of Windows.
        let (host, path) = match path.strip_prefix("//") {
            Some(path) if cfg!(windows) => path.split_at(path.find('/').unwrap_or(path.len())),
            _ => ("", path.as_str()),
        };
        Self {
            scheme: "file".to_string(),
            host: Some(host.to_string()),
            path: format!("/{}", path.strip_prefix('/').unwrap_or(path)),
            fragment: None,
            simple: false,
        }
    }

    /// `base.resolveUri(self)`, for an address without a scheme.
    fn resolved(self, base: &Self) -> Self {
        let (host, path) = if self.host.is_some() {
            let empty = self.path.is_empty() && base.scheme == "file";
            let path = if empty { "/".to_string() } else { self.path };
            (self.host, path)
        } else if self.path.is_empty() {
            (base.host.clone(), base.path.clone())
        } else {
            // No path leaves the package.
            let (package, under) = base.path.split_at(base.package_name().len());
            let path = if self.path.starts_with('/') {
                self.path
            } else {
                let folder = under.rfind('/').map_or(0, |at| at + 1);
                format!("{}{}", &under[..folder], self.path)
            };
            (
                base.host.clone(),
                format!("{package}{}", without_dots(&path)),
            )
        };
        Self {
            scheme: base.scheme.clone(),
            host,
            path,
            fragment: self.fragment,
            simple: self.simple && base.simple,
        }
    }

    /// The package of a `package:` address (`_packageNameEnd`); empty without one.
    fn package_name(&self) -> &str {
        let name = match self.path.split_once('/') {
            Some((name, _)) if self.scheme == "package" && self.host.is_none() => name,
            _ => "",
        };
        if name.contains(['%', ':']) || name.bytes().all(|b| b == b'.') {
            return "";
        }
        name
    }

    /// The file of an absolute address (`SourceFactory.forUri2`), with the `package:` one
    /// of [`AddressTarget::File`]. `Uri.isAbsolute` is false with a fragment.
    fn file(&self, packages: Option<&PackageConfig>) -> Option<(PathBuf, Option<String>)> {
        if let Some(fragment) = &self.fragment
            && (self.simple || !fragment.is_empty())
        {
            return None;
        }
        match self.scheme.as_str() {
            "package" => {
                let packages = packages?;
                let (package, written) = self
                    .path
                    .strip_prefix('/')
                    .unwrap_or(&self.path)
                    .split_once('/')?;
                let name = unescaped(package)?;
                let folder = packages
                    .packages
                    .get(&*name)?
                    .package_uri
                    .to_file_path()
                    .ok()?;
                let file = crate::load::normalize(&folder.join(&*unescaped(written)?));
                if !packages.has_file(&file) {
                    // `PackageConfigPackageUriResolver`: only a file that exists is found
                    // in `package:/p/a.dart`, and the name of one of `build_runner` is the
                    // text, with its escapes.
                    if self.path.starts_with('/') {
                        return None;
                    }
                    if let Some(built) = packages.generated_path(package, written) {
                        return Some((built, Some(format!("package:{package}/{written}"))));
                    }
                }
                let inside = file.strip_prefix(crate::load::normalize(&folder)).ok();
                let inside = inside
                    .filter(|path| !path.as_os_str().is_empty())
                    .map(|path| format!("package:{name}/{}", with_slashes(path)));
                Some((file, inside))
            }
            "file" => {
                let file = file_path(self.host.as_deref().unwrap_or(""), &self.path)?;
                let built = packages
                    .and_then(|p| (p.generated_in_place_of(&file)).filter(|_| !p.has_file(&file)));
                Some((built.unwrap_or(file), None))
            }
            _ => None,
        }
    }
}

/// What `Uri` escapes in a path; `%` is apart.
const ESCAPED: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'[')
    .add(b'\\')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

/// The text of a directive, between single quotes, for the file `path`: absolute, or from
/// the folder of the directive.
///
/// ```
/// use dartforge_elements::address::directive_text;
/// use std::path::Path;
/// assert_eq!(directive_text(Path::new("lib/a b.dart")), "lib/a%20b.dart");
/// assert_eq!(directive_text(Path::new("a#b'$%.dart")), "a%23b%27%24%25.dart");
/// # #[cfg(unix)]
/// assert_eq!(directive_text(Path::new("/p/a.dart")), "file:///p/a.dart");
/// ```
pub fn directive_text(path: &Path) -> String {
    const IN_QUOTES: &percent_encoding::AsciiSet =
        &ESCAPED.add(b'%').add(b'$').add(b'\'').add(b':');
    let text = with_slashes(path);
    let start = if path.is_absolute() {
        start_of_file(&text)
    } else {
        ""
    };
    format!(
        "{start}{}",
        percent_encoding::utf8_percent_encode(&text, IN_QUOTES)
    )
}

/// What comes before the absolute `path`, which has `/`, in its `file:` address.
fn start_of_file(path: &str) -> &'static str {
    match path.as_bytes() {
        [b'/', b'/', ..] => "file:",
        [b'/', ..] => "file://",
        _ => "file:///",
    }
}

/// The address of the file `path` as the analyzer writes it (`FileState.uriStr`): the
/// `package:` one of a file of a package, and the `file:` one of any other.
pub fn address_of(path: &Path, packages: Option<&PackageConfig>) -> String {
    let escaped = |path: &str| percent_encoding::utf8_percent_encode(path, ESCAPED).to_string();
    let named = packages.map(|c| crate::load::canonical_file_uri(path, c));
    let in_package = named.as_deref().and_then(|u| u.strip_prefix("package:"));
    // The folder itself is no file of the package.
    if let Some(path) = in_package.filter(|path| !path.ends_with('/')) {
        return format!("package:{}", escaped(&with_plain_escapes(path)));
    }
    let path = with_slashes(path);
    let start = start_of_file(&path);
    format!("{start}{}", escaped(&path.replace('%', "%25")))
}

/// `path` with `/`, as in an address.
pub(crate) fn with_slashes(path: &Path) -> String {
    path.to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/")
}

/// `Uri.decodeComponent`, without its `+`.
fn unescaped(text: &str) -> Option<Cow<'_, str>> {
    percent_encoding::percent_decode_str(text)
        .decode_utf8()
        .ok()
}

/// `Context.fromUri` of `package:path`, of an address with its escapes: only Windows looks
/// at the host.
fn file_path(host: &str, path: &str) -> Option<PathBuf> {
    if !cfg!(windows) {
        return Some(PathBuf::from(&*unescaped(path)?));
    }
    let path = if host.is_empty() {
        let plain = path.strip_prefix('/').unwrap_or(path);
        let drive = plain.replacen("%3A", ":", 1).replacen("%3a", ":", 1);
        let has_drive = matches!(drive.as_bytes(), [letter, b':'] | [letter, b':', b'/', ..] if letter.is_ascii_alphabetic());
        Cow::Borrowed(if has_drive { plain } else { path })
    } else {
        Cow::Owned(format!("//{host}{path}"))
    };
    Some(PathBuf::from(&*unescaped(&path.replace('/', "\\"))?))
}

/// Has `text` only the characters that `Uri` keeps, and those of `more`?
pub(crate) fn is_plain(text: &str, more: &str) -> bool {
    text.bytes().all(|b| {
        b.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=".contains(&b) || more.as_bytes().contains(&b)
    })
}

/// `path` with `/` for `\` and without the escapes of plain characters (`%70` is `p`). A
/// `%` that starts no escape becomes one.
fn with_plain_escapes(path: &str) -> String {
    let mut plain = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(at) = rest.find(['%', '\\']) {
        plain.push_str(&rest[..at]);
        let escape = rest.get(at + 1..at + 3);
        let byte = escape
            .filter(|e| e.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(|e| u8::from_str_radix(e, 16).ok());
        let length = match byte {
            _ if rest[at..].starts_with('\\') => {
                plain.push('/');
                1
            }
            Some(b) if b.is_ascii_alphanumeric() || b"-._~".contains(&b) => {
                plain.push(char::from(b));
                3
            }
            Some(_) => {
                plain.push_str(&rest[at..at + 3]);
                3
            }
            None => {
                plain.push_str("%25");
                1
            }
        };
        rest = &rest[at + length..];
    }
    plain.push_str(rest);
    plain
}

/// `text`, a URI, with its escapes as `Uri.parse` writes them: a plain character without
/// one (`%70` is `p`) and the others in upper case.
pub(crate) fn plain_escapes(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut from = 0;
    for (at, _) in text.match_indices('%') {
        let code = text.get(at + 1..at + 3);
        let code = code.filter(|c| c.bytes().all(|b| b.is_ascii_hexdigit()));
        let Some(byte) = code.and_then(|c| u8::from_str_radix(c, 16).ok()) else {
            continue;
        };
        plain.push_str(&text[from..at]);
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            plain.push(char::from(byte));
        } else {
            plain.push_str(&format!("%{byte:02X}"));
        }
        from = at + 3;
    }
    plain.push_str(&text[from..]);
    plain
}

/// `_removeDotSegments` of `dart:core`.
pub(crate) fn without_dots(path: &str) -> Cow<'_, str> {
    if !path.split('/').any(|s| matches!(s, "." | "..")) {
        return Cow::Borrowed(path);
    }
    let mut kept: Vec<&str> = Vec::new();
    let mut folder = false;
    for segment in path.split('/') {
        folder = matches!(segment, "." | "..");
        match segment {
            "." => {}
            ".." => {
                if kept.pop().is_some() && kept.is_empty() {
                    kept.push("");
                }
            }
            _ => kept.push(segment),
        }
    }
    if folder {
        kept.push("");
    }
    Cow::Owned(kept.join("/"))
}

/// The host of `user@host:port`, and whether `Uri` keeps the text as it is. `None` when it
/// refuses the text: a host in brackets that is no IP address, a port that is no number.
fn host_of(text: &str) -> Option<(String, bool)> {
    let (user, rest) = match text.split_once('@') {
        Some((user, rest)) => (Some(user), rest),
        None => (None, text),
    };
    if user.is_some_and(|u| u.contains(['[', ']'])) {
        return None;
    }
    let (host, port) = if let Some(inner) = rest.strip_prefix('[') {
        let (ip, port) = inner.split_once(']')?;
        if !is_ip(ip) || !(port.is_empty() || port.starts_with(':')) {
            return None;
        }
        (ip, port)
    } else {
        let (host, port) = rest.split_at(rest.find(':').unwrap_or(rest.len()));
        if host.contains(['[', ']', '@']) {
            return None;
        }
        (host, port)
    };
    let number = port.strip_prefix(':').unwrap_or("");
    if !number.bytes().all(|b| b.is_ascii_digit())
        || !(number.is_empty() || number.parse::<i64>().is_ok())
    {
        return None;
    }
    let plain = user.is_none()
        && port != ":"
        && !number.starts_with('0')
        && (rest.starts_with('[') || is_plain(host, ""))
        && !host.contains(|c: char| c.is_ascii_uppercase());
    Some((with_plain_escapes(host).to_lowercase(), plain))
}

/// Is `text` an address that `Uri` takes between brackets: an IPv6 one, which may have a
/// zone after `%`, or a later version (`v1.a`)?
fn is_ip(text: &str) -> bool {
    if let Some((version, address)) = text.strip_prefix('v').and_then(|t| t.split_once('.')) {
        return !version.is_empty()
            && version.bytes().all(|b| b.is_ascii_hexdigit())
            && !address.is_empty()
            && is_plain(address, ":");
    }
    let address = text.split_once('%').map_or(text, |(address, _)| address);
    address.parse::<std::net::Ipv6Addr>().is_ok()
}

/// Does `UriData` take `data:text`? A type is empty or has one `/`; each parameter has a
/// `=`, and the last one may be `base64`.
fn valid_data(text: &str) -> bool {
    let Some(mut at) = text.find([',', ';']) else {
        return false;
    };
    if at > 0 && text[..at].matches('/').count() != 1 {
        return false;
    }
    while text[at..].starts_with(';') {
        let Some(length) = text[at + 1..].find([',', ';']) else {
            return false;
        };
        let parameter = &text[at + 1..at + 1 + length];
        at += 1 + length;
        if !parameter.contains('=') {
            return parameter == "base64"
                && text[at..].starts_with(',')
                && !text[..at].contains(['#', '[', ']'])
                && is_base64(&text[at + 1..]);
        }
    }
    !text[..at].contains(['#', '[', ']'])
}

/// Does `base64.normalize` take `text`? The `=` at the end may be missing, and any
/// character may have an escape.
fn is_base64(text: &str) -> bool {
    let Some(text) = unescaped(text) else {
        return false;
    };
    let data = text.trim_end_matches('=');
    let marks = text.len() - data.len();
    data.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"+/-_".contains(&b))
        && data.len() % 4 != 1
        && (marks == 0 || marks <= 2 && text.len().is_multiple_of(4))
}
