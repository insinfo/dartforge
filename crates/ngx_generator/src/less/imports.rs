//! The files of a compilation: port of `import_manager.dart` and of
//! `environment/file_manager.dart`.

use std::rc::Rc;

use rustc_hash::{FxHashMap, FxHashSet};

use super::context::ParseContext;
use super::error::LessError;
use super::parser::Parser;
use super::tree::{FileInfo, ImportOptions, ImportRoot, Info};
use super::{Fail, R, Session};

/// What the import manager knows of the files (`ImportManager`).
#[derive(Default)]
pub(crate) struct ImportManager {
    pub root_filename: String,
    /// The text of each file, by its name.
    pub contents: FxHashMap<String, String>,
    /// The (byte) length of what was added before the text of a file.
    pub contents_ignored_chars: FxHashMap<String, usize>,
    /// The parsed files, in the order they were found.
    pub files: Vec<(String, ImportRoot, bool)>,
    pub error: Option<Box<LessError>>,
    /// `ImportVisitor._onceFileDetection`, which the imports ask when they
    /// are evaluated.
    pub once_file_detection: FxHashSet<String>,
}

impl ImportManager {
    pub(crate) fn new(root_filename: &str) -> ImportManager {
        ImportManager {
            root_filename: root_filename.to_string(),
            ..ImportManager::default()
        }
    }

    /// `ImportManager.imports`: the imported files.
    pub(crate) fn imports(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|(f, _, _)| *f != self.root_filename)
            .map(|(f, _, _)| f.clone())
            .collect()
    }

    fn file(&self, name: &str) -> Option<&(String, ImportRoot, bool)> {
        self.files.iter().find(|(f, _, _)| f == name)
    }
}

/// What the import visitor is called back with (`ImportedFile`).
pub(crate) struct ImportedFile {
    pub error: Option<Box<LessError>>,
    pub root: ImportRoot,
    pub full_path: Option<String>,
    pub is_root: bool,
    /// Whether `error` is the one the import manager kept.
    pub is_manager_error: bool,
}

/// The task of `ImportManager.push`: the file loaded and parsed.
pub(crate) fn load_import(
    s: &mut Session<'_>,
    parse_cx: &ParseContext,
    path: &str,
    current_file_info: &Info,
    options: &ImportOptions,
    try_append_extension: bool,
) -> R<ImportedFile> {
    let mut full_path: Option<String> = None;
    let mut root = ImportRoot::None;
    let mut error: Option<Box<LessError>> = None;
    let loaded = (|| -> R<(String, String)> {
        if s.files.is_none() {
            return Err(LessError::new(format!("Could not find a file-manager for {path}")).into());
        }
        load_file(
            s,
            path,
            &current_file_info.current_directory,
            if try_append_extension {
                Some(".less")
            } else {
                None
            },
        )
    })();
    match loaded {
        Ok((filename, contents)) => {
            full_path = Some(filename.clone());
            match parse_file(s, parse_cx, &filename, contents, current_file_info, options) {
                Ok(r) => root = r,
                Err(Fail::Less(e)) => error = Some(e),
                Err(other) => return Err(other),
            }
        }
        Err(Fail::Less(e)) => error = Some(e),
        Err(other) => return Err(other),
    }
    if options.optional && error.is_some() {
        let empty = s.t.ruleset_new(None, Some(Vec::new()), false);
        s.info(format!(
            "The file {} was skipped because it was not found and the import was marked optional.",
            full_path.as_deref().unwrap_or(path)
        ));
        return Ok(ImportedFile {
            error: None,
            root: ImportRoot::Node(empty),
            full_path: None,
            is_root: false,
            is_manager_error: false,
        });
    }
    // Inline imports aren't cached here.
    if let Some(full) = &full_path
        && !options.inline
        && s.imports.file(full).is_none()
    {
        s.imports
            .files
            .push((full.clone(), root.clone(), options.multiple));
    }
    let mut is_manager_error = false;
    if s.imports.error.is_none()
        && let Some(e) = &error
    {
        s.imports.error = Some(e.clone());
        is_manager_error = true;
    }
    let is_root = full_path.as_deref() == Some(s.imports.root_filename.as_str());
    Ok(ImportedFile {
        error,
        root,
        full_path,
        is_root,
        is_manager_error,
    })
}

