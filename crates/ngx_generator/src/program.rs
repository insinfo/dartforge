//! Libraries, their namespaces and package resolution.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::fingerprint::{self, FileState, Kind, xx_hash_64};
use crate::paths;
use crate::scanner::{ClassInfo, Directive, DirectiveKind, LibraryInfo, scan_dart_library};

/// The library that generated code imports, whose extensions it sees.
pub(crate) const RUNTIME: &str = "package:ngx_next/runtime.dart";

/// A name that cannot be resolved without ambiguity, or a missing input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramError(pub String);

impl std::fmt::Display for ProgramError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ProgramError {}

/// What a name stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeclarationKind {
    Class,
    Function,
    Variable,
    Typedef,
}

/// A class and the file that declares it.
#[derive(Clone)]
pub struct ClassRef {
    /// The library or part whose source holds the class.
    pub unit: Arc<Library>,
    pub index: usize,
}

impl ClassRef {
    /// The scanned class.
    pub fn info(&self) -> &ClassInfo {
        &self.unit.info.classes[self.index]
    }

    /// Whether both name the same declaration.
    pub fn same(&self, other: &ClassRef) -> bool {
        Arc::ptr_eq(&self.unit, &other.unit) && self.index == other.index
    }
}

/// A resolved top-level declaration.
#[derive(Clone)]
pub struct Declaration {
    pub library: Arc<Library>,
    pub name: String,
    pub kind: DeclarationKind,
    pub class: Option<ClassRef>,
}

/// A namespace entry. References are weak because namespaces may be cyclic; the
/// program owns every library.
#[derive(Clone)]
struct Entry {
    library: Weak<Library>,
    kind: DeclarationKind,
    class: Option<(Weak<Library>, usize)>,
}

impl Entry {
    fn declaration(&self, name: &str) -> Option<Declaration> {
        let class = match &self.class {
            Some((unit, index)) => Some(ClassRef {
                unit: unit.upgrade()?,
                index: *index,
            }),
            None => None,
        };
        Some(Declaration {
            library: self.library.upgrade()?,
            name: name.to_string(),
            kind: self.kind,
            class,
        })
    }
}

type Namespace = Arc<FxHashMap<String, Entry>>;

/// One scanned Dart file.
pub struct Library {
    /// The canonical URI, `package:` when the file is in a package's lib directory.
    pub uri: String,
    pub path: String,
    pub source: Arc<str>,
    pub info: Arc<LibraryInfo>,
    pub is_part: bool,
    /// The file when it was read.
    pub(crate) state: FileState,
    declarations: OnceLock<Namespace>,
    exports: OnceLock<Namespace>,
    owner: OnceLock<Weak<Library>>,
    /// What its directives name. It does not depend on other libraries.
    targets: OnceLock<Arc<Targets>>,
}

impl std::fmt::Debug for Library {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Library").field(&self.uri).finish()
    }
}

impl Library {
    fn new(
        uri: String,
        path: String,
        source: Arc<str>,
        info: Arc<LibraryInfo>,
        state: FileState,
    ) -> Self {
        let is_part = info
            .directives
            .iter()
            .any(|d| d.kind == DirectiveKind::PartOf);
        Library {
            uri,
            path,
            source,
            info,
            is_part,
            state,
            declarations: OnceLock::new(),
            exports: OnceLock::new(),
            owner: OnceLock::new(),
            targets: OnceLock::new(),
        }
    }

    /// The same source, without what was derived from other libraries.
    fn renewed(&self) -> Self {
        let (source, info) = (Arc::clone(&self.source), Arc::clone(&self.info));
        Library {
            targets: self.targets.clone(),
            ..Self::new(
                self.uri.clone(),
                self.path.clone(),
                source,
                info,
                self.state,
            )
        }
    }

    fn targets(&self, packages: &PackageResolver) -> &Targets {
        self.targets.get_or_init(|| {
            Arc::new(Targets {
                dependencies: targets(packages, self, &DEPENDENCY),
                parts: targets(packages, self, &[DirectiveKind::Part]),
            })
        })
    }

    /// The hash of what other libraries can observe of this file: everything but
    /// the bodies of functions.
    fn shape(&self) -> u64 {
        let mut out = String::with_capacity(self.source.len() + 1);
        let mut at = 0;
        for &(start, end) in &self.info.bodies {
            if start >= at {
                out.push_str(&self.source[at..start]);
                out.push('\0');
                at = end;
            }
        }
        out.push_str(&self.source[at..]);
        for e in &self.info.errors {
            out.push('\0');
            out.push_str(&e.message);
        }
        xx_hash_64(out.as_bytes())
    }

