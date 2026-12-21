//! Code of component views.

mod checks;
pub(crate) mod defer_usage;
mod expression;
mod host;
mod i18n;
mod less;
mod locations;
pub(crate) mod lowering;
mod members;
mod node_modules;
pub(crate) mod sass;
mod shadow_css;
pub(crate) mod style_resources;
pub(crate) mod styles;
mod view;
pub mod writer;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use rustc_hash::{FxHashMap, FxHashSet};

use defer_usage::DeferUsage;
use locations::{Location, Locations};
use style_resources::Media;

use crate::diagnostics::{Problem, private_query_message};
use crate::emit::{CompilationScope, Compiler};
use crate::expr::{Position, Span};
use crate::fingerprint::{self, FileState};
use crate::metadata::{DirectiveMeta, Encapsulation};
use crate::program::PackageResolver;
use crate::source_names::SourceNames;
use crate::template::ml::TemplateError;
use crate::template::{self, Template};
use crate::template_maps::{Target, TargetFile};
use writer::CodeWriter;

/// The template of a component and where it comes from.
pub(crate) struct TemplateInfo {
    /// The template file. `None` for an inline template.
    path: Option<String>,
    /// The template file when it was read.
    state: FileState,
    text: String,
    parsed: Result<Template, TemplateError>,
    locations: OnceLock<Locations>,
    /// The file that the template maps name, with its text.
    target: OnceLock<Arc<TargetFile>>,
}

impl TemplateInfo {
    /// The source of the template, without the escapes of a literal.
    fn text(&self) -> &str {
        &self.text
    }

    fn locations(&self, m: &DirectiveMeta) -> &Locations {
        self.locations.get_or_init(|| match &self.path {
            Some(_) => Locations::new(&self.text, &self.text, None),
            None => {
                let component = m.component.as_ref();
                let literal = component.and_then(|c| c.template.as_ref());
                Locations::new(&m.class.unit().source, &self.text, literal)
            }
        })
    }

    /// Where a place of the template is in the file that holds it.
    fn location(&self, m: &DirectiveMeta, at: Position) -> Location {
        self.locations(m).of(&self.text, at)
    }

    /// Where `span` of the template is in the file that holds it, for the
    /// template map (`spanTarget`).
    fn span_target(&self, m: &DirectiveMeta, span: Span) -> Target {
        self.target_between(m, span.start(), span.end())
    }

    /// [`Self::span_target`] of the range from `start` to `end`.
    fn target_between(&self, m: &DirectiveMeta, start: Position, end: Position) -> Target {
        let locations = self.locations(m);
        let start = locations.start(&self.text, start);
        let end = locations.end(&self.text, end);
        let file = self.target.get_or_init(|| {
            let text = match &self.path {
                Some(_) => Arc::from(self.text.as_str()),
                None => Arc::clone(&m.class.unit().source),
            };
            let path = self.file(m).to_string();
            Arc::new(TargetFile { path, text })
        });
        Target {
            file: Arc::clone(file),
            start,
            end,
        }
    }

    /// The file that holds the template.
    fn file<'p>(&'p self, m: &'p DirectiveMeta) -> &'p str {
        self.path.as_deref().unwrap_or(&m.class.unit().path)
    }

    /// A problem at a place of the template.
    fn problem(
        &self,
        m: &DirectiveMeta,
        at: impl Into<Position>,
        message: String,
        unsupported: bool,
    ) -> Problem {
        let location = self.location(m, at.into());
        Problem {
            message,
            path: self.file(m).to_string(),
            line: location.line + 1,
            column: location.column + 1,
            unsupported,
            code: None,
            is_warning: false,
        }
    }

    fn error(&self, m: &DirectiveMeta, e: &TemplateError) -> Problem {
        self.problem(m, e.offset, e.message.clone(), e.unsupported)
    }
}

/// Files and what they were.
pub(crate) type Resources = FxHashMap<String, FileState>;

thread_local! {
    static RESOURCES: RefCell<Option<Resources>> = const { RefCell::new(None) };
}

/// Notes that the library being compiled depends on the file at `path`,
/// whether or not it exists, which had `state` before it was used.
pub(crate) fn record_resource(path: &str, state: FileState) {
    RESOURCES.with_borrow_mut(|r| {
        if let Some(r) = r {
            let known = r.entry(path.to_string()).or_insert(state);
            *known = known.merge(state);
        }
    });
}

