//! Resident session of `dartforge dev` (PLANO.md, "o compilador residente").
//!
//! The process does not exit on every edit: the `Interner`, the units already
//! analyzed and the per-library hashes stay alive across compilations. An
//! edit rereads the files' metadata (mtime and size), reanalyzes **only**
//! what changed and writes only the modules whose text changed.
//!
//! Memory discipline: what the session retains grows with the **project**,
//! not with the number of edits — the new unit replaces the old one in the
//! same cache slot (`crates/dev/tests/plateau.rs` watches it with
//! `live_bytes`).
pub mod generation;
pub mod hashes;
mod placements;

pub mod protocol;
pub mod server;
mod world;
pub mod ws;

use dartforge_elements::environment::{CompilationEnvironment, EnvironmentTarget};
use dartforge_elements::load::load_lenient_entries;
use dartforge_elements::model::{LibraryId, UnitId};
use dartforge_elements::sdk::{LanguageOptions, SdkLayout};
use dartforge_elements::{AnalyzedUnitCache, SdkCache};
use dartforge_emit_js::rejection::{self, CompileError};
use dartforge_intern::Interner;
use dartforge_types::BodyTypes;
use hashes::{LibraryHashes, library_hashes};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use world::{Numbering, World};

/// What a compilation did, in time and in work.
#[derive(Debug, Default, Clone)]
pub struct Report {
    pub load: Duration,
    pub outline: Duration,
    pub bodies: Duration,
    /// Looking for compile-time errors beyond inference.
    pub errors: Duration,
    pub emit: Duration,
    pub hashes: Duration,
    pub write: Duration,
    /// Units that came ready from the session cache.
    pub reused_units: usize,
    pub reanalyzed_units: usize,
    pub libraries: usize,
    /// Libraries whose content changed since the previous compilation.
    pub body_changed: Vec<String>,
    /// Libraries whose public API changed (their dependents recompile too).
    pub api_changed: Vec<String>,
    /// Dependents invalidated by an API change.
    pub invalidated_dependents: usize,
    /// Number of modules (the name is read by `crates/cli`).
    pub modules: usize,
    /// Modules whose text was actually generated in this compilation.
    pub reemitted_modules: usize,
    /// Reemitted libraries (`usize::MAX` = the whole program).
    pub reemitted_libraries: usize,
    /// Cost of building the emission context (hierarchy, groups, interop).
    pub emit_context: Duration,
    /// Modules written to disk (the name is read by `crates/cli`).
    pub written_modules: usize,
    /// The modules whose text changed (all of them in the first compilation),
    /// as paths relative to the output directory, sorted.
    pub changed_modules: Vec<String>,
    /// The modules of libraries that left the program, deleted from the output
    /// directory; sorted.
    pub removed_modules: Vec<String>,
    /// Of the libraries this revision compiled again, the ones it printed.
    pub type_warnings: usize,
    /// First compilation of the session (nothing reused).
    pub first: bool,
    /// Load sub-phases (read, parse, directives, outline).
    pub load_detail: dartforge_elements::model::LoadTimes,
    /// Code generation engine (`crates/build`): `None` when the project
    /// uses no builders — that is what the zero-cost gate checks.
    pub engine: Option<dartforge_build::EngineReport>,
    /// Warnings from the engine (possibly stale support, D-B5).
    pub engine_warnings: Vec<String>,
    /// Whole generation stages (engine + reload of the generated units that
    /// changed); it is included in `load`.
    pub stages: Duration,
    /// The reload caused by a new generation.
    pub generation_reload: Duration,
}

impl Report {
    pub fn total(&self) -> Duration {
        self.load + self.outline + self.bodies + self.errors + self.emit + self.hashes + self.write
    }

