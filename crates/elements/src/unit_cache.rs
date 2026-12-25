//! Cache of already analyzed units, for a resident session
//! (`dartforge dev`).
//!
//! Between two compilations most files did not change: in `new_sali/core`
//! there are 2,423 units (SDK included) and one edit touches one. By keeping
//! `(source, AST, CompilationUnit)` per path, the next compilation reanalyzes
//! only what was invalidated.
//!
//! **The caller decides what changed**, not the loader: asking the file
//! system for every unit cost one `stat` per file inside the load (2,423 in
//! `new_sali`, 7–20 s of wall clock on Windows with an antivirus). The
//! session calls [`AnalyzedUnitCache::changed`] — which does the scan **in
//! parallel** — or [`AnalyzedUnitCache::invalidate`] when it already knows the
//! file.
//!
//! Condition of use: the same [`dartforge_intern::Interner`] as the previous
//! analyses, because the nodes keep `SymbolId`s from that arena.
use crate::file_mark::{Check, FileMark};
use crate::model::{Program, Unit, UnitRole};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

/// Cheap identity of a file: what the `mtime` and the size say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileStamp {
    /// Modification time in nanoseconds since the epoch (0 when unavailable).
    pub mtime_ns: u128,
    pub size: u64,
}

impl FileStamp {
    /// Reads the stamp of a path; `None` if the file does not exist.
    pub fn read(path: &Path) -> Option<FileStamp> {
        crate::fs_cache::stamp(path)
    }

    /// The stamp of a file's metadata.
    pub fn of(md: &std::fs::Metadata) -> FileStamp {
        let mtime_ns = md
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        FileStamp {
            mtime_ns,
            size: md.len(),
        }
    }
}

/// Units kept between compilations, by path.
pub struct AnalyzedUnitCache {
    units: HashMap<PathBuf, Unit>,
    /// The file's mark when the unit was analyzed, also of a file the load
    /// asked for and could not read (its creation is a change too). A scan
    /// settles the marks it finds unchanged.
    marks: Mutex<HashMap<PathBuf, FileMark>>,
    /// The current load started here: the files it reads are read after this.
    since: SystemTime,
    /// Units reused in the current load.
    pub reused: usize,
    /// The paths of the units of each reclaimed `dart:` library, in order, by
    /// library name: a load serves the whole library from the kept units
    /// ([`AnalyzedUnitCache::take_sdk_library`]) instead of decoding it from
    /// the SDK cache again.
    sdk_libraries: HashMap<String, Vec<PathBuf>>,
}

impl Default for AnalyzedUnitCache {
    fn default() -> Self {
        Self {
            units: HashMap::new(),
            marks: Mutex::default(),
            since: SystemTime::UNIX_EPOCH,
            reused: 0,
            sdk_libraries: HashMap::new(),
        }
    }
}

impl AnalyzedUnitCache {
    pub fn new() -> Self {
        Self::default()
    }

