//! Loader of the transitive closure of Dart libraries.
use crate::address::{AddressTarget, analyzed_address_in, is_plain};
use crate::config::PackageConfig;
use crate::model::*;
use crate::outline;
use crate::sdk::SdkLayout;
use dartforge_diagnostics::{Diagnostic, Span, codes};
use dartforge_frontend::ast::{self, DirectiveKind};
use dartforge_frontend::{Feature, LanguageVersion, LibraryFeatures};
use dartforge_intern::{Interner, SymbolId};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use url::Url;

/// Intermediate representation free of borrows, for processing directives.
enum DirectiveAction {
    Library(Vec<SymbolId>),
    /// `part 'uri'` or, with `augmentation`, `import augment 'uri'` (the 3.6
    /// form of augmentation libraries): the unit pointed to belongs to this
    /// library.
    Part {
        uri: String,
        augmentation: bool,
    },
    Import {
        uri: String,
        prefix: Option<SymbolId>,
        deferred: bool,
        combinators: Vec<ast::Combinator>,
        span: Span,
    },
    Export {
        uri: String,
        combinators: Vec<ast::Combinator>,
        span: Span,
    },
}

/// Clones the combinators of an import or export directive.
fn clone_combinators(combinators: &[ast::Combinator]) -> Vec<ast::Combinator> {
    combinators
        .iter()
        .map(|c| match c {
            ast::Combinator::Show(names) => ast::Combinator::Show(names.clone()),
            ast::Combinator::Hide(names) => ast::Combinator::Hide(names.clone()),
        })
        .collect()
}

/// Extracts the string literal of an `ast::StringLit`.
pub fn string_lit_value(lit: &ast::StringLit) -> Option<String> {
    let mut out = String::new();
    for part in &lit.parts {
        match part {
            // A URI with a lone surrogate is not a URI: `as_str` returns `None`.
            ast::StringPart::Text(t) => out.push_str(t.as_str()?),
            _ => return None,
        }
    }
    Some(out)
}

/// Is the file a part (`part of`)? Looks at the directives before the first
/// declaration, without a parse.
///
/// ```
/// use dartforge_elements::load::is_part;
/// assert!(is_part("// c\npart\n  of 'a.dart';\n"));
/// assert!(!is_part("part 'of.dart';\n"));
/// ```
pub fn is_part(text: &str) -> bool {
    let mut in_block = false;
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let t = line.trim();
        if in_block {
            if t.contains("*/") {
                in_block = false;
            }
            continue;
        }
        if t.is_empty() || t.starts_with("//") || t.starts_with('@') || t.starts_with("#!") {
            continue;
        }
        if t.starts_with("/*") {
            in_block = !t.contains("*/");
            continue;
        }
        let mut words = t
            .split_whitespace()
            .chain(lines.flat_map(str::split_whitespace));
        return words.next() == Some("part") && words.next().is_some_and(|w| w.starts_with("of"));
    }
    false
}

/// Loads a program and accumulates diagnostics without aborting, returning
/// the `Program` and a `Vec<Diagnostic>`.
pub fn load_lenient(
    entry: &Path,
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
) -> (Program, Vec<Diagnostic>) {
    load_lenient_with_cache(entry, sdk, package_config_path, interner, None)
}

/// Like [`load_lenient`], taking the units of the `dart:` libraries from
/// `cache` instead of reading and parsing the SDK files.
///
/// The cache is only used if its symbols fit in `interner` with the same
/// ids (an empty interner, or one already prepared by this same cache);
/// otherwise the load goes through the files.
pub fn load_lenient_with_cache(
    entry: &Path,
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    cache: Option<crate::sdk_cache::SdkCache>,
) -> (Program, Vec<Diagnostic>) {
    load_lenient_incremental(entry, sdk, package_config_path, interner, cache, None)
}

/// Like [`load_lenient_with_cache`], reusing from `units` the units whose
/// files did not change (resident session).
///
/// The `interner` must be the same as that of the analyses that filled the
/// cache.
pub fn load_lenient_incremental(
    entry: &Path,
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    cache: Option<crate::sdk_cache::SdkCache>,
    units: Option<&mut crate::unit_cache::AnalyzedUnitCache>,
) -> (Program, Vec<Diagnostic>) {
    load_lenient_generated(
        entry,
        sdk,
        package_config_path,
        interner,
        cache,
        units,
        None,
    )
}

/// Like `load_lenient_incremental`, with an in-memory source generation
/// (ngdart's `.template.dart` and the like): what is in it wins over the
/// disk and is not even read from there.
#[allow(clippy::too_many_arguments)]
pub fn load_lenient_generated(
    entry: &Path,
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    cache: Option<crate::sdk_cache::SdkCache>,
    units: Option<&mut crate::unit_cache::AnalyzedUnitCache>,
    generated_sources: Option<std::sync::Arc<crate::generated::Generation>>,
) -> (Program, Vec<Diagnostic>) {
    load_lenient_entries(
        &[entry],
        sdk,
        package_config_path,
        interner,
        cache,
        units,
        generated_sources,
    )
}

/// Like [`load_lenient_generated`], with several entry libraries in the same
/// program: the first one is [`Program::entry`] and the others only go into
/// the queue, with what they import. It is the load of a whole project (the
/// LSP's rename needs to see the libraries that import the declaration, not
/// only those it imports). The entries must be libraries, not parts
/// (`part of`): a part loaded as a library would appear twice.
///
/// # Panics
///
/// When `entries` is empty.
#[allow(clippy::too_many_arguments)]
pub fn load_lenient_entries(
    entries: &[&Path],
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    cache: Option<crate::sdk_cache::SdkCache>,
    units: Option<&mut crate::unit_cache::AnalyzedUnitCache>,
    generated_sources: Option<std::sync::Arc<crate::generated::Generation>>,
) -> (Program, Vec<Diagnostic>) {
    load_lenient_(
        entries,
        sdk,
        package_config_path,
        interner,
        cache,
        units,
        generated_sources,
        None,
        None,
        Layout::Plain,
    )
}

/// Which units [`load_lenient_outline`] reads without their bodies, by path and
/// source.
type OutlineOnly<'a> = &'a dyn Fn(&Path, &str) -> bool;

/// How a load lays the program out over the arenas ([`crate::frozen`]).
enum Layout<'a> {
    /// In discovery order.
    Plain,
    /// The libraries `frozen` accepts first, closed under their imports and
    /// exports; [`Program::frozen`] marks where they end.
    FrozenFirst(crate::frozen::Frozen<'a>),
    /// Over a program cut at its frozen prefix: the prefix's libraries are not
    /// read again, and the outline is built only after it.
    Onto(
        Box<Program>,
        crate::frozen::Checkpoint,
        Option<outline::OutlineRepairHook<'a>>,
        Option<crate::frozen::ReloadLayout>,
    ),
}

/// Like [`load_lenient_generated`], laying the libraries `frozen` accepts (the
/// SDK and the dependencies, which an editing session does not change) out
/// first in every arena: [`Program::frozen`] is where they end, when they are
/// closed under their imports and exports.
#[allow(clippy::too_many_arguments)]
pub fn load_lenient_frozen(
    entry: &Path,
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    cache: Option<crate::sdk_cache::SdkCache>,
    units: Option<&mut crate::unit_cache::AnalyzedUnitCache>,
    generated_sources: Option<std::sync::Arc<crate::generated::Generation>>,
    frozen: crate::frozen::Frozen<'_>,
) -> (Program, Vec<Diagnostic>) {
    load_lenient_(
        &[entry],
        sdk,
        package_config_path,
        interner,
        cache,
        units,
        generated_sources,
        None,
        None,
        Layout::FrozenFirst(frozen),
    )
}

/// Loads `entry` over the frozen prefix of `base` (a program from
/// [`load_lenient_frozen`] with the same SDK, package configuration and
/// interner): the prefix's units, libraries and elements keep their ids, and
/// only the libraries after it are read and outlined. The result is the
/// program [`load_lenient_frozen`] would load, except for the order of the
/// libraries after the prefix and the diagnostics of the prefix (not
/// repeated). A library after the prefix that a prefix library now imports
/// cannot happen: the prefix does not change.
///
/// # Panics
///
/// When `base` has no frozen prefix.
///
/// `at` is where `base` is cut: its frozen prefix, or later, at the start of a
/// group of [`Program::groups`] (the libraries before it depend on nothing
/// after it). The libraries after `at` are laid out in dependency order too.
///
/// `also`: files to load besides what `entry` reaches, when the libraries
/// that import them were kept (a reload in place: the kept libraries that
/// depend on a reloaded one are not walked again).
#[allow(clippy::too_many_arguments)]
pub fn load_lenient_onto(
    base: Program,
    at: crate::frozen::Checkpoint,
    entry: &Path,
    also: &[&Path],
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    units: Option<&mut crate::unit_cache::AnalyzedUnitCache>,
    generated_sources: Option<std::sync::Arc<crate::generated::Generation>>,
) -> (Program, Vec<Diagnostic>) {
    let (program, diagnostics, _) = load_lenient_onto_reordered(
        base,
        at,
        entry,
        also,
        sdk,
        package_config_path,
        interner,
        units,
        generated_sources,
        None,
    );
    (program, diagnostics)
}

/// Like [`load_lenient_onto`], with a declaration-order repair before the
/// new namespaces and supertypes are resolved. `reorder` may permute the new
/// element arenas and repair their declaration references; it must preserve
/// the prefix before `at`, every arena's length and each library's membership.
/// The kept scopes already contain stable IDs and must not be remapped.
/// The returned repair adds their affected namespaces to the new libraries'
/// export fixpoint and scope construction.
///
/// # Errors
///
/// If `reorder` returns `None`, the third result is `false`: the returned
/// program has declarations only after `at`. The caller must discard that
/// suffix or reload from an earlier checkpoint before using the program.
///
/// # Panics
///
/// When `base` has no frozen prefix.
///
/// ```
/// use dartforge_elements::{load_lenient_frozen, load_lenient_onto_reordered, SdkLayout};
/// let dir = std::env::temp_dir().join(format!("df-reorder-{}", std::process::id()));
/// std::fs::create_dir_all(&dir).unwrap();
/// let entry = dir.join("a.dart");
/// std::fs::write(&entry, "class A {}\n").unwrap();
/// let mut names = dartforge_intern::Interner::new();
/// let sdk = SdkLayout::default();
/// let (base, _) = load_lenient_frozen(&entry, &sdk, None, &mut names, None, None, None, &|_, _| false);
/// let at = base.frozen.unwrap();
/// let mut declarations = 0;
/// let (_, _, accepted) = load_lenient_onto_reordered(base, at, &entry, &[], &sdk, None, &mut names, None, None,
///     Some(&mut |program| { declarations = program.classes.len(); Some(Default::default()) }));
/// assert!(accepted);
/// assert_eq!(declarations, 1);
/// # std::fs::remove_dir_all(dir).ok();
/// ```
#[allow(clippy::too_many_arguments)]
pub fn load_lenient_onto_reordered(
    mut base: Program,
    at: crate::frozen::Checkpoint,
    entry: &Path,
    also: &[&Path],
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    units: Option<&mut crate::unit_cache::AnalyzedUnitCache>,
    generated_sources: Option<std::sync::Arc<crate::generated::Generation>>,
    mut reorder: Option<outline::OutlineRepairHook<'_>>,
) -> (Program, Vec<Diagnostic>, bool) {
    assert!(base.frozen.is_some(), "a program with a frozen prefix");
    let previous = reorder
        .as_ref()
        .and_then(|_| crate::frozen::ReloadLayout::capture(&base, &at));
    base.truncate(&at);
    let entries: Vec<&Path> = std::iter::once(entry).chain(also.iter().copied()).collect();
    let mut accepted = true;
    let mut guarded = |program: &mut Program| {
        let repair = match reorder.as_mut() {
            Some(reorder) => reorder(program),
            None => Some(outline::OutlineRepair::default()),
        };
        accepted = repair.is_some();
        repair
    };
    let (program, diagnostics) = load_lenient_(
        &entries,
        sdk,
        package_config_path,
        interner,
        None,
        units,
        generated_sources,
        None,
        None,
        Layout::Onto(Box::new(base), at, Some(&mut guarded), previous),
    );
    (program, diagnostics, accepted)
}