    /// One line per phase, in the same format as `compile-js --timings`.
    pub fn text(&self) -> String {
        let ms = |d: Duration| d.as_secs_f64() * 1000.0;
        let mut s = String::new();
        let c = &self.load_detail;
        for (n, d) in [
            ("load", self.load),
            ("  parallel read+lex", c.parallel_read_lex),
            ("  serial read+lex", c.read),
            ("  parse", c.parse),
            ("  directives/URIs", c.directives),
            ("  outline: declarations", c.outline_declarations),
            ("  outline: reexports", c.outline_reexports),
            ("  outline: scopes", c.outline_scopes),
            ("  outline: supertypes", c.outline_supertypes),
            ("outline (types)", self.outline),
            ("body inference", self.bodies),
            ("compile-time errors", self.errors),
            ("  emission: context", self.emit_context),
            ("emission", self.emit),
            ("hashes", self.hashes),
            ("write", self.write),
        ] {
            s.push_str(&format!("{n:<24}{:>9.1} ms\n", ms(d)));
        }
        s.push_str(&format!("{:<24}{:>9.1} ms\n", "total", ms(self.total())));
        s.push_str(&format!(
            "units: {} reused + {} reanalyzed; {} libraries; body changed: {}; API changed: {} (+{} dependents); modules: {} ({} reemitted, {} written); warnings: {}\n",
            self.reused_units,
            self.reanalyzed_units,
            self.libraries,
            self.body_changed.len(),
            self.api_changed.len(),
            self.invalidated_dependents,
            self.modules,
            self.reemitted_modules,
            self.written_modules,
            self.type_warnings
        ));
        if let Some(m) = &self.engine {
            s.push_str(&m.text());
            s.push_str(&format!(
                "\ngeneration stages: {:.1} ms (reload of the generated units: {:.1} ms)\n",
                self.stages.as_secs_f64() * 1000.0,
                self.generation_reload.as_secs_f64() * 1000.0
            ));
        }
        for a in &self.engine_warnings {
            s.push_str(&format!("warning: {a}\n"));
        }
        s
    }
}

/// Why a revision was refused: everything wrong with it, not only the first
/// error. The output directory keeps the last revision that compiled, and so
/// does the session: the next compilation costs what the edits since then cost.
///
/// Its `Display` is the CFE's report, one [`CompileError`] after the other and a
/// count at the end.
#[derive(Debug, Clone)]
pub struct Failure {
    /// The errors, in the order of the program's files; never empty.
    pub errors: Vec<CompileError>,
}

impl Failure {
    fn new(errors: Vec<CompileError>) -> Failure {
        Failure { errors }
    }
}

impl From<String> for Failure {
    fn from(message: String) -> Failure {
        Failure::new(vec![CompileError::without_place(message)])
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for e in &self.errors {
            writeln!(f, "{e}")?;
        }
        write!(f, "{} compilation error(s)", self.errors.len())
    }
}

impl std::error::Error for Failure {}

/// What [`Session::compare_hashes`] found, kept only if the revision compiles.
struct Comparison {
    /// The new hashes of the libraries that were hashed.
    hashes: Vec<(LibraryId, LibraryHashes)>,
    /// The libraries to reemit; `None`, all of them.
    affected: Option<Vec<LibraryId>>,
}

/// An edit that compiles more than one library in this many leaves memory worth
/// giving back ([`Session::settle`]).
const UNSETTLING: usize = 8;

/// Resident session: keeps alive across compilations what did not change.
pub struct Session {
    /// Text already emitted per class and per library, reused across
    /// compilations (see `emit_modules_with_facts`).
    fragments: std::cell::RefCell<dartforge_emit_js::module::FragmentCache>,
    input: PathBuf,
    sdk: SdkLayout,
    packages: Option<PathBuf>,
    output: PathBuf,
    dart_sdk_js: PathBuf,
    /// Name arena: the `SymbolId`s of the stored trees belong to it.
    interner: Interner,
    units: AnalyzedUnitCache,
    /// `library uri` → hashes of the last compilation that succeeded.
    hashes: HashMap<String, LibraryHashes>,
    /// Each module of the last compilation: its path and the hash of its text,
    /// which is on disk.
    modules: HashMap<String, blake3::Hash>,
    /// The module paths of the program `modules` is of.
    paths: std::sync::Arc<std::collections::BTreeSet<String>>,
    /// The order of the libraries and classes of that compilation: the cached
    /// fragments go by their ids.
    numbering: Numbering,
    /// [`World::placements`] of that compilation.
    placements: Vec<u64>,
    /// The program of the last compilation that loaded, whose units are then not
    /// in `units`. `None` with generation stages, which load in two steps.
    world: Option<World>,
    /// Files invalidated since the last compilation that succeeded: only the
    /// libraries that contain them need a new hash.
    dirty: std::collections::HashSet<PathBuf>,
    /// The emission of a revision started: an error from here on leaves
    /// fragments and modules of a revision that was not written.
    emitting: bool,
    /// Much of the program was compiled since the last [`Session::settle`].
    unsettled: bool,
    /// The last revision judged has a constant that needs itself in some path: every
    /// library is judged at each edit ([`rejection::Warnings::cyclic`]).
    cyclic_constants: bool,
    first: bool,
    /// Generation stages (build engine; later, macros). Empty when the
    /// project uses none: zero cost per edit.
    stages: Vec<Box<dyn generation::GenerationStage>>,
    /// Current generation of the stages (in-memory sources).
    generated: Option<std::sync::Arc<dartforge_elements::generated::Generation>>,
    /// The project uses builders and its package list is not complete. `None`
    /// once the session said so, which it does when the program reads a
    /// generated file.
    without_engine: Option<Box<dartforge_build::on_disk::WithoutEngine>>,
}

