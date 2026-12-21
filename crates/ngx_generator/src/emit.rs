//! Writes the `.ngx.dart` library of a Dart library.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use regex::Regex;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::browserslist;
use crate::codegen::defer_usage::Used;
use crate::codegen::lowering::LoweringFilter;
use crate::codegen::sass::Language;
use crate::codegen::style_resources::{Media, StyleResources};
use crate::codegen::writer::{CodeWriter, definition_string as quoted};
use crate::codegen::{self, CompiledTemplate, TemplateCache};
use crate::compat::ProviderScanner;
use crate::component_id::compute_component_id;
use crate::css::Targets;
use crate::deferred::{DeferredSymbolTracker, ImportRef};
use crate::diagnostics::Problem;
use crate::expr::units;
use crate::extended_diagnostics::CheckOptions;
use crate::host_directives::{HostDirectiveUse, Resolver};
use crate::metadata::{
    ClassMeta, CompatDependencyKind, ComponentMeta, DependencyMeta, DirectiveMeta, InjectableMeta,
    InputMeta, LibraryMeta, OrderedMap, PipeMeta, check_initializers, extract, provided_class,
    provided_function,
};
use crate::names::{is_trimmed, parse_type_parameters, trim};
use crate::paths;
use crate::program::{
    ClassRef, Declaration, DeclarationKind, Invalidation, Library, PackageResolver, Program,
    ProgramError,
};
use crate::project::{self, StyleOptions};
use crate::scanner::{
    ConstExpr, Constructor, DirectiveKind, ExprKind, MethodKind, might_contain_angular_annotations,
};
use crate::source_names::SourceNames;
use crate::template::ast::Defer;
use crate::template_maps::{self, Target, TargetFile};

/// What happened to a library.
#[derive(Debug)]
pub enum Outcome {
    /// The library declares nothing for the framework. The warnings are about
    /// annotations without effect.
    Nothing(Vec<Problem>),
    /// The generated files.
    Generated {
        /// The content of the `.ngx.dart` file.
        text: String,
        /// The content of the `.template.dart` file of an AngularDart library.
        companion: Option<String>,
        /// What looks wrong in the templates, in the order of the official
        /// compiler.
        warnings: Vec<Problem>,
        /// The files that the styles name, for `web/media`.
        media: Vec<Media>,
        /// The template map of the `.ngx.dart` file
        /// (`.dart_tool/ngx/template_maps`).
        template_map: Vec<u8>,
    },
    /// The official compiler must handle this library.
    Refused(Vec<Problem>),
}

/// How a component reaches an entry of its scope.
#[derive(Default)]
struct Origin {
    /// The entry of `imports` that names only this class.
    import: Option<ImportRef>,
    /// The prefix of the deferred import that provides the definition.
    deferred: Option<String>,
}

/// A directive or component that a template can use.
pub struct ScopeEntry {
    pub meta: Arc<DirectiveMeta>,
    prefix: String,
    origin: Origin,
    /// The directives it applies to its elements, in application order.
    pub host_directives: Vec<HostDirectiveEntry>,
    /// Whether another directive of the node applies it. Its metadata then has
    /// only the exposed inputs and outputs.
    pub is_host_directive: bool,
}

/// A host directive of a [`ScopeEntry`], reachable from the generated library.
pub struct HostDirectiveEntry {
    pub used: HostDirectiveUse,
    prefix: String,
    deferred: Option<String>,
}

impl HostDirectiveEntry {
    /// The prefix of the library that has the definition.
    pub fn def_prefix(&self) -> &str {
        self.deferred.as_ref().unwrap_or(&self.prefix)
    }

    /// The directive as a match of a node that exposes `inputs` and `outputs`.
    pub fn to_match(&self, inputs: &OrderedMap, outputs: &OrderedMap) -> ScopeEntry {
        ScopeEntry {
            meta: Arc::new(self.used.meta.exposing(inputs, outputs)),
            prefix: self.prefix.clone(),
            origin: Origin {
                import: None,
                deferred: self.deferred.clone(),
            },
            host_directives: Vec::new(),
            is_host_directive: true,
        }
    }
}

impl ScopeEntry {
    /// The prefix of the library that has the definition.
    pub fn def_prefix(&self) -> &str {
        self.origin.deferred.as_ref().unwrap_or(&self.prefix)
    }

    /// Where the entry of `imports` that names only this class is.
    pub(crate) fn import_offset(&self) -> Option<usize> {
        self.origin.import.as_ref().map(|i| i.offset)
    }

    /// The definition constant.
    pub fn def_ref(&self) -> String {
        format!("{}{}NgDef", self.def_prefix(), self.meta.name())
    }

    /// The constant with the `transform:` function of an input.
    pub fn transform_ref(&self, input: &InputMeta) -> String {
        format!(
            "{}{}{}",
            self.def_prefix(),
            self.meta.name(),
            input.transform_constant()
        )
    }

    /// The class itself.
    pub fn class_ref(&self) -> String {
        format!("{}{}", self.prefix, self.meta.name())
    }

    /// The class as a type.
    pub fn class_type(&self) -> String {
        format!("{}{}", self.prefix, self.meta.class.type_name())
    }

    /// The type constructor.
    pub fn type_ctor_ref(&self) -> String {
        format!("{}{}NgTypeCtor", self.prefix, self.meta.name())
    }
}

/// A pipe that a template can use.
pub struct PipeEntry {
    pub meta: Arc<PipeMeta>,
    prefix: String,
    origin: Origin,
}

impl PipeEntry {
    /// Where the entry of `imports` that names only this class is.
    pub(crate) fn import_offset(&self) -> Option<usize> {
        self.origin.import.as_ref().map(|i| i.offset)
    }

    /// The definition constant.
    pub fn def_ref(&self) -> String {
        format!(
            "{}{}NgPipe",
            self.origin.deferred.as_ref().unwrap_or(&self.prefix),
            self.meta.class.name()
        )
    }
}

/// What the template of a component can use.
#[derive(Default)]
pub struct CompilationScope {
    pub directives: Vec<ScopeEntry>,
    pub pipes: Vec<(String, PipeEntry)>,
    /// The prefixes of the libraries that each `@defer` block loads.
    pub(crate) defer_dependencies: Vec<(*const Defer, Vec<String>)>,
}

impl CompilationScope {
    /// The pipe called `name`.
    pub fn pipe(&self, name: &str) -> Option<&PipeEntry> {
        self.pipes.iter().find(|(n, _)| n == name).map(|(_, p)| p)
    }
}

/// Compiles the libraries of a program.
pub struct Compiler {
    pub program: Program,
    metas: Mutex<FxHashMap<String, Arc<LibraryMeta>>>,
    pub(crate) templates: TemplateCache,
    pub(crate) resources: StyleResources,
    /// The language of inline styles.
    pub(crate) inline_language: Language,
    /// Whether Sass sheets are compiled.
    pub(crate) sass: bool,
    /// How the styles are written: `optimization` and `sourceMap` of `ngx.json`.
    pub(crate) styles: StyleOptions,
    /// `stylePreprocessorOptions.includePaths` of `ngx.json`, as written.
    pub(crate) include_paths: Vec<String>,
    /// The URLs of the media of the application output (`"browser"`).
    pub(crate) media_urls: crate::application::MediaUrls,
    /// Whether the package is an application (`"browser"`), whose output
    /// `ngx build` also writes.
    pub(crate) is_application: bool,
    /// The browsers that the styles are for.
    pub(crate) targets: Targets,
    pub(crate) lowering: LoweringFilter,
    /// The path of the package.
    pub(crate) root: String,
    /// The options of the checks of templates.
    pub(crate) checks: CheckOptions,
}

