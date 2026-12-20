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
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use rustc_hash::FxHashSet;

use crate::codegen::with_resources;
use crate::diagnostics::Problem;
use crate::emit::{Compiler, Outcome};
use crate::paths;
use crate::program::{ProgramError, discover_sources};

/// The first line of every generated file.
const HEADER: &str = "// GENERATED CODE - DO NOT MODIFY BY HAND.";

/// How a [`Generator`] works.
#[derive(Clone, Debug)]
pub struct Options {
    /// The number of threads that compile. At least one is used.
    pub threads: usize,
    /// See [`Compiler::allow_sass`].
    pub allow_sass: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            threads: std::thread::available_parallelism().map_or(1, usize::from),
            allow_sass: false,
        }
    }
}

/// A generated file that is different now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    /// The new content, or `None` when the file must not exist any more.
    pub text: Option<Arc<str>>,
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
}

/// What [`Update::write`] did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub written: Vec<PathBuf>,
    /// Files that already had the new content. They were not touched.
    pub unchanged: Vec<PathBuf>,
    pub deleted: Vec<PathBuf>,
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
        let mut done = Written::default();
        for change in &self.changes {
            let current = match std::fs::read(&change.path) {
                Ok(bytes) => Some(bytes),
                Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                Err(e) => return Err(e),
            };
            match (&change.text, current) {
                (Some(text), Some(old)) if *old == *text.as_bytes() => {
                    done.unchanged.push(change.path.clone());
                }
                (Some(text), _) => {
                    std::fs::write(&change.path, text.as_bytes())?;
                    done.written.push(change.path.clone());
                }
                (None, Some(old)) if old.starts_with(HEADER.as_bytes()) => {
                    std::fs::remove_file(&change.path)?;
                    done.deleted.push(change.path.clone());
                }
                (None, _) => {}
            }
        }
        Ok(done)
    }
}

/// The generated files of one source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Files {
    main: Option<Arc<str>>,
    companion: Option<Arc<str>>,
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
}

