//! Regeneration of only what a change affects.
//!
//! A [`Generator`] keeps the scanned program and the outputs of a package in
//! memory. [`Generator::update`] receives the paths that changed and returns
//! the outputs that are different now; [`Update::write`] puts them on disk.
//!
//! ```no_run
//! use dartforge_ngx_generator::incremental::{Generator, Options};
//! use std::path::{Path, PathBuf};
//!
//! let (mut generator, first) = Generator::open(Path::new("app"), Options::default())?;
//! first.write()?;
//! let update = generator.update(&[PathBuf::from("lib/hero.html")])?;
//! for change in &update.changes {
//!     println!("{}", change.path.display());
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::browserslist;
use crate::cache::{
    Changed, Digest, Report, SavedFile, SavedOutput, SavedResource, Snapshot, Store, path_text,
};
use crate::codegen::style_resources::Media;
use crate::codegen::{Resources, with_resources};
use crate::css::Targets;
use crate::diagnostics::Problem;
use crate::emit::{Compiler, Outcome};
use crate::fingerprint::FileState;
use crate::global_styles;
use crate::media::MediaFiles;
use crate::paths;
use crate::program::{Invalidation, ProgramError, discover};
use crate::project;
use crate::template_maps;

/// The first line of every generated file.
const HEADER: &str = "// GENERATED CODE - DO NOT MODIFY BY HAND.";

/// How many sources are worth a thread.
const PER_THREAD: usize = 4;

/// How a [`Generator`] works.
#[derive(Clone, Debug)]
pub struct Options {
    /// The number of threads that compile. At least one is used.
    pub threads: usize,
    /// See [`Compiler::allow_sass`].
    pub allow_sass: bool,
    /// Whether the command starts from what the last process left in
    /// `.dart_tool/dartforge/ngx_cache.bin` and leaves its own state there.
    /// [`Generator::open`] does neither.
    pub cache: bool,
    /// The configurations of `ngx.json` applied in order, as `ngx build -c`.
    pub configurations: Vec<String>,
    /// `ngx build --codegen-only`: an application (`"browser"`) does not get
    /// its default configuration.
    pub codegen_only: bool,
    /// Whether the global style sheets of `web/` are compiled to the `.css` files
    /// next to them, as `ngx build` does (`globalStyles` of its `BuildOptions`).
    /// `ngx serve` compiles and serves them itself.
    pub global_styles: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            threads: std::thread::available_parallelism().map_or(1, usize::from),
            allow_sass: false,
            cache: true,
            configurations: Vec::new(),
            codegen_only: false,
            global_styles: true,
        }
    }
}

/// A generated file that is different now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    /// The new content, or `None` when the file must not exist any more. A
    /// template map is not text.
    pub text: Option<Arc<[u8]>>,
}

/// A library that the official compiler must handle.
#[derive(Clone, Debug)]
pub struct Refusal {
    pub source: PathBuf,
    pub problems: Vec<Problem>,
}

/// What looks wrong in a library that is generated.
#[derive(Clone, Debug)]
pub struct Warnings {
    pub source: PathBuf,
    pub problems: Vec<Problem>,
}

/// The result of a build.
#[derive(Debug, Default)]
pub struct Update {
    /// The generated files that changed, by path.
    pub changes: Vec<Change>,
    /// Every library that is refused now, changed or not, by path. Its files on
    /// disk are not touched: they belong to the official compiler.
    pub refused: Vec<Refusal>,
    /// The warnings of every library that has some now, changed or not, by
    /// path.
    pub warnings: Vec<Warnings>,
    /// The sources that were compiled, by path.
    pub compiled: Vec<PathBuf>,
    /// The files that `web/media` needs now. `None` in a package without a `web`
    /// directory, whose styles have them inside.
    pub media: Option<MediaFiles>,
}

/// What [`Update::write`] did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub written: Vec<PathBuf>,
    /// Files that already had the new content. They were not touched.
    pub unchanged: Vec<PathBuf>,
    pub deleted: Vec<PathBuf>,
    /// The files that were copied to `web/media`.
    pub copied: Vec<PathBuf>,
}