/// Like [`load_lenient_entries`], reading the units whose path and source
/// satisfy `outline_only` without the block bodies of their declarations
/// ([`dartforge_frontend::parser::parse_lexed_outline`]). For a program in
/// which only some libraries have their bodies analyzed (the LSP's queries
/// on one file): the other libraries contribute their declarations, which is
/// all their bodies would be read for, at a fraction of the parsing time and
/// of the tree's memory.
///
/// # Panics
///
/// When `entries` is empty.
///
/// ```
/// use dartforge_elements::load::load_lenient_outline;
/// let dir = std::env::temp_dir().join(format!("df-outline-{}", std::process::id()));
/// std::fs::create_dir_all(&dir).unwrap();
/// std::fs::write(dir.join("a.dart"), "import 'b.dart';\nint f() { return g(); }\n").unwrap();
/// std::fs::write(dir.join("b.dart"), "int g() { return 1 + 2; }\n").unwrap();
/// let sdk = dartforge_elements::sdk::SdkLayout::default();
/// let mut names = dartforge_intern::Interner::new();
/// let (program, _) = load_lenient_outline(&[&dir.join("a.dart")], &sdk, &mut names, None, &|p, _| p.ends_with("b.dart"));
/// let statements = |name: &str| {
///     let u = program.units.iter().find(|u| u.path.as_deref().is_some_and(|p| p.ends_with(name))).unwrap();
///     u.ast.stmts.len()
/// };
/// assert!(statements("a.dart") > 1);
/// assert_eq!(statements("b.dart"), 1);
/// # std::fs::remove_dir_all(&dir).ok();
/// ```
pub fn load_lenient_outline(
    entries: &[&Path],
    sdk: &SdkLayout,
    interner: &mut Interner,
    generated_sources: Option<std::sync::Arc<crate::generated::Generation>>,
    outline_only: &dyn Fn(&Path, &str) -> bool,
) -> (Program, Vec<Diagnostic>) {
    load_lenient_(
        entries,
        sdk,
        None,
        interner,
        None,
        None,
        generated_sources,
        None,
        Some(outline_only),
        Layout::Plain,
    )
}

/// Like [`load_lenient`], without seeing `hidden` (keys from
/// [`crate::generated::key`]): the load a `build_runner` builder makes of the
/// program, without the outputs of the phases that have not run for it yet.
pub fn load_lenient_hiding(
    entry: &Path,
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    hidden: std::sync::Arc<std::collections::HashSet<PathBuf>>,
) -> (Program, Vec<Diagnostic>) {
    load_lenient_(
        &[entry],
        sdk,
        package_config_path,
        interner,
        None,
        None,
        None,
        Some(hidden),
        None,
        Layout::Plain,
    )
}

/// Like [`load_lenient_hiding`], with several roots: the first one is the
/// program's entry point; the others go into the queue as libraries. A root
/// that is a part (`part of`) is dropped — it comes in through its owning
/// library, and loading it as a library too would duplicate it.
pub fn load_lenient_entries_hiding(
    entries: &[&Path],
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    hidden: std::sync::Arc<std::collections::HashSet<PathBuf>>,
) -> (Program, Vec<Diagnostic>) {
    let mut roots: Vec<&Path> = Vec::with_capacity(entries.len());
    for (i, e) in entries.iter().enumerate() {
        if i == 0 || !is_part_on_disk(e, interner) {
            roots.push(e);
        }
    }
    load_lenient_(
        &roots,
        sdk,
        package_config_path,
        interner,
        None,
        None,
        None,
        Some(hidden),
        None,
        Layout::Plain,
    )
}

/// Does the file have the `part of` directive? Unreadable counts as no.
fn is_part_on_disk(path: &Path, interner: &mut Interner) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    let tokens = dartforge_frontend::lexer::lex(&text);
    let parsed_unit = dartforge_frontend::parser::parse_lexed(&text, tokens, interner);
    parsed_unit
        .unit
        .directives
        .iter()
        .any(|d| matches!(d.kind, DirectiveKind::PartOf { .. }))
}

/// The packages of a program, and the errors of the file that lists them. A compilation
/// fails with the errors, also when the program imports no package, as in the CFE
/// (`ProcessedOptions._createPackagesFromFile`). The analysis has no error there: it
/// goes on without packages, as the analyzer does (`parsePackageConfigJsonFile`).
fn packages_of(entry: &Path, sdk: &SdkLayout, file: Option<&Path>) -> (PackageConfig, Vec<String>) {
    let found = || match sdk.without_packages {
        true => None,
        false => PackageConfig::discover(entry),
    };
    let Some(file) = file.map(Path::to_path_buf).or_else(found) else {
        return (PackageConfig::default(), Vec::new());
    };
    let (config, mut errors) = match PackageConfig::load(&file) {
        Ok(mut config) => {
            let errors = std::mem::take(&mut config.errors);
            (config, errors)
        }
        Err(e) => (PackageConfig::default(), vec![e]),
    };
    // The reader of `package:package_config` since Dart 3.12 only knows version 2.
    if config.origin.is_some()
        && config.version != 2
        && sdk
            .version
            .is_some_and(|v| v.language >= LanguageVersion::new(3, 12))
    {
        errors.push(format!(
            "{}: Configuration version {}: Must be 2",
            file.display(),
            config.version
        ));
    }
    if sdk.libraries_by_uri || errors.is_empty() {
        (config, errors)
    } else {
        (PackageConfig::default(), Vec::new())
    }
}

