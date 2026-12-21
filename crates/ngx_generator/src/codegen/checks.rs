//! The checks of templates that compile but likely do not do what their author
//! meant, which the official compiler calls extended diagnostics.

use std::cell::Cell;

use rustc_hash::FxHashMap;

use super::view::{Component, Target, matching_slots};
use crate::diagnostics::Problem;
use crate::expr::{Ast, Literal, MapKey, Name, Position};
use crate::extended_diagnostics::Check;
use crate::names::trim;
use crate::selector::CssSelector;
use crate::template::ast::{
    BindingKind, BoundAttribute, BoundEvent, Defer, Element, EventKind, Node, Template,
    TextAttribute, TriggerKind, Triggers,
};
use crate::template::ml::block_label;

/// A name that the template declares.
struct Symbol<'t> {
    name: &'t str,
    /// Whether reading it gives a signal, as in `@let x = mySignal`.
    is_signal: Cell<bool>,
    is_used: Cell<bool>,
}

impl<'t> Symbol<'t> {
    fn new(name: &'t str, is_signal: bool) -> Self {
        Symbol {
            name,
            is_signal: Cell::new(is_signal),
            is_used: Cell::new(false),
        }
    }
}

/// The names of a view, and the scope of the view around it.
#[derive(Default)]
struct Scope<'t> {
    parent: Option<usize>,
    /// The places of the symbols.
    names: FxHashMap<&'t str, usize>,
}

/// The directives of `CommonModule` that a block replaces.
const CONTROL_FLOW: [(&str, &str, &str); 4] = [
    ("ngIf", "NgIf", "@if"),
    ("ngFor", "NgFor", "@for"),
    ("ngSwitchCase", "NgSwitchCase", "@switch with @case"),
    (
        "ngSwitchDefault",
        "NgSwitchDefault",
        "@switch with @default",
    ),
];

/// The members of a signal that a template may read by mistake for those of its
/// value.
const SIGNAL_MEMBERS: [&str; 3] = ["set", "update", "asReadonly"];

/// The CSS properties that need a unit.
#[rustfmt::skip]
const LENGTH_PROPERTIES: &[&str] = &[
    "width", "height", "min-width", "min-height", "max-width", "max-height", "margin", "margin-top",
    "margin-right", "margin-bottom", "margin-left", "padding", "padding-top", "padding-right",
    "padding-bottom", "padding-left", "block-size", "inline-size", "min-block-size",
    "min-inline-size", "max-block-size", "max-inline-size", "margin-block", "margin-block-start",
    "margin-block-end", "margin-inline", "margin-inline-start", "margin-inline-end",
    "padding-block", "padding-block-start", "padding-block-end", "padding-inline",
    "padding-inline-start", "padding-inline-end", "border-width", "border-top-width",
    "border-right-width", "border-bottom-width", "border-left-width", "border-radius",
    "border-top-left-radius", "border-top-right-radius", "border-bottom-right-radius",
    "border-bottom-left-radius", "border-start-start-radius", "border-start-end-radius",
    "border-end-start-radius", "border-end-end-radius", "border-block-start-width",
    "border-block-end-width", "border-block-width", "border-inline-start-width",
    "border-inline-end-width", "border-inline-width", "border-spacing", "outline-width",
    "outline-offset", "top", "right", "bottom", "left", "inset", "inset-block-start",
    "inset-block-end", "inset-inline-start", "inset-inline-end", "font-size", "letter-spacing",
    "word-spacing", "text-indent", "text-decoration-thickness", "text-underline-offset",
    "vertical-align", "gap", "row-gap", "column-gap", "column-width", "column-rule-width",
    "flex-basis", "grid-template-columns", "grid-template-rows", "grid-auto-columns",
    "grid-auto-rows", "grid-gap", "background-size", "background-position", "background-position-x",
    "background-position-y", "object-position", "transform-origin", "perspective",
    "perspective-origin", "translate", "scroll-margin", "scroll-margin-top", "scroll-margin-right",
    "scroll-margin-bottom", "scroll-margin-left", "scroll-margin-block",
    "scroll-margin-block-start", "scroll-margin-block-end", "scroll-margin-inline",
    "scroll-margin-inline-start", "scroll-margin-inline-end", "scroll-padding",
    "scroll-padding-top", "scroll-padding-right", "scroll-padding-bottom", "scroll-padding-left",
    "scroll-padding-block", "scroll-padding-block-start", "scroll-padding-block-end",
    "scroll-padding-inline", "scroll-padding-inline-start", "scroll-padding-inline-end",
    "offset-anchor", "offset-distance", "offset-position", "view-timeline-inset", "shape-margin",
];

