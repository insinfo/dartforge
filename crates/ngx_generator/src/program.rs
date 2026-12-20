//! Libraries, their namespaces and package resolution.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use rustc_hash::{FxHashMap, FxHashSet};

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
    declarations: OnceLock<Namespace>,
    exports: OnceLock<Namespace>,
    owner: OnceLock<Weak<Library>>,
}

impl std::fmt::Debug for Library {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Library").field(&self.uri).finish()
    }
}

impl Library {
    fn new(uri: String, path: String, source: Arc<str>, info: Arc<LibraryInfo>) -> Self {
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
            declarations: OnceLock::new(),
            exports: OnceLock::new(),
            owner: OnceLock::new(),
        }
    }

    /// The same source, without what was derived from other libraries.
    fn renewed(&self) -> Self {
        let (source, info) = (Arc::clone(&self.source), Arc::clone(&self.info));
        Self::new(self.uri.clone(), self.path.clone(), source, info)
    }

    /// Adds what other libraries can observe of this file to `out`: everything
    /// but the bodies of functions.
    fn write_shape(&self, out: &mut String) {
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

/// The text of a Dart file. Dart drops a byte order mark when it decodes one.
fn read_source(path: &str) -> Option<String> {
    let source = std::fs::read_to_string(path).ok()?;
    Some(match source.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => source,
    })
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

/// The libraries of a project, loaded on demand.
pub struct Program {
    pub packages: PackageResolver,
    libraries: Mutex<FxHashMap<String, Option<Arc<Library>>>>,
}

impl Program {
    /// Creates an empty program.
    pub fn new(packages: PackageResolver) -> Self {
        Program {
            packages,
            libraries: Mutex::new(FxHashMap::default()),
        }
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
        type Libraries = FxHashMap<String, Option<Arc<Library>>>;

        let changed: Vec<(String, &Path)> = changed
            .into_iter()
            .map(|path| (self.uri_of(path), path))
            .collect();
        let packages = &self.packages;
        let libraries = self
            .libraries
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let targets = |lib: &Library, kinds: &[DirectiveKind]| -> Vec<String> {
            lib.info
                .directives
                .iter()
                .filter(|d| kinds.contains(&d.kind))
                .flat_map(|d| std::iter::once(&d.uri).chain(&d.configurations))
                .filter_map(|uri| resolve_reference(&lib.uri, uri))
                .map(|uri| packages.canonicalize(&uri))
                .collect()
        };
        let dependency = [
            DirectiveKind::Import,
            DirectiveKind::Export,
            DirectiveKind::Part,
        ];
        let mut dependents: FxHashMap<String, Vec<String>> = FxHashMap::default();
        let mut owners: FxHashMap<String, Vec<String>> = FxHashMap::default();
        for lib in libraries.values().flatten() {
            for t in targets(lib, &dependency) {
                dependents.entry(t).or_default().push(lib.uri.clone());
            }
            for t in targets(lib, &[DirectiveKind::Part]) {
                owners.entry(t).or_default().push(lib.uri.clone());
            }
        }
        // Generated code imports the runtime, whose extensions it sees.
        if libraries.contains_key(RUNTIME) {
            let all = libraries.values().flatten().map(|lib| lib.uri.clone());
            dependents
                .entry(RUNTIME.to_string())
                .or_default()
                .extend(all);
        }
        // A missing generated library stands for its source.
        for (missing, _) in libraries.iter().filter(|(_, lib)| lib.is_none()) {
            if let Some(source) = source_of_generated(missing) {
                dependents.entry(source).or_default().push(missing.clone());
            }
        }
        // Files that the program never looked for cannot affect anything.
        let changed: Vec<String> = changed
            .into_iter()
            .filter(|(uri, path)| {
                libraries.get(uri).is_some_and(|old| {
                    let new = path.to_str().and_then(read_source);
                    old.as_ref().map(|l| &*l.source) != new.as_deref()
                })
            })
            .map(|(uri, _)| uri)
            .collect();
        if changed.is_empty() {
            return Invalidation::default();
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
        let shape = |libraries: &Libraries, uri: &str| {
            let lib = libraries.get(uri)?.as_ref()?;
            let mut out = String::new();
            lib.write_shape(&mut out);
            for part in targets(lib, &[DirectiveKind::Part]) {
                out.push('\0');
                if let Some(Some(part)) = libraries.get(&part) {
                    part.write_shape(&mut out);
                }
            }
            Some(out)
        };
        let before: Vec<Option<String>> = units.iter().map(|u| shape(libraries, u)).collect();

        let reaching = |roots: &[String], with_parts: Option<&Libraries>| {
            let mut out = FxHashSet::default();
            let mut queue = roots.to_vec();
            while let Some(uri) = queue.pop() {
                if out.contains(&uri) {
                    continue;
                }
                queue.extend(dependents.get(&uri).into_iter().flatten().cloned());
                if let Some(Some(lib)) = with_parts.and_then(|l| l.get(&uri)) {
                    queue.extend(targets(lib, &[DirectiveKind::Part]));
                }
                out.insert(uri);
            }
            out
        };
        // The parts of a stale library refer to it.
        let stale = reaching(&changed, Some(libraries));
        for uri in &stale {
            if let Some(Some(lib)) = libraries.get_mut(uri) {
                *lib = Arc::new(lib.renewed());
            }
        }
        for uri in &changed {
            libraries.remove(uri);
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
        let reshaped: Vec<String> = units
            .iter()
            .zip(before)
            .filter(|(uri, before)| before.is_none() || *before != shape(libraries, uri))
            .map(|(uri, _)| uri.clone())
            .collect();
        let mut recompile = reaching(&reshaped, None);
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
            let source = read_source(&path)?;
            let info = Arc::new(scan_dart_library(&source));
            Some(Arc::new(Library::new(
                canonical.clone(),
                path,
                source.into(),
                info,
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
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            let (path, ty) = (e.path(), e.file_type()?);
            let name = e.file_name();
            let name = name.to_string_lossy();
            if ty.is_dir() {
                if !name.starts_with('.') && !path.join("pubspec.yaml").exists() {
                    walk(&path, out)?;
                }
            } else if ty.is_file() && name.ends_with(".dart") && !name.ends_with(".ngx.dart") {
                out.push(path);
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    for d in ["lib", "web", "bin", "test", "example", "benchmark"] {
        let dir = root.join(d);
        if dir.is_dir() && !dir.join("pubspec.yaml").exists() {
            walk(&dir, &mut out)?;
        }
    }
    out.sort_by(|a, b| a.as_os_str().cmp(b.as_os_str()));
    Ok(out)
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