impl Session {
    /// Opens a session for an input; does not compile yet.
    ///
    /// `sdk_lib` is the SDK's `lib/` (discovered from the environment when
    /// `None`). If the project uses builders (`build_runner` in
    /// `package_config.json`), it turns on the generation engine; otherwise,
    /// nothing of it is built.
    ///
    /// # Errors
    ///
    /// When the SDK cannot be loaded.
    pub fn new(
        input: &Path,
        sdk_lib: Option<&Path>,
        packages: Option<&Path>,
        output: &Path,
    ) -> Result<Session, String> {
        Self::with_language(
            input,
            sdk_lib,
            packages,
            output,
            &LanguageOptions::default(),
        )
    }

    /// Like [`Session::new`], with the language options of `compile-js`: the
    /// `-D` definitions seen by `fromEnvironment`, the language version and the
    /// experiments. They hold for the whole session.
    ///
    /// # Errors
    ///
    /// When the SDK cannot be loaded, a definition is invalid or the build
    /// configuration of a project that uses builders is.
    pub fn with_language(
        input: &Path,
        sdk_lib: Option<&Path>,
        packages: Option<&Path>,
        output: &Path,
        language: &LanguageOptions,
    ) -> Result<Session, String> {
        // The engine and the session compare paths: both work with absolute
        // ones (`dartforge serve web/main.dart` gives relative ones).
        let input = &std::path::absolute(input).map_err(|e| format!("{}: {e}", input.display()))?;
        let packages = packages
            .map(std::path::absolute)
            .transpose()
            .map_err(|e| format!("--packages: {e}"))?;
        let packages = packages.as_deref();
        let mut stages: Vec<Box<dyn generation::GenerationStage>> = Vec::new();
        let mut without_engine = None;
        match generation::build_stage(input, packages).map_err(|e| format!("build engine: {e}"))? {
            generation::BuildSupport::Unused => {}
            generation::BuildSupport::Stage(stage) => stages.push(stage),
            generation::BuildSupport::Without(without) => without_engine = Some(without),
        }
        let mut session = Self::open(input, sdk_lib, packages, output, stages, language)?;
        session.without_engine = without_engine;
        Ok(session)
    }

    /// Like [`Session::new`], with the given stages (no detection).
    ///
    /// # Errors
    ///
    /// When the SDK cannot be loaded.
    pub fn with_stages(
        input: &Path,
        sdk_lib: Option<&Path>,
        packages: Option<&Path>,
        output: &Path,
        stages: Vec<Box<dyn generation::GenerationStage>>,
    ) -> Result<Session, String> {
        Self::open(
            input,
            sdk_lib,
            packages,
            output,
            stages,
            &LanguageOptions::default(),
        )
    }