    /// The library this part belongs to, or the library itself.
    pub fn owner(self: &Arc<Self>) -> Arc<Library> {
        self.owner
            .get()
            .and_then(Weak::upgrade)
            .unwrap_or_else(|| Arc::clone(self))
    }

    /// The last segment of the path.
    pub fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// The one-based line and column (in UTF-16 units) of a byte offset.
    pub fn location(&self, offset: usize) -> (usize, usize) {
        location_in(&self.source, offset)
    }
}

/// The one-based line and column (in UTF-16 units) of a byte offset in `text`.
pub fn location_in(text: &str, offset: usize) -> (usize, usize) {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let before = &text[..offset];
    let start = before.rfind('\n').map_or(0, |i| i + 1);
    (
        before.matches('\n').count() + 1,
        before[start..].encode_utf16().count() + 1,
    )
}

/// The packages of a project, from `.dart_tool/package_config.json`.
pub struct PackageResolver {
    /// Package names and the `file://` URI of their lib directory, with a final `/`.
    roots: Vec<(String, String)>,
}

impl PackageResolver {
    /// Reads the package config of `root`.
    ///
    /// # Errors
    ///
    /// Returns an error when the file is missing or malformed.
    pub fn load(root: &Path) -> Result<Self, ProgramError> {
        let file = root.join(".dart_tool/package_config.json");
        let text = std::fs::read_to_string(&file).map_err(|_| {
            ProgramError(format!(
                "Missing {}. Run `dart pub get` first.",
                file.display()
            ))
        })?;
        let bad = || ProgramError(format!("Malformed {}", file.display()));
        let json: serde_json::Value = serde_json::from_str(&text).map_err(|_| bad())?;
        file.to_str().ok_or_else(bad)?;
        let config = paths::file_uri(&file);
        let mut roots: Vec<(String, String)> = Vec::new();
        for p in json["packages"].as_array().ok_or_else(bad)? {
            let name = p["name"].as_str().ok_or_else(bad)?;
            let root_uri = decode(p["rootUri"].as_str().ok_or_else(bad)?);
            let root_uri = paths::normal_uri(resolve_uri(&config, &dir_uri(&root_uri)));
            let lib = resolve_uri(
                &root_uri,
                &dir_uri(&decode(p["packageUri"].as_str().unwrap_or("lib/"))),
            );
            match roots.iter_mut().find(|(n, _)| n == name) {
                Some(slot) => slot.1 = lib,
                None => roots.push((name.to_string(), lib)),
            }
        }
        Ok(PackageResolver { roots })
    }

    fn resolve(&self, uri: &str) -> Option<String> {
        let Some(rest) = uri.strip_prefix("package:") else {
            return Some(uri.to_string());
        };
        let (package, path) = rest.split_once('/').unwrap_or((rest, ""));
        let root = &self.roots.iter().find(|(n, _)| n == package)?.1;
        // The path is not a reference: it may have a colon.
        Some(resolve_uri(root, &format!("./{path}")))
    }

    /// The path of the resource `url` (`templateUrl`, `styleUrls`) of a class
    /// written in `unit`. `None` when it names no file.
    pub(crate) fn resource_path(&self, unit: &Library, url: &str) -> Option<String> {
        let uri = resolve_reference(&paths::file_uri(Path::new(&unit.path)), url)?;
        match scheme(url) {
            None => paths::file_path(&uri),
            Some("package") => paths::file_path(&self.resolve(&uri)?),
            Some(_) => None,
        }
    }

    /// The path of the file with a `package:` URI.
    pub(crate) fn file_path(&self, uri: &str) -> Option<String> {
        let uri = resolve_reference("file:///", uri)?;
        paths::file_path(&self.resolve(&uri)?)
    }

    /// The path of a file relative to the root of the package that holds it.
    pub fn package_relative_path(&self, file_uri: &str) -> Option<String> {
        self.roots
            .iter()
            .filter_map(|(_, lib)| {
                file_uri
                    .strip_prefix(resolve_uri(lib, "..").as_str())
                    .map(str::to_string)
            })
            .reduce(|best, rel| if rel.len() < best.len() { rel } else { best })
    }

    fn canonicalize(&self, uri: &str) -> String {
        if !uri.starts_with("file:") {
            return uri.to_string();
        }
        self.roots
            .iter()
            .find_map(|(name, root)| {
                uri.strip_prefix(root.as_str())
                    .map(|rel| format!("package:{name}/{rel}"))
            })
            .unwrap_or_else(|| uri.to_string())
    }
}

fn dir_uri(s: &str) -> String {
    if s.ends_with('/') {
        s.to_string()
    } else {
        format!("{s}/")
    }
}

