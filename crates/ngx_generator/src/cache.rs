//! What a process leaves on disk for the next one.
//!
//! The file says what the last generation read, with the state of each file then,
//! what it generated and how the libraries depend on each other. When everything
//! is as it was, the next process only compares states. Otherwise the generator
//! starts from it and compiles what the changes affect (see
//! [`crate::incremental`]).
//!
//! A cache that is not whole, or that another program, package or configuration
//! wrote, does not exist. The layout, with little-endian numbers:
//!
//! * [`MAGIC`] and the hash of the rest;
//! * the key;
//! * the states, with the paths after them: the directories that were listed, the
//!   inputs, the generated files and the copies in `web/media`. Only the states change when the files are
//!   others with the same content, so they have a fixed size;
//! * the number of those files that are not known to be on disk;
//! * the problems of the libraries;
//! * the libraries and the outputs, which only a generation needs.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use rustc_hash::FxHashMap;

use crate::codegen::style_resources::Media;
use crate::css::Targets;
use crate::diagnostics::Problem;
use crate::fingerprint::{Check, FileState, Kind, read, xx_hash_64};
use crate::incremental::Options;
use crate::paths;
use crate::program::{Graph, Record};
use crate::template_maps::is_map_path;

/// The name and the version of the layout.
const MAGIC: &[u8; 8] = b"DFNGXC\x00\x03";
const CHECKSUM_END: usize = MAGIC.len() + 8;
const STATE_SIZE: usize = 48;

/// A generated text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Digest {
    pub hash: u64,
    pub length: u64,
}

impl Digest {
    pub fn of(bytes: &[u8]) -> Self {
        Digest {
            hash: xx_hash_64(bytes),
            length: bytes.len() as u64,
        }
    }
}

/// A generated file of a library.
#[derive(Clone, Debug)]
pub(crate) struct SavedFile {
    pub path: String,
    pub digest: Digest,
    /// The file, when it is known to have the text.
    pub disk: Option<FileState>,
}

/// A template or a style sheet.
#[derive(Clone, Debug)]
pub(crate) struct SavedResource {
    pub path: String,
    /// The path without symbolic links in its directory.
    pub normal: String,
    pub state: FileState,
}

/// What a source produced.
#[derive(Clone, Debug)]
pub(crate) struct SavedOutput {
    pub source: String,
    pub uri: String,
    pub is_refused: bool,
    /// The library, its companion and its template map.
    pub files: [Option<SavedFile>; 3],
    pub problems: Vec<Problem>,
    pub resources: Vec<SavedResource>,
    pub media: Vec<Media>,
}

/// Everything that is saved.
#[derive(Debug, Default)]
pub(crate) struct Snapshot {
    pub directories: Vec<(String, FileState)>,
    pub libraries: Vec<(String, Record)>,
    /// By the path of the source.
    pub outputs: Vec<SavedOutput>,
    /// The copies in `web/media` and their list. `None` when they are not known to
    /// be as they should.
    pub copies: Option<Vec<(String, FileState)>>,
}

/// Where the cache of a package is, and what it has to be made of.
#[derive(Debug)]
pub(crate) struct Store {
    root: PathBuf,
    options: Options,
    path: PathBuf,
    key: String,
}

/// What the outputs depend on besides the files that a generation reads. `None`
/// when it cannot be known.
fn key(root: &Path, options: &Options) -> Option<String> {
    let program = std::env::current_exe().ok()?;
    let state = FileState::entry(&program);
    if state.kind != Kind::Entry || state.stat == [0; 4] {
        return None;
    }
    let hash = |name: &str| match read(&root.join(name)) {
        (state, Some(_)) => Some(format!("{:x}", state.hash)),
        (state, None) => (state.kind == Kind::Missing).then(String::new),
    };
    Some(format!(
        "{} {:x?}\n{}\nsass {}\nconfigurations {:?}\ncodegen only {}\nglobal styles {}\npackages {}\nngx.json {}",
        program.to_str()?,
        state.stat,
        root.to_str()?,
        options.allow_sass,
        options.configurations,
        options.codegen_only,
        options.global_styles,
        hash(".dart_tool/package_config.json")?,
        hash("ngx.json")?,
    ))
}

impl Store {
    /// The cache of the package at `root`, a path without symbolic links.
    pub fn of(root: &Path, options: &Options) -> Option<Self> {
        Some(Store {
            root: root.to_path_buf(),
            options: options.clone(),
            path: root.join(".dart_tool/dartforge/ngx_cache.bin"),
            key: key(root, options)?,
        })
    }