/// Generates a package and keeps its state for the next change.
pub struct Generator {
    root: PathBuf,
    options: Options,
    compiler: Compiler,
    outputs: BTreeMap<PathBuf, Output>,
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

fn main_path(source: &Path) -> PathBuf {
    source.with_extension("ngx.dart")
}

fn companion_path(source: &Path) -> PathBuf {
    source.with_extension("template.dart")
}

fn open_compiler(root: &Path, options: &Options) -> Result<Compiler, ProgramError> {
    let mut compiler = Compiler::open(root)?;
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
    /// Returns an error when the package configuration or `ngx.json` is not
    /// valid, or when the sources cannot be listed.
    pub fn open(root: &Path, options: Options) -> Result<(Self, Update), ProgramError> {
        let root =
            paths::canonical(root).map_err(|e| ProgramError(format!("{}: {e}", root.display())))?;
        let compiler = open_compiler(&root, &options)?;
        let mut generator = Generator {
            root,
            options,
            compiler,
            outputs: BTreeMap::new(),
        };
        let sources = generator.discover()?;
        let update = generator.compile(sources);
        Ok((generator, update))
    }

    /// Generates the package again from nothing and returns the differences.
    ///
    /// # Errors
    ///
    /// As [`Generator::open`]. The state stays as it was.
    pub fn rebuild(&mut self) -> Result<Update, ProgramError> {
        let compiler = open_compiler(&self.root, &self.options)?;
        let sources = self.discover()?;
        self.compiler = compiler;
        Ok(self.update_sources(sources.clone(), sources))
    }

    /// Generates what the changes affect and returns the outputs that are
    /// different now.
    ///
    /// `changed` has the files that were created, edited or deleted since the
    /// last call: Dart sources (also of other packages), templates and style
    /// sheets. A relative path starts at the root of the package. A directory
    /// stands for the sources in it; its other files must be named. Files
    /// that nothing depends on are ignored. Changes of `ngx.json`,
    /// `package_config.json` or a `pubspec.yaml` generate everything again.
    ///
    /// # Errors
    ///
    /// As [`Generator::open`]. The state stays as it was, so the same changes
    /// must be passed again.
    pub fn update(&mut self, changed: &[PathBuf]) -> Result<Update, ProgramError> {
        let changed: FxHashSet<PathBuf> =
            changed.iter().map(|p| normalized(&self.root, p)).collect();
        let configures = |p: &PathBuf| {
            p.file_name().is_some_and(|n| n == "pubspec.yaml")
                || *p == self.root.join("ngx.json")
                || *p == self.root.join(".dart_tool/package_config.json")
        };
        if changed.iter().any(configures) {
            return self.rebuild();
        }
        let mut dart: FxHashSet<PathBuf> = changed
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "dart"))
            .cloned()
            .collect();
        // The directory is only listed when its set of sources may be another.
        let is_new = |p: &PathBuf| p.is_dir() || !p.exists() || !self.outputs.contains_key(p);
        let mut sources: Vec<PathBuf> = self.outputs.keys().cloned().collect();
        if changed.iter().any(is_new) {
            let found = self.discover()?;
            dart.extend(
                found
                    .iter()
                    .filter(|p| !self.outputs.contains_key(*p))
                    .cloned(),
            );
            let known: FxHashSet<&PathBuf> = found.iter().collect();
            dart.extend(sources.iter().filter(|p| !known.contains(p)).cloned());
            for directory in changed.iter().filter(|p| p.is_dir()) {
                dart.extend(found.iter().filter(|p| p.starts_with(directory)).cloned());
            }
            sources = found;
        }
        let invalidation = self.compiler.invalidate(dart.iter().map(PathBuf::as_path));
        self.compiler.forget_templates(&changed);
        let affected = sources
            .iter()
            .filter(|s| {
                self.outputs.get(*s).is_none_or(|o| {
                    invalidation.recompile.contains(&o.uri)
                        // The problems have positions, which move in any change.
                        || (!o.problems.is_empty() && invalidation.stale.contains(&o.uri))
                        || o.resources.iter().any(|r| changed.contains(r))
                })
            })
            .cloned()
            .collect();
        Ok(self.update_sources(sources, affected))
    }

    /// Every generated file and its content, by the path of its source.
    pub fn outputs(&self) -> impl Iterator<Item = (PathBuf, &str)> {
        self.outputs.iter().flat_map(|(source, o)| {
            let files = o.files.as_ref();
            let main = files.and_then(|f| f.main.as_deref());
            let companion = files.and_then(|f| f.companion.as_deref());
            [
                main.map(|t| (main_path(source), t)),
                companion.map(|t| (companion_path(source), t)),
            ]
            .into_iter()
            .flatten()
        })
    }

    /// The root of the package, without symbolic links.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn discover(&self) -> Result<Vec<PathBuf>, ProgramError> {
        discover_sources(&self.root)
            .map_err(|e| ProgramError(format!("{}: {e}", self.root.display())))
    }

    /// Drops the sources that are not in `sources` and compiles `affected`.
    fn update_sources(&mut self, sources: Vec<PathBuf>, affected: Vec<PathBuf>) -> Update {
        let sources: FxHashSet<PathBuf> = sources.into_iter().collect();
        let mut removed = Vec::new();
        self.outputs.retain(|source, o| {
            let keep = sources.contains(source);
            if !keep {
                changes(
                    source,
                    o.files.as_ref(),
                    Some(&Files::default()),
                    &mut removed,
                );
            }
            keep
        });
        let mut update = self.compile(affected);
        update.changes.extend(removed);
        update.changes.sort_by(|a, b| a.path.cmp(&b.path));
        update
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
                    compiler
                        .program
                        .load(&uri)
                        .map_or(Outcome::Nothing(Vec::new()), |lib| compiler.compile(&lib))
                });
                let (files, problems) = match outcome {
                    Outcome::Nothing(warnings) => (Some(Files::default()), warnings),
                    Outcome::Generated {
                        text,
                        companion,
                        warnings,
                    } => (
                        Some(Files {
                            main: Some(text.into()),
                            companion: companion.map(Into::into),
                        }),
                        warnings,
                    ),
                    Outcome::Refused(problems) => (None, problems),
                };
                let output = Output {
                    uri,
                    files,
                    problems,
                    resources: resources
                        .iter()
                        .map(|r| normalized(root, Path::new(r)))
                        .collect(),
                };
                results
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push((index, output));
            }
        };
        let threads = self.options.threads.clamp(1, sources.len().max(1));
        if threads == 1 {
            work();
        } else {
            std::thread::scope(|s| {
                for _ in 0..threads {
                    s.spawn(work);
                }
            });
        }
        let mut update = Update::default();
        for (index, output) in results.into_inner().unwrap_or_else(PoisonError::into_inner) {
            let source = &sources[index];
            let old = self.outputs.get(source).and_then(|o| o.files.as_ref());
            changes(source, old, output.files.as_ref(), &mut update.changes);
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
        update
    }
}

/// Whether `path` is a file with the header of generated code.
fn is_generated(path: &Path) -> bool {
    let mut start = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(HEADER.len() as u64).read_to_end(&mut start))
        .is_ok_and(|_| start == HEADER.as_bytes())
}

/// Adds the differences between two states of the files of a source. Without
/// an old state, every file is a change, and so is a generated file on disk that
/// should not exist; without a new state, nothing is.
fn changes(source: &Path, old: Option<&Files>, new: Option<&Files>, out: &mut Vec<Change>) {
    let Some(new) = new else { return };
    for (path, get) in [
        (
            main_path(source),
            (|f| &f.main) as fn(&Files) -> &Option<Arc<str>>,
        ),
        (companion_path(source), |f| &f.companion),
    ] {
        let text = get(new);
        let differs = match old {
            Some(old) => get(old) != text,
            None => text.is_some() || is_generated(&path),
        };
        if differs {
            out.push(Change {
                path,
                text: text.clone(),
            });
        }
    }
}
