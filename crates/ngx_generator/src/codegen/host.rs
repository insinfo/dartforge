//! The host bindings class of a directive.

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use super::expression::{COMPAT_DOM_EVENT, Scope, Translator, pure_call};
use super::locations::{Locations, is_literal_of};
use super::view::raw_body;
use super::writer::{CodeWriter, dart_string};
use super::{HostBindings, members};
use crate::certain_types::CertainTypes;
use crate::diagnostics::{Problem, missing_member_message, private_member_message};
use crate::emit::Compiler;
use crate::expr::{Ast, Name, Position, Span, units};
use crate::metadata::{DirectiveMeta, HostEntry, Literal, Schemas};
use crate::names::trim;
use crate::program::Library;
use crate::selector::{CssSelector, split_ns_name};
use crate::template::ast::{BindingKind, EventKind};
use crate::template::schema::{
    SecurityContext, has_property, is_aria_attribute, mapped_property, possible_security_contexts,
};
use crate::template::{host_property, parse_event};
use crate::template_maps::{self, Target, TargetFile};

/// Reports the errors of the bindings where they are declared.
struct Reporter<'a> {
    meta: &'a DirectiveMeta,
    /// The binding being compiled. `None` for one that a class of another library
    /// declares, whose changes may not compile this library again.
    entry: Cell<Option<&'a HostEntry>>,
    problems: RefCell<Vec<Problem>>,
    /// The file of the bindings and the places of the binding being compiled
    /// in it, for the template map; `None` for the places when the expression
    /// is not written in place.
    spans: RefCell<Option<HostSpans>>,
}

/// The binding that [`Reporter::spans`] is for, its file and, when the expression
/// is written in place, its places in the file.
type HostSpans = (*const HostEntry, Arc<TargetFile>, Option<Locations>);

impl<'a> Reporter<'a> {
    fn new(meta: &'a DirectiveMeta) -> Self {
        Reporter {
            meta,
            entry: Cell::new(None),
            problems: RefCell::default(),
            spans: RefCell::default(),
        }
    }

    /// `code` marked as generated from `span` of the expression of the binding
    /// being compiled, in the Dart file, for its template map
    /// (`_HostBindingsCompiler.spanned`): the whole expression when it is not
    /// written in place.
    fn spanned(&self, code: String, span: Span) -> String {
        let Some(entry) = self.entry.get() else {
            return code;
        };
        if span.is_empty() {
            return code;
        }
        template_maps::wrap(code, || {
            let mut spans = self.spans.borrow_mut();
            let source = &entry.source;
            let unit = &source.unit;
            if spans.as_ref().is_none_or(|s| !std::ptr::eq(s.0, entry)) {
                let text = entry.expression.as_str();
                let written = &unit.source[source.start..source.end];
                let locations =
                    (source.start != source.name && is_literal_of(written, text)).then(|| {
                        let literal = Literal {
                            value: text.to_string(),
                            offset: source.start,
                            end: source.end,
                        };
                        Locations::new(&unit.source, text, Some(&literal))
                    });
                let file = Arc::new(TargetFile {
                    path: unit.path.clone(),
                    text: Arc::clone(&unit.source),
                });
                *spans = Some((std::ptr::from_ref(entry), file, locations));
            }
            let (_, file, locations) = spans.as_ref()?;
            let text = entry.expression.as_str();
            let (start, end) = match locations {
                Some(l) => (l.start(text, span.start()), l.end(text, span.end())),
                None => (
                    units(&unit.source[..source.start]),
                    units(&unit.source[..source.end]),
                ),
            };
            Some(Target {
                file: Arc::clone(file),
                start,
                end,
            })
        })
    }

    fn enter(&self, entry: &'a HostEntry) {
        let is_own = entry.source.unit.owner().uri == self.meta.class.library.uri;
        self.entry.set(is_own.then_some(entry));
    }

    /// An error of the whole expression.
    fn error(&self, message: String) {
        self.error_at(0.into(), None, message);
    }