    /// The key of what is made for `targets`.
    fn key_for(&self, targets: &Targets) -> String {
        format!("{}\nbrowsers {targets}", self.key)
    }

    /// The cache on disk, if it is good and for the browsers of `targets`.
    pub fn load(&self, targets: &Targets) -> Option<Cache> {
        Cache::read(std::fs::read(&self.path).ok()?, &self.key_for(targets))
    }

    /// Writes a cache. Another process sees the old one or the whole new one. It is
    /// only a cache: one that cannot be written is left out.
    fn write(&self, bytes: &[u8]) {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        // The configuration that was read may be older than the key.
        if key(&self.root, &self.options).as_ref() != Some(&self.key) {
            return;
        }
        let Some(directory) = self.path.parent() else {
            return;
        };
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let temporary = directory.join(format!("ngx_cache.{}.{count}.tmp", std::process::id()));
        let written = std::fs::create_dir_all(directory)
            .and_then(|()| std::fs::write(&temporary, bytes))
            .and_then(|()| std::fs::rename(&temporary, &self.path));
        if written.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
    }

    /// Writes what was made for the browsers of `targets`.
    pub fn save(&self, snapshot: &Snapshot, targets: &Targets) {
        self.write(&encode(snapshot, &self.key_for(targets)));
    }

    /// Writes `cache` again with the states that a check found.
    pub fn refresh(&self, mut cache: Cache, checks: &[Check]) {
        let mut changed = false;
        for (i, check) in checks.iter().enumerate() {
            if let Check::Refreshed(state) = check
                && cache.state(i).is_none_or(|old| old.stat != state.stat)
            {
                let at = cache.states + i * STATE_SIZE;
                cache.bytes[at..at + STATE_SIZE].copy_from_slice(&state_bytes(*state));
                changed = true;
            }
        }
        if changed {
            seal(&mut cache.bytes);
            self.write(&cache.bytes);
        }
    }
}

/// Writes the hash of the content.
fn seal(bytes: &mut [u8]) {
    let hash = xx_hash_64(&bytes[CHECKSUM_END..]);
    bytes[MAGIC.len()..CHECKSUM_END].copy_from_slice(&hash.to_le_bytes());
}

fn state_bytes(state: FileState) -> [u8; STATE_SIZE] {
    let [a, b, c, d] = state.stat;
    let mut out = [0; STATE_SIZE];
    let numbers = [state.kind as u64, a, b, c, d, state.hash];
    for (out, n) in out.as_chunks_mut::<8>().0.iter_mut().zip(numbers) {
        *out = n.to_le_bytes();
    }
    out
}

#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    fn number(&mut self, mut n: u64) {
        while n >= 0x80 {
            self.bytes.push(n as u8 | 0x80);
            n >>= 7;
        }
        self.bytes.push(n as u8);
    }

    fn count(&mut self, n: usize) {
        self.number(n as u64);
    }

    fn text(&mut self, text: &str) {
        self.count(text.len());
        self.bytes.extend_from_slice(text.as_bytes());
    }

    fn problem(&mut self, p: &Problem) {
        self.text(&p.message);
        self.text(&p.path);
        self.count(p.line);
        self.count(p.column);
        self.text(p.code.unwrap_or_default());
        self.count(usize::from(p.unsupported) + 2 * usize::from(p.is_warning));
    }
}

/// A list of different strings.
#[derive(Default)]
struct Names<'a> {
    list: Vec<&'a str>,
    index: FxHashMap<&'a str, usize>,
}

impl<'a> Names<'a> {
    fn add(&mut self, name: &'a str) -> usize {
        *self.index.entry(name).or_insert_with(|| {
            self.list.push(name);
            self.list.len() - 1
        })
    }
}