fn decode(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && let Some(v) = s
                .get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(v);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

/// The scheme of `uri`, without the colon.
pub(crate) fn scheme(uri: &str) -> Option<&str> {
    let (s, _) = uri.split_once(':')?;
    (!s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'-' | b'.')))
    .then_some(s)
}

/// The unescaped URI that `uri`, written in the source of `base`, names. `None`
/// when no file can have it: it is not valid, or it has another scheme, a host, a
/// query, a fragment or an escaped separator.
pub(crate) fn resolve_reference(base: &str, uri: &str) -> Option<String> {
    if uri.contains(['?', '#']) || uri.starts_with("//") {
        return None;
    }
    let uri = unescaped(uri)?;
    match scheme(&uri) {
        None | Some("package" | "dart") => Some(resolve_uri(base, &uri)),
        Some("file") if uri.starts_with("file:///") => Some(paths::normal_uri(uri)),
        Some(_) => None,
    }
}

/// `uri` without its escapes. `None` for one that is not valid, or that hides a
/// separator.
fn unescaped(uri: &str) -> Option<String> {
    if !uri.contains('%') {
        return Some(uri.to_string());
    }
    let mut out = Vec::with_capacity(uri.len());
    let mut parts = uri.split('%');
    out.extend_from_slice(parts.next()?.as_bytes());
    for part in parts {
        let digits = part.get(..2)?;
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = u8::from_str_radix(digits, 16).ok()?;
        if byte == b'/' || cfg!(windows) && byte == b'\\' {
            return None;
        }
        out.push(byte);
        out.extend_from_slice(&part.as_bytes()[2..]);
    }
    String::from_utf8(out).ok()
}

/// Resolves the reference `uri` against `base`.
pub(crate) fn resolve_uri(base: &str, uri: &str) -> String {
    if scheme(uri).is_some() {
        return uri.to_string();
    }
    let root_len = if base.starts_with("file://") {
        "file://".len()
    } else {
        base.find(':').map_or(0, |i| i + 1)
    };
    let (root, base_path) = base.split_at(root_len);
    if uri.is_empty() {
        return base.to_string();
    }
    let joined = if uri.starts_with('/') {
        uri.to_string()
    } else {
        format!(
            "{}{uri}",
            &base_path[..base_path.rfind('/').map_or(0, |i| i + 1)]
        )
    };
    // A package URI never escapes its package name.
    let floor = usize::from(root == "package:");
    let absolute = joined.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    let mut directory = false;
    for seg in joined.trim_start_matches('/').split('/') {
        directory = matches!(seg, "." | ".." | "");
        match seg {
            "." => {}
            ".." => {
                if out.len() > floor {
                    out.pop();
                }
            }
            _ => out.push(seg),
        }
    }
    let mut path = out.join("/");
    if directory && !path.is_empty() && !path.ends_with('/') {
        path.push('/');
    }
    format!("{root}{}{path}", if absolute { "/" } else { "" })
}

/// Whether `node` is `lib` or the library it is a part of: such a file cannot be
/// a part of `lib` (Dart reports it).
fn is_owner(node: &Arc<Library>, lib: &Arc<Library>) -> bool {
    let mut seen: Vec<Arc<Library>> = Vec::new();
    let mut next = Some(Arc::clone(lib));
    while let Some(lib) = next {
        if Arc::ptr_eq(node, &lib) {
            return true;
        }
        if seen.iter().any(|s| Arc::ptr_eq(s, &lib)) {
            return false;
        }
        next = lib.owner.get().and_then(Weak::upgrade);
        seen.push(lib);
    }
    false
}

const DEPENDENCY: [DirectiveKind; 3] = [
    DirectiveKind::Import,
    DirectiveKind::Export,
    DirectiveKind::Part,
];

/// The canonical URIs of the files that the directives of a library name.
struct Targets {
    /// Its imports, exports and parts.
    dependencies: Vec<String>,
    parts: Vec<String>,
}

/// The canonical URIs of the files that the directives of `lib` name, without
/// those of the SDK.
fn targets(packages: &PackageResolver, lib: &Library, kinds: &[DirectiveKind]) -> Vec<String> {
    lib.info
        .directives
        .iter()
        .filter(|d| kinds.contains(&d.kind))
        .flat_map(|d| std::iter::once(&d.uri).chain(&d.configurations))
        .filter_map(|uri| resolve_reference(&lib.uri, uri))
        .filter(|uri| !uri.starts_with("dart:"))
        .map(|uri| packages.canonicalize(&uri))
        .collect()
}

/// [`Library::shape`] of a library and of each of its parts. A part without a
/// library has none.
type Shape = Vec<Option<u64>>;