/// `ImportManager._parse`.
fn parse_file(
    s: &mut Session<'_>,
    parse_cx: &ParseContext,
    filename: &str,
    contents: String,
    current_file_info: &Info,
    options: &ImportOptions,
) -> R<ImportRoot> {
    // Pass on an updated rootpath if path of imported file is relative and
    // file is in a (sub|sup) directory
    let current_directory = get_path(filename);
    let mut rootpath = current_file_info.rootpath.clone();
    if parse_cx.rewrite_urls != 0 {
        rootpath = Some(format!(
            "{}{}",
            parse_cx.rootpath,
            path_diff(&current_directory, &current_file_info.entry_path)?
        ));
    }
    s.imports
        .contents
        .insert(filename.to_string(), contents.clone());
    if options.inline {
        return Ok(ImportRoot::Text(contents));
    }
    // import (multiple) parse trees apparently get altered and can't be cached.
    if let Some((_, root, multiple)) = s.imports.file(filename)
        && !*multiple
        && !options.multiple
    {
        return Ok(root.clone());
    }
    let info = Rc::new(FileInfo {
        filename: Some(filename.to_string()),
        rootpath,
        current_directory,
        root_filename: current_file_info.root_filename.clone(),
        entry_path: current_file_info.entry_path.clone(),
        rewrite_urls: parse_cx.rewrite_urls,
        reference: current_file_info.reference || options.reference,
    });
    let root = Parser::new(s, parse_cx.imported(), info).parse(&contents, None, None, None)?;
    Ok(ImportRoot::Node(root))
}

/// `FileManager.getPath`: the directory of a file, with its separator.
pub(crate) fn get_path(filename: &str) -> String {
    let mut name = filename;
    if let Some(query) = name.rfind('?')
        && query > 0
    {
        name = &name[..query];
    }
    let slash = name.rfind('/').or_else(|| name.rfind('\\'));
    match slash {
        Some(p) => name[..p + 1].to_string(),
        None => String::new(),
    }
}

/// `(\.[a-z]*$)|([?;].*)$`.
fn has_extension(path: &str) -> bool {
    if let Some(dot) = path.rfind('.')
        && path[dot + 1..].bytes().all(|b| b.is_ascii_lowercase())
    {
        return true;
    }
    let after_line = path
        .rfind(['\n', '\r', '\u{2028}', '\u{2029}'])
        .map_or(0, |p| p + 1);
    path[after_line..].contains(['?', ';'])
}

pub(crate) fn try_append_extension(path: &str, extension: &str) -> String {
    if has_extension(path) {
        path.to_string()
    } else {
        format!("{path}{extension}")
    }
}

/// `^(?:[a-z-]+:|\/|\\|#)` (case-insensitive).
pub(crate) fn is_path_absolute(path: &str) -> bool {
    let b = path.as_bytes();
    if matches!(b.first(), Some(b'/' | b'\\' | b'#')) {
        return true;
    }
    let scheme = b
        .iter()
        .take_while(|c| c.is_ascii_alphabetic() || **c == b'-')
        .count();
    scheme > 0 && b.get(scheme) == Some(&b':')
}

/// The parts of a URL (`_extractUrlParts`).
struct UrlParts {
    host_part: Option<String>,
    directories: Vec<String>,
    raw_path: String,
    filename: String,
}

fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// `^((?:[a-z-]+:)?\/{2}(?:[^/?#]*\/)|([/\\]))?((?:[^/\\?#]*[/\\])*)([^/\\?#]*)([#?].*)?$`
/// (case-insensitive).
fn extract_url_parts(url: &str) -> R<UrlParts> {
    let b = url.as_bytes();
    // Group 1: a protocol and host, or a slash.
    let mut host_end: Option<usize> = None;
    {
        let scheme = b
            .iter()
            .take_while(|c| c.is_ascii_alphabetic() || **c == b'-')
            .count();
        let try_host = |start: usize| -> Option<usize> {
            if url.get(start..)?.starts_with("//") {
                let rest = &url[start + 2..];
                let host = rest.find(['/', '?', '#'])?;
                if rest.as_bytes()[host] == b'/' {
                    return Some(start + 2 + host + 1);
                }
            }
            None
        };
        if scheme > 0 && b.get(scheme) == Some(&b':') {
            host_end = try_host(scheme + 1);
        }
        if host_end.is_none() {
            host_end = try_host(0);
        }
        if host_end.is_none() && matches!(b.first(), Some(b'/' | b'\\')) {
            host_end = Some(1);
        }
    }
    let start = host_end.unwrap_or(0);
    let rest = &url[start..];
    // Groups 3 and 4: up to the first `?` or `#`.
    let query = rest.find(['?', '#']).unwrap_or(rest.len());
    let path = &rest[..query];
    if rest[query..].chars().any(is_line_terminator) {
        return Err(LessError::new(format!("Could not parse sheet href - '{url}'")).into());
    }
    let last_slash = path.rfind(['/', '\\']).map_or(0, |p| p + 1);
    let directories_text = &path[..last_slash];
    let filename = &path[last_slash..];
    let raw_directories: Vec<String> = if directories_text.is_empty() {
        Vec::new()
    } else {
        directories_text
            .replace('\\', "/")
            .split('/')
            .map(str::to_string)
            .collect()
    };
    let mut directories: Vec<String> = Vec::new();
    // collapse '..' and skip '.'
    for directory in &raw_directories {
        if directory == ".." {
            directories.pop();
        } else if directory != "." {
            directories.push(directory.clone());
        }
    }
    let host_part = host_end.map(|e| url[..e].to_string());
    Ok(UrlParts {
        raw_path: format!(
            "{}{}",
            host_part.as_deref().unwrap_or(""),
            raw_directories.join("/")
        ),
        host_part,
        directories,
        filename: filename.to_string(),
    })
}

/// `FileManager.pathDiff`.
pub(crate) fn path_diff(url: &str, base_url: &str) -> R<String> {
    let parts = extract_url_parts(url)?;
    let base_parts = extract_url_parts(base_url)?;
    if parts.host_part != base_parts.host_part {
        return Ok(String::new());
    }
    let (directories, base_directories) = (&parts.directories, &base_parts.directories);
    let mut i = 0;
    while i < directories.len()
        && i < base_directories.len()
        && directories[i] == base_directories[i]
    {
        i += 1;
    }
    let mut out = String::new();
    for _ in i..base_directories.len().saturating_sub(1) {
        out.push_str("../");
    }
    for directory in directories
        .iter()
        .take(directories.len().saturating_sub(1))
        .skip(i)
    {
        out.push_str(directory);
        out.push('/');
    }
    Ok(out)
}

/// `FileManager.joinPaths`.
pub(crate) fn join_paths(directory: &str, path: &str) -> String {
    let text = if path.is_empty() {
        directory.to_string()
    } else {
        format!("{directory}/{path}")
    };
    let is_absolute = text.starts_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in text.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment != ".." {
            segments.push(segment);
        } else if segments.last().is_some_and(|l| *l != "..") {
            segments.pop();
        } else if !is_absolute {
            segments.push(segment);
        }
    }
    let joined = format!(
        "{}{}{}",
        if is_absolute { "/" } else { "" },
        segments.join("/"),
        if text.ends_with('/') && !segments.is_empty() {
            "/"
        } else {
            ""
        }
    );
    if joined.is_empty() {
        ".".into()
    } else {
        joined
    }
}

/// `FileManager.loadFile`.
pub(crate) fn load_file(
    s: &mut Session<'_>,
    filename: &str,
    current_directory: &str,
    extension: Option<&str>,
) -> R<(String, String)> {
    let Some(files) = s.files else {
        return Err(LessError::new(format!("Could not find a file-manager for {filename}")).into());
    };
    match load(s, filename, current_directory, extension, &|p| {
        files.read_text(p)
    }) {
        Ok(found) => Ok(found),
        Err(Fail::Less(e)) => {
            let resolved = files.resolve_import(filename, current_directory);
            let contents = resolved.as_deref().and_then(|r| files.read_text(r));
            match (resolved, contents) {
                (Some(resolved), Some(contents)) => Ok((resolved, contents)),
                _ => Err(Fail::Less(e)),
            }
        }
        Err(other) => Err(other),
    }
}