    /// An error at a place of the expression.
    fn error_at(&self, at: Position, code: Option<&'static str>, message: String) {
        let Some(entry) = self.entry.get() else {
            return self.push(
                self.meta.class.unit(),
                self.meta.class.info().offset,
                code,
                message,
            );
        };
        let (source, text) = (&entry.source, entry.expression.as_str());
        let unit = &source.unit;
        let written = &unit.source[source.start..source.end];
        if source.start == source.name || !is_literal_of(written, text) {
            return self.push(unit, source.start, code, message);
        }
        let literal = Literal {
            value: text.to_string(),
            offset: source.start,
            end: source.end,
        };
        let location = Locations::new(&unit.source, text, Some(&literal)).of(text, at);
        self.problems.borrow_mut().push(Problem {
            line: location.line + 1,
            column: location.column + 1,
            code,
            ..Problem::error(unit, source.start, self.described(&message))
        });
    }

    /// An error of the name of the binding.
    fn error_of_name(&self, code: Option<&'static str>, message: String) {
        match self.entry.get() {
            Some(e) => self.push(&e.source.unit, e.source.name, code, message),
            None => self.error_at(0.into(), code, message),
        }
    }

    fn push(&self, unit: &Library, offset: usize, code: Option<&'static str>, message: String) {
        self.problems.borrow_mut().push(Problem {
            code,
            ..Problem::error(unit, offset, self.described(&message))
        });
    }

    fn described(&self, message: &str) -> String {
        format!("{} host: {message}", self.meta.name())
    }

    /// The function suffix of an `animate.enter` or `animate.leave`.
    fn animation(&self, name: &str) -> Option<&'static str> {
        match name {
            "animate.enter" => Some("Enter"),
            "animate.leave" => Some("Leave"),
            _ => {
                self.error_of_name(None, format!(
                    "can't bind to '{name}': only 'animate.enter' and 'animate.leave' are supported"
                ));
                None
            }
        }
    }
}

struct HostScope<'a> {
    meta: &'a DirectiveMeta,
    types: &'a CertainTypes<'a>,
    reporter: &'a Reporter<'a>,
    fields: Vec<String>,
    slots: usize,
    uses_web_types: bool,
}

impl<'a> HostScope<'a> {
    fn new(reporter: &'a Reporter<'a>, types: &'a CertainTypes<'a>) -> Self {
        HostScope {
            meta: reporter.meta,
            types,
            reporter,
            fields: Vec::new(),
            slots: 0,
            uses_web_types: false,
        }
    }
}

impl Scope for HostScope<'_> {
    fn with_source_span(&mut self, code: String, span: Span) -> String {
        self.reporter.spanned(code, span)
    }

    fn resolve_local(&mut self, _: &str) -> Option<String> {
        None
    }

    fn context(&self) -> &'static str {
        "instance"
    }

    fn member_type(&self, name: &str) -> Option<String> {
        members::member_type(&self.meta.class, name)
    }

    fn pipe(&mut self, _: &str, _: Vec<String>) -> String {
        self.error("pipes are not allowed in host bindings".to_string());
        "null".to_string()
    }

    fn method_tear_off(&mut self, _: &str) -> Option<String> {
        None
    }

    fn web_event(&mut self, class: &str) -> String {
        self.uses_web_types = true;
        format!("($event.native as ngxw.{class})")
    }

    fn private_member(&mut self, name: &Name) {
        let message = private_member_message(name, "the host bindings");
        self.reporter.error_at(name.at, Some("NGX0003"), message);
    }

    fn check_member(&mut self, _: &Ast, name: &Name, is_root: bool) {
        if !is_root || name.is_empty() || name.starts_with('_') {
            return;
        }
        let m = self.meta;
        let class = &m.class.class;
        if self
            .types
            .is_missing(&m.class.library, &class.unit, class, name)
        {
            let message = missing_member_message(name, m.name());
            self.reporter.error_at(name.at, Some("NGX2339"), message);
        }
    }

    fn pure_function(&mut self, args: &[String], build: &dyn Fn(&[String]) -> String) -> String {
        let slot = format!("_pf{}", self.slots);
        self.slots += 1;
        self.fields.push(format!("final {slot} = ngx.PureSlot();"));
        pure_call(&slot, args, build)
    }

    fn is_compat(&self) -> bool {
        self.meta.is_compat
    }

    fn static_member(&self, name: &str) -> Option<String> {
        members::static_member(self.meta, name)
    }

    fn error(&mut self, message: String) {
        self.reporter.error(message);
    }

    fn narrows(&self) -> bool {
        false
    }

    fn local_key(&mut self, _: &str) -> Option<String> {
        None
    }

    fn narrow(&self, _: &str, _: &str) -> Option<String> {
        None
    }
}