    fn marks(&self) -> MutexGuard<'_, HashMap<PathBuf, FileMark>> {
        self.marks.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn len(&self) -> usize {
        self.units.len()
    }

    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }

    /// Forgets a unit (edited or deleted file).
    pub fn invalidate(&mut self, path: &Path) {
        self.units.remove(path);
        self.marks().remove(path);
    }

    /// Drops the kept unit of `path` but goes on watching the file: the next
    /// load reads it again even if it did not change. A unit with errors must
    /// not be served from the cache, which has no diagnostics to repeat.
    ///
    /// ```
    /// use dartforge_elements::AnalyzedUnitCache;
    /// let mut cache = AnalyzedUnitCache::new();
    /// cache.discard(std::path::Path::new("a.dart"));
    /// assert!(cache.is_empty());
    /// ```
    pub fn discard(&mut self, path: &Path) {
        self.units.remove(path);
    }

    /// Watches the file of `path` from its present state on, with no unit kept for
    /// it: the caller has the unit in a program in use and is about to read the
    /// file again. Called before the read, so that a write after it counts as a
    /// change.
    pub fn watch(&mut self, path: &Path) {
        self.annotate_marker(path, None);
    }

    pub fn clear(&mut self) {
        self.units.clear();
        self.marks().clear();
        self.sdk_libraries.clear();
    }

    /// Gives back the room of the cache's maps beyond what they hold: a load
    /// over a cut puts the units after it back in the cache and takes them out
    /// again, and the maps keep the capacity of the largest such moment.
    pub fn shrink(&mut self) {
        self.units.shrink_to_fit();
        self.marks().shrink_to_fit();
        self.sdk_libraries.shrink_to_fit();
    }

    /// Takes every kept unit out of the cache, which ends up empty (the
    /// resident's memory measure drops them group by group).
    pub fn take_all(&mut self) -> Vec<Unit> {
        self.marks().clear();
        self.sdk_libraries.clear();
        self.units.drain().map(|(_, u)| u).collect()
    }

    /// Source bytes retained — the share that grows with the project, not with
    /// the number of edits (the `measure` example watches this).
    pub fn source_bytes(&self) -> usize {
        self.units.values().map(|u| u.source.len()).sum()
    }

    /// Resets the load counters (the loader calls this when starting).
    pub fn start_load(&mut self) {
        self.reused = 0;
        self.since = SystemTime::now();
    }

    /// Kept paths whose file changed (or disappeared) since the analysis.
    ///
    /// It is the `dartforge dev` watcher's scan: one `stat` per unit, **in
    /// parallel** (on Windows each `stat` goes through the antivirus and in
    /// series would cost seconds), without reading content.
    pub fn changed(&self) -> Vec<PathBuf> {
        let mut marks = self.marks();
        let paths: Vec<(&PathBuf, FileMark)> = marks.iter().map(|(p, m)| (p, *m)).collect();
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .min(8);
        let different = |(p, mark): &(&PathBuf, FileMark)| match mark.check(p) {
            Check::Same => None,
            found => Some((p.to_path_buf(), found)),
        };
        let found: Vec<(PathBuf, Check)> = if paths.len() < 32 || threads < 2 {
            paths.iter().filter_map(different).collect()
        } else {
            let next_index = std::sync::atomic::AtomicUsize::new(0);
            std::thread::scope(|s| {
                let handles: Vec<_> = (0..threads)
                    .map(|_| {
                        s.spawn(|| {
                            let mut mine = Vec::new();
                            loop {
                                let i =
                                    next_index.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                let Some(x) = paths.get(i) else { break };
                                mine.extend(different(x));
                            }
                            mine
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .flat_map(|h| h.join().unwrap_or_default())
                    .collect()
            })
        };
        let mut changed = Vec::new();
        for (path, check) in found {
            match check {
                Check::Settled(mark) => {
                    marks.insert(path, mark);
                }
                _ => changed.push(path),
            }
        }
        changed
    }

    /// Kept paths (what the session watches).
    pub fn paths(&self) -> Vec<PathBuf> {
        self.units.keys().cloned().collect()
    }

    /// Whether there is a kept unit for `path` (without touching the disk).
    pub fn contains(&self, path: &Path) -> bool {
        self.units.contains_key(path)
    }

    /// Takes out the unit of `path`, if any. Does not check the disk: what was
    /// invalidated has already left.
    pub(crate) fn take(&mut self, path: &Path) -> Option<Unit> {
        let u = self.units.remove(path);
        if u.is_some() {
            self.reused += 1;
        }
        u
    }

    /// The library `dart:<name>` has all its units kept.
    pub(crate) fn has_sdk_library(&self, name: &str) -> bool {
        self.sdk_libraries
            .get(name)
            .is_some_and(|paths| paths.iter().all(|p| self.units.contains_key(p)))
    }

    /// Takes out the units of `dart:<name>`, in order, when all of them are
    /// kept (the SDK does not change during a session).
    pub(crate) fn take_sdk_library(&mut self, name: &str) -> Option<Vec<Unit>> {
        if !self.has_sdk_library(name) {
            return None;
        }
        let paths = self.sdk_libraries.get(name)?.clone();
        let units: Vec<Unit> = paths.iter().filter_map(|p| self.units.remove(p)).collect();
        self.reused += units.len();
        Some(units)
    }

    /// Records the mark of a file the current load read as `text`, or (`None`)
    /// of what is there now: it could not be read, is about to be, or the load
    /// has its text from elsewhere (an open document). One `stat`: the only disk
    /// query the load makes per new file, but for the ones written in the last
    /// two seconds ([`crate::file_mark`]).
    pub(crate) fn annotate_marker(&mut self, path: &Path, text: Option<&str>) {
        let mark = match text {
            Some(text) => FileMark::of_text(path, text, self.since),
            None => FileMark::read(path),
        };
        self.marks().insert(path.to_path_buf(), mark);
    }

    /// Collects units taken out of a program that stays in use (those after its
    /// frozen prefix, before a load over the prefix).
    pub fn reclaim_units(&mut self, units: Vec<crate::model::Unit>) {
        for u in units {
            let Some(path) = u.path.clone() else { continue };
            self.units.insert(path, u);
        }
    }

    /// Collects the units of a [`Program`] that is no longer used — including
    /// those of the SDK, which do not change between edits either.
    pub fn reclaim(&mut self, program: Program) {
        let Program {
            units, libraries, ..
        } = program;
        for l in &libraries {
            if let Some(name) = l.uri.strip_prefix("dart:") {
                let paths: Option<Vec<PathBuf>> = l
                    .units
                    .iter()
                    .map(|u| units.get(u.0 as usize).and_then(|u| u.path.clone()))
                    .collect();
                if let Some(paths) = paths {
                    self.sdk_libraries.insert(name.to_string(), paths);
                }
            }
        }
        for u in units {
            let Some(path) = u.path.clone() else { continue };
            self.units.insert(path, u);
        }
    }
}

/// Role and URI expected of a reused unit, checked by the loader before
/// accepting it (the same file may come in as a part of another library
/// after a directive edit).
pub(crate) fn serve(u: &Unit, uri: &str, role: UnitRole) -> bool {
    u.uri == uri && u.role == role
}
