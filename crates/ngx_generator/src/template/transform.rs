//! Turns the HTML tree into the template syntax tree.

use std::sync::{Arc, LazyLock};

use regex::Regex;

use super::ast::{
    BindingKind, BoundAttribute, BoundEvent, BoundaryError, Content, Defer, DeferBranch, Element,
    EventKind, ForLoop, Icu, IfBranch, Node, Reference, SwitchGroup, Template, TextAttribute,
    Triggers, Variable,
};
use super::defer;
use super::i18n::{Message, Meta};
use super::ml::{
    self, Attribute, Block, Parameter, Parsed, TRIVIA, TemplateError, TextKind, TextSource, mapped,
    merge_ns_and_name, replace_ngsp, unit_map,
};
use super::schema::{SecurityContext, mapped_property, possible_security_contexts};
use crate::expr::{
    Ast, Expr, Position, TemplateBinding, parse_action, parse_binding, parse_interpolation,
    parse_simple_binding, parse_template_bindings,
};
use crate::names::trim;
use crate::selector::split_ns_name;

fn pattern(p: &str) -> Regex {
    Regex::new(p).expect("the pattern is valid")
}

static FOR_EXPRESSION: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"^\s*([0-9A-Za-z_$]*)\s+of\s+((?s:.)*)"));
static TRACK: LazyLock<Regex> = LazyLock::new(|| pattern(r"^track\s+((?s:.)*)"));
static DEFER_PARAMETER: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"^(?:(prefetch|hydrate)\s+)?(when|on)\s"));
static HYDRATE_NEVER: LazyLock<Regex> = LazyLock::new(|| pattern(r"^hydrate\s+never\s*$"));
static DEFER_NAME: LazyLock<Regex> = LazyLock::new(|| pattern(r"^name\s"));
static BOUNDARY_WHEN: LazyLock<Regex> = LazyLock::new(|| pattern(r"^when\s+([^\n\r]*)"));
static BOUNDARY_ALIAS: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"^\s*[$A-Za-z_][0-9A-Za-z_$]*\s*="));
static LET: LazyLock<Regex> = LazyLock::new(|| pattern(r"^let\s+((?s:.)*)"));
static ALIAS: LazyLock<Regex> = LazyLock::new(|| pattern(r"^as\s+(.*)"));
static IDENTIFIER: LazyLock<Regex> = LazyLock::new(|| pattern(r"^[$A-Za-z_][0-9A-Za-z_$]*$"));

const LOOP_VARIABLES: [&str; 6] = ["$index", "$first", "$last", "$even", "$odd", "$count"];

/// A property before its kind is known.
struct Property {
    name: String,
    value: PropertyValue,
    offset: Position,
    end: Position,
    key: Position,
}

enum PropertyValue {
    Literal,
    Default(Expr),
    TwoWay(Expr),
    LegacyAnimation(Expr),
    Animation(Expr),
}

/// Where a property binding goes.
pub(crate) struct Target {
    pub name: String,
    pub kind: BindingKind,
    pub unit: Option<String>,
}

fn namespace_css_variable(name: &str) -> String {
    match name.strip_prefix("--global--") {
        Some(rest) => format!("--{rest}"),
        None => format!("--%NS%{}", &name[2..]),
    }
}

/// Splits the name of a property binding.
pub(crate) fn property_target(name: &str, two_way: bool) -> Target {
    let mut parts = name.split('.');
    let head = parts.next().unwrap_or("");
    let rest = name.get(head.len() + 1..);
    if let Some(rest) = rest {
        let target = |name: String, kind, unit| Target { name, kind, unit };
        match head {
            "attr" => {
                let name = match rest.split_once(':') {
                    Some((ns, local)) => merge_ns_and_name(ns, local),
                    None => rest.to_string(),
                };
                return target(name, BindingKind::Attribute, None);
            }
            "class" => return target(rest.to_string(), BindingKind::Class, None),
            "style" => {
                let style = parts.next().unwrap_or("");
                let unit = parts.next().map(str::to_string);
                let name = if style.starts_with("--") {
                    namespace_css_variable(style)
                } else {
                    style.to_string()
                };
                return target(name, BindingKind::Style, unit);
            }
            "animate" => return target(name.to_string(), BindingKind::Animation, None),
            _ => {}
        }
    }
    let kind = if split_ns_name(name).0.is_some() {
        BindingKind::Attribute
    } else if two_way {
        BindingKind::TwoWay
    } else {
        BindingKind::Property
    };
    Target {
        name: name.to_string(),
        kind,
        unit: None,
    }
}

/// Parses a property binding of a host. `named` allows named arguments.
pub(crate) fn host_property(
    name: &str,
    expression: &str,
    named: bool,
) -> Result<(Target, Expr), String> {
    if name.is_empty() {
        return Err("Property name is missing in binding".to_string());
    }
    if let Some(n) = name
        .strip_prefix("animate-")
        .or_else(|| name.strip_prefix('@'))
    {
        if n.is_empty() {
            return Err("Animation trigger is missing".to_string());
        }
        let expression = if expression.is_empty() {
            "undefined"
        } else {
            expression
        };
        let ast = parse_binding(expression, 0, named)?;
        return Ok((
            Target {
                name: n.to_string(),
                kind: BindingKind::LegacyAnimation,
                unit: None,
            },
            ast,
        ));
    }
    let ast = parse_simple_binding(expression, named)?;
    if name
        .strip_prefix("attr.")
        .is_some_and(|n| n.starts_with(':'))
    {
        return Err(format!(
            "Binding to event attribute '{name}' is disallowed for security reasons"
        ));
    }
    Ok((property_target(name, false), ast))
}