#[derive(Default)]
struct Output {
    create: CodeWriter,
    update: CodeWriter,
    fields: Vec<String>,
    next: usize,
    is_compat: bool,
}

impl Output {
    /// Applies a value when it changes. `name` is the binding in error messages.
    fn bind(&mut self, code: &str, name: &str, apply: impl FnOnce(&str) -> String) {
        let previous = format!("_b{}", self.next);
        let value = format!("v{}", self.next + 1);
        self.next += 2;
        self.fields.push(if self.is_compat {
            format!("Object? {previous};")
        } else {
            format!("Object? {previous} = ngx.unset;")
        });
        self.update.line(format!("final {value} = {code};"));
        self.update.open(if self.is_compat {
            format!("if (ngxc.bindingUpdated({previous}, {value}))")
        } else {
            format!(
                "if (ngx.bindingUpdated({previous}, {value}, {}))",
                dart_string(name)
            )
        });
        self.update.line(apply(&value));
        self.update.line(format!("{previous} = {value};"));
        self.update.close();
    }
}

/// Writes the host bindings class.
pub(super) fn compile(
    c: &Compiler,
    m: &DirectiveMeta,
    out: &mut CodeWriter,
    problems: &mut Vec<Problem>,
) -> Option<HostBindings> {
    if m.host.is_empty() {
        return None;
    }
    let types = CertainTypes::new(&c.program);
    let reporter = Reporter::new(m);
    let mut properties = Vec::new();
    for entry in &m.host.properties.0 {
        reporter.enter(entry);
        match host_property(&entry.name, &entry.expression, m.is_compat) {
            Ok((target, ast)) => properties.push((entry, target, ast)),
            Err(e) => reporter.error(e),
        }
    }
    let mut events = Vec::new();
    for entry in &m.host.listeners.0 {
        reporter.enter(entry);
        match parse_event(&entry.name, &entry.expression, 0, false, m.is_compat) {
            Ok(e) => events.push((entry, e)),
            Err(e) => reporter.error(e),
        }
    }
    reporter.entry.set(None);
    let mut uses_web_types = false;
    let mut o = Output {
        is_compat: m.is_compat,
        ..Output::default()
    };
    for (name, value) in &m.host.attributes.0 {
        let text = dart_string(value);
        if name == "class" {
            for c in value
                .split(crate::names::is_trimmed)
                .filter(|c| !c.is_empty())
            {
                o.create
                    .line(format!("r.addClass(hostElement, {});", dart_string(c)));
            }
        } else if name == "style" {
            o.create
                .line(format!("ngx.parseStyle({text}).forEach((k, v) => ngx.setStyleProperty(r, hostElement, k, v));"));
        } else if name.starts_with("animate.") {
            if let Some(kind) = reporter.animation(name) {
                o.create
                    .line(format!("ngx.animate{kind}(view, hostElement, {text});"));
            }
        } else {
            o.create.line(format!(
                "r.setAttribute(hostElement, {}, {text});",
                dart_string(name)
            ));
        }
    }
    for (entry, event) in events {
        reporter.enter(entry);
        let mut scope = HostScope::new(&reporter, &types);
        let is_dom = matches!(event.kind, EventKind::Regular | EventKind::TwoWay);
        let event_var = if is_dom && m.is_compat {
            COMPAT_DOM_EVENT
        } else {
            "$event"
        };
        let event_class = (is_dom && m.is_compat && members::uses_package_web(m))
            .then(|| members::web_event_class(&event.name));
        let mut translator =
            Translator::new(&mut scope, Some(event_var)).with_event_class(event_class);
        match event.kind {
            EventKind::Animation => {
                if let Some(kind) = reporter.animation(&event.name) {
                    let body = translator.statements(&event.handler).join(" ");
                    o.create.line(format!(
                        "ngx.animate{kind}Listener(view, hostElement, ($event) {{ {body} }});"
                    ));
                }
            }
            EventKind::LegacyAnimation => {
                let body = translator.statements(&event.handler).join(" ");
                let name = dart_string(&format!(
                    "@{}.{}",
                    event.name,
                    event.target.as_deref().unwrap_or("")
                ));
                o.create.line(format!(
                    "ngx.listenLegacyAnimation(view, r, hostElement, {name}, ($event) {{ {body} }});"
                ));
            }
            EventKind::Regular | EventKind::TwoWay => {
                let target = event
                    .target
                    .as_deref()
                    .map_or_else(|| "hostElement".to_string(), dart_string);
                let handler = event.handler.unparenthesized();
                // AngularDart ignores what the listeners return.
                let is_block = m.is_compat || matches!(handler.ast, Ast::Chain(_) | Ast::Empty);
                let listener = if is_block {
                    let body = translator.statements(&event.handler).join(" ");
                    format!("($event) {{ {body} }}")
                } else {
                    format!("($event) => {}", translator.action(handler))
                };
                o.create.line(format!(
                    "view.listen({target}, {}, {listener});",
                    dart_string(&members::event_name(m, &event.name))
                ));
            }
        }
        uses_web_types |= scope.uses_web_types;
    }
    let mut scope = HostScope::new(&reporter, &types);
    let (mut has_class, mut has_style) = (false, false);
    let fixed = |name: &str| dart_string(m.host.attributes.get(name).unwrap_or(""));
    let class_styling = format!(
        "(_cls ??= ngx.ClassStyling(r, hostElement, {}))",
        fixed("class")
    );
    let style_styling = format!(
        "(_sty ??= ngx.StyleStyling(r, hostElement, {}))",
        fixed("style")
    );
    // The map of classes or styles also applies the single ones.
    let has_map = |name: &str| !m.is_compat && m.host.properties.has(name);
    for (entry, target, ast) in properties {
        reporter.enter(entry);
        let mut tr = Translator::new(&mut scope, None);
        let name = dart_string(&target.name);
        match target.kind {
            BindingKind::Property | BindingKind::TwoWay => {
                if !matches!(target.name.as_str(), "class" | "style") {
                    check_property(&reporter, mapped_property(&target.name));
                }
                let code = tr.value(&ast);
                match target.name.as_str() {
                    "class" if m.is_compat => o.bind(&code, &target.name, |v| {
                        format!("ngxc.setClasses(r, hostElement, {v});")
                    }),
                    "class" => {
                        has_class = true;
                        o.update.line(format!("{class_styling}.setMap({code});"));
                    }
                    "style" => {
                        has_style = true;
                        o.update.line(format!("{style_styling}.setMap({code});"));
                    }
                    _ => {
                        let property = mapped_property(&target.name);
                        let sanitized = |code: &str| {
                            let code = code.to_string();
                            let code = sanitize(&reporter, &target.name, false, code);
                            if property == "src" {
                                format!("ngx.hostSrc({code}, view.sanitization, hostElement)")
                            } else {
                                code
                            }
                        };
                        // AngularDart sanitizes what it writes.
                        let code = if m.is_compat { code } else { sanitized(&code) };
                        let is_aria = is_aria_attribute(&target.name);
                        let property = dart_string(property);
                        o.bind(&code, &target.name, |v| {
                            if is_aria {
                                format!("ngx.setAttributeValue(r, hostElement, {name}, {v});")
                            } else if m.is_compat {
                                let v = sanitized(v);
                                format!("r.setProperty(hostElement, {property}, {v});")
                            } else {
                                format!("r.setProperty(hostElement, {property}, {v});")
                            }
                        });
                    }
                }
            }
            BindingKind::Attribute => {
                let (ns, local) = split_ns_name(&target.name);
                let full = ns.map_or(local.to_string(), |ns| format!("{ns}:{local}"));
                let ns = ns.map_or(String::new(), |ns| format!(", {}", dart_string(ns)));
                if let Some(local) = members::conditional_attribute(m, local) {
                    let local = dart_string(local);
                    o.bind(&tr.condition(&ast), &format!("attr.{full}"), |v| {
                        format!("ngx.setAttributeValue(r, hostElement, {local}, {v} ? '' : null{ns});")
                    });
                    continue;
                }
                let sanitized = |code: String| {
                    let code = sanitize(&reporter, &full, true, code);
                    if target.name == "src" {
                        format!("ngx.hostSrc({code}, view.sanitization, hostElement, attribute: true)")
                    } else {
                        code
                    }
                };
                let code = tr.value(&ast);
                let code = if m.is_compat { code } else { sanitized(code) };
                let local = dart_string(local);
                o.bind(&code, &format!("attr.{full}"), |v| {
                    let v = if m.is_compat { sanitized(v.to_string()) } else { v.to_string() };
                    format!("ngx.setAttributeValue(r, hostElement, {local}, {v}{ns});")
                });
            }
            BindingKind::Class if has_map("class") => {
                has_class = true;
                o.update.line(format!("{class_styling}.setProp({name}, {});", tr.condition(&ast)));
            }
            BindingKind::Class => o.bind(&tr.condition(&ast), &target.name, |v| {
                format!(
                    "if ({v}) {{ r.addClass(hostElement, {name}); }} else {{ r.removeClass(hostElement, {name}); }}"
                )
            }),
            BindingKind::Style => {
                let unit = target.unit.as_ref().map_or(String::new(), |u| format!(", {}", dart_string(u)));
                if has_map("style") {
                    has_style = true;
                    o.update.line(format!("{style_styling}.setProp({name}, {}{unit});", tr.value(&ast)));
                    continue;
                }
                o.bind(&tr.value(&ast), &target.name, |v| {
                    format!("ngx.applyStyleProp(r, hostElement, {name}, {v}{unit});")
                });
            }
            BindingKind::LegacyAnimation => {
                let name = format!("@{}", target.name);
                let property = dart_string(&name);
                o.bind(&tr.value(&ast), &name, |v| {
                    format!("r.setProperty(hostElement, {property}, {v});")
                });
            }
            BindingKind::Animation => {
                if let Some(kind) = reporter.animation(&target.name) {
                    o.create
                        .line(format!("ngx.animate{kind}(view, hostElement, () => {});", tr.value(&ast)));
                }
            }
        }
    }
    if has_class {
        o.fields.push("ngx.ClassStyling? _cls;".to_string());
    }
    if has_style {
        o.fields.push("ngx.StyleStyling? _sty;".to_string());
    }
    o.fields.append(&mut scope.fields);
    problems.append(&mut reporter.problems.take());
    let name = format!("_{}$HostBindings", m.name());
    let ty = m.class.type_name();
    out.open(format!("final class {name} extends ngx.HostBindings<{ty}>"));
    o.fields.iter().for_each(|f| out.line(f));
    for (method, body) in [("create", &o.create), ("update", &o.update)] {
        if !body.as_str().is_empty() {
            out.line("@override");
            out.open(format!(
                "void {method}({ty} instance, Object hostElement, ngx.View view)"
            ));
            out.line("final r = hostRenderer ?? view.renderer;");
            raw_body(body.as_str(), out);
            out.close();
        }
    }
    out.close();
    out.blank();
    Some(HostBindings {
        name,
        uses_web_types,
    })
}