impl Update {
    /// Writes the changes to disk. A file that already has its content is left
    /// as it is, with its modification time, and only a file with the header of
    /// generated code is deleted.
    ///
    /// # Errors
    ///
    /// Returns the first error of the file system. The changes before it were
    /// written; writing again is safe.
    pub fn write(&self) -> io::Result<Written> {
        self.write_noting(None)
    }

    /// [`Self::write`], which tells the generator the state of every file that has
    /// the content that it should.
    pub(crate) fn write_noting(
        &self,
        mut generator: Option<&mut Generator>,
    ) -> io::Result<Written> {
        let mut note = |path: &Path, state| {
            if let Some(g) = &mut generator {
                g.written.insert(path.to_path_buf(), state);
            }
        };
        let mut done = Written::default();
        // The map of a generated CSS file goes while that file says so.
        let (maps, others): (Vec<&Change>, Vec<&Change>) = self
            .changes
            .iter()
            .partition(|c| c.text.is_none() && is_css_map(&c.path));
        for change in maps.into_iter().chain(others) {
            let path = &change.path;
            // The template maps are not listed: no tool but ngx reads them.
            let is_map = template_maps::is_map_path(path);
            let current = match read_open(path) {
                Ok(file) => Some(file),
                Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                Err(e) => return Err(e),
            };
            match (&change.text, current) {
                (Some(text), Some((file, old))) if *old == **text => {
                    note(path, FileState::of_file(&file, &old));
                    if !is_map {
                        done.unchanged.push(path.clone());
                    }
                }
                // A CSS file that ngx did not write since the compilation.
                (Some(_), Some((_, old)))
                    if is_css(path)
                        && !old.starts_with(global_styles::GENERATED_CSS_MARKER.as_bytes()) => {}
                (Some(text), current) => {
                    let missing = current.is_none();
                    drop(current);
                    if is_map
                        && missing
                        && let Some(parent) = path.parent()
                    {
                        std::fs::create_dir_all(parent)?;
                    }
                    let mut file = File::create(path)?;
                    file.write_all(text)?;
                    note(path, FileState::of_file(&file, text));
                    if !is_map {
                        done.written.push(path.clone());
                    }
                }
                (None, Some((file, old))) if is_map || is_deletable(path, &old) => {
                    drop(file);
                    std::fs::remove_file(path)?;
                    if !is_map {
                        done.deleted.push(path.clone());
                    }
                }
                (None, _) => {}
            }
        }
        if let Some(media) = &self.media {
            let copied = media.write()?;
            done.copied = copied.written;
            done.deleted.extend(copied.deleted);
            if let Some(g) = generator {
                g.copies = Some(copied.states);
            }
        }
        Ok(done)
    }
}

/// The file at `path` and its content.
fn read_open(path: &Path) -> io::Result<(File, Vec<u8>)> {
    let mut file = File::open(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok((file, bytes))
}

/// A generated file. One from another process is only on disk.
#[derive(Clone, Debug)]
struct Text {
    digest: Digest,
    text: Option<Arc<[u8]>>,
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self::from(text.into_bytes())
    }
}

impl From<Vec<u8>> for Text {
    fn from(bytes: Vec<u8>) -> Self {
        Text {
            digest: Digest::of(&bytes),
            text: Some(bytes.into()),
        }
    }
}

impl PartialEq for Text {
    fn eq(&self, other: &Self) -> bool {
        self.digest == other.digest
    }
}

/// The generated files of one source.
#[derive(Clone, Debug, Default, PartialEq)]
struct Files {
    main: Option<Text>,
    companion: Option<Text>,
    /// The template map of the `.ngx.dart` file.
    map: Option<Text>,
}

/// What the last compilation of a source produced.
struct Output {
    /// The canonical URI of the library.
    uri: String,
    /// `None` when the library is refused.
    files: Option<Files>,
    /// Why the library is refused, or the warnings of one that is not.
    problems: Vec<Problem>,
    /// The templates and style sheets that the output depends on, whether or
    /// not they exist.
    resources: FxHashSet<PathBuf>,
    /// The same files by the paths that were read, as they were then.
    read: Vec<(String, PathBuf, FileState)>,
    /// The files that the styles name.
    media: Vec<Media>,
}