#[allow(clippy::too_many_arguments)]
fn load_lenient_(
    entries: &[&Path],
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
    cache: Option<crate::sdk_cache::SdkCache>,
    mut units: Option<&mut crate::unit_cache::AnalyzedUnitCache>,
    generated_sources: Option<std::sync::Arc<crate::generated::Generation>>,
    hidden: Option<std::sync::Arc<std::collections::HashSet<PathBuf>>>,
    outline_only: Option<OutlineOnly<'_>>,
    layout: Layout<'_>,
) -> (Program, Vec<Diagnostic>) {
    let entry = *entries.first().expect("at least one entry");
    if let Some(u) = units.as_deref_mut() {
        u.start_load();
    }
    let mut diagnostics = Vec::new();
    // The library that each part of the program was read into.
    let mut part_files: HashMap<PathBuf, LibraryId> = HashMap::new();
    // The diagnostics of libraries that could not be read, with the library:
    // the error is at the directive that asks for it ([`place_missing`]).
    let mut missing: Vec<(usize, LibraryId)> = Vec::new();
    let mut cache = cache.filter(|c| c.prepare_interner(interner));
    // Libraries whose parts already came from the cache (the `part` directive
    // must not reload them).
    let mut cached_libs: std::collections::HashSet<LibraryId> = std::collections::HashSet::new();

    // 1. Loads package_config.json
    let (mut package_config, errors) = packages_of(entry, sdk, package_config_path);
    let start = Span { start: 0, end: 0 };
    diagnostics.extend(errors.into_iter().map(|e| Diagnostic::new(e, start)));
    package_config.generated_sources = generated_sources;
    package_config.hidden = hidden;
    package_config.libraries_by_uri = sdk.libraries_by_uri;

    let platform = sdk.platform_features();
    let (mut program, frozen, onto, reorder, previous) = match layout {
        Layout::Plain => (Program::default(), None, None, None, None),
        Layout::FrozenFirst(f) => (Program::default(), Some(f), None, None, None),
        Layout::Onto(base, at, reorder, previous) => (*base, None, Some(at), reorder, previous),
    };
    program.supported_sdk_libraries = sdk
        .libraries
        .iter()
        .filter(|(_, library)| library.supported)
        .map(|(name, _)| name.clone())
        .collect();
    program.sdk_version = sdk.version;
    program.compilation_environment = sdk.compilation_environment.clone();
    program.private_library_access = sdk.private_library_access();
    let mut uri_to_library: HashMap<String, LibraryId> = program
        .libraries
        .iter()
        .enumerate()
        .map(|(i, l)| (l.uri.clone(), LibraryId(i as u32)))
        .collect();
    for (i, l) in program.libraries.iter().enumerate() {
        if let Some(listed) = uri_on_disk(&l.uri, &package_config) {
            uri_to_library.entry(listed).or_insert(LibraryId(i as u32));
        }
    }
    let mut queue: VecDeque<LibraryId> = VecDeque::new();

    // 2. Makes sure dart:core is loaded first (a frozen prefix has it)
    if onto.is_none() && sdk.library("core").is_some() {
        let core_uri = "dart:core".to_string();
        let core_id = LibraryId(program.libraries.len() as u32);
        program.libraries.push(Library {
            uri: core_uri.clone(),
            name: None,
            units: Vec::new(),
            imports: Vec::new(),
            exports: Vec::new(),
            declared: HashMap::new(),
            exported: HashMap::new(),
            scope: HashMap::new(),
            prefixes: HashMap::new(),
            unit_parents: HashMap::new(),
            foreign_parts: Vec::new(),
            representative: Default::default(),
            group_owner: Default::default(),
            unit_scopes: HashMap::new(),
            is_sdk: true,
            features: platform,
        });
        uri_to_library.insert(core_uri, core_id);
        program.core = Some(core_id);
        queue.push_back(core_id);
    }

    // 3. Registers and enqueues the entry points. It is the load's only
    // `canonicalize` (it fixes the case and links of the path the user gave);
    // everything derived from it — parts and relative imports — is resolved
    // lexically, as Dart's `Uri.resolve` does.
    let mut prefetch = Prefetch {
        generated_sources: package_config.generated_sources.clone(),
        hidden: package_config.hidden.clone(),
        ..Default::default()
    };
    // Over a frozen prefix, its libraries are not read again.
    let mut considered = if onto.is_some() {
        program.libraries.len()
    } else {
        0
    };
    // SDK units already decoded from the cache by the wave, waiting for their
    // library's turn in the queue.
    let mut decoded_sdk: HashMap<String, Vec<crate::sdk_cache::UnitCache>> = HashMap::new();
    for (i, entry_path) in entries.iter().enumerate() {
        let written_entry = crate::config::lexical_absolute(entry_path);
        let canonical_entry = match crate::config::canonicalize(&written_entry) {
            Ok(canonical) => {
                package_config.note_entry(&written_entry, &canonical);
                canonical
            }
            Err(_) => entry_path.to_path_buf(),
        };
        let entry_uri = entry_uri(&canonical_entry, &package_config);
        let entry_lib_id = if let Some(&existing) = uri_to_library.get(&entry_uri) {
            existing
        } else {
            let lib_id = LibraryId(program.libraries.len() as u32);
            let is_sdk = entry_uri.starts_with("dart:");
            program.libraries.push(Library {
                uri: entry_uri.clone(),
                name: None,
                units: Vec::new(),
                imports: Vec::new(),
                exports: Vec::new(),
                declared: HashMap::new(),
                exported: HashMap::new(),
                scope: HashMap::new(),
                prefixes: HashMap::new(),
                unit_parents: HashMap::new(),
                foreign_parts: Vec::new(),
                representative: Default::default(),
                group_owner: Default::default(),
                unit_scopes: HashMap::new(),
                is_sdk,
                features: if is_sdk {
                    platform
                } else {
                    LibraryFeatures::current()
                },
            });
            uri_to_library.insert(entry_uri.clone(), lib_id);
            queue.push_back(lib_id);
            lib_id
        };
        if i == 0 {
            program.entry = Some(entry_lib_id);
        }
    }

    // 4. Processes the queue of transitive libraries
    while let Some(lib_id) = queue.pop_front() {
        // Wave: the libraries already enqueued (one level of the import graph) are
        // read and lexed in parallel before being parsed serially. `considered`
        // avoids reexamining the whole queue on every iteration: libraries get ids
        // in order, so it is enough to look at the new ones. (Without this, a
        // compilation where everything comes from the cache swept the queue 2,063
        // times — 11 s in `new_sali`.)
        if prefetch.empty() && considered < program.libraries.len() {
            let t = std::time::Instant::now();
            let mut paths: Vec<PathBuf> = Vec::new();
            for i in considered..program.libraries.len() {
                let uri = &program.libraries[i].uri;
                if !uri.starts_with("dart:") {
                    if let Some(p) = library_path(uri, &package_config) {
                        let p = recorded(sdk, p);
                        // An already analyzed unit does not need to be read or lexed here. If the
                        // file changed, `load_unit` finds out through the stamp and reads it
                        // itself — it is one file. (Checking the stamp here cost one `stat` per
                        // queued library **on every wave**: 34 thousand in `new_sali`, 13 s of wall
                        // clock on Windows.)
                        if !units.as_deref().is_some_and(|u| u.contains(&p)) {
                            paths.push(p);
                        }
                    }
                }
            }
            // The wave's `dart:` libraries come out of the cache decoded in parallel
            // (serially, in the `dev` profile, they cost as much as reanalyzing the
            // SDK).
            if let Some(c) = cache.as_mut() {
                let t_cache = std::time::Instant::now();
                // Those a resident session kept are not decoded again.
                let names_: Vec<&str> = program.libraries[considered..]
                    .iter()
                    .filter_map(|l| l.uri.strip_prefix("dart:"))
                    .filter(|n| c.has(n))
                    .filter(|n| !units.as_deref().is_some_and(|u| u.has_sdk_library(n)))
                    .collect();
                if !names_.is_empty() {
                    decoded_sdk.extend(c.remove_several(&names_));
                }
                program.times.sdk_cache += t_cache.elapsed();
            }
            considered = program.libraries.len();
            prefetch.load_(paths);
            program.times.parallel_read_lex += t.elapsed();
            program.times.waves += 1;
        }
        let lib_uri = program.libraries[lib_id.0 as usize].uri.clone();

        // Determines the library's files (source + patches if it is the SDK)
        if lib_uri.starts_with("dart:") {
            let lib_name = lib_uri.strip_prefix("dart:").unwrap();
            // A resident session's kept units of the library, as the previous
            // load had them (from the SDK cache or read).
            let kept = if cache.is_some() {
                units
                    .as_deref_mut()
                    .and_then(|u| u.take_sdk_library(lib_name))
            } else {
                None
            };
            let t_cache = std::time::Instant::now();
            let from_cache = if kept.is_some() {
                None
            } else {
                decoded_sdk
                    .remove(lib_name)
                    .or_else(|| cache.as_mut().and_then(|c| c.take(lib_name)))
            };
            program.times.sdk_cache += t_cache.elapsed();
            if let Some(kept) = kept {
                program.times.reused_units += kept.len();
                for mut u in kept {
                    u.library = lib_id;
                    let unit_id = UnitId(program.units.len() as u32);
                    program.units.push(u);
                    program.libraries[lib_id.0 as usize].units.push(unit_id);
                }
                cached_libs.insert(lib_id);
            } else if let Some(units) = from_cache {
                for u in units {
                    let unit_id = UnitId(program.units.len() as u32);
                    program.units.push(Unit {
                        uri: u.uri,
                        path: Some(u.path),
                        source: u.source,
                        ast: u.ast,
                        unit: u.unit,
                        library: lib_id,
                        role: u.role,
                        features: platform,
                        skipped: Vec::new(),
                        reference: if platform.version() > LanguageVersion::FLOOR {
                            dartforge_diagnostics::AnalyzerReference::V3_13
                        } else {
                            dartforge_diagnostics::AnalyzerReference::V3_6
                        },
                    });
                    program.libraries[lib_id.0 as usize].units.push(unit_id);
                }
                cached_libs.insert(lib_id);
            } else if let Some(sdk_lib) = sdk.library(lib_name) {
                // Main unit
                let main_unit = load_unit(
                    &sdk_lib.path,
                    &lib_uri,
                    lib_id,
                    UnitRole::Library,
                    Version::Sdk(platform),
                    interner,
                    &mut program,
                    &mut diagnostics,
                    read_substitute(sdk, &sdk_lib.path),
                    units.as_deref_mut(),
                    outline_only,
                );
                if let Some(uid) = main_unit {
                    program.libraries[lib_id.0 as usize].units.push(uid);
                }

                // SDK patches in the order given in libraries.json
                for patch_path in &sdk_lib.patches {
                    let patch_uri = format!(
                        "{lib_uri}#patch_{}",
                        patch_path.file_name().unwrap_or_default().to_string_lossy()
                    );
                    let patch_unit = load_unit(
                        patch_path,
                        &patch_uri,
                        lib_id,
                        UnitRole::Patch,
                        Version::Sdk(platform),
                        interner,
                        &mut program,
                        &mut diagnostics,
                        read_substitute(sdk, patch_path),
                        units.as_deref_mut(),
                        outline_only,
                    );
                    if let Some(uid) = patch_unit {
                        program.libraries[lib_id.0 as usize].units.push(uid);
                    }
                }
            } else {
                missing.push((diagnostics.len(), lib_id));
                diagnostics.push(Diagnostic::new(
                    format!("SDK library '{lib_uri}' not found in the layout"),
                    Span { start: 0, end: 0 },
                ));
            }
        } else {
            // A local file or package library
            let file_path = library_path(&lib_uri, &package_config).map(|p| recorded(sdk, p));

            if let Some(path) = file_path {
                let before = diagnostics.len();
                let main_unit = load_unit(
                    &path,
                    &lib_uri,
                    lib_id,
                    UnitRole::Library,
                    Version::Library {
                        config: &package_config,
                        current_version: sdk.current_version,
                        experiments: &sdk.experiments,
                    },
                    interner,
                    &mut program,
                    &mut diagnostics,
                    prefetch.take(&path),
                    units.as_deref_mut(),
                    outline_only,
                );
                if let Some(uid) = main_unit {
                    program.libraries[lib_id.0 as usize].units.push(uid);
                } else {
                    missing.extend((before..diagnostics.len()).map(|i| (i, lib_id)));
                }
            } else {
                missing.push((diagnostics.len(), lib_id));
                diagnostics.push(Diagnostic::new(
                    format!("could not resolve a path for '{lib_uri}'"),
                    Span { start: 0, end: 0 },
                ));
            }
        }

        // 5. Analyzes the directives in every loaded unit of this library
        let t_dir = std::time::Instant::now();
        let (read_before, parse_before) = (program.times.read, program.times.parse);
        let mut unit_idx = 0;
        // The augmentation the macro host built for this library (in memory,
        // `<name>.macro.dart` next to it) comes in last, after every part — like
        // the augmentation libraries the CFE creates for macro output. It is only
        // consulted when there are generated sources (zero cost without macros).
        let mut attached_macro = false;
        loop {
            if unit_idx >= program.libraries[lib_id.0 as usize].units.len() {
                if attached_macro {
                    break;
                }
                attached_macro = true;
                match attach_macro_augmentation(
                    &mut program,
                    lib_id,
                    &package_config,
                    sdk.current_version,
                    interner,
                    &mut diagnostics,
                    &mut prefetch,
                ) {
                    Some(uid) => {
                        program.libraries[lib_id.0 as usize].units.push(uid);
                        continue;
                    }
                    None => break,
                }
            }
            let unit_id = program.libraries[lib_id.0 as usize].units[unit_idx];
            unit_idx += 1;
            let unit_path = program.units[unit_id.0 as usize].path.clone();
            let unit_uri = program.units[unit_id.0 as usize].uri.clone();
            // A part of a patch file (`core_patch.dart` has
            // `part 'bigint_patch.dart'`) is a patch too: its `@patch` classes merge
            // into the source class, instead of creating another one.
            let part_roles = if program.units[unit_id.0 as usize].role == UnitRole::Patch {
                UnitRole::Patch
            } else {
                UnitRole::Part
            };

            // The units included by this one (`part`, `import augment`) come right
            // after it, in directive order: `Library::units` stays in the preorder of
            // the parts tree, which is the application order of the augmentations
            // (augmentations spec, "Application order").
            let mut included = 0usize;
            let actions: Vec<(usize, DirectiveAction)> = program.units[unit_id.0 as usize]
                .unit
                .directives
                .iter()
                .enumerate()
                .filter_map(|(dir_idx, directive)| match &directive.kind {
                    DirectiveKind::Library { name } => {
                        let syms = name.iter().map(|n| n.sym).collect();
                        Some((dir_idx, DirectiveAction::Library(syms)))
                    }
                    DirectiveKind::Part { uri } => {
                        let s = string_lit_value(uri)?;
                        Some((
                            dir_idx,
                            DirectiveAction::Part {
                                uri: s,
                                augmentation: false,
                            },
                        ))
                    }
                    DirectiveKind::ImportAugment { uri } => {
                        let s = string_lit_value(uri)?;
                        Some((
                            dir_idx,
                            DirectiveAction::Part {
                                uri: s,
                                augmentation: true,
                            },
                        ))
                    }
                    DirectiveKind::Import {
                        uri,
                        configurations,
                        deferred,
                        prefix,
                        combinators,
                    } => {
                        let selected = select_conditional_uri(uri, configurations, sdk, interner)?;
                        Some((
                            dir_idx,
                            DirectiveAction::Import {
                                uri: selected,
                                prefix: prefix.map(|n| n.sym),
                                deferred: *deferred,
                                combinators: clone_combinators(combinators),
                                span: directive.span,
                            },
                        ))
                    }
                    DirectiveKind::Export {
                        uri,
                        configurations,
                        combinators,
                    } => {
                        let selected = select_conditional_uri(uri, configurations, sdk, interner)?;
                        Some((
                            dir_idx,
                            DirectiveAction::Export {
                                uri: selected,
                                combinators: clone_combinators(combinators),
                                span: directive.span,
                            },
                        ))
                    }
                    _ => None,
                })
                .collect();

            for (dir_idx, action) in actions {
                match action {
                    DirectiveAction::Library(syms) => {
                        if program.libraries[lib_id.0 as usize].name.is_none() && !syms.is_empty() {
                            program.libraries[lib_id.0 as usize].name = Some(syms);
                        }
                    }
                    DirectiveAction::Part { uri, augmentation } => {
                        if cached_libs.contains(&lib_id) {
                            // Parts already came from the cache, checked when building it.
                            continue;
                        }
                        let Some(base_path) = &unit_path else {
                            continue;
                        };
                        let (canonical_part, part_uri) = if !program.libraries[lib_id.0 as usize]
                            .is_sdk
                            && follows_the_analyzer(&unit_uri, &package_config)
                        {
                            let target =
                                analyzed_address_in(&uri, &unit_uri, base_path, &package_config);
                            let AddressTarget::File { path, package } = target else {
                                let unit = &program.units[unit_id.0 as usize];
                                let span = directive_uri_span(unit, dir_idx);
                                let d = Diagnostic::new(no_file_at(&uri), span);
                                diagnostics.push(d.at(base_path.to_string_lossy(), span));
                                continue;
                            };
                            let uri = package
                                .unwrap_or_else(|| canonical_file_uri(&path, &package_config));
                            (library_path(&uri, &package_config).unwrap_or(path), uri)
                        } else {
                            // `part 'package:p/x.dart'` (`diff_match_patch`): the URI is
                            // already absolute; the rest is relative to the library's.
                            let absolute = Some(package_address(&uri))
                                .filter(|u| u.starts_with("package:"))
                                .map(std::borrow::Cow::into_owned);
                            let by_uri = absolute
                                .or_else(|| resolve_relative_to_package(&unit_uri, &uri))
                                .and_then(|u| {
                                    let (u, file) = package_target(u, &package_config).ok()?;
                                    let file = match file {
                                        Some(file) => file,
                                        None => package_config.resolve_package_uri(&u).ok()?,
                                    };
                                    Some((file, u))
                                });
                            match by_uri {
                                Some(x) => x,
                                None => {
                                    let dir = base_path.parent().unwrap_or(Path::new("."));
                                    let p = file_of_directive(
                                        dir,
                                        &uri,
                                        package_config.libraries_by_uri,
                                    );
                                    let u = file_uri(&p, &package_config);
                                    (p, u)
                                }
                            }
                        };
                        let canonical_part = if program.libraries[lib_id.0 as usize].is_sdk {
                            canonical_part
                        } else {
                            recorded(sdk, canonical_part)
                        };
                        // A part that is already a unit of this library (a `part` of the file
                        // itself, or a cycle of nested parts) is not loaded again: the load would
                        // not end.
                        let already_in_library = program.libraries[lib_id.0 as usize]
                            .units
                            .iter()
                            .copied()
                            .find(|u| {
                                program.units[u.0 as usize]
                                    .path
                                    .as_deref()
                                    .is_some_and(|p| same_file(p, &canonical_part))
                            });
                        let written_in_program =
                            !augmentation && !program.libraries[lib_id.0 as usize].is_sdk;
                        let repeated = if !written_in_program {
                            None
                        } else if let Some(u) = already_in_library {
                            // The library's own file is not a part; any other unit is one already.
                            let own =
                                program.libraries[lib_id.0 as usize].units.first() == Some(&u);
                            let code = if own {
                                codes::compile_time_error::PART_OF_NON_PART
                            } else {
                                codes::compile_time_error::DUPLICATE_PART
                            };
                            Some((Some(code), part_uri.clone()))
                        } else {
                            let file = if package_config.libraries_by_uri {
                                PathBuf::from(&part_uri)
                            } else {
                                canonical_part.clone()
                            };
                            let other = part_files.insert(file, lib_id);
                            other.filter(|&l| l != lib_id).map(|_| {
                                (
                                    None,
                                    "A file can't be part of more than one library.".to_string(),
                                )
                            })
                        };
                        if let Some((code, text)) = repeated {
                            let unit = &program.units[unit_id.0 as usize];
                            let span = directive_uri_span(unit, dir_idx);
                            let mut d = match code {
                                Some(code) => Diagnostic::with_code(code, span, [text.as_str()]),
                                None => Diagnostic::new(text, span),
                            };
                            if code == Some(codes::compile_time_error::DUPLICATE_PART) {
                                for_the_analysis(&mut d, base_path);
                            }
                            diagnostics.push(d.at(base_path.to_string_lossy(), span));
                        }
                        if already_in_library.is_some() {
                            continue;
                        }
                        let of_library = program.libraries[lib_id.0 as usize].features;
                        let part_version = if program.libraries[lib_id.0 as usize].is_sdk {
                            Version::Sdk(platform)
                        } else {
                            Version::Part {
                                of_library,
                                config: &package_config,
                                current_version: sdk.current_version,
                            }
                        };

                        let role_ = if augmentation {
                            UnitRole::Augmentation
                        } else {
                            part_roles
                        };
                        let before = diagnostics.len();
                        let part_unit = load_unit(
                            &canonical_part,
                            &part_uri,
                            lib_id,
                            role_,
                            part_version,
                            interner,
                            &mut program,
                            &mut diagnostics,
                            read_substitute(sdk, &canonical_part)
                                .or_else(|| prefetch.take(&canonical_part)),
                            units.as_deref_mut(),
                            outline_only,
                        );

                        if part_unit.is_none() {
                            let u = &program.units[unit_id.0 as usize];
                            let span = directive_uri_span(u, dir_idx);
                            place(&mut diagnostics[before..], base_path, Some(span));
                        }
                        if let Some(p_uid) = part_unit {
                            let checked = diagnostics.len();
                            if augmentation {
                                verify_augment_library(
                                    &program,
                                    p_uid,
                                    unit_path.as_deref(),
                                    &mut diagnostics,
                                );
                            } else if let Some(mut d) = verify_part_of(
                                &program,
                                p_uid,
                                lib_id,
                                unit_id,
                                directive_uri_span(&program.units[unit_id.0 as usize], dir_idx),
                                &package_config,
                                sdk.only_own_parts,
                                interner,
                            ) {
                                if d.code != Some(codes::compile_time_error::PART_OF_NON_PART) {
                                    for_the_analysis(&mut d, base_path);
                                }
                                let span = d.span;
                                let d = d.at(base_path.to_string_lossy(), span);
                                if sdk.only_own_parts && written_in_program {
                                    // The errors of its text belong to the library that has it.
                                    diagnostics.truncate(before);
                                    diagnostics.push(d);
                                    program.units.truncate(p_uid.0 as usize);
                                    program.libraries[lib_id.0 as usize]
                                        .foreign_parts
                                        .push((canonical_part, part_uri));
                                    continue;
                                }
                                diagnostics.push(d);
                            }
                            place(&mut diagnostics[checked..], &canonical_part, None);
                            // The SDK stays in the usual discovery order (the same as the SDK cache's):
                            // there are no augmentations there.
                            let libr = &mut program.libraries[lib_id.0 as usize];
                            libr.unit_parents.insert(p_uid, unit_id);
                            if libr.is_sdk {
                                libr.units.push(p_uid);
                            } else {
                                libr.units.insert(unit_idx + included, p_uid);
                                included += 1;
                            }
                        }
                    }
                    DirectiveAction::Import {
                        uri,
                        prefix,
                        deferred,
                        combinators,
                        span,
                    } => {
                        let resolved = resolve_directive_target(
                            &uri,
                            &unit_uri,
                            unit_path.as_deref(),
                            sdk,
                            &package_config,
                        );

                        match resolved {
                            Ok((target_canonical_uri, _)) => {
                                let target_lib_id = get_or_create_library(
                                    &target_canonical_uri,
                                    platform,
                                    &mut program,
                                    &mut uri_to_library,
                                    &mut queue,
                                    &package_config,
                                );
                                program.libraries[lib_id.0 as usize].imports.push(Import {
                                    unit: unit_id,
                                    directive: dir_idx,
                                    library: target_lib_id,
                                    prefix,
                                    deferred,
                                    combinators,
                                });
                            }
                            Err(msg) => {
                                let mut d = Diagnostic::new(msg, span);
                                if let Some(path) = &unit_path {
                                    let u = &program.units[unit_id.0 as usize];
                                    d = d
                                        .at(path.to_string_lossy(), directive_uri_span(u, dir_idx));
                                }
                                diagnostics.push(d);
                            }
                        }
                    }
                    DirectiveAction::Export {
                        uri,
                        combinators,
                        span,
                    } => {
                        let resolved = resolve_directive_target(
                            &uri,
                            &unit_uri,
                            unit_path.as_deref(),
                            sdk,
                            &package_config,
                        );

                        match resolved {
                            Ok((target_canonical_uri, _)) => {
                                let target_lib_id = get_or_create_library(
                                    &target_canonical_uri,
                                    platform,
                                    &mut program,
                                    &mut uri_to_library,
                                    &mut queue,
                                    &package_config,
                                );
                                program.libraries[lib_id.0 as usize].exports.push(Export {
                                    unit: unit_id,
                                    directive: dir_idx,
                                    library: target_lib_id,
                                    combinators,
                                });
                            }
                            Err(msg) => {
                                let mut d = Diagnostic::new(msg, span);
                                if let Some(path) = &unit_path {
                                    let u = &program.units[unit_id.0 as usize];
                                    d = d
                                        .at(path.to_string_lossy(), directive_uri_span(u, dir_idx));
                                }
                                diagnostics.push(d);
                            }
                        }
                    }
                }
            }
        }
        // Parts loaded here were already counted in read/parse.
        program.times.directives += t_dir
            .elapsed()
            .saturating_sub(program.times.read - read_before)
            .saturating_sub(program.times.parse - parse_before);
    }

    place_missing(&program, &mut diagnostics, &missing);

    // 6. Builds the outline and namespaces and resolves supertypes
    match (frozen, onto) {
        (_, Some(at)) => {
            crate::frozen::lay_out_reloaded(&mut program, &at, previous.as_ref());
            outline::build_outline_from_reordered(
                &mut program,
                interner,
                &mut diagnostics,
                &at,
                reorder,
            );
        }
        (Some(f), None) => {
            let libraries = crate::frozen::lay_out(&mut program, &Default::default(), Some(f));
            outline::build_outline(&mut program, interner, &mut diagnostics);
            program.frozen = program.checkpoint_at(libraries);
        }
        (None, None) => outline::build_outline(&mut program, interner, &mut diagnostics),
    }

    (program, diagnostics)
}