/// `FileManager.loadBytes`.
pub(crate) fn load_bytes(
    s: &mut Session<'_>,
    filename: &str,
    current_directory: &str,
) -> R<(String, Vec<u8>)> {
    let Some(files) = s.files else {
        return Err(LessError::new(format!("Could not find a file-manager for {filename}")).into());
    };
    load(s, filename, current_directory, None, &|p| {
        files.read_bytes(p)
    })
}

fn load<T>(
    s: &Session<'_>,
    filename: &str,
    current_directory: &str,
    extension: Option<&str>,
    read: &dyn Fn(&str) -> Option<T>,
) -> R<(String, T)> {
    let Some(files) = s.files else {
        return Err(LessError::new(format!("Could not find a file-manager for {filename}")).into());
    };
    let is_explicit = filename.starts_with('.') || filename.starts_with('/');
    let is_absolute = is_path_absolute(filename);
    let mut tried: Vec<String> = Vec::new();
    let mut paths: Vec<String> = vec![if is_absolute {
        String::new()
    } else {
        current_directory.to_string()
    }];
    paths.extend(s.paths.iter().cloned());
    if !is_absolute && !paths.iter().any(|p| p == ".") {
        paths.push(".".into());
    }
    let parts = extract_url_parts(filename)?;
    for path in &paths {
        let mut full_filename = format!("{}{}", parts.raw_path, parts.filename);
        let mut is_node_module = false;
        if let Some(rest) = path.strip_prefix('#') {
            // Handling paths starting with '#'
            full_filename = format!("{rest}{full_filename}");
        } else if !path.is_empty() {
            full_filename = join_paths(path, &full_filename);
        }
        let can_be_module = !is_explicit && path == ".";
        let mut resolve_module = |name: &str, full: &mut String, tried: &mut Vec<String>| -> bool {
            match files.require_resolve(name) {
                None => {
                    tried.push(format!("npm://{name}"));
                    false
                }
                Some(resolved) => {
                    *full = resolved;
                    is_node_module = true;
                    true
                }
            }
        };
        let name = full_filename.clone();
        if !can_be_module || !resolve_module(&name, &mut full_filename, &mut tried) {
            let with_extension = match extension {
                None => full_filename.clone(),
                Some(e) => try_append_extension(&full_filename, e),
            };
            if with_extension == full_filename
                || !can_be_module
                || !resolve_module(&with_extension, &mut full_filename, &mut tried)
            {
                full_filename = with_extension;
            }
        }
        if let Some(contents) = read(&full_filename) {
            return Ok((files.canonicalize(&full_filename), contents));
        }
        tried.push(if is_node_module {
            format!("npm://{full_filename}")
        } else {
            full_filename
        });
    }
    Err(LessError::typed(
        "File",
        format!("'{filename}' wasn't found. Tried - {}", tried.join(",")),
    )
    .into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_those_of_upstream() {
        assert_eq!(get_path("/a/b/c.less"), "/a/b/");
        assert_eq!(get_path("c.less"), "");
        assert_eq!(join_paths(".", "x.less"), "x.less");
        assert_eq!(join_paths("/a/b", "../c"), "/a/c");
        assert_eq!(join_paths("a", "../../c"), "../c");
        assert_eq!(path_diff("/a/b/c/", "/a/").unwrap_or_default(), "b/c/");
        assert_eq!(path_diff("/a/", "/a/b/").unwrap_or_default(), "../");
        assert!(has_extension("a.less"));
        assert!(!has_extension("a.Less"));
        assert!(has_extension("a?x"));
        assert!(!has_extension("a"));
        assert!(is_path_absolute("http://x"));
        assert!(is_path_absolute("C:/x"));
        assert!(!is_path_absolute("a/b"));
        let parts = extract_url_parts("http://host/a/b/c.less?x").unwrap_or_else(|_| panic!());
        assert_eq!(parts.host_part.as_deref(), Some("http://host/"));
        assert_eq!(parts.directories, vec!["a", "b", ""]);
        assert_eq!(parts.filename, "c.less");
    }
}