    fn open(
        input: &Path,
        sdk_lib: Option<&Path>,
        packages: Option<&Path>,
        output: &Path,
        stages: Vec<Box<dyn generation::GenerationStage>>,
        language: &LanguageOptions,
    ) -> Result<Session, String> {
        let dir = match sdk_lib {
            Some(p) => p.to_path_buf(),
            None => {
                SdkLayout::discover().unwrap_or_else(|| PathBuf::from("C:/tools/dartsdk-3.6.2/lib"))
            }
        };
        let mut sdk = SdkLayout::load(&dir, "dartdevc")?;
        dartforge_emit_js::require_supported_sdk(&sdk)?;
        // The same environment as `compile-js`: both must emit the same JS.
        language.apply(&mut sdk)?;
        sdk.libraries_by_uri = true;
        let mut defines = language.defines.clone();
        defines.push(dartforge_emit_js::DEVELOPMENT_DECLARATION.into());
        CompilationEnvironment::new(EnvironmentTarget::JavaScript, &sdk, false, &defines)?
            .install(&mut sdk);
        Ok(Session {
            fragments: Default::default(),
            input: input.to_path_buf(),
            sdk,
            packages: packages.map(|p| p.to_path_buf()),
            output: output.to_path_buf(),
            dart_sdk_js: dartforge_emit_js::default_dart_sdk_js(),
            interner: Interner::new(),
            units: AnalyzedUnitCache::new(),
            hashes: HashMap::new(),
            modules: HashMap::new(),
            paths: Default::default(),
            numbering: Numbering::default(),
            placements: Vec::new(),
            world: None,
            dirty: std::collections::HashSet::new(),
            emitting: false,
            unsettled: false,
            cyclic_constants: false,
            first: true,
            stages,
            generated: None,
            without_engine: None,
        })
    }

    /// The entry point, as given.
    pub fn input(&self) -> &Path {
        &self.input
    }

    /// The directory the modules are written to, as given.
    pub fn output(&self) -> &Path {
        &self.output
    }

    /// Is a generation stage (build engine) turned on?
    pub fn has_stages(&self) -> bool {
        !self.stages.is_empty()
    }

    /// Reader of the generated outputs for `serve`.
    pub fn generated_provider(&self) -> Option<generation::Provider> {
        self.stages.iter().find_map(|e| e.provider())
    }

    /// Source bytes retained by the unit cache (for the plateau test).
    pub fn retained_bytes(&self) -> usize {
        let kept = self.world.as_ref().map_or(0, |w| {
            w.program
                .units
                .iter()
                .map(|u| u.source.len())
                .sum::<usize>()
        });
        self.units.source_bytes() + kept + self.interner.payload_bytes()
    }

    pub fn cached_units(&self) -> usize {
        self.units.len() + self.world.as_ref().map_or(0, |w| w.program.units.len())
    }

    /// Files whose mtime or size changed since the last analysis: it is what
    /// `dartforge dev` checks at every interval (one `stat` per unit, without
    /// reading contents).
    pub fn changes(&mut self) -> Vec<PathBuf> {
        let mut v = self.units.changed();
        for e in &mut self.stages {
            v.extend(e.changes());
        }
        v
    }

    /// Files watched by the session.
    pub fn watched(&self) -> Vec<PathBuf> {
        let mut v = self.units.paths();
        if let Some(w) = &self.world {
            v.extend(w.program.units.iter().filter_map(|u| u.path.clone()));
        }
        for e in &self.stages {
            v.extend(e.watched());
        }
        v
    }

    /// Notifies that a file changed: the corresponding unit leaves the cache.
    ///
    /// The compilation itself does not look at the disk for changes: it takes the
    /// ones told here, which [`Session::changes`] finds for who does not know
    /// them. It may be told of a file that did not change or is not in the
    /// program.
    pub fn file_changed(&mut self, path: &Path) {
        let p =
            dartforge_elements::config::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        self.units.invalidate(&p);
        self.units.invalidate(path);
        self.dirty.insert(p);
        self.dirty.insert(path.to_path_buf());
    }

    /// Compiles (or recompiles) and writes what changed.
    ///
    /// # Errors
    ///
    /// Everything wrong with the revision: the load errors or, when it loads,
    /// the compile-time errors of every library it changed; a failure of a
    /// generation stage, an emission error or a write error. The output
    /// directory keeps the last revision that compiled.
    pub fn compile(&mut self) -> Result<Report, Failure> {
        self.emitting = false;
        let result = self.compile_attempt();
        if result.is_err() && self.emitting {
            // Fragments, module text and part of the output may be of the
            // revision that failed: the next one starts over.
            self.hashes.clear();
            self.modules.clear();
            self.fragments.borrow_mut().clear();
        }
        result
    }