/// Loads a program from an entry file and its SDK.
///
/// # Errors
/// Returns `Err(Vec<Diagnostic>)` with all the accumulated syntax, I/O or
/// directive resolution diagnostics.
pub fn load(
    entry: &Path,
    sdk: &SdkLayout,
    package_config_path: Option<&Path>,
    interner: &mut Interner,
) -> Result<Program, Vec<Diagnostic>> {
    let (program, diagnostics) = load_lenient(entry, sdk, package_config_path, interner);
    if diagnostics.is_empty() {
        Ok(program)
    } else {
        Err(diagnostics)
    }
}

// ---------------------------------------------------------------------------
// Resolution and loading helpers
// ---------------------------------------------------------------------------

/// Gives `diagnostics` their file ([`Diagnostic::place`]), at `span` or, without
/// it, at the range each one already has in that file.
fn place(diagnostics: &mut [Diagnostic], path: &Path, span: Option<Span>) {
    for d in diagnostics {
        if d.place.is_none() {
            let span = span.unwrap_or(d.span);
            let taken = std::mem::replace(d, Diagnostic::new(String::new(), span));
            *d = taken.at(path.to_string_lossy(), span);
        }
    }
}

/// The analysis takes from the load the errors whose message starts with the file and the
/// offset; the others (a file that is not a part) it finds by itself.
fn for_the_analysis(d: &mut Diagnostic, path: &Path) {
    d.message = format!("{}:{}: {}", path.display(), d.span.start, d.message);
}

/// The URI of directive `index` of `unit` (what the CFE marks when the file it
/// names cannot be read), or the whole directive.
fn directive_uri_span(unit: &Unit, index: usize) -> Span {
    let d = &unit.unit.directives[index];
    match &d.kind {
        DirectiveKind::Import { uri, .. }
        | DirectiveKind::Export { uri, .. }
        | DirectiveKind::Part { uri }
        | DirectiveKind::ImportAugment { uri } => uri.span,
        _ => d.span,
    }
}

/// Places each diagnostic of `missing` (a library that could not be read) at
/// the first directive that imports or exports the library.
fn place_missing(
    program: &Program,
    diagnostics: &mut [Diagnostic],
    missing: &[(usize, LibraryId)],
) {
    for &(i, library) in missing {
        let asked = program.libraries.iter().find_map(|l| {
            let import = l.imports.iter().find(|i| i.library == library);
            let export = l.exports.iter().find(|e| e.library == library);
            import
                .map(|i| (i.unit, i.directive))
                .or(export.map(|e| (e.unit, e.directive)))
        });
        if let Some((unit, directive)) = asked {
            let u = program.unit(unit);
            if let Some(path) = &u.path {
                place(
                    &mut diagnostics[i..=i],
                    path,
                    Some(directive_uri_span(u, directive)),
                );
            }
        }
    }
}

/// Source and tokens of a file already read and lexed.
type ReadFile = std::io::Result<(
    String,
    Result<Vec<dartforge_frontend::token::Token>, Diagnostic>,
    Origin,
)>;

/// Where the text of a [`ReadFile`] comes from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    /// The file the unit is named by.
    Disk,
    /// The memory (an open document, a generated file) or an SDK substitute:
    /// the content of the file, if there is one, is another.
    Elsewhere,
}

/// Files of one queue wave, read and lexed in parallel.
#[derive(Default)]
struct Prefetch {
    ready: HashMap<PathBuf, ReadFile>,
    /// Current generation: sources from here never come from the disk.
    generated_sources: Option<std::sync::Arc<crate::generated::Generation>>,
    /// What the load does not see ([`PackageConfig::hidden`]): read as a
    /// nonexistent file.
    hidden: Option<std::sync::Arc<std::collections::HashSet<PathBuf>>>,
}