/// The language of the inline styles, how the styles are written, and the
/// include paths of Sass and Less.
fn style_options(
    json: &serde_json::Map<String, serde_json::Value>,
) -> Result<(Language, StyleOptions, Vec<String>), String> {
    let get = |key: &str| json.get(key).filter(|v| !v.is_null());
    let language = match get("inlineStyleLanguage") {
        None => Language::Css,
        Some(v) => v
            .as_str()
            .and_then(Language::of_name)
            .ok_or("ngx.json: inlineStyleLanguage must be css, scss, sass or less")?,
    };
    // The official compiler validates the nested options and can fail here.
    let include_paths = match get("stylePreprocessorOptions") {
        None => Vec::new(),
        Some(serde_json::Value::Object(pre)) => {
            match pre.get("sass").filter(|v| !v.is_null()) {
                None => {}
                Some(serde_json::Value::Object(_)) => {
                    return Err("ngx.json: the value of \"stylePreprocessorOptions.sass\" is not supported yet"
                        .to_string());
                }
                Some(_) => {
                    return Err(
                        "ngx.json: \"stylePreprocessorOptions.sass\" must be an object."
                            .to_string(),
                    );
                }
            }
            match pre.get("includePaths") {
                None | Some(serde_json::Value::Null) => Vec::new(),
                Some(serde_json::Value::Array(items))
                    if items.iter().all(serde_json::Value::is_string) =>
                {
                    items
                        .iter()
                        .filter_map(|i| i.as_str().map(str::to_string))
                        .collect()
                }
                Some(_) => {
                    return Err(
                        "ngx.json: \"stylePreprocessorOptions.includePaths\" must be a list of strings.".to_string()
                    );
                }
            }
        }
        Some(_) => {
            return Err("ngx.json: \"stylePreprocessorOptions\" must be an object.".to_string());
        }
    };
    Ok((language, StyleOptions::read(json)?, include_paths))
}

impl Compiler {
    /// Creates a compiler for `program`, the package at `root`.
    pub fn new(root: &Path, program: Program) -> Self {
        Self::with(root, program, Targets::angular())
    }

    fn with(root: &Path, program: Program, targets: Targets) -> Self {
        Compiler {
            resources: StyleResources::of(root),
            lowering: LoweringFilter::new(&targets),
            targets,
            root: paths::file_path(&paths::file_uri(root)).unwrap_or_default(),
            program,
            metas: Mutex::default(),
            templates: TemplateCache::default(),
            inline_language: Language::Css,
            include_paths: Vec::new(),
            media_urls: crate::application::MediaUrls::default(),
            is_application: false,
            sass: false,
            styles: StyleOptions {
                sources_content: true,
                ..StyleOptions::default()
            },
            checks: CheckOptions::default(),
        }
    }

    /// Creates a compiler for the package at `root`, with the options of its
    /// `ngx.json` and the browsers of its browserslist configuration.
    ///
    /// # Errors
    ///
    /// Returns an error when one of the configurations is not valid.
    pub fn open(root: &Path) -> Result<Self, ProgramError> {
        Self::open_with(root, &[])
    }

    /// As [`Compiler::open`], with the configurations of `ngx.json` that `-c` names.
    ///
    /// # Errors
    ///
    /// As [`Compiler::open`], and for a configuration that is not there.
    pub fn open_with(root: &Path, configurations: &[String]) -> Result<Self, ProgramError> {
        Self::open_build(root, configurations, false)
    }

    /// As [`Compiler::open_with`]; with `codegen_only` (`ngx build
    /// --codegen-only`), an application (`"browser"` in `ngx.json`) does not
    /// get its default configuration.
    ///
    /// # Errors
    ///
    /// As [`Compiler::open_with`], and for options of the application output
    /// that the official command rejects.
    pub fn open_build(
        root: &Path,
        configurations: &[String],
        codegen_only: bool,
    ) -> Result<Self, ProgramError> {
        let (configurations, application) =
            crate::application::configurations(root, configurations, codegen_only)
                .map_err(ProgramError)?;
        let options = project::options(root, &configurations).map_err(ProgramError)?;
        let browsers = browserslist::load(root, &options).map_err(ProgramError)?;
        let mut c = Self::open_for(root, &options, browsers.targets)?;
        if application {
            c.set_application(&options)?;
        }
        Ok(c)
    }

    /// The options of the application output (after those of the styles, as
    /// the official command reads them).
    pub(crate) fn set_application(
        &mut self,
        options: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<(), ProgramError> {
        self.media_urls =
            crate::application::media_urls(&self.root, options).map_err(ProgramError)?;
        self.is_application = true;
        Ok(())
    }

    /// Whether `ngx build` would also write the application output, which
    /// this crate does not.
    pub fn is_application(&self) -> bool {
        self.is_application
    }

    /// As [`Compiler::open_with`], for the options and the browsers that were read.
    pub(crate) fn open_for(
        root: &Path,
        options: &serde_json::Map<String, serde_json::Value>,
        targets: Targets,
    ) -> Result<Self, ProgramError> {
        let program = Program::new(PackageResolver::load(root)?);
        let mut c = Self::with(root, program, targets);
        (c.inline_language, c.styles, c.include_paths) =
            style_options(options).map_err(ProgramError)?;
        c.resources.production = c.styles.minify;
        let json = serde_json::Value::Object(options.clone());
        c.checks = CheckOptions::read(&json).map_err(|e| ProgramError(format!("ngx.json: {e}")))?;
        c.templates.normalize_icus = c.checks.normalize_icus;
        Ok(c)
    }

    /// Compiles Sass sheets instead of refusing them.
    ///
    /// The output is not guaranteed to be that of the official compiler, which
    /// has a newer Sass.
    pub fn allow_sass(&mut self) {
        self.sass = true;
    }

    /// Whether the library or one of its parts may have annotations.
    fn is_annotated(&self, lib: &Arc<Library>) -> bool {
        might_contain_angular_annotations(&lib.source)
            || self
                .program
                .parts_of(lib)
                .iter()
                .any(|p| might_contain_angular_annotations(&p.source))
    }

    /// The metadata of a library.
    pub fn meta_of(&self, lib: &Arc<Library>) -> Arc<LibraryMeta> {
        let lock = || {
            self.metas
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        };
        if let Some(m) = lock().get(&lib.uri) {
            return Arc::clone(m);
        }
        let meta = Arc::new(if self.is_annotated(lib) {
            extract(&self.program, lib)
        } else {
            LibraryMeta::default()
        });
        Arc::clone(lock().entry(lib.uri.clone()).or_insert(meta))
    }

    /// Reads the changed files again and forgets what depends on them.
    pub(crate) fn invalidate<'p>(
        &mut self,
        changed: impl IntoIterator<Item = &'p Path>,
    ) -> Invalidation {
        let i = self.program.invalidate(changed);
        self.metas
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .retain(|uri, _| !i.stale.contains(uri));
        self.templates.forget(&i.stale);
        i
    }

    /// Forgets the templates read from the files in `paths`, and what is known of
    /// the files that styles name.
    pub(crate) fn forget_files(&mut self, paths: &FxHashSet<PathBuf>) {
        self.templates.forget_files(paths);
        self.resources.forget();
    }

    /// Compiles one library.
    pub fn compile(&self, lib: &Arc<Library>) -> Outcome {
        if lib.is_part {
            return Outcome::Nothing(Vec::new());
        }
        let meta = self.meta_of(lib);
        if meta.is_empty() && meta.problems.is_empty() && meta.fatal.is_empty() {
            let warnings = &meta.warnings;
            let problems = if self.is_annotated(lib) {
                // The checks of its metadata have passed.
                Vec::new()
            } else {
                check_initializers(&self.program, lib)
            };
            return if problems.is_empty() {
                Outcome::Nothing(warnings.clone())
            } else {
                Outcome::Refused(problems)
            };
        }
        let mut e = Emitter {
            c: self,
            lib,
            meta: &meta,
            problems: meta.problems.iter().chain(&meta.fatal).cloned().collect(),
            warnings: meta.warnings.clone(),
            media: Vec::new(),
            generated_imports: Vec::new(),
            deferred_imports: Vec::new(),
            deferred_directives: Vec::new(),
            type_aliases: Vec::new(),
            uses_compat: false,
            uses_web_types: false,
            names: RefCell::new(SourceNames::new(lib)),
        };
        e.check_supported();
        if !e.problems.is_empty() {
            return Outcome::Refused(e.problems);
        }
        let ((text, companion), targets) = template_maps::recording(|| {
            let text = e.emit();
            let companion = if e.problems.is_empty() {
                e.companion()
            } else {
                None
            };
            (text, companion)
        });
        if !e.problems.is_empty() {
            return Outcome::Refused(e.problems);
        }
        let (text, map) = template_maps::strip(text, &targets);
        let companion = companion.map(|c| template_maps::strip(c, &targets).0);
        let template_map = template_maps::encode(Path::new(&self.root), &text, &map);
        Outcome::Generated {
            text,
            companion,
            warnings: e.warnings,
            media: e.media,
            template_map,
        }
    }
}