/// Parses `name` and `handler` of an event binding. `at` is where the handler is
/// in the template.
pub(crate) fn parse_event(
    name: &str,
    handler: &str,
    at: usize,
    two_way: bool,
    named: bool,
) -> Result<BoundEvent, String> {
    if name.is_empty() {
        return Err("Event name is missing in binding".to_string());
    }
    let ast = parse_action(handler, at, named)?;
    if matches!(ast.ast, Ast::Empty) {
        return Err("Empty expressions are not allowed".to_string());
    }
    let is_assignable = is_assignable(&ast);
    let event = |name: &str, kind, target: Option<String>| BoundEvent {
        name: name.to_string(),
        kind,
        handler: ast,
        target,
        offset: 0,
        end: 0,
    };
    if let Some(name) = name.strip_prefix('@') {
        let Some((name, phase)) = name.split_once('.') else {
            return Err(format!(
                "The animation trigger output event (@{name}) is missing its phase value name"
            ));
        };
        let (name, phase) = (trim(name), trim(phase).to_lowercase());
        if name.is_empty() || !matches!(phase.as_str(), "start" | "done") {
            return Err(format!(
                "The animation output phase value \"{phase}\" for \"@{name}\" is not supported"
            ));
        }
        return Ok(event(name, EventKind::LegacyAnimation, Some(phase)));
    }
    if two_way && !is_assignable {
        return Err("Unsupported expression in a two-way binding".to_string());
    }
    let (target, event_name) = match name.split_once(':') {
        Some((t, n)) => (Some(trim(t).to_string()), trim(n)),
        None => (None, name),
    };
    let kind = if name.starts_with("animate.") {
        EventKind::Animation
    } else if two_way {
        EventKind::TwoWay
    } else {
        EventKind::Regular
    };
    Ok(event(
        event_name,
        kind,
        target.filter(|_| kind == EventKind::Regular),
    ))
}

fn is_assignable(ast: &Ast) -> bool {
    match ast {
        Ast::NonNull(a) => is_assignable(a),
        Ast::Call(r, args)
            if args
                .iter()
                .filter(|a| !matches!(a.ast, Ast::Named(..)))
                .count()
                == 1
                && r.implicit_name() == Some("$any") =>
        {
            is_assignable(&args[0])
        }
        Ast::PropertyRead(..) | Ast::KeyedRead(_) => !has_safe_receiver(ast),
        _ => false,
    }
}

fn has_safe_receiver(ast: &Ast) -> bool {
    match ast {
        Ast::SafePropertyRead(..) | Ast::SafeKeyedRead(_) => true,
        Ast::Parenthesized(a) | Ast::PropertyRead(a, _) | Ast::Call(a, _) => has_safe_receiver(a),
        Ast::KeyedRead(p) => has_safe_receiver(&p.0),
        _ => false,
    }
}

fn is_style_url_resolvable(url: &str) -> bool {
    if url.is_empty() || url.starts_with('/') {
        return false;
    }
    match url.split_once(':') {
        Some((scheme, _)) if !scheme.is_empty() && !scheme.contains(['/', '?', '#']) => {
            matches!(scheme, "package" | "asset")
        }
        _ => true,
    }
}

#[derive(PartialEq)]
enum Preparsed {
    Content,
    Style,
    StyleSheet(String),
    Script,
    Other,
}

struct PreparsedElement {
    kind: Preparsed,
    select: String,
    non_bindable: bool,
}

fn preparse(e: &ml::Element) -> PreparsedElement {
    let (mut select, mut href, mut rel, mut non_bindable) = ("", None, None, false);
    for a in &e.attrs {
        match a.name.to_lowercase().as_str() {
            "select" => select = &a.value,
            "href" => href = Some(a.value.as_str()),
            "rel" => rel = Some(a.value.as_str()),
            _ => non_bindable |= a.name == "ngNonBindable",
        }
    }
    let name = e.name.to_lowercase();
    let kind = if name == "ng-content" {
        Preparsed::Content
    } else if name == "style" {
        Preparsed::Style
    } else if split_ns_name(&name).1 == "script" {
        Preparsed::Script
    } else if name == "link" && rel == Some("stylesheet") {
        Preparsed::StyleSheet(href.unwrap_or("").to_string())
    } else {
        Preparsed::Other
    };
    PreparsedElement {
        kind,
        select: if select.is_empty() { "*" } else { select }.to_string(),
        non_bindable,
    }
}

/// The text of a template and how its expressions are read.
#[derive(Clone, Copy)]
struct Source<'a> {
    text: &'a str,
    /// Whether calls accept named arguments.
    named: bool,
}

impl Source<'_> {
    /// Parses `value`, a text that `source` describes and that starts at `start`.
    fn interpolation(
        self,
        value: &str,
        start: usize,
        source: &TextSource,
        collapsed: bool,
    ) -> Result<Option<Expr>, String> {
        if !value.contains("{{") {
            return Ok(None);
        }
        let map = unit_map(self.text, source, collapsed).map_err(|e| e.message)?;
        parse_interpolation(value, start, |n| mapped(&map, n), self.named)
    }
}

struct Transformer<'a> {
    source: Source<'a>,
    out: super::Template,
    in_message: bool,
}

/// Transforms the nodes of a template. `named` allows named arguments.
pub(super) fn transform(source: &str, nodes: &[ml::Node], named: bool) -> Parsed<super::Template> {
    let mut t = Transformer {
        source: Source {
            text: source,
            named,
        },
        out: super::Template::default(),
        in_message: false,
    };
    let mut result = t.siblings(nodes)?;
    number_slots(&mut result, &mut 0, &mut t.out.content_selectors);
    t.out.nodes = result;
    Ok(t.out)
}

/// Numbers the content slots in document order. While transforming, the
/// selectors are stored in the order the nodes are finished.
fn number_slots(nodes: &mut [Node], next: &mut usize, selectors: &mut Vec<String>) {
    fn visit(nodes: &mut [Node], next: &mut usize, finished: &[String], out: &mut Vec<String>) {
        for n in nodes {
            match n {
                Node::Content(c) => {
                    out.push(finished[c.slot].clone());
                    c.slot = *next;
                    *next += 1;
                    visit(&mut c.children, next, finished, out);
                }
                Node::Element(e) => visit(&mut e.children, next, finished, out),
                Node::Template(t) => visit(&mut t.children, next, finished, out),
                Node::If(branches) => branches
                    .iter_mut()
                    .for_each(|b| visit(&mut b.children, next, finished, out)),
                Node::Switch { groups, .. } => {
                    groups
                        .iter_mut()
                        .for_each(|g| visit(&mut g.children, next, finished, out));
                }
                Node::For(l) => {
                    visit(&mut l.children, next, finished, out);
                    if let Some(e) = &mut l.empty {
                        visit(e, next, finished, out);
                    }
                }
                Node::Defer(d) => {
                    visit(&mut d.children, next, finished, out);
                    for b in [&mut d.placeholder, &mut d.loading, &mut d.error]
                        .into_iter()
                        .flatten()
                    {
                        visit(&mut b.children, next, finished, out);
                    }
                }
                Node::Boundary {
                    children, errors, ..
                } => {
                    visit(children, next, finished, out);
                    errors
                        .iter_mut()
                        .for_each(|e| visit(&mut e.children, next, finished, out));
                }
                Node::Unsupported(children) => visit(children, next, finished, out),
                Node::Text(_) | Node::BoundText(..) | Node::Icu(_) | Node::Let { .. } => {}
            }
        }
    }
    let finished = std::mem::take(selectors);
    visit(nodes, next, &finished, selectors);
}