/// Generates a package and keeps its state for the next change.
pub struct Generator {
    root: PathBuf,
    options: Options,
    compiler: Compiler,
    outputs: BTreeMap<PathBuf, Output>,
    /// The directories that were listed to find the sources.
    directories: Vec<(PathBuf, FileState)>,
    /// The generated files that are on disk with their text.
    written: FxHashMap<PathBuf, FileState>,
    /// The files of `web/media` and their list, once they are as they should.
    copies: Option<Vec<(PathBuf, FileState)>>,
    /// The sources from another process with a generated file that is not on disk
    /// as it should. They have to be compiled before anything is written.
    owed: FxHashSet<PathBuf>,
    /// The generated CSS files of `web/` without a style sheet, and the maps of
    /// generated CSS files, that the last listing found.
    stale: Vec<PathBuf>,
}

/// How a process starts.
pub(crate) enum Start {
    /// Nothing changed since the last one.
    Same(Report),
    Generated(Box<Generator>, Update),
}

/// Starts with the package at `root`, a path without symbolic links, from what the
/// last process left in `store`. With `partial`, the answer may be that nothing
/// changed for a command that has this option.
pub(crate) fn start(
    root: &Path,
    options: &Options,
    store: Option<&Store>,
    partial: Option<bool>,
) -> Result<Start, ProgramError> {
    // They may depend on the date and on the environment, so the cache does not
    // have them.
    let read = project_of(root, options)?;
    if let Some(store) = store
        && let Some(mut cache) = store.load(&read.targets)
    {
        let checks = cache.check(options.threads);
        if let Some(partial) = partial
            && let Some(report) = cache.report(&checks, partial)
        {
            store.refresh(cache, &checks);
            return Ok(Start::Same(report));
        }
        if let Some((snapshot, changed)) = cache.snapshot(&checks) {
            let (generator, update) = Generator::resume(root, options, read, snapshot, changed)?;
            return Ok(Start::Generated(Box::new(generator), update));
        }
    }
    let (generator, update) = Generator::open_for(root, options, read)?;
    Ok(Start::Generated(Box::new(generator), update))
}

/// `path` without `.`, `..` and, when its directory exists, symbolic links.
fn normalized(root: &Path, path: &Path) -> PathBuf {
    let path = root.join(path);
    if let (Some(parent), Some(name)) = (path.parent(), path.file_name())
        && let Ok(parent) = paths::canonical(parent)
    {
        return parent.join(name);
    }
    let path = paths::normal(path);
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// Whether a source is a Dart library, and not a global style sheet.
fn is_dart(source: &Path) -> bool {
    source.extension().is_some_and(|e| e == "dart")
}

/// The `.ngx.dart` file of a library, or the CSS file of a global style sheet.
fn main_path(source: &Path) -> PathBuf {
    if is_dart(source) {
        source.with_extension("ngx.dart")
    } else {
        global_styles::css_path(source)
    }
}

/// The `.template.dart` file of a library, or the map of the CSS file of a
/// global style sheet.
fn companion_path(source: &Path) -> PathBuf {
    if is_dart(source) {
        source.with_extension("template.dart")
    } else {
        global_styles::map_path(&global_styles::css_path(source))
    }
}

fn is_css(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "css")
}

fn is_css_map(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "map")
        && path
            .file_stem()
            .is_some_and(|s| Path::new(s).extension().is_some_and(|e| e == "css"))
}

/// Whether the generated file at `path`, whose content is `old`, may be deleted.
fn is_deletable(path: &Path, old: &[u8]) -> bool {
    if is_css_map(path) {
        global_styles::is_generated(path)
    } else if is_css(path) {
        old.starts_with(global_styles::GENERATED_CSS_MARKER.as_bytes())
    } else {
        old.starts_with(HEADER.as_bytes())
    }
}

/// The browsers of the package at `root`. What is odd in their configuration is
/// said on stderr, also when nothing changed.
/// The options of `ngx.json` and the browsers of a package.
pub(crate) struct ProjectRead {
    project: serde_json::Map<String, serde_json::Value>,
    targets: Targets,
    application: bool,
}