/// Runs the checks on the template of a compiled component.
pub(super) fn run<'t>(c: &mut Component<'t>, nodes: &'t [Node]) {
    if c.meta().is_compat || !c.checks().is_any_on() {
        return;
    }
    let mut checker = Checker {
        c,
        scopes: Vec::new(),
        symbols: Vec::new(),
        lets: Vec::new(),
    };
    let root = checker.scope(None);
    checker.view(nodes, root);
    for (symbol, offset) in std::mem::take(&mut checker.lets) {
        let symbol = &checker.symbols[symbol];
        if !symbol.is_used.get() {
            let message = format!(
                "@let {} is declared but its value is never read.",
                symbol.name
            );
            checker.report(Check::UnusedLetDeclaration, offset, &message);
        }
    }
    unused_imports(checker.c);
}

/// Reports the entries of `imports` that the template does not use.
fn unused_imports(c: &mut Component<'_>) {
    let Some(component) = &c.meta().component else {
        return;
    };
    let (Some(list), true) = (
        component.imports_offset,
        c.checks().is_on(Check::UnusedStandaloneImports),
    ) else {
        return;
    };
    // An entry that names a constant list is not reported: it may be shared.
    let mut unused: Vec<(usize, String)> = Vec::new();
    let mut used = Vec::new();
    for (at, name, is_used) in c.direct_imports() {
        if used.contains(&at) {
            continue;
        }
        unused.retain(|(u, _)| *u != at);
        if is_used {
            used.push(at);
        } else {
            unused.push((at, name));
        }
    }
    let unit = c.meta().class.unit();
    let label = (unused.len() == component.imports.len())
        .then(|| imports_label(&unit.source, list))
        .flatten();
    let (unused, message) = match label {
        Some(_) if unused.is_empty() => return,
        Some(label) => (
            vec![(label, String::new())],
            Some("All imports are unused".to_string()),
        ),
        None => (unused, None),
    };
    for (at, name) in unused {
        let message = message.clone().unwrap_or_else(|| {
            format!(
                "{name} is not used within the template of {}",
                c.meta().name()
            )
        });
        let problem = Problem::error(c.meta().class.unit(), at, message);
        c.found(Check::UnusedStandaloneImports, problem);
    }
}

/// Where the label of the list at `offset` starts.
fn imports_label(source: &str, offset: usize) -> Option<usize> {
    let before = source[..offset].trim_end().strip_suffix(':')?.trim_end();
    before.strip_suffix("imports").map(str::len)
}

/// The parts of a node that are attributes of the source.
#[derive(Clone, Copy)]
struct Attributes<'t> {
    fixed: &'t [TextAttribute],
    inputs: &'t [BoundAttribute],
    outputs: &'t [BoundEvent],
    /// Whether they are those of the element that a structural directive wraps.
    is_hoisted: bool,
}

impl<'t> Attributes<'t> {
    /// The ones that the node has in the official tree, where a structural
    /// directive repeats those of its element.
    fn of(n: &'t Node) -> Self {
        let own = |fixed, inputs, outputs| Attributes {
            fixed,
            inputs,
            outputs,
            is_hoisted: false,
        };
        match n {
            Node::Element(e) => own(&e.attributes, &e.inputs, &e.outputs),
            Node::Content(c) => own(&c.attributes, &[], &[]),
            Node::Template(t) => match t.children.first() {
                Some(Node::Element(e)) if is_structural(t) => Attributes {
                    is_hoisted: true,
                    ..own(&t.attributes, &e.inputs, &e.outputs)
                },
                _ => own(&t.attributes, &t.inputs, &t.outputs),
            },
            _ => own(&[], &[], &[]),
        }
    }

    fn inputs(self) -> impl Iterator<Item = &'t BoundAttribute> {
        self.inputs
            .iter()
            .filter(move |i| !self.is_hoisted || i.kind != BindingKind::Animation)
    }
}

fn is_structural(t: &Template) -> bool {
    !t.template_attributes.is_empty() || !t.template_inputs.is_empty()
}

struct Checker<'c, 't> {
    c: &'c mut Component<'t>,
    scopes: Vec<Scope<'t>>,
    symbols: Vec<Symbol<'t>>,
    /// Each `@let` and where it is.
    lets: Vec<(usize, usize)>,
}