impl<'a> Transformer<'a> {
    fn unsupported(&mut self, offset: usize, feature: &str) {
        self.out
            .unsupported
            .push(TemplateError::unsupported(offset, feature));
    }

    /// Transforms siblings. Blocks such as `@else` belong to the one before.
    fn siblings(&mut self, nodes: &[ml::Node]) -> Parsed<Vec<Node>> {
        let mut out = Vec::with_capacity(nodes.len());
        let mut i = 0;
        while i < nodes.len() {
            let node = &nodes[i];
            i += 1;
            match node {
                ml::Node::Comment => {}
                ml::Node::Element(e) => out.extend(self.element(e)?),
                ml::Node::Text {
                    value,
                    offset,
                    source,
                    collapsed,
                    i18n,
                } => {
                    let names = if let Some(Meta::Text(names)) = i18n {
                        names.clone()
                    } else {
                        Vec::new()
                    };
                    let error = |m| TemplateError::new(*offset, m);
                    let start = if source.kind == TextKind::Raw {
                        *offset
                    } else {
                        source.start
                    };
                    let value = replace_ngsp(value);
                    let ast = self
                        .source
                        .interpolation(&value, start, source, *collapsed)
                        .map_err(error)?;
                    out.push(match ast {
                        Some(ast) => Node::BoundText(ast, names),
                        None => Node::Text(value.into_owned()),
                    });
                }
                ml::Node::Expansion(x) => out.extend(self.icu(x)?),
                ml::Node::Let {
                    name,
                    value,
                    offset,
                    value_offset,
                } => {
                    let value = parse_binding(value, *value_offset, self.source.named)
                        .map_err(|m| TemplateError::new(*offset, m))?;
                    if matches!(value.ast, Ast::Empty) {
                        return Err(TemplateError::new(
                            *offset,
                            "@let declaration value cannot be empty",
                        ));
                    }
                    out.push(Node::Let {
                        name: name.clone(),
                        value,
                        offset: *offset,
                    });
                }
                ml::Node::Block(b) => {
                    let connected: fn(&str) -> bool = match b.name.as_str() {
                        "if" => |n| matches!(n, "else" | "else if"),
                        "for" => |n| n == "empty",
                        "defer" => |n| matches!(n, "placeholder" | "loading" | "error"),
                        "boundary" => |n| n == "error",
                        _ => |_| false,
                    };
                    let mut blocks = Vec::new();
                    if matches!(b.name.as_str(), "if" | "for" | "defer" | "boundary") {
                        // Comments between the blocks have no output of their own.
                        while let Some(n) = nodes.get(i) {
                            match n {
                                ml::Node::Comment => {}
                                n if n.is_blank_text() => {}
                                ml::Node::Block(b) if connected(&b.name) => blocks.push(b),
                                _ => break,
                            }
                            i += 1;
                        }
                    }
                    out.push(self.block(b, &blocks)?);
                }
            }
        }
        Ok(out)
    }

    fn icu(&self, x: &ml::Expansion) -> Parsed<Option<Node>> {
        let Some(Meta::Message(message)) = &x.i18n else {
            return Ok(None);
        };
        let (mut variables, mut placeholders) = (Vec::new(), Vec::new());
        for (name, text, offset) in &message.placeholders {
            if name.starts_with("VAR_") {
                let mut ast = parse_binding(text, *offset, self.source.named)
                    .map_err(|m| TemplateError::new(*offset, m))?;
                // The expression of the interpolation that the official compiler
                // makes of it is what maps.
                ast.source = None;
                variables.push((trim(name).to_string(), ast));
            } else {
                let text = replace_ngsp(text);
                let ast = parse_interpolation(&text, *offset, |n| n, self.source.named)
                    .map_err(|m| TemplateError::new(*offset, m))?;
                let node = match ast {
                    Some(ast) => Node::BoundText(ast, Vec::new()),
                    None => Node::Text(text.into_owned()),
                };
                placeholders.push((name.clone(), node));
            }
        }
        Ok(Some(Node::Icu(Box::new(Icu {
            message: Arc::clone(message),
            variables,
            placeholders,
        }))))
    }

    fn block(&mut self, b: &Block, connected: &[&Block]) -> Parsed<Node> {
        match b.name.as_str() {
            "if" => self.if_block(b, connected),
            "for" => self.for_block(b, connected),
            "switch" => self.switch_block(b),
            "defer" => self.defer_block(b, connected),
            "boundary" => self.boundary_block(b, connected),
            "content" => {
                self.unsupported(b.offset, "@content");
                Ok(Node::Unsupported(self.siblings(&b.children)?))
            }
            name => Err(TemplateError::new(
                b.offset,
                format!("Unrecognized or misplaced block @{name}."),
            )),
        }
    }

