//! What a project without a complete package list still says about its
//! generated files.
//!
//! The engine needs the whole package graph (`PackageGraph::build`, the same
//! requirements as `build_runner`). The Dart compiler does not: it reads the
//! generated files that are on the disk. A compilation without the engine
//! does the same, and this module answers which of the files the program
//! reads some declared builder would have produced, so that the person knows
//! that they were not generated again.
use crate::EngineOptions;
use crate::graph::Graph;
use crate::packages::PackageGraph;
use crate::plan::{Configs, Plan, phases};
use dartforge_elements::config::{PackageConfig, canonicalize};
use dartforge_elements::generated::key;
use dartforge_elements::model::Program;
use dartforge_frontend::ast::DirectiveKind;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// How a generated file stands on the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// It is there, and nothing says that it is old.
    Present,
    /// The source was modified after it.
    OlderThanSource,
    /// The program asks for it and it is not there.
    Missing,
}

/// A file the program reads that a declared builder would have produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub path: PathBuf,
    /// The source it comes from, when it is a file.
    pub source: Option<PathBuf>,
    pub standing: Standing,
}

/// A project that uses builders and whose package list is not complete: there
/// is no engine, and the generated files are read as they are on the disk.
pub struct WithoutEngine {
    reason: String,
    root: PathBuf,
    cfg: PackageConfig,
    /// The package list is that of the project, or of its workspace.
    own_list: bool,
    /// What the builders declared in the packages that exist would produce,
    /// each with its source, when that is a file.
    produced: HashMap<PathBuf, Option<PathBuf>>,
    /// The names of those files: a file with another name is not one of them.
    names: HashSet<OsString>,
}

impl WithoutEngine {
    /// `None` if the package list is complete: then the engine can be built, or
    /// its error is not about the list.
    ///
    /// # Errors
    /// The project's own build configuration is invalid: that is an error with
    /// or without a complete package list.
    pub fn new(
        root: &Path,
        cfg: &PackageConfig,
        options: &EngineOptions,
    ) -> Result<Option<WithoutEngine>, String> {
        let Err(reason) = PackageGraph::build(root, cfg, None) else {
            return Ok(None);
        };
        let graph = PackageGraph::from_what_exists(&canonical(root), cfg);
        let plan = Plan::from_script(&graph, &Configs::read(&graph, false)?)?;
        let mut configs = Configs::read_with_config(&graph, true, options.config.as_deref())?;
        // A target of a package that is not in the list: it is the list that is
        // incomplete, not the configuration that is wrong.
        for target in configs.by_package.iter_mut().flat_map(|c| &mut c.targets) {
            target.dependencies.retain(|d| {
                let package = d.split_once(':').map_or(d.as_str(), |(p, _)| p);
                graph.by_name.contains_key(package)
            });
        }
        let (phases, targets) = phases(&graph, &configs, &plan, options.release, &options.defines)?;
        let assets = Graph::build(&graph, &configs, &phases, &targets)?;
        let path_of = |id: &crate::graph::AssetId| {
            let node = graph.node(&id.package)?;
            Some(key(&canonical(&node.root.join(id.path.as_ref()))))
        };
        let mut produced = HashMap::new();
        let mut names = HashSet::new();
        for id in assets.generated.keys() {
            let Some(path) = path_of(id) else { continue };
            names.extend(Path::new(id.path.as_ref()).file_name().map(OsString::from));
            let source = path_of(assets.origin(id)).filter(|s| s.is_file());
            produced.insert(path, source);
        }
        let list = cfg.origin.as_deref().and_then(|o| o.parent()?.parent());
        Ok(Some(WithoutEngine {
            reason,
            root: root.to_path_buf(),
            cfg: cfg.clone(),
            own_list: list.is_some_and(|l| canonical(root).starts_with(canonical(l))),
            produced,
            names,
        }))
    }