/// The options and the browsers of the package at `root`. What is odd in the
/// configuration of the browsers is said on stderr, also when nothing changed:
/// they may depend on the date and on the environment, so the cache does not have
/// them.
fn project_of(root: &Path, options: &Options) -> Result<ProjectRead, ProgramError> {
    let (configurations, application) =
        crate::application::configurations(root, &options.configurations, options.codegen_only)
            .map_err(ProgramError)?;
    let project = project::options(root, &configurations).map_err(ProgramError)?;
    let browsers = browserslist::load(root, &project).map_err(ProgramError)?;
    for warning in &browsers.warnings {
        eprintln!("warning: {warning}");
    }
    Ok(ProjectRead {
        project,
        targets: browsers.targets,
        application,
    })
}

fn open_compiler(
    root: &Path,
    options: &Options,
    read: ProjectRead,
) -> Result<Compiler, ProgramError> {
    let mut compiler = Compiler::open_for(root, &read.project, read.targets)?;
    if read.application {
        compiler.set_application(&read.project)?;
    }
    if options.allow_sass {
        compiler.allow_sass();
    }
    Ok(compiler)
}

impl Generator {
    /// Opens the package at `root` and generates all of it. Every output is a
    /// change, and so is every generated file on disk whose source has no output
    /// any more.
    ///
    /// # Errors
    ///
    /// Returns an error when the package configuration, `ngx.json` or the
    /// browserslist configuration is not valid, or when the sources cannot be
    /// listed.
    pub fn open(root: &Path, options: Options) -> Result<(Self, Update), ProgramError> {
        let root =
            paths::canonical(root).map_err(|e| ProgramError(format!("{}: {e}", root.display())))?;
        let read = project_of(&root, &options)?;
        Self::open_for(&root, &options, read)
    }

    fn open_for(
        root: &Path,
        options: &Options,
        read: ProjectRead,
    ) -> Result<(Self, Update), ProgramError> {
        let mut generator = Self::empty(root, options, read)?;
        let sources = generator.discover()?;
        let mut update = generator.compile(sources);
        update.changes.extend(generator.stale_files());
        update.changes.sort_by(|a, b| a.path.cmp(&b.path));
        Ok((generator, update))
    }

    fn empty(root: &Path, options: &Options, read: ProjectRead) -> Result<Self, ProgramError> {
        Ok(Generator {
            root: root.to_path_buf(),
            options: options.clone(),
            compiler: open_compiler(root, options, read)?,
            outputs: BTreeMap::new(),
            directories: Vec::new(),
            written: FxHashMap::default(),
            copies: None,
            owed: FxHashSet::default(),
            stale: Vec::new(),
        })
    }

    /// Starts from the state of another process and generates what the changes
    /// since then affect.
    fn resume(
        root: &Path,
        options: &Options,
        read: ProjectRead,
        snapshot: Snapshot,
        changed: Changed,
    ) -> Result<(Self, Update), ProgramError> {
        let mut g = Self::empty(root, options, read)?;
        g.compiler
            .program
            .resume(snapshot.libraries.into_iter().collect());
        let directories = snapshot.directories.into_iter();
        g.directories = directories.map(|(p, s)| (PathBuf::from(p), s)).collect();
        g.owed = changed.generated.into_iter().collect();
        for saved in snapshot.outputs {
            let source = PathBuf::from(saved.source);
            let files = saved.files.map(|file| {
                let file = file?;
                if let Some(state) = file.disk {
                    g.written.insert(PathBuf::from(file.path), state);
                }
                Some(Text {
                    digest: file.digest,
                    text: None,
                })
            });
            let [main, companion, map] = files;
            // A generated file may have come where there should be none.
            let is_stale = |text: &Option<Text>, path: fn(&Path) -> PathBuf| {
                text.is_none() && is_generated(&path(&source))
            };
            if changed.directories
                && !saved.is_refused
                && (is_stale(&main, main_path) || is_stale(&companion, companion_path))
            {
                g.owed.insert(source.clone());
            }
            let read: Vec<_> = saved
                .resources
                .into_iter()
                .map(|r| (r.path, PathBuf::from(r.normal), r.state))
                .collect();
            let output = Output {
                uri: saved.uri,
                files: (!saved.is_refused).then_some(Files {
                    main,
                    companion,
                    map,
                }),
                problems: saved.problems,
                resources: read.iter().map(|(_, normal, _)| normal.clone()).collect(),
                read,
                media: saved.media,
            };
            g.outputs.insert(source, output);
        }
        let sources = if changed.directories {
            Some(g.discover()?)
        } else {
            None
        };
        let invalidation = g.compiler.program.invalidate_libraries(changed.libraries);
        let with_resources: FxHashSet<PathBuf> = changed.sources.into_iter().collect();
        let affected = g.affected(sources.as_deref(), &invalidation, |source, _| {
            with_resources.contains(source)
        });
        let update = g.update_sources(sources, affected);
        Ok((g, update))
    }

