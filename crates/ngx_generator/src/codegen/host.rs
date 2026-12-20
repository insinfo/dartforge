//! The host bindings class of a directive.

use super::expression::{COMPAT_DOM_EVENT, Scope, Translator, pure_call};
use super::view::raw_body;
use super::writer::{CodeWriter, dart_string};
use super::{HostBindings, members};
use crate::certain_types::CertainTypes;
use crate::diagnostics::{Problem, missing_member_message, private_member_message};
use crate::emit::Compiler;
use crate::expr::{Ast, Name};
use crate::metadata::{DirectiveMeta, Schemas};
use crate::names::trim;
use crate::selector::{CssSelector, split_ns_name};
use crate::template::ast::{BindingKind, EventKind};
use crate::template::schema::{
    SecurityContext, has_property, is_aria_attribute, mapped_property, possible_security_contexts,
};
use crate::template::{host_property, parse_event};

/// The messages of the errors and their codes.
#[derive(Default)]
struct Errors(Vec<(Option<&'static str>, String)>);

impl Errors {
    fn push(&mut self, message: String) {
        self.0.push((None, message));
    }

    fn append(&mut self, other: &mut Errors) {
        self.0.append(&mut other.0);
    }
}

struct HostScope<'a> {
    meta: &'a DirectiveMeta,
    types: &'a CertainTypes<'a>,
    fields: Vec<String>,
    errors: Errors,
    slots: usize,
    uses_web_types: bool,
}

impl<'a> HostScope<'a> {
    fn new(meta: &'a DirectiveMeta, types: &'a CertainTypes<'a>) -> Self {
        HostScope {
            meta,
            types,
            fields: Vec::new(),
            errors: Errors::default(),
            slots: 0,
            uses_web_types: false,
        }
    }
}

impl Scope for HostScope<'_> {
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
        self.errors.0.push((Some("NGX0003"), message));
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
            self.errors.0.push((Some("NGX2339"), message));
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
        self.errors.push(message);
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
    errors: Errors,
    next: usize,
    is_compat: bool,
}

impl Output {
    /// The function suffix of an `animate.enter` or `animate.leave`.
    fn animation(&mut self, name: &str) -> Option<&'static str> {
        match name {
            "animate.enter" => Some("Enter"),
            "animate.leave" => Some("Leave"),
            _ => {
                self.errors.push(format!("can't bind to '{name}'"));
                None
            }
        }
    }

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
            if let Some(kind) = o.animation(name) {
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
    for (name, handler) in &m.host.listeners.0 {
        let event = match parse_event(name, handler, 0, false, m.is_compat) {
            Ok(e) => e,
            Err(e) => {
                o.errors.push(e);
                continue;
            }
        };
        let mut scope = HostScope::new(m, &types);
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
                if let Some(kind) = o.animation(&event.name) {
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
                let handler = event.handler.unwrapped();
                // AngularDart ignores what the listeners return.
                let is_block = m.is_compat || matches!(handler, Ast::Chain(_) | Ast::Empty);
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
        o.errors.append(&mut scope.errors);
        uses_web_types |= scope.uses_web_types;
    }
    let mut scope = HostScope::new(m, &types);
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
    let has_map = |name: &str| !m.is_compat && m.host.properties.get(name).is_some();
    for (name, value) in &m.host.properties.0 {
        let (target, ast) = match host_property(name, value, m.is_compat) {
            Ok(x) => x,
            Err(e) => {
                o.errors.push(e);
                continue;
            }
        };
        let has_contexts = matches!(
            target.kind,
            BindingKind::Property | BindingKind::TwoWay | BindingKind::Attribute
        );
        if has_contexts && !is_plain_selector(m) {
            o.errors.push(format!(
                "'{}' cannot be bound with the attribute operator of the selector",
                target.name
            ));
            continue;
        }
        let mut tr = Translator::new(&mut scope, None);
        let name = dart_string(&target.name);
        match target.kind {
            BindingKind::Property | BindingKind::TwoWay => {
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
                        check_property(m, property, &mut o.errors);
                        let mut errors = Errors::default();
                        let mut sanitized = |code: &str| {
                            let code = code.to_string();
                            let code = sanitize(m, &target.name, false, code, &mut errors);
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
                        o.errors.append(&mut errors);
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
                let mut errors = Errors::default();
                let mut sanitized = |code: String| {
                    let code = sanitize(m, &full, true, code, &mut errors);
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
                o.errors.append(&mut errors);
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
                if let Some(kind) = o.animation(&target.name) {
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
    o.errors.append(&mut scope.errors);
    for (code, e) in o.errors.0 {
        let message = format!("{} host: {e}", m.name());
        let problem = Problem::error(m.class.unit(), m.class.info().offset, message);
        problems.push(Problem { code, ..problem });
    }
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

/// Whether the selector can be read without the attribute operators of
/// AngularDart, as the official compiler does to know the elements of a host. It
/// fails with the others.
fn is_plain_selector(m: &DirectiveMeta) -> bool {
    CssSelector::parse(m.selector.as_deref().unwrap_or("")).is_ok()
}

/// Checks that the elements the directive can be on have a property.
fn check_property(m: &DirectiveMeta, name: &str, errors: &mut Errors) {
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
        errors.push(format!(
            "Can't bind to '{name}' since it isn't a known property of '{tag}'."
        ));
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
fn sanitize(
    m: &DirectiveMeta,
    name: &str,
    is_attribute: bool,
    code: String,
    errors: &mut Errors,
) -> String {
    use SecurityContext as C;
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
        errors.push("ambiguous security context for host binding".to_string());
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