/// Checks that the elements the directive can be on have a property.
fn check_property(reporter: &Reporter<'_>, name: &str) {
    let m = reporter.meta;
    if m.is_compat {
        return;
    }
    let selectors = CssSelector::parse(m.selector.as_deref().unwrap_or("")).unwrap_or_default();
    let mut tags: Vec<String> = selectors
        .into_iter()
        .filter_map(|s| s.element)
        .filter(|e| e != "*")
        .collect();
    if tags.is_empty() {
        let tag = if m.is_component() {
            "ng-component"
        } else {
            "ng-directive"
        };
        tags.push(tag.to_string());
    }
    let schemas = m
        .component
        .as_ref()
        .map_or_else(Schemas::default, |c| c.schemas);
    if let Some(tag) = tags.iter().find(|t| !has_property(t, name, schemas)) {
        reporter.error_of_name(
            Some("NG8002"),
            format!("Can't bind to '{name}' since it isn't a known property of '{tag}'."),
        );
    }
}

/// The contexts of a property or attribute of the host. The host may not match
/// the selector: the directive may be a host directive or the superclass of
/// another one, and a component can be created on any element. So a name that is
/// sensitive on some element has the contexts of all of them, and the sanitizer
/// chooses at run time.
fn security_contexts(m: &DirectiveMeta, name: &str, is_attribute: bool) -> Vec<SecurityContext> {
    let selector = m
        .selector
        .as_deref()
        .filter(|s| !trim(s).is_empty())
        .unwrap_or("[_ngx-any-host]");
    let name = mapped_property(name);
    let mut declared = possible_security_contexts(Some(selector), name, is_attribute);
    let any = possible_security_contexts(None, name, is_attribute);
    let is_safe = |c: &SecurityContext| *c == SecurityContext::None;
    let missing = |c: &SecurityContext| !is_safe(c) && !declared.contains(c);
    if any.iter().any(missing) || any.iter().any(is_safe) && !any.iter().all(is_safe) {
        return any;
    }
    declared.retain(|c| !is_safe(c));
    declared
}