    fn defer_block(&mut self, b: &Block, connected: &[&Block]) -> Parsed<Node> {
        let mut branches: [Option<DeferBranch>; 3] = [None, None, None];
        for c in connected {
            let slot = match c.name.as_str() {
                "placeholder" => 0,
                "loading" => 1,
                _ => 2,
            };
            if branches[slot].is_some() {
                let message = format!("@defer block can only have one @{} block", c.name);
                return Err(TemplateError::new(c.offset, message));
            }
            branches[slot] = Some(self.defer_branch(c)?);
        }
        let [placeholder, loading, error] = branches;
        let (mut triggers, mut prefetch, mut hydrate) = (
            Triggers::default(),
            Triggers::default(),
            Triggers::default(),
        );
        let mut has_name = false;
        for p in &b.parameters {
            let e = p.expression.as_str();
            let kind = DEFER_PARAMETER.captures(e);
            let part = |i: usize| kind.as_ref().and_then(|m| m.get(i)).map(|m| m.as_str());
            let target = match part(1) {
                Some("prefetch") => &mut prefetch,
                Some("hydrate") => &mut hydrate,
                _ => &mut triggers,
            };
            let parsed = match part(2) {
                Some("when") => defer::when(e, p.offset, target),
                Some("on") => defer::on(e, p.offset, target),
                _ if HYDRATE_NEVER.is_match(e) => {
                    let again = std::mem::replace(&mut hydrate.never, true);
                    if again {
                        Err("Duplicate \"never\" trigger is not allowed".to_string())
                    } else {
                        Ok(())
                    }
                }
                _ => match defer::after_keyword(e, 0).filter(|_| DEFER_NAME.is_match(e)) {
                    Some(n) if !has_name && IDENTIFIER.is_match(n) => {
                        has_name = true;
                        Ok(())
                    }
                    Some(n) => Err(format!("Invalid block name \"{n}\"")),
                    None => Err("Unrecognized trigger".to_string()),
                },
            };
            parsed.map_err(|m| TemplateError::new(p.offset, m))?;
        }
        if hydrate.never && !hydrate.has_only_never() {
            let message =
                "Cannot specify additional `hydrate` triggers if `hydrate never` is present";
            return Err(TemplateError::new(b.offset, message));
        }
        let children = self.siblings(&b.children)?;
        Ok(Node::Defer(Box::new(Defer {
            children,
            triggers,
            prefetch,
            hydrate,
            placeholder,
            loading,
            error,
            offset: b.offset,
            i18n: b.i18n.clone(),
        })))
    }

    fn defer_branch(&mut self, b: &Block) -> Parsed<DeferBranch> {
        let (mut minimum, mut after) = (None, None);
        for p in &b.parameters {
            let word = p.expression.split(char::is_whitespace).next().unwrap_or("");
            let slot = match (b.name.as_str(), word) {
                ("placeholder" | "loading", "minimum") => &mut minimum,
                ("loading", "after") => &mut after,
                _ => {
                    let message = format!(
                        "Unrecognized parameter in @{} block: \"{}\"",
                        b.name, p.expression
                    );
                    return Err(TemplateError::new(p.offset, message));
                }
            };
            let time = defer::after_keyword(&p.expression, 0).and_then(defer::parse_time);
            if time.is_none() || slot.is_some() {
                let message = format!("Invalid \"{word}\" parameter in @{} block", b.name);
                return Err(TemplateError::new(p.offset, message));
            }
            *slot = time;
        }
        Ok(DeferBranch {
            children: self.siblings(&b.children)?,
            minimum,
            after,
            i18n: b.i18n.clone(),
        })
    }

    fn boundary_block(&mut self, b: &Block, connected: &[&Block]) -> Parsed<Node> {
        if !b.parameters.is_empty() {
            return Err(TemplateError::new(
                b.offset,
                "@boundary block cannot have parameters",
            ));
        }
        let mut errors: Vec<BoundaryError> = Vec::new();
        for c in connected {
            if errors.last().is_some_and(|e| e.expression.is_none()) {
                let message = "Unconditional @error block must be the last @error block in the boundary chain";
                return Err(TemplateError::new(c.offset, message));
            }
            errors.push(self.boundary_error(c)?);
        }
        Ok(Node::Boundary {
            children: self.siblings(&b.children)?,
            errors,
            offset: b.offset,
            i18n: b.i18n.clone(),
        })
    }

    fn boundary_error(&mut self, b: &Block) -> Parsed<BoundaryError> {
        let mut variables: Vec<Variable> = ["$error", "$reset"]
            .map(|v| Variable {
                name: v.to_string(),
                value: v.to_string(),
            })
            .into();
        let mut expression = None;
        for p in &b.parameters {
            let error = |m: &str| TemplateError::new(p.offset, m);
            let declarations = LET
                .captures(&p.expression)
                .map(|m| m.get(1).map_or("", |m| m.as_str()));
            let alias = BOUNDARY_ALIAS
                .is_match(&p.expression)
                .then_some(p.expression.as_str());
            if let Some(text) = declarations.or(alias) {
                for part in text.split(',') {
                    let sides: Vec<&str> = part.split('=').collect();
                    let value = if let [_, v] = sides.as_slice() {
                        trim(v)
                    } else {
                        "$error"
                    };
                    let name = trim(sides[0]);
                    if !IDENTIFIER.is_match(name) || !matches!(value, "$error" | "$reset") {
                        return Err(error("Invalid @error block \"let\" parameter"));
                    }
                    if variables.iter().any(|v| v.name == name) {
                        return Err(error("Duplicate \"let\" parameter variable"));
                    }
                    variables.push(Variable {
                        name: name.to_string(),
                        value: value.to_string(),
                    });
                }
            } else if let Some(m) = BOUNDARY_WHEN.captures(&p.expression) {
                if expression.is_some() {
                    return Err(error("@error block can only have one \"when\" expression"));
                }
                // The official compiler drops what follows a line end.
                let at = p.offset + p.expression.find(&m[1]).unwrap_or(0);
                expression = Some(
                    parse_binding(&m[1], at, self.source.named)
                        .map_err(|m| TemplateError::new(p.offset, m))?,
                );
            } else {
                return Err(error("Unrecognized @error block parameter"));
            }
        }
        Ok(BoundaryError {
            variables,
            expression,
            children: self.siblings(&b.children)?,
            i18n: b.i18n.clone(),
        })
    }

    fn if_block(&mut self, main: &Block, connected: &[&Block]) -> Parsed<Node> {
        let mut branches = vec![self.conditional_branch(main)?];
        for (i, b) in connected.iter().enumerate() {
            if b.name == "else" {
                if i + 1 < connected.len() {
                    return Err(TemplateError::new(
                        b.offset,
                        "@else block must be last inside the conditional",
                    ));
                }
                if !b.parameters.is_empty() {
                    return Err(TemplateError::new(
                        b.offset,
                        "@else block cannot have parameters",
                    ));
                }
                let children = self.siblings(&b.children)?;
                branches.push(IfBranch {
                    expression: None,
                    alias: None,
                    children,
                    offset: b.offset,
                    i18n: b.i18n.clone(),
                });
            } else {
                branches.push(self.conditional_branch(b)?);
            }
        }
        Ok(Node::If(branches))
    }