impl<'t> Checker<'_, 't> {
    /// Reports what `check` found.
    fn report(&mut self, check: Check, at: impl Into<Position>, message: &str) {
        if !self.c.checks().is_on(check) {
            return;
        }
        let end = if message.ends_with(['.', ',', ';', '!', '?', '\n']) {
            ""
        } else {
            "."
        };
        let message = format!(
            "{message}{end} Find more at https://angular.dev/extended-diagnostics/{}",
            check.code()
        );
        self.report_as_is(check, at, message);
    }

    fn report_as_is(&mut self, check: Check, at: impl Into<Position>, message: String) {
        let problem = self
            .c
            .template_info()
            .problem(self.c.meta(), at, message, false);
        self.c.found(check, problem);
    }

    fn scope(&mut self, parent: Option<usize>) -> usize {
        self.scopes.push(Scope {
            parent,
            names: FxHashMap::default(),
        });
        self.scopes.len() - 1
    }

    fn declare(&mut self, scope: usize, name: &'t str, is_signal: bool) -> usize {
        self.symbols.push(Symbol::new(name, is_signal));
        let symbol = self.symbols.len() - 1;
        self.scopes[scope].names.insert(name, symbol);
        symbol
    }

    fn lookup(&self, scope: usize, name: &str) -> Option<&Symbol<'t>> {
        std::iter::successors(Some(scope), |s| self.scopes[*s].parent)
            .find_map(|s| self.scopes[s].names.get(name))
            .map(|s| &self.symbols[*s])
    }

    // ----- scopes

    /// Visits the nodes of a view, all of which see its references and `@let`s.
    fn view(&mut self, nodes: &'t [Node], scope: usize) {
        self.hoist(nodes, scope);
        self.nodes(nodes, scope);
    }

    fn hoist(&mut self, nodes: &'t [Node], scope: usize) {
        for n in nodes {
            match n {
                Node::Element(e) => {
                    for r in &e.references {
                        self.declare(scope, &r.name, false);
                    }
                    self.hoist(&e.children, scope);
                }
                Node::Template(t) => {
                    for r in &t.references {
                        self.declare(scope, &r.name, false);
                    }
                }
                Node::Let { name, offset, .. } => {
                    let symbol = self.declare(scope, name, false);
                    self.lets.push((symbol, *offset));
                }
                _ => {}
            }
        }
    }

    fn nodes(&mut self, nodes: &'t [Node], scope: usize) {
        for n in nodes {
            self.node(n, scope);
        }
    }

    /// Visits the nodes of a view inside of `scope`.
    fn inner(&mut self, nodes: &'t [Node], scope: usize) {
        let inner = self.scope(Some(scope));
        self.view(nodes, inner);
    }

    fn node(&mut self, n: &'t Node, scope: usize) {
        self.attributes(n, scope);
        match n {
            Node::Element(e) => {
                self.uninvoked_inputs(Target::Element(e), e.inputs.iter(), scope);
                self.projection(e);
                self.bindings(n, scope);
                self.nodes(&e.children, scope);
            }
            Node::Template(t) => {
                let is_structural = is_structural(t);
                if is_structural {
                    self.structural_directive(t);
                }
                let own = if is_structural { &[][..] } else { &t.inputs };
                let inputs = own.iter().chain(&t.template_inputs);
                self.uninvoked_inputs(Target::Template(t), inputs, scope);
                for i in &t.template_inputs {
                    self.expression(&i.value, scope);
                }
                self.bindings(n, scope);
                let inner = self.scope(Some(scope));
                for v in &t.variables {
                    self.declare(inner, &v.name, false);
                }
                self.view(&t.children, inner);
            }
            Node::Content(c) => {
                if !c.children.is_empty() {
                    self.inner(&c.children, scope);
                }
            }
            Node::Text(_) => {}
            Node::BoundText(value, _) => self.expression(value, scope),
            Node::Let { name, value, .. } => {
                self.expression(value, scope);
                if self.is_signal(value, scope)
                    && let Some(symbol) = self.scopes[scope].names.get(name.as_str())
                {
                    self.symbols[*symbol].is_signal.set(true);
                }
            }
            Node::If(branches) => {
                for b in branches {
                    let mut is_signal = false;
                    if let Some(e) = &b.expression {
                        self.uninvoked_condition(e, scope);
                        self.expression(e, scope);
                        is_signal = self.is_signal(e, scope);
                    }
                    let inner = self.scope(Some(scope));
                    if let Some(alias) = &b.alias {
                        self.declare(inner, alias, is_signal);
                    }
                    self.view(&b.children, inner);
                }
            }
            Node::Switch { expression, groups } => {
                self.uninvoked_condition(expression, scope);
                self.expression(expression, scope);
                for g in groups {
                    for case in g.cases.iter().flatten() {
                        self.expression(case, scope);
                    }
                    if !g.children.is_empty() {
                        self.inner(&g.children, scope);
                    }
                }
            }
            Node::For(l) => {
                if let Ast::PropertyRead(_, name) = &l.track.ast
                    && self.is_method(&l.track, scope)
                {
                    let message = format!(
                        "The track function in the @for block should be invoked: {name}(/* arguments */)"
                    );
                    self.report(Check::UninvokedTrackFunction, l.offset, &message);
                }
                self.expression(&l.expression, scope);
                let inner = self.scope(Some(scope));
                self.declare(inner, &l.item, false);
                for v in &l.context {
                    self.declare(inner, &v.name, false);
                }
                self.expression(&l.track, inner);
                self.view(&l.children, inner);
                if let Some(empty) = &l.empty {
                    self.inner(empty, scope);
                }
            }
            Node::Defer(d) => {
                self.defer_triggers(d);
                for t in [&d.triggers, &d.prefetch, &d.hydrate] {
                    if let Some(e) = &t.when {
                        self.expression(e, scope);
                    }
                }
                self.inner(&d.children, scope);
                for b in [&d.placeholder, &d.loading, &d.error].into_iter().flatten() {
                    if !b.children.is_empty() {
                        self.inner(&b.children, scope);
                    }
                }
            }
            Node::Boundary {
                children, errors, ..
            } => {
                self.inner(children, scope);
                for e in errors {
                    let inner = self.scope(Some(scope));
                    for v in &e.variables {
                        self.declare(inner, &v.name, false);
                    }
                    if let Some(e) = &e.expression {
                        self.expression(e, inner);
                    }
                    self.view(&e.children, inner);
                }
            }
            Node::Icu(icu) => {
                for (_, value) in &icu.variables {
                    self.interpolated(value, scope);
                    self.expression(value, scope);
                }
                for (_, n) in &icu.placeholders {
                    self.node(n, scope);
                }
            }
            Node::Unsupported(_) => {}
        }
    }

    /// Visits the expressions of the attributes of a node.
    fn bindings(&mut self, n: &'t Node, scope: usize) {
        let a = Attributes::of(n);
        for i in a.inputs() {
            self.expression(&i.value, scope);
        }
        for o in a.outputs {
            self.expression(&o.handler, scope);
        }
    }

    fn expression(&mut self, root: &Ast, scope: usize) {
        if let Ast::Interpolation { expressions, .. } = root {
            expressions.iter().for_each(|e| self.interpolated(e, scope));
        }
        let mut mixed = Vec::new();
        root.walk(&mut |a| {
            if let Some(symbol) = a.implicit_name().and_then(|n| self.lookup(scope, n)) {
                symbol.is_used.set(true);
            }
            let Ast::Binary { op, operands, at } = a else {
                return;
            };
            let is_nullish = |a: &Ast| matches!(a, Ast::Binary { op, .. } if op == "??");
            if matches!(op.as_str(), "&&" | "||")
                && (is_nullish(&operands.0) || is_nullish(&operands.1))
            {
                mixed.push(*at);
            }
        });
        for at in mixed {
            let message = "Parentheses are required to disambiguate precedence when mixing '??' with '&&' and '||'";
            self.report(Check::UnparenthesizedNullishCoalescing, at, message);
        }
    }

    /// Checks an expression between `{{` and `}}`.
    fn interpolated(&mut self, item: &Ast, scope: usize) {
        let read = match item {
            Ast::Not(a) => a,
            a => a,
        };
        let Ast::PropertyRead(_, name) = read else {
            return;
        };
        if self.is_method(read, scope) {
            let message = format!("Function in text interpolation should be invoked: {name}()");
            self.report(
                Check::UninvokedFunctionInTextInterpolation,
                name.at,
                &message,
            );
        } else {
            self.uninvoked_signal(read, scope);
        }
    }

    // ----- attributes

    fn attributes(&mut self, n: &'t Node, scope: usize) {
        if let Node::Template(t) = n {
            t.template_attributes
                .iter()
                .for_each(|a| self.fixed_attribute(a));
            t.template_inputs
                .iter()
                .for_each(|a| self.bound_attribute(a));
        }
        let a = Attributes::of(n);
        a.fixed.iter().for_each(|a| self.fixed_attribute(a));
        a.inputs().for_each(|a| self.bound_attribute(a));
        for o in a.outputs {
            self.banana_in_box(o);
            self.uninvoked_handler(o, scope);
        }
    }

    fn banana_in_box(&mut self, o: &BoundEvent) {
        let Some(name) = o.name.strip_prefix('[') else {
            return;
        };
        let Some(name) = name.strip_suffix(']') else {
            return;
        };
        let written = &self.c.template_info().text()[o.offset..o.end];
        let expected = written.replacen(&format!("({})", o.name), &format!("[({name})]"), 1);
        let message = format!(
            "In the two-way binding syntax the parentheses should be inside the brackets, ex. '{expected}'"
        );
        self.report(Check::InvalidBananaInBox, o.offset, &message);
    }

    fn uninvoked_handler(&mut self, o: &BoundEvent, scope: usize) {
        if !matches!(o.kind, EventKind::Regular | EventKind::LegacyAnimation) {
            return;
        }
        let results: Vec<&Ast> = match &o.handler.ast {
            Ast::Chain(expressions) => expressions.iter().map(|e| &e.ast).collect(),
            Ast::Conditional(c) => vec![&c.1.ast, &c.2.ast],
            handler => vec![handler],
        };
        for result in results {
            let message = match result {
                Ast::Arrow { .. } => {
                    "Arrow function will not be invoked in this event listener. Did you intend to call a method?"
                        .to_string()
                }
                Ast::PropertyRead(_, name) if self.is_method(result, scope) => {
                    format!("Function in event binding should be invoked: {name}()")
                }
                _ => continue,
            };
            self.report(Check::UninvokedFunctionInEventBinding, o.offset, &message);
        }
    }

    fn bound_attribute(&mut self, a: &BoundAttribute) {
        let name = &a.name;
        if a.kind == BindingKind::Attribute
            && [".px", ".%", ".em"].iter().any(|s| name.ends_with(s))
        {
            let message = "The '.px', '.%', '.em' suffixes are only supported on style bindings";
            self.report(Check::SuffixNotSupported, a.key, message);
        }
        if a.kind == BindingKind::Style
            && a.unit.as_deref().is_none_or(str::is_empty)
            && LENGTH_PROPERTIES.contains(&&*kebab_case(name))
            && let Some(value) = number(&a.value).filter(|v| *v != 0.0)
        {
            let value = written_number(&a.value, value);
            let message = format!(
                "Binding a number to the CSS property '{name}' will have no effect. CSS requires units for length values. For example, use [style.{name}.px]=\"{value}\" or [style.{name}]=\"'{value}px'\" instead."
            );
            self.report(Check::NumericCssPropertyRequiresUnit, a.key, &message);
        }
        if name == "ngSkipHydration" {
            let message = "ngSkipHydration should not be used as a binding";
            self.report(Check::SkipHydrationNotStatic, a.offset, message);
        }
    }

    fn fixed_attribute(&mut self, a: &TextAttribute) {
        let (name, value) = (a.name.as_str(), a.value.as_str());
        if name == "ngSkipHydration" && !matches!(value, "" | "true") {
            let message = "ngSkipHydration only accepts \"true\" or \"\" as value or no value at all. For example 'ngSkipHydration=\"true\"' or 'ngSkipHydration'";
            self.report(Check::SkipHydrationNotStatic, a.offset, message);
        }
        let message = if let Some(name) = name.strip_prefix("attr.") {
            let example = match value {
                "" => String::new(),
                value => format!(" For example, {name}=\"{value}\"."),
            };
            format!("Static attributes should be written without the 'attr.' prefix.{example}")
        } else if name.starts_with("style.") || name.starts_with("class.") {
            let example = match value {
                "" => String::new(),
                "true" | "false" => format!(" For example, '[{name}]=\"{value}\"'."),
                value => format!(" For example, '[{name}]=\"'{value}'\"'."),
            };
            format!(
                "Attribute, style, and class bindings should be enclosed with square braces.{example}"
            )
        } else {
            return;
        };
        self.report(Check::TextAttributeNotBinding, a.offset, &message);
    }

    fn structural_directive(&mut self, t: &'t Template) {
        // The first one names the directive. The others bind its inputs.
        let first = t.template_attributes.first();
        let (name, at) = match (first, t.template_inputs.first()) {
            (Some(a), _) => (&a.name, a.offset),
            (None, Some(a)) => (&a.name, a.key),
            (None, None) => return,
        };
        if name == "ngFor" && t.variables.is_empty() {
            let message = "Your ngFor is missing a value. Did you forget to add the `let` keyword?";
            self.report(Check::MissingNgForOfLet, at, message);
        }
        let directives = self.c.node_directives(Target::Template(t));
        let Some((_, directive, block)) = CONTROL_FLOW.iter().find(|(n, ..)| n == name) else {
            let attribute = format!("[{name}]");
            let is_known = directives.iter().any(|d| {
                d.selector
                    .as_deref()
                    .is_some_and(|s| s.contains(&attribute))
            });
            if !is_known {
                let message = format!(
                    "A structural directive `{name}` was used in the template without a corresponding import in the component. Make sure that the directive is included in the `@Component.imports` of this component."
                );
                self.report(Check::MissingStructuralDirective, at, &message);
            }
            return;
        };
        if directives.is_empty() {
            let message = format!(
                "The `*{name}` directive was used in the template, but the `{directive}` directive was not imported. Use Angular's built-in control flow {block} or make sure that the `{directive}` directive is included in the `@Component.imports` of this component."
            );
            self.report(Check::MissingControlFlowDirective, at, &message);
        }
    }

    // ----- signals and methods that are read but not called

    /// Whether an expression gives a signal, as far as the declarations tell. The
    /// official compiler does not look at what is read through `this`.
    fn is_signal(&self, ast: &Ast, scope: usize) -> bool {
        let Ast::PropertyRead(receiver, name) = ast else {
            return false;
        };
        if !matches!(receiver.ast, Ast::ImplicitReceiver) {
            return false;
        }
        self.lookup(scope, name).map_or_else(
            || self.c.meta().signal_members.iter().any(|m| **m == **name),
            |symbol| symbol.is_signal.get(),
        )
    }

    /// Whether an expression reads a method of the component.
    fn is_method(&self, ast: &Ast, scope: usize) -> bool {
        let Ast::PropertyRead(receiver, name) = ast else {
            return false;
        };
        matches!(receiver.ast, Ast::ImplicitReceiver)
            && self.lookup(scope, name).is_none()
            && self
                .c
                .meta()
                .instance_methods
                .iter()
                .any(|m| *m.name == **name)
    }

    /// Reports a read of a signal, or of a member of a signal that is not one of
    /// its value.
    fn uninvoked_signal(&mut self, read: &Ast, scope: usize) {
        let Ast::PropertyRead(receiver, name) = read else {
            return;
        };
        let signal: &Name = if self.is_signal(read, scope) {
            name
        } else if SIGNAL_MEMBERS.contains(&&**name)
            && self.is_signal(receiver, scope)
            && let Ast::PropertyRead(_, signal) = &receiver.ast
        {
            signal
        } else {
            return;
        };
        let message = format!("{signal} is a function and should be invoked: {signal}()");
        self.report(Check::InterpolatedSignalNotInvoked, signal.at, &message);
    }

    fn uninvoked_condition(&mut self, ast: &Ast, scope: usize) {
        self.uninvoked_signal(if let Ast::Not(a) = ast { a } else { ast }, scope);
    }

    fn uninvoked_inputs(
        &mut self,
        node: Target<'t>,
        inputs: impl Iterator<Item = &'t BoundAttribute>,
        scope: usize,
    ) {
        for input in inputs.filter(|i| i.kind != BindingKind::TwoWay) {
            let mut reads = Vec::new();
            property_reads(&input.value, &mut reads);
            // A directive may take the signal itself.
            let mut directives = reads
                .first()
                .map(|_| self.c.node_directives(node))
                .into_iter()
                .flatten();
            if directives.any(|d| d.input_by_binding(&input.name).is_some()) {
                continue;
            }
            for read in reads {
                self.uninvoked_signal(read, scope);
            }
        }
    }

    // ----- projected content

    fn projection(&mut self, element: &'t Element) {
        let check = Check::ControlFlowPreventingContentProjection;
        if !self.c.checks().is_on(check) {
            return;
        }
        let keeps_blanks = self.c.keeps_blanks();
        let mut blocks: Vec<(usize, &'t [Node])> = Vec::new();
        let mut add = |offset: usize, children: &'t [Node]| {
            // The others do not render anything.
            let roots = children
                .iter()
                .filter(|n| !matches!(n, Node::Let { .. }) && (keeps_blanks || !n.is_blank()));
            if roots.take(2).count() > 1 {
                blocks.push((offset, children));
            }
        };
        for child in &element.children {
            match child {
                Node::For(l) => {
                    add(l.offset, &l.children);
                    if let Some(empty) = &l.empty {
                        add(l.empty_offset, empty);
                    }
                }
                Node::If(branches) => branches.iter().for_each(|b| add(b.offset, &b.children)),
                Node::Switch { groups, .. } => {
                    groups.iter().for_each(|g| add(g.offset, &g.children));
                }
                Node::Boundary {
                    children, offset, ..
                } => add(*offset, children),
                _ => {}
            }
        }
        if blocks.is_empty() {
            return;
        }
        let Some((component, slots, is_compat)) = self.c.component_slots(element) else {
            return;
        };
        let slots: Vec<(String, Vec<CssSelector>)> = slots
            .into_iter()
            .filter(|s| s != "*")
            .map(|slot| {
                let selectors = CssSelector::parse_dialect(&slot, is_compat).unwrap_or_default();
                (slot, selectors)
            })
            .collect();
        for (block, children) in blocks {
            let name = block_label(self.c.template_info().text(), block).to_string();
            for child in children {
                let (node, offset) = match child {
                    Node::Element(e) => (Target::Element(e), e.offset),
                    Node::Template(t) => (Target::Template(t), t.offset),
                    _ => continue,
                };
                for slot in matching_slots(node, &slots) {
                    let blanks = if keeps_blanks {
                        "Note: the host component has `preserveWhitespaces: true` which may cause whitespace to affect content projection.\n"
                    } else {
                        ""
                    };
                    let message = format!(
                        "Node matches the \"{slot}\" slot of the \"{component}\" component, but will not be projected into the specific slot because the surrounding {name} has more than one node at its root. To project the node in the right slot, you can:\n\n\
                         1. Wrap the content of the {name} block in an <ng-container ngProjectAs=\"{slot}\"> to explicitly target the \"{slot}\" slot. Use this when all nodes in the block should be projected into the same slot.\n\
                         2. Split the content of the {name} block across multiple {name} blocks such that each one only has a single projectable node at its root. Use this when nodes in the block target different slots.\n\
                         3. Remove all content from the {name} block, except for the node being projected.\n\
                         {blanks}\n\
                         This check can be disabled using the `extendedDiagnostics.checks.controlFlowPreventingContentProjection = \"suppress\"` option of ngx.json."
                    );
                    self.report_as_is(check, offset, message);
                }
            }
        }
    }

    // ----- triggers of `@defer`

    fn defer_triggers(&mut self, d: &Defer) {
        const CHECK: Check = Check::DeferTriggerMisconfiguration;
        let (main, prefetch) = (&d.triggers, &d.prefetch);
        if main.immediate.is_some() {
            if main.places.len() > 1 {
                let message = "The 'immediate' trigger makes additional triggers redundant.";
                self.report(CHECK, d.offset, message);
            }
            if !prefetch.places.is_empty() {
                let message =
                    "Prefetch triggers have no effect because 'immediate' executes earlier.";
                self.report(CHECK, d.offset, message);
            }
        }
        if main.places.is_empty() && !prefetch.places.is_empty() {
            let message = "Define a main trigger when using 'prefetch' triggers. Without an explicit main trigger, @defer defaults to 'idle' and prefetch may have no effect.";
            self.report(CHECK, d.offset, message);
        }
        let [(kind, _)] = main.places[..] else { return };
        for (_, at) in prefetch.places.iter().filter(|(k, _)| *k == kind) {
            let message = match same_trigger(kind, main, prefetch) {
                Some(Same::Later { main, prefetch }) => format!(
                    "The Prefetch '{prefetch}' is not scheduled before the main '{main}', so it won't run prior to rendering. Lower the prefetch timing or remove it."
                ),
                Some(Same::Equal(name)) => format!(
                    "Prefetch '{name}' matches the main trigger and provides no benefit. Remove the prefetch modifier."
                ),
                None => continue,
            };
            self.report(CHECK, *at, &message);
        }
    }
}