    /// Gives back to the system the memory that compiling the program left free,
    /// for a session that will wait for the next edit: a whole compilation needs
    /// several times what is kept. It does nothing after an ordinary edit, which
    /// leaves little; call it once the result was reported, as it takes longer
    /// than one. Only with `dartforge_allocator::PoolAllocator` installed.
    pub fn settle(&mut self) {
        if std::mem::take(&mut self.unsettled) {
            dartforge_allocator::trim();
        }
    }

    /// Performs one attempt. Until the emission starts, an error leaves the
    /// session as the last good revision did, plus the files that changed.
    fn compile_attempt(&mut self) -> Result<Report, Failure> {
        let mut rel = Report {
            first: self.first,
            ..Default::default()
        };
        let mut world = match self.replace_bodies(&mut rel) {
            Some(w) => w,
            None => self.load(&mut rel)?,
        };
        let result = self.compile_world(&mut world, &mut rel);
        if self.stages.is_empty() {
            self.world = Some(world);
        } else {
            self.units.reclaim(world.program);
        }
        result.map(|()| rel)
    }

    /// The kept program with the current text of the changed files, when the
    /// edits since it was loaded are only of bodies. Otherwise its units go back
    /// to the cache, for [`Session::load`].
    fn replace_bodies(&mut self, rel: &mut Report) -> Option<World> {
        let t = Instant::now();
        let mut world = self.world.take()?;
        let Some(read) = world.replace(&mut self.interner, &self.dirty, &mut self.units) else {
            self.units.reclaim(world.program);
            for p in &self.dirty {
                self.units.discard(p);
            }
            return None;
        };
        rel.load = t.elapsed();
        rel.reanalyzed_units = read.len();
        rel.reused_units = world.program.units.len() - read.len();
        rel.libraries = world.program.libraries.len();
        Some(world)
    }

    /// Loads the program, from the cached units and the files that changed, and
    /// resolves its outline.
    fn load(&mut self, rel: &mut Report) -> Result<World, Failure> {
        let t = Instant::now();
        // The SDK comes from the artifact in the cache directory on the first
        // compilation; afterwards its units are already in the session cache.
        let sdk_cache = if self.units.is_empty() {
            SdkCache::open_or_build(&self.sdk, "dartdevc")
                .ok()
                .map(|(c, _)| c)
        } else {
            None
        };
        // What changed since the previous compilation, for the generation
        // stages.
        let changed: Vec<PathBuf> = if self.stages.is_empty() {
            Vec::new()
        } else {
            self.dirty.iter().cloned().collect()
        };
        // The input and, with the engine, the ngdart inputs: a component
        // reachable only from its own `.template.dart` (which does not exist
        // yet) also enters the program, and the generator sees it.
        let roots: Vec<PathBuf> = std::iter::once(self.input.clone())
            .chain(self.stages.iter().flat_map(|e| e.roots()))
            .collect();
        let roots: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
        let (mut program, mut diags) = load_lenient_entries(
            &roots,
            &self.sdk,
            self.packages.as_deref(),
            &mut self.interner,
            sdk_cache,
            Some(&mut self.units),
            self.generated.clone(),
        );
        let mut read = program.times.files_read;
        if !self.stages.is_empty() {
            let t_stages = Instant::now();
            // First pass: an expected output that has not been generated yet
            // is not an error — the stage generates it now. The prefix is the
            // message of `dartforge_elements` for an unreadable file.
            let stages = &self.stages;
            diags.retain(|d| {
                let Some(rest) = d.message.strip_prefix("could not read ") else {
                    return true;
                };
                let path = rest.rsplit_once(": ").map(|(c, _)| c).unwrap_or(rest);
                !stages.iter().any(|e| e.expects(Path::new(path)))
            });
            let mut altered: Vec<PathBuf> = Vec::new();
            let mut new_generation = None;
            for stage in &mut self.stages {
                let ctx = generation::SessionCtx {
                    program: &program,
                    interner: &self.interner,
                };
                match stage.update(&ctx, &changed) {
                    Ok(up) => {
                        altered.extend(up.changed);
                        rel.engine_warnings.extend(up.warnings);
                        rel.engine = Some(up.report);
                        new_generation = Some(up.generation);
                    }
                    Err(e) => {
                        self.units.reclaim(program);
                        return Err(format!("build engine: {e}").into());
                    }
                }
            }
            let generation_changed =
                new_generation.as_ref().map(|g| g.id) != self.generated.as_ref().map(|g| g.id);
            let t_reload = Instant::now();
            if generation_changed || !altered.is_empty() {
                self.generated = new_generation;
                // The units go back to the cache and only the generated ones
                // whose text changed leave it: the reload reanalyzes those and
                // reuses the rest.
                self.units.reclaim(program);
                for p in &altered {
                    self.units.invalidate(p);
                    self.dirty.insert(p.clone());
                }
                let (p2, d2) = load_lenient_entries(
                    &roots,
                    &self.sdk,
                    self.packages.as_deref(),
                    &mut self.interner,
                    None,
                    Some(&mut self.units),
                    self.generated.clone(),
                );
                program = p2;
                diags = d2;
                read += program.times.files_read;
            }
            rel.generation_reload = t_reload.elapsed();
            rel.stages = t_stages.elapsed();
        }
        if let Some(text) = (self.without_engine.as_ref()).and_then(|w| w.warning(&program)) {
            eprintln!("{text}");
            self.without_engine = None;
        }
        rel.load = t.elapsed();
        rel.load_detail = program.times.clone();
        rel.reused_units = program.times.reused_units;
        // Reanalyzed = files the load actually had to read and analyze (the
        // `Program` may have units that came from the SDK artifact, which
        // are neither one thing nor the other).
        rel.reanalyzed_units = read;
        rel.libraries = program.libraries.len();
        if !diags.is_empty() {
            let errors = rejection::load_errors(&program, &diags);
            // A failed load must not leave the cache with half the units, nor
            // serve the ones with errors again: the next load would not see
            // their diagnostics.
            self.units.reclaim(program);
            for place in diags.iter().filter_map(|d| d.place.as_ref()) {
                self.units.discard(Path::new(&*place.file));
            }
            return Err(Failure::new(errors));
        }

        let t = Instant::now();
        let world = World::new(program, &self.interner);
        rel.outline = t.elapsed();
        Ok(world)
    }