    fn conditional_branch(&mut self, b: &Block) -> Parsed<IfBranch> {
        let Some((first, rest)) = b.parameters.split_first() else {
            return Err(TemplateError::new(
                b.offset,
                "Conditional block does not have an expression",
            ));
        };
        let expression = parameter(first, &first.expression)?;
        let mut alias = None;
        for p in rest {
            let Some(m) = ALIAS.captures(&p.expression) else {
                let message = format!("Unrecognized conditional parameter \"{}\"", p.expression);
                return Err(TemplateError::new(p.offset, message));
            };
            let name = trim(&m[1]);
            if alias.is_some() {
                return Err(TemplateError::new(
                    p.offset,
                    "Conditional can only have one \"as\" expression",
                ));
            }
            if !IDENTIFIER.is_match(name) {
                return Err(TemplateError::new(
                    p.offset,
                    "\"as\" expression must be a valid JavaScript identifier",
                ));
            }
            alias = Some(name.to_string());
        }
        let children = self.siblings(&b.children)?;
        Ok(IfBranch {
            expression: Some(expression),
            alias,
            children,
            offset: b.offset,
            i18n: b.i18n.clone(),
        })
    }

    fn for_block(&mut self, b: &Block, connected: &[&Block]) -> Parsed<Node> {
        let Some((first, rest)) = b.parameters.split_first() else {
            return Err(TemplateError::new(
                b.offset,
                "@for loop does not have an expression",
            ));
        };
        let invalid = || {
            let message = "Cannot parse expression. @for loop expression must match the pattern \"<identifier> of \
                           <expression>\"";
            TemplateError::new(first.offset, message)
        };
        let stripped = strip_parentheses(first)?;
        let m = FOR_EXPRESSION.captures(stripped).ok_or_else(invalid)?;
        if trim(&m[2]).is_empty() {
            return Err(invalid());
        }
        let item = m[1].to_string();
        if LOOP_VARIABLES.contains(&item.as_str()) {
            let message = format!(
                "@for loop item name cannot be one of {}.",
                LOOP_VARIABLES.join(", ")
            );
            return Err(TemplateError::new(first.offset, message));
        }
        let expression = parameter(first, &m[2])?;
        let mut context: Vec<Variable> = LOOP_VARIABLES
            .iter()
            .map(|v| Variable {
                name: (*v).to_string(),
                value: (*v).to_string(),
            })
            .collect();
        let mut track = None;
        for p in rest {
            if let Some(m) = LET.captures(&p.expression) {
                loop_variables(p, &m[1], &item, &mut context)?;
            } else if let Some(m) = TRACK.captures(&p.expression) {
                if track.is_some() {
                    return Err(TemplateError::new(
                        p.offset,
                        "@for loop can only have one \"track\" expression",
                    ));
                }
                let ast = parameter(p, &m[1])?;
                let mut pipe = false;
                ast.walk(&mut |a| pipe |= matches!(a, Ast::Pipe { .. }));
                if pipe {
                    return Err(TemplateError::new(
                        p.offset,
                        "Cannot use pipes in track expressions",
                    ));
                }
                track = Some(ast).filter(|a| !matches!(a.ast, Ast::Empty));
            } else {
                let message = format!("Unrecognized @for loop parameter \"{}\"", p.expression);
                return Err(TemplateError::new(p.offset, message));
            }
        }
        let Some(track) = track else {
            return Err(TemplateError::new(
                b.offset,
                "@for loop must have a \"track\" expression",
            ));
        };
        let (mut empty, mut empty_i18n, mut empty_offset) = (None, None, 0);
        for e in connected {
            if empty.is_some() {
                return Err(TemplateError::new(
                    e.offset,
                    "@for loop can only have one @empty block",
                ));
            }
            if !e.parameters.is_empty() {
                return Err(TemplateError::new(
                    e.offset,
                    "@empty block cannot have parameters",
                ));
            }
            empty = Some(self.siblings(&e.children)?);
            empty_i18n.clone_from(&e.i18n);
            empty_offset = e.offset;
        }
        let children = self.siblings(&b.children)?;
        let i18n = b.i18n.clone();
        Ok(Node::For(Box::new(ForLoop {
            item,
            expression,
            track,
            context,
            children,
            offset: b.offset,
            empty,
            empty_offset,
            i18n,
            empty_i18n,
        })))
    }

    fn switch_block(&mut self, b: &Block) -> Parsed<Node> {
        let [value] = b.parameters.as_slice() else {
            return Err(TemplateError::new(
                b.offset,
                "@switch block must have exactly one parameter",
            ));
        };
        let expression = parameter(value, &value.expression)?;
        let mut groups = Vec::new();
        let mut cases = Vec::new();
        let (mut has_default, mut exhaustive) = (false, false);
        for n in &b.children {
            let c = match n {
                ml::Node::Comment => continue,
                n if n.is_blank_text() => continue,
                ml::Node::Block(c)
                    if matches!(c.name.as_str(), "case" | "default" | "default never") =>
                {
                    c
                }
                n => {
                    let message = "@switch block can only contain @case and @default blocks";
                    return Err(TemplateError::new(n.offset(), message));
                }
            };
            if exhaustive {
                let message =
                    "@default block with \"never\" parameter must be the last case in a switch";
                return Err(TemplateError::new(c.offset, message));
            }
            if c.name == "case" {
                let [p] = c.parameters.as_slice() else {
                    return Err(TemplateError::new(
                        c.offset,
                        "@case block must have exactly one parameter",
                    ));
                };
                cases.push(Some(parameter(p, &p.expression)?));
            } else {
                if has_default {
                    return Err(TemplateError::new(
                        c.offset,
                        "@switch block can only have one @default block",
                    ));
                }
                has_default = true;
                if c.name == "default never" {
                    if !c.no_body || !c.children.is_empty() || !cases.is_empty() {
                        let message = "@default block with \"never\" parameter cannot have a body";
                        return Err(TemplateError::new(c.offset, message));
                    }
                    if let Some(p) = c.parameters.first() {
                        parameter(p, &p.expression)?;
                    }
                    exhaustive = true;
                    continue;
                }
                if !c.parameters.is_empty() {
                    return Err(TemplateError::new(
                        c.offset,
                        "@default block cannot have parameters",
                    ));
                }
                cases.push(None);
            }
            if !c.no_body {
                let children = self.siblings(&c.children)?;
                groups.push(SwitchGroup {
                    cases: std::mem::take(&mut cases),
                    children,
                    offset: c.offset,
                    i18n: c.i18n.clone(),
                });
            }
        }
        Ok(Node::Switch { expression, groups })
    }