fn shape_of(
    packages: &PackageResolver,
    libraries: &FxHashMap<String, Option<Arc<Library>>>,
    records: &FxHashMap<String, Record>,
    uri: &str,
) -> Option<Shape> {
    let own = |uri: &str| match libraries.get(uri) {
        Some(lib) => lib.as_ref().map(|lib| lib.shape()),
        None => Some(records.get(uri)?.graph.as_ref()?.shape),
    };
    let mut shape = vec![Some(own(uri)?)];
    match libraries.get(uri) {
        Some(Some(lib)) => {
            let parts = &lib.targets(packages).parts;
            shape.extend(parts.iter().map(|p| own(p)));
        }
        _ => {
            let parts = records.get(uri).and_then(|r| r.graph.as_ref());
            shape.extend(parts.into_iter().flat_map(|g| &g.parts).map(|p| own(p)));
        }
    }
    Some(shape)
}

/// The text of a Dart file. Dart drops a byte order mark when it decodes one.
fn read_source(path: &str) -> (FileState, Option<String>) {
    let (state, source) = fingerprint::read_text(Path::new(path));
    let source = source.map(|s| match s.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => s,
    });
    (state, source)
}

/// The source of the generated library at `uri`. `None` when it is not one.
fn source_of_generated(uri: &str) -> Option<String> {
    Some(format!("{}.dart", uri.strip_suffix(".ngx.dart")?))
}

/// What changed files can affect, as canonical URIs.
#[derive(Debug, Default)]
pub struct Invalidation {
    /// Libraries whose namespaces and metadata have to be derived again.
    pub stale: FxHashSet<String>,
    /// Libraries whose output may change.
    pub recompile: FxHashSet<String>,
}

/// What an earlier process knew of a library.
#[derive(Clone, Debug)]
pub(crate) struct Record {
    pub path: String,
    pub state: FileState,
    /// `None` when there was no library in the file.
    pub graph: Option<Graph>,
}

/// The place of a library among the others, with canonical URIs.
#[derive(Clone, Debug)]
pub(crate) struct Graph {
    /// [`Library::shape`].
    pub shape: u64,
    /// Its imports, exports and parts.
    pub dependencies: Vec<String>,
    pub parts: Vec<String>,
}

/// The libraries of a project, loaded on demand.
pub struct Program {
    pub packages: PackageResolver,
    libraries: Mutex<FxHashMap<String, Option<Arc<Library>>>>,
    /// The state of the files without a library.
    unread: Mutex<FxHashMap<String, (String, FileState)>>,
    /// The libraries that an earlier process loaded, as they were then. Those
    /// that this one loaded have an entry in `libraries` too.
    records: FxHashMap<String, Record>,
}

impl Program {
    /// Creates an empty program.
    pub fn new(packages: PackageResolver) -> Self {
        Program {
            packages,
            libraries: Mutex::default(),
            unread: Mutex::default(),
            records: FxHashMap::default(),
        }
    }

    /// Starts with what an earlier process knew, by canonical URI.
    pub(crate) fn resume(&mut self, records: FxHashMap<String, Record>) {
        self.records = records;
    }

    /// What is known of every library that `roots` reach, for another process.
    pub(crate) fn records(&mut self, roots: impl Iterator<Item = String>) -> Vec<(String, Record)> {
        let mut seen: FxHashSet<String> = FxHashSet::default();
        let mut queue: Vec<String> = roots.collect();
        queue.push(RUNTIME.to_string());
        let mut out = Vec::new();
        while let Some(uri) = queue.pop() {
            if seen.contains(&uri) {
                continue;
            }
            let Some(record) = self.record_of(&uri) else {
                continue;
            };
            match &record.graph {
                Some(graph) => queue.extend(graph.dependencies.iter().cloned()),
                // It stands for its source.
                None => queue.extend(source_of_generated(&uri)),
            }
            seen.insert(uri.clone());
            out.push((uri, record));
        }
        out
    }

    fn record_of(&mut self, uri: &str) -> Option<Record> {
        use std::sync::PoisonError;
        let old = self.records.get(uri);
        let new = match self
            .libraries
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .get(uri)
        {
            None => return old.cloned(),
            Some(Some(lib)) => Record {
                path: lib.path.clone(),
                state: lib.state,
                graph: Some(Graph {
                    shape: lib.shape(),
                    dependencies: lib.targets(&self.packages).dependencies.clone(),
                    parts: lib.targets(&self.packages).parts.clone(),
                }),
            },
            Some(None) => {
                let (path, state) = self
                    .unread
                    .get_mut()
                    .unwrap_or_else(PoisonError::into_inner)
                    .get(uri)?
                    .clone();
                let graph = None;
                Record { path, state, graph }
            }
        };
        // A file that changed while this process worked: the libraries that it
        // did not compile saw the old one, and the next process has to know.
        let is_same =
            |old: &&Record| (old.state.kind, old.state.hash) == (new.state.kind, new.state.hash);
        Some(old.filter(|old| !is_same(old)).cloned().unwrap_or(new))
    }