fn encode(snapshot: &Snapshot, key: &str) -> Vec<u8> {
    let mut inputs: Names = Names::default();
    let mut states: Vec<FileState> = Vec::new();
    let mut input = |path, state: FileState| {
        let i = inputs.add(path);
        match states.get_mut(i) {
            Some(known) => *known = known.merge(state),
            None => states.push(state),
        }
        i
    };
    let mut uris = Names::default();
    let mut rest = Writer::default();
    rest.count(snapshot.libraries.len());
    for (uri, record) in &snapshot.libraries {
        rest.count(uris.add(uri));
        rest.count(input(&record.path, record.state));
        match &record.graph {
            None => rest.count(0),
            Some(graph) => {
                rest.count(1);
                rest.number(graph.shape);
                for list in [&graph.dependencies, &graph.parts] {
                    rest.count(list.len());
                    for uri in list {
                        rest.count(uris.add(uri));
                    }
                }
            }
        }
    }
    let mut generated: Vec<(&str, FileState)> = Vec::new();
    let mut pending = 0;
    for o in &snapshot.outputs {
        rest.text(&o.source);
        rest.count(uris.add(&o.uri));
        rest.count(usize::from(o.is_refused));
        for file in &o.files {
            match file {
                None => rest.count(0),
                Some(file) => {
                    // The place of its state, if there is one.
                    rest.count(1 + usize::from(file.disk.is_some()));
                    if let Some(state) = file.disk {
                        rest.count(generated.len());
                        generated.push((&file.path, state));
                    } else {
                        pending += 1;
                    }
                    rest.number(file.digest.hash);
                    rest.number(file.digest.length);
                }
            }
        }
        rest.count(o.resources.len());
        for r in &o.resources {
            rest.count(input(&r.path, r.state));
            rest.text(if r.normal == r.path { "" } else { &r.normal });
        }
        rest.count(o.media.len());
        for m in &o.media {
            rest.text(&m.name);
            rest.text(&m.source);
        }
    }
    let copies = snapshot.copies.as_deref().unwrap_or_default().iter();
    let copies = copies.map(|(p, s)| (p.as_str(), *s));
    pending += usize::from(snapshot.copies.is_none());

    let mut out = Writer {
        bytes: vec![0; CHECKSUM_END],
    };
    out.bytes[..MAGIC.len()].copy_from_slice(MAGIC);
    out.text(key);
    let directories = snapshot.directories.iter().map(|(p, s)| (p.as_str(), *s));
    let inputs = inputs.list.into_iter().zip(states);
    let numbers = [
        directories.len(),
        inputs.len(),
        generated.len(),
        copies.len(),
    ];
    for n in numbers {
        out.count(n);
    }
    let files = directories.chain(inputs).chain(generated).chain(copies);
    for (_, state) in files.clone() {
        out.bytes.extend_from_slice(&state_bytes(state));
    }
    for (path, _) in files {
        out.text(path);
    }
    out.count(pending);
    let with_problems = || {
        let outputs = snapshot.outputs.iter().enumerate();
        outputs.filter(|(_, o)| !o.problems.is_empty() || o.is_refused)
    };
    out.count(with_problems().count());
    for (i, o) in with_problems() {
        out.count(i);
        out.count(usize::from(o.is_refused));
        out.count(o.problems.len());
        for p in &o.problems {
            out.problem(p);
        }
    }
    out.count(uris.list.len());
    for uri in uris.list {
        out.text(uri);
    }
    out.bytes.append(&mut rest.bytes);
    seal(&mut out.bytes);
    out.bytes
}

/// Reads what a [`Writer`] wrote. Everything is checked, although the hash of the
/// file was right.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let bytes = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(bytes)
    }

    fn number(&mut self) -> Option<u64> {
        let mut n = 0;
        for shift in (0..64).step_by(7) {
            let b = self.take(1)?[0];
            n |= u64::from(b & 0x7f) << shift;
            if b < 0x80 {
                return Some(n);
            }
        }
        None
    }

    fn count(&mut self) -> Option<usize> {
        self.number()?.try_into().ok()
    }

    fn text(&mut self) -> Option<&'a str> {
        let length = self.count()?;
        std::str::from_utf8(self.take(length)?).ok()
    }

    fn list<T>(&mut self, mut read: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let n = self.count()?;
        (0..n).map(|_| read(self)).collect()
    }

    fn problem(&mut self) -> Option<Problem> {
        let (message, path) = (self.text()?.to_string(), self.text()?.to_string());
        let (line, column) = (self.count()?, self.count()?);
        let code = self.text()?;
        let flags = self.count()?;
        Some(Problem {
            message,
            path,
            line,
            column,
            unsupported: flags & 1 != 0,
            code: (!code.is_empty()).then(|| interned(code)),
            is_warning: flags & 2 != 0,
        })
    }
}