    fn element(&mut self, e: &ml::Element) -> Parsed<Option<Node>> {
        let is_message = matches!(e.i18n, Some(Meta::Message(_)));
        if is_message {
            if self.in_message {
                let message = "Cannot mark an element as translatable inside of a translatable section. Please remove \
                               the nested i18n marker.";
                return Err(TemplateError::new(e.offset, message));
            }
            self.in_message = true;
        }
        let node = self.element_of_message(e, is_message)?;
        // The official compiler only leaves the section at an element that has a node.
        self.in_message &= !(is_message && node.is_some());
        Ok(node)
    }

    fn element_of_message(&mut self, e: &ml::Element, is_message: bool) -> Parsed<Option<Node>> {
        let pre = preparse(e);
        match &pre.kind {
            Preparsed::Script => return Ok(None),
            Preparsed::Style => {
                if let [ml::Node::Text { value, .. }] = e.children.as_slice() {
                    self.out.styles.push(value.clone());
                }
                return Ok(None);
            }
            Preparsed::StyleSheet(href) if is_style_url_resolvable(href) => {
                self.out.style_urls.push(href.clone());
                return Ok(None);
            }
            _ => {}
        }
        let is_template = split_ns_name(&e.name).1 == "ng-template";
        let mut a = self.attributes(&e.attrs, is_template)?;
        let children = if pre.non_bindable {
            self.non_bindable(&e.children)
        } else {
            self.siblings(&e.children)?
        };
        let node = if pre.kind == Preparsed::Content {
            let slot = self.out.content_selectors.len();
            self.out.content_selectors.push(pre.select);
            Node::Content(Content {
                attributes: e.attrs.iter().map(text_attribute).collect(),
                references: if self.source.named {
                    a.references
                } else {
                    Vec::new()
                },
                slot,
                children,
                offset: e.offset,
                i18n: e.i18n.clone(),
            })
        } else {
            let (inputs, _) = bindings(&e.name, a.properties, &e.attrs)?;
            if is_template {
                Node::Template(Template {
                    tag_name: Some(e.name.clone()),
                    attributes: a.attributes,
                    inputs,
                    outputs: a.events,
                    template_attributes: Vec::new(),
                    template_inputs: Vec::new(),
                    references: a.references,
                    variables: a.variables,
                    children,
                    offset: e.offset,
                    i18n: e.i18n.clone(),
                })
            } else {
                if e.name == "ng-container"
                    && let Some(b) = inputs.iter().find(|b| b.kind == BindingKind::Attribute)
                {
                    let message = "Attribute bindings are not supported on ng-container. Use property bindings instead.";
                    return Err(TemplateError::new(b.offset.base, message));
                }
                Node::Element(Element {
                    name: e.name.clone(),
                    attributes: a.attributes,
                    inputs,
                    outputs: a.events,
                    references: a.references,
                    children,
                    offset: e.offset,
                    i18n: e.i18n.clone(),
                })
            }
        };
        let Some((properties, variables)) = a.template.take() else {
            return Ok(Some(node));
        };
        let (template_inputs, template_attributes) = bindings("ng-template", properties, &e.attrs)?;
        let (tag_name, attributes) = match &node {
            Node::Element(e) => {
                let hoisted = e
                    .attributes
                    .iter()
                    .filter(|a| !a.name.starts_with("animate."))
                    .cloned()
                    .collect();
                (Some(e.name.clone()), hoisted)
            }
            Node::Content(_) => (Some("ng-content".to_string()), Vec::new()),
            _ => (None, Vec::new()),
        };
        Ok(Some(Node::Template(Template {
            tag_name,
            attributes,
            inputs: Vec::new(),
            outputs: Vec::new(),
            template_attributes,
            template_inputs,
            references: Vec::new(),
            variables,
            children: vec![node],
            offset: e.offset,
            i18n: e.i18n.clone().filter(|_| !(is_template && is_message)),
        })))
    }

    fn non_bindable(&mut self, nodes: &[ml::Node]) -> Vec<Node> {
        let mut out = Vec::new();
        for n in nodes {
            match n {
                ml::Node::Comment | ml::Node::Expansion(_) => {}
                ml::Node::Text { value, .. } => {
                    out.push(Node::Text(replace_ngsp(value).into_owned()))
                }
                ml::Node::Let { name, value, .. } => {
                    out.push(Node::Text(format!("@let {name} = {value};")))
                }
                ml::Node::Element(e) => {
                    if !matches!(preparse(e).kind, Preparsed::Content | Preparsed::Other) {
                        continue;
                    }
                    out.push(Node::Element(Element {
                        name: e.name.clone(),
                        attributes: e.attrs.iter().map(text_attribute).collect(),
                        inputs: Vec::new(),
                        outputs: Vec::new(),
                        references: Vec::new(),
                        children: self.non_bindable(&e.children),
                        offset: e.offset,
                        i18n: None,
                    }));
                }
                ml::Node::Block(b) => {
                    out.push(Node::Text(
                        self.source.text[b.offset..b.start_end].to_string(),
                    ));
                    out.append(&mut self.non_bindable(&b.children));
                    out.push(Node::Text(if b.no_body { "" } else { "}" }.to_string()));
                }
            }
        }
        out
    }