    /// The files of `program` that a declared builder would have produced, in
    /// path order.
    pub fn files_read(&self, program: &Program) -> Vec<GeneratedFile> {
        if self.produced.is_empty() {
            return Vec::new();
        }
        self.files_asked(program)
            .into_iter()
            .filter_map(|path| {
                // What `build_runner` keeps in its own folder stands for the
                // file it is named by.
                let named = self
                    .cfg
                    .generated_origin(&path)
                    .map(|p| key(&canonical(&p)));
                let source = self.produced.get(named.as_ref().unwrap_or(&path))?.clone();
                let standing = match (modified(&path), source.as_deref().and_then(modified)) {
                    (None, _) => Standing::Missing,
                    (Some(output), Some(input)) if input > output => Standing::OlderThanSource,
                    _ => Standing::Present,
                };
                Some(GeneratedFile {
                    path,
                    source,
                    standing,
                })
            })
            .collect()
    }

    /// The warning for `program`: why nothing was generated, which generated
    /// files it reads as they are, and what to do. `None` if it reads none.
    pub fn warning(&self, program: &Program) -> Option<String> {
        let files = self.files_read(program);
        if files.is_empty() {
            return None;
        }
        let root = canonical(&self.root);
        let shown = |p: &Path| p.strip_prefix(&root).unwrap_or(p).display().to_string();
        let mut text = format!(
            "warning: the builders did not run and nothing was generated: {}\n  \
             the program reads {} generated file(s) as they are on the disk:",
            self.reason,
            files.len()
        );
        // The ones with something wrong first: they are the ones to look at.
        let (good, bad): (Vec<_>, Vec<_>) =
            files.iter().partition(|f| f.standing == Standing::Present);
        for f in bad.iter().chain(&good).take(10) {
            text.push_str(&format!("\n    {}", shown(&f.path)));
            match (f.standing, &f.source) {
                (Standing::OlderThanSource, Some(s)) => {
                    text.push_str(&format!(" (older than its source, {})", shown(s)));
                }
                (Standing::Missing, _) => text.push_str(" (missing)"),
                _ => {}
            }
        }
        if files.len() > 10 {
            text.push_str(&format!("\n    and {} more", files.len() - 10));
        }
        text.push_str(&format!(
            "\n  to generate them, run `dart pub get` in {} and compile again",
            self.root.display()
        ));
        if !self.own_list {
            text.push_str(" without the package list of another project");
        }
        Some(text)
    }

    /// The files of the program outside the SDK, with those it asks for and
    /// that could not be read, whose name is that of a generated file.
    fn files_asked(&self, program: &Program) -> BTreeSet<PathBuf> {
        let mut files = BTreeSet::new();
        let mut add = |path: &Path| {
            if path.file_name().is_some_and(|n| self.names.contains(n)) {
                files.insert(key(&canonical(path)));
            }
        };
        for library in program.libraries.iter().filter(|l| !l.is_sdk) {
            // A library that could not be read has no unit, only its address.
            if library.units.is_empty() {
                let path = if library.uri.starts_with("package:") {
                    self.cfg.resolve_package_uri(&library.uri).ok()
                } else {
                    url::Url::parse(&library.uri)
                        .ok()
                        .and_then(|u| u.to_file_path().ok())
                };
                if let Some(path) = path {
                    add(&path);
                }
            }
            for &unit in &library.units {
                let unit = program.unit(unit);
                let Some(path) = &unit.path else { continue };
                add(path);
                // A part that could not be read leaves nothing in the program.
                for directive in &unit.unit.directives {
                    if let DirectiveKind::Part { uri } = &directive.kind
                        && let Some(text) = dartforge_elements::load::string_lit_value(uri)
                        && !text.contains(':')
                        && let Some(dir) = path.parent()
                    {
                        add(&dir.join(text));
                    }
                }
            }
        }
        files
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).ok()?.modified().ok()
}

/// The canonical form of a path whose last parts may not exist.
fn canonical(path: &Path) -> PathBuf {
    for ancestor in path.ancestors() {
        if let Ok(resolved) = canonicalize(ancestor)
            && let Ok(rest) = path.strip_prefix(ancestor)
        {
            return resolved.join(rest);
        }
    }
    path.to_path_buf()
}