/// Why a prefetch trigger is of no use.
enum Same {
    Equal(&'static str),
    Later { main: String, prefetch: String },
}

/// Compares the triggers of `kind`, which both sides have.
fn same_trigger(kind: TriggerKind, main: &Triggers, prefetch: &Triggers) -> Option<Same> {
    let reference = |t: &Triggers| {
        let trigger = match kind {
            TriggerKind::Hover => t.hover.as_ref(),
            TriggerKind::Interaction => t.interaction.as_ref(),
            _ => t.viewport.as_ref().map(|v| &v.trigger),
        };
        trigger.and_then(|t| t.reference.clone())
    };
    let same_reference = reference(main) == reference(prefetch);
    let equal = |is: bool, name| is.then_some(Same::Equal(name));
    match kind {
        TriggerKind::Timer => (prefetch.timer >= main.timer).then(|| Same::Later {
            main: format!("timer({}ms)", main.timer.unwrap_or_default()),
            prefetch: format!("timer({}ms)", prefetch.timer.unwrap_or_default()),
        }),
        TriggerKind::Idle => {
            let (a, b) = (main.idle.flatten(), prefetch.idle.flatten());
            let text = |t: Option<i64>| match t {
                Some(t) => format!("idle({t}ms)"),
                None => "idle".to_string(),
            };
            let is_later = match (a, b) {
                (Some(a), Some(b)) => b >= a,
                (a, b) => a == b,
            };
            is_later.then(|| Same::Later {
                main: text(a),
                prefetch: text(b),
            })
        }
        TriggerKind::Hover => equal(same_reference, "hover"),
        TriggerKind::Interaction => equal(same_reference, "interaction"),
        TriggerKind::Viewport => equal(
            same_reference && viewport_options(main) == viewport_options(prefetch),
            "viewport",
        ),
        TriggerKind::When => equal(main.when_source == prefetch.when_source, "when"),
        TriggerKind::Immediate => equal(true, "immediate"),
        TriggerKind::Never => equal(true, "never"),
    }
}

fn viewport_options(t: &Triggers) -> FxHashMap<&str, Option<Literal>> {
    let options = t.viewport.as_ref().and_then(|v| v.options.as_ref());
    options.map_or_else(FxHashMap::default, |o| literals(o))
}

/// The value of each option that is a literal. All the others are the same.
fn literals(options: &Ast) -> FxHashMap<&str, Option<Literal>> {
    let Ast::Map(entries) = options else {
        return FxHashMap::default();
    };
    let value = |a: &Ast| match a {
        Ast::Literal(Literal::Null) => None,
        Ast::Literal(Literal::Number(n)) => Some(Literal::Number(
            n.parse::<f64>()
                .map_or_else(|_| n.clone(), |n| n.to_string()),
        )),
        Ast::Literal(l) => Some(l.clone()),
        _ => None,
    };
    entries
        .iter()
        .filter_map(|(k, v)| match k {
            MapKey::Property(k) => Some((k.as_str(), value(v))),
            MapKey::Spread => None,
        })
        .collect()
}

/// The reads that give the value of an expression.
fn property_reads<'a>(ast: &'a Ast, out: &mut Vec<&'a Ast>) {
    match ast {
        Ast::Not(a) if matches!(a.ast, Ast::PropertyRead(..)) => out.push(a),
        Ast::PropertyRead(..) => out.push(ast),
        Ast::Conditional(c) => [&c.0, &c.1, &c.2]
            .into_iter()
            .for_each(|a| property_reads(a, out)),
        Ast::Parenthesized(a) | Ast::NonNull(a) => property_reads(a, out),
        _ => {}
    }
}