/// Wraps `code` in the sanitizer for the elements the directive can be on.
fn sanitize(reporter: &Reporter<'_>, name: &str, is_attribute: bool, code: String) -> String {
    use SecurityContext as C;
    let m = reporter.meta;
    let contexts = security_contexts(m, name, is_attribute);
    let has = |c| contexts.contains(&c);
    let (env, name) = ("view.sanitization", dart_string(name));
    let only_urls = contexts
        .iter()
        .all(|c| matches!(c, C::Url | C::ResourceUrl | C::None));
    if only_urls
        && ((has(C::Url) || has(C::ResourceUrl)) && has(C::None)
            || has(C::Url) && has(C::ResourceUrl))
    {
        return format!(
            "ngx.sanitizeUrlOrResourceUrl({code}, {env}, ngx.dynamicHostTagName, {name}, element: hostElement)"
        );
    }
    let mut guarded = contexts.iter().filter(|c| **c != C::None);
    let context = guarded.next().copied().unwrap_or(C::None);
    if guarded.next().is_some() {
        reporter.error("ambiguous security context for host binding".to_string());
    }
    match context {
        C::None => code,
        C::Html => format!(
            "ngx.sanitizeHtml({code}, {env}, tagName: ngx.dynamicHostTagName, propName: {name}, element: hostElement)"
        ),
        C::Style => format!("ngx.sanitizeStyle({code}, {env})"),
        C::Url => format!("ngx.sanitizeUrl({code}, {env})"),
        C::ResourceUrl => format!("ngx.sanitizeResourceUrl({code}, {env})"),
        C::AttributeNoBinding => format!(
            "ngx.validateAttribute({code}, {env}, ngx.dynamicHostTagName, {name}, element: hostElement, \
             renderer: r, component: {})",
            m.name()
        ),
    }
}