    /// Judges, emits and writes what changed in `world` since the last revision
    /// that compiled.
    fn compile_world(&mut self, world: &mut World, rel: &mut Report) -> Result<(), Failure> {
        // The hashes come before body inference: they are what says what
        // needs to be reanalyzed and reemitted.
        let t = Instant::now();
        let Comparison { hashes, affected } = self.compare_hashes(world, rel);
        rel.hashes = t.elapsed();

        let t = Instant::now();
        let of_the_user = |world: &World| -> Vec<LibraryId> {
            (0..world.program.libraries.len() as u32)
                .map(LibraryId)
                .filter(|l| !world.program.library(*l).is_sdk)
                .collect()
        };
        let compiling = affected.clone().unwrap_or_else(|| of_the_user(world));
        let partial = affected.is_some() && !compiling.is_empty();
        let libraries: Vec<LibraryId> = if partial && self.cyclic_constants {
            of_the_user(world)
        } else {
            compiling.clone()
        };
        let (mut bodies, body_diags, body_units) = world.infer(&self.interner, &libraries);
        let mut inferred = libraries.iter().copied().collect();
        let lent = world.lend_cited(&self.interner, &mut bodies, &mut inferred);
        let unsettling = libraries.len() > world.program.libraries.len() / UNSETTLING;
        if unsettling {
            self.unsettled = true;
            world.shed();
        }
        rel.bodies = t.elapsed();

        let t = Instant::now();
        // Those of the other libraries were judged, and their warnings printed,
        // by the revision that compiled them.
        let mut compiled = vec![false; world.program.libraries.len()];
        for l in &compiling {
            compiled[l.0 as usize] = true;
        }
        let of_compiled = |u: UnitId| compiled[world.program.unit(u).library.0 as usize];
        let mut typed: Vec<rejection::Found> = (world.outline_diagnostics.iter())
            .filter(|(u, _)| of_compiled(*u))
            .map(|(u, d)| (Some(*u), d.clone()))
            .collect();
        let outline_count = typed.len();
        typed.extend(
            (body_units.into_iter().zip(body_diags)).filter(|(u, _)| u.is_none_or(of_compiled)),
        );
        let (errors, mut warnings) = rejection::check(
            &mut rejection::Analyzed {
                program: &world.program,
                interner: &self.interner,
                table: &mut world.table,
                core: &world.core,
                outline: &world.outline,
                bodies: &bodies,
                libraries: &libraries,
                inferred: &inferred,
                bounds: Some(&world.bounds),
            },
            typed,
            outline_count,
        );
        if unsettling {
            // The emission needs less than the analysis left free.
            dartforge_allocator::trim();
        }
        rel.errors = t.elapsed();
        if warnings.cyclic() && partial && !self.cyclic_constants {
            // The error may be in a library that was not judged.
            self.cyclic_constants = true;
            rel.body_changed.clear();
            rel.api_changed.clear();
            world.return_cited(&mut bodies, &lent);
            world.return_bodies(bodies);
            return self.compile_world(world, rel);
        }
        if !compiling.is_empty() {
            self.cyclic_constants = warnings.cyclic();
        }
        warnings.retain_of_the_checks(&world.program, |l| compiled[l.0 as usize]);
        let result = if errors.is_empty() {
            let (outline, body) = warnings.print(&world.program);
            rel.type_warnings = outline + body;
            self.emit(world, &bodies, hashes, affected, rel)
        } else {
            Err(Failure::new(errors))
        };
        world.return_cited(&mut bodies, &lent);
        world.return_bodies(bodies);
        result
    }

