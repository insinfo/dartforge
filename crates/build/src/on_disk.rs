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
use dartforge_elements::model::{Program, UnitRole};
use dartforge_frontend::ast::DirectiveKind;
use std::collections::{BTreeSet, HashMap};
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

/// Why there is no engine: the error of the package graph, or `None` if the
/// graph can be built (then the error is not about the package list).
pub fn incomplete_package_list(root: &Path, cfg: &PackageConfig) -> Option<String> {
    PackageGraph::build(root, cfg, None).err()
}

/// The files of `program` that the builders declared in the packages that
/// exist would have produced, in path order.
///
/// # Errors
/// The project's own build configuration is invalid: that is an error with or
/// without a complete package list.
pub fn generated_files_read(
    root: &Path,
    cfg: &PackageConfig,
    options: &EngineOptions,
    program: &Program,
) -> Result<Vec<GeneratedFile>, String> {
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
    let mut produced: HashMap<PathBuf, Option<PathBuf>> = HashMap::new();
    for id in assets.generated.keys() {
        let Some(path) = path_of(id) else { continue };
        let source = path_of(assets.origin(id)).filter(|s| s.is_file());
        produced.insert(path, source);
    }
    if produced.is_empty() {
        return Ok(Vec::new());
    }
    Ok(files_asked(program, cfg)
        .into_iter()
        .filter_map(|path| {
            // What `build_runner` keeps in its own folder stands for the file
            // it is named by.
            let named = cfg.generated_origin(&path).map(|p| key(&canonical(&p)));
            let source = produced.get(named.as_ref().unwrap_or(&path))?.clone();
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
        .collect())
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

/// The files of the program outside the SDK, with those it asks for and that
/// could not be read.
fn files_asked(program: &Program, cfg: &PackageConfig) -> BTreeSet<PathBuf> {
    let mut files = BTreeSet::new();
    for library in program.libraries.iter().filter(|l| !l.is_sdk) {
        // A library that could not be read has no unit, only its address.
        if library.units.is_empty() {
            let path = if library.uri.starts_with("package:") {
                cfg.resolve_package_uri(&library.uri).ok()
            } else {
                url::Url::parse(&library.uri)
                    .ok()
                    .and_then(|u| u.to_file_path().ok())
            };
            files.extend(path.map(|p| key(&canonical(&p))));
        }
        for &unit in &library.units {
            let unit = program.unit(unit);
            let Some(path) = &unit.path else { continue };
            files.insert(key(&canonical(path)));
            if unit.role == UnitRole::Patch {
                continue;
            }
            // A part that could not be read leaves nothing in the program.
            for directive in &unit.unit.directives {
                if let DirectiveKind::Part { uri } = &directive.kind
                    && let Some(text) = dartforge_elements::load::string_lit_value(uri)
                    && !text.contains(':')
                    && let Some(dir) = path.parent()
                {
                    files.insert(key(&canonical(&dir.join(text))));
                }
            }
        }
    }
    files
}