    /// The number of files read and their size in bytes.
    pub fn scanned(&self) -> (usize, usize) {
        let libs = self
            .libraries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        libs.values()
            .flatten()
            .fold((0, 0), |(n, b), l| (n + 1, b + l.source.len()))
    }

    /// The canonical URI of a file.
    pub fn uri_of(&self, path: &Path) -> String {
        self.packages.canonicalize(&paths::file_uri(path))
    }

    /// Reads again the libraries in `changed` (created, edited or deleted
    /// files) and forgets what depends on them.
    ///
    /// What the compiler derives for a library depends on its own source and
    /// on the shape of the libraries that it reaches through imports, exports
    /// and parts. A change inside a function body therefore only affects the
    /// output of the library that holds it.
    pub fn invalidate<'p>(&mut self, changed: impl IntoIterator<Item = &'p Path>) -> Invalidation {
        let uris = changed.into_iter().map(|path| self.uri_of(path)).collect();
        self.invalidate_libraries(uris)
    }

    /// [`Self::invalidate`] with canonical URIs.
    pub(crate) fn invalidate_libraries(&mut self, changed: Vec<String>) -> Invalidation {
        let packages = &self.packages;
        let libraries = self
            .libraries
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let records = &self.records;
        // Files that the program never looked for cannot affect anything.
        let changed: Vec<String> = changed
            .into_iter()
            .filter(|uri| {
                let path = || paths::file_path(&packages.resolve(uri)?);
                let read = || path().map_or((FileState::MISSING, None), |path| read_source(&path));
                match (libraries.get(uri), records.get(uri)) {
                    (Some(old), _) => old.as_ref().map(|l| &*l.source) != read().1.as_deref(),
                    (None, Some(old)) => {
                        let (state, source) = read();
                        let is_same = match source {
                            Some(_) => old.graph.is_some() && old.state.hash == state.hash,
                            None => old.graph.is_none(),
                        };
                        !is_same
                    }
                    (None, None) => false,
                }
            })
            .collect();
        if changed.is_empty() {
            return Invalidation::default();
        }
        // The records of the libraries that this process did not load.
        let unloaded = || {
            let unloaded = records.iter();
            unloaded.filter(|(uri, _)| !libraries.contains_key(*uri))
        };
        let mut dependents: FxHashMap<String, Vec<String>> = FxHashMap::default();
        let mut owners: FxHashMap<String, Vec<String>> = FxHashMap::default();
        let mut add = |uri: &str, dependencies: &[String], parts: &[String]| {
            for t in dependencies {
                dependents
                    .entry(t.clone())
                    .or_default()
                    .push(uri.to_string());
            }
            for t in parts {
                owners.entry(t.clone()).or_default().push(uri.to_string());
            }
        };
        for lib in libraries.values().flatten() {
            let targets = lib.targets(packages);
            add(&lib.uri, &targets.dependencies, &targets.parts);
        }
        for (uri, record) in unloaded() {
            if let Some(graph) = &record.graph {
                add(uri, &graph.dependencies, &graph.parts);
            }
        }
        // Generated code imports the runtime, whose extensions it sees.
        if libraries.contains_key(RUNTIME) || records.contains_key(RUNTIME) {
            let all = libraries.values().flatten().map(|lib| lib.uri.clone());
            let recorded = unloaded().filter(|(_, r)| r.graph.is_some());
            dependents
                .entry(RUNTIME.to_string())
                .or_default()
                .extend(all.chain(recorded.map(|(uri, _)| uri.clone())));
        }
        // A missing generated library stands for its source.
        let missing = libraries.iter().filter(|(_, lib)| lib.is_none());
        let missing = missing.map(|(uri, _)| uri);
        let recorded = unloaded().filter(|(_, r)| r.graph.is_none());
        for missing in missing.chain(recorded.map(|(uri, _)| uri)) {
            if let Some(source) = source_of_generated(missing) {
                dependents.entry(source).or_default().push(missing.clone());
            }
        }
        // A part changes the library it belongs to.
        let mut units: Vec<String> = Vec::new();
        for uri in &changed {
            match owners.get(uri) {
                Some(o) => units.extend(o.iter().cloned()),
                None => units.push(uri.clone()),
            }
        }
        units.sort_unstable();
        units.dedup();
        let before: Vec<Option<Shape>> = units
            .iter()
            .map(|uri| shape_of(packages, libraries, records, uri))
            .collect();

        let reaching = |roots: &[String], with_parts: bool| {
            let mut out = FxHashSet::default();
            let mut queue = roots.to_vec();
            while let Some(uri) = queue.pop() {
                if out.contains(&uri) {
                    continue;
                }
                queue.extend(dependents.get(&uri).into_iter().flatten().cloned());
                if with_parts && let Some(Some(lib)) = libraries.get(&uri) {
                    queue.extend(lib.targets(packages).parts.iter().cloned());
                }
                out.insert(uri);
            }
            out
        };
        // The parts of a stale library refer to it.
        let stale = reaching(&changed, true);
        for uri in &stale {
            if let Some(Some(lib)) = libraries.get_mut(uri) {
                *lib = Arc::new(lib.renewed());
            }
        }
        for uri in &changed {
            libraries.remove(uri);
            self.records.remove(uri);
        }
        for uri in changed.iter().chain(&units) {
            if let Some(lib) = self.load(uri) {
                self.parts_of(&lib);
            }
        }
        let libraries = self
            .libraries
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (packages, records) = (&self.packages, &self.records);
        let shape = |uri: &str| shape_of(packages, libraries, records, uri);
        let reshaped: Vec<String> = units
            .iter()
            .zip(before)
            .filter(|(uri, before)| before.is_none() || *before != shape(uri))
            .map(|(uri, _)| uri.clone())
            .collect();
        let mut recompile = FxHashSet::default();
        let mut queue = reshaped;
        while let Some(uri) = queue.pop() {
            if !recompile.contains(&uri) {
                queue.extend(dependents.get(&uri).into_iter().flatten().cloned());
                recompile.insert(uri);
            }
        }
        recompile.extend(changed.into_iter().chain(units));
        Invalidation { stale, recompile }
    }

    /// Loads the library at `uri`, or `None` when it has no readable source.
    ///
    /// A generated library that does not exist yet, as in a clean checkout,
    /// stands for its source, which it will export.
    pub fn load(&self, uri: &str) -> Option<Arc<Library>> {
        self.load_file(uri).or_else(|| {
            let source = source_of_generated(&self.packages.canonicalize(uri))?;
            self.load_file(&source)
        })
    }

    fn load_file(&self, uri: &str) -> Option<Arc<Library>> {
        if uri.starts_with("dart:") {
            return None;
        }
        let canonical = self.packages.canonicalize(uri);
        let lock = || {
            self.libraries
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        };
        if let Some(l) = lock().get(&canonical) {
            return l.clone();
        }
        let node = self.packages.resolve(&canonical).and_then(|file| {
            let path = paths::file_path(&file)?;
            let (state, source) = read_source(&path);
            let Some(source) = source else {
                self.unread
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .insert(canonical.clone(), (path, state));
                return None;
            };
            let info = Arc::new(scan_dart_library(&source));
            Some(Arc::new(Library::new(
                canonical.clone(),
                path,
                source.into(),
                info,
                state,
            )))
        });
        lock().entry(canonical).or_insert(node).clone()
    }

    /// Loads the target of a directive of `from`.
    pub fn load_directive(&self, from: &Library, d: &Directive) -> Option<Arc<Library>> {
        self.load(&resolve_reference(&from.uri, &d.uri)?)
    }

    /// The parts of `lib`, in directive order.
    pub fn parts_of(&self, lib: &Arc<Library>) -> Vec<Arc<Library>> {
        lib.info
            .directives
            .iter()
            .filter(|d| d.kind == DirectiveKind::Part)
            .filter_map(|d| {
                let part = self.load_directive(lib, d)?;
                if is_owner(&part, lib) {
                    return None;
                }
                let _ = part.owner.set(Arc::downgrade(lib));
                Some(part)
            })
            .collect()
    }

    /// The names that the import `d` gives and the declarations of `lib` shadow.
    ///
    /// The generated library imports `lib` along with the imports of `lib`:
    /// there, both would be imported, and the name ambiguous.
    pub(crate) fn imported_names_shadowed(&self, lib: &Arc<Library>, d: &Directive) -> Vec<String> {
        if d.prefix.is_some() {
            return Vec::new();
        }
        let Some(target) = self.load_directive(lib, d) else {
            return Vec::new();
        };
        let imported = self.export_namespace(&target, &mut FxHashSet::default());
        let mut names: Vec<String> = self
            .declarations(lib)
            .iter()
            .filter(|(name, e)| {
                imported
                    .get(*name)
                    .is_some_and(|other| !other.library.ptr_eq(&e.library))
                    && d.allows(name)
            })
            .map(|(name, _)| name.clone())
            .collect();
        names.sort_unstable();
        names
    }

    /// The names that `lib` exports from other libraries and that mean something
    /// else in it, where they are imported (see
    /// [`Self::imported_names_shadowed`]).
    pub(crate) fn reexports_hidden_by_imports(&self, lib: &Arc<Library>) -> Vec<String> {
        let directives = &lib.info.directives;
        if !directives.iter().any(|d| d.kind == DirectiveKind::Export) {
            return Vec::new();
        }
        let exported = self.export_namespace(lib, &mut FxHashSet::default());
        let local = self.declarations(lib);
        let mut names: Vec<String> = Vec::new();
        for d in directives {
            if d.kind != DirectiveKind::Import || d.prefix.is_some() {
                continue;
            }
            let Some(target) = self.load_directive(lib, d) else {
                continue;
            };
            let imported = self.export_namespace(&target, &mut FxHashSet::default());
            names.extend(
                exported
                    .iter()
                    .filter(|(name, e)| {
                        imported
                            .get(*name)
                            .is_some_and(|other| !other.library.ptr_eq(&e.library))
                            && !local.contains_key(*name)
                            && d.allows(name)
                    })
                    .map(|(name, _)| name.clone()),
            );
        }
        names.sort_unstable();
        names.dedup();
        names
    }

    fn declarations(&self, lib: &Arc<Library>) -> Namespace {
        if let Some(d) = lib.declarations.get() {
            return Arc::clone(d);
        }
        let mut map = FxHashMap::default();
        let mut add = |unit: &Arc<Library>| {
            let entry = |kind, class| Entry {
                library: Arc::downgrade(lib),
                kind,
                class,
            };
            for (index, c) in unit.info.classes.iter().enumerate() {
                let class = Some((Arc::downgrade(unit), index));
                map.insert(c.name.clone(), entry(DeclarationKind::Class, class));
            }
            for f in &unit.info.functions {
                map.insert(f.name.clone(), entry(DeclarationKind::Function, None));
            }
            for v in &unit.info.variables {
                map.insert(v.name.clone(), entry(DeclarationKind::Variable, None));
            }
            for t in &unit.info.typedefs {
                map.insert(t.name.clone(), entry(DeclarationKind::Typedef, None));
            }
        };
        add(lib);
        for part in self.parts_of(lib) {
            add(&part);
        }
        Arc::clone(lib.declarations.get_or_init(|| Arc::new(map)))
    }

    /// Whether `lib` itself declares `name`.
    pub fn declares(&self, lib: &Arc<Library>, name: &str) -> bool {
        self.declarations(lib).contains_key(name)
    }

    /// Whether `lib` exports `name`.
    pub(crate) fn exports(&self, lib: &Arc<Library>, name: &str) -> bool {
        self.export_namespace(lib, &mut FxHashSet::default())
            .contains_key(name)
    }

    fn export_namespace(&self, lib: &Arc<Library>, visiting: &mut FxHashSet<String>) -> Namespace {
        if let Some(ns) = lib.exports.get() {
            return Arc::clone(ns);
        }
        if !visiting.insert(lib.uri.clone()) {
            return Arc::default();
        }
        let mut ns: FxHashMap<String, Entry> = self
            .declarations(lib)
            .iter()
            .filter(|(n, _)| !n.starts_with('_'))
            .map(|(n, e)| (n.clone(), e.clone()))
            .collect();
        for d in lib
            .info
            .directives
            .iter()
            .filter(|d| d.kind == DirectiveKind::Export)
        {
            let Some(target) = self.load_directive(lib, d) else {
                continue;
            };
            for (name, e) in self.export_namespace(&target, visiting).iter() {
                if d.allows(name) && !ns.contains_key(name) {
                    ns.insert(name.clone(), e.clone());
                }
            }
        }
        visiting.remove(&lib.uri);
        Arc::clone(lib.exports.get_or_init(|| Arc::new(ns)))
    }

    /// Resolves `name`, optionally behind an import prefix, in the scope of `lib`.
    ///
    /// # Errors
    ///
    /// Returns an error when two imports provide different declarations.
    pub fn resolve(
        &self,
        lib: &Arc<Library>,
        name: &str,
        prefix: Option<&str>,
    ) -> Result<Option<Declaration>, ProgramError> {
        let lib = &lib.owner();
        if prefix.is_none()
            && let Some(e) = self.declarations(lib).get(name)
        {
            return Ok(e.declaration(name));
        }
        let mut found: Option<Declaration> = None;
        for d in lib
            .info
            .directives
            .iter()
            .filter(|d| d.kind == DirectiveKind::Import)
        {
            if d.prefix.as_deref() != prefix || !d.allows(name) {
                continue;
            }
            let Some(target) = self.load_directive(lib, d) else {
                continue;
            };
            let ns = self.export_namespace(&target, &mut FxHashSet::default());
            let Some(decl) = ns.get(name).and_then(|e| e.declaration(name)) else {
                continue;
            };
            if let Some(f) = &found {
                let same_class = match (&f.class, &decl.class) {
                    (Some(a), Some(b)) => a.same(b),
                    (None, None) => true,
                    _ => false,
                };
                if !same_class && f.library.uri != decl.library.uri {
                    return Err(ProgramError(format!(
                        "'{name}' is imported from both {} and {} in {}",
                        f.library.uri, decl.library.uri, lib.uri
                    )));
                }
            }
            found = Some(decl);
        }
        Ok(found)
    }

    /// Resolves a possibly prefixed type name, such as `p.Name`.
    ///
    /// # Errors
    ///
    /// Returns an error when two imports provide different declarations.
    pub fn resolve_dotted(
        &self,
        lib: &Arc<Library>,
        name: &str,
    ) -> Result<Option<Declaration>, ProgramError> {
        match name.split_once('.') {
            Some((p, n)) => self.resolve(lib, n.trim(), Some(p.trim())),
            None => self.resolve(lib, name.trim(), None),
        }
    }
}