/// `fontSize` as `font-size`.
fn kebab_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 2);
    let mut previous = ' ';
    for c in name.chars() {
        if previous.is_ascii_lowercase() && c.is_ascii_uppercase() {
            out.push('-');
        }
        out.extend(c.to_lowercase());
        previous = c;
    }
    out
}

/// The number that an expression writes, also in a string.
fn number(ast: &Ast) -> Option<f64> {
    match ast {
        Ast::Unary { op, operand, .. } if op == "-" => number(operand).map(|n| -n),
        Ast::Unary { op, operand, .. } if op == "+" => number(operand),
        Ast::Literal(Literal::Number(n)) => n.parse().ok(),
        Ast::Literal(Literal::Str(s)) => dart_number(trim(s)),
        _ => None,
    }
}

/// `num.tryParse` of Dart.
fn dart_number(text: &str) -> Option<f64> {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(d) => (-1.0, d),
        None => (1.0, text.strip_prefix('+').unwrap_or(text)),
    };
    if let Some(hex) = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        #[allow(clippy::cast_precision_loss)]
        let value = u64::from_str_radix(hex, 16).ok()? as f64;
        return hex
            .bytes()
            .all(|c| c.is_ascii_hexdigit())
            .then_some(sign * value);
    }
    // Rust reads more words, and `1.`, which Dart does not.
    let is_plain = digits
        .bytes()
        .all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-'))
        && !digits.ends_with('.')
        && !digits.contains(".e")
        && !digits.contains(".E");
    is_plain
        .then(|| digits.parse().ok())
        .flatten()
        .map(|n: f64| sign * n)
}