impl Prefetch {
    fn empty(&self) -> bool {
        self.ready.is_empty()
    }

    fn take(&mut self, path: &Path) -> Option<ReadFile> {
        if let Some(f) = self.generated_sources.as_ref().and_then(|g| g.get(path)) {
            let source = f.content.to_string();
            let tokens = dartforge_frontend::lexer::lex(&source);
            return Some(Ok((source, tokens, Origin::Elsewhere)));
        }
        self.ready.remove(path)
    }

    /// Reads and lexes `paths` with up to 8 threads (`std::thread::scope`);
    /// a few files stay on the current thread, since the cost of creating
    /// threads does not pay off.
    fn load_(&mut self, paths: Vec<PathBuf>) {
        // What the generation has in memory is not read from the disk.
        let paths: Vec<PathBuf> = match &self.generated_sources {
            Some(g) => paths.into_iter().filter(|p| !g.contains(p)).collect(),
            None => paths,
        };
        let (hidden, paths): (Vec<PathBuf>, Vec<PathBuf>) = paths.into_iter().partition(|p| {
            self.hidden
                .as_ref()
                .is_some_and(|o| o.contains(&crate::generated::key(p)))
        });
        for p in hidden {
            self.ready
                .insert(p, Err(std::io::ErrorKind::NotFound.into()));
        }
        let read = |p: &Path| -> ReadFile {
            let s = std::fs::read_to_string(p)?;
            let t = dartforge_frontend::lexer::lex(&s);
            Ok((s, t, Origin::Disk))
        };
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .min(8);
        if paths.len() < 4 || threads < 2 {
            for p in paths {
                let l = read(&p);
                self.ready.insert(p, l);
            }
            return;
        }
        let next_index = std::sync::atomic::AtomicUsize::new(0);
        let results: Vec<Vec<(PathBuf, ReadFile)>> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..threads)
                .map(|_| {
                    s.spawn(|| {
                        let mut mine = Vec::new();
                        loop {
                            let i = next_index.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(p) = paths.get(i) else { break };
                            let l = read(p);
                            mine.push((p.clone(), l));
                        }
                        mine
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap_or_default())
                .collect()
        });
        for batch in results {
            for (p, l) in batch {
                self.ready.insert(p, l);
            }
        }
    }
}

/// The text of an SDK file the overlay swaps
/// (`SdkLayout::load_with_overlay`): read from the substitute, with the
/// original's logical path — that is what makes a `part` of it resolve next
/// to the original. `None` when there is no swap (reading follows the normal
/// path).
fn read_substitute(sdk: &SdkLayout, path: &Path) -> Option<ReadFile> {
    let new_ = sdk.replacement(path)?;
    Some(std::fs::read_to_string(new_).map(|s| {
        let t = dartforge_frontend::lexer::lex(&s);
        (s, t, Origin::Elsewhere)
    }))
}

/// Path of the main file of a `package:` or `file:` library.
fn library_path(lib_uri: &str, package_config: &PackageConfig) -> Option<PathBuf> {
    if let Some(path) = lib_uri.strip_prefix("package:") {
        if package_config.libraries_by_uri {
            return package_config.resolve_package_uri(lib_uri).ok();
        }
        // The address of a library of the analysis has the path as it is on the disk.
        let (name, path) = path.split_once('/')?;
        package_config.file_in_package(name, path)
    } else if let Ok(url) = Url::parse(lib_uri) {
        let p = url.to_file_path().ok()?;
        // `file:` without a file in place: the `build_runner` generated file, if
        // any.
        if package_config.generated_root.is_some()
            && !crate::fs_cache::is_file(&p)
            && !package_config
                .generated_sources
                .as_ref()
                .is_some_and(|g| g.contains(&p))
        {
            if let Some(generated) = package_config.generated_in_place_of(&p) {
                return Some(generated);
            }
        }
        Some(p)
    } else {
        Some(PathBuf::from(lib_uri))
    }
}

/// Resolves `.` and `..` without touching the file system (Dart's
/// `Uri.resolve` is lexical; `canonicalize` cost a system call per
/// directive).
pub(crate) fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                // The folder above the root is the root.
                if !out.pop() && !out.has_root() {
                    out.push("..");
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// `uri` is an absolute `file:` address (`file:///p/a.dart`).
fn names_a_file(uri: &str) -> bool {
    uri.get(..5)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("file:"))
}

/// The error of an address that no file can have.
pub(crate) fn no_file_at(uri: &str) -> String {
    format!("no file has the address '{uri}'")
}

/// Does the address `uri` have a scheme? A `:` after the first `/`, `?` or `#` is text
/// of the path, the query or the fragment.
///
/// ```
/// use dartforge_elements::load::has_scheme;
/// assert!(has_scheme("dart:core") && has_scheme("x:y.dart"));
/// assert!(!has_scheme("./x:y.dart") && !has_scheme("a.dart?x:y") && !has_scheme("a.dart#x:y"));
/// ```
pub fn has_scheme(uri: &str) -> bool {
    uri.find([':', '/', '?', '#'])
        .is_some_and(|at| uri[at..].starts_with(':'))
}

/// An address without its query and fragment, and these two with their marks.
pub(crate) fn split_tail(uri: &str) -> (&str, &str) {
    uri.split_at(uri.find(['?', '#']).unwrap_or(uri.len()))
}

/// [`file_of_uri`] for a directive. An empty query or fragment (`a.dart?`) is none.
/// With `by_uri` (a compilation), no file has an address with a query or with a `/`
/// at the end, as in the official compiler; without it, `a.dart?q` and `a.dart/` are
/// `a.dart`, as in `dart analyze`. A fragment never names a file.
pub fn file_of_directive(dir: &Path, uri: &str, by_uri: bool) -> PathBuf {
    let (path, tail) = split_tail(uri);
    let (query, fragment) = tail.split_once('#').unwrap_or((tail, ""));
    let plain = fragment.is_empty() && (query.len() < 2 || !by_uri);
    let file = file_of_uri(dir, if plain { path } else { uri });
    if by_uri && path.ends_with('/') {
        file.join("")
    } else {
        file
    }
}

/// `uri` as `Uri.parse` writes it when it is a `package:` or `dart:` address, in any
/// case of letters: the scheme in lower case, the escapes of plain characters replaced
/// (`%70` is `p`) and the `.` and `..` resolved from the start, where the name
/// of the package is a folder like the others. Another address stays as it is.
///
/// ```
/// use dartforge_elements::load::package_address;
/// assert_eq!(package_address("Package:%70/src/../a.dart"), "package:p/a.dart");
/// assert_eq!(package_address("package:p/../lib/a.dart"), "package:/lib/a.dart");
/// assert_eq!(package_address("package:p/a%20b%2fc.dart"), "package:p/a%20b%2Fc.dart");
/// assert_eq!(package_address("Dart:%6Dath"), "dart:math");
/// assert_eq!(package_address("../a.dart"), "../a.dart");
/// ```
pub fn package_address(uri: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    let parts = ["package:", "dart:"].into_iter().find_map(|name| {
        let (scheme, path) = uri.split_at_checked(name.len())?;
        scheme
            .eq_ignore_ascii_case(name)
            .then_some((name, scheme, path))
    });
    let Some((name, scheme, path)) = parts else {
        return Cow::Borrowed(uri);
    };
    let dots = |path: &str| path.split('/').any(|s| matches!(s, "." | ".."));
    if scheme == name && !path.contains('%') && !dots(path) {
        return Cow::Borrowed(uri);
    }
    let (path, rest) = split_tail(path);
    let plain = crate::address::plain_escapes(path);
    let plain = crate::address::without_dots(&plain);
    Cow::Owned(format!("{name}{plain}{rest}"))
}

/// The file that `uri`, a relative address or a `file:` one, names in a
/// directive of a file of the directory `dir`, as `Uri.resolve` finds it,
/// without a look at the disk: `%20` is a space. An address that no file can
/// have (a host, a query) stays as it is written, and the read fails.
///
/// ```
/// use dartforge_elements::load::file_of_uri;
/// use std::path::Path;
/// let dir = Path::new("/p/lib");
/// assert_eq!(file_of_uri(dir, "../a.dart"), Path::new("/p/a.dart"));
/// assert_eq!(file_of_uri(dir, "a%20b.dart"), dir.join("a b.dart"));
/// assert_eq!(file_of_uri(Path::new("lib"), "../a%20b.dart"), Path::new("a b.dart"));
/// assert_eq!(file_of_uri(dir, "a%20b.dart?c"), dir.join("a%20b.dart?c"));
/// # #[cfg(unix)]
/// assert_eq!(file_of_uri(dir, "file:///q/./a.dart"), Path::new("/q/a.dart"));
/// ```
pub fn file_of_uri(dir: &Path, uri: &str) -> PathBuf {
    let path = if names_a_file(uri) {
        Url::parse(uri)
            .ok()
            .filter(|url| url.query().is_none() && url.fragment().is_none())
            .and_then(|url| url.to_file_path().ok())
    } else {
        unescaped(uri).map(|relative| dir.join(relative))
    };
    normalize(&path.unwrap_or_else(|| dir.join(uri)))
}

/// The path that the relative address `uri` writes with escapes. It does not
/// depend on the directory, which may be a relative one, or one without a
/// drive on Windows. `None` without escapes, and when no file can have the
/// address: a scheme, a host, a query, a fragment or escapes that are not UTF-8.
fn unescaped(uri: &str) -> Option<String> {
    if !uri.contains('%')
        || uri.contains(['?', '#'])
        || uri.starts_with("//")
        || Url::parse(uri).is_ok()
    {
        return None;
    }
    let path = percent_encoding::percent_decode_str(uri)
        .decode_utf8()
        .ok()?;
    Some(path.into_owned())
}

/// Where a unit's language version comes from (`docs/VERSOES-LINGUAGEM.md`
/// §2). Resolved once per unit, before parsing, from the source already read
/// (the marker) and the `package_config`.
#[derive(Clone, Copy)]
enum Version<'c> {
    /// SDK library, patch or part: the version of the SDK (D1,
    /// [`SdkLayout::platform_features`]).
    Sdk(LibraryFeatures),
    /// Main unit of a user or package library.
    Library {
        config: &'c PackageConfig,
        current_version: LanguageVersion,
        experiments: &'c [Feature],
    },
    /// Part: parsed with the library's features; the part's own version (marker
    /// or package) must be the same, otherwise it is an error
    /// (`LanguageVersionMismatchInPart`).
    Part {
        of_library: LibraryFeatures,
        config: &'c PackageConfig,
        current_version: LanguageVersion,
    },
}