    /// The sources that have to be compiled after a change. `uses_changed` tells
    /// whether a source used a changed template or style sheet. `None` stands for
    /// the sources of the last generation.
    fn affected(
        &self,
        sources: Option<&[PathBuf]>,
        invalidation: &Invalidation,
        uses_changed: impl Fn(&PathBuf, &Output) -> bool,
    ) -> Vec<PathBuf> {
        let is_affected = |s: &PathBuf, o: &Output| {
            invalidation.recompile.contains(&o.uri)
                // The problems have positions, which move in any change.
                || (!o.problems.is_empty() && invalidation.stale.contains(&o.uri))
                || uses_changed(s, o)
        };
        let Some(sources) = sources else {
            let affected = self.outputs.iter().filter(|(s, o)| is_affected(s, o));
            return affected.map(|(s, _)| s.clone()).collect();
        };
        let is_affected = |s: &&PathBuf| self.outputs.get(*s).is_none_or(|o| is_affected(s, o));
        sources.iter().filter(is_affected).cloned().collect()
    }

    /// Compiles the sources whose generated files were lost, and adds them to
    /// `update`. To be called when the update will be written.
    pub(crate) fn restore(&mut self, update: &mut Update) {
        if self.owed.is_empty() {
            return;
        }
        let owed = std::mem::take(&mut self.owed);
        let mut sources: Vec<PathBuf> = owed.iter().cloned().collect();
        sources.sort_unstable();
        self.owed = owed;
        let restored = self.compile(sources);
        update.changes.extend(restored.changes);
        update.changes.sort_by(|a, b| a.path.cmp(&b.path));
        update.compiled.extend(restored.compiled);
        update.compiled.sort_unstable();
        (update.refused, update.warnings) = (restored.refused, restored.warnings);
        update.media = restored.media;
    }

    /// The number of generated files.
    pub(crate) fn count(&self) -> usize {
        let files = self.outputs.values().filter_map(|o| o.files.as_ref());
        files
            .map(|f| usize::from(f.main.is_some()) + usize::from(f.companion.is_some()))
            .sum()
    }

    /// Leaves the state for the next process.
    pub(crate) fn save(&mut self, store: &Store) {
        if let Some(snapshot) = self.snapshot() {
            store.save(&snapshot, &self.compiler.targets);
        }
    }

    /// `None` when a path has no text.
    fn snapshot(&mut self) -> Option<Snapshot> {
        let directories = self.directories.iter();
        let directories: Option<Vec<_>> = directories
            .map(|(path, state)| Some((path_text(path)?, *state)))
            .collect();
        let roots = self.outputs.values().map(|o| o.uri.clone());
        let libraries = self.compiler.program.records(roots);
        let saved = |path: PathBuf, text: &Option<Text>| {
            let digest = text.as_ref()?.digest;
            let disk = self.written.get(&path).copied();
            Some(SavedFile {
                path: path_text(&path)?,
                digest,
                disk: disk.filter(|d| d.hash == digest.hash),
            })
        };
        let outputs = self.outputs.iter().map(|(source, o)| {
            let files = o.files.as_ref();
            let main = files.and_then(|f| saved(main_path(source), &f.main));
            let companion = files.and_then(|f| saved(companion_path(source), &f.companion));
            let map_path = template_maps::map_path(&self.root, &main_path(source));
            let map = files
                .zip(map_path)
                .and_then(|(f, path)| saved(path, &f.map));
            let resources = o.read.iter().map(|(path, normal, state)| {
                Some(SavedResource {
                    path: path.clone(),
                    normal: path_text(normal)?,
                    state: *state,
                })
            });
            Some(SavedOutput {
                source: path_text(source)?,
                uri: o.uri.clone(),
                is_refused: files.is_none(),
                files: [main, companion, map],
                problems: o.problems.clone(),
                resources: resources.collect::<Option<_>>()?,
                media: o.media.clone(),
            })
        });
        let copies = match (&self.copies, self.compiler.resources.web()) {
            (Some(copies), Some(_)) => {
                let copies = copies.iter();
                copies
                    .map(|(path, state)| Some((path_text(path)?, *state)))
                    .collect::<Option<Vec<_>>>()
                    .map(Some)?
            }
            (None, Some(_)) => None,
            (_, None) => Some(Vec::new()),
        };
        Some(Snapshot {
            directories: directories?,
            libraries,
            outputs: outputs.collect::<Option<_>>()?,
            copies,
        })
    }