    fn attributes(&self, attrs: &[Attribute], is_template: bool) -> Parsed<Attributes<'a>> {
        let mut out = Attributes {
            source: self.source,
            attributes: Vec::new(),
            properties: Vec::new(),
            events: Vec::new(),
            references: Vec::new(),
            variables: Vec::new(),
            template: None,
        };
        for a in attrs {
            let error = |m: String| TemplateError::new(a.offset, m);
            let Some(key) = a.name.strip_prefix('*') else {
                if !out.attribute(a, is_template)? {
                    out.attributes.push(text_attribute(a));
                }
                continue;
            };
            if out.template.is_some() {
                return Err(error(
                    "Can't have multiple template bindings on one element.".to_string(),
                ));
            }
            let (mut properties, mut variables) = (Vec::new(), Vec::new());
            let start = if a.source.kind == TextKind::Raw {
                a.offset + a.name.len()
            } else {
                a.source.start
            };
            for b in
                parse_template_bindings(key, &a.value, start, self.source.named).map_err(error)?
            {
                match b {
                    TemplateBinding::Variable { key, value } => {
                        variables.push(Variable {
                            name: key,
                            value: value.unwrap_or_else(|| "$implicit".to_string()),
                        });
                    }
                    TemplateBinding::Expression {
                        key,
                        value,
                        at,
                        end,
                    } => {
                        let at = at.unwrap_or_else(|| (a.offset + 1).into());
                        properties.push(Property {
                            name: key,
                            value: value.map_or(PropertyValue::Literal, PropertyValue::Default),
                            offset: at,
                            end,
                            key: at,
                        });
                    }
                }
            }
            out.template = Some((properties, variables));
        }
        Ok(out)
    }
}

fn text_attribute(a: &Attribute) -> TextAttribute {
    TextAttribute {
        name: a.name.clone(),
        value: a.value.clone(),
        offset: a.offset.into(),
        end: a.end.into(),
        i18n: a.i18n.clone(),
    }
}

struct Attributes<'a> {
    source: Source<'a>,
    attributes: Vec<TextAttribute>,
    properties: Vec<Property>,
    events: Vec<BoundEvent>,
    references: Vec<Reference>,
    variables: Vec<Variable>,
    template: Option<(Vec<Property>, Vec<Variable>)>,
}

impl Attributes<'_> {
    /// Reads an attribute; returns whether it is a binding.
    fn attribute(&mut self, a: &Attribute, is_template: bool) -> Parsed<bool> {
        let error = |m: String| TemplateError::new(a.offset, m);
        let name = a.name.as_str();
        let wrapped = |open: &str, close: &str| {
            name.strip_prefix(open)
                .and_then(|n| n.strip_suffix(close))
                .filter(|n| !n.is_empty())
        };
        if let Some(n) = name.strip_prefix("bind-") {
            self.property(n, a, 5, false)?;
        } else if let Some(n) = name.strip_prefix("let-") {
            if !is_template {
                return Err(error(
                    "\"let-\" is only supported on ng-template elements.".to_string(),
                ));
            }
            if n.is_empty() || n.contains('-') {
                return Err(error("\"-\" is not allowed in variable names".to_string()));
            }
            self.variables.push(Variable {
                name: n.to_string(),
                value: a.value.clone(),
            });
        } else if let Some(n) = name.strip_prefix("ref-").or_else(|| name.strip_prefix('#')) {
            if n.is_empty() || n.contains('-') {
                return Err(error("\"-\" is not allowed in reference names".to_string()));
            }
            if self.references.iter().any(|r| r.name == n) {
                return Err(error(format!(
                    "Reference \"#{n}\" is defined more than once"
                )));
            }
            self.references.push(Reference {
                name: n.to_string(),
                value: a.value.clone(),
                offset: a.offset,
            });
        } else if let Some(n) = name.strip_prefix("on-") {
            self.event(n, a, false)?;
        } else if let Some(n) = name.strip_prefix("bindon-") {
            self.property(n, a, 7, true)?;
            self.event(&format!("{n}Change"), a, true)?;
        } else if let Some(n) = name.strip_prefix('@') {
            if !a.value.is_empty() || n.is_empty() {
                return Err(error(
                    "Assigning animation triggers via @prop=\"exp\" attributes is invalid."
                        .to_string(),
                ));
            }
            self.animation(n, a, "undefined")?;
        } else if name.starts_with("[(") {
            let Some(n) = wrapped("[(", ")]") else {
                return self.interpolated(a);
            };
            self.property(n, a, 2, true)?;
            self.event(&format!("{n}Change"), a, true)?;
        } else if let Some(n) = wrapped("[", "]") {
            self.property(n, a, 1, false)?;
        } else if let Some(n) = wrapped("(", ")") {
            self.event(n, a, false)?;
        } else {
            return self.interpolated(a);
        }
        Ok(true)
    }

    fn interpolated(&mut self, a: &Attribute) -> Parsed<bool> {
        let Some(ast) = self
            .source
            .interpolation(&a.value, a.value_offset(), &a.source, false)
            .map_err(|m| TemplateError::new(a.offset, m))?
        else {
            return Ok(false);
        };
        self.properties.push(Property {
            name: a.name.clone(),
            value: PropertyValue::Default(ast),
            offset: a.offset.into(),
            end: a.end.into(),
            key: a.offset.into(),
        });
        Ok(true)
    }

    fn animation(&mut self, name: &str, a: &Attribute, expression: &str) -> Parsed<()> {
        if name.is_empty() {
            return Err(TemplateError::new(a.offset, "Animation trigger is missing"));
        }
        let expression = if expression.is_empty() {
            "undefined"
        } else {
            expression
        };
        let ast = parse_binding(expression, a.value_offset(), self.source.named)
            .map_err(|m| TemplateError::new(a.offset, m))?;
        let value = PropertyValue::LegacyAnimation(ast);
        self.properties.push(Property {
            name: name.to_string(),
            value,
            offset: a.offset.into(),
            end: a.end.into(),
            key: a.offset.into(),
        });
        Ok(())
    }

    /// Reads the binding of `name`, which is `prefix` bytes after the start.
    fn property(&mut self, name: &str, a: &Attribute, prefix: usize, two_way: bool) -> Parsed<()> {
        if name.is_empty() {
            return Err(TemplateError::new(
                a.offset,
                "Property name is missing in binding",
            ));
        }
        if let Some(n) = name
            .strip_prefix("animate-")
            .or_else(|| name.strip_prefix('@'))
        {
            return self.animation(n, a, &a.value);
        }
        let ast = parse_binding(&a.value, a.value_offset(), self.source.named)
            .map_err(|m| TemplateError::new(a.offset, m))?;
        let value = if name.starts_with("animate.") {
            PropertyValue::Animation(ast)
        } else if two_way {
            PropertyValue::TwoWay(ast)
        } else {
            PropertyValue::Default(ast)
        };
        self.properties.push(Property {
            name: name.to_string(),
            value,
            offset: a.offset.into(),
            end: a.end.into(),
            key: (a.offset + prefix).into(),
        });
        Ok(())
    }

    fn event(&mut self, name: &str, a: &Attribute, two_way: bool) -> Parsed<()> {
        // Unlike a binding, a handler starts after the white space.
        let value = &self.source.text[a.source.start..a.source.end];
        let at = a.value_offset() + value.len() - value.trim_start_matches(TRIVIA).len();
        let e = parse_event(name, &a.value, at, two_way, self.source.named)
            .map_err(|m| TemplateError::new(a.offset, m))?;
        self.events.push(BoundEvent {
            offset: a.offset,
            end: a.end,
            ..e
        });
        Ok(())
    }
}