/// The code of a diagnostic. There are a few dozen of them.
fn interned(code: &str) -> &'static str {
    static CODES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut codes = CODES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = codes.iter().find(|c| **c == code) {
        return known;
    }
    let code: &'static str = Box::leak(code.into());
    codes.push(code);
    code
}

/// A cache that was read. The paths and the states are by index: directories,
/// inputs, generated files and copies.
pub(crate) struct Cache {
    bytes: Vec<u8>,
    /// Where the states start.
    states: usize,
    /// Where each path is.
    paths: Vec<(usize, usize)>,
    directories: usize,
    inputs: usize,
    generated: usize,
    /// How many files are not known to be on disk.
    pending: usize,
    /// The libraries with problems: the index of the output, whether it is refused,
    /// and the problems.
    problems: Vec<(usize, bool, Vec<Problem>)>,
    /// Where the part for a generation starts.
    rest: usize,
}

/// What can be said without a generation.
pub(crate) struct Report {
    pub warnings: Vec<Problem>,
    pub refused: Vec<Problem>,
    pub refused_libraries: usize,
    /// The number of generated files.
    pub files: usize,
}

impl Cache {
    fn read(bytes: Vec<u8>, key: &str) -> Option<Self> {
        let hash = u64::from_le_bytes(bytes.get(MAGIC.len()..CHECKSUM_END)?.try_into().ok()?);
        if !bytes.starts_with(MAGIC) || xx_hash_64(&bytes[CHECKSUM_END..]) != hash {
            return None;
        }
        let mut r = Reader {
            bytes: &bytes,
            at: CHECKSUM_END,
        };
        if r.text()? != key {
            return None;
        }
        let (directories, inputs) = (r.count()?, r.count()?);
        let (generated, copies) = (r.count()?, r.count()?);
        let n = directories.checked_add(inputs)?.checked_add(generated)?;
        let n = n.checked_add(copies)?;
        let states = r.at;
        r.take(n.checked_mul(STATE_SIZE)?)?;
        let mut paths = Vec::with_capacity(n);
        for _ in 0..n {
            let length = r.text()?.len();
            paths.push((r.at - length, r.at));
        }
        let pending = r.count()?;
        let problems = r.list(|r| {
            let (output, is_refused) = (r.count()?, r.count()? != 0);
            Some((output, is_refused, r.list(Reader::problem)?))
        })?;
        let rest = r.at;
        Some(Cache {
            states,
            paths,
            directories,
            inputs,
            generated,
            pending,
            problems,
            rest,
            bytes,
        })
    }

    fn path(&self, i: usize) -> Option<&str> {
        let (start, end) = *self.paths.get(i)?;
        std::str::from_utf8(self.bytes.get(start..end)?).ok()
    }

    fn state(&self, i: usize) -> Option<FileState> {
        let at = self.states + i * STATE_SIZE;
        let bytes = self.bytes.get(at..at + STATE_SIZE)?.as_chunks::<8>().0;
        let n = |i: usize| u64::from_le_bytes(bytes[i]);
        Some(FileState {
            kind: Kind::of(n(0))?,
            stat: [n(1), n(2), n(3), n(4)],
            hash: n(5),
        })
    }

    /// Compares every file with its state.
    pub fn check(&self, threads: usize) -> Vec<Check> {
        /// How many files are worth a thread.
        const CHUNK: usize = 400;
        let n = self.paths.len();
        let check = |i: usize| match (self.path(i), self.state(i)) {
            (Some(path), Some(state)) => state.check(Path::new(path)),
            _ => Check::Changed,
        };
        let mut checks = vec![Check::Changed; n];
        let threads = threads.min(n / CHUNK).max(1);
        let size = n.div_ceil(threads).max(1);
        let work = |(part, checks): (usize, &mut [Check])| {
            for (i, c) in checks.iter_mut().enumerate() {
                *c = check(part * size + i);
            }
        };
        std::thread::scope(|s| {
            let mut parts = checks.chunks_mut(size).enumerate();
            let first = parts.next();
            for part in parts {
                s.spawn(move || work(part));
            }
            if let Some(first) = first {
                work(first);
            }
        });
        checks
    }