    /// Generates the package again from nothing and returns the differences.
    ///
    /// # Errors
    ///
    /// As [`Generator::open`]. The state stays as it was.
    pub fn rebuild(&mut self) -> Result<Update, ProgramError> {
        let read = project_of(&self.root, &self.options)?;
        let compiler = open_compiler(&self.root, &self.options, read)?;
        let sources = self.discover()?;
        self.compiler = compiler;
        Ok(self.update_sources(Some(sources.clone()), sources))
    }

    /// Generates what the changes affect and returns the outputs that are
    /// different now.
    ///
    /// `changed` has the files that were created, edited or deleted since the
    /// last call: Dart sources (also of other packages), templates and style
    /// sheets. A relative path starts at the root of the package. A directory
    /// stands for the sources in it; its other files must be named. Files
    /// that nothing depends on are ignored. Changes of `ngx.json`,
    /// `package_config.json`, a `pubspec.yaml`, a `package.json` or a
    /// browserslist configuration generate everything again.
    ///
    /// # Errors
    ///
    /// As [`Generator::open`]. The state stays as it was, so the same changes
    /// must be passed again.
    pub fn update(&mut self, changed: &[PathBuf]) -> Result<Update, ProgramError> {
        let changed: FxHashSet<PathBuf> =
            changed.iter().map(|p| normalized(&self.root, p)).collect();
        let configures = |p: &PathBuf| {
            const NAMES: [&str; 4] = [
                "pubspec.yaml",
                "package.json",
                "browserslist",
                ".browserslistrc",
            ];
            p.file_name()
                .is_some_and(|n| NAMES.iter().any(|name| n == *name))
                || *p == self.root.join("ngx.json")
                || *p == self.root.join(".dart_tool/package_config.json")
        };
        if changed.iter().any(configures) || self.compiler.resources.is_stale() {
            return self.rebuild();
        }
        let mut dart: FxHashSet<PathBuf> = changed
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "dart"))
            .cloned()
            .collect();
        // The directory is only listed when its set of sources may be another.
        let is_new = |p: &PathBuf| p.is_dir() || !p.exists() || !self.outputs.contains_key(p);
        let mut sources = None;
        if changed.iter().any(is_new) {
            let found = self.discover()?;
            dart.extend(
                found
                    .iter()
                    .filter(|p| !self.outputs.contains_key(*p))
                    .cloned(),
            );
            let known: FxHashSet<&PathBuf> = found.iter().collect();
            dart.extend(self.outputs.keys().filter(|p| !known.contains(p)).cloned());
            for directory in changed.iter().filter(|p| p.is_dir()) {
                dart.extend(found.iter().filter(|p| p.starts_with(directory)).cloned());
            }
            sources = Some(found);
        }
        let invalidation = self.compiler.invalidate(dart.iter().map(PathBuf::as_path));
        self.compiler.forget_files(&changed);
        let affected = self.affected(sources.as_deref(), &invalidation, |_, o| {
            changed.iter().any(|c| o.resources.contains(c))
        });
        Ok(self.update_sources(sources, affected))
    }

    /// Every generated file and its content, by the path of its source. A file that
    /// another process generated is not there: it is only on disk.
    pub fn outputs(&self) -> impl Iterator<Item = (PathBuf, &[u8])> {
        self.outputs.iter().flat_map(|(source, o)| {
            let files = o.files.as_ref();
            let main = files.and_then(|f| f.main.as_ref()?.text.as_deref());
            let companion = files.and_then(|f| f.companion.as_ref()?.text.as_deref());
            let map = files.and_then(|f| f.map.as_ref()?.text.as_deref());
            let map_path = template_maps::map_path(&self.root, &main_path(source));
            [
                main.map(|t| (main_path(source), t)),
                companion.map(|t| (companion_path(source), t)),
                map.zip(map_path).map(|(t, p)| (p, t)),
            ]
            .into_iter()
            .flatten()
        })
    }

    /// The root of the package, without symbolic links.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn discover(&mut self) -> Result<Vec<PathBuf>, ProgramError> {
        let error = |e: io::Error| ProgramError(format!("{}: {e}", self.root.display()));
        let found = discover(&self.root).map_err(error)?;
        self.directories = found.directories;
        let mut sources = found.sources;
        if self.options.global_styles {
            let listing = global_styles::list(&self.root).map_err(error)?;
            self.directories.extend(listing.directories);
            sources.extend(listing.sources);
            self.stale = listing.stale;
        }
        Ok(sources)
    }

    /// Drops the sources that are not in `sources`, if they may be others, and
    /// compiles `affected`.
    fn update_sources(&mut self, sources: Option<Vec<PathBuf>>, affected: Vec<PathBuf>) -> Update {
        let Some(sources) = sources else {
            return self.compile(affected);
        };
        let sources: FxHashSet<PathBuf> = sources.into_iter().collect();
        let mut removed = Vec::new();
        self.outputs.retain(|source, o| {
            let keep = sources.contains(source);
            if !keep {
                changes(
                    &self.root,
                    source,
                    o.files.as_ref(),
                    Some(&Files::default()),
                    &mut removed,
                );
            }
            keep
        });
        self.owed.retain(|source| sources.contains(source));
        let mut update = self.compile(affected);
        update.changes.extend(removed);
        update.changes.extend(self.stale_files());
        update.changes.sort_by(|a, b| a.path.cmp(&b.path));
        update.changes.dedup_by(|a, b| a.path == b.path);
        update
    }

    /// The deletions of the files of the last listing that no global style sheet
    /// writes now. Those of a refused one are its own.
    fn stale_files(&self) -> Vec<Change> {
        if self.stale.is_empty() {
            return Vec::new();
        }
        let mut kept: FxHashSet<PathBuf> = FxHashSet::default();
        for (source, o) in &self.outputs {
            if is_dart(source) {
                continue;
            }
            kept.insert(main_path(source));
            if o.files.as_ref().is_none_or(|f| f.companion.is_some()) {
                kept.insert(companion_path(source));
            }
        }
        let stale = self.stale.iter().filter(|p| !kept.contains(*p));
        stale
            .map(|path| Change {
                path: path.clone(),
                text: None,
            })
            .collect()
    }

    fn compile(&mut self, sources: Vec<PathBuf>) -> Update {
        let compiler = &self.compiler;
        let root = &self.root;
        let results: Mutex<Vec<(usize, Output)>> = Mutex::new(Vec::new());
        let next = AtomicUsize::new(0);
        let work = || {
            loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(source) = sources.get(index) else {
                    break;
                };
                let uri = compiler.program.uri_of(source);
                let (outcome, resources) = with_resources(|| {
                    if !is_dart(source) {
                        return global_styles::compile(compiler, source);
                    }
                    compiler
                        .program
                        .load(&uri)
                        .map_or(Outcome::Nothing(Vec::new()), |lib| compiler.compile(&lib))
                });
                let (files, problems, media) = match outcome {
                    Outcome::Nothing(warnings) => (Some(Files::default()), warnings, Vec::new()),
                    Outcome::Generated {
                        text,
                        companion,
                        warnings,
                        media,
                        template_map,
                    } => (
                        Some(Files {
                            main: Some(text.into()),
                            companion: companion.map(Text::from),
                            map: (!template_map.is_empty()).then(|| template_map.into()),
                        }),
                        warnings,
                        media,
                    ),
                    Outcome::Refused(problems) => (None, problems, Vec::new()),
                };
                let read = with_normal_paths(root, resources);
                let output = Output {
                    uri,
                    files,
                    problems,
                    resources: read.iter().map(|(_, normal, _)| normal.clone()).collect(),
                    read,
                    media,
                };
                results
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push((index, output));
            }
        };
        // Another thread has to be created and woken: an edit in a resident process
        // is compiled before that.
        let threads = self.options.threads.min(sources.len() / PER_THREAD);
        std::thread::scope(|s| {
            for _ in 1..threads {
                // Without this thread, the others do its part.
                let _ = std::thread::Builder::new()
                    .stack_size(crate::stack::STACK)
                    .spawn_scoped(s, work);
            }
            work();
        });
        let mut update = Update::default();
        for (index, output) in results.into_inner().unwrap_or_else(PoisonError::into_inner) {
            let source = &sources[index];
            let old = self.outputs.get(source).and_then(|o| o.files.as_ref());
            // What is on disk is not what was generated.
            let old = old.filter(|_| !self.owed.remove(source));
            changes(
                root,
                source,
                old,
                output.files.as_ref(),
                &mut update.changes,
            );
            self.outputs.insert(source.clone(), output);
        }
        update.changes.sort_by(|a, b| a.path.cmp(&b.path));
        update.compiled = sources;
        update.compiled.sort_unstable();
        update.refused = self
            .outputs
            .iter()
            .filter(|(_, o)| o.files.is_none())
            .map(|(source, o)| Refusal {
                source: source.clone(),
                problems: o.problems.clone(),
            })
            .collect();
        update.warnings = self
            .outputs
            .iter()
            .filter(|(_, o)| o.files.is_some() && !o.problems.is_empty())
            .map(|(source, o)| Warnings {
                source: source.clone(),
                problems: o.problems.clone(),
            })
            .collect();
        update.media = self.compiler.resources.web().map(|_| {
            let media = self.outputs.values().flat_map(|o| &o.media);
            MediaFiles::new(&self.root, media, !update.refused.is_empty())
        });
        update
    }
}