    /// Emits the libraries of `affected` (`None`, all of them), writes the modules
    /// that changed and takes the revision as the last good one.
    fn emit(
        &mut self,
        world: &mut World,
        bodies: &BodyTypes,
        hashes: Vec<(LibraryId, LibraryHashes)>,
        affected: Option<Vec<LibraryId>>,
        rel: &mut Report,
    ) -> Result<(), Failure> {
        let World {
            program,
            table,
            core,
            outline,
            facts,
            ..
        } = world;
        self.emitting = true;
        let t = Instant::now();
        let whole_program = affected.is_none();
        if self.numbering != world.numbering {
            // The fragments go by the ids of the previous program.
            self.fragments.borrow_mut().clear();
        }
        self.numbering = world.numbering;
        let mut emitted = match affected {
            // First compilation (or a graph change): emit everything.
            None => {
                self.fragments.borrow_mut().clear();
                let e = dartforge_emit_js::emit_program_with_facts(
                    program,
                    &self.interner,
                    table,
                    core,
                    outline,
                    bodies,
                    Some(&self.fragments),
                    facts,
                )
                .map_err(|ds| Failure::new(emission_errors(&ds)))?;
                rel.reemitted_libraries = usize::MAX;
                e
            }
            Some(libs) => {
                rel.reemitted_libraries = libs.len();
                // The fragments of the changed libraries leave the cache; the
                // rest of the module is reused as text.
                self.fragments.borrow_mut().invalidate(program, &libs);
                let (e, context) = dartforge_emit_js::emit_modules_with_facts(
                    program,
                    &self.interner,
                    table,
                    core,
                    outline,
                    bodies,
                    &libs,
                    Some(&self.fragments),
                    facts,
                )
                .map_err(|ds| Failure::new(emission_errors(&ds)))?;
                rel.emit_context = context;
                e
            }
        };
        rel.reemitted_modules = emitted.modules.len();
        // The text of the modules that were not reemitted still holds from the
        // previous compilation. Of the reemitted ones, only those whose text
        // changed go to disk — the comparison is with the hash the session has,
        // without reading the file (the module of a large package has megabytes).
        let mut changed_modules = Vec::new();
        for (path, text) in emitted.modules.drain(..) {
            let hash = blake3::hash(text.as_bytes());
            if self.modules.get(&path) != Some(&hash) {
                self.modules.insert(path.clone(), hash);
                changed_modules.push((path, text));
            }
        }
        if !std::sync::Arc::ptr_eq(&self.paths, &emitted.paths) {
            // Of a library that left the program, or that is now in the module
            // of another one (an import cycle).
            let gone = |path: &String| !emitted.paths.contains(path);
            rel.removed_modules = self.modules.keys().filter(|p| gone(p)).cloned().collect();
            rel.removed_modules.sort();
            self.modules.retain(|path, _| !gone(path));
            self.paths = emitted.paths.clone();
        }
        emitted.modules = changed_modules;
        rel.changed_modules = emitted.modules.iter().map(|(p, _)| p.clone()).collect();
        rel.changed_modules.sort();
        rel.emit = t.elapsed();
        rel.modules = self.modules.len();

        // Write: only the reemitted modules can have text different from what
        // is on disk, so only they go to `write` (which still compares byte
        // for byte before writing). Comparing the 352 modules of `new_sali` on
        // every edit cost one read per file.
        let t = Instant::now();
        // On the first compilation the directory may already hold output of
        // another run: then it is worth comparing. On the following ones, the
        // session already knows the text changed (it compared it with the
        // previous compilation's, by hash).
        let compare = rel.first;
        rel.written_modules = dartforge_emit_js::write_with_options(
            &emitted,
            &self.output,
            &self.dart_sdk_js,
            compare,
        )?;
        for path in &rel.removed_modules {
            let p = self.output.join(path);
            match std::fs::remove_file(&p) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(format!("{}: {e}", p.display()).into());
                }
                _ => {}
            }
        }
        rel.write = t.elapsed();
        if whole_program {
            self.hashes.clear();
        }
        for (l, h) in hashes {
            self.hashes.insert(program.library(l).uri.clone(), h);
        }
        self.placements.clone_from(&world.placements);
        self.dirty.clear();
        self.first = false;
        Ok(())
    }

    /// Hashes the libraries with a changed file, fills in the report what changed
    /// and says **which libraries need to be reemitted**: those whose content
    /// changed (the JS comes from the body) and, through an API change, their
    /// dependents; and those whose classes another library mixes in or implements
    /// in another way ([`placements`]).
    ///
    /// `None` means "emit everything": the first compilation, or one with other
    /// libraries, or the same ones in another order (the imports of a module
    /// follow it). The session keeps the previous hashes until the revision
    /// compiles.
    fn compare_hashes(&self, world: &World, rel: &mut Report) -> Comparison {
        let program = &world.program;
        let whole = self.hashes.is_empty()
            || self.modules.is_empty()
            || self.numbering.libraries != world.numbering.libraries;
        let mut hashed = vec![whole; program.libraries.len()];
        if !whole {
            for u in &program.units {
                if u.path.as_ref().is_some_and(|p| self.dirty.contains(p)) {
                    hashed[u.library.0 as usize] = true;
                }
            }
        }
        let mut hashes = Vec::new();
        let mut affected: Vec<LibraryId> = Vec::new();
        let mut api_changed: Vec<LibraryId> = Vec::new();
        let mut private_changed: Vec<LibraryId> = Vec::new();
        for (i, l) in program.libraries.iter().enumerate() {
            if !hashed[i] || l.is_sdk || l.units.is_empty() {
                continue;
            }
            let lib = LibraryId(i as u32);
            let h = library_hashes(program, lib);
            hashes.push((lib, h));
            let Some(old) = self.hashes.get(&l.uri) else {
                continue;
            };
            if old.content != h.content {
                rel.body_changed.push(l.uri.clone());
            }
            if old.api != h.api {
                rel.api_changed.push(l.uri.clone());
                api_changed.push(lib);
            } else if old.private != h.private {
                private_changed.push(lib);
            }
            if *old != h {
                affected.push(lib);
            }
        }
        if !whole {
            let changed = (0u32..)
                .zip(self.placements.iter().zip(&world.placements))
                .filter(|(_, (old, new))| old != new);
            affected.extend(changed.map(|(i, _)| LibraryId(i)));
        }
        let mut dependents = world.dependents(&api_changed);
        dependents.extend(world.with_subclasses(&private_changed));
        dependents.sort_unstable();
        dependents.dedup();
        rel.invalidated_dependents = dependents.len();
        affected.extend(dependents);
        affected.sort_by_key(|l| l.0);
        affected.dedup();
        Comparison {
            hashes,
            affected: (!whole).then_some(affected),
        }
    }
}

/// The emitter's diagnostics, which name no file.
fn emission_errors(diagnostics: &[dartforge_diagnostics::Diagnostic]) -> Vec<CompileError> {
    if diagnostics.is_empty() {
        return vec![CompileError::without_place("emission failed")];
    }
    diagnostics
        .iter()
        .map(|d| CompileError::without_place(d.to_string()))
        .collect()
}