    /// What a generation would say, when nothing changed. Without `partial`, a
    /// refused library keeps everything from being written, and what is on disk
    /// does not matter.
    pub fn report(&mut self, checks: &[Check], partial: bool) -> Option<Report> {
        let refused_libraries = self.problems.iter().filter(|p| p.1).count();
        let writes = partial || refused_libraries == 0;
        let read = self.directories + self.inputs;
        let needed = if writes { checks.len() } else { read };
        if writes && self.pending > 0 || checks[..needed].contains(&Check::Changed) {
            return None;
        }
        let mut report = Report {
            warnings: Vec::new(),
            refused: Vec::new(),
            refused_libraries,
            // The template maps are not counted with the generated files.
            files: (read..read + self.generated)
                .filter(|i| self.path(*i).is_some_and(|p| !is_map_path(Path::new(p))))
                .count(),
        };
        for (_, is_refused, problems) in std::mem::take(&mut self.problems) {
            if is_refused {
                report.refused.extend(problems);
            } else {
                report.warnings.extend(problems);
            }
        }
        Some(report)
    }

    /// Everything, with the states that `checks` found, and what changed.
    pub fn snapshot(&self, checks: &[Check]) -> Option<(Snapshot, Changed)> {
        let mut r = Reader {
            bytes: &self.bytes,
            at: self.rest,
        };
        let mut changed = Changed::default();
        let file = |i: usize| -> Option<(String, FileState, bool)> {
            let state = match checks.get(i)? {
                Check::Refreshed(state) => *state,
                _ => self.state(i)?,
            };
            let is_changed = checks[i] == Check::Changed;
            Some((self.path(i)?.to_string(), state, is_changed))
        };
        let uris: Vec<&str> = r.list(Reader::text)?;
        let uri = |r: &mut Reader| uris.get(r.count()?).map(ToString::to_string);
        let input = |r: &mut Reader| file(self.directories + r.count()?);
        let mut libraries = Vec::new();
        for _ in 0..r.count()? {
            let uri_of_library = uri(&mut r)?;
            let (path, state, is_changed) = input(&mut r)?;
            let graph = if r.count()? == 0 {
                None
            } else {
                Some(Graph {
                    shape: r.number()?,
                    dependencies: r.list(uri)?,
                    parts: r.list(uri)?,
                })
            };
            if is_changed {
                changed.libraries.push(uri_of_library.clone());
            }
            libraries.push((uri_of_library, Record { path, state, graph }));
        }
        let mut outputs = Vec::new();
        let mut problems = self.problems.iter().peekable();
        while r.at < self.bytes.len() {
            let source = r.text()?.to_string();
            let uri = uri(&mut r)?;
            let is_refused = r.count()? != 0;
            let mut files = [None, None, None];
            let mut is_on_disk = true;
            for saved in &mut files {
                let disk = match r.count()? {
                    0 => continue,
                    1 => None,
                    _ => Some(file(self.directories + self.inputs + r.count()?)?),
                };
                let digest = Digest {
                    hash: r.number()?,
                    length: r.number()?,
                };
                let disk = disk.filter(|(.., is_changed)| !is_changed);
                is_on_disk &= disk.is_some();
                let (path, disk) = disk.map(|(path, state, _)| (path, state)).unzip();
                *saved = Some(SavedFile {
                    path: path.unwrap_or_default(),
                    digest,
                    disk,
                });
            }
            let mut is_stale = false;
            let resources = r.list(|r| {
                let (path, state, is_changed) = input(r)?;
                is_stale |= is_changed;
                let normal = match r.text()? {
                    "" => path.clone(),
                    normal => normal.to_string(),
                };
                Some(SavedResource {
                    path,
                    normal,
                    state,
                })
            })?;
            if is_stale {
                changed.sources.push(PathBuf::from(&source));
            }
            if !is_on_disk {
                changed.generated.push(PathBuf::from(&source));
            }
            let media = r.list(|r| {
                Some(Media {
                    name: r.text()?.to_string(),
                    source: r.text()?.to_string(),
                })
            })?;
            let problems = problems.next_if(|(i, ..)| *i == outputs.len());
            outputs.push(SavedOutput {
                source,
                uri,
                is_refused,
                files,
                problems: problems.map(|(.., p)| p.clone()).unwrap_or_default(),
                resources,
                media,
            });
        }
        let directories: Option<Vec<_>> = (0..self.directories).map(file).collect();
        let directories = directories?.into_iter().map(|(path, state, is_changed)| {
            changed.directories |= is_changed;
            (path, state)
        });
        let snapshot = Snapshot {
            directories: directories.collect(),
            libraries,
            outputs,
            // A generation looks at them again.
            copies: None,
        };
        Some((snapshot, changed))
    }
}