/// Reads a file that the library being compiled depends on.
pub(crate) fn read_resource(path: &str) -> Option<String> {
    let (state, text) = fingerprint::read_text(Path::new(path));
    record_resource(path, state);
    text
}

/// Runs `f` and returns the resources that it depended on too.
pub(crate) fn with_resources<T>(f: impl FnOnce() -> T) -> (T, Resources) {
    RESOURCES.set(Some(Resources::default()));
    let result = f();
    (result, RESOURCES.take().unwrap_or_default())
}

/// Parsed templates shared by the libraries of a program.
#[derive(Default)]
pub struct TemplateCache {
    templates: Mutex<FxHashMap<String, Arc<TemplateInfo>>>,
    /// Whether the line endings of the ICU messages of template files are
    /// normalized. Those of inline templates always are.
    pub(crate) normalize_icus: bool,
}

impl TemplateCache {
    /// The template of a component.
    fn get(
        &self,
        packages: &PackageResolver,
        m: &DirectiveMeta,
    ) -> Result<Arc<TemplateInfo>, Problem> {
        let lock = || {
            self.templates
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        };
        let key = format!("{}#{}", m.class.library.uri, m.name());
        if let Some(t) = lock().get(&key) {
            // Every library that reads the template depends on it.
            if let Some(path) = &t.path {
                record_resource(path, t.state);
            }
            return Ok(Arc::clone(t));
        }
        let (unit, at) = (m.class.unit(), m.class.info().offset);
        let component = m.component.as_ref();
        let mut state = FileState::MISSING;
        let (path, text) = if let Some(t) = component.and_then(|c| c.template.as_ref()) {
            (None, t.value.clone())
        } else if let Some(url) = component.and_then(|c| c.template_url.as_ref()) {
            let missing = || {
                Problem::error(
                    unit,
                    at,
                    format!("Could not read template '{url}' of {}", m.name()),
                )
            };
            let path = packages.resource_path(unit, url).ok_or_else(missing)?;
            let text;
            (state, text) = fingerprint::read_text(Path::new(&path));
            record_resource(&path, state);
            (Some(path), text.ok_or_else(missing)?)
        } else {
            return Err(Problem::error(
                unit,
                at,
                format!("Component {} is missing a template", m.name()),
            ));
        };
        let preserve = component.is_some_and(|c| c.preserve_whitespaces);
        let normalize = path.is_none() || self.normalize_icus;
        let parsed = template::parse(&text, preserve, m.is_compat, normalize);
        let info = Arc::new(TemplateInfo {
            path,
            state,
            text,
            parsed,
            locations: OnceLock::new(),
            target: OnceLock::new(),
        });
        Ok(Arc::clone(lock().entry(key).or_insert(info)))
    }

    /// Forgets the templates of the libraries in `uris`.
    pub(crate) fn forget(&mut self, uris: &FxHashSet<String>) {
        self.templates
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|key, _| {
                key.rsplit_once('#')
                    .is_none_or(|(uri, _)| !uris.contains(uri))
            });
    }

    /// Forgets the templates read from the files in `paths`.
    pub(crate) fn forget_files(&mut self, paths: &FxHashSet<PathBuf>) {
        self.templates
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|_, t| {
                t.path
                    .as_deref()
                    .is_none_or(|path| !paths.contains(Path::new(path)))
            });
    }

    /// The content slots of a component.
    fn content_selectors(
        &self,
        packages: &PackageResolver,
        m: &DirectiveMeta,
    ) -> Result<Vec<String>, Problem> {
        let info = self.get(packages, m)?;
        match &info.parsed {
            Ok(t) => Ok(t.content_selectors.clone()),
            Err(e) => Err(info.error(m, e)),
        }
    }
}

/// What the definition of a component needs from its template.
pub struct CompiledTemplate {
    pub view_class: String,
    pub content_selectors: Vec<String>,
    pub styles: Vec<String>,
    /// The files that the styles name.
    pub media: Vec<Media>,
    pub encapsulation: Encapsulation,
    /// Whether the views name classes of `package:web`.
    pub uses_web_types: bool,
}

/// What the `@defer` blocks of a component use. `None` without such blocks.
pub(crate) fn analyze_defer_usage(
    c: &Compiler,
    m: &DirectiveMeta,
    scope: &CompilationScope,
) -> Option<DeferUsage> {
    let info = c.templates.get(&c.program.packages, m).ok()?;
    defer_usage::analyze(&info.parsed.as_ref().ok()?.nodes, scope)
}