struct Emitter<'a> {
    c: &'a Compiler,
    lib: &'a Arc<Library>,
    meta: &'a LibraryMeta,
    problems: Vec<Problem>,
    warnings: Vec<Problem>,
    /// The files that the styles name.
    media: Vec<Media>,
    /// URIs of generated libraries and their prefixes.
    generated_imports: Vec<(String, String)>,
    /// URIs of the generated libraries that `@defer` blocks load and their prefixes.
    deferred_imports: Vec<(String, String)>,
    /// The import directives that only `@defer` blocks need.
    deferred_directives: Vec<usize>,
    type_aliases: Vec<String>,
    uses_compat: bool,
    /// Whether the views name classes of `package:web`.
    uses_web_types: bool,
    /// The names of other libraries that the generated code copies.
    names: RefCell<SourceNames>,
}

/// The URI with which `lib` imports `declaring`.
pub(crate) fn import_uri(lib: &Library, declaring: &Library) -> String {
    if declaring.uri.starts_with("package:") {
        paths::escaped(&declaring.uri).into_owned()
    } else {
        relative_path(&lib.path, &declaring.path)
    }
}

fn generated_uri(uri: &str) -> String {
    format!("{}.ngx.dart", uri.strip_suffix(".dart").unwrap_or(uri))
}

fn relative_path(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.trim_start_matches('/').split('/').collect();
    let from = &from[..from.len() - 1];
    let to: Vec<&str> = to.trim_start_matches('/').split('/').collect();
    let common = from
        .iter()
        .zip(&to[..to.len() - 1])
        .take_while(|(a, b)| a == b)
        .count();
    let mut out: Vec<&str> = vec![".."; from.len() - common];
    out.extend(&to[common..]);
    out.join("/")
}

static TYPEDEF_TARGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"=\s*(?:([A-Za-z_$](?:(?-u:\w)|\$)*)\.)?([A-Za-z_$](?:(?-u:\w)|\$)*)")
        .expect("the typedef pattern is valid")
});

fn identifier_of(e: &ConstExpr) -> Option<(Option<&str>, &str)> {
    match &e.kind {
        ExprKind::Identifier { prefix, name } => Some((prefix.as_deref(), name)),
        ExprKind::PropertyAccess { target, name } => match &target.kind {
            ExprKind::Identifier {
                prefix: None,
                name: p,
            } => Some((Some(p), name)),
            _ => None,
        },
        _ => None,
    }
}