/// What is not as it was.
#[derive(Debug, Default)]
pub(crate) struct Changed {
    /// Whether the set of sources may be another.
    pub directories: bool,
    /// The canonical URIs of the files.
    pub libraries: Vec<String>,
    /// The sources with a template or a style sheet that changed.
    pub sources: Vec<PathBuf>,
    /// The sources with a generated file that is not on disk as it should.
    pub generated: Vec<PathBuf>,
}

/// The text of a path, for a [`Snapshot`]. `None` when it has no text.
pub(crate) fn path_text(path: &Path) -> Option<String> {
    paths::normal(path.to_path_buf()).to_str().map(String::from)
}

#[cfg(test)]
mod tests {
    use super::{Cache, Digest, SavedFile, SavedOutput, SavedResource, Snapshot, encode};
    use crate::codegen::style_resources::Media;
    use crate::diagnostics::Problem;
    use crate::fingerprint::{Check, FileState, Kind};
    use crate::program::{Graph, Record};

    fn state(hash: u64) -> FileState {
        FileState {
            kind: Kind::File,
            stat: [1, 2, 3, u64::MAX],
            hash,
        }
    }

    fn sample() -> Snapshot {
        let problem = Problem {
            message: "é".to_string(),
            path: "/a.dart".to_string(),
            line: 1,
            column: 300,
            unsupported: false,
            code: Some("NG8113"),
            is_warning: true,
        };
        let resource = |path: &str| SavedResource {
            path: path.to_string(),
            normal: format!("/real{path}"),
            state: state(7),
        };
        let output = |source: &str, problems| SavedOutput {
            source: source.to_string(),
            uri: format!("package:a{source}"),
            is_refused: source == "/b.dart",
            files: [
                Some(SavedFile {
                    path: format!("{source}.ngx"),
                    digest: Digest::of(b"text"),
                    disk: Some(state(9)),
                }),
                None,
                None,
            ],
            problems,
            resources: vec![resource("/a.html"), resource("/a.css")],
            media: vec![Media {
                name: "a-3KIEXZKG.png".to_string(),
                source: "/a.png".to_string(),
            }],
        };
        let library = |path: &str, graph| {
            let record = Record {
                path: path.to_string(),
                state: state(1),
                graph,
            };
            (format!("package:a{path}"), record)
        };
        let graph = Graph {
            shape: u64::MAX,
            dependencies: vec!["package:a/b.dart".to_string(), "package:z/z".to_string()],
            parts: Vec::new(),
        };
        Snapshot {
            directories: vec![("/lib".to_string(), state(0))],
            libraries: vec![library("/a.dart", Some(graph)), library("/b.dart", None)],
            outputs: vec![output("/a.dart", vec![problem]), output("/b.dart", vec![])],
            copies: None,
        }
    }

    #[test]
    fn a_snapshot_is_read_as_it_was_written() {
        let snapshot = sample();
        let bytes = encode(&snapshot, "key");
        let cache = Cache::read(bytes.clone(), "key").unwrap();
        assert_eq!(cache.paths.len(), 7);
        let (read, changed) = cache.snapshot(&[Check::Same; 7]).unwrap();
        assert_eq!(format!("{read:?}"), format!("{snapshot:?}"));
        assert_eq!(
            format!("{changed:?}"),
            format!("{:?}", super::Changed::default())
        );
        let (_, changed) = cache.snapshot(&[Check::Changed; 7]).unwrap();
        assert!(changed.directories);
        assert_eq!(changed.libraries, ["package:a/a.dart", "package:a/b.dart"]);
        assert_eq!((changed.sources.len(), changed.generated.len()), (2, 2));
        assert!(Cache::read(bytes, "other").is_none());
    }

    #[test]
    fn a_cache_that_is_not_whole_does_not_exist() {
        let bytes = encode(&sample(), "key");
        for end in 0..bytes.len() {
            assert!(Cache::read(bytes[..end].to_vec(), "key").is_none(), "{end}");
        }
        for i in 0..bytes.len() {
            let mut bytes = bytes.clone();
            bytes[i] ^= 4;
            assert!(Cache::read(bytes, "key").is_none(), "{i}");
        }
        let mut bytes = bytes;
        bytes.push(0);
        assert!(Cache::read(bytes, "key").is_none());
    }
}