/// Writes the view classes of a component.
pub(crate) fn compile_component(
    c: &Compiler,
    m: &Arc<DirectiveMeta>,
    scope: &CompilationScope,
    names: &RefCell<SourceNames>,
    out: &mut CodeWriter,
    problems: &mut Vec<Problem>,
    warnings: &mut Vec<Problem>,
) -> CompiledTemplate {
    let mut compiled = CompiledTemplate {
        view_class: String::new(),
        content_selectors: Vec::new(),
        styles: Vec::new(),
        media: Vec::new(),
        encapsulation: Encapsulation::None,
        uses_web_types: false,
    };
    let info = match c.templates.get(&c.program.packages, m) {
        Ok(i) => i,
        Err(p) => {
            problems.push(p);
            return compiled;
        }
    };
    let template = match &info.parsed {
        Ok(t) => t,
        Err(e) => {
            problems.push(info.error(m, e));
            return compiled;
        }
    };
    problems.extend(template.unsupported.iter().map(|e| info.error(m, e)));
    let styles = styles::compile(c, m, &info, template, (problems, warnings));
    compiled.styles = styles.sheets;
    compiled.media = styles.media;
    compiled.encapsulation = styles.encapsulation;
    compiled
        .content_selectors
        .clone_from(&template.content_selectors);
    let applied = view::AppliedDirectives::default();
    (compiled.view_class, compiled.uses_web_types) =
        view::Component::new(c, m, scope, names, &info, &applied, (problems, warnings))
            .compile(&template.nodes, out);
    compiled
}

/// The host bindings class of a directive.
pub(crate) struct HostBindings {
    pub name: String,
    /// Whether it names classes of `package:web`.
    pub uses_web_types: bool,
}

/// Writes the host bindings class of a directive.
pub(crate) fn compile_host_bindings(
    c: &Compiler,
    m: &DirectiveMeta,
    out: &mut CodeWriter,
    problems: &mut Vec<Problem>,
) -> Option<HostBindings> {
    host::compile(c, m, out, problems)
}

/// Writes the content query functions of a directive and returns their prefix.
pub fn compile_content_queries(
    m: &DirectiveMeta,
    out: &mut CodeWriter,
    problems: &mut Vec<Problem>,
) -> Option<String> {
    let queries = &m.content_queries;
    if queries.is_empty() {
        return None;
    }
    let (name, ty) = (format!("_{}$contentQuery", m.name()), m.class.type_name());
    for q in queries.iter().filter(|q| q.property_name.starts_with('_')) {
        let message = private_query_message(&q.property_name, m.name());
        let at = m.class.info().offset;
        problems.push(Problem::coded(m.class.unit(), at, "NGX0003", message));
    }
    out.open(format!(
        "ngx.Query<Object?> {name}Create(int index, {ty} instance, \
         void Function(List<Object?> out) collect, ngx.View view)"
    ));
    out.open("switch (index)");
    for (i, q) in queries.iter().enumerate() {
        let ty = if q.is_signal {
            "Object?".to_string()
        } else {
            members::query_result_type(m, q)
        };
        let distinct = if q.emit_distinct_changes_only {
            ""
        } else {
            ", emitDistinctChangesOnly: false"
        };
        out.line(format!("case {i}:"));
        out.line(format!("  final q = ngx.Query<{ty}>(collect{distinct});"));
        if q.is_signal {
            out.line(format!(
                "  ngx.bindQuerySignal(instance.{}, q, view);",
                q.property_name
            ));
        }
        out.line("  return q;");
    }
    out.close();
    out.line("throw RangeError.index(index, const <Object?>[], 'index');");
    out.close();
    out.open(format!(
        "void {name}Refresh(int index, {ty} instance, ngx.Query<Object?> query)"
    ));
    out.open("switch (index)");
    for (i, q) in queries.iter().enumerate().filter(|(_, q)| !q.is_signal) {
        let target = format!("instance.{}", q.property_name);
        out.line(format!("case {i}:"));
        out.line(format!(
            "  final q = query as ngx.Query<{}>;",
            members::query_result_type(m, q)
        ));
        out.line(format!(
            "  if (q.refresh()) {}",
            members::query_assign(m, q, &target, "q.list")
        ));
    }
    out.close();
    out.close();
    out.blank();
    Some(name)
}