/// Splits properties into bound and fixed ones.
fn bindings(
    element: &str,
    properties: Vec<Property>,
    attrs: &[Attribute],
) -> Parsed<(Vec<BoundAttribute>, Vec<TextAttribute>)> {
    let message = |name: &str| -> Option<Arc<Message>> {
        attrs
            .iter()
            .rev()
            .filter(|a| a.name == name)
            .find_map(|a| a.i18n.clone())
    };
    let (mut bound, mut fixed) = (Vec::new(), Vec::new());
    for p in properties {
        let (offset, end, key) = (p.offset, p.end, p.key);
        let i18n = message(&p.name);
        let (value, two_way) = match p.value {
            PropertyValue::Literal => {
                fixed.push(TextAttribute {
                    name: p.name,
                    value: String::new(),
                    offset,
                    end,
                    i18n,
                });
                continue;
            }
            PropertyValue::LegacyAnimation(value) => {
                let security = SecurityContext::None;
                let kind = BindingKind::LegacyAnimation;
                bound.push(BoundAttribute {
                    name: p.name,
                    kind,
                    security,
                    value,
                    unit: None,
                    offset,
                    end,
                    key,
                    i18n,
                });
                continue;
            }
            PropertyValue::TwoWay(a) => (a, true),
            PropertyValue::Default(a) | PropertyValue::Animation(a) => (a, false),
        };
        let attribute = p.name.strip_prefix("attr.");
        let name = attribute.unwrap_or(&p.name);
        let (ns, ns_local) = split_ns_name(name);
        let local = name.rsplit(':').next().unwrap_or(name);
        let is_handler = |n: &str| n.to_lowercase().starts_with("on");
        if (attribute.is_some() || ns.is_none()) && name.starts_with(':')
            || attribute.is_some() && is_handler(local)
            || ns.is_some() && is_handler(ns_local)
        {
            let message =
                format!("Binding to event attribute '{name}' is disallowed for security reasons");
            return Err(TemplateError::new(offset.base, message));
        }
        let t = property_target(&p.name, two_way);
        let security = match t.kind {
            // The official compiler looks an attribute up before it normalizes the namespace.
            BindingKind::Attribute => {
                let name = attribute.unwrap_or_else(|| mapped_property(&p.name));
                possible_security_contexts(Some(element), name, true)[0]
            }
            BindingKind::Property | BindingKind::TwoWay => {
                possible_security_contexts(Some(element), mapped_property(&p.name), false)[0]
            }
            BindingKind::Style => SecurityContext::Style,
            _ => SecurityContext::None,
        };
        bound.push(BoundAttribute {
            name: t.name,
            kind: t.kind,
            security,
            value,
            unit: t.unit,
            offset,
            end,
            key,
            i18n,
        });
    }
    Ok((bound, fixed))
}

fn parameter(p: &Parameter, text: &str) -> Parsed<Expr> {
    // The dialect with named arguments has no blocks.
    let at = p.offset + p.expression.rfind(text).unwrap_or(0);
    parse_binding(text, at, false).map_err(|m| TemplateError::new(p.offset, m))
}

fn strip_parentheses(p: &Parameter) -> Parsed<&str> {
    let text = p.expression.as_str();
    let is_space = |c: char| c.is_whitespace();
    let (mut open, mut start, mut end) = (0, 0, text.len());
    for (i, c) in text.char_indices() {
        if c == '(' {
            start = i + 1;
            open += 1;
        } else if !is_space(c) {
            break;
        }
    }
    if open == 0 {
        return Ok(text);
    }
    for (i, c) in text.char_indices().rev() {
        if c == ')' {
            end = i;
            open -= 1;
            if open == 0 {
                break;
            }
        } else if !is_space(c) {
            break;
        }
    }
    if open != 0 {
        return Err(TemplateError::new(
            p.offset,
            "Unclosed parentheses in expression",
        ));
    }
    Ok(&text[start..end.max(start)])
}

fn loop_variables(
    p: &Parameter,
    text: &str,
    item: &str,
    context: &mut Vec<Variable>,
) -> Parsed<()> {
    for part in text.split(',') {
        let mut sides = part.split('=');
        let name = trim(sides.next().unwrap_or(""));
        let value = trim(sides.next().unwrap_or(""));
        let error = |m: &str| Err(TemplateError::new(p.offset, m));
        if name.is_empty() || value.is_empty() || sides.next().is_some() {
            return error("Invalid @for loop \"let\" parameter.");
        }
        if !IDENTIFIER.is_match(name) {
            return error("\"let\" parameter must be a valid JavaScript identifier");
        }
        if !LOOP_VARIABLES.contains(&value) {
            return error("Unknown \"let\" parameter variable.");
        }
        if name == item || context.iter().any(|v| v.name == name) {
            return error("Duplicate \"let\" parameter variable.");
        }
        context.push(Variable {
            name: name.to_string(),
            value: value.to_string(),
        });
    }
    Ok(())
}