impl Emitter<'_> {
    fn check_supported(&mut self) {
        for unit in std::iter::once(self.lib).chain(&self.c.program.parts_of(self.lib)) {
            let errors = unit
                .info
                .errors
                .iter()
                .map(|e| Problem::error(unit, e.offset, e.message.clone()));
            self.problems.extend(errors);
        }
    }

    /// The URI that imports the generated library of `declaring`.
    fn generated_uri(&self, declaring: &Library) -> String {
        generated_uri(&import_uri(self.lib, declaring))
    }

    fn deferred_prefix(&mut self, declaring: &Library) -> String {
        let uri = self.generated_uri(declaring);
        if let Some((_, p)) = self.deferred_imports.iter().find(|(u, _)| *u == uri) {
            return p.clone();
        }
        let prefix = format!("_ngxd{}", self.deferred_imports.len());
        self.deferred_imports.push((uri, prefix.clone()));
        prefix
    }

    /// Finds the libraries that only `@defer` blocks need.
    fn resolve_deferred(&mut self, scopes: &mut [Option<CompilationScope>]) {
        let meta = self.meta;
        let mut tracker: Option<DeferredSymbolTracker<'_>> = None;
        let mut usages = Vec::new();
        // The component, whether the entry is a pipe, its index and its import.
        let mut candidates: Vec<(usize, bool, usize, usize)> = Vec::new();
        for (i, (m, scope)) in meta.directives.iter().zip(scopes.iter()).enumerate() {
            let Some(scope) = scope else { continue };
            let directives = scope
                .directives
                .iter()
                .enumerate()
                .map(|(i, e)| (false, i, &e.origin, &e.meta.class));
            let pipes = scope
                .pipes
                .iter()
                .enumerate()
                .map(|(i, (_, e))| (true, i, &e.origin, &e.meta.class));
            let entries: Vec<_> = directives
                .chain(pipes)
                .filter(|(_, _, _, class)| class.library.uri != self.lib.uri)
                .filter_map(|(is_pipe, i, origin, _)| Some((is_pipe, i, origin.import.as_ref()?)))
                .collect();
            if entries.is_empty() {
                continue;
            }
            let Some(usage) = codegen::analyze_defer_usage(self.c, m, scope) else {
                continue;
            };
            for (is_pipe, e, import) in entries {
                let uses = |u: &Used| {
                    if is_pipe {
                        u.pipes.contains(&e)
                    } else {
                        u.directives.contains(&e)
                    }
                };
                if uses(&usage.eager) || !usage.blocks.iter().any(|(_, u)| uses(u)) {
                    continue;
                }
                let t = tracker
                    .get_or_insert_with(|| DeferredSymbolTracker::new(&self.c.program, self.lib));
                if let Some(d) = t.import_of(&import.name, import.prefix.as_deref()) {
                    t.mark_candidate(m.class.unit(), import, d);
                    candidates.push((i, is_pipe, e, d));
                }
            }
            usages.push((i, usage));
        }
        let Some(tracker) = tracker else { return };
        for (component, is_pipe, e, import) in candidates {
            let Some(scope) = scopes[component]
                .as_mut()
                .filter(|_| tracker.can_defer(import))
            else {
                continue;
            };
            let (class, origin) = if is_pipe {
                let entry = &mut scope.pipes[e].1;
                (&entry.meta.class, &mut entry.origin)
            } else {
                let entry = &mut scope.directives[e];
                (&entry.meta.class, &mut entry.origin)
            };
            origin.deferred = Some(format!("{}.", self.deferred_prefix(&class.library)));
            self.deferred_directives.push(import);
            if is_pipe {
                continue;
            }
            // Its host directives are loaded with it.
            for h in &mut scope.directives[e].host_directives {
                let library = &h.used.meta.class.library;
                if library.uri != self.lib.uri {
                    h.deferred = Some(format!("{}.", self.deferred_prefix(library)));
                }
            }
        }
        for (component, usage) in usages {
            let Some(scope) = scopes[component].as_mut() else {
                continue;
            };
            for (block, used) in usage.blocks {
                let directives = used.directives.iter().flat_map(|i| {
                    let entry = &scope.directives[*i];
                    let hosts = entry.host_directives.iter().map(|h| &h.deferred);
                    std::iter::once(&entry.origin.deferred).chain(hosts)
                });
                let pipes = used
                    .pipes
                    .iter()
                    .map(|i| &scope.pipes[*i].1.origin.deferred);
                let mut prefixes: Vec<String> = directives
                    .chain(pipes)
                    .filter_map(|d| Some(d.as_ref()?.trim_end_matches('.').to_string()))
                    .collect();
                prefixes.sort();
                prefixes.dedup();
                if !prefixes.is_empty() {
                    scope.defer_dependencies.push((block, prefixes));
                }
            }
        }
    }

    fn generated_prefix(&mut self, declaring: &Library) -> String {
        if declaring.uri == self.lib.uri {
            return String::new();
        }
        let uri = self.generated_uri(declaring);
        if let Some((_, p)) = self.generated_imports.iter().find(|(u, _)| *u == uri) {
            return format!("{p}.");
        }
        let prefix = format!("_ngx{}", self.generated_imports.len());
        let dotted = format!("{prefix}.");
        self.generated_imports.push((uri, prefix));
        dotted
    }

    fn emit(&mut self) -> String {
        let meta = self.meta;
        let mut w = CodeWriter::default();
        let mut scopes: Vec<Option<CompilationScope>> = meta
            .directives
            .iter()
            .map(|d| {
                (d.is_component() && !d.name().starts_with('_')).then(|| self.resolve_scope(d))
            })
            .collect();
        self.resolve_deferred(&mut scopes);
        for (d, scope) in meta.directives.iter().zip(&scopes) {
            self.directive(d, scope.as_ref(), &mut w);
            w.blank();
        }
        for p in &meta.pipes {
            self.pipe(p, &mut w);
            w.blank();
        }
        for i in &meta.injectables {
            self.injectable(i, &mut w);
            w.blank();
        }
        let mut init_calls = Vec::new();
        let mut visited = vec![self.lib.uri.clone()];
        for (i, d) in self.lib.info.directives.iter().enumerate() {
            if matches!(d.kind, DirectiveKind::Import | DirectiveKind::Export)
                && !self.deferred_directives.contains(&i)
            {
                let target = self.c.program.load_directive(self.lib, d);
                self.add_init(target, &mut visited, &mut init_calls);
            }
        }
        self.compat_outputs(&mut w);
        let registrations = self.compat_registrations();
        w.line("bool _ngxInitialized = false;");
        w.blank();
        w.line("/// Registers the injectables of this library and its imports.");
        w.open("void ngxInit()");
        w.line("if (_ngxInitialized) return;");
        w.line("_ngxInitialized = true;");
        for i in meta.injectables.iter().filter(|i| i.provided_in.is_some()) {
            w.line(format!(
                "ngx.registerInjectable({}NgInjectable);",
                i.class.name()
            ));
        }
        for c in registrations.iter().chain(&init_calls) {
            w.line(c);
        }
        w.close();
        self.header(w.as_str())
    }

    fn header(&self, body: &str) -> String {
        let file = self.lib.file_name();
        let mut out = CodeWriter::default();
        out.line("// GENERATED CODE - DO NOT MODIFY BY HAND.");
        out.line(format!("// Generated by the ngx compiler from {file}."));
        out.line(concat!(
            "// ignore_for_file: type=lint, unused_import, unnecessary_non_null_assertion, ",
            "unnecessary_cast, unused_element, unused_field, prefer_const_constructors, ",
            "non_constant_identifier_names, invalid_use_of_internal_member, ",
            "unnecessary_import, duplicate_import, unused_local_variable, unused_shown_name, dead_code, ",
            "deprecated_member_use, deprecated_member_use_from_same_package, unnecessary_null_comparison, ",
            "invalid_null_aware_operator, dead_null_aware_expression, invalid_use_of_visible_for_testing_member, ",
            "invalid_use_of_protected_member"
        ));
        out.blank();
        out.line("@pragma('dart2js:late:trust')");
        out.line("library;");
        out.blank();
        out.line("import 'package:ngx_next/runtime.dart' as ngx;");
        let hide = |names: Vec<String>| match names.as_slice() {
            [] => String::new(),
            _ => format!(" hide {}", names.join(", ")),
        };
        let hidden = hide(self.c.program.reexports_hidden_by_imports(self.lib));
        out.line(format!("import '{file}'{hidden};"));
        for d in self
            .lib
            .info
            .directives
            .iter()
            .filter(|d| d.kind == DirectiveKind::Import)
        {
            let start = d.annotations.last().map_or(d.offset, |a| a.end);
            let text = trim(&self.lib.source[start..d.end]);
            let hidden = hide(self.c.program.imported_names_shadowed(self.lib, d));
            match text.rfind(';').filter(|_| !hidden.is_empty()) {
                Some(end) => out.line(format!(
                    "{}{hidden};",
                    text[..end].trim_end_matches(is_trimmed)
                )),
                None => out.line(text),
            }
        }
        let mut imports: Vec<&(String, String)> = self.generated_imports.iter().collect();
        imports.sort_by(|a, b| a.1.cmp(&b.1));
        for (uri, prefix) in imports {
            out.line(format!("import '{uri}' as {prefix};"));
        }
        for (uri, prefix) in &self.deferred_imports {
            out.line(format!("import '{uri}' deferred as {prefix};"));
        }
        if self.uses_compat {
            out.line("import 'package:ngx_next/src/compat/core/runtime.dart' as ngxc;");
        }
        if self.uses_web_types {
            out.line("import 'package:web/web.dart' as ngxw;");
        }
        for directive in self.names.borrow().directives() {
            out.line(directive);
        }
        out.line(format!("export '{file}';"));
        out.blank();
        out.raw(body);
        out.into_string()
    }

    fn add_init(
        &mut self,
        target: Option<Arc<Library>>,
        visited: &mut Vec<String>,
        calls: &mut Vec<String>,
    ) {
        let Some(target) = target else { return };
        if target.is_part || visited.contains(&target.uri) {
            return;
        }
        visited.push(target.uri.clone());
        if !self.meta_of(&target).is_empty() {
            let call = format!("{}ngxInit();", self.generated_prefix(&target));
            if !calls.contains(&call) {
                calls.push(call);
            }
            return;
        }
        for d in target
            .info
            .directives
            .iter()
            .filter(|d| d.kind == DirectiveKind::Export)
        {
            let next = self.c.program.load_directive(&target, d);
            self.add_init(next, visited, calls);
        }
    }

    fn meta_of(&mut self, lib: &Arc<Library>) -> Arc<LibraryMeta> {
        let meta = self.c.meta_of(lib);
        self.problems.extend(meta.fatal.iter().cloned());
        meta
    }

    /// The function that creates an instance, with the type arguments that
    /// respect the bounds of the class when none are given.
    fn factory(
        &mut self,
        m: &ClassMeta,
        type_arguments: Option<&str>,
        is_directive: bool,
    ) -> String {
        let regular = type_arguments.is_none().then(|| m.regular_type_arguments());
        let type_arguments =
            type_arguments.map_or_else(|| regular.flatten().unwrap_or_default(), str::to_string);
        let (name, info) = (m.name(), m.info());
        // The definition of an abstract class only serves its subclasses.
        let creates = |k: &Constructor| k.is_factory && k.name.is_none();
        let is_abstract = info.is_abstract() && !info.constructors.iter().any(creates);
        let Some(deps) = m.deps.as_ref().filter(|_| !is_abstract) else {
            return format!(
                "() => throw StateError({})",
                quoted(&format!("{name} cannot be created by DI"))
            );
        };
        let arguments = self.arguments(deps, None, is_directive);
        format!("() => {name}{type_arguments}({arguments})")
    }

    /// The arguments that inject `deps`, whose tokens are in the scope of `unit`.
    fn arguments(
        &mut self,
        deps: &[DependencyMeta],
        unit: Option<&Arc<Library>>,
        is_directive: bool,
    ) -> String {
        let mut positional = Vec::new();
        let mut named = Vec::new();
        for d in deps {
            let expr = self.dependency(d, unit, is_directive);
            if d.is_named {
                named.push(format!("{}: {expr}", d.name));
            } else {
                positional.push(expr);
            }
        }
        positional.append(&mut named);
        positional.join(", ")
    }

    fn dependency(
        &mut self,
        d: &DependencyMeta,
        unit: Option<&Arc<Library>>,
        is_directive: bool,
    ) -> String {
        if let Some(a) = &d.attribute_name {
            return format!("ngx.injectAttribute({})", quoted(a));
        }
        let mut options = String::new();
        for (set, text) in [
            (d.optional, ", optional: true"),
            (d.is_self, ", self: true"),
            (d.skip_self, ", skipSelf: true"),
            (d.host, ", host: true"),
        ] {
            if set {
                options.push_str(text);
            }
        }
        let compat = match d.compat_kind {
            Some(CompatDependencyKind::HostElement) => Some(format!(
                "ngxc.hostElement({})",
                if d.optional { "optional: true" } else { "" }
            )),
            Some(CompatDependencyKind::ComponentLoader) if is_directive => Some(
                "ngxc.ComponentLoader.forContainer(ngx.inject(ngx.ViewContainerRef))".to_string(),
            ),
            Some(CompatDependencyKind::Injector) => Some(format!(
                "ngxc.compatInjector(ngx.inject<ngx.Injector>(ngx.Injector{options}))"
            )),
            _ => None,
        };
        if let Some(code) = compat {
            self.uses_compat = true;
            return code;
        }
        let token = match (&d.unit, unit) {
            (Some(u), _) => self.source_text(u, &d.token),
            (None, Some(u)) => self.in_scope_of(u, &d.token),
            (None, None) => d.token.clone(),
        };
        let inject = format!("ngx.inject({token}{options})");
        if d.token_value {
            self.uses_compat = true;
            return format!("ngxc.multiValue({token}, {inject})");
        }
        inject
    }

    fn in_scope_of(&self, unit: &Arc<Library>, text: &str) -> String {
        let mut names = self.names.borrow_mut();
        names.in_scope_of(&self.c.program, unit, text, false, &[])
    }

    fn source_text(&self, unit: &Arc<Library>, text: &str) -> String {
        let mut names = self.names.borrow_mut();
        names.source_text(&self.c.program, unit, text)
    }

    fn check_public_target(&mut self, unit: &Library, name: &str, offset: usize) -> bool {
        let private = name.starts_with('_') || name.contains("._");
        if private {
            let message = format!(
                "'{name}' is private: AngularDart providers can only name public classes and functions"
            );
            self.problems.push(Problem::error(unit, offset, message));
        }
        !private
    }

    /// The statements that register what the providers of the library construct.
    fn compat_registrations(&mut self) -> Vec<String> {
        let (meta, c) = (self.meta, self.c);
        let mut scanner = ProviderScanner::new(&c.program);
        for d in meta.directives.iter().filter(|d| d.is_compat) {
            let view = d
                .component
                .as_ref()
                .and_then(|c| c.view_providers_expr.as_ref());
            for e in d.providers_expr.iter().chain(view) {
                scanner.scan(d.class.unit(), e);
            }
        }
        for i in &meta.injectors {
            scanner.scan(&i.unit, &i.providers);
        }
        let mut out = Vec::new();
        let mut local = Vec::new();
        for i in meta.injectables.iter().filter(|i| i.is_compat) {
            let name = i.class.name();
            if !name.starts_with('_') {
                local.push(name);
                out.push(format!(
                    "ngxc.registerClassFactory({name}, _{name}$factory);"
                ));
            }
        }
        for (_, class) in &scanner.classes {
            let (unit, name) = (&class.unit, class.info().name.as_str());
            if unit.owner().uri == self.lib.uri && local.contains(&name)
                || !self.check_public_target(unit, name, class.info().name_offset)
            {
                continue;
            }
            let Some(p) = provided_class(&c.program, class, &mut self.problems) else {
                continue;
            };
            let class = self.in_scope_of(unit, name);
            let ctor = p.constructor.map_or(String::new(), |c| format!(".{c}"));
            let arguments = self.arguments(&p.deps, Some(unit), false);
            out.push(format!(
                "ngxc.registerClassFactory({class}, () => {class}{ctor}({arguments}));"
            ));
        }
        for (_, f) in &scanner.functions {
            if !self.check_public_target(&f.unit, &f.name, 0) {
                continue;
            }
            let deps = provided_function(
                &c.program,
                &f.unit,
                &f.name,
                &f.parameters,
                &mut self.problems,
            );
            let Some(deps) = deps else { continue };
            let function = self.in_scope_of(&f.unit, &f.name);
            let arguments = self.arguments(&deps, Some(&f.unit), false);
            out.push(format!(
                "ngxc.registerFunctionFactory({function}, () => {function}({arguments}));"
            ));
        }
        self.uses_compat |= !out.is_empty();
        out
    }

    /// The AngularDart components with a public factory.
    fn compat_components(&self) -> impl Iterator<Item = &Arc<DirectiveMeta>> {
        self.meta
            .directives
            .iter()
            .filter(|d| d.is_component() && d.is_compat && !d.name().starts_with('_'))
    }

    /// Writes the factories of components and the generated injectors.
    fn compat_outputs(&mut self, w: &mut CodeWriter) {
        for d in self.compat_components() {
            let name = d.name();
            w.line(format!("/// The AngularDart factory of [{name}]."));
            w.line(format!(
                "const {name}NgFactory = ngxc.ComponentFactory<{}>({name}NgDef);",
                d.class.type_name()
            ));
            let source = d.class.info().type_parameters.as_deref();
            let parameters = parse_type_parameters(source).filter(|p| !p.is_empty());
            let (Some(parameters), Some(source)) = (parameters, source) else {
                w.line(format!(
                    "ngxc.ComponentFactory<{name}> create{name}Factory() => {name}NgFactory;"
                ));
                w.blank();
                continue;
            };
            let names: Vec<&str> = parameters.iter().map(|p| p.name.as_str()).collect();
            let arguments = format!("<{}>", names.join(", "));
            w.line(format!(
                "/// The factory of [{name}] with the given type arguments ([{name}NgFactory] is \
                 instantiated to bounds)."
            ));
            w.open(format!(
                "ngxc.ComponentFactory<{name}{arguments}> create{name}Factory{}()",
                trim(source)
            ));
            w.line(format!(
                "final (:factory, :template) = {name}NgTypeCtor{arguments}();"
            ));
            w.line(format!(
                "return ngxc.ComponentFactory.instantiated({name}NgDef.instantiated(factory: factory, \
                 template: template));"
            ));
            w.close();
            w.blank();
        }
        for i in &self.meta.injectors {
            let name = &i.name;
            w.line(format!("/// The injector of `@GenerateInjector` [{name}]."));
            w.open(format!(
                "ngxc.Injector {name}$Injector(ngxc.Injector parent)"
            ));
            w.line("ngxInit();");
            w.line(format!(
                "return ngxc.generatedInjector({}, parent);",
                i.providers_source
            ));
            w.close();
            w.blank();
        }
        let used = self.compat_components().next().is_some() || !self.meta.injectors.is_empty();
        self.uses_compat |= used;
    }

    /// The `.template.dart` library, which AngularDart code imports.
    fn companion(&self) -> Option<String> {
        let mut names: Vec<String> = self
            .compat_components()
            .flat_map(|d| {
                [
                    format!("{}NgFactory", d.name()),
                    format!("create{}Factory", d.name()),
                ]
            })
            .collect();
        let injectors = self.meta.injectors.iter();
        names.extend(injectors.map(|i| format!("{}$Injector", i.name)));
        if names.is_empty() {
            return None;
        }
        let file = self.lib.file_name();
        let mut w = CodeWriter::default();
        w.line("// GENERATED CODE - DO NOT MODIFY BY HAND.");
        w.line(format!(
            "// Generated by the ngx compiler from {file}: the AngularDart `.template.dart` library."
        ));
        w.blank();
        w.line(format!(
            "export '{}' show {};",
            generated_uri(file),
            names.join(", ")
        ));
        Some(w.into_string())
    }

    /// The path of a file in debug information.
    fn source_path(&self, unit: &Library) -> String {
        if unit.uri.starts_with("file:") {
            self.c
                .program
                .packages
                .package_relative_path(&unit.uri)
                .map_or_else(
                    || unit.file_name().to_string(),
                    |path| paths::escaped(&path).into_owned(),
                )
        } else {
            paths::escaped(&unit.uri).into_owned()
        }
    }

    fn type_alias(&mut self, m: &ClassMeta, w: &mut CodeWriter) {
        let alias = m.type_name();
        if alias == m.name() || self.type_aliases.iter().any(|n| n == m.name()) {
            return;
        }
        self.type_aliases.push(m.name().to_string());
        let arguments = m.instantiated_type_arguments().unwrap_or_default();
        w.line(format!("typedef {alias} = {}{arguments};", m.name()));
    }

    fn check_public(&mut self, m: &ClassMeta) -> bool {
        if !m.name().starts_with('_') {
            return true;
        }
        self.problems.push(Problem::error(
            m.unit(),
            m.info().name_offset,
            format!(
                "'{}' must be a public class: ngx generates its definition in a separate library",
                m.name()
            ),
        ));
        false
    }

    fn injectable(&mut self, m: &InjectableMeta, w: &mut CodeWriter) {
        self.type_alias(&m.class, w);
        if !self.check_public(&m.class) {
            return;
        }
        let (name, ty) = (m.class.name(), m.class.type_name());
        w.line(format!(
            "const {name}NgInjectable = ngx.InjectableDef<{ty}>("
        ));
        w.indent();
        w.line(format!("token: {name},"));
        w.line(format!("factory: _{name}$factory,"));
        w.line(format!(
            "providedIn: {},",
            m.provided_in.as_deref().map_or("null".to_string(), quoted)
        ));
        w.dedent();
        w.line(");");
        let body = match &m.use_source {
            Some(("useFactory", e)) => format!("ngx.typedValue(({e})())"),
            Some(("useExisting", e)) => format!("ngx.inject({e})"),
            Some(("useValue", e)) => format!("ngx.typedValue({e})"),
            Some((_, e)) => format!("{e}()"),
            None => format!("({})()", self.factory(&m.class, None, false)),
        };
        w.line(format!("{ty} _{name}$factory() => {body};"));
    }

    fn pipe(&mut self, m: &PipeMeta, w: &mut CodeWriter) {
        self.type_alias(&m.class, w);
        if !self.check_public(&m.class) {
            return;
        }
        let (name, ty) = (m.class.name(), m.class.type_name());
        let factory = self.factory(&m.class, None, false);
        w.line(format!("{ty} _{name}$factory() => ({factory})();"));
        w.line(format!(
            "const {name}NgPipe = ngx.PipeDef<{ty}>(type: {name}, name: {}, factory: _{name}$factory, pure: {});",
            quoted(&m.pipe_name),
            m.pure
        ));
    }

    fn directive(
        &mut self,
        m: &Arc<DirectiveMeta>,
        scope: Option<&CompilationScope>,
        w: &mut CodeWriter,
    ) {
        self.type_alias(&m.class, w);
        if !self.check_public(&m.class) {
            return;
        }
        let (name, ty) = (m.name(), m.class.type_name());
        let component = m.component.as_ref().zip(scope);
        let mut id = String::new();
        let mut compiled: Option<CompiledTemplate> = None;
        if let Some((_, scope)) = component {
            let identity = m
                .is_compat
                .then(|| format!("{}#{name}", self.source_path(m.class.unit())));
            id = compute_component_id(m, identity.as_deref()).unwrap_or_else(|e| {
                self.problems
                    .push(Problem::error(m.class.unit(), m.class.info().offset, e));
                String::new()
            });
            // Code of the template outside of any finer span maps to the class.
            let span = template_maps::is_recording().then(|| {
                let unit = m.class.unit();
                let start = units(&unit.source[..m.class.info().name_offset]);
                let file = Arc::new(TargetFile {
                    path: unit.path.clone(),
                    text: Arc::clone(&unit.source),
                });
                let target = Target {
                    file,
                    start,
                    end: start + units(name),
                };
                template_maps::open(target)
            });
            if let Some(Some((marker, _))) = &span {
                w.raw(marker);
            }
            let mut template = codegen::compile_component(
                self.c,
                m,
                scope,
                &self.names,
                w,
                &mut self.problems,
                &mut self.warnings,
            );
            if let Some(Some((_, id))) = span {
                w.raw(&template_maps::close(id));
            }
            self.uses_web_types |= template.uses_web_types;
            self.media.append(&mut template.media);
            compiled = Some(template);
        }
        if let Some((component, scope)) = component {
            self.check_directive_types(m, component, scope);
        }
        let host_bindings = codegen::compile_host_bindings(self.c, m, w, &mut self.problems);
        self.uses_web_types |= host_bindings.as_ref().is_some_and(|h| h.uses_web_types);
        self.uses_compat |= m.is_compat && host_bindings.is_some();
        let content_queries = codegen::compile_content_queries(m, w, &mut self.problems);
        let factory = self.factory(&m.class, None, m.is_compat);
        w.line(format!("{ty} _{name}$factory() => ({factory})();"));
        self.type_ctor(m, compiled.as_ref().map(|c| c.view_class.as_str()), w);
        w.line(format!(
            "const {name}NgDef = ngx.{}Def<{ty}>(",
            if component.is_some() {
                "Component"
            } else {
                "Directive"
            }
        ));
        w.indent();
        w.line(format!("type: {name},"));
        let default_selector = if component.is_some() {
            "ng-component"
        } else {
            ""
        };
        w.line(format!(
            "selector: {},",
            quoted(m.selector.as_deref().unwrap_or(default_selector))
        ));
        w.line(format!("factory: _{name}$factory,"));
        let list = |items: &[String]| {
            items
                .iter()
                .map(|s| quoted(s))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let export_as =
            (!m.export_as.is_empty()).then(|| format!("exportAs: [{}],", list(&m.export_as)));
        let providers = m
            .providers_source
            .as_ref()
            .map(|_| format!("providers: _{name}$providers,"));
        let host_bindings = host_bindings.map(|h| format!("hostBindings: {}.new,", h.name));
        let host_directives = self.host_directives_line(m);
        if let (Some((component, _)), Some(t)) = (component, &compiled) {
            let arguments = m.class.regular_type_arguments().unwrap_or_default();
            w.line(format!("template: {}{arguments}.new,", t.view_class));
            w.line(format!("id: {},", quoted(&id)));
            if !t.content_selectors.is_empty() {
                w.line(format!(
                    "ngContentSelectors: [{}],",
                    list(&t.content_selectors)
                ));
            }
            if !t.styles.is_empty() {
                w.line(format!("styles: [{}],", list(&t.styles)));
            }
            w.line(format!(
                "encapsulation: ngx.ViewEncapsulation.{},",
                t.encapsulation.name()
            ));
            host_bindings
                .iter()
                .chain(&host_directives)
                .for_each(|l| w.line(l));
            content_query_lines(content_queries.as_deref(), w);
            io_maps(m, w);
            // As in Angular 22, a component without `changeDetection` is OnPush,
            // unless `defaultChangeDetection` is `eager`; those of the
            // AngularDart dialect are checked always.
            if component
                .on_push
                .unwrap_or(!m.is_compat && !self.c.checks.eager_by_default)
            {
                w.line("onPush: true,");
            }
            export_as.iter().chain(&providers).for_each(|l| w.line(l));
            if component.view_providers_source.is_some() {
                w.line(format!("viewProviders: _{name}$viewProviders,"));
            }
            if m.is_compat && !m.visibility_all {
                w.line("localVisibility: true,");
            }
            if let Some(a) = &component.animations_source {
                w.line(format!("animations: {a},"));
            }
            if let Some((library, class)) = &m.animated_superclass {
                let prefix = self.generated_prefix(library);
                w.line(format!("animatedSuperclass: {prefix}{class}NgDef,"));
            }
            w.line("ngxInit: ngxInit,");
        } else {
            io_maps(m, w);
            export_as
                .iter()
                .chain(&providers)
                .chain(&host_bindings)
                .chain(&host_directives)
                .for_each(|l| w.line(l));
            content_query_lines(content_queries.as_deref(), w);
        }
        w.line(format!(
            "debugInfo: ngx.ngDevModeEnabled ? _{name}$debugInfo : null,"
        ));
        w.dedent();
        w.line(");");
        self.set_input(m, w);
        self.debug_info(m, w);
        if let Some(s) = &m.providers_source {
            self.providers(m, "providers", s, m.providers_expr.as_ref(), w);
        }
        if let Some((c, _)) = component
            && let Some(s) = &c.view_providers_source
        {
            self.providers(m, "viewProviders", s, c.view_providers_expr.as_ref(), w);
        }
    }

    /// The function of `providers` or `viewProviders`.
    fn providers(
        &mut self,
        m: &DirectiveMeta,
        kind: &str,
        source: &str,
        e: Option<&ConstExpr>,
        w: &mut CodeWriter,
    ) {
        let name = m.name();
        let header = format!("List<Object> _{name}${kind}()");
        if m.is_compat {
            self.uses_compat = true;
            w.open(header);
            w.line("ngxInit();");
            let view = m.component.as_ref();
            let view = view.and_then(|c| c.view_providers_source.as_deref());
            w.line(match (&m.providers_source, view) {
                (Some(own), Some(view)) if kind == "viewProviders" => {
                    format!("return ngxc.componentViewProviders({own}, {view});")
                }
                (Some(own), Some(view)) => {
                    format!("return ngxc.componentProviders({own}, {view});")
                }
                _ => format!("return ngxc.compatProviders({source});"),
            });
            w.close();
            return;
        }
        let registrations = e.map_or_else(Vec::new, |e| self.unregistered_injectables(m, e));
        if registrations.is_empty() {
            w.line(format!("{header} => ngx.flattenProviders({source});"));
            return;
        }
        w.open(header);
        for d in registrations {
            w.line(format!("ngx.registerInjectable({d});"));
        }
        w.line(format!("return ngx.flattenProviders({source});"));
        w.close();
    }

    /// The definitions of the `@Injectable(providedIn: null)` classes that a
    /// list of providers names as types. `ngxInit` does not register them, so
    /// that those that nothing provides can be removed.
    fn unregistered_injectables(&mut self, m: &DirectiveMeta, e: &ConstExpr) -> Vec<String> {
        let mut scanner = ProviderScanner::new(&self.c.program);
        scanner.scan(m.class.unit(), e);
        let mut out = Vec::new();
        for (_, class) in scanner.classes {
            let library = class.unit.owner();
            let name = &class.info().name;
            let meta = self.meta_of(&library);
            if meta
                .injectables
                .iter()
                .any(|i| i.class.name() == name && i.provided_in.is_none())
            {
                out.push(format!(
                    "{}{name}NgInjectable",
                    self.generated_prefix(&library)
                ));
            }
        }
        out
    }

    fn set_input(&self, m: &DirectiveMeta, w: &mut CodeWriter) {
        let (name, ty) = (m.name(), m.class.type_name());
        let mut reader = |kind: &str, cases: &[String]| {
            w.line(format!(
                "Object? _{name}$read{kind}({ty} instance, String name) => switch (name) {{ {}, _ => null }};",
                cases.join(", ")
            ));
        };
        if !m.outputs.is_empty() {
            let cases: Vec<String> = m
                .outputs
                .iter()
                .map(|o| {
                    let binding = quoted(&o.binding_property_name);
                    format!("{binding} => instance.{}", o.class_property_name)
                })
                .collect();
            reader("Output", &cases);
        }
        if m.inputs.is_empty() {
            return;
        }
        let readable: Vec<String> = m
            .inputs
            .iter()
            .filter(|i| m.is_component() && m.is_readable(i))
            .map(|i| {
                format!(
                    "{} => instance.{}{}",
                    quoted(&i.binding_property_name),
                    i.class_property_name,
                    if i.is_signal() { "()" } else { "" }
                )
            })
            .collect();
        if !readable.is_empty() {
            reader("Input", &readable);
        }
        for i in m.inputs.iter().filter(|i| !i.is_signal()) {
            let (Some(source), Some(unit)) = (&i.transform_source, &i.transform_unit) else {
                continue;
            };
            let source = self.source_text(unit, source);
            let constant = i.transform_constant();
            w.line(format!("const {name}{constant} = {source};"));
            w.line(format!(
                "Object? _{name}$transform${}(Object? value) => {name}{constant}(ngx.typedValue(value));",
                i.class_property_name
            ));
        }
        w.open(format!(
            "void _{name}$setInput({ty} instance, String name, Object? value)"
        ));
        w.open("switch (name)");
        for i in &m.inputs {
            w.line(format!("case {}:", quoted(&i.binding_property_name)));
            w.indent();
            if i.is_signal() {
                w.line(format!(
                    "instance.{}.applyValue(ngx.typedValue(value));",
                    i.class_property_name
                ));
            } else {
                w.line(format!(
                    "instance.{} = ngx.typedValue(value);",
                    i.class_property_name
                ));
            }
            w.dedent();
        }
        w.close();
        w.close();
    }

    fn type_ctor(&mut self, m: &DirectiveMeta, view_class: Option<&str>, w: &mut CodeWriter) {
        let inputs = m.type_ctor_inputs();
        let source = m.class.info().type_parameters.as_deref();
        let (true, Some(params), Some(source)) =
            (m.has_type_ctor(), parse_type_parameters(source), source)
        else {
            return;
        };
        let name = m.name();
        let type_params = trim(source);
        let names: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
        let type_args = format!("<{}>", names.join(", "));
        let mut witnesses = Vec::new();
        for i in inputs {
            let program = &self.c.program;
            let ty = i.scope.as_ref().map(|s| {
                let mut names = self.names.borrow_mut();
                s.resolve(&i.ty, &mut |unit, text, parameters| {
                    names.inherited_type(program, unit, text, parameters)
                })
            });
            let ty = ty.as_deref().unwrap_or(&i.ty);
            witnesses.push(format!("ngx.TypeWitness<{ty}>? {}", i.parameter));
            if let Some(b) = &i.bound_type {
                witnesses.push(format!("ngx.TypeWitness<{b}>? {}", i.bound_parameter()));
            }
        }
        let parameters = if witnesses.is_empty() {
            "()".to_string()
        } else {
            format!("({{{}}})", witnesses.join(", "))
        };
        let factory = self.factory(&m.class, Some(&type_args), m.is_compat);
        w.line(format!(
            "{name}{type_args} _{name}$factoryOf{type_params}() => ({factory})();"
        ));
        w.line(format!(
            "/// Type constructor of [{name}]: infers its type arguments from the bound inputs."
        ));
        match view_class {
            None => w.line(format!(
                "{name}{type_args} Function() {name}NgTypeCtor{type_params}{parameters} => _{name}$factoryOf{type_args};"
            )),
            Some(view) => {
                let ty = m.class.type_name();
                w.line(format!(
                    "({{{name}{type_args} Function() factory, ngx.ComponentView<{ty}> Function(ngx.ComponentRef<{ty}>) \
                     template}}) {name}NgTypeCtor{type_params}{parameters} => \
                     (factory: _{name}$factoryOf{type_args}, template: {view}{type_args}.new);"
                ));
            }
        }
    }

    /// Reports the entries of `directiveTypes` about no directive of the scope
    /// (ngcompiler's `UnusedDirectiveTypeError`) or about one that takes no type
    /// arguments.
    fn check_directive_types(
        &mut self,
        m: &DirectiveMeta,
        component: &ComponentMeta,
        scope: &CompilationScope,
    ) {
        for ty in &component.directive_types {
            let name = &ty.directive.name;
            let directive = scope.directives.iter().find(|d| ty.types(&d.meta));
            let message = match directive {
                None => format!(
                    "Entry in \"directiveTypes\" missing corresponding entry in \"directives\" for \"{name}\""
                ),
                Some(d) if !d.meta.class.is_generic() => format!(
                    "Expected a generic type to be used as a type argument of \"Typed\", but \"{name}\" is not generic"
                ),
                Some(d) if !d.meta.has_type_ctor() => format!(
                    "\"{name}\" cannot be typed by \"directiveTypes\": it is not an AngularDart directive"
                ),
                Some(_) => continue,
            };
            self.problems
                .push(Problem::coded(m.class.unit(), ty.offset, "NG2012", message));
        }
    }

    fn debug_info(&mut self, m: &DirectiveMeta, w: &mut CodeWriter) {
        struct Prop {
            name: String,
            read: bool,
            write: bool,
            getter: bool,
        }
        fn find(props: &mut Vec<Prop>, name: &str) -> usize {
            props
                .iter()
                .position(|p| p.name == name)
                .unwrap_or_else(|| {
                    props.push(Prop {
                        name: name.to_string(),
                        read: false,
                        write: false,
                        getter: false,
                    });
                    props.len() - 1
                })
        }
        fn add_class(
            program: &Program,
            from: &Arc<Library>,
            class: &ClassRef,
            seen: &mut Vec<ClassRef>,
            props: &mut Vec<Prop>,
        ) -> Result<(), ProgramError> {
            if seen.iter().any(|s| s.same(class)) {
                return Ok(());
            }
            seen.push(class.clone());
            let info = class.info();
            for t in info.superclass.iter().chain(&info.mixins) {
                let name = trim(t.split('<').next().unwrap_or(""));
                if let Some(Declaration {
                    library,
                    class: Some(c),
                    ..
                }) = program.resolve_dotted(from, name)?
                {
                    add_class(program, &library, &c, seen, props)?;
                }
            }
            for f in info
                .fields
                .iter()
                .filter(|f| !f.is_static && !f.is_const && !f.name.starts_with('_'))
            {
                let i = find(props, &f.name);
                props[i] = Prop {
                    name: f.name.clone(),
                    read: true,
                    write: !f.is_final,
                    getter: false,
                };
            }
            for x in info
                .methods
                .iter()
                .filter(|x| !x.is_static && !x.name.starts_with('_'))
            {
                match x.kind {
                    MethodKind::Getter => {
                        let i = find(props, &x.name);
                        props[i].read = true;
                        props[i].getter = true;
                    }
                    MethodKind::Setter => {
                        let i = find(props, &x.name);
                        props[i].write = true;
                    }
                    _ => {}
                }
            }
            Ok(())
        }
        let (name, ty, unit) = (m.name(), m.class.type_name(), m.class.unit());
        let line = unit.source[..m.class.info().name_offset]
            .matches('\n')
            .count()
            + 1;
        let path = self.source_path(unit);
        w.line(format!(
            "const _{name}$debugInfo = ngx.ClassDebugInfo(className: {}, filePath: {}, lineNumber: {line}, \
             properties: _{name}$debugProps);",
            quoted(name),
            quoted(&path)
        ));
        let mut props = Vec::new();
        if let Err(e) = add_class(
            &self.c.program,
            self.lib,
            &m.class.class,
            &mut Vec::new(),
            &mut props,
        ) {
            self.problems
                .push(Problem::error(unit, m.class.info().offset, e.0));
        }
        w.open(format!("List<ngx.DebugProperty> _{name}$debugProps()"));
        w.line("return [");
        w.indent();
        for p in props.iter().filter(|p| p.read) {
            let n = &p.name;
            let write = if p.write {
                format!(", write: (o, v) {{ (o as {ty}).{n} = ngx.typedValue(v); }}")
            } else {
                String::new()
            };
            let getter = if p.getter { ", isGetter: true" } else { "" };
            w.line(format!(
                "ngx.DebugProperty({}, (o) => (o as {ty}).{n}{write}{getter}),",
                quoted(n)
            ));
        }
        w.dedent();
        w.line("];");
        w.close();
    }

    fn scope_entry(
        &mut self,
        meta: &Arc<DirectiveMeta>,
        prefix: String,
        origin: Origin,
    ) -> ScopeEntry {
        let host_directives = self
            .host_directives(|r| r.resolve(meta))
            .into_iter()
            .map(|used| HostDirectiveEntry {
                prefix: self.generated_prefix(&used.meta.class.library),
                deferred: None,
                used,
            })
            .collect();
        ScopeEntry {
            meta: Arc::clone(meta),
            prefix,
            origin,
            host_directives,
            is_host_directive: false,
        }
    }

    fn host_directives<T>(&mut self, f: impl FnOnce(&mut Resolver<'_>) -> T) -> T {
        f(&mut Resolver {
            program: &self.c.program,
            meta_of: &mut |l| self.meta_of(l),
        })
    }

    /// The `hostDirectives` argument of a definition, which serves the
    /// directives created outside a template.
    fn host_directives_line(&mut self, m: &DirectiveMeta) -> Option<String> {
        if m.host_directives.is_empty() {
            return None;
        }
        let mut problems = Vec::new();
        self.host_directives(|r| r.validate(m, &mut problems));
        self.problems.append(&mut problems);
        let map = |names: &OrderedMap| {
            let pairs: Vec<String> = names
                .0
                .iter()
                .map(|(k, v)| format!("{}: {}", quoted(k), quoted(v)))
                .collect();
            format!("{{{}}}", pairs.join(", "))
        };
        let mut entries = Vec::new();
        for config in &m.host_directives {
            let Some(d) = self
                .host_directives(|r| r.directive_of(config))
                .filter(|d| !d.is_component())
            else {
                continue;
            };
            let prefix = self.generated_prefix(&d.class.library);
            let mut entry = format!("ngx.HostDirectiveDef({prefix}{}NgDef", d.name());
            for (kind, names) in [("inputs", &config.inputs), ("outputs", &config.outputs)] {
                if !names.0.is_empty() {
                    entry.push_str(&format!(", {kind}: {}", map(names)));
                }
            }
            entry.push(')');
            entries.push(entry);
        }
        (!entries.is_empty()).then(|| format!("hostDirectives: [{}],", entries.join(", ")))
    }

    fn resolve_scope(&mut self, m: &Arc<DirectiveMeta>) -> CompilationScope {
        let mut scope = CompilationScope::default();
        let own = self.scope_entry(m, String::new(), Origin::default());
        scope.directives.push(own);
        for e in m.component.iter().flat_map(|c| &c.imports) {
            let lib = Arc::clone(self.lib);
            self.scope_element(m, &mut scope, &lib, e, e.offset, true);
        }
        scope
    }

    fn scope_element(
        &mut self,
        m: &Arc<DirectiveMeta>,
        scope: &mut CompilationScope,
        unit: &Arc<Library>,
        e: &ConstExpr,
        at: usize,
        direct: bool,
    ) {
        let report = if Arc::ptr_eq(unit, self.lib) {
            e.offset
        } else {
            at
        };
        match &e.kind {
            ExprKind::List(elements, _) => {
                for el in elements {
                    self.scope_element(m, scope, unit, el, at, false);
                }
                return;
            }
            ExprKind::Spread(inner) => return self.scope_element(m, scope, unit, inner, at, false),
            _ => {}
        }
        let mut error = |message: String| {
            self.problems
                .push(Problem::error(m.class.unit(), report, message))
        };
        let Some((prefix, name)) = identifier_of(e) else {
            return error("Unsupported entry in imports".to_string());
        };
        match self.c.program.resolve(unit, name, prefix) {
            Ok(Some(decl)) => {
                let import = direct.then(|| ImportRef {
                    prefix: prefix.map(str::to_string),
                    name: name.to_string(),
                    offset: e.offset,
                    end: e.end,
                });
                self.scope_declaration(m, scope, decl, report, import);
            }
            Ok(None) => error(format!(
                "Cannot resolve '{name}' in imports of {}",
                m.name()
            )),
            Err(e) => error(e.0),
        }
    }

    fn scope_declaration(
        &mut self,
        m: &Arc<DirectiveMeta>,
        scope: &mut CompilationScope,
        decl: Declaration,
        at: usize,
        import: Option<ImportRef>,
    ) {
        let meta = self.meta_of(&decl.library);
        let mut found = false;
        for d in meta.directives.iter().filter(|d| d.name() == decl.name) {
            found = true;
            if let Some(e) = scope
                .directives
                .iter_mut()
                .find(|e| Arc::ptr_eq(&e.meta, d))
            {
                // Another entry needs it too, so it cannot load later.
                e.origin.import = None;
            } else {
                let prefix = self.generated_prefix(&decl.library);
                let origin = Origin {
                    import: import.clone(),
                    deferred: None,
                };
                let entry = self.scope_entry(d, prefix, origin);
                scope.directives.push(entry);
            }
        }
        for p in meta.pipes.iter().filter(|p| p.class.name() == decl.name) {
            found = true;
            let previous = scope.pipes.iter_mut().find(|(n, _)| *n == p.pipe_name);
            let repeated = previous
                .as_ref()
                .is_some_and(|(_, e)| Arc::ptr_eq(&e.meta, p));
            let origin = Origin {
                import: import.clone().filter(|_| !repeated),
                deferred: None,
            };
            let entry = PipeEntry {
                meta: Arc::clone(p),
                prefix: self.generated_prefix(&decl.library),
                origin,
            };
            match previous {
                Some(e) => e.1 = entry,
                None => scope.pipes.push((p.pipe_name.clone(), entry)),
            }
        }
        if found {
            return;
        }
        let mut units = vec![Arc::clone(&decl.library)];
        units.extend(self.c.program.parts_of(&decl.library));
        match decl.kind {
            DeclarationKind::Typedef => {
                if let Some(target) = self.typedef_target(&units, &decl.name) {
                    return self.scope_declaration(m, scope, target, at, import);
                }
            }
            DeclarationKind::Variable => {
                for unit in &units {
                    for v in unit.info.variables.iter().filter(|v| v.name == decl.name) {
                        let Some(elements) = v.initializer.as_ref().and_then(ConstExpr::as_list)
                        else {
                            continue;
                        };
                        for el in elements {
                            self.scope_element(m, scope, unit, el, at, false);
                        }
                        found = true;
                    }
                }
            }
            _ => {}
        }
        if !found {
            let message = format!(
                "'{}' is not a component, directive or pipe and cannot be imported by {}",
                decl.name,
                m.name()
            );
            self.problems
                .push(Problem::error(m.class.unit(), at, message));
        }
    }

    fn typedef_target(&self, units: &[Arc<Library>], name: &str) -> Option<Declaration> {
        let (unit, t) = units
            .iter()
            .find_map(|u| Some((u, u.info.typedefs.iter().find(|t| t.name == name)?)))?;
        let m = TYPEDEF_TARGET.captures(&unit.source[t.offset..t.end])?;
        let target = self
            .c
            .program
            .resolve(unit, &m[2], m.get(1).map(|p| p.as_str()))
            .ok()??;
        (target.kind == DeclarationKind::Class).then_some(target)
    }
}

fn content_query_lines(name: Option<&str>, w: &mut CodeWriter) {
    if let Some(n) = name {
        w.line(format!("createContentQuery: {n}Create,"));
        w.line(format!("refreshContentQuery: {n}Refresh,"));
    }
}

fn io_maps(m: &DirectiveMeta, w: &mut CodeWriter) {
    let pair = |a: &str, b: &str| format!("{}: {}", quoted(a), quoted(b));
    if !m.inputs.is_empty() {
        let pairs: Vec<String> = m
            .inputs
            .iter()
            .map(|i| pair(&i.binding_property_name, &i.class_property_name))
            .collect();
        w.line(format!("inputs: {{{}}},", pairs.join(", ")));
        w.line(format!("setInput: _{}$setInput,", m.name()));
        if m.is_component() && m.inputs.iter().any(|i| m.is_readable(i)) {
            w.line(format!("readInput: _{}$readInput,", m.name()));
        }
        let transforms: Vec<String> = m
            .inputs
            .iter()
            .filter(|i| i.has_decorator_transform())
            .map(|i| {
                format!(
                    "{}: _{}$transform${}",
                    quoted(&i.binding_property_name),
                    m.name(),
                    i.class_property_name
                )
            })
            .collect();
        if !transforms.is_empty() {
            w.line(format!("inputTransforms: {{{}}},", transforms.join(", ")));
        }
    }
    if !m.outputs.is_empty() {
        w.line(format!("readOutput: _{}$readOutput,", m.name()));
        let pairs: Vec<String> = m
            .outputs
            .iter()
            .map(|o| pair(&o.binding_property_name, &o.class_property_name))
            .collect();
        w.line(format!("outputs: {{{}}},", pairs.join(", ")));
    }
}