/// `value`, which `ast` writes, as Dart prints it.
fn written_number(ast: &Ast, value: f64) -> String {
    let mut literal = ast;
    while let Ast::Unary { operand, .. } = literal {
        literal = operand;
    }
    // An integer prints as one and a double with its fraction.
    let is_double = match literal {
        Ast::Literal(Literal::Number(n) | Literal::Str(n)) => {
            !n.contains(['x', 'X']) && n.contains(['.', 'e', 'E'])
        }
        _ => false,
    };
    if is_double {
        crate::expr::dart_double(value)
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::{dart_number, imports_label, kebab_case};

    #[test]
    fn finds_the_label_of_the_imports() {
        let source = "@Component(imports : [A])";
        assert_eq!(imports_label(source, 21), Some(11));
        assert_eq!(imports_label("f([A])", 2), None);
    }

    #[test]
    fn reads_numbers_as_dart() {
        assert_eq!(dart_number("-1.5e2"), Some(-150.0));
        assert_eq!(dart_number("0x1F"), Some(31.0));
        assert_eq!(dart_number(".5"), Some(0.5));
        for text in ["", "1.", "1px", "inf", "0x", "1.e3"] {
            assert_eq!(dart_number(text), None, "{text}");
        }
        assert_eq!(kebab_case("borderTopWidth"), "border-top-width");
    }
}