/// The path of each file as it was read, its normal path and its state.
fn with_normal_paths(root: &Path, resources: Resources) -> Vec<(String, PathBuf, FileState)> {
    let mut read: Vec<_> = resources
        .into_iter()
        .map(|(path, state)| {
            let normal = normalized(root, Path::new(&path));
            (path, normal, state)
        })
        .collect();
    read.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    read
}

/// Whether `path` is a file with the header of generated code, or a CSS file
/// that ngx generated, or its map.
fn is_generated(path: &Path) -> bool {
    if template_maps::is_map_path(path) {
        return path.is_file();
    }
    if !path.extension().is_some_and(|e| e == "dart") {
        return global_styles::is_generated(path);
    }
    let mut start = Vec::new();
    File::open(path)
        .and_then(|f| f.take(HEADER.len() as u64).read_to_end(&mut start))
        .is_ok_and(|_| start == HEADER.as_bytes())
}

/// Adds the differences between two states of the files of a source. Without
/// an old state, every file is a change, and so is a generated file on disk that
/// should not exist; without a new state, nothing is.
fn changes(
    root: &Path,
    source: &Path,
    old: Option<&Files>,
    new: Option<&Files>,
    out: &mut Vec<Change>,
) {
    let Some(new) = new else { return };
    let map = template_maps::map_path(root, &main_path(source)).filter(|_| is_dart(source));
    let files = [
        (
            Some(main_path(source)),
            (|f| &f.main) as fn(&Files) -> &Option<Text>,
        ),
        (Some(companion_path(source)), |f| &f.companion),
        (map, |f| &f.map),
    ];
    for (path, get) in files {
        let Some(path) = path else { continue };
        let text = get(new);
        let differs = match old {
            Some(old) => get(old) != text,
            None => text.is_some() || is_generated(&path),
        };
        if differs {
            out.push(Change {
                path,
                text: text.as_ref().and_then(|t| t.text.clone()),
            });
        }
    }
}