/// The Dart sources of a package that the generator looks at, sorted by path.
///
/// # Errors
///
/// Returns an error when a directory cannot be listed.
pub fn discover_sources(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    discover(root).map(|found| found.sources)
}

/// The sources of a package, and what the answer depends on.
pub(crate) struct Discovery {
    pub sources: Vec<PathBuf>,
    /// The directories that were looked at, before that.
    pub directories: Vec<(PathBuf, FileState)>,
}

/// [`discover_sources`], with the directories.
pub(crate) fn discover(root: &Path) -> std::io::Result<Discovery> {
    fn walk(dir: &Path, found: &mut Discovery) -> std::io::Result<()> {
        // A `pubspec.yaml` that comes or goes changes the directory too.
        let state = FileState::listing(dir);
        found.directories.push((dir.to_path_buf(), state));
        if state.kind != Kind::Listing || dir.join("pubspec.yaml").exists() {
            return Ok(());
        }
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            let (path, ty) = (e.path(), e.file_type()?);
            let name = e.file_name();
            let name = name.to_string_lossy();
            if ty.is_dir() {
                if !name.starts_with('.') {
                    walk(&path, found)?;
                }
            } else if ty.is_file() && name.ends_with(".dart") && !name.ends_with(".ngx.dart") {
                found.sources.push(path);
            }
        }
        Ok(())
    }
    let mut found = Discovery {
        sources: Vec::new(),
        directories: Vec::new(),
    };
    for d in ["lib", "web", "bin", "test", "example", "benchmark"] {
        walk(&root.join(d), &mut found)?;
    }
    let sources = &mut found.sources;
    sources.sort_by(|a, b| a.as_os_str().cmp(b.as_os_str()));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::{resolve_reference, resolve_uri};

    #[test]
    fn a_uri_that_names_no_file_is_not_resolved() {
        let base = "file:///x/a.dart";
        for uri in [
            "http://[",
            "%zz",
            "a.html?x",
            "a#b.html",
            "http://x/a.html",
            "file://host/a.html",
            "//host/a.html",
            "a%2Fb.html",
        ] {
            assert_eq!(resolve_reference(base, uri), None, "{uri}");
        }
        for (uri, resolved) in [
            ("a%20b.html", "file:///x/a b.html"),
            ("package:p/a.dart", "package:p/a.dart"),
            ("dart:core", "dart:core"),
            ("file:///y/a.dart", "file:///y/a.dart"),
        ] {
            assert_eq!(resolve_reference(base, uri).as_deref(), Some(resolved));
        }
    }

    #[test]
    fn resolves_relative_references() {
        assert_eq!(
            resolve_uri("package:a/src/b.dart", "../c.dart"),
            "package:a/c.dart"
        );
        assert_eq!(
            resolve_uri("package:a/b.dart", "../../c.dart"),
            "package:a/c.dart"
        );
        assert_eq!(resolve_uri("file:///x/lib/", ".."), "file:///x/");
        assert_eq!(
            resolve_uri("file:///x/.dart_tool/package_config.json", "../"),
            "file:///x/"
        );
        assert_eq!(
            resolve_uri("file:///x/y/a.dart", "z/b.dart"),
            "file:///x/y/z/b.dart"
        );
        assert_eq!(
            resolve_uri("file:///x/y/a.dart", "package:q/q.dart"),
            "package:q/q.dart"
        );
    }
}
