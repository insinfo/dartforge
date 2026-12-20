//! Code of component views.

mod checks;
pub(crate) mod defer_usage;
mod expression;
mod host;
mod i18n;
mod locations;
mod members;
pub(crate) mod sass;
mod shadow_css;
mod styles;
mod view;
pub mod writer;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use rustc_hash::{FxHashMap, FxHashSet};

use defer_usage::DeferUsage;
use locations::{Location, Locations};

use crate::diagnostics::Problem;
use crate::emit::{CompilationScope, Compiler, resource_path};
use crate::expr::Position;
use crate::metadata::{DirectiveMeta, Encapsulation};
use crate::program::PackageResolver;
use crate::source_names::SourceNames;
use crate::template::ml::TemplateError;
use crate::template::{self, Template};
use writer::CodeWriter;

/// The template of a component and where it comes from.
pub(crate) struct TemplateInfo {
    /// The template file. `None` for an inline template.
    path: Option<String>,
    text: String,
    parsed: Result<Template, TemplateError>,
    locations: OnceLock<Locations>,
}

impl TemplateInfo {
    /// The source of the template, without the escapes of a literal.
    fn text(&self) -> &str {
        &self.text
    }

    /// Where a place of the template is in the file that holds it.
    fn location(&self, m: &DirectiveMeta, at: Position) -> Location {
        self.locations
            .get_or_init(|| match &self.path {
                Some(_) => Locations::new(&self.text, &self.text, None),
                None => {
                    let component = m.component.as_ref();
                    let literal = component.and_then(|c| c.template.as_ref());
                    Locations::new(&m.class.unit().source, &self.text, literal)
                }
            })
            .of(&self.text, at)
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

thread_local! {
    static RESOURCES: RefCell<Option<FxHashSet<String>>> = const { RefCell::new(None) };
}

/// Notes that the library being compiled depends on the file at `path`,
/// whether or not it exists.
pub(crate) fn record_resource(path: &str) {
    RESOURCES.with_borrow_mut(|r| {
        if let Some(r) = r {
            r.insert(path.to_string());
        }
    });
}

/// Runs `f` and returns the resources that it depended on too.
pub(crate) fn with_resources<T>(f: impl FnOnce() -> T) -> (T, FxHashSet<String>) {
    RESOURCES.set(Some(FxHashSet::default()));
    let result = f();
    (result, RESOURCES.take().unwrap_or_default())
}

/// Parsed templates shared by the libraries of a program.
#[derive(Default)]
pub struct TemplateCache {
    templates: Mutex<FxHashMap<String, Arc<TemplateInfo>>>,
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
        // Every library that reads the template depends on it, cached or not.
        let path = m
            .component
            .as_ref()
            .filter(|c| c.template.is_none())
            .and_then(|c| c.template_url.as_ref())
            .map(|url| {
                if url.starts_with("package:") {
                    packages.file_path(url)
                } else {
                    Some(resource_path(m.class.unit(), url))
                }
            });
        if let Some(Some(path)) = &path {
            record_resource(path);
        }
        if let Some(t) = lock().get(&key) {
            return Ok(Arc::clone(t));
        }
        let (unit, at) = (m.class.unit(), m.class.info().offset);
        let component = m.component.as_ref();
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
            let path = path.flatten().ok_or_else(missing)?;
            let text = std::fs::read_to_string(&path).map_err(|_| missing())?;
            (Some(path), text)
        } else {
            return Err(Problem::error(
                unit,
                at,
                format!("Component {} is missing a template", m.name()),
            ));
        };
        let preserve = component.is_some_and(|c| c.preserve_whitespaces);
        let parsed = template::parse(&text, preserve, m.is_compat);
        let info = Arc::new(TemplateInfo {
            path,
            text,
            parsed,
            locations: OnceLock::new(),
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
    (compiled.styles, compiled.encapsulation) = styles::compile(c, m, template, problems);
    compiled
        .content_selectors
        .clone_from(&template.content_selectors);
    let applied = view::AppliedDirectives::default();
    (compiled.view_class, compiled.uses_web_types) =
        view::Component::new(c, m, scope, names, &info, &applied, (problems, warnings))
            .compile(&template.nodes, out);
    compiled
}

/// Writes the host bindings class of a directive and returns its name.
pub fn compile_host_bindings(
    m: &DirectiveMeta,
    out: &mut CodeWriter,
    problems: &mut Vec<Problem>,
) -> Option<String> {
    host::compile(m, out, problems)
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
        let message = format!(
            "Query '{}' of {} must be a public member",
            q.property_name,
            m.name()
        );
        problems.push(Problem::error(
            m.class.unit(),
            m.class.info().offset,
            message,
        ));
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