/// The features of a unit and the diagnostics of the version choice.
fn unit_features(
    source: &str,
    uri: &str,
    path: &Path,
    version: Version<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> LibraryFeatures {
    match version {
        Version::Sdk(features) => features,
        Version::Library {
            config,
            current_version,
            experiments,
        } => {
            let (default_version, marker) =
                own_version(source, uri, path, config, current_version, diagnostics);
            LibraryFeatures::for_library(
                marker.map(|m| m.0),
                default_version,
                current_version,
                experiments,
            )
        }
        Version::Part {
            of_library,
            config,
            current_version,
        } => {
            let (default_version, marker) =
                own_version(source, uri, path, config, current_version, diagnostics);
            let own = marker.map_or(default_version, |m| m.0);
            if own != of_library.version() {
                let span = marker.map_or(Span { start: 0, end: 0 }, |m| m.1);
                diagnostics.push(Diagnostic::new(
                    format!(
                        "{}:{}: the part is at language version {own}, but its library is at {}: a part must have the version of its library",
                        path.display(),
                        span.start,
                        of_library.version()
                    ),
                    span,
                ));
            }
            of_library
        }
    }
}

/// The unit's default version (the package's, or the current one outside a
/// package) and the valid `// @dart = x.y` marker, with its range. A marker
/// above the current version or below 2.12 is an error and is left out, as
/// in the CFE (`LanguageVersionTooHighExplicit`/`TooLowExplicit`).
fn own_version(
    source: &str,
    uri: &str,
    path: &Path,
    config: &PackageConfig,
    current_version: LanguageVersion,
    diagnostics: &mut Vec<Diagnostic>,
) -> (LanguageVersion, Option<(LanguageVersion, Span)>) {
    // The path and offset in front of the message, like the parser's
    // diagnostics; the code (when the analyzer has one) stays in the
    // diagnostic.
    let prefix = |span: Span| format!("{}:{}: ", path.display(), span.start);
    let mut error_code = |mut d: Diagnostic| {
        d.message = format!("{}{}", prefix(d.span), d.message);
        diagnostics.push(d);
    };
    let zero = Span { start: 0, end: 0 };
    let default_version = match config.library_package(uri, Some(path)) {
        Some(p) => {
            let name = &p.name;
            let text = p.language_version_text.as_deref().unwrap_or("");
            // `dart analyze` does not tell.
            let problem = match p.language_version {
                _ if !config.libraries_by_uri => None,
                None if p.language_version_text.is_some() => Some((
                    format!(
                        "The languageVersion '{text}' of package '{name}' in package_config.json isn't a valid x.y version."
                    ),
                    current_version,
                )),
                Some(v) if v > current_version => Some((
                    format!(
                        "The package '{name}' has language version {text}, greater than the latest known language version: {current_version}."
                    ),
                    current_version,
                )),
                Some(v) if v < LanguageVersion::MINIMUM => Some((
                    format!(
                        "The package '{name}' has language version {text}, lower than the lowest supported language version: {}.",
                        LanguageVersion::MINIMUM
                    ),
                    LanguageVersion::MINIMUM,
                )),
                _ => None,
            };
            match problem {
                Some((message, version)) => {
                    error_code(Diagnostic::new(message, zero));
                    version
                }
                None => p
                    .language_version
                    .map_or(current_version, |v| v.min(current_version)),
            }
        }
        None => current_version,
    };
    let marker = dartforge_frontend::features::version_marker(source).and_then(|(v, span)| {
        if v > current_version {
            // WarningCode.INVALID_LANGUAGE_VERSION_OVERRIDE_GREATER.
            let (greater, lesser) = (
                current_version.major.to_string(),
                current_version.minor.to_string(),
            );
            error_code(Diagnostic::with_code(
                codes::warning::INVALID_LANGUAGE_VERSION_OVERRIDE_GREATER,
                span,
                [greater.as_str(), lesser.as_str()],
            ));
            None
        } else if v < LanguageVersion::MINIMUM {
            // CompileTimeErrorCode.ILLEGAL_LANGUAGE_VERSION_OVERRIDE.
            let minimum = format!(">={}.0", LanguageVersion::MINIMUM);
            error_code(Diagnostic::with_code(
                codes::compile_time_error::ILLEGAL_LANGUAGE_VERSION_OVERRIDE,
                span,
                [minimum.as_str()],
            ));
            None
        } else {
            Some((v, span))
        }
    });
    (default_version, marker)
}

#[allow(clippy::too_many_arguments)]
fn load_unit(
    path: &Path,
    uri: &str,
    lib_id: LibraryId,
    role: UnitRole,
    version: Version<'_>,
    interner: &mut Interner,
    program: &mut Program,
    diagnostics: &mut Vec<Diagnostic>,
    read_file: Option<ReadFile>,
    units: Option<&mut crate::unit_cache::AnalyzedUnitCache>,
    outline_only: Option<OutlineOnly<'_>>,
) -> Option<UnitId> {
    // Resident session: an already analyzed unit comes straight in (what
    // changed was already invalidated by the cache's owner; the load does not
    // consult the disk for that). The version is recomputed from the stored
    // source (the marker) and the current `package_config`: if the package's
    // `languageVersion` changed, the unit is analyzed again.
    let mut units = units;
    if let Some(cache) = units.as_deref_mut() {
        let removed = cache.take(path);
        if let Some(mut u) = removed {
            let mut version_diags = Vec::new();
            let features = unit_features(&u.source, uri, path, version, &mut version_diags);
            let ok = crate::unit_cache::serve(&u, uri, role) && u.features == features;
            if ok {
                place(&mut version_diags, path, None);
                diagnostics.extend(version_diags);
                if role == UnitRole::Library {
                    program.libraries[lib_id.0 as usize].features = features;
                }
                u.library = lib_id;
                let unit_id = UnitId(program.units.len() as u32);
                program.units.push(u);
                program.times.reused_units += 1;
                return Some(unit_id);
            }
        }
    }
    let t = std::time::Instant::now();
    let read_file = match read_file {
        Some(l) => l,
        None => std::fs::read_to_string(path).map(|s| {
            let t = dartforge_frontend::lexer::lex(&s);
            (s, t, Origin::Disk)
        }),
    };
    let (source, tokens, origin) = match read_file {
        Ok(x) => x,
        Err(e) => {
            diagnostics.push(Diagnostic::new(
                format!("could not read {}: {e}", path.display()),
                Span { start: 0, end: 0 },
            ));
            if let Some(cache) = units {
                cache.annotate_marker(path, None);
            }
            return None;
        }
    };
    program.times.read += t.elapsed();
    program.times.files_read += 1;
    program.times.bytes_read += source.len();
    // A single `stat` per file read, so the session knows when it changes.
    if let Some(cache) = units {
        cache.annotate_marker(path, (origin == Origin::Disk).then_some(source.as_str()));
    }

    let before = diagnostics.len();
    let features = unit_features(&source, uri, path, version, diagnostics);
    if role == UnitRole::Library {
        program.libraries[lib_id.0 as usize].features = features;
    }
    let t = std::time::Instant::now();
    let parsed = if outline_only.is_some_and(|f| f(path, &source)) {
        dartforge_frontend::parser::parse_lexed_outline(&source, tokens, interner, features)
    } else {
        dartforge_frontend::parser::parse_lexed_with(&source, tokens, interner, features)
    };
    program.times.parse += t.elapsed();
    for mut d in parsed.diagnostics {
        d.message = format!("{}:{}: {}", path.display(), d.span.start, d.message);
        diagnostics.push(d);
    }
    place(&mut diagnostics[before..], path, None);

    let unit_id = UnitId(program.units.len() as u32);
    program.units.push(Unit {
        uri: uri.to_string(),
        path: Some(path.to_path_buf()),
        source,
        ast: parsed.ast,
        unit: parsed.unit,
        library: lib_id,
        role,
        features,
        skipped: parsed.skipped,
        reference: parsed.reference,
    });

    Some(unit_id)
}

/// The path a unit records: [`SdkLayout::disk_names`].
fn recorded(sdk: &SdkLayout, path: PathBuf) -> PathBuf {
    if sdk.disk_names {
        match crate::file_name::on_disk(&path) {
            std::borrow::Cow::Borrowed(_) => path,
            std::borrow::Cow::Owned(listed) => listed,
        }
    } else {
        path
    }
}

/// Two normalized paths of one file, whichever spelling each one has.
fn same_file(a: &Path, b: &Path) -> bool {
    a == b
        || (!(a.as_os_str().is_ascii() || b.as_os_str().is_ascii())
            && crate::file_name::on_disk(a) == crate::file_name::on_disk(b))
}

/// The URI of a library outside ASCII by the name the disk lists for its
/// file, when the directive spells it otherwise.
fn uri_on_disk(uri: &str, package_config: &PackageConfig) -> Option<String> {
    if !crate::file_name::SPELLINGS_ARE_ONE_FILE
        || (uri.is_ascii() && !uri.contains('%'))
        || uri.starts_with("dart:")
    {
        return None;
    }
    let path = normalize(&library_path(uri, package_config)?);
    match crate::file_name::on_disk(&path) {
        std::borrow::Cow::Borrowed(_) => None,
        std::borrow::Cow::Owned(listed) if uri.starts_with("package:") => {
            Some(named_file_uri(uri, &listed, package_config))
        }
        std::borrow::Cow::Owned(listed) => Some(file_uri(&listed, package_config)),
    }
}

fn get_or_create_library(
    canonical_uri: &str,
    platform: LibraryFeatures,
    program: &mut Program,
    uri_to_library: &mut HashMap<String, LibraryId>,
    queue: &mut VecDeque<LibraryId>,
    package_config: &PackageConfig,
) -> LibraryId {
    if let Some(&existing) = uri_to_library.get(canonical_uri) {
        return existing;
    }
    // One file is one library, under the URI that asked for it first.
    let listed = uri_on_disk(canonical_uri, package_config);
    if let Some(&existing) = listed.as_ref().and_then(|u| uri_to_library.get(u)) {
        uri_to_library.insert(canonical_uri.to_string(), existing);
        existing
    } else {
        let lib_id = LibraryId(program.libraries.len() as u32);
        let is_sdk = canonical_uri.starts_with("dart:");
        program.libraries.push(Library {
            uri: canonical_uri.to_string(),
            name: None,
            units: Vec::new(),
            imports: Vec::new(),
            exports: Vec::new(),
            declared: HashMap::new(),
            exported: HashMap::new(),
            scope: HashMap::new(),
            prefixes: HashMap::new(),
            unit_parents: HashMap::new(),
            foreign_parts: Vec::new(),
            representative: Default::default(),
            group_owner: Default::default(),
            unit_scopes: HashMap::new(),
            is_sdk,
            features: if is_sdk {
                platform
            } else {
                LibraryFeatures::current()
            },
        });
        uri_to_library.insert(canonical_uri.to_string(), lib_id);
        if let Some(listed) = listed {
            uri_to_library.insert(listed, lib_id);
        }
        queue.push_back(lib_id);
        lib_id
    }
}

/// Canonical URI of a path **already canonicalized** by the caller:
/// `package:x/y.dart` when it is inside a package's `packageUri` or the
/// `build_runner` generated files
/// (`<project>/.dart_tool/build/generated/<package>/lib/<rel>`), otherwise
/// `file:///…`.
///
/// Does not call `canonicalize`: the package directories and the generated
/// root come ready from [`PackageConfig`] (canonicalized once at load time)
/// and the path arrives canonical (entry, part or relative import, each one
/// canonicalized once by whoever discovered it).
pub(crate) fn canonical_file_uri(canonical: &Path, package_config: &PackageConfig) -> String {
    // On Windows `canonicalize` returns `\?\C:\…`; the package directories are
    // without the prefix, so the path is too.
    let canonical = crate::config::without_verbatim(canonical.to_path_buf());
    if let Some(gen_root) = &package_config.generated_root {
        if let Ok(rel) = canonical.strip_prefix(gen_root) {
            let parts: Vec<String> = rel
                .iter()
                .map(|c| c.to_string_lossy().into_owned())
                .collect();
            if parts.len() >= 3 && parts[1] == "lib" {
                return format!("package:{}/{}", parts[0], parts[2..].join("/"));
            }
        }
    }
    if let Some((name, rel)) = package_config.package_of_file(&canonical) {
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        return format!("package:{name}/{rel_str}");
    }
    plain_file_uri(&canonical)
}

/// [`canonical_file_uri`] of the file at the address `uri`, which stays in the package that
/// `uri` names, also when the folder is in the public directory of another one.
fn named_file_uri(uri: &str, file: &Path, package_config: &PackageConfig) -> String {
    let name = uri
        .strip_prefix("package:")
        .and_then(|p| p.split('/').next());
    name.and_then(|name| package_config.address_in(name, file))
        .unwrap_or_else(|| canonical_file_uri(file, package_config))
}

/// [`canonical_file_uri`] of a program. A compilation has the package of the text of its
/// path, unless `build_runner` generated the file.
fn entry_uri(canonical: &Path, package_config: &PackageConfig) -> String {
    let generated = package_config.generated_root.as_ref();
    let generated = generated.is_some_and(|root| canonical.starts_with(root));
    if generated || !package_config.libraries_by_uri {
        return canonical_file_uri(canonical, package_config);
    }
    match package_config.entry_address(canonical) {
        Ok(address) => address,
        Err(true) => plain_file_uri(canonical),
        // The program and the packages are behind different links.
        Err(false) => canonical_file_uri(canonical, package_config),
    }
}

/// `file:///…`, whatever package the file is in.
fn plain_file_uri(path: &Path) -> String {
    Url::from_file_path(path)
        .map(|u| u.to_string())
        .unwrap_or_else(|_| path.to_string_lossy().to_string())
}

/// The URI of the library or part at `canonical`, asked for by its path, not by
/// a `package:` URI ([`SdkLayout::libraries_by_uri`]).
fn file_uri(canonical: &Path, package_config: &PackageConfig) -> String {
    if package_config.libraries_by_uri {
        plain_file_uri(&crate::config::without_verbatim(canonical.to_path_buf()))
    } else {
        canonical_file_uri(canonical, package_config)
    }
}

/// Resolves `rel` (without a scheme) against `base` (`package:x/a/b.dart`)
/// with text only, like `Uri.resolve`: `..` stops at the package's root (`../b.dart`
/// in `package:x/a.dart` is `package:x/b.dart`), so that no path reaches a file
/// outside `lib/`. `None` if `rel` has a scheme.
pub fn resolve_relative_to_package(base: &str, rel: &str) -> Option<String> {
    let (rel, tail) = split_tail(rel);
    if has_scheme(rel) || rel.starts_with("//") {
        return None;
    }
    let body_node = base.strip_prefix("package:")?;
    if rel.is_empty() {
        return Some(format!("{}{tail}", split_tail(base).0));
    }
    let (package, rest) = body_node.split_once('/')?;
    let mut segs: Vec<&str> = rest.split('/').collect();
    segs.pop(); // the base file
    // `/x.dart` in a `package:` library: the package root (the VM and the
    // 3.6.2 analyzer resolve `package:p/src/a.dart` + `/x.dart` as
    // `package:p/x.dart`; checked with `dart run` and `dart analyze`).
    if rel.starts_with('/') {
        segs.clear();
    }
    for s in rel.split('/') {
        match s {
            "" | "." => {}
            ".." => {
                segs.pop();
            }
            s => segs.push(s),
        }
    }
    let mut out = String::with_capacity(base.len() + rel.len());
    out.push_str("package:");
    out.push_str(package);
    for s in segs {
        out.push('/');
        out.push_str(s);
    }
    // `a.dart/` asks for a folder.
    if rel.ends_with('/') {
        out.push('/');
    }
    out.push_str(tail);
    Some(out)
}

/// Does a directive of the library or part `uri` have the addresses of `dart analyze`
/// ([`crate::address::analyzed_address`])? A compilation follows the CFE, and the SDK has
/// its own layout.
fn follows_the_analyzer(uri: &str, package_config: &PackageConfig) -> bool {
    !package_config.libraries_by_uri && !uri.starts_with("dart:")
}

/// The library that `uri` names there, when a look at the text is enough, as it is for
/// almost every import of a package: the path of the file is then computed once, when the
/// library leaves the queue.
fn common_address(uri: &str, base_uri: &str, package_config: &PackageConfig) -> Option<String> {
    let in_package = uri.strip_prefix("package:");
    let path = in_package.unwrap_or(uri);
    let folder = |s: &str| matches!(s, "." | "..");
    if !is_plain(path, "/")
        || path.split('/').any(str::is_empty)
        || path.rsplit('/').next().is_some_and(folder)
        || base_uri.contains(['%', '?', '#'])
    {
        return None;
    }
    let Some(path) = in_package else {
        return resolve_relative_to_package(base_uri, uri);
    };
    let (name, _) = path.split_once('/')?;
    (package_config.packages.contains_key(name) && !path.split('/').any(folder))
        .then(|| uri.to_string())
}

/// The library or part at the `package:` address `uri`, with the file when it is known.
/// Only the package is checked, and the path is computed once, when the library leaves
/// the queue ([`library_path`]), unless the address has another spelling (`%20`, and in
/// the analysis `a.dart?q`), which has to give the same library.
fn package_target(
    uri: String,
    package_config: &PackageConfig,
) -> Result<(String, Option<PathBuf>), String> {
    let path = uri.strip_prefix("package:").unwrap_or(&uri);
    let odd = path.contains(['?', '#']) || path.starts_with('/') || path.ends_with('/');
    let name = path.split('/').next().unwrap_or("");
    if odd || !package_config.packages.contains_key(name) {
        let file = package_config.resolve_package_uri(&uri)?;
        let uri = if odd && !package_config.libraries_by_uri {
            canonical_file_uri(&file, package_config)
        } else {
            uri
        };
        return Ok((uri, Some(file)));
    }
    if uri.contains('%')
        && let Ok(file) = package_config.resolve_package_uri(&uri)
    {
        return Ok((named_file_uri(&uri, &file, package_config), Some(file)));
    }
    Ok((uri, None))
}

fn resolve_directive_target(
    uri_str: &str,
    base_uri: &str,
    base_path: Option<&Path>,
    sdk: &SdkLayout,
    package_config: &PackageConfig,
) -> Result<(String, Option<PathBuf>), String> {
    // `import '' as self;` (`sqlite3`'s generated `native.dart`): the empty URI,
    // resolved against the library's, is the library itself (RFC 3986 §5.2: an
    // empty reference = the base). Joined to the directory, it gave "could not
    // read …/generated: Is a directory".
    if uri_str.is_empty() {
        return Ok((base_uri.to_string(), base_path.map(Path::to_path_buf)));
    }
    let written = uri_str;
    let uri_str = &*package_address(uri_str);
    if let Some(sdk_name) = uri_str.strip_prefix("dart:") {
        // `dart:math/`: a library for `dart analyze`, none for the compilation.
        let sdk_name = match sdk_name.strip_suffix('/') {
            Some(name) if !package_config.libraries_by_uri => name,
            _ => sdk_name,
        };
        // Check access before availability, as the CFE does on the VM.
        if sdk.refuses_private_imports
            && sdk_name.starts_with('_')
            && !sdk.private_library_access().allows(base_uri)
        {
            return Err("Can't access platform private library.".to_string());
        }
        if let Some(message) = sdk.user_import_errors.get(sdk_name)
            && !base_uri.starts_with("dart:")
        {
            return Err(message.clone());
        }
        if (sdk.library(sdk_name)).is_some_and(|l| l.importable || base_uri.starts_with("dart:")) {
            Ok((format!("dart:{sdk_name}"), None))
        } else {
            // Like the CFE: a library of another platform (`dart:js_interop` on native,
            // `dart:io` without the VM layout) is a compile error.
            Err(format!(
                "the Dart library 'dart:{sdk_name}' is not available on this platform"
            ))
        }
    } else if let Some(file) = base_path
        && follows_the_analyzer(base_uri, package_config)
    {
        if let Some(uri) = common_address(written, base_uri, package_config) {
            return Ok((uri, None));
        }
        match analyzed_address_in(written, base_uri, file, package_config) {
            AddressTarget::File { path, package } => {
                let uri = package.unwrap_or_else(|| canonical_file_uri(&path, package_config));
                Ok((uri, None))
            }
            AddressTarget::Invalid | AddressTarget::NoFile => Err(no_file_at(written)),
        }
    } else if uri_str.starts_with("package:") {
        package_target(uri_str.to_string(), package_config)
    } else if let Some(uri) = resolve_relative_to_package(base_uri, uri_str) {
        package_target(uri, package_config)
    } else {
        // Relative to the base file. If the base is in a package (real or
        // generated), resolves through the `package:` URI so that generated and
        // original files find each other.
        if let Some(bp) = base_path
            && !names_a_file(uri_str)
            && !package_config.libraries_by_uri
        {
            let base_uri = canonical_file_uri(bp, package_config);
            if let Some(rest) = base_uri.strip_prefix("package:") {
                // `package:` is not hierarchical for `url`: joined by hand.
                let mut segs: Vec<&str> = rest.split('/').collect();
                segs.pop();
                for part in split_tail(uri_str).0.split('/') {
                    match part {
                        "." | "" => {}
                        ".." => {
                            segs.pop();
                        }
                        p => segs.push(p),
                    }
                }
                if segs.len() >= 2 {
                    let joined = format!("package:{}", segs.join("/"));
                    if let Ok(file_path) = package_config.resolve_package_uri(&joined) {
                        if crate::fs_cache::is_file(&file_path) {
                            return Ok((joined, Some(file_path)));
                        }
                    }
                }
            }
        }
        // A `build_runner` generated file resolves relative imports from its
        // original place (`test/x.template.dart` imports `x.dart` from `test/`).
        let origin = base_path.and_then(|p| package_config.generated_origin(p));
        let base = origin
            .as_deref()
            .or(base_path)
            .and_then(|p| p.parent())
            .unwrap_or(Path::new("."));
        // Lexical, like `Uri.resolve`; a nonexistent file fails when read.
        let by_uri = package_config.libraries_by_uri;
        if by_uri && split_tail(uri_str).0.ends_with('/') {
            return Err(no_file_at(uri_str));
        }
        let canonical = file_of_directive(base, uri_str, by_uri);
        let canonical_uri = file_uri(&canonical, package_config);
        // Outside `lib/` (`test/`, `web/`), the `build_runner` generated file takes
        // the place of the missing file, with the place's URI.
        if !crate::fs_cache::is_file(&canonical)
            && !package_config
                .generated_sources
                .as_ref()
                .is_some_and(|g| g.contains(&canonical))
        {
            if let Some(generated) = package_config.generated_in_place_of(&canonical) {
                return Ok((canonical_uri, Some(generated)));
            }
        }
        Ok((canonical_uri, Some(canonical)))
    }
}

fn select_conditional_uri(
    primary: &ast::StringLit,
    configurations: &[ast::Configuration],
    sdk: &SdkLayout,
    interner: &Interner,
) -> Option<String> {
    for config in configurations {
        if evaluate_configuration(config, sdk, interner) {
            return string_lit_value(&config.uri);
        }
    }
    string_lit_value(primary)
}

fn evaluate_configuration(
    config: &ast::Configuration,
    sdk: &SdkLayout,
    interner: &Interner,
) -> bool {
    if let Some(variables) = &sdk.conditional_import_variables {
        let name = config
            .test
            .iter()
            .map(|part| interner.resolve(part.sym))
            .collect::<Vec<_>>()
            .join(".");
        let Some(value) = variables.get(&name) else {
            return false;
        };
        let expected = match &config.value {
            Some(literal) => {
                let Some(value) = string_lit_value(literal) else {
                    return false;
                };
                value
            }
            None => "true".to_string(),
        };
        return *value == expected;
    }
    // Evaluates expressions like: dart.library.io == 'true' or dart.library.io
    if config.test.len() == 3
        && interner.resolve(config.test[0].sym) == "dart"
        && interner.resolve(config.test[1].sym) == "library"
    {
        let lib_name = interner.resolve(config.test[2].sym);
        let supported = sdk.library(lib_name).is_some_and(|l| l.supported);
        // Unsupported libraries have no declaration; absence does not equal
        // the string "false" (including libraries unknown to the layout).
        if !supported {
            return false;
        }
        if let Some(expected_val) = &config.value {
            if let Some(val_str) = string_lit_value(expected_val) {
                return val_str == "true";
            }
        }
        return supported;
    }
    false
}

/// The path of a library's macro augmentation: `x.macro.dart` next to
/// `x.dart` (the same name as the materialization,
/// docs/MACROS-COMPATIBILIDADE.md).
pub fn macro_augmentation_path(library: &Path) -> PathBuf {
    let stem = library
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    library.with_file_name(format!("{stem}.macro.dart"))
}

/// Loads the macro augmentation of `lib`, if the in-memory generation has
/// one (and the library does not include it yet through
/// `import augment`/`part`).
fn attach_macro_augmentation(
    program: &mut Program,
    lib_id: LibraryId,
    package_config: &PackageConfig,
    current_version: LanguageVersion,
    interner: &mut Interner,
    diagnostics: &mut Vec<Diagnostic>,
    prefetch: &mut Prefetch,
) -> Option<UnitId> {
    let generated_sources = package_config
        .generated_sources
        .as_ref()
        .filter(|g| !g.is_empty())?;
    let lib = &program.libraries[lib_id.0 as usize];
    if lib.is_sdk {
        return None;
    }
    let principal = program.units[lib.units.first()?.0 as usize].path.clone()?;
    let path = macro_augmentation_path(&principal);
    if !generated_sources.contains(&path) {
        return None;
    }
    let key = crate::generated::key(&path);
    if lib.units.iter().any(|u| {
        program.units[u.0 as usize]
            .path
            .as_deref()
            .map(crate::generated::key)
            .as_ref()
            == Some(&key)
    }) {
        return None;
    }
    let uri = canonical_file_uri(&path, package_config);
    let version = Version::Part {
        of_library: lib.features,
        config: package_config,
        current_version,
    };
    let read_file = prefetch.take(&path);
    let uid = load_unit(
        &path,
        &uri,
        lib_id,
        UnitRole::Augmentation,
        version,
        interner,
        program,
        diagnostics,
        read_file,
        None,
        None,
    )?;
    Some(uid)
}

/// The unit of `import augment 'x'` must start with `augment library 'y'`
/// with `y` pointing to whoever imported it (the rule of the
/// `part`/`part of` pair).
fn verify_augment_library(
    program: &Program,
    aug_unit_id: UnitId,
    importers: Option<&Path>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let unit = &program.units[aug_unit_id.0 as usize];
    let header = unit.unit.directives.iter().find_map(|d| match &d.kind {
        DirectiveKind::AugmentLibrary { uri } => Some((d.span, uri)),
        _ => None,
    });
    let Some((span, uri)) = header else {
        diagnostics.push(Diagnostic::new(
            format!(
                "augmentation library '{}' does not start with 'augment library'",
                unit.uri
            ),
            Span { start: 0, end: 0 },
        ));
        return;
    };
    let (Some(target), Some(path), Some(importer)) = (string_lit_value(uri), &unit.path, importers)
    else {
        return;
    };
    let expected = file_of_uri(path.parent().unwrap_or(Path::new(".")), &target);
    if !same_file(&expected, &normalize(importer)) {
        diagnostics.push(Diagnostic::new(
            format!(
                "'augment library' points to '{}', but the library importing the augmentation is '{}'",
                expected.display(),
                importer.display()
            ),
            span,
        ));
    }
}

/// Whether `part of 'uri'`, written in `part`, names the file `including`. The official
/// front end compares URIs: one file that two packages reach is two files. With `by_file`,
/// as in `dart analyze`, it is one.
fn part_of_names(
    uri: &str,
    part: &Unit,
    including: &Unit,
    config: &PackageConfig,
    by_file: bool,
) -> bool {
    let analyzed = part
        .path
        .as_deref()
        .filter(|_| follows_the_analyzer(&part.uri, config))
        .map(|file| analyzed_address_in(uri, &part.uri, file, config));
    let (named, known) = match analyzed {
        Some(AddressTarget::File { path, package }) => {
            let named = package.unwrap_or_else(|| canonical_file_uri(&path, config));
            (named, Some(path))
        }
        Some(AddressTarget::Invalid | AddressTarget::NoFile) => return false,
        None => match resolve_relative_to_package(&part.uri, uri) {
            Some(named) => (named, None),
            None => (package_address(uri).into_owned(), None),
        },
    };
    if named == including.uri {
        return true;
    }
    let package = |uri: &str| {
        let rest = uri.strip_prefix("package:")?;
        Some(rest.split('/').next().unwrap_or(rest).to_string())
    };
    // The same file with another spelling (`./a.dart`, an escape, a generated file).
    if !by_file && package(&named) != package(&including.uri) {
        return false;
    }
    let path = if known.is_some() {
        known
    } else if named.starts_with("package:") {
        config.resolve_package_uri(&named).ok()
    } else {
        let dir = part.path.as_deref().and_then(Path::parent);
        Some(file_of_uri(dir.unwrap_or(Path::new(".")), &named))
    };
    let is_including = |path: &Path| {
        including
            .path
            .as_deref()
            .is_some_and(|p| same_file(&normalize(p), &normalize(path)))
    };
    path.is_some_and(|p| is_including(&p))
}

/// The error of the `part` directive that names `part_unit_id`, when that file does not
/// say that it is a part of the library `lib_id` (`_resolvePartDirective`,
/// `library_analyzer.dart`); `including` is the file with the directive, and `by_file`
/// is that of [`part_of_names`].
#[allow(clippy::too_many_arguments)]
fn verify_part_of(
    program: &Program,
    part_unit_id: UnitId,
    lib_id: LibraryId,
    including: UnitId,
    span: Span,
    config: &PackageConfig,
    by_file: bool,
    interner: &Interner,
) -> Option<Diagnostic> {
    let part = &program.units[part_unit_id.0 as usize];
    let library = &program.libraries[lib_id.0 as usize];
    let including = &program.units[including.0 as usize];
    let header = part.unit.directives.iter().find_map(|d| match &d.kind {
        DirectiveKind::PartOf { uri, name } => Some((uri, name)),
        _ => None,
    });
    let Some((uri, name)) = header else {
        return Some(Diagnostic::with_code(
            codes::compile_time_error::PART_OF_NON_PART,
            span,
            [part.uri.as_str()],
        ));
    };
    if let Some(uri) = uri {
        let names = |uri: &str, unit: &Unit| part_of_names(uri, part, unit, config, by_file);
        // An address with an interpolation names no file.
        let of_this_library = string_lit_value(uri).is_some_and(|uri| {
            if library.is_sdk {
                let mut units = library.units.iter();
                uri == library.uri || units.any(|u| names(&uri, &program.units[u.0 as usize]))
            } else {
                names(&uri, including)
            }
        });
        return (!of_this_library).then(|| {
            Diagnostic::with_code(
                codes::compile_time_error::PART_OF_DIFFERENT_LIBRARY,
                span,
                [including.uri.as_str(), part.uri.as_str()],
            )
        });
    }
    if name.is_empty()
        || library
            .name
            .as_ref()
            .is_some_and(|l| l.iter().eq(name.iter().map(|n| &n.sym)))
    {
        return None;
    }
    let dotted = |names: &mut dyn Iterator<Item = SymbolId>| {
        names
            .map(|n| interner.resolve(n))
            .collect::<Vec<_>>()
            .join(".")
    };
    let written = dotted(&mut name.iter().map(|n| n.sym));
    Some(match &library.name {
        Some(own) => Diagnostic::with_code(
            codes::compile_time_error::PART_OF_DIFFERENT_LIBRARY,
            span,
            [dotted(&mut own.iter().copied()), written],
        ),
        None => Diagnostic::with_code(
            codes::compile_time_error::PART_OF_UNNAMED_LIBRARY,
            span,
            [written],
        ),
    })
}

#[cfg(test)]
mod conditional_import_context_tests {
    use super::*;

    fn selected(condition: &str, sdk: &SdkLayout) -> String {
        let mut names = Interner::new();
        let source = format!("import 'primary.dart' if ({condition}) 'alternative.dart';");
        let parsed = dartforge_frontend::parser::parse(&source, &mut names);
        let ast::DirectiveKind::Import {
            uri,
            configurations,
            ..
        } = &parsed.unit.directives[0].kind
        else {
            panic!("import")
        };
        select_conditional_uri(uri, configurations, sdk, &names).unwrap()
    }

    #[test]
    fn compiler_profile_declares_only_supported_libraries() {
        let mut sdk = SdkLayout::default();
        sdk.libraries.insert(
            "io".into(),
            crate::sdk::SdkLibrary {
                name: "io".into(),
                path: PathBuf::new(),
                patches: Vec::new(),
                supported: true,
                importable: true,
            },
        );
        sdk.libraries.insert(
            "html".into(),
            crate::sdk::SdkLibrary {
                name: "html".into(),
                path: PathBuf::new(),
                patches: Vec::new(),
                supported: false,
                importable: true,
            },
        );
        assert_eq!(selected("dart.library.io", &sdk), "alternative.dart");
        assert_eq!(
            selected("dart.library.io == 'true'", &sdk),
            "alternative.dart"
        );
        assert_eq!(selected("dart.library.html", &sdk), "primary.dart");
        assert_eq!(
            selected("dart.library.html == 'false'", &sdk),
            "primary.dart"
        );
        assert_eq!(
            selected("dart.library.missing == 'false'", &sdk),
            "primary.dart"
        );
        assert_eq!(selected("dart.library.io == 'false'", &sdk), "primary.dart");
    }

    #[test]
    fn program_support_belongs_to_each_load_including_unimported_libraries() {
        let directory = tempfile::tempdir().unwrap();
        let entry = directory.path().join("main.dart");
        std::fs::write(&entry, "void main() {}\n").unwrap();
        let mut sdk = SdkLayout::default();
        sdk.libraries.insert(
            "html".into(),
            crate::sdk::SdkLibrary {
                name: "html".into(),
                path: PathBuf::new(),
                patches: Vec::new(),
                supported: true,
                importable: true,
            },
        );
        for supported in [true, false, true] {
            sdk.libraries.get_mut("html").unwrap().supported = supported;
            let (program, _) = load_lenient(&entry, &sdk, None, &mut Interner::new());
            assert_eq!(program.supported_sdk_libraries.contains("html"), supported);
            assert!(
                program
                    .libraries
                    .iter()
                    .all(|library| library.uri != "dart:html")
            );
        }
    }

    #[test]
    fn sdk_cache_keys_bind_in_memory_library_support() {
        let mut sdk = SdkLayout::default();
        sdk.libraries.insert(
            "html".into(),
            crate::sdk::SdkLibrary {
                name: "html".into(),
                path: PathBuf::new(),
                patches: Vec::new(),
                supported: true,
                importable: true,
            },
        );
        let supported = crate::SdkCache::hash(&sdk, "dartdevc");
        sdk.libraries.get_mut("html").unwrap().supported = false;
        assert_ne!(supported, crate::SdkCache::hash(&sdk, "dartdevc"));
        sdk.libraries.get_mut("html").unwrap().supported = true;
        assert_eq!(supported, crate::SdkCache::hash(&sdk, "dartdevc"));
    }

    #[test]
    fn absent_analyzer_variables_never_equal_false() {
        let sdk = SdkLayout {
            conditional_import_variables: Some(HashMap::new()),
            ..Default::default()
        };
        for condition in [
            "dart.library.io",
            "dart.library.io == 'true'",
            "dart.library.io == 'false'",
            "dart.library.missing == 'false'",
            "missing.flag == 'false'",
        ] {
            assert_eq!(selected(condition, &sdk), "primary.dart", "{condition}");
        }
        let declared = SdkLayout {
            conditional_import_variables: Some(HashMap::from([(
                "dart.library.io".into(),
                "false".into(),
            )])),
            ..Default::default()
        };
        assert_eq!(
            selected("dart.library.io == 'false'", &declared),
            "alternative.dart"
        );
        assert_eq!(selected("dart.library.io", &declared), "primary.dart");
    }

    #[test]
    fn sdk_cache_keys_separate_context_and_ignore_map_insertion_order() {
        let sdk = SdkLayout::default();
        let compiler = crate::SdkCache::hash(&sdk, "dartdevc");
        let empty = SdkLayout {
            conditional_import_variables: Some(HashMap::new()),
            ..sdk.clone()
        };
        assert_ne!(compiler, crate::SdkCache::hash(&empty, "dartdevc"));
        let mut first = empty.clone();
        first.conditional_import_variables = Some(HashMap::from([
            ("a".into(), "false".into()),
            ("b".into(), "true".into()),
        ]));
        let mut second = empty.clone();
        second.conditional_import_variables = Some(HashMap::from([
            ("b".into(), "true".into()),
            ("a".into(), "false".into()),
        ]));
        assert_eq!(
            crate::SdkCache::hash(&first, "dartdevc"),
            crate::SdkCache::hash(&second, "dartdevc")
        );
        assert_ne!(
            crate::SdkCache::hash(&empty, "dartdevc"),
            crate::SdkCache::hash(&first, "dartdevc")
        );
    }
}
