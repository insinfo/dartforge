//! The view classes of a component.

use std::cell::{Cell, OnceCell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use rustc_hash::{FxHashMap, FxHashSet};

use super::expression::{COMPAT_DOM_EVENT, Scope, Translator, pure_call, read_only};
use super::i18n::{BranchSlot, Messages, is_placeholder, node_key};
use super::members;
use super::writer::{CodeWriter, dart_string};
use super::{TemplateInfo, checks};
use crate::certain_types::{CertainMember, CertainType, CertainTypes, displayed_type};
use crate::compat::is_dom_element_type;
use crate::diagnostics::{
    Problem, missing_member_message, private_member_message, private_query_message,
};
use crate::emit::{CompilationScope, Compiler, HostDirectiveEntry, ScopeEntry};
use crate::expr::{Ast, Expr, Literal, Name, Position, Span};
use crate::extended_diagnostics::{Category, Check, CheckOptions};
use crate::host_directives::{HostDirectiveUse, dedupe};
use crate::member_types::{
    MemberType, SourceType, is_alias, is_immutable, is_immutable_of, member_of, member_of_type,
};
use crate::metadata::{
    DirectiveMeta, HostEntry, HostMeta, InputKind, InputMeta, OrderedMap, OutputKind, OutputMeta,
    Predicate, QueryMeta, Schemas, TemplateGuardKind, is_framework_library,
};
use crate::names::{is_identifier, mentions, parse_type_parameters, trim};
use crate::paths;
use crate::program::{DeclarationKind, Library};
use crate::scanner::{ConstExpr, ExprKind, scan_dart_library};
use crate::selector::{CssSelector, matches_in_order, split_ns_name};
use crate::source_names::SourceNames;
use crate::template::ast::{
    BindingKind, BoundAttribute, BoundEvent, BoundaryError, Content, Defer, DomTrigger, Element,
    EventKind, ForLoop, IfBranch, Node, Reference, SwitchGroup, Template, TextAttribute, Triggers,
};
use crate::template::i18n::Meta;
use crate::template::schema::{self, SecurityContext, is_aria_attribute, mapped_property};
use crate::template_maps;

/// The index of a view of the component.
pub(super) type ViewId = usize;
/// The index of a directive in the scope of the component.
type DirectiveId = usize;

#[derive(Clone, Copy, PartialEq)]
enum ViewKind {
    Component,
    Embedded,
    ForItem,
    Template,
    BoundaryError,
}

/// What declares a template variable.
#[derive(Clone, Copy, PartialEq)]
enum LocalKind {
    Variable,
    Reference,
    /// A `@let`, and whether the statement that computes it was generated.
    Let {
        defined: bool,
    },
}

/// What gives a template variable its value: an expression of a view, or the
/// items of one.
#[derive(Clone, Copy)]
struct Source<'a> {
    ast: &'a Ast,
    view: ViewId,
    is_item: bool,
}

/// A template variable.
struct Local<'a> {
    code: String,
    kind: LocalKind,
    source: Option<Source<'a>>,
    /// The type guard that reads the variable: the code before and after the path.
    guard: Option<(String, String)>,
    site: Option<usize>,
    uses: Vec<usize>,
    dependencies: OnceCell<Vec<usize>>,
}

#[derive(Clone)]
enum Narrowing {
    NonNull,
    Guard {
        guard: String,
        owner: ViewId,
        field: String,
    },
}

/// The argument of a type constructor.
struct SiteArgument {
    name: String,
    code: String,
    uses: Vec<usize>,
}

/// A place where the type arguments of a directive are inferred.
struct Site {
    view: ViewId,
    directive: DirectiveId,
    field: String,
    /// The type arguments that `directiveTypes` gives: nothing is inferred then.
    type_arguments: Option<String>,
    arguments: Vec<SiteArgument>,
}

/// Where nodes are added.
#[derive(Clone)]
pub(super) enum Parent {
    Host,
    Element(String),
    Root,
    Slot(String),
    Detached,
    ShadowContent {
        host: String,
        slot: Option<String>,
    },
    /// A message, in `placeholder` or between its placeholders.
    Message {
        block: usize,
        field: String,
        placeholder: Option<usize>,
    },
    /// The places of the branches of a block that go to different slots.
    Branches(Vec<Parent>),
    /// An `<ng-container>` of AngularDart in the content of a component: its
    /// children are projected one by one, and `anchor` is its own place.
    Container {
        anchor: Box<Parent>,
        projection: Rc<Projection>,
    },
}

/// The slots of a component and what goes to each one.
pub(super) struct Projection {
    /// The selectors of each slot. The wildcard has none.
    matchers: Vec<Vec<CssSelector>>,
    wildcard: Option<usize>,
    /// The variable of each slot.
    slots: Vec<String>,
    /// The host element, when the component has a shadow root.
    shadow: Option<String>,
    keeps_blanks: bool,
    is_compat: bool,
}

impl Projection {
    /// The place of the nodes of a slot, or of those that no slot selects.
    fn place(&self, slot: Option<usize>) -> Parent {
        let slot = slot.map(|s| self.slots[s].clone());
        match (&self.shadow, slot) {
            (Some(host), slot) => Parent::ShadowContent {
                host: host.clone(),
                slot,
            },
            (None, Some(s)) => Parent::Slot(s),
            (None, None) => Parent::Detached,
        }
    }

    fn slot_of_selector(&self, selector: Option<CssSelector>) -> Option<usize> {
        let found = selector.and_then(|s| {
            let mut matchers = self.matchers.iter();
            matchers.position(|m| m.iter().any(|x| x.matches(&s)))
        });
        found.or(self.wildcard)
    }

    fn slot_of(&self, child: &Node) -> Option<usize> {
        self.slot_of_selector(projection_selector(child))
    }

    /// The slot of each branch of a block, which is projected on its own.
    /// `None` for other nodes.
    fn slots_of(&self, child: &Node) -> Option<Vec<BranchSlot>> {
        let slot_of_branch =
            |children: &[Node]| self.slot_of_selector(branch_selector(children, self.keeps_blanks));
        Some(match child {
            Node::If(branches) => branches
                .iter()
                .map(|b| (node_key(b), slot_of_branch(&b.children)))
                .collect(),
            Node::Switch { groups, .. } => groups
                .iter()
                .map(|g| (node_key(g), slot_of_branch(&g.children)))
                .collect(),
            Node::For(l) => std::iter::once((node_key(child), slot_of_branch(&l.children)))
                .chain(l.empty.iter().map(|e| (node_key(e), slot_of_branch(e))))
                .collect(),
            Node::Boundary {
                children, errors, ..
            } => {
                let tagless = self.slot_of_selector(Some(tagless_selector()));
                std::iter::once((node_key(child), slot_of_branch(children)))
                    .chain(errors.iter().map(|e| (node_key(e), tagless)))
                    .collect()
            }
            _ => return None,
        })
    }

    /// The place of a node of the content.
    fn parent_for(self: &Rc<Self>, child: &Node) -> Parent {
        if let Node::Element(e) = child
            && self.is_compat
            && e.name == "ng-container"
        {
            return Parent::Container {
                anchor: Box::new(self.place(self.wildcard)),
                projection: Rc::clone(self),
            };
        }
        let branches = self.slots_of(child).unwrap_or_default();
        match branches.first() {
            None => self.place(self.slot_of(child)),
            Some((_, first)) if branches.iter().all(|(_, s)| s == first) => self.place(*first),
            _ => Parent::Branches(branches.iter().map(|(_, s)| self.place(*s)).collect()),
        }
    }
}

/// The placeholder argument of a message block.
fn placeholder_argument(placeholder: Option<usize>) -> String {
    placeholder.map_or_else(|| "-1".to_string(), |p| p.to_string())
}

impl Parent {
    fn append(&self, node: &str) -> String {
        match self {
            Parent::Host => format!("nr.appendChild(host, {node});"),
            Parent::Element(e)
            | Parent::ShadowContent {
                host: e,
                slot: None,
            } => {
                format!("nr.appendChild({e}, {node});")
            }
            Parent::Root => format!("root({node});"),
            Parent::Slot(s) => format!("{s}.add({node});"),
            Parent::Detached => String::new(),
            Parent::Branches(branches) => branches
                .first()
                .map_or_else(String::new, |p| p.append(node)),
            Parent::Container { anchor, .. } => anchor.append(node),
            Parent::ShadowContent {
                host,
                slot: Some(s),
            } => {
                let last = format!("{s}.last");
                let added = if is_identifier(node) { node } else { &last };
                format!("{s}.add({node}); nr.appendChild({host}, {added});")
            }
            Parent::Message {
                field, placeholder, ..
            } => {
                format!(
                    "{field}.append({}, {node});",
                    placeholder_argument(*placeholder)
                )
            }
        }
    }

    fn native(&self) -> Option<&str> {
        match self {
            Parent::Host => Some("host"),
            Parent::Element(e) => Some(e),
            _ => None,
        }
    }

    fn project(&self, component: &str, slot: usize) -> String {
        match self {
            Parent::Host => format!("{component}.project(host, {slot})"),
            Parent::Element(e)
            | Parent::ShadowContent {
                host: e,
                slot: None,
            } => {
                format!("{component}.project({e}, {slot})")
            }
            Parent::Root => format!("rootProjection({component}, {slot})"),
            Parent::Slot(s) => format!("ngx.addProjected({s}, {component}.projectedNodes({slot}))"),
            // A block projects nothing itself.
            Parent::Detached | Parent::Branches(_) => "false".to_string(),
            Parent::Container { anchor, .. } => anchor.project(component, slot),
            Parent::ShadowContent {
                host,
                slot: Some(s),
            } => format!(
                "({component}.project({host}, {slot}) && ngx.addProjected({s}, {component}.projectedNodes({slot})))"
            ),
            Parent::Message {
                field, placeholder, ..
            } => {
                let placeholder = placeholder_argument(*placeholder);
                format!("{field}.appendAll({placeholder}, {component}.projectedNodes({slot}))")
            }
        }
    }
}

struct Query<'a> {
    meta: &'a QueryMeta,
    owner: ViewId,
    field: String,
    ty: String,
    /// The node that declares a content query.
    host: Option<usize>,
    /// The directive of `host` that declares it.
    directive: Option<DirectiveId>,
    references: Option<Vec<String>>,
    type_name: Option<String>,
    read_name: Option<String>,
}

/// The statement that gives the result of a query to its directive.
struct Refresh {
    query: usize,
    is_compat: bool,
    statement: String,
}

enum QueryEntry {
    Match(Vec<(usize, Vec<String>)>),
    Views {
        views: Vec<ViewId>,
        container: String,
        container_views: String,
    },
}

/// What a query finds at a node.
enum Found {
    Directive(DirectiveId),
    TemplateRef,
    ElementRef,
    ViewContainerRef,
    /// A token that a directive provides, and whether with several values.
    Token(String, bool),
}

struct Ancestor {
    id: usize,
    transparent: bool,
    has_directives: bool,
    is_template: bool,
}

struct View {
    class_name: String,
    parent: Option<ViewId>,
    kind: ViewKind,
    depth: usize,
    fields: Vec<String>,
    create: CodeWriter,
    update: CodeWriter,
    members: Vec<String>,
    factories: Vec<(String, Vec<ViewId>)>,
    in_factory: bool,
    locals: FxHashMap<String, usize>,
    narrowings: FxHashMap<String, Narrowing>,
    tear_offs: FxHashMap<String, String>,
    injector: Option<String>,
    implicit_changed: Vec<String>,
    update_prologue: Vec<String>,
    query_entries: Vec<QueryEntry>,
    query_natives: FxHashMap<String, String>,
    content_refresh: Vec<Refresh>,
    view_refresh: Vec<Refresh>,
    /// The fields that an AngularDart view destroys, in order.
    destroyed: Vec<String>,
    /// The fields of the child components among them.
    destroyed_components: Vec<String>,
    references: FxHashMap<*const Reference, String>,
    /// The variable of each `@let`, by its expression.
    lets: FxHashMap<*const Expr, usize>,
    /// The elements that `@defer` triggers name.
    trigger_targets: FxHashMap<String, *const Element>,
    /// The fields that keep the node of trigger elements.
    trigger_fields: FxHashMap<*const Element, String>,
    next: usize,
    /// How many components and directives created so far may have content or
    /// view hooks.
    post_order_hooks: usize,
    create_body: OnceCell<String>,
    is_static: OnceCell<bool>,
}

/// The host directives that the nodes of a template apply, in a list that
/// grows while the views refer to its entries.
#[derive(Default)]
pub(super) struct AppliedDirectives(OnceCell<Box<(ScopeEntry, AppliedDirectives)>>);

/// The directives of a node.
#[derive(Default)]
struct NodeDirectives {
    component: Option<DirectiveId>,
    /// The host directives of the component, which are applied before it.
    component_hosts: Vec<DirectiveId>,
    /// The other ones, each host directive before the directives that match.
    others: Vec<DirectiveId>,
}

/// The directives of a node and the code that reaches them.
#[derive(Default)]
struct Host {
    component: Option<DirectiveId>,
    component_hosts: Vec<DirectiveId>,
    directives: Vec<DirectiveId>,
    /// How many of the first `directives` come before the component. In
    /// AngularDart they are the ones that `directives:` lists before it.
    before: usize,
    /// All of them in the order in which inputs are written and outputs
    /// listened to: host directives come first.
    all: Vec<DirectiveId>,
    component_field: String,
    typed_component: Option<String>,
    /// The field that resolves the conflicts between the classes and styles of
    /// the template and of the directives.
    styling: Option<String>,
    injector: Option<String>,
    /// The field of each directive and of its reference.
    fields: Vec<(DirectiveId, String, Option<String>)>,
    sites: Vec<(DirectiveId, usize)>,
}

impl Host {
    fn all(&self) -> impl Iterator<Item = DirectiveId> + '_ {
        self.all.iter().copied()
    }

    /// The directives that are created before the component.
    fn before_component(&self) -> impl DoubleEndedIterator<Item = DirectiveId> + '_ {
        let before = &self.directives[..self.before];
        self.component_hosts.iter().chain(before).copied()
    }

    fn after_component(&self) -> &[DirectiveId] {
        &self.directives[self.before..]
    }

    fn in_application_order(&self) -> impl DoubleEndedIterator<Item = DirectiveId> + '_ {
        let before = self.before_component().chain(self.component);
        before.chain(self.after_component().iter().copied())
    }

    fn field(&self, d: DirectiveId) -> Option<&(DirectiveId, String, Option<String>)> {
        self.fields.iter().find(|(f, ..)| *f == d)
    }

    fn instance(&self, d: DirectiveId) -> String {
        if self.component == Some(d) {
            return self
                .typed_component
                .clone()
                .unwrap_or_else(|| format!("{}.instance", self.component_field));
        }
        self.field(d).map_or_else(String::new, |f| f.1.clone())
    }

    fn site(&self, d: DirectiveId) -> Option<usize> {
        self.sites.iter().find(|(s, _)| *s == d).map(|(_, s)| *s)
    }
}

/// What gives the value of an input.
enum InputSource<'a> {
    Text(&'a TextAttribute),
    Binding(&'a BoundAttribute),
}

/// How a directive is created.
#[derive(Clone, Copy)]
struct DirectiveCreation {
    /// It is the only directive, registered and created by one call.
    single: bool,
    /// It has host bindings.
    bound: bool,
    /// The container that the node is, if it is not an element.
    container: Option<&'static str>,
}

/// What the template, or the `host` of a directive, binds of the classes or of
/// the styles of an element.
#[derive(Default)]
struct StylingSource<'s> {
    map: bool,
    fixed: bool,
    names: Vec<&'s str>,
}

impl<'s> StylingSource<'s> {
    /// The classes and the styles of a `host`.
    fn of_host(host: &'s HostMeta) -> [Self; 2] {
        let mut sources = ["class", "style"].map(|name| StylingSource {
            fixed: host.attributes.get(name).is_some(),
            ..StylingSource::default()
        });
        for HostEntry { name, .. } in &host.properties.0 {
            if name == "class" {
                sources[0].map = true;
            } else if name == "style" {
                sources[1].map = true;
            } else if let Some(class) = name.strip_prefix("class.") {
                sources[0].names.push(class);
            } else if let Some(style) = name.strip_prefix("style.") {
                // What follows the dot is the unit. Custom properties may have dots.
                let end = if style.starts_with("--") {
                    None
                } else {
                    style.find('.')
                };
                sources[1].names.push(&style[..end.unwrap_or(style.len())]);
            }
        }
        sources
    }

    /// Whether two sources may bind the same name. A fixed value is only in the
    /// way of a map, which gives it back.
    fn collide(sources: &[Self]) -> bool {
        sources.iter().enumerate().any(|(i, a)| {
            sources.iter().enumerate().any(|(j, b)| {
                i != j
                    && (a.map && (b.map || b.fixed || !b.names.is_empty())
                        || a.names.iter().any(|n| b.names.contains(n)))
            })
        })
    }
}

/// What [`Component::instantiate`] needs to know about a node.
struct NodeInfo<'n> {
    native: &'n str,
    directives: NodeDirectives,
    injector: &'n str,
    attributes: &'n [TextAttribute],
    inputs: &'n [BoundAttribute],
    references: &'n [Reference],
    has_container: bool,
    is_template: bool,
}

/// The node given to queries, references and projection.
#[derive(Clone, Copy)]
pub(super) enum Target<'n> {
    Element(&'n Element),
    Template(&'n Template),
}

impl<'n> Target<'n> {
    fn references(self) -> &'n [Reference] {
        match self {
            Target::Element(e) => &e.references,
            Target::Template(t) => &t.references,
        }
    }
}

/// What a reference without a value stands for.
enum ReferenceTarget<'n> {
    Element {
        native: &'n str,
        tag: &'n str,
        namespace: Option<&'n str>,
    },
    Container(&'n str),
    Template {
        template: Option<&'n str>,
        anchor: &'n str,
    },
}

/// Finds the directives of a scope that match a node.
pub(super) struct Matcher {
    selectors: Vec<(DirectiveId, CssSelector)>,
}

impl Matcher {
    /// Parses the selectors of a scope, which are valid: the metadata drops the
    /// others.
    pub fn new(scope: &CompilationScope) -> Self {
        let mut selectors = Vec::new();
        for (i, d) in scope.directives.iter().enumerate() {
            let Some(s) = d.meta.selector.as_deref().filter(|s| !s.is_empty()) else {
                continue;
            };
            let parsed = CssSelector::parse_dialect(s, d.meta.is_compat).unwrap_or_default();
            selectors.extend(parsed.into_iter().map(|s| (i, s)));
        }
        Matcher { selectors }
    }

    /// The directives that match, in the order of the scope.
    pub fn matches(&self, node: Target<'_>) -> Vec<DirectiveId> {
        let s = node_selector(node);
        let mut found: Vec<DirectiveId> = Vec::new();
        for (d, selector) in &self.selectors {
            if found.last() != Some(d) && selector.matches(&s) {
                found.push(*d);
            }
        }
        found
    }
}

pub(super) struct Component<'a> {
    compiler: &'a Compiler,
    meta: &'a DirectiveMeta,
    scope: &'a CompilationScope,
    names: &'a RefCell<SourceNames>,
    /// The directives of the scope, then the host directives in use.
    entries: Vec<&'a ScopeEntry>,
    /// What each host directive in use exposes.
    exposed: Vec<(OrderedMap, OrderedMap)>,
    /// Where the next host directive goes.
    applied: &'a AppliedDirectives,
    template: &'a TemplateInfo,
    problems: &'a mut Vec<Problem>,
    warnings: &'a mut Vec<Problem>,
    matcher: Matcher,
    /// Whether the template uses each directive and each pipe of the scope.
    used_directives: Vec<Cell<bool>>,
    used_pipes: Vec<Cell<bool>>,
    /// The fields of the component view with the pure pipes of an AngularDart
    /// template, by name.
    shared_pipes: Vec<(String, String)>,
    defer_references: Vec<&'a str>,
    pub(super) messages: Messages,
    /// The node being generated.
    node: usize,
    views: Vec<View>,
    locals: Vec<Local<'a>>,
    sites: Vec<Site>,
    queries: Vec<Query<'a>>,
    active_queries: Vec<usize>,
    ancestors: Vec<Ancestor>,
    hosts: usize,
    view_count: usize,
    local_uses: Vec<Vec<usize>>,
    type_parameters: String,
    type_arguments: String,
    participation: RefCell<FxHashMap<(ViewId, usize), bool>>,
    /// Whether the views name classes of `package:web`.
    uses_web_types: bool,
    types: CertainTypes<'a>,
    /// The reads whose members were checked: an expression may be translated
    /// more than once.
    checked: FxHashSet<*const Ast>,
}

/// What a two-way binding writes to.
#[derive(Clone, Copy, PartialEq)]
enum TwoWayTarget {
    /// A member of the component that holds a writable signal.
    Signal,
    /// A member that does not hold a signal.
    Plain,
    /// A template variable, which can only hold a writable signal.
    Local,
    Unknown,
}

/// What a track expression can read besides the members of the component.
struct Track {
    /// The variables and their code.
    names: Vec<(String, String)>,
    /// The other names that the view of the loop declares.
    forbidden: Vec<String>,
    /// The variables that the error names.
    allowed: String,
}

/// The scope of the expressions of a view.
struct ViewScope<'s, 'a> {
    component: &'s mut Component<'a>,
    view: ViewId,
    injector: &'s str,
    track: Option<Track>,
}

impl Scope for ViewScope<'_, '_> {
    fn with_source_span(&mut self, code: String, span: Span) -> String {
        self.component.spanned(code, span)
    }

    fn resolve_local(&mut self, name: &str) -> Option<String> {
        let Some(track) = &self.track else {
            return self.component.lookup(self.view, name).map(|(_, code)| code);
        };
        let names = &mut track.names.iter();
        names.find(|(n, _)| n == name).map(|(_, code)| code.clone())
    }

    /// The bindings of a view run in order, its listeners and the views in it
    /// run after them.
    fn check_local_read(&mut self, name: &str) {
        if let Some(track) = &self.track {
            if track.names.iter().any(|(n, _)| n == name)
                || !track.forbidden.iter().any(|n| n == name)
                    && self.component.lookup(self.view, name).is_none()
            {
                return;
            }
            let message = format!(
                "Cannot access '{name}' inside of a track expression. Only {} and properties on the \
                 containing component are available to this expression.",
                track.allowed
            );
            return self.error(message);
        }
        let c = &*self.component;
        if let Some(l) = c.views[self.view].locals.get(name)
            && c.locals[*l].kind == (LocalKind::Let { defined: false })
        {
            self.error(format!(
                "Cannot read @let declaration '{name}' before it has been defined."
            ));
        }
    }

    fn illegal_local_write(&mut self, name: &str) {
        let c = &*self.component;
        let local = c
            .chain(self.view)
            .find_map(|v| c.views[v].locals.get(name))
            .map(|l| c.locals[*l].kind);
        self.error(match local {
            Some(LocalKind::Let { .. }) if !self.is_compat() => {
                format!("Cannot assign to @let declaration '{name}'.")
            }
            Some(LocalKind::Variable) if !self.is_compat() => format!(
                "Cannot use variable '{name}' as the left-hand side of an assignment expression. \
                 Template variables are read-only."
            ),
            _ => read_only(name),
        });
    }

    fn context(&self) -> &'static str {
        "ctx"
    }

    fn member_type(&self, name: &str) -> Option<String> {
        members::member_type(&self.component.meta.class, name)
    }

    fn pipe(&mut self, name: &str, args: Vec<String>) -> String {
        let scope = self.component.scope;
        let Some(index) = scope.pipes.iter().position(|(n, _)| n == name) else {
            self.error(format!("No pipe found with name '{name}'."));
            return "null".to_string();
        };
        self.component.used_pipes[index].set(true);
        let entry = &scope.pipes[index].1;
        let (c, v) = (&mut *self.component, self.view);
        let instance = format!(
            "ngx.instantiatePipe({}, {}, this)",
            entry.def_ref(),
            self.injector
        );
        let (n, args) = (args.len(), args.join(", "));
        // The expressions of an AngularDart component share its pure pipes,
        // which belong to the component view.
        if c.meta.is_compat && entry.meta.pure && n <= 4 {
            let shared = c.shared_pipe(name, &entry.def_ref());
            let f = c.next(v, "_pp");
            let path = "declaration.".repeat(c.views[v].depth);
            c.field(
                v,
                format!("late final {f} = ngx.Pure{n}({path}{shared}.transform);"),
            );
            return format!("{f}.call({args})");
        }
        if entry.meta.pure && n <= 4 {
            let f = c.next(v, "_pp");
            c.field(
                v,
                format!("late final {f} = ngx.Pure{n}({instance}.transform);"),
            );
            return format!("{f}.call({args})");
        }
        let p = c.next(v, "_p");
        c.field(v, format!("late final {p} = {instance};"));
        if !entry.meta.pure {
            return format!("{p}.transform({args})");
        }
        let slot = c.next(v, "_pp");
        c.field(v, format!("final {slot} = ngx.PureSlot();"));
        let params: Vec<String> = (0..n).map(|i| format!("ngx.typedValue(a[{i}])")).collect();
        format!(
            "ngx.pureFunctionV({slot}, [{args}], (a) => {p}.transform({}))",
            params.join(", ")
        )
    }

    fn is_compat(&self) -> bool {
        self.component.meta.is_compat
    }

    fn resolve_export(&self, name: &str) -> Option<String> {
        self.component.is_export(name).then(|| name.to_string())
    }

    fn static_member(&self, name: &str) -> Option<String> {
        members::static_member(self.component.meta, name)
    }

    fn method_tear_off(&mut self, name: &str) -> Option<String> {
        let (c, v) = (&mut *self.component, self.view);
        if !c.own_member(name).is_some_and(|m| m.is_method) {
            return None;
        }
        if let Some(f) = c.views[v].tear_offs.get(name) {
            return Some(f.clone());
        }
        let f = c.next(v, "_to");
        c.field(v, format!("late final {f} = ctx.{name};"));
        c.views[v].tear_offs.insert(name.to_string(), f.clone());
        Some(f)
    }

    fn web_event(&mut self, class: &str) -> String {
        self.component.uses_web_types = true;
        format!("($event.native as ngxw.{class})")
    }

    fn private_member(&mut self, name: &Name) {
        let place = format!("the template of {}", self.component.meta.name());
        let message = private_member_message(name, &place);
        self.component.coded_error(name.at, "NGX0003", message);
    }

    /// The variables of a loop are not those of its view, so only the members of
    /// the component are checked in a track expression.
    fn check_member(&mut self, read: &Ast, name: &Name, is_root: bool) {
        if let Some(track) = &self.track
            && (!is_root
                || track.forbidden.contains(&name.text)
                || self.component.lookup(self.view, name).is_some())
        {
            return;
        }
        self.component.check_member(self.view, read, name, is_root);
    }

    fn pure_function(&mut self, args: &[String], build: &dyn Fn(&[String]) -> String) -> String {
        if self.track.is_some() {
            return build(args);
        }
        let slot = self.component.next(self.view, "_pf");
        self.component
            .field(self.view, format!("final {slot} = ngx.PureSlot();"));
        pure_call(&slot, args, build)
    }

    fn error(&mut self, message: String) {
        self.component.error(0, message);
    }

    fn narrows(&self) -> bool {
        self.component
            .chain(self.view)
            .any(|v| !self.component.views[v].narrowings.is_empty())
    }

    fn local_key(&mut self, name: &str) -> Option<String> {
        let (owner, _) = self.component.lookup(self.view, name)?;
        Some(format!("{}#{name}", self.component.views[owner].class_name))
    }

    fn narrow(&self, key: &str, code: &str) -> Option<String> {
        let c = &*self.component;
        let n = c
            .chain(self.view)
            .find_map(|v| c.views[v].narrowings.get(key))?;
        Some(match n {
            Narrowing::NonNull => format!("{code}!"),
            Narrowing::Guard {
                guard,
                owner,
                field,
            } => {
                let path = "declaration.".repeat(c.views[self.view].depth - c.views[*owner].depth);
                format!("{guard}({path}{field}, {code})")
            }
        })
    }
}

const CONTROL_PROPERTIES: [(&str, &[BindingKind], bool); 4] = [
    ("formField", &[BindingKind::Property], false),
    ("formControl", &[BindingKind::Property], false),
    ("formControlName", &[BindingKind::Property], true),
    (
        "ngModel",
        &[BindingKind::Property, BindingKind::TwoWay],
        true,
    ),
];

const LOOP_CONTEXT: [(&str, &str); 6] = [
    ("$index", "index"),
    ("$count", "count"),
    ("$first", "first"),
    ("$last", "last"),
    ("$even", "even"),
    ("$odd", "odd"),
];

fn is_input_binding(b: &BoundAttribute) -> bool {
    matches!(b.kind, BindingKind::Property | BindingKind::TwoWay)
}

fn is_animation(name: &str) -> bool {
    name.starts_with("animate.")
}

fn add_class_names(s: &mut CssSelector, value: &str) {
    crate::names::trim(value)
        .split(char::is_whitespace)
        .for_each(|c| s.add_class_name(c));
}

/// The selector that describes a node to directives.
fn node_selector(node: Target<'_>) -> CssSelector {
    let mut attributes: Vec<(&str, &str)> = Vec::new();
    let mut set = |name, value| match attributes.iter_mut().find(|(n, _)| *n == name) {
        Some(e) => e.1 = value,
        None => attributes.push((name, value)),
    };
    let (element, texts, inputs, outputs) = match node {
        Target::Element(e) => (e.name.as_str(), &e.attributes, &e.inputs, &e.outputs),
        Target::Template(t) => ("ng-template", &t.attributes, &t.inputs, &t.outputs),
    };
    match node {
        Target::Template(t)
            if t.tag_name
                .as_deref()
                .is_none_or(|n| split_ns_name(n).1 != "ng-template") =>
        {
            t.template_attributes.iter().for_each(|a| set(&a.name, ""));
            t.template_inputs.iter().for_each(|a| set(&a.name, ""));
        }
        _ => {
            texts.iter().for_each(|a| set(&a.name, &a.value));
            inputs
                .iter()
                .filter(|b| is_input_binding(b))
                .for_each(|b| set(&b.name, ""));
            outputs.iter().for_each(|o| set(&o.name, ""));
        }
    }
    let mut s = CssSelector {
        element: Some(split_ns_name(element).1.to_string()),
        ..CssSelector::default()
    };
    for (name, value) in attributes {
        s.add_attribute(split_ns_name(name).1, value);
        if name.eq_ignore_ascii_case("class") {
            add_class_names(&mut s, value);
        }
    }
    s
}

/// The slots that a node matches, as the official compiler finds them.
pub(super) fn matching_slots<'s>(
    node: Target<'_>,
    slots: &'s [(String, Vec<CssSelector>)],
) -> Vec<&'s str> {
    let lists: Vec<&[CssSelector]> = slots.iter().map(|(_, s)| s.as_slice()).collect();
    matches_in_order(&lists, &node_selector(node))
        .into_iter()
        .map(|i| slots[i].0.as_str())
        .collect()
}

fn add_projection_attribute(s: &mut CssSelector, name: &str, value: &str) {
    s.add_attribute(split_ns_name(name).1, value);
    if name.eq_ignore_ascii_case("class") {
        add_class_names(s, value);
    }
}

/// The selector of a node without tag name nor attributes (text, ICU
/// expressions and blocks): only selectors made of `:not()` match it.
fn tagless_selector() -> CssSelector {
    CssSelector {
        element: Some(String::new()),
        ..CssSelector::default()
    }
}

/// The names of the references and `@let`s that `nodes` declare in their view.
fn declared_names(nodes: &[Node], out: &mut Vec<String>) {
    for n in nodes {
        match n {
            Node::Element(e) => {
                out.extend(e.references.iter().map(|r| r.name.clone()));
                declared_names(&e.children, out);
            }
            Node::Template(t) => out.extend(t.references.iter().map(|r| r.name.clone())),
            Node::Let { name, .. } => out.push(name.clone()),
            _ => {}
        }
    }
}

/// The inputs that the attributes and bindings of a node set.
fn bound_names(node: Target<'_>) -> Vec<&str> {
    let (attributes, inputs, more) = match node {
        Target::Element(e) => (&e.attributes, &e.inputs, None),
        Target::Template(t) => (
            &t.attributes,
            &t.inputs,
            Some((&t.template_attributes, &t.template_inputs)),
        ),
    };
    let mut out = Vec::new();
    for (attributes, inputs) in std::iter::once((attributes, inputs)).chain(more) {
        out.extend(attributes.iter().map(|a| a.name.as_str()));
        out.extend(
            inputs
                .iter()
                .filter(|b| is_input_binding(b))
                .map(|b| b.name.as_str()),
        );
    }
    out
}

/// The name of an element, empty for a template.
fn native_tag(node: Target<'_>) -> &str {
    match node {
        Target::Element(e) => &e.name,
        Target::Template(_) => "",
    }
}

/// Whether the node is a comment in the document.
fn is_container(node: Target<'_>, tag: &str) -> bool {
    matches!(node, Target::Template(_)) || matches!(tag, "ng-container" | "ng-template")
}

/// Whether the binding is the `src` of an `<img>` or `<video>` that may hold
/// anything but a string.
fn is_media_source(b: &BoundAttribute, tag: &str) -> bool {
    b.name == "src"
        && matches!(tag, "img" | "video")
        && !matches!(b.value.unwrapped(), Ast::Interpolation { .. })
}

fn unknown_property(name: &str, tag: &str) -> String {
    let tag = split_ns_name(tag).1;
    let message = format!("Can't bind to '{name}' since it isn't a known property of '{tag}'.");
    let any =
        "To allow any property add 'noErrorsSchema' to the '@Component.schemas' of this component.";
    if tag.starts_with("ng-") {
        return format!(
            "{message}\n1. If '{name}' is an Angular directive, then add 'CommonModule' to the \
             '@Component.imports' of this component.\n2. {any}"
        );
    }
    if !tag.contains('-') {
        return message;
    }
    format!(
        "{message}\n1. If '{tag}' is an Angular component and it has '{name}' input, then verify that it \
         is included in the '@Component.imports' of this component.\n2. If '{tag}' is a Web Component \
         then add 'customElementsSchema' to the '@Component.schemas' of this component to suppress this \
         message.\n3. {any}"
    )
}

/// The state inputs of custom controls, which `[formField]` sets.
const CONTROL_INPUTS: [&str; 16] = [
    "errors",
    "dirty",
    "disabled",
    "disabledReasons",
    "hidden",
    "invalid",
    "name",
    "pending",
    "readonly",
    "touched",
    "max",
    "maxLength",
    "min",
    "minLength",
    "pattern",
    "required",
];

/// The selector that describes a node to the content slots of its parent.
/// `None` for an invalid `ngProjectAs`.
fn projection_selector(node: &Node) -> Option<CssSelector> {
    let attributes = match node {
        Node::Element(e) => e.attributes.as_slice(),
        Node::Template(t) => &t.attributes,
        Node::Content(c) => &c.attributes,
        _ => &[],
    };
    if let Some(a) = attributes.iter().find(|a| a.name == "ngProjectAs") {
        return CssSelector::parse(&a.value).ok()?.into_iter().next();
    }
    match node {
        Node::Element(e) => Some(node_selector(Target::Element(e))),
        Node::Template(t) => Some(template_projection_selector(t)),
        Node::Content(c) => {
            let mut s = tagless_selector();
            for a in c.attributes.iter().filter(|a| a.name != "select") {
                add_projection_attribute(&mut s, &a.name, &a.value);
            }
            Some(s)
        }
        _ => Some(tagless_selector()),
    }
}

/// The selector of a branch of a block: that of its single root element, if any.
fn branch_selector(children: &[Node], keeps_blanks: bool) -> Option<CssSelector> {
    // It does not matter where the declarations end up.
    let mut roots = children
        .iter()
        .filter(|n| !matches!(n, Node::Let { .. }) && (keeps_blanks || !n.is_blank()));
    match (roots.next(), roots.next()) {
        (Some(root @ Node::Element(_)), None) => projection_selector(root),
        (Some(root @ Node::Template(t)), None) if t.tag_name.is_some() => projection_selector(root),
        _ => Some(tagless_selector()),
    }
}

fn template_projection_selector(t: &Template) -> CssSelector {
    let tag = t.tag_name.as_deref().map(|n| split_ns_name(n).1);
    if tag == Some("ng-template") {
        return node_selector(Target::Template(t));
    }
    let mut s = CssSelector {
        element: tag.map(str::to_string),
        ..CssSelector::default()
    };
    for a in &t.attributes {
        add_projection_attribute(&mut s, &a.name, &a.value);
    }
    // The bindings of the element that the structural directive wraps.
    if let Some(Node::Element(e)) = t.children.first() {
        for i in &e.inputs {
            use BindingKind as K;
            if matches!(i.kind, K::Property | K::Class | K::Style | K::TwoWay) {
                add_projection_attribute(&mut s, &i.name, "");
            }
        }
        for o in e
            .outputs
            .iter()
            .filter(|o| o.kind != EventKind::LegacyAnimation)
        {
            add_projection_attribute(&mut s, &o.name, "");
        }
    }
    s
}

fn static_attributes(
    attributes: &[TextAttribute],
    is_compat: bool,
) -> impl Iterator<Item = &TextAttribute> {
    attributes
        .iter()
        .filter(move |a| !(is_compat && a.name == "ngProjectAs") && !is_animation(&a.name))
}

/// The attributes as a constant list. `None` when one has a namespace.
fn constant_attributes(attributes: &[TextAttribute], is_compat: bool) -> Option<String> {
    let mut pairs = Vec::new();
    for a in static_attributes(attributes, is_compat) {
        if a.name.starts_with(':') || a.i18n.is_some() {
            return None;
        }
        pairs.push(dart_string(&a.name));
        pairs.push(dart_string(&a.value));
    }
    Some(if pairs.is_empty() {
        String::new()
    } else {
        format!("const [{}]", pairs.join(", "))
    })
}

fn needs_directive_ref(m: &DirectiveMeta) -> bool {
    m.lifecycle.any || !m.host.is_empty() || m.has_parents()
}

/// Whether a directive may write to its host element.
fn may_bind_host(m: &DirectiveMeta) -> bool {
    !m.host.properties.0.is_empty() || !m.host.attributes.0.is_empty() || m.has_parents()
}

fn has_pre_order_hooks(m: &DirectiveMeta) -> bool {
    m.lifecycle.on_changes || m.lifecycle.on_init || m.lifecycle.do_check || m.has_parents()
}

fn has_post_order_hooks(m: &DirectiveMeta) -> bool {
    m.lifecycle.post_order || m.has_parents()
}

fn has_on_changes(m: &DirectiveMeta) -> bool {
    m.lifecycle.on_changes || m.has_parents()
}

fn assign_input(target: &str, input: &InputMeta, value: &str) -> String {
    let property = &input.class_property_name;
    if input.is_signal() {
        format!("{target}.{property}.applyValue({value});")
    } else {
        format!("{target}.{property} = {value};")
    }
}

fn control_read_input(instance: &str, meta: &DirectiveMeta, input: &InputMeta) -> String {
    let property = &input.class_property_name;
    if input.is_signal() {
        format!("{instance}.{property}.rawValue")
    } else if !meta.is_readable(input) {
        "null".to_string()
    } else {
        format!("{instance}.{property}")
    }
}

/// `value` through the `transform:` of the annotation of an input.
fn transformed(d: &ScopeEntry, input: &InputMeta, value: &str) -> String {
    if input.has_decorator_transform() {
        format!("{}({value})", d.transform_ref(input))
    } else {
        value.to_string()
    }
}

fn simple_type_name(source: &str) -> String {
    let s = trim(source);
    let s = s.split('<').next().unwrap_or("");
    let s = s.rsplit('.').next().unwrap_or("");
    trim(s.strip_suffix('?').unwrap_or(s)).to_string()
}

/// Whether the source of an expression starts with a string.
fn is_string_literal(source: &str) -> bool {
    let source = source.strip_prefix('r').unwrap_or(source);
    source.starts_with(['\'', '"'])
}

/// A token that a query looks for in the providers of a directive.
struct Token<'t> {
    /// The name of a class.
    name: &'t str,
    /// The value of a string.
    text: Option<&'t str>,
}

impl Token<'_> {
    fn is(&self, e: &ConstExpr) -> bool {
        match (&e.kind, self.text) {
            (ExprKind::Str { value, .. }, Some(text)) => value == text,
            (ExprKind::Identifier { name, .. }, None) => name == self.name,
            (ExprKind::PropertyAccess { target, name }, None) => {
                name == self.name && matches!(target.kind, ExprKind::Identifier { .. })
            }
            _ => false,
        }
    }
}

fn anchor_list(anchors: &[String]) -> String {
    if anchors.is_empty() {
        String::new()
    } else {
        format!(", [{}]", anchors.join(", "))
    }
}

fn is_static_line(l: &str) -> bool {
    let digits = |s: &str| s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if let Some(rest) = l.strip_prefix("root(e") {
        return digits(rest) < rest.len() && rest[rest.len() - digits(rest)..] == *");";
    }
    let call = match l.strip_prefix("final e") {
        Some(rest) if digits(rest) < rest.len() => {
            match rest[rest.len() - digits(rest)..].strip_prefix(" = ") {
                Some(call) => call,
                None => return false,
            }
        }
        Some(_) => return false,
        None => l,
    };
    [
        "appendElement(nr, ",
        "appendElementWithAttributes(nr, ",
        "appendText(nr, ",
    ]
    .iter()
    .any(|p| call.starts_with(p))
}

impl<'a> Component<'a> {
    /// `code` marked as generated from `span` of the template, for its template
    /// map (`_Component.spanned`).
    fn spanned(&self, code: String, span: Span) -> String {
        if span.is_empty() {
            return code;
        }
        template_maps::wrap(code, || Some(self.template.span_target(self.meta, span)))
    }

    /// `code` marked as generated from the range from `start` to `end` of the
    /// template (`_Component.spannedAt`).
    fn spanned_at(&self, code: String, start: Position, end: Position) -> String {
        if end.base <= start.base && end.units <= start.units {
            return code;
        }
        let target = || Some(self.template.target_between(self.meta, start, end));
        template_maps::wrap(code, target)
    }

    /// `code` marked as generated from an event binding.
    fn spanned_event(&self, code: String, e: &BoundEvent) -> String {
        self.spanned_at(code, e.offset.into(), e.end.into())
    }

    pub fn new(
        compiler: &'a Compiler,
        meta: &'a DirectiveMeta,
        scope: &'a CompilationScope,
        names: &'a RefCell<SourceNames>,
        template: &'a TemplateInfo,
        applied: &'a AppliedDirectives,
        (problems, warnings): (&'a mut Vec<Problem>, &'a mut Vec<Problem>),
    ) -> Self {
        let matcher = Matcher::new(scope);
        let type_parameters =
            trim(meta.class.info().type_parameters.as_deref().unwrap_or("")).to_string();
        let type_arguments = match parse_type_parameters(
            Some(&type_parameters)
                .filter(|p| !p.is_empty())
                .map(|p| &**p),
        ) {
            Some(p) => format!(
                "<{}>",
                p.iter()
                    .map(|p| p.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            None => String::new(),
        };
        Component {
            compiler,
            meta,
            scope,
            names,
            entries: scope.directives.iter().collect(),
            exposed: Vec::new(),
            applied,
            template,
            problems,
            warnings,
            matcher,
            used_directives: vec![Cell::new(false); scope.directives.len()],
            used_pipes: vec![Cell::new(false); scope.pipes.len()],
            shared_pipes: Vec::new(),
            defer_references: Vec::new(),
            messages: Messages::default(),
            node: 0,
            views: Vec::new(),
            locals: Vec::new(),
            sites: Vec::new(),
            queries: Vec::new(),
            active_queries: Vec::new(),
            ancestors: Vec::new(),
            hosts: 0,
            view_count: 0,
            local_uses: Vec::new(),
            type_parameters,
            type_arguments,
            participation: RefCell::default(),
            uses_web_types: false,
            types: CertainTypes::new(&compiler.program),
            checked: FxHashSet::default(),
        }
    }

    /// Generates the views. Returns the class of the component view and whether
    /// the views name classes of `package:web`.
    pub fn compile(mut self, nodes: &'a [Node], out: &mut CodeWriter) -> (String, bool) {
        let root = self.add_view(
            format!("_{}View", self.meta.name()),
            None,
            ViewKind::Component,
        );
        self.collect_defer_references(nodes);
        self.declare_view_queries(root);
        self.build(root, nodes, &Parent::Host);
        self.type_constructors();
        self.emit_messages(root);
        checks::run(&mut self, nodes);
        for v in 0..self.views.len() {
            if self.is_static(v) {
                self.emit_static(v, out);
            } else {
                self.emit(v, out);
            }
            out.blank();
        }
        (self.views.swap_remove(root).class_name, self.uses_web_types)
    }

    /// Whether the template sees `name` through the `exports` of the component.
    fn is_export(&self, name: &str) -> bool {
        let exports = self.meta.component.iter().flat_map(|c| &c.exports);
        self.meta.is_compat && (name == self.meta.name() || exports.into_iter().any(|e| e == name))
    }

    /// The class of the component view.
    pub(super) fn root_class(&self) -> &str {
        &self.views[0].class_name
    }

    pub(super) fn member(&mut self, v: ViewId, text: String) {
        self.views[v].members.push(text);
    }

    pub(super) fn error(&mut self, at: impl Into<Position>, message: impl Into<String>) {
        self.problems
            .push(self.template.problem(self.meta, at, message.into(), false));
    }

    fn coded_error(&mut self, at: Position, code: &'static str, message: String) {
        let problem = self.template.problem(self.meta, at, message, false);
        self.problems.push(Problem {
            code: Some(code),
            ..problem
        });
    }

    // What the checks of the template need to know.

    pub(super) fn meta(&self) -> &'a DirectiveMeta {
        self.meta
    }

    pub(super) fn checks(&self) -> &'a CheckOptions {
        &self.compiler.checks
    }

    pub(super) fn template_info(&self) -> &'a TemplateInfo {
        self.template
    }

    /// Adds what `check` found: a warning, or an error when the project asks for
    /// it.
    pub(super) fn found(&mut self, check: Check, mut problem: Problem) {
        problem.code = Some(check.code());
        match self.checks().category(check) {
            Category::Warning => {
                problem.is_warning = true;
                self.warnings.push(problem);
            }
            Category::Error => self.problems.push(problem),
            Category::Suppress => {}
        }
    }

    /// The directives that match a node, each one before its host directives,
    /// which have only the inputs and outputs that they expose.
    pub(super) fn node_directives(&self, node: Target<'_>) -> Vec<Arc<DirectiveMeta>> {
        let mut out = Vec::new();
        for d in self.match_directives(node) {
            let entry = self.directive(d);
            out.push(Arc::clone(&entry.meta));
            out.extend(entry.host_directives.iter().map(|h| {
                let exposed = h.used.meta.exposing(&h.used.inputs, &h.used.outputs);
                Arc::new(exposed)
            }));
        }
        out
    }

    /// Whether the template keeps the text that is only white space.
    pub(super) fn keeps_blanks(&self) -> bool {
        let component = self.meta.component.as_ref();
        component.is_some_and(|c| c.preserve_whitespaces)
    }

    /// The name and the content slots of the component of an element.
    pub(super) fn component_slots(&self, n: &Element) -> Option<(String, Vec<String>, bool)> {
        let directives = self.node_directives(Target::Element(n));
        let component = directives.iter().find(|d| d.is_component())?;
        let c = self.compiler;
        let slots = c
            .templates
            .content_selectors(&c.program.packages, component);
        // An error of that template is one of its own library.
        let slots = slots.unwrap_or_default();
        Some((component.name().to_string(), slots, component.is_compat))
    }

    /// The entries of `imports` that name a class: where each one is, the class
    /// and whether the template uses it.
    pub(super) fn direct_imports(&self) -> Vec<(usize, String, bool)> {
        let directives = self.scope.directives.iter().zip(&self.used_directives);
        let pipes = self.scope.pipes.iter().zip(&self.used_pipes);
        directives
            .map(|(e, used)| (e.import_offset(), e.meta.name(), used))
            .chain(pipes.map(|((_, e), used)| (e.import_offset(), e.meta.class.name(), used)))
            .filter_map(|(at, name, used)| Some((at?, name.to_string(), used.get())))
            .collect()
    }

    fn directive(&self, d: DirectiveId) -> &'a ScopeEntry {
        self.entries[d]
    }

    fn add_view(&mut self, class_name: String, parent: Option<ViewId>, kind: ViewKind) -> ViewId {
        self.views.push(View {
            class_name,
            parent,
            kind,
            depth: parent.map_or(0, |p| self.views[p].depth + 1),
            fields: Vec::new(),
            create: CodeWriter::default(),
            update: CodeWriter::default(),
            members: Vec::new(),
            factories: Vec::new(),
            in_factory: false,
            locals: FxHashMap::default(),
            narrowings: FxHashMap::default(),
            tear_offs: FxHashMap::default(),
            injector: None,
            implicit_changed: Vec::new(),
            update_prologue: Vec::new(),
            query_entries: Vec::new(),
            query_natives: FxHashMap::default(),
            content_refresh: Vec::new(),
            view_refresh: Vec::new(),
            destroyed: Vec::new(),
            destroyed_components: Vec::new(),
            references: FxHashMap::default(),
            lets: FxHashMap::default(),
            trigger_targets: FxHashMap::default(),
            trigger_fields: FxHashMap::default(),
            next: 0,
            post_order_hooks: 0,
            create_body: OnceCell::new(),
            is_static: OnceCell::new(),
        });
        self.views.len() - 1
    }

    /// Adds a view declared in `parent`, whose content is injected from `injector`.
    fn new_view(&mut self, parent: ViewId, suffix: &str, kind: ViewKind, injector: &str) -> ViewId {
        let name = format!("_{}{suffix}{}", self.meta.name(), self.view_count);
        self.view_count += 1;
        let v = self.add_view(name, Some(parent), kind);
        if injector != "injector" {
            self.views[v].injector = Some(injector.to_string());
        }
        v
    }

    fn type_name(&self, v: ViewId) -> String {
        format!("{}{}", self.views[v].class_name, self.type_arguments)
    }

    pub(super) fn next(&mut self, v: ViewId, prefix: &str) -> String {
        let n = &mut self.views[v].next;
        *n += 1;
        format!("{prefix}{}", *n - 1)
    }

    pub(super) fn field(&mut self, v: ViewId, text: String) {
        self.views[v].fields.push(text);
    }

    pub(super) fn create(&mut self, v: ViewId, text: impl AsRef<str>) {
        self.views[v].create.line(text);
    }

    pub(super) fn update(&mut self, v: ViewId, text: impl AsRef<str>) {
        self.views[v].update.line(text);
    }

    /// Writes a block of one line in the update method.
    fn update_block(&mut self, v: ViewId, header: &str, line: &str) {
        let w = &mut self.views[v].update;
        w.open(header);
        w.line(line);
        w.close();
    }

    /// The view and the views around it, inside out.
    fn chain(&self, v: ViewId) -> impl Iterator<Item = ViewId> + '_ {
        std::iter::successors(Some(v), |v| self.views[*v].parent)
    }

    fn lookup(&mut self, v: ViewId, name: &str) -> Option<(ViewId, String)> {
        let (owner, local) = self
            .chain(v)
            .find_map(|v| Some((v, *self.views[v].locals.get(name)?)))?;
        if let Some(uses) = self.local_uses.last_mut() {
            uses.push(local);
        }
        let path = "declaration.".repeat(self.views[v].depth - self.views[owner].depth);
        let local = &self.locals[local];
        let code = match &local.guard {
            Some((before, after)) => format!("{}{after}", before.replace('\0', &path)),
            None => format!("{path}{}", local.code),
        };
        Some((owner, code))
    }

    /// The field of the component view with the pure pipe `name`.
    fn shared_pipe(&mut self, name: &str, def: &str) -> String {
        if let Some((_, field)) = self.shared_pipes.iter().find(|(n, _)| n == name) {
            return field.clone();
        }
        let root = 0;
        let field = self.next(root, "_sp");
        self.field(
            root,
            format!("late final {field} = ngx.instantiatePipe({def}, injector, this);"),
        );
        self.shared_pipes.push((name.to_string(), field.clone()));
        field
    }

    fn set_local(&mut self, v: ViewId, name: &str, code: String, uses: Vec<usize>) -> usize {
        self.locals.push(Local {
            code,
            kind: LocalKind::Variable,
            source: None,
            guard: None,
            site: None,
            uses,
            dependencies: OnceCell::new(),
        });
        self.views[v]
            .locals
            .insert(name.to_string(), self.locals.len() - 1);
        self.locals.len() - 1
    }

    /// Runs `f` and returns the template variables it read.
    fn record_locals<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> (T, Vec<usize>) {
        self.local_uses.push(Vec::new());
        let out = f(self);
        (out, self.local_uses.pop().unwrap_or_default())
    }

    fn view_scope<'s>(&'s mut self, v: ViewId, injector: &'s str) -> ViewScope<'s, 'a> {
        ViewScope {
            component: self,
            view: v,
            injector,
            track: None,
        }
    }

    pub(super) fn value(&mut self, v: ViewId, ast: &Expr, injector: &str) -> String {
        Translator::new(&mut self.view_scope(v, injector), None).value(ast)
    }

    fn condition(&mut self, v: ViewId, ast: &Expr, injector: &str) -> String {
        Translator::new(&mut self.view_scope(v, injector), None).condition(ast)
    }

    /// The directives that match a node, components first.
    fn match_directives(&self, node: Target<'_>) -> Vec<DirectiveId> {
        let mut found = self.matcher.matches(node);
        for d in &found {
            self.used_directives[*d].set(true);
        }
        // AngularDart keeps the order of `directives:`.
        if !self.meta.is_compat {
            found.sort_by_key(|d| !self.directive(*d).meta.is_component());
        }
        found
    }

    /// Adds the host directives of the directives that match a node, each one
    /// once, before the directive that applies it.
    fn with_host_directives(
        &mut self,
        offset: usize,
        component: Option<DirectiveId>,
        selected: &[DirectiveId],
    ) -> NodeDirectives {
        let mut out = NodeDirectives {
            component,
            ..NodeDirectives::default()
        };
        let matched: Vec<&'a ScopeEntry> = component
            .iter()
            .chain(selected)
            .map(|d| self.directive(*d))
            .collect();
        if matched.iter().all(|d| d.host_directives.is_empty()) {
            out.others = selected.to_vec();
            return out;
        }
        let metas: Vec<&DirectiveMeta> = matched.iter().map(|d| &*d.meta).collect();
        let groups: Vec<Vec<_>> = matched
            .iter()
            .map(|d| d.host_directives.iter().map(|h| &h.used).collect())
            .collect();
        let mut errors = Vec::new();
        let merged = dedupe(&metas, &groups, &mut errors);
        errors.into_iter().for_each(|e| self.error(offset, e));
        for (i, (entry, group)) in matched.iter().zip(merged).enumerate() {
            let list = if i == 0 && component.is_some() {
                &mut out.component_hosts
            } else {
                &mut out.others
            };
            for (index, used) in group {
                let d = self.apply(&entry.host_directives[index], used);
                list.push(d);
            }
        }
        out.others.extend(selected);
        out
    }

    fn apply(&mut self, h: &HostDirectiveEntry, used: HostDirectiveUse) -> DirectiveId {
        let exposed = (used.inputs, used.outputs);
        let first = self.scope.directives.len();
        let known = self.exposed.iter().enumerate().position(|(i, e)| {
            let entry = self.entries[first + i];
            entry.meta.class.class.same(&used.meta.class.class)
                && entry.def_prefix() == h.def_prefix()
                && *e == exposed
        });
        if let Some(i) = known {
            return first + i;
        }
        let (entry, next) = &**self.applied.0.get_or_init(|| {
            let entry = h.to_match(&exposed.0, &exposed.1);
            Box::new((entry, AppliedDirectives::default()))
        });
        self.applied = next;
        self.entries.push(entry);
        self.exposed.push(exposed);
        self.entries.len() - 1
    }

    /// The host directives of a node that `d`, a directive matching it, applies.
    fn host_directives_of(&self, host: &Host, d: DirectiveId) -> Vec<DirectiveId> {
        if host.component == Some(d) {
            return host.component_hosts.clone();
        }
        let applied = &self.directive(d).host_directives;
        let is_applied = |h: &DirectiveId| {
            let entry = self.directive(*h);
            let class = &entry.meta.class.class;
            entry.is_host_directive && applied.iter().any(|a| a.used.meta.class.class.same(class))
        };
        host.directives.iter().copied().filter(is_applied).collect()
    }

    pub(super) fn build(&mut self, v: ViewId, nodes: &'a [Node], parent: &Parent) {
        self.hoist_references(v, nodes);
        self.hoist_lets(v, nodes);
        self.nodes(v, nodes, parent, "injector");
    }

    fn collect_defer_references(&mut self, nodes: &'a [Node]) {
        for n in nodes {
            if let Node::Defer(d) = n {
                let names = d
                    .triggers
                    .dom()
                    .chain(d.prefetch.dom())
                    .filter_map(|t| t.reference.as_deref());
                self.defer_references.extend(names);
            }
            n.child_lists(|children| self.collect_defer_references(children));
        }
    }

    /// Keeps the node of an element that a `@defer` trigger listens to.
    fn trigger_field(&mut self, v: ViewId, n: &Element, native: &str) {
        if let Some(field) = self.views[v]
            .trigger_fields
            .get(&std::ptr::from_ref(n))
            .cloned()
        {
            self.field(v, format!("late final Object {field};"));
            self.create(v, format!("{field} = {native};"));
        }
    }

    /// References are visible in the whole view, also before their element.
    fn hoist_references(&mut self, v: ViewId, nodes: &'a [Node]) {
        for n in nodes {
            if let Node::Element(e) = n {
                for r in &e.references {
                    if !self.defer_references.contains(&r.name.as_str())
                        || self.views[v].trigger_targets.contains_key(&r.name)
                    {
                        continue;
                    }
                    let key = std::ptr::from_ref(e);
                    self.views[v].trigger_targets.insert(r.name.clone(), key);
                    if !self.views[v].trigger_fields.contains_key(&key) {
                        let field = self.next(v, "_te");
                        self.views[v].trigger_fields.insert(key, field);
                    }
                }
            }
            let (references, children) = match n {
                Node::Element(e) => (&e.references, e.children.as_slice()),
                Node::Template(t) => (&t.references, [].as_slice()),
                Node::Content(c) => (&c.references, [].as_slice()),
                _ => continue,
            };
            for r in references {
                let field = self.next(v, "_r");
                self.views[v]
                    .references
                    .insert(std::ptr::from_ref(r), field.clone());
                // Expressions read the first one; queries match them all. In
                // AngularDart templates they read the last one, with a warning.
                if self.views[v].locals.contains_key(&r.name) {
                    if !self.meta.is_compat {
                        continue;
                    }
                    let message = format!("Reference \"#{}\" is defined several times", r.name);
                    let mut problem = self.template.problem(self.meta, r.offset, message, false);
                    problem.code = Some("NG8017");
                    problem.is_warning = true;
                    self.warnings.push(problem);
                }
                let local = self.set_local(v, &r.name, field, Vec::new());
                self.locals[local].kind = LocalKind::Reference;
            }
            self.hoist_references(v, children);
        }
    }

    /// `@let` declarations are visible in the whole view: the views and the
    /// listeners before them may read them.
    fn hoist_lets(&mut self, v: ViewId, nodes: &'a [Node]) {
        for n in nodes {
            match n {
                Node::Element(e) => self.hoist_lets(v, &e.children),
                Node::Let {
                    name,
                    value,
                    offset,
                } => {
                    if self.views[v].locals.contains_key(name) {
                        let message = format!(
                            "Cannot declare @let called '{name}' as there is another symbol in the template with the same name."
                        );
                        self.error(*offset, message);
                    }
                    let local = self.set_local(v, name, format!("v${name}"), Vec::new());
                    self.locals[local].kind = LocalKind::Let { defined: false };
                    self.locals[local].source = Some(Source {
                        ast: value,
                        view: v,
                        is_item: false,
                    });
                    self.views[v].lets.insert(std::ptr::from_ref(value), local);
                }
                _ => {}
            }
        }
    }

    fn nodes(&mut self, v: ViewId, nodes: &'a [Node], parent: &Parent, injector: &str) {
        for n in nodes {
            self.node(v, n, parent, injector);
        }
    }

    fn node(&mut self, v: ViewId, n: &'a Node, parent: &Parent, injector: &str) {
        self.node = node_key(n);
        match n {
            Node::Element(e) if e.name == "ng-container" => {
                self.element_container(v, e, parent, injector)
            }
            Node::Element(e) => self.element(v, e, parent, injector),
            // The message has the text.
            Node::Text(_) if matches!(parent, Parent::Message { .. }) => {}
            Node::Text(t) => self.create_node(v, parent, "appendText", Some(&dart_string(t)), None),
            Node::BoundText(ast, names) => match parent {
                Parent::Message { block, .. } => self.message_text(v, ast, names, *block, injector),
                _ => self.bound_text(v, ast, parent, injector),
            },
            Node::Icu(i) => self.icu(v, i, parent, injector),
            Node::Template(t) => self.template(v, t, parent, injector),
            Node::Content(c) => self.content(v, c, parent, injector),
            Node::If(branches) => self.if_block(v, branches, parent, injector),
            Node::Switch { expression, groups } => {
                self.switch_block(v, expression, groups, parent, injector)
            }
            Node::For(l) => self.for_block(v, l, parent, injector),
            Node::Let { name, value, .. } => self.let_declaration(v, name, value, injector),
            Node::Defer(d) => self.defer_block(v, d, parent, injector),
            Node::Boundary {
                children,
                errors,
                i18n,
                ..
            } => {
                self.boundary_block(v, children, errors, i18n.as_ref(), parent, injector);
            }
            Node::Unsupported(_) => {}
        }
    }

    /// Updates something only when a value changes. `name` is the binding in
    /// error messages, `ty` the type that the value is created for when its
    /// expression does not tell it.
    fn binding(
        &mut self,
        v: ViewId,
        code: &str,
        name: Option<&str>,
        ty: Option<&str>,
        apply: impl FnOnce(&mut Self, &str, &str),
    ) {
        let previous = self.next(v, "_b");
        // The previous value of AngularDart is null at first: a binding that
        // starts as null writes nothing.
        self.field(
            v,
            if self.meta.is_compat {
                format!("Object? {previous};")
            } else {
                format!("Object? {previous} = ngx.unset;")
            },
        );
        let value = self.next(v, "v");
        let ty = ty.map_or(String::new(), |t| format!("{t} "));
        self.update(v, format!("final {ty}{value} = {code};"));
        self.views[v].update.open(if self.meta.is_compat {
            format!("if (ngxc.bindingUpdated({previous}, {value}))")
        } else {
            let name = name.map_or(String::new(), |n| format!(", {}", dart_string(n)));
            format!("if (ngx.bindingUpdated({previous}, {value}{name}))")
        });
        apply(self, &value, &previous);
        self.update(v, format!("{previous} = {value};"));
        self.views[v].update.close();
    }

    fn bind_line(
        &mut self,
        v: ViewId,
        code: &str,
        name: Option<&str>,
        line: impl FnOnce(&str) -> String,
    ) {
        self.binding(v, code, name, None, |c, value, _| c.update(v, line(value)));
    }

    fn bound_text(&mut self, v: ViewId, ast: &Expr, parent: &Parent, injector: &str) {
        let field = self.next(v, "_t");
        self.field(v, format!("late final Object {field};"));
        self.create_node(v, parent, "appendText", Some("''"), Some(&field));
        let code = match &ast.ast {
            Ast::Interpolation {
                strings,
                expressions,
            } => Translator::new(&mut self.view_scope(v, injector), None)
                .interpolation(strings, expressions),
            _ => format!("ngx.str({})", self.value(v, ast, injector)),
        };
        self.bind_line(v, &code, None, |value| {
            format!("r.setValue({field}, {value});")
        });
    }

    fn append(&mut self, v: ViewId, parent: &Parent, node: &str) {
        let line = parent.append(node);
        if !line.is_empty() {
            self.create(v, line);
        }
    }

    /// Calls a creation instruction and stores its node in `assign`.
    fn create_node(
        &mut self,
        v: ViewId,
        parent: &Parent,
        instruction: &str,
        args: Option<&str>,
        assign: Option<&str>,
    ) {
        let native = parent.native();
        let args = args.map_or(String::new(), |a| format!(", {a}"));
        let call = format!("{instruction}(nr, {}{args})", native.unwrap_or("null"));
        match assign {
            None if native.is_some() => self.create(v, format!("{call};")),
            None => self.append(v, parent, &call),
            Some(target) => {
                self.create(v, format!("{target} = {call};"));
                if native.is_none() {
                    self.append(v, parent, target.strip_prefix("final ").unwrap_or(target));
                }
            }
        }
    }

    pub(super) fn anchor(&mut self, v: ViewId, parent: &Parent) -> String {
        let anchor = self.next(v, "a");
        self.create_node(
            v,
            parent,
            "appendAnchor",
            None,
            Some(&format!("final {anchor}")),
        );
        anchor
    }

    fn comment_anchor(&mut self, v: ViewId) -> String {
        let anchor = self.next(v, "a");
        self.create(v, format!("final {anchor} = nr.createComment('');"));
        anchor
    }

    /// Writes where the tag of an element is, when the project asks for it. The
    /// attribute does not take part in the matching of directives, nor does it
    /// replace one of the template.
    fn source_location(&mut self, v: ViewId, n: &Element, el: &str) {
        const NAME: &str = "data-ng-source-location";
        if !self.checks().enable_template_source_locations
            || n.attributes.iter().any(|a| a.name == NAME)
        {
            return;
        }
        let uri = paths::file_uri(Path::new(self.template.file(self.meta)));
        let packages = &self.compiler.program.packages;
        let Some(path) = packages.package_relative_path(&uri) else {
            return;
        };
        let at = self.template.location(self.meta, n.offset.into());
        let location = format!(
            "{}@o:{},l:{},c:{}",
            paths::escaped(&path),
            at.offset,
            at.line,
            at.column
        );
        self.create(
            v,
            format!(
                "r.setAttribute({el}, {}, {});",
                dart_string(NAME),
                dart_string(&location)
            ),
        );
    }

    fn element(&mut self, v: ViewId, n: &'a Element, parent: &Parent, injector: &str) {
        let (ns, local) = split_ns_name(&n.name);
        let matched = self.match_directives(Target::Element(n));
        let (components, others): (Vec<_>, Vec<_>) = matched
            .iter()
            .partition(|d| self.directive(**d).meta.is_component());
        if components.len() > 1 {
            self.error(
                n.offset,
                format!("Multiple components match node with tagname {}", n.name),
            );
        }
        if matched.is_empty() && !schema::has_element(&n.name, self.schemas()) {
            self.error(n.offset, format!("'{}' is not a known element", n.name));
        }
        let component = components.first().copied();
        let directives = self.with_host_directives(n.offset, component, &others);
        let el = self.next(v, "e");
        let name = dart_string(local);
        let node = self.node;
        let is_compat = self.meta.is_compat;
        let constant = constant_attributes(&n.attributes, is_compat).filter(|_| ns.is_none());
        let mut tag = None;
        let mut append = parent;
        if constant.is_some() {
            tag = self.open_tag(parent, node, n.i18n.as_ref());
            append = if tag.is_some() {
                &Parent::Detached
            } else {
                parent
            };
        }
        match constant {
            Some(a) if a.is_empty() => {
                self.create_node(
                    v,
                    append,
                    "appendElement",
                    Some(&name),
                    Some(&format!("final {el}")),
                );
                self.trigger_field(v, n, &el);
            }
            Some(a) => {
                let args = format!("{name}, {a}");
                self.create_node(
                    v,
                    append,
                    "appendElementWithAttributes",
                    Some(&args),
                    Some(&format!("final {el}")),
                );
                self.trigger_field(v, n, &el);
            }
            None => {
                let namespace = ns.map_or(String::new(), |ns| format!(", {}", dart_string(ns)));
                self.create(
                    v,
                    format!("final {el} = nr.createElement({name}{namespace});"),
                );
                self.trigger_field(v, n, &el);
                for a in static_attributes(&n.attributes, is_compat) {
                    let value = self.attribute_value(a);
                    let line = match split_ns_name(&a.name) {
                        (Some(ns), local) => {
                            format!(
                                "r.setAttribute({el}, {}, {value}, {});",
                                dart_string(local),
                                dart_string(ns)
                            )
                        }
                        (None, name) => {
                            format!("r.setAttribute({el}, {}, {value});", dart_string(name))
                        }
                    };
                    self.create(v, line);
                }
                tag = self.open_tag(parent, node, n.i18n.as_ref());
                if tag.is_none() {
                    self.append(v, parent, &el);
                }
            }
        }
        self.source_location(v, n, &el);
        if let (Some(t), None) = (&tag, component) {
            self.message_node(v, t, "element", &el);
        }
        let host = self.instantiate(
            v,
            NodeInfo {
                native: &el,
                directives,
                injector,
                attributes: &n.attributes,
                inputs: &n.inputs,
                references: &n.references,
                has_container: false,
                is_template: false,
            },
            |_, _| {},
        );
        let target = ReferenceTarget::Element {
            native: &el,
            tag: local,
            namespace: ns,
        };
        self.restore_attributes(v, &el, &n.attributes, &host);
        self.references(v, &n.references, &host, &target);
        self.check_host(Target::Element(n), n.offset, &host);
        self.static_inputs(v, &n.attributes, &host);
        self.animations(v, n, &el, &host, injector);
        let control = self.control_create(v, n, &host, &el);
        self.inputs(
            v,
            Target::Element(n),
            &n.inputs,
            &n.attributes,
            &host,
            &el,
            &n.name,
        );
        if let Some(line) = control {
            self.update(v, line);
        }
        self.outputs(v, Target::Element(n), &n.outputs, &host, &el, injector);
        self.pre_order_hooks(v, &host);
        let active =
            self.enter_query_node(v, Target::Element(n), &host, &el, injector, None, false);
        let hooks = self.views[v].post_order_hooks;
        let child_injector = host.injector.as_deref().unwrap_or(injector);
        let root = self.start_message(v, n.i18n.as_ref());
        let message = tag
            .as_ref()
            .map(|t| self.tag_parent(t))
            .or_else(|| root.clone());
        if let Some(c) = component {
            let route = self.project_content(
                v,
                &n.children,
                c,
                &host,
                &el,
                child_injector,
                message.as_ref(),
            );
            let route = route.unwrap_or_default();
            if let Some(t) = &tag {
                self.message_node(v, t, "component", &format!("{el}, {route}"));
            }
            if let Some(m) = &root {
                self.end_block(m, &format!("ngx.I18nTarget.route({route})"));
            }
        } else {
            let content = Parent::Element(el.clone());
            self.nodes(
                v,
                &n.children,
                message.as_ref().unwrap_or(&content),
                child_injector,
            );
            if let Some(m) = &root {
                self.end_block_in(m, &content);
            }
        }
        self.close_tag(tag);
        self.post_order_hooks(v, &host, hooks);
        self.leave_query_node(active);
        self.record_destroy(v, &host);
    }

    /// AngularDart destroys components and directives in document order.
    fn record_destroy(&mut self, v: ViewId, host: &Host) {
        if !self.meta.is_compat {
            return;
        }
        let view = &mut self.views[v];
        let reference = |d: &DirectiveId| host.field(*d)?.2.clone();
        let (before, after) = host.directives.split_at(host.before);
        view.destroyed.extend(before.iter().filter_map(reference));
        if host.component.is_some() {
            view.destroyed_components.push(host.component_field.clone());
            view.destroyed.push(host.component_field.clone());
        }
        view.destroyed.extend(after.iter().filter_map(reference));
    }

    /// The directives that only their own node can inject.
    fn local_tokens(&self, directives: impl Iterator<Item = DirectiveId>) -> Option<String> {
        let local: Vec<String> = directives
            .map(|d| self.directive(d))
            .filter(|d| d.meta.is_compat && !d.meta.visibility_all)
            .map(ScopeEntry::class_ref)
            .collect();
        (!local.is_empty()).then(|| format!("const <Object>{{{}}}", local.join(", ")))
    }

    fn element_container(&mut self, v: ViewId, n: &'a Element, parent: &Parent, injector: &str) {
        let matched = self.match_directives(Target::Element(n));
        if matched
            .iter()
            .any(|d| self.directive(*d).meta.is_component())
        {
            self.error(n.offset, "Components cannot be used on <ng-container>");
        }
        let directives = self.with_host_directives(n.offset, None, &matched);
        let node = self.node;
        let anchor = self.comment_anchor(v);
        self.trigger_field(v, n, &anchor);
        let host = self.instantiate(
            v,
            NodeInfo {
                native: &anchor,
                directives,
                injector,
                attributes: &n.attributes,
                inputs: &n.inputs,
                references: &n.references,
                has_container: true,
                is_template: false,
            },
            |_, _| {},
        );
        self.references(
            v,
            &n.references,
            &host,
            &ReferenceTarget::Container(&anchor),
        );
        let target = Target::Element(n);
        self.check_host(target, n.offset, &host);
        self.static_inputs(v, &n.attributes, &host);
        self.animations(v, n, &anchor, &host, injector);
        self.inputs(
            v,
            target,
            &n.inputs,
            &n.attributes,
            &host,
            &anchor,
            "ng-container",
        );
        self.outputs(v, target, &n.outputs, &host, &anchor, injector);
        self.pre_order_hooks(v, &host);
        let active =
            self.enter_query_node(v, Target::Element(n), &host, &anchor, injector, None, true);
        let tag = self.open_tag(parent, node, n.i18n.as_ref());
        let root = self.start_message(v, n.i18n.as_ref());
        let message = tag
            .as_ref()
            .map(|t| self.tag_parent(t))
            .or_else(|| root.clone());
        let hooks = self.views[v].post_order_hooks;
        let child_injector = host.injector.as_deref().unwrap_or(injector);
        let child_parent = message.as_ref().unwrap_or(parent);
        if let Parent::Container { projection, .. } = child_parent {
            for child in &n.children {
                self.node(v, child, &projection.parent_for(child), child_injector);
            }
        } else {
            self.nodes(v, &n.children, child_parent, child_injector);
        }
        self.post_order_hooks(v, &host, hooks);
        if let Some(m) = &root {
            self.end_block_in(m, parent);
        }
        self.leave_query_node(active);
        self.record_destroy(v, &host);
        if let Some(t) = tag {
            self.message_node(v, &t, "container", &anchor);
            self.close_tag(Some(t));
        } else {
            self.append(v, parent, &anchor);
        }
    }

    fn animations(&mut self, v: ViewId, n: &'a Element, native: &str, host: &Host, injector: &str) {
        let kind_of = |c: &mut Self, name: &str, at: Position| match name {
            "animate.enter" => Some("Enter"),
            "animate.leave" => Some("Leave"),
            _ => {
                c.error(at, format!("Can't bind to '{name}'"));
                None
            }
        };
        for a in n.attributes.iter().filter(|a| is_animation(&a.name)) {
            if let Some(kind) = kind_of(self, &a.name, a.offset) {
                self.create(
                    v,
                    format!(
                        "ngx.animate{kind}(this, {native}, {});",
                        dart_string(&a.value)
                    ),
                );
            }
        }
        for b in n.inputs.iter().filter(|b| b.kind == BindingKind::Animation) {
            let code = self.value(v, &b.value, host.injector.as_deref().unwrap_or("injector"));
            if let Some(kind) = kind_of(self, &b.name, b.offset) {
                self.create(
                    v,
                    format!("ngx.animate{kind}(this, {native}, () => {code});"),
                );
            }
        }
        for e in n.outputs.iter().filter(|e| e.kind == EventKind::Animation) {
            let injector = host.injector.as_deref().unwrap_or(injector);
            let body = self.handler_body(v, e, injector, false);
            if let Some(kind) = kind_of(self, &e.name, e.offset.into()) {
                self.create(
                    v,
                    format!("ngx.animate{kind}Listener(this, {native}, ($event) {{{body}}});"),
                );
            }
        }
    }

    fn factory(&self, host: &Host, d: DirectiveId) -> String {
        match host.site(d) {
            Some(s) => self.sites[s].field.clone(),
            None => format!("{}.factory", self.directive(d).def_ref()),
        }
    }

    /// Creates the injector, the component and the directives of a node.
    fn instantiate(
        &mut self,
        v: ViewId,
        n: NodeInfo<'_>,
        before_directives: impl FnOnce(&mut Self, Option<&str>),
    ) -> Host {
        let (native, parent_injector) = (n.native, n.injector);
        let NodeDirectives {
            component,
            component_hosts,
            others,
        } = n.directives;
        let (applied, matching): (Vec<_>, Vec<_>) = others
            .iter()
            .partition(|d| self.directive(**d).is_host_directive);
        // The scope has them in the order of `directives:`.
        let before = match component {
            Some(c) if self.meta.is_compat && applied.is_empty() => {
                matching.iter().filter(|d| **d < c).count()
            }
            _ => 0,
        };
        let (first, last) = matching.split_at(before);
        let mut host = Host {
            all: component_hosts
                .iter()
                .chain(&applied)
                .chain(first)
                .chain(&component)
                .chain(last)
                .copied()
                .collect(),
            before,
            component,
            component_hosts,
            directives: others,
            ..Host::default()
        };
        if !n.has_container {
            host.styling = self.element_styling(v, native, n.attributes, n.inputs, &host);
        }
        if host.component.is_none() && host.directives.is_empty() {
            before_directives(self, None);
            return host;
        }
        let inputs = n.inputs.iter().filter(|b| is_input_binding(b));
        let bound: Vec<&str> = inputs
            .map(|b| b.name.as_str())
            .chain(n.attributes.iter().map(|a| a.name.as_str()))
            .collect();
        let references: Vec<&str> = n.references.iter().map(|r| r.name.as_str()).collect();
        for d in host.all().collect::<Vec<_>>() {
            let m = &self.directive(d).meta;
            let component = self.meta.component.as_ref();
            let type_arguments = component
                .filter(|_| m.has_type_ctor())
                .and_then(|c| c.explicit_type_arguments(m, &references));
            if type_arguments.is_some() || m.infers_type_arguments_from(&bound) {
                let field = self.next(v, "_tc");
                self.sites.push(Site {
                    view: v,
                    directive: d,
                    field,
                    type_arguments,
                    arguments: Vec::new(),
                });
                host.sites.push((d, self.sites.len() - 1));
            }
        }
        let fixed = || n.attributes.iter().filter(|a| !is_animation(&a.name));
        let map = if fixed().any(|a| a.i18n.is_some()) {
            "<String, String>"
        } else {
            "const "
        };
        let attributes: Vec<String> = fixed()
            .map(|a| format!("{}: {}", dart_string(&a.name), self.attribute_value(a)))
            .collect();
        let attributes =
            (!attributes.is_empty()).then(|| format!("{map}{{{}}}", attributes.join(", ")));
        let providers_of = |list: &[DirectiveId]| {
            list.iter()
                .map(|d| self.directive(*d))
                .filter(|d| d.meta.providers_source.is_some())
                .map(|d| format!("{}.providers!()", d.def_ref()))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let directive_providers = providers_of(&host.directives);
        let mut host_providers = providers_of(&host.component_hosts);
        let has_providers = !(directive_providers.is_empty() && host_providers.is_empty());
        if !host_providers.is_empty() {
            host_providers = format!("hostDirectiveProviders: [{host_providers}], ");
        }
        let providers = has_providers.then(|| {
            let f = self.next(v, "_np");
            let component = host.component.map_or(String::new(), |c| {
                let def = self.directive(c).def_ref();
                format!(
                    "viewProviders: {def}.viewProviders?.call(), {host_providers}\
                     componentProviders: {def}.providers?.call(), "
                )
            });
            self.views[v].members.push(format!(
                "static final ngx.NodeProviders {f} = ngx.NodeProviders.resolve({component}directiveProviders: [{directive_providers}]);"
            ));
            f
        });
        let option = |text: &str, value: &Option<String>| {
            value
                .as_ref()
                .map_or(String::new(), |x| format!("{text}{x}"))
        };
        let injector = if let Some(c) = host.component {
            let field = self.next(v, "_cmp");
            let entry = self.directive(c);
            self.field(
                v,
                format!(
                    "late final ngx.ComponentRef<{}> {field};",
                    entry.class_type()
                ),
            );
            let local = self
                .local_tokens(host.component.iter().chain(&host.directives).copied())
                .map(|l| format!("i.localDirectiveTokens = {l};"));
            let registered = host.component_hosts.iter().chain(&host.directives);
            let mut register: Vec<String> = local
                .into_iter()
                .chain(registered.map(|d| {
                    let (class, def) =
                        (self.directive(*d).class_ref(), self.directive(*d).def_ref());
                    format!(
                        "i.registerDirectiveFactory({class}, {}, {def});",
                        self.factory(&host, *d)
                    )
                }))
                .collect();
            let mut injector = format!("{field}.injector");
            let before: Vec<DirectiveId> = host.before_component().collect();
            if !before.is_empty() {
                // Created, with their host bindings, before the component.
                injector = self.next(v, "_i");
                self.field(v, format!("late final ngx.NodeInjector {injector};"));
                register.push(format!("{injector} = i;"));
                for d in before {
                    let kind = DirectiveCreation {
                        single: false,
                        bound: true,
                        container: None,
                    };
                    register
                        .extend(self.create_directive(v, d, &mut host, &injector, native, kind));
                }
            }
            let register = if register.is_empty() {
                String::new()
            } else {
                format!(", registerDirectives: (i) {{ {} }}", register.join(" "))
            };
            let site = host.site(c).map(|s| self.sites[s].field.clone());
            let typed = site.as_ref().map_or(String::new(), |s| {
                format!(", factory: {s}.factory, template: {s}.template")
            });
            self.create(
                v,
                format!(
                    "{field} = createChildComponent({}, {native}, {parent_injector}{register}{}{}{}{typed});",
                    entry.def_ref(),
                    option(", attributes: ", &attributes),
                    option(", nodeProviders: ", &providers),
                    option(", styling: ", &host.styling),
                ),
            );
            self.count_hooks(v, c);
            if let Some(s) = site {
                let instance = self.next(v, "_ci");
                self.field(
                    v,
                    format!(
                        "late final {instance} = ngx.typedInstance({field}.instance, {s}.factory);"
                    ),
                );
                host.typed_component = Some(instance);
            }
            host.component_field = field;
            injector
        } else {
            let i = self.next(v, "_i");
            self.field(v, format!("late final ngx.NodeInjector {i};"));
            self.create(
                v,
                format!(
                    "{i} = ngx.NodeInjector({parent_injector}, {native}, renderer: r, view: this{}){};",
                    option(", providers: ", &providers),
                    option("..attributes = ", &attributes),
                ),
            );
            if providers.is_some() {
                let line = if self.meta.is_compat {
                    format!("addCleanup({i}.destroy);")
                } else {
                    format!("addProviderHooks({i});")
                };
                self.create(v, line);
            }
            if n.has_container {
                let container = self.next(v, "_vc");
                self.field(v, format!("late final ngx.ViewContainer {container};"));
                self.create(
                    v,
                    format!("addContainer({container} = ngx.ViewContainer(this, {native}));"),
                );
                self.create(v, format!("{i}.viewContainer = {container};"));
            }
            i
        };
        host.injector = Some(injector.clone());
        before_directives(self, Some(&injector));
        let container = match (n.has_container, n.is_template) {
            (false, _) => None,
            (true, false) => Some("ng-container"),
            (true, true) => Some("ng-template"),
        };
        self.create_directives(v, &mut host, &injector, native, container);
        host
    }

    /// Creates the object that merges the classes and styles of an element where
    /// the template and the `host` of its directives may bind the same ones.
    /// Other elements do without it.
    fn element_styling(
        &mut self,
        v: ViewId,
        native: &str,
        attributes: &[TextAttribute],
        inputs: &[BoundAttribute],
        host: &Host,
    ) -> Option<String> {
        if self.meta.is_compat {
            return None;
        }
        let entries = self.entries.clone();
        let metas = || host.all().map(|d| &*entries[d].meta);
        let mut sources: [Vec<StylingSource<'_>>; 2] = Default::default();
        for m in metas() {
            if m.host.properties.0.is_empty() && m.host.attributes.0.is_empty() {
                continue;
            }
            let [classes, styles] = StylingSource::of_host(&m.host);
            sources[0].push(classes);
            sources[1].push(styles);
        }
        if sources[0].is_empty() {
            return None;
        }
        let names = ["class", "style"];
        let fixed = names.map(|name| {
            let a = attributes.iter().find(|a| a.name == name);
            a.map_or("", |a| &a.value)
        });
        for (i, name) in names.into_iter().enumerate() {
            let kind = [BindingKind::Class, BindingKind::Style][i];
            let is_map = |b: &BoundAttribute| b.kind == BindingKind::Property && b.name == name;
            let consumed = || metas().any(|m| m.input_by_binding(name).is_some());
            sources[i].push(StylingSource {
                map: inputs.iter().any(is_map) && !consumed(),
                fixed: !fixed[i].is_empty(),
                names: inputs
                    .iter()
                    .filter(|b| b.kind == kind)
                    .map(|b| b.name.as_str())
                    .collect(),
            });
        }
        if !sources.iter().any(|s| StylingSource::collide(s)) {
            return None;
        }
        let field = self.next(v, "_st");
        self.field(v, format!("late final ngx.ElementStyling {field};"));
        let [classes, styles] = fixed.map(dart_string);
        self.create(
            v,
            format!("{field} = ngx.ElementStyling(r, {native}, {classes}, {styles});"),
        );
        Some(field)
    }

    /// Writes again the fixed attributes of an element that a directive writes
    /// too: the directives are created after the element, and the template wins.
    fn restore_attributes(
        &mut self,
        v: ViewId,
        native: &str,
        attributes: &[TextAttribute],
        host: &Host,
    ) {
        if self.meta.is_compat {
            return;
        }
        let written: Vec<String> = host
            .all()
            .flat_map(|d| &self.directive(d).meta.host.attributes.0)
            .map(|(name, _)| name.clone())
            .filter(|n| n != "class" && !(n == "style" && host.styling.is_some()))
            .collect();
        for a in static_attributes(attributes, false).filter(|a| written.contains(&a.name)) {
            let value = self.attribute_value(a);
            self.create(
                v,
                if a.name == "style" {
                    format!(
                        "ngx.parseStyle({value}).forEach((k, v) => ngx.setStyleProperty(r, {native}, k, v));"
                    )
                } else {
                    format!("r.setAttribute({native}, {}, {value});", dart_string(&a.name))
                },
            );
        }
    }

    fn schemas(&self) -> Schemas {
        self.meta
            .component
            .as_ref()
            .map_or_else(Schemas::default, |c| c.schemas)
    }

    /// Reports the problems of the bindings of a node with its directives.
    fn check_host(&mut self, node: Target<'_>, offset: usize, host: &Host) {
        let bound = bound_names(node);
        for d in host.all().collect::<Vec<_>>() {
            let m = &self.directive(d).meta;
            let missing: Vec<String> = m
                .inputs
                .iter()
                .filter(|i| i.required && !bound.contains(&i.binding_property_name.as_str()))
                .map(|i| format!("'{}'", i.binding_property_name))
                .collect();
            if missing.is_empty() {
                continue;
            }
            let message = format!(
                "Required input{} {} from {} {} must be specified.",
                if missing.len() == 1 { "" } else { "s" },
                missing.join(", "),
                if m.is_component() {
                    "component"
                } else {
                    "directive"
                },
                m.name()
            );
            self.error(offset, message);
        }
        self.check_form_field(node, host);
    }

    /// The `[formField]` directive sets the state of the control, which cannot
    /// be bound too.
    fn check_form_field(&mut self, node: Target<'_>, host: &Host) {
        let entries = self.entries.clone();
        let metas = || host.all().map(|d| &*entries[d].meta);
        let is_field = |m: &DirectiveMeta| {
            m.name() == "FormField" && is_framework_library(&m.class.library.uri)
        };
        if !metas().any(is_field) {
            return;
        }
        let (tag, attributes, inputs) = match node {
            Target::Element(e) => (e.name.as_str(), &e.attributes, &e.inputs),
            Target::Template(t) => ("", &t.attributes, &t.inputs),
        };
        let is_property =
            |b: &BoundAttribute, name| b.kind == BindingKind::Property && b.name == name;
        if !inputs.iter().any(|b| is_property(b, "formField")) {
            return;
        }
        let mut unsupported = CONTROL_INPUTS.to_vec();
        unsupported.extend(["value", "checked"]);
        let is_model = |i: &InputMeta| {
            i.kind == InputKind::Model
                && matches!(i.binding_property_name.as_str(), "value" | "checked")
        };
        let is_accessor = |m: &DirectiveMeta| {
            let methods = &m.instance_methods;
            ["writeValue", "registerOnChange", "registerOnTouched"]
                .iter()
                .all(|n| methods.iter().any(|m| m.name == *n))
        };
        if metas().any(|m| m.inputs.iter().any(is_model)) {
        } else if matches!(tag, "input" | "select" | "textarea") && !metas().any(is_accessor) {
            unsupported.extend(["maxlength", "minlength"]);
            if tag == "input" {
                let ty = attributes
                    .iter()
                    .rfind(|a| a.name == "type")
                    .map(|a| a.value.as_str());
                let is_bound = inputs.iter().any(|b| {
                    matches!(b.kind, BindingKind::Property | BindingKind::Attribute)
                        && b.name == "type"
                });
                let has_range = matches!(
                    ty,
                    Some("date" | "time" | "month" | "week" | "datetime-local")
                );
                unsupported.retain(|n| {
                    !(*n == "value" && ty == Some("radio")
                        || matches!(*n, "min" | "max") && (has_range || ty.is_none() && is_bound))
                });
            }
        } else {
            return;
        }
        for b in inputs {
            let (name, shown) = match b.kind {
                BindingKind::Property => (b.name.clone(), format!("[{}]", b.name)),
                BindingKind::Attribute => (b.name.to_lowercase(), format!("[attr.{}]", b.name)),
                BindingKind::TwoWay => (b.name.clone(), format!("[({})]", b.name)),
                _ => continue,
            };
            if unsupported.contains(&name.as_str()) {
                let message = format!(
                    "Binding to '{shown}' is not allowed on nodes using the '[formField]' directive"
                );
                self.error(b.offset, message);
            }
        }
        for a in attributes {
            if unsupported.contains(&a.name.to_lowercase().as_str()) {
                let message = format!(
                    "Setting the '{}' attribute is not allowed on nodes using the '[formField]' directive",
                    a.name
                );
                self.error(a.offset, message);
            }
        }
    }

    fn create_directives(
        &mut self,
        v: ViewId,
        host: &mut Host,
        injector: &str,
        native: &str,
        container: Option<&'static str>,
    ) {
        let local = self.local_tokens(host.directives.iter().copied());
        let single = host.component.is_none()
            && host.directives.len() == 1
            && host.site(host.directives[0]).is_none()
            && local.is_none();
        if host.component.is_none() && !single {
            if let Some(l) = local {
                self.create(v, format!("{injector}.localDirectiveTokens = {l};"));
            }
            for d in &host.directives {
                let entry = self.directive(*d);
                let factory = self.factory(host, *d);
                self.create(
                    v,
                    format!(
                        "{injector}.registerDirectiveFactory({}, {factory}, {});",
                        entry.class_ref(),
                        entry.def_ref()
                    ),
                );
            }
        }
        // The directives of an AngularDart template have neither host bindings
        // nor listeners.
        let kind = DirectiveCreation {
            single,
            bound: !(container == Some("ng-template") && self.meta.is_compat),
            container,
        };
        for d in host.after_component().to_vec() {
            for l in self.create_directive(v, d, host, injector, native, kind) {
                self.create(v, l);
            }
        }
    }

    /// Creates a directive registered in `injector` and returns the statements.
    fn create_directive(
        &mut self,
        v: ViewId,
        d: DirectiveId,
        host: &mut Host,
        injector: &str,
        native: &str,
        kind: DirectiveCreation,
    ) -> Vec<String> {
        let entry = self.directive(d);
        let (class, ty, def) = (entry.class_ref(), entry.class_type(), entry.def_ref());
        let field = self.next(v, "_d");
        let mut lines = Vec::new();
        if let Some(s) = host.site(d) {
            let site = &self.sites[s].field;
            let text = format!("late final {field} = {injector}.typedDirective({class}, {site});");
            self.field(v, text);
            lines.push(format!("{field};"));
        } else {
            self.field(v, format!("late final {ty} {field};"));
            lines.push(if kind.single {
                format!("{field} = {injector}.createDirective({class}, {def});")
            } else {
                format!("{field} = {injector}.directive<{ty}>({class});")
            });
        }
        self.count_hooks(v, d);
        let reference = needs_directive_ref(&entry.meta).then(|| {
            let r = self.next(v, "_dr");
            self.field(v, format!("late final ngx.DirectiveRef<{ty}> {r};"));
            let styling = host
                .styling
                .as_ref()
                .map_or(String::new(), |s| format!(", {s}"));
            lines.push(if !kind.bound {
                format!("addDirective({r} = ngx.DirectiveRef({field}, {native}, this));")
            } else if host.component_hosts.contains(&d) {
                format!("{r} = addHostDirectiveRef({field}, {native}, {def}{styling});")
            } else if let Some(tag) = kind.container.filter(|_| may_bind_host(&entry.meta)) {
                format!("{r} = addContainerDirectiveRef({field}, {native}, {def}, '{tag}');")
            } else {
                format!("{r} = addDirectiveRef({field}, {native}, {def}{styling});")
            });
            r
        });
        host.fields.push((d, field, reference));
        lines
    }

    fn count_hooks(&mut self, v: ViewId, d: DirectiveId) {
        if has_post_order_hooks(&self.directive(d).meta) {
            self.views[v].post_order_hooks += 1;
        }
    }

    /// The references of the component of a node and of each of its directives
    /// that has a hook, in application order.
    fn hooks<'h>(&self, host: &'h Host, has: fn(&DirectiveMeta) -> bool) -> Vec<&'h str> {
        host.in_application_order()
            .filter(|d| has(&self.directive(*d).meta))
            .filter_map(|d| {
                if host.component == Some(d) {
                    Some(host.component_field.as_str())
                } else {
                    host.field(d)?.2.as_deref()
                }
            })
            .collect()
    }

    fn pre_order_hooks(&mut self, v: ViewId, host: &Host) {
        for r in self.hooks(host, has_pre_order_hooks) {
            self.update(v, format!("{r}.ngDoCheckHooks();"));
        }
    }

    /// Ends a node: the content, view and destroy hooks of its directives run after
    /// those of its content. They are registered when the directives are
    /// created, which is the right order unless the content registered some
    /// too. `before` is the number of hooks before the content.
    fn post_order_hooks(&mut self, v: ViewId, host: &Host, before: usize) {
        if self.views[v].post_order_hooks == before {
            return;
        }
        for r in self.hooks(host, has_post_order_hooks) {
            self.create(v, format!("moveHooksToEnd({r});"));
        }
    }

    fn references(
        &mut self,
        v: ViewId,
        references: &'a [Reference],
        host: &Host,
        target: &ReferenceTarget<'_>,
    ) {
        let mut entries = Vec::new();
        for r in references {
            let hoisted = self.views[v]
                .references
                .get(&std::ptr::from_ref(r))
                .cloned();
            let field = hoisted.unwrap_or_else(|| self.next(v, "_r"));
            entries.push(format!("{}: {field}", dart_string(&r.name)));
            let directive = if r.value.is_empty() {
                match target {
                    ReferenceTarget::Template { template, .. } => {
                        // AngularDart has its own type over the one of Angular.
                        let template = template.unwrap_or("null");
                        let (ty, code) = if self.meta.is_compat {
                            let code = format!("ngxc.TemplateRef({template})");
                            ("ngxc.TemplateRef", code)
                        } else {
                            ("ngx.TemplateRef<Object?>", template.to_string())
                        };
                        self.field(v, format!("late final {ty} {field};"));
                        self.create(v, format!("{field} = {code};"));
                        continue;
                    }
                    _ => host.component,
                }
            } else {
                let found = host
                    .in_application_order()
                    .rfind(|d| self.directive(*d).meta.export_as.contains(&r.value));
                if found.is_none() {
                    self.error(
                        r.offset,
                        format!("No directive found with exportAs '{}'.", r.value),
                    );
                    continue;
                }
                found
            };
            match (directive, target) {
                (Some(d), _) => match host.site(d) {
                    Some(site) => {
                        self.field(v, format!("late final {field} = {};", host.instance(d)));
                        if let Some(l) = self.views[v].locals.get(&r.name) {
                            self.locals[*l].site = Some(site);
                        }
                    }
                    None => {
                        self.field(
                            v,
                            format!("late final {} {field};", self.directive(d).class_type()),
                        );
                        self.create(v, format!("{field} = {};", host.instance(d)));
                    }
                },
                (
                    None,
                    ReferenceTarget::Element {
                        native,
                        tag,
                        namespace,
                    },
                ) if self.meta.is_compat => {
                    let (ty, code) = if members::uses_package_web(self.meta) {
                        self.uses_web_types = true;
                        let ty = format!("ngxw.{}", members::web_element_class(tag, *namespace));
                        let code = format!("{native} as {ty}");
                        (ty, code)
                    } else {
                        ("dynamic".to_string(), native.to_string())
                    };
                    self.field(v, format!("late final {ty} {field};"));
                    self.create(v, format!("{field} = {code};"));
                }
                (None, ReferenceTarget::Element { native, .. }) => {
                    self.field(v, format!("late final ngx.ElementHandle {field};"));
                    self.create(v, format!("{field} = r.elementHandle({native});"));
                }
                (None, ReferenceTarget::Container(anchor)) => {
                    self.field(v, format!("late final Object {field};"));
                    self.create(v, format!("{field} = {anchor};"));
                }
                (None, ReferenceTarget::Template { .. }) => {}
            }
        }
        if !entries.is_empty() && !self.meta.is_compat {
            let (ReferenceTarget::Element { native: node, .. }
            | ReferenceTarget::Container(node)
            | ReferenceTarget::Template { anchor: node, .. }) = target;
            // For `DebugElement.references`. Release builds drop it.
            let entries = entries.join(", ");
            let record = format!("ngx.debugRecordReferences(this, {node}, () => {{{entries}}});");
            self.create(v, format!("if (ngx.ngDevModeEnabled) {record}"));
        }
    }

    /// Connects a form control directive to its element or custom control.
    fn control_create(
        &mut self,
        v: ViewId,
        n: &Element,
        host: &Host,
        native: &str,
    ) -> Option<String> {
        let eligible = CONTROL_PROPERTIES.iter().any(|(name, kinds, attribute)| {
            n.inputs
                .iter()
                .any(|b| b.name == *name && kinds.contains(&b.kind))
                || *attribute && n.attributes.iter().any(|a| a.name == *name)
        });
        if !eligible {
            return None;
        }
        let entries = self.entries.clone();
        let meta = |d: DirectiveId| &*entries[d].meta;
        let selected: Vec<DirectiveId> = host
            .all()
            .filter(|d| !entries[*d].is_host_directive)
            .collect();
        let control = host.all().find(|d| meta(*d).is_control_directive)?;
        let tag = dart_string(&format!("<{}>", n.name));
        let mut args = vec![match host.component {
            None => format!("descriptor: {tag}"),
            Some(c) => {
                let name = dart_string(&format!("Component {}", meta(c).name()));
                format!("descriptor: ngx.ngDevModeEnabled ? {name} : {tag}")
            }
        }];
        let pass_through = meta(control)
            .control_pass_through_input
            .as_deref()
            .is_some_and(|p| {
                selected
                    .iter()
                    .filter(|d| meta(**d).input_by_binding(p).is_some())
                    .count()
                    > 1
            });
        if pass_through {
            args.push("hasPassThrough: true".to_string());
        } else {
            let has_model = |d: DirectiveId, name: &str| {
                meta(d).input_by_binding(name).is_some()
                    && meta(d)
                        .output_by_binding(&format!("{name}Change"))
                        .is_some()
            };
            // The first directive with a model, its own or one that a directive
            // it hosts exposes.
            const MODELS: [&str; 2] = ["value", "checked"];
            let own = selected.iter().find_map(|d| {
                let name = MODELS.into_iter().find(|n| has_model(*d, n))?;
                Some((*d, name))
            });
            let custom = own.or_else(|| {
                MODELS.into_iter().find_map(|name| {
                    let hosts = |d: DirectiveId| {
                        let applies =
                            |s: &&DirectiveId| self.host_directives_of(host, **s).contains(&d);
                        selected.iter().find(applies).copied()
                    };
                    let models = host
                        .all()
                        .filter(|d| entries[*d].is_host_directive && has_model(*d, name));
                    Some((models.into_iter().find_map(hosts)?, name))
                })
            });
            if let Some((control, model)) = custom {
                args.push(format!("customControl: {}", host.instance(control)));
                // The control and the host directives that expose bindings on it.
                let mut group = self.host_directives_of(host, control);
                group.push(control);
                fn unique<'n>(names: impl Iterator<Item = &'n str>) -> Vec<&'n str> {
                    let mut out: Vec<&str> = Vec::new();
                    names.for_each(|n| {
                        if !out.contains(&n) {
                            out.push(n);
                        }
                    });
                    out
                }
                let inputs = group.iter().rev().flat_map(|d| &meta(*d).inputs);
                let names: Vec<String> = unique(inputs.map(|i| i.binding_property_name.as_str()))
                    .into_iter()
                    .map(dart_string)
                    .collect();
                args.push(format!(
                    "customControlInputs: const {{{}}}",
                    names.join(", ")
                ));
                let mut listen = |name: &str, handler: &str| {
                    let mut out: Vec<String> = Vec::new();
                    for d in &group {
                        if let Some(o) = meta(*d).output_by_binding(name) {
                            out.push(self.control_listen(
                                v,
                                &host.instance(*d),
                                o,
                                native,
                                handler,
                            ));
                        }
                    }
                    out.join(" ")
                };
                args.push(format!(
                    "listenModel: (l) {{ {} }}",
                    listen(&format!("{model}Change"), "($event) { l($event); }")
                ));
                let outputs = group.iter().rev().flat_map(|d| &meta(*d).outputs);
                let cases: Vec<String> = unique(outputs.map(|o| o.binding_property_name.as_str()))
                    .into_iter()
                    .map(|n| format!("case {}: {}", dart_string(n), listen(n, "(_) { l(); }")))
                    .collect();
                args.push(format!(
                    "listenOutput: (name, l) {{ switch (name) {{ {} }} }}",
                    cases.join(" ")
                ));
                let mut writes: Vec<String> = group
                    .iter()
                    .filter_map(|d| {
                        let input = meta(*d).input_by_binding(model)?;
                        Some(self.control_write_input(host, *d, input))
                    })
                    .collect();
                if writes.len() != 1 {
                    // Each write declares its own locals.
                    writes.iter_mut().for_each(|w| *w = format!("{{ {w} }}"));
                }
                args.push(format!("setModel: (v) {{ {} }}", writes.join(" ")));
            }
        }
        let mut by_name: Vec<(&str, Vec<(DirectiveId, &InputMeta)>)> = Vec::new();
        for d in host.all().filter(|d| *d != control) {
            for i in &meta(d).inputs {
                let name = i.binding_property_name.as_str();
                match by_name.iter_mut().find(|(n, _)| *n == name) {
                    Some((_, l)) => l.push((d, i)),
                    None => by_name.push((name, vec![(d, i)])),
                }
            }
        }
        if !by_name.is_empty() {
            let mut b = "setInputs: (name, v, p) { switch (name) {".to_string();
            for (name, targets) in by_name {
                b.push_str(&format!(" case {}: var set = false;", dart_string(name)));
                for (d, input) in targets {
                    let instance = host.instance(d);
                    let read = control_read_input(&instance, meta(d), input);
                    let write = self.control_write_input(host, d, input);
                    b.push_str(&format!(
                        " if (p == null || p({read}, {instance})) {{ {write} set = true; }}"
                    ));
                }
                b.push_str(" return set;");
            }
            b.push_str(" } return false; }");
            args.push(b);
        }
        let has_update = meta(control).has_control_update;
        let field = self.next(v, "_ch");
        self.field(v, format!("late final ngx.ElementControlHost {field};"));
        self.create(
            v,
            format!(
                "{field} = ngx.ElementControlHost(this, {native}, {});",
                args.join(", ")
            ),
        );
        let instance = host.instance(control);
        self.create(v, format!("{instance}.ngControlCreate({field});"));
        has_update
            .then(|| format!("if (ngx.controlUpdatesEnabled) {instance}.ngControlUpdate({field});"))
    }

    fn control_listen(
        &mut self,
        v: ViewId,
        instance: &str,
        o: &OutputMeta,
        native: &str,
        handler: &str,
    ) -> String {
        let source = format!("{instance}.{}", o.class_property_name);
        let listener = format!(
            "outputListener({native}, {}, {handler})",
            dart_string(&o.binding_property_name)
        );
        if o.kind == OutputKind::Stream {
            let sub = self.next(v, "sub");
            return format!(
                "final {sub} = {source}.listen({listener}); addCleanup(() {{ {sub}.cancel(); }});"
            );
        }
        if o.kind == OutputKind::Unknown {
            let name = dart_string(&o.binding_property_name);
            return format!("{source}.ngxOutput.listen(this, {native}, {name}, {handler});");
        }
        format!("addCleanup({source}.subscribe({listener}).unsubscribe);")
    }

    fn control_write_input(&self, host: &Host, d: DirectiveId, input: &InputMeta) -> String {
        let instance = host.instance(d);
        let mut b = "final c = ngx.setActiveConsumer(null); try {".to_string();
        let previous = control_read_input(&instance, &self.directive(d).meta, input);
        let entry = self.directive(d);
        let typed = transformed(entry, input, "ngx.typedValue(v)");
        let recorded = if input.has_decorator_transform() {
            &typed
        } else {
            "v"
        };
        if let Some(r) = self.record_change(host, d, input, &previous, recorded) {
            b.push(' ');
            b.push_str(&r);
        }
        b.push(' ');
        b.push_str(&assign_input(&instance, input, &typed));
        if host.component == Some(d) {
            b.push_str(&format!(" {}.markInputChanged();", host.component_field));
        }
        b.push_str(" } finally { ngx.setActiveConsumer(c); }");
        b
    }

    fn record_change(
        &self,
        host: &Host,
        d: DirectiveId,
        input: &InputMeta,
        previous: &str,
        value: &str,
    ) -> Option<String> {
        if !has_on_changes(&self.directive(d).meta) {
            return None;
        }
        let reference = if host.component == Some(d) {
            &host.component_field
        } else {
            host.field(d)?.2.as_ref()?
        };
        Some(format!(
            "{reference}.recordChange({}, {previous}, {value});",
            dart_string(&input.class_property_name)
        ))
    }

    /// The value that an attribute gives to an input of `d`.
    fn static_input_value(
        &mut self,
        a: &'a TextAttribute,
        d: DirectiveId,
        input: &InputMeta,
    ) -> String {
        let is_bool = || {
            let ty = input.ty.as_deref().map(|t| t.replace(' ', ""));
            matches!(ty.as_deref(), Some("bool" | "bool?"))
        };
        if self.directive(d).meta.is_compat && a.value.is_empty() && is_bool() {
            return "true".to_string();
        }
        self.attribute_value(a)
    }

    /// Gives the attributes of a node to the inputs, when they are created.
    /// AngularDart does it with the other inputs: see [`Component::inputs`].
    fn static_inputs(&mut self, v: ViewId, attributes: &'a [TextAttribute], host: &Host) {
        if self.meta.is_compat {
            return;
        }
        for a in attributes {
            for d in host.all() {
                let Some(input) = self.directive(d).meta.input_by_binding(&a.name) else {
                    continue;
                };
                let value = self.static_input_value(a, d, input);
                self.bind_site(host, d, input, &value, &[]);
                let value = transformed(self.directive(d), input, &value);
                let assign = assign_input(&host.instance(d), input, &value);
                let assign = self.spanned_at(assign, a.offset, a.end);
                self.create(v, assign);
                if let Some(r) = self.record_change(host, d, input, "null", &value) {
                    self.create(v, r);
                }
            }
        }
    }

    /// Passes the value of an input to the type constructor of the directive.
    fn bind_site(
        &mut self,
        host: &Host,
        d: DirectiveId,
        input: &InputMeta,
        code: &str,
        uses: &[usize],
    ) {
        let Some(site) = host.site(d) else { return };
        if self.sites[site].type_arguments.is_some() {
            return;
        }
        let m = &self.directive(d).meta;
        let arguments = &mut self.sites[site].arguments;
        for i in m
            .type_ctor_inputs()
            .iter()
            .filter(|i| std::ptr::eq(&raw const m.inputs[i.input], input))
        {
            let bound = i.bound_type.as_ref().map(|_| i.bound_parameter());
            for name in std::iter::once(i.parameter.clone()).chain(bound) {
                if !arguments.iter().any(|a| a.name == name) {
                    arguments.push(SiteArgument {
                        name,
                        code: code.to_string(),
                        uses: uses.to_vec(),
                    });
                }
            }
        }
    }

    /// The type of the input of `d` that a literal or a function bound by `b` is
    /// created for. `None` for other expressions and for types that are unknown.
    fn context_type(&self, b: &BoundAttribute, d: DirectiveId) -> Option<SourceType> {
        let is_literal = matches!(
            b.value.unwrapped(),
            Ast::Array(_) | Ast::Map(_) | Ast::Arrow { .. }
        );
        if self.meta.is_compat || b.kind != BindingKind::Property || !is_literal {
            return None;
        }
        let m = &self.directive(d).meta;
        let input = m.input_by_binding(&b.name)?;
        let says_nothing = |ty: &str| members::is_top_type(ty) || members::has_private_name(ty);
        if let Some(ty) = &input.transform_parameter {
            return (!says_nothing(&ty.text)).then(|| ty.clone());
        }
        let ty = m.input_write_type(input)?;
        if says_nothing(&ty) {
            return None;
        }
        let own = parse_type_parameters(m.class.info().type_parameters.as_deref());
        let own = own.unwrap_or_default();
        let scope = input.type_scope.as_ref();
        let inherited = scope.map_or(&[][..], |s| s.parameters());
        let parameters: Vec<&str> = own
            .iter()
            .map(|p| p.name.as_str())
            .chain(inherited.iter().map(String::as_str))
            .collect();
        if mentions(&ty, &parameters) {
            return None;
        }
        Some(SourceType::new(
            ty,
            scope.map_or(m.class.unit(), |s| s.unit()),
        ))
    }

    fn directive_input(
        &mut self,
        v: ViewId,
        b: &'a BoundAttribute,
        fixed: &str,
        consumers: &[DirectiveId],
        host: &Host,
    ) {
        let injector = host.injector.as_deref().unwrap_or("injector");
        let ty = match consumers {
            [d] => self.context_type(b, *d),
            _ => None,
        };
        let ((mut code, mut witness), uses) = self.record_locals(|c| {
            if b.kind == BindingKind::TwoWay {
                c.two_way_value(v, &b.value, injector)
            } else if ty.as_ref().is_some_and(|t| t.name() == "Map") {
                let mut scope = c.view_scope(v, injector);
                let code = Translator::new(&mut scope, None).map_value(&b.value);
                (code.clone(), Some(code))
            } else {
                let code = c.binding_value(v, b, injector);
                (code.clone(), Some(code))
            }
        });
        if !fixed.is_empty() && b.kind == BindingKind::Property && !self.meta.is_compat {
            code = format!("ngx.withStaticStyling({}, {code})", dart_string(fixed));
            witness = Some(code.clone());
        }
        // A value of unknown type is cast to the type of the input.
        let is_typed = witness.is_some();
        let consumers: Vec<(DirectiveId, &'a InputMeta)> = consumers
            .iter()
            .filter_map(|d| Some((*d, self.directive(*d).meta.input_by_binding(&b.name)?)))
            .collect();
        if let Some(w) = witness {
            for (d, input) in &consumers {
                self.bind_site(host, *d, input, &w, &uses);
            }
        }
        let ty = ty.map(|t| {
            let program = &self.compiler.program;
            let mut names = self.names.borrow_mut();
            names.source_text(program, &t.unit, &t.text)
        });
        let span = (b.offset, b.end);
        self.write_input(
            v,
            &b.name,
            span,
            &code,
            is_typed,
            &consumers,
            host,
            ty.as_deref(),
        );
    }

    /// Writes the value `code` of the input `name` of `consumers` when it
    /// changes.
    #[allow(clippy::too_many_arguments)]
    fn write_input(
        &mut self,
        v: ViewId,
        name: &str,
        (start, end): (Position, Position),
        code: &str,
        is_typed: bool,
        consumers: &[(DirectiveId, &'a InputMeta)],
        host: &Host,
        ty: Option<&str>,
    ) {
        self.binding(v, code, Some(name), ty, |c, variable, previous| {
            let value = if is_typed {
                variable.to_string()
            } else {
                format!("ngx.typedValue({variable})")
            };
            if let [(d, input)] = consumers
                && input.is_signal()
                && c.record_change(host, *d, input, previous, variable)
                    .is_none()
            {
                let property = &input.class_property_name;
                let apply = format!(
                    "{}.{property}.applyValueUntracked({value});",
                    host.instance(*d)
                );
                let apply = c.spanned_at(apply, start, end);
                c.update(v, apply);
                if host.component == Some(*d) {
                    c.update(v, format!("{}.markInputChanged();", host.component_field));
                }
                return;
            }
            c.update(
                v,
                format!("final c{variable} = ngx.setActiveConsumer(null);"),
            );
            c.views[v].update.open("try");
            for (d, input) in consumers {
                let mut value = value.clone();
                let mut recorded = variable.to_string();
                let mut previous = previous.to_string();
                if input.has_decorator_transform() {
                    let entry = c.directive(*d);
                    let raw = std::mem::replace(&mut value, c.next(v, "v"));
                    let line = format!("final {value} = {};", transformed(entry, input, &raw));
                    let line = c.spanned_at(line, start, end);
                    c.update(v, line);
                    recorded.clone_from(&value);
                    let before = transformed(entry, input, &format!("ngx.typedValue({previous})"));
                    previous = format!("identical({previous}, ngx.unset) ? null : {before}");
                }
                if let Some(r) = c.record_change(host, *d, input, &previous, &recorded) {
                    c.update(v, r);
                }
                let assign = assign_input(&host.instance(*d), input, &value);
                let assign = c.spanned_at(assign, start, end);
                c.update(v, assign);
                if host.component == Some(*d) {
                    c.update(v, format!("{}.markInputChanged();", host.component_field));
                }
            }
            let w = &mut c.views[v].update;
            w.close_with("} finally {");
            w.indent();
            w.line(format!("ngx.setActiveConsumer(c{variable});"));
            w.close();
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn inputs(
        &mut self,
        v: ViewId,
        node: Target<'_>,
        inputs: &'a [BoundAttribute],
        attributes: &'a [TextAttribute],
        host: &Host,
        native: &str,
        tag: &str,
    ) {
        let is_container = is_container(node, tag);
        let fixed_value = |name: &str| match node {
            Target::Element(e) if matches!(name, "class" | "style") => {
                let a = e.attributes.iter().find(|a| a.name == name);
                a.map_or("", |a| &a.value)
            }
            _ => "",
        };
        // What writes the classes and styles.
        let styler = host
            .styling
            .as_ref()
            .map_or_else(|| "r".to_string(), |s| format!("{s}.template"));
        let mut element_field: Option<String> = None;
        let mut element_of = |c: &mut Self| {
            element_field
                .get_or_insert_with(|| {
                    let f = c.next(v, "_e");
                    c.field(v, format!("late final Object {f};"));
                    c.create(v, format!("{f} = {native};"));
                    f
                })
                .clone()
        };
        let injector = host.injector.as_deref().unwrap_or("injector");
        let mut class_styling: Option<String> = None;
        let mut style_styling: Option<String> = None;
        for b in inputs
            .iter()
            .filter(|b| b.kind == BindingKind::Property && !is_container)
        {
            let (styling, prefix, class) = match b.name.as_str() {
                "class" if !self.meta.is_compat => (&mut class_styling, "_cls", "ClassStyling"),
                "style" => (&mut style_styling, "_sty", "StyleStyling"),
                _ => continue,
            };
            if styling.is_some()
                || host
                    .all()
                    .any(|d| self.directive(d).meta.input_by_binding(&b.name).is_some())
            {
                continue;
            }
            let fixed = dart_string(fixed_value(&b.name));
            let f = self.next(v, prefix);
            self.field(v, format!("late final ngx.{class} {f};"));
            self.create(
                v,
                format!("{f} = ngx.{class}({styler}, {native}, {fixed});"),
            );
            *styling = Some(f);
        }
        if self.meta.is_compat {
            for d in host.all() {
                for (input, source) in self.compat_inputs(v, d, inputs, attributes) {
                    match source {
                        InputSource::Binding(b) => self.directive_input(v, b, "", &[d], host),
                        InputSource::Text(a) => {
                            let value = self.static_input_value(a, d, input);
                            self.bind_site(host, d, input, &value, &[]);
                            let span = (a.offset, a.end);
                            let consumers = &[(d, input)];
                            self.write_input(v, &a.name, span, &value, true, consumers, host, None);
                        }
                    }
                }
            }
        }
        for b in inputs {
            let name = dart_string(&b.name);
            match b.kind {
                BindingKind::Property | BindingKind::TwoWay => {
                    let consumers: Vec<DirectiveId> = host
                        .all()
                        .filter(|d| self.directive(*d).meta.input_by_binding(&b.name).is_some())
                        .collect();
                    if !consumers.is_empty() {
                        if !self.meta.is_compat {
                            self.directive_input(v, b, fixed_value(&b.name), &consumers, host);
                        }
                        continue;
                    }
                    if is_container && matches!(b.name.as_str(), "class" | "style") {
                        continue;
                    }
                    if b.name == "class" && self.meta.is_compat {
                        // AngularDart writes the whole attribute.
                        let el = element_of(self);
                        let code = self.value(v, &b.value, injector);
                        self.bind_line(v, &code, Some(&b.name), |x| {
                            format!("ngxc.setClasses(r, {el}, {x});")
                        });
                        continue;
                    }
                    let styling = match b.name.as_str() {
                        "class" => class_styling.as_ref(),
                        "style" => style_styling.as_ref(),
                        _ => None,
                    };
                    if let Some(s) = styling {
                        let code = self.value(v, &b.value, injector);
                        self.update(v, format!("{s}.setMap({code});"));
                        continue;
                    }
                    // A structural directive that is not imported is only a
                    // warning by default.
                    if let Target::Template(t) = node
                        && !(t.template_attributes.is_empty() && t.template_inputs.is_empty())
                        && host.directives.is_empty()
                        && !self.meta.is_compat
                    {
                        continue;
                    }
                    let schemas = self.schemas();
                    let property = mapped_property(&b.name);
                    if is_container || !schema::has_property(tag, property, schemas) {
                        if !schemas.no_errors {
                            self.error(b.offset, unknown_property(&b.name, tag));
                        }
                        continue;
                    }
                    let el = element_of(self);
                    // The event half of a two-way binding is a DOM event.
                    let code = if b.kind == BindingKind::TwoWay {
                        self.two_way_value(v, &b.value, injector).0
                    } else {
                        self.binding_value(v, b, injector)
                    };
                    let sanitized = |c: &Self, code: &str| {
                        let code = c.sanitize(b, code, tag, &el);
                        if is_media_source(b, tag) {
                            format!("ngx.imgVideoSrc({code})")
                        } else {
                            code
                        }
                    };
                    // AngularDart sanitizes what it writes: a binding that
                    // starts as null writes nothing.
                    let is_compat = self.meta.is_compat;
                    let code = if is_compat {
                        code
                    } else {
                        sanitized(self, &code)
                    };
                    let property = dart_string(property);
                    self.binding(v, &code, Some(&b.name), None, |c, x, _| {
                        let line = if is_aria_attribute(&b.name) {
                            format!("ngx.setAttributeValue(r, {el}, {name}, {x});")
                        } else if is_compat {
                            let x = sanitized(c, x);
                            format!("r.setProperty({el}, {property}, {x});")
                        } else {
                            format!("r.setProperty({el}, {property}, {x});")
                        };
                        c.update(v, line);
                    });
                }
                BindingKind::Attribute => {
                    let (ns, local) = split_ns_name(&b.name);
                    if is_container {
                        // Fails when the binding is evaluated.
                        let message = format!(
                            "Attempted to set attribute `{local}` on a container node. \
                             Host bindings are not valid on ng-container or ng-template."
                        );
                        self.update(v, format!("throw StateError('{message}');"));
                        continue;
                    }
                    let el = element_of(self);
                    let label = format!("attr.{local}");
                    let ns = ns.map_or(String::new(), |ns| format!(", {}", dart_string(ns)));
                    if let Some(local) = members::conditional_attribute(self.meta, local) {
                        let code = self.condition(v, &b.value, injector);
                        let local = dart_string(local);
                        self.bind_line(v, &code, Some(&label), |x| {
                            format!("ngx.setAttributeValue(r, {el}, {local}, {x} ? '' : null{ns});")
                        });
                        continue;
                    }
                    let sanitized = |c: &Self, code: &str| {
                        let code = c.sanitize(b, code, tag, &el);
                        if is_media_source(b, tag) {
                            format!("ngx.unwrapSafeValue({code})")
                        } else {
                            code
                        }
                    };
                    let is_compat = self.meta.is_compat;
                    let code = self.binding_value(v, b, injector);
                    let code = if is_compat {
                        code
                    } else {
                        sanitized(self, &code)
                    };
                    let local = dart_string(local);
                    self.binding(v, &code, Some(&label), None, |c, x, _| {
                        let x = if is_compat {
                            sanitized(c, x)
                        } else {
                            x.to_string()
                        };
                        c.update(
                            v,
                            format!("ngx.setAttributeValue(r, {el}, {local}, {x}{ns});"),
                        );
                    });
                }
                // A comment has no classes nor styles.
                BindingKind::Class | BindingKind::Style if is_container => {}
                BindingKind::Class => {
                    let code = self.condition(v, &b.value, injector);
                    if let Some(s) = &class_styling {
                        self.update(v, format!("{s}.setProp({name}, {code});"));
                    } else {
                        let el = element_of(self);
                        self.bind_line(v, &code, Some(&b.name), |x| {
                            format!("if ({x}) {{ {styler}.addClass({el}, {name}); }} else {{ {styler}.removeClass({el}, {name}); }}")
                        });
                    }
                }
                BindingKind::Style => {
                    let code = self.value(v, &b.value, injector);
                    let unit = b
                        .unit
                        .as_ref()
                        .map_or(String::new(), |u| format!(", {}", dart_string(u)));
                    if let Some(s) = &style_styling {
                        self.update(v, format!("{s}.setProp({name}, {code}{unit});"));
                    } else {
                        let el = element_of(self);
                        self.bind_line(v, &code, Some(&b.name), |x| {
                            format!("ngx.applyStyleProp({styler}, {el}, {name}, {x}{unit});")
                        });
                    }
                }
                BindingKind::LegacyAnimation => {
                    let el = element_of(self);
                    let code = self.value(v, &b.value, injector);
                    let label = format!("@{}", b.name);
                    let name = dart_string(&label);
                    self.bind_line(v, &code, Some(&label), |x| {
                        format!("r.setProperty({el}, {name}, {x});")
                    });
                }
                BindingKind::Animation => {
                    if matches!(node, Target::Template(_)) {
                        self.error(
                            b.offset,
                            format!("'{}' can only be used on an element node.", b.name),
                        );
                    }
                }
            }
        }
    }

    /// What gives the inputs of a directive in the order of AngularDart: the
    /// values that cannot change first, each group as the class declares it.
    fn compat_inputs(
        &mut self,
        v: ViewId,
        d: DirectiveId,
        inputs: &'a [BoundAttribute],
        attributes: &'a [TextAttribute],
    ) -> Vec<(&'a InputMeta, InputSource<'a>)> {
        let declared = &self.directive(d).meta.inputs;
        let position = |name: &str| {
            let mut declared = declared.iter();
            declared.position(|i| i.binding_property_name == name)
        };
        let texts = attributes
            .iter()
            .filter_map(|a| Some((false, position(&a.name)?, InputSource::Text(a))));
        let mut all: Vec<(bool, usize, InputSource<'a>)> = texts.collect();
        for b in inputs.iter().filter(|b| is_input_binding(b)) {
            // A literal null is never written.
            if let Some(i) = position(&b.name)
                && !matches!(b.value.unwrapped(), Ast::Literal(Literal::Null))
            {
                let is_mutable = !self.is_immutable(v, &b.value);
                all.push((is_mutable, i, InputSource::Binding(b)));
            }
        }
        all.sort_by_key(|(is_mutable, i, _)| (*is_mutable, *i));
        all.into_iter()
            .map(|(_, i, source)| (&declared[i], source))
            .collect()
    }

    fn is_immutable(&mut self, v: ViewId, a: &Ast) -> bool {
        match a.unwrapped() {
            Ast::Literal(_) | Ast::Empty => true,
            Ast::Interpolation { expressions, .. } => {
                expressions.iter().all(|e| self.is_immutable(v, e))
            }
            Ast::Binary { operands, .. } => {
                self.is_immutable(v, &operands.0) && self.is_immutable(v, &operands.1)
            }
            Ast::PropertyRead(receiver, member) if a.unwrapped().implicit_name().is_none() => {
                let class = match receiver.unwrapped() {
                    Ast::PropertyRead(r, name) if matches!(r.ast, Ast::ImplicitReceiver) => {
                        self.is_export(name).then(|| name.to_string())
                    }
                    // `prefix.Class.member`.
                    Ast::PropertyRead(r, name) => r
                        .implicit_name()
                        .filter(|prefix| self.is_export(prefix))
                        .map(|prefix| format!("{prefix}.{name}")),
                    _ => None,
                };
                class.is_some_and(|class| {
                    let class = SourceType::new(class, self.meta.class.unit());
                    is_immutable_of(&self.compiler.program, &class, member).unwrap_or(false)
                })
            }
            a => {
                let Some(name) = a.implicit_name() else {
                    return false;
                };
                if self.is_export(name) {
                    return true;
                }
                if self.lookup(v, name).is_some() {
                    return false;
                }
                // Methods are torn off once per view; getters are not immutable.
                let class = &self.meta.class.class;
                is_immutable(&self.compiler.program, &class.unit, class, name).unwrap_or(false)
            }
        }
    }

    fn sanitize(&self, b: &BoundAttribute, code: &str, tag: &str, element: &str) -> String {
        match b.security {
            SecurityContext::None => code.to_string(),
            SecurityContext::Html => format!("ngx.sanitizeHtml({code}, sanitization)"),
            SecurityContext::Style => format!("ngx.sanitizeStyle({code}, sanitization)"),
            SecurityContext::Url => format!("ngx.sanitizeUrl({code}, sanitization)"),
            SecurityContext::ResourceUrl => {
                format!("ngx.sanitizeResourceUrl({code}, sanitization)")
            }
            SecurityContext::AttributeNoBinding => format!(
                "ngx.validateAttribute({code}, sanitization, {}, {}, element: {element}, renderer: r, component: {})",
                dart_string(tag),
                dart_string(&b.name),
                self.meta.name()
            ),
        }
    }

    fn two_way_target(&mut self, v: ViewId, ast: &Ast) -> TwoWayTarget {
        let Ast::PropertyRead(r, name) = ast.unwrapped() else {
            return TwoWayTarget::Unknown;
        };
        if !matches!(r.ast, Ast::ImplicitReceiver) {
            TwoWayTarget::Unknown
        } else if self.lookup(v, name).is_some() {
            if self.meta.is_compat {
                TwoWayTarget::Unknown
            } else {
                TwoWayTarget::Local
            }
        } else if members::is_writable_signal(&self.meta.class, name) {
            TwoWayTarget::Signal
        } else if members::is_plain(&self.meta.class, name) {
            TwoWayTarget::Plain
        } else {
            TwoWayTarget::Unknown
        }
    }

    /// The member `name` of the component, as far as the declarations tell.
    fn own_member(&self, name: &str) -> Option<MemberType> {
        let class = &self.meta.class.class;
        member_of(&self.compiler.program, &class.unit, class, name)
    }

    /// The member that `ast` reads, which is not a template variable.
    fn member_type(&mut self, v: ViewId, ast: &Ast) -> Option<MemberType> {
        let (Ast::PropertyRead(receiver, name) | Ast::SafePropertyRead(receiver, name)) =
            ast.unwrapped()
        else {
            return None;
        };
        if matches!(receiver.ast, Ast::ImplicitReceiver | Ast::ThisReceiver) {
            return self.own_member(name);
        }
        let ty = self.declared_type(v, receiver)?;
        member_of_type(&self.compiler.program, &ty, name)
    }

    /// The type of `ast`, as far as the declarations tell.
    fn declared_type(&mut self, v: ViewId, ast: &Ast) -> Option<SourceType> {
        let ast = ast.unwrapped();
        match ast {
            Ast::NonNull(e) => return self.declared_type(v, e),
            Ast::PropertyRead(receiver, name) if matches!(receiver.ast, Ast::ImplicitReceiver) => {
                if let Some((owner, _)) = self.lookup(v, name) {
                    let local = self.views[owner].locals[name.text.as_str()];
                    let source = self.locals[local].source?;
                    let ty = self.declared_type(source.view, source.ast)?;
                    return if source.is_item {
                        ty.element()
                    } else {
                        Some(ty)
                    };
                }
            }
            Ast::Call(receiver, _) | Ast::SafeCall(receiver, _) => {
                let member = self.member_type(v, receiver);
                let ty = match member {
                    Some(m) if m.is_method => return m.ty,
                    Some(MemberType { ty: Some(ty), .. }) => ty,
                    _ => self.declared_type(v, receiver)?,
                };
                return ty.is_signal().then(|| ty.argument(0)).flatten();
            }
            Ast::KeyedRead(p) | Ast::SafeKeyedRead(p) => {
                let ty = self.declared_type(v, &p.0)?;
                return if ty.name() == "Map" {
                    ty.argument(1)
                } else {
                    ty.element()
                };
            }
            _ => {}
        }
        self.member_type(v, ast)
            .filter(|m| !m.is_method)
            .and_then(|m| m.ty)
    }

    /// The type of `ast`, when the declarations tell it for certain. Unlike
    /// [`Component::declared_type`], it has no effect on the code generated.
    fn certain_type(&self, v: ViewId, ast: &Ast) -> Option<CertainType> {
        let ast = ast.unwrapped();
        match ast {
            Ast::NonNull(e) => self.certain_type(v, e),
            Ast::PropertyRead(receiver, name) => {
                if matches!(receiver.ast, Ast::ImplicitReceiver)
                    && let Some(local) = self.local_named(v, name)
                {
                    let source = self.locals[local].source?;
                    let ty = self.certain_type(source.view, source.ast)?;
                    if !source.is_item {
                        return Some(ty);
                    }
                    let element = self.types.element_of(&ty.ty?)?;
                    return Some(self.types.of(element));
                }
                self.certain_property(v, ast)
            }
            Ast::SafePropertyRead(..) => self.certain_property(v, ast),
            Ast::Call(receiver, _) => {
                if let Some(m) = self.certain_member(v, receiver).filter(|m| m.is_method) {
                    return m.ty;
                }
                let result = self.certain_type(v, receiver)?.call_result?;
                Some(self.types.of(result))
            }
            Ast::KeyedRead(p) => {
                let ty = self.certain_type(v, &p.0)?.ty?;
                Some(self.types.of(self.types.entry_of(&ty)?))
            }
            _ => None,
        }
    }

    fn certain_property(&self, v: ViewId, ast: &Ast) -> Option<CertainType> {
        self.certain_member(v, ast).filter(|m| !m.is_method)?.ty
    }

    fn certain_member(&self, v: ViewId, ast: &Ast) -> Option<CertainMember> {
        let (Ast::PropertyRead(receiver, name) | Ast::SafePropertyRead(receiver, name)) =
            ast.unwrapped()
        else {
            return None;
        };
        let class = &self.meta.class.class;
        match receiver.ast {
            Ast::ImplicitReceiver if self.local_named(v, name).is_some() => None,
            Ast::ImplicitReceiver | Ast::ThisReceiver => {
                self.types.member(&class.unit, class, name)
            }
            _ => {
                let ty = self.certain_type(v, receiver)?.ty?;
                let (unit, class) = self.types.class_of(&ty)?;
                self.types.member(&unit, &class, name)
            }
        }
    }

    /// The template variable that a view sees under a name.
    fn local_named(&self, v: ViewId, name: &str) -> Option<usize> {
        self.chain(v)
            .find_map(|v| self.views[v].locals.get(name).copied())
    }

    /// Reports the read or the write of a member that the type of its receiver
    /// does not have (TypeScript's error 2339).
    fn check_member(&mut self, v: ViewId, read: &Ast, name: &Name, is_root: bool) {
        if name.is_empty()
            || name.starts_with('_')
            || !self.checked.insert(std::ptr::from_ref(read))
        {
            return;
        }
        let (Ast::PropertyRead(receiver, _) | Ast::SafePropertyRead(receiver, _)) = read else {
            return;
        };
        let class = &self.meta.class.class;
        let (unit, class, type_name) =
            if matches!(receiver.ast, Ast::ImplicitReceiver | Ast::ThisReceiver) {
                let name = self.meta.name().to_string();
                (Arc::clone(&class.unit), class.clone(), name)
            } else {
                let Some(ty) = self.certain_type(v, receiver).and_then(|t| t.ty) else {
                    return;
                };
                let Some((unit, class)) = self.types.class_of(&ty) else {
                    return;
                };
                (unit, class, displayed_type(&ty).to_string())
            };
        let library = &self.meta.class.library;
        if !self.types.is_missing(library, &unit, &class, name)
            || !is_root && self.has_guarded_types(v)
        {
            return;
        }
        self.coded_error(name.at, "NGX2339", missing_member_message(name, &type_name));
    }

    /// Whether the guard of a directive gives another type to some reads of a
    /// view.
    fn has_guarded_types(&self, v: ViewId) -> bool {
        let mut narrowings = self
            .chain(v)
            .flat_map(|v| self.views[v].narrowings.values());
        narrowings.any(|n| matches!(n, Narrowing::Guard { .. }))
    }

    /// The value of a two-way binding and the code that shows its type.
    fn two_way_value(&mut self, v: ViewId, ast: &Expr, injector: &str) -> (String, Option<String>) {
        let code = self.value(v, ast, injector);
        let typed = match self.two_way_target(v, ast) {
            TwoWayTarget::Signal => format!("{code}()"),
            TwoWayTarget::Plain => code,
            TwoWayTarget::Local => format!("ngx.twoWayLocal({code})"),
            TwoWayTarget::Unknown => {
                let program = &self.compiler.program;
                let member = self.member_type(v, ast).filter(|m| !m.is_method);
                match member.and_then(|m| m.ty).filter(|t| !is_alias(program, t)) {
                    Some(t) if t.is_writable_signal() && !t.is_nullable() => format!("{code}()"),
                    Some(t) if !t.is_signal() && !matches!(t.name(), "dynamic" | "Object") => code,
                    _ => return (format!("ngx.twoWayValue({code})"), None),
                }
            }
        };
        (typed.clone(), Some(typed))
    }

    /// The input and the output of a two-way binding must belong to the same
    /// directive.
    fn check_split_two_way(
        &mut self,
        node: Target<'_>,
        e: &BoundEvent,
        host: &Host,
        outputs: &[DirectiveId],
    ) {
        let name = e.name.strip_suffix("Change").unwrap_or(&e.name);
        let inputs: Vec<DirectiveId> = host
            .all()
            .filter(|d| self.directive(*d).meta.input_by_binding(name).is_some())
            .collect();
        if inputs.iter().any(|d| outputs.contains(d)) {
            return;
        }
        let describe = |d: DirectiveId| {
            let m = &self.directive(d).meta;
            let kind = if m.is_component() {
                "component"
            } else {
                "directive"
            };
            format!("the '{}' {kind}", m.name())
        };
        let Some(input) = inputs.first().map(|d| describe(*d)) else {
            return;
        };
        let output = match (outputs.first(), node) {
            (Some(d), _) => describe(*d),
            (None, Target::Element(n)) => format!("the '{}' element", n.name),
            (None, Target::Template(_)) => return,
        };
        let message = format!(
            "The property and event halves of the two-way binding '{name}' are not bound to the same \
             target: the property half is bound to {input}, the event half to {output}. \
             Find more at https://angular.dev/guide/templates/two-way-binding"
        );
        self.error(e.offset, message);
    }

    /// Reports an event that looks like a misspelled output, when the project
    /// asks for it.
    fn check_unclaimed_event(&mut self, node: Target<'_>, e: &BoundEvent, host: &Host) {
        let schemas = self.schemas();
        let Target::Element(n) = node else { return };
        let is_candidate = e.name.starts_with(|c: char| c.is_ascii_alphabetic())
            && is_identifier(&e.name)
            && e.name.contains(|c: char| c.is_ascii_uppercase());
        if !self.checks().strict_unclaimed_event_names
            || self.meta.is_compat
            || schemas.no_errors
            || schemas.custom_elements && host.component.is_none()
            || e.kind != EventKind::Regular
            || host.all.is_empty()
            || !is_candidate
            || schema::is_known_event(&e.name)
        {
            return;
        }
        let message = format!(
            "Event '{0}' is not emitted by any directive applied to '{1}' and it isn't a known native DOM event.\
             \n1. If '{0}' is an output of a directive, make sure the directive is applied to the element and check the \
             output's name for typos.\
             \n2. If you're listening to a custom event dispatched by a descendant element, dash-separated event names \
             (e.g. 'my-event') are exempt from this check.\
             \n3. To disable this check entirely, set 'strictUnclaimedEventNames' to false or remove it from ngx.json.",
            e.name, n.name
        );
        self.error(e.offset, message);
    }

    /// Listens to the DOM event with the name of the output that a binding of an
    /// element subscribes to. The handler gets only what the output can give: it
    /// skips the DOM events whose type the output does not have.
    fn shadowed_event(
        &mut self,
        v: ViewId,
        e: &BoundEvent,
        source: &str,
        output: &OutputMeta,
        native: &str,
        injector: &str,
    ) {
        if self.meta.is_compat || e.kind != EventKind::Regular || !schema::is_known_event(&e.name) {
            return;
        }
        let name = dart_string(&e.name);
        let handler = self.dom_handler(v, e, injector);
        let uses_event = handler
            .strip_prefix("($event)")
            .is_some_and(|body| body.contains("$event"));
        self.create(
            v,
            if !uses_event {
                format!("listen({native}, {name}, {handler});")
            } else if output.kind == OutputKind::Unknown {
                format!("{source}.ngxOutput.listenAs(this, {native}, {name}, {handler});")
            } else if output.kind == OutputKind::Stream {
                format!("listenAsStream({source}, {native}, {name}, {handler});")
            } else {
                format!("listenAsOutput({source}, {native}, {name}, {handler});")
            },
        );
    }

    fn outputs(
        &mut self,
        v: ViewId,
        node: Target<'_>,
        outputs: &'a [BoundEvent],
        host: &Host,
        native: &str,
        injector: &str,
    ) {
        let injector = host.injector.as_deref().unwrap_or(injector);
        for e in outputs {
            match e.kind {
                EventKind::LegacyAnimation => {
                    let body = self.handler_body(v, e, injector, false);
                    let name = dart_string(&format!(
                        "@{}.{}",
                        e.name,
                        e.target.as_deref().unwrap_or("")
                    ));
                    self.create(
                        v,
                        format!("ngx.listenLegacyAnimation(this, r, {native}, {name}, ($event) {{{body}}});"),
                    );
                    continue;
                }
                EventKind::Animation => continue,
                EventKind::Regular | EventKind::TwoWay => {}
            }
            let name = dart_string(&e.name);
            let consumers: Vec<DirectiveId> = host
                .all()
                .filter(|_| e.target.is_none())
                .filter(|d| self.directive(*d).meta.output_by_binding(&e.name).is_some())
                .collect();
            if e.kind == EventKind::TwoWay && !self.meta.is_compat {
                self.check_split_two_way(node, e, host, &consumers);
            }
            for (i, d) in consumers.iter().copied().enumerate() {
                let Some(output) = self.directive(d).meta.output_by_binding(&e.name) else {
                    continue;
                };
                let source = format!("{}.{}", host.instance(d), output.class_property_name);
                if i == 0 && !is_container(node, native_tag(node)) {
                    self.shadowed_event(v, e, &source, output, native, injector);
                }
                let body = self.handler_body(v, e, injector, false);
                if output.kind == OutputKind::Stream {
                    let sub = self.next(v, "sub");
                    self.create(
                        v,
                        format!(
                            "final {sub} = {source}.listen(outputListener({native}, {name}, ($event) {{{body}}}));"
                        ),
                    );
                    self.create(v, format!("addCleanup(() {{ {sub}.cancel(); }});"));
                } else if output.kind == OutputKind::Unknown {
                    let line = format!(
                        "{source}.ngxOutput.listen(this, {native}, {name}, ($event) {{{body}}});"
                    );
                    self.create(v, line);
                } else {
                    self.create(
                        v,
                        format!("listenOutput({source}, {native}, {name}, ($event) {{{body}}});"),
                    );
                }
            }
            if !consumers.is_empty() {
                continue;
            }
            if e.target.is_none() {
                self.check_unclaimed_event(node, e, host);
            }
            let target = e
                .target
                .as_deref()
                .map_or_else(|| native.to_string(), dart_string);
            let handler = self.dom_handler(v, e, injector);
            let name = dart_string(&members::event_name(self.meta, &e.name));
            self.create(v, format!("listen({target}, {name}, {handler});"));
        }
    }

    /// The handler of a DOM event: a function that returns the value of a single
    /// expression. AngularDart ignores what the handlers return.
    fn dom_handler(&mut self, v: ViewId, e: &BoundEvent, injector: &str) -> String {
        let handler = e.handler.unparenthesized();
        if self.meta.is_compat
            || e.kind == EventKind::TwoWay
            || matches!(handler.ast, Ast::Chain(_) | Ast::Empty)
        {
            return format!("($event) {{{}}}", self.handler_body(v, e, injector, true));
        }
        let (event, class) = self.event_variable(e, true);
        let mut scope = self.view_scope(v, injector);
        let code = Translator::new(&mut scope, Some(event))
            .with_event_class(class)
            .action(handler);
        format!("($event) => {}", self.spanned_event(code, e))
    }

    /// What `$event` stands for in a handler, and the class of `package:web` that
    /// its members are read from.
    fn event_variable(&self, e: &BoundEvent, is_dom: bool) -> (&'static str, Option<&'static str>) {
        match (self.meta.is_compat, is_dom) {
            (false, _) => ("$event", None),
            (true, true) => {
                let class =
                    members::uses_package_web(self.meta).then(|| members::web_event_class(&e.name));
                (COMPAT_DOM_EVENT, class)
            }
            (true, false) => ("ngx.typedValue($event)", None),
        }
    }

    /// The call of a method that an AngularDart template only names.
    fn tear_off(
        &mut self,
        v: ViewId,
        e: &BoundEvent,
        injector: &str,
        is_dom: bool,
    ) -> Option<String> {
        if !self.meta.is_compat || e.kind == EventKind::TwoWay {
            return None;
        }
        let handler = e.handler.unparenthesized();
        let name = handler.implicit_name()?;
        let method = self.meta.instance_methods.iter().find(|m| m.name == name)?;
        if self.lookup(v, name).is_some() {
            return None;
        }
        let (event, _) = self.event_variable(e, is_dom);
        let argument = match &method.event_type {
            _ if !method.takes_event => String::new(),
            Some(t) if t != "dynamic" => format!("{event} as {t}"),
            _ => event.to_string(),
        };
        let code = Translator::new(&mut self.view_scope(v, injector), Some(event)).action(handler);
        Some(format!("{code}({argument})"))
    }

    /// The body of a listener, marked with the event binding (`_handlerBody`).
    fn handler_body(&mut self, v: ViewId, e: &BoundEvent, injector: &str, is_dom: bool) -> String {
        let code = self.handler_code(v, e, injector, is_dom);
        self.spanned_event(code, e)
    }

    fn handler_code(&mut self, v: ViewId, e: &BoundEvent, injector: &str, is_dom: bool) -> String {
        if let Some(call) = self.tear_off(v, e, injector, is_dom) {
            return format!(" {call}; ");
        }
        let (event, class) = self.event_variable(e, is_dom);
        if e.kind == EventKind::TwoWay {
            let code = Translator::new(&mut self.view_scope(v, injector), Some(event))
                .action_source(&e.handler);
            return match self.two_way_target(v, &e.handler) {
                TwoWayTarget::Signal => format!(" {code}.set(ngx.typedValue($event)); "),
                TwoWayTarget::Plain => format!(" {code} = ngx.typedValue($event); "),
                TwoWayTarget::Local => format!(" ngx.twoWayLocalSet({code}, $event); "),
                // A property without a setter can only hold a writable signal, which
                // the type of the parameter checks.
                TwoWayTarget::Unknown => match self.member_type(v, &e.handler) {
                    Some(m)
                        if m.ty
                            .as_ref()
                            .is_some_and(|t| t.is_writable_signal() && !t.is_nullable()) =>
                    {
                        format!(" {code}.set(ngx.typedValue($event)); ")
                    }
                    Some(m) if m.is_read_only => {
                        format!(" ngx.twoWayLocalSet({code}, $event); ")
                    }
                    _ => format!(
                        " if (!ngx.twoWaySet({code}, $event)) {{ {code} = ngx.typedValue($event); }} "
                    ),
                },
            };
        }
        let mut scope = self.view_scope(v, injector);
        format!(
            " {} ",
            Translator::new(&mut scope, Some(event))
                .with_event_class(class)
                .statements(&e.handler)
                .join(" ")
        )
    }

    /// Renders the content of a component into its slots.
    #[allow(clippy::too_many_arguments)]
    fn project_content(
        &mut self,
        v: ViewId,
        children: &'a [Node],
        component: DirectiveId,
        host: &Host,
        native: &str,
        injector: &str,
        message: Option<&Parent>,
    ) -> Option<String> {
        let meta = &self.directive(component).meta;
        let selectors = match self
            .compiler
            .templates
            .content_selectors(&self.compiler.program.packages, meta)
        {
            Ok(s) => s,
            Err(p) => {
                self.problems.push(p);
                return None;
            }
        };
        let shadow = meta
            .component
            .as_ref()
            .is_some_and(|c| c.encapsulation.is_shadow());
        let matchers: Vec<Vec<CssSelector>> = selectors
            .iter()
            .map(|s| {
                if s == "*" {
                    Vec::new()
                } else {
                    CssSelector::parse_dialect(s, meta.is_compat).unwrap_or_default()
                }
            })
            .collect();
        let mut projection = Projection {
            matchers,
            wildcard: selectors.iter().rposition(|s| s == "*"),
            slots: Vec::new(),
            shadow: shadow.then(|| native.to_string()),
            keeps_blanks: self.keeps_blanks(),
            is_compat: self.meta.is_compat,
        };
        let render = format!("{}.renderView(", host.component_field);
        let routed = format!(" ngx.insertProjectable(nr, {native}, item);");
        let routed = if shadow { routed.as_str() } else { "" };
        if selectors.is_empty() {
            if let Some(m) = message {
                self.nodes(v, children, m, injector);
                self.after_message(m, format!("{render});"));
                return Some(format!(
                    "(Object item, int ph) {{{routed}{}}}",
                    if shadow { " " } else { "" }
                ));
            }
            self.nodes(v, children, &projection.place(None), injector);
            self.create(v, format!("{render});"));
            return None;
        }
        for _ in &selectors {
            let s = self.next(v, "s");
            self.create(v, format!("final {s} = <Object>[];"));
            projection.slots.push(s);
        }
        let projection = Rc::new(projection);
        let slots = projection.slots.join(", ");
        if let Some(m) = message {
            self.nodes(v, children, m, injector);
            self.after_message(m, format!("{render}[{slots}]);"));
            let children: Vec<(&Node, Option<usize>)> = children
                .iter()
                .map(|c| (c, projection.slot_of(c)))
                .collect();
            let text_slot = projection.slot_of_selector(Some(tagless_selector()));
            return Some(self.message_route(
                m,
                &children,
                &|child| projection.slots_of(child),
                &projection.slots,
                text_slot,
                routed,
            ));
        }
        for child in children {
            self.node(v, child, &projection.parent_for(child), injector);
        }
        self.create(v, format!("{render}[{slots}]);"));
        None
    }

    fn content(&mut self, v: ViewId, n: &'a Content, parent: &Parent, injector: &str) {
        let depth = self.views[v].depth;
        let component = if depth == 0 {
            "this".to_string()
        } else {
            vec!["declaration"; depth].join(".")
        };
        if !n.references.is_empty() {
            self.content_references(v, n, &component);
        }
        if self.message_content(v, n, parent, self.node, &component) {
            return;
        }
        let project = parent.project(&component, n.slot);
        if n.children.iter().all(Node::is_blank) {
            if project != "false" {
                self.create(v, format!("{project};"));
            }
            return;
        }
        let view = self.new_view(v, "Fallback", ViewKind::Embedded, injector);
        self.build(view, &n.children, &Parent::Root);
        let has = self.next(v, "p");
        self.create(v, format!("final {has} = {project};"));
        let anchor = self.comment_anchor(v);
        self.append(v, parent, &anchor);
        let c = self.next(v, "_c");
        self.field(v, format!("late final ngx.ConditionalContainer {c};"));
        let factory = self.next(v, "_fb");
        self.conditional_container(v, &c, &anchor, &factory, &[]);
        self.branch_factory(v, factory, vec![view]);
        self.create(v, format!("if (!{has}) {c}.branch(0);"));
        self.query_views(v, &c, "views", vec![view]);
    }

    /// The references to an `<ng-content>` of an AngularDart template and the view
    /// queries that find it, by a reference or by `NgContentRef`. Without
    /// references no query finds it.
    fn content_references(&mut self, v: ViewId, n: &'a Content, component: &str) {
        let content = self.next(v, "_nc");
        let slot = n.slot;
        self.field(
            v,
            format!(
                "late final ngxc.NgContentRef {content} = ngxc.NgContentRef({component}, {slot});"
            ),
        );
        for r in &n.references {
            let field = self.views[v].references[&std::ptr::from_ref(r)].clone();
            if !r.value.is_empty() {
                let message = format!("No directive found with exportAs '{}'.", r.value);
                self.error(r.offset, message);
                self.field(v, format!("late final Object? {field} = null;"));
                continue;
            }
            self.field(
                v,
                format!("late final ngxc.NgContentRef {field} = {content};"),
            );
        }
        let is_named = |name: &String| n.references.iter().any(|r| r.name == *name);
        let found: Vec<(usize, Vec<String>)> = self
            .visible_queries(false)
            .into_iter()
            .filter(|q| {
                let q = &self.queries[*q];
                let reads = q.read_name.as_deref().is_none_or(|r| r == "NgContentRef");
                reads
                    && match &q.references {
                        Some(names) => names.iter().any(is_named),
                        None => q.type_name.as_deref() == Some("NgContentRef"),
                    }
            })
            .map(|q| (q, vec![content.clone()]))
            .collect();
        if !found.is_empty() {
            self.views[v].query_entries.push(QueryEntry::Match(found));
        }
    }

    /// `anchors` are those of the branches in a message.
    fn conditional_container(
        &mut self,
        v: ViewId,
        field: &str,
        anchor: &str,
        factory: &str,
        anchors: &[String],
    ) {
        let arguments = &self.type_arguments;
        let anchors = anchor_list(anchors);
        let line = format!(
            "addContainer({field} = ngx.ConditionalContainer(this, {anchor}, {factory}{arguments}{anchors}));"
        );
        self.create(v, line);
    }

    fn branch_factory(&mut self, v: ViewId, name: String, views: Vec<ViewId>) {
        for b in &views {
            self.views[*b].in_factory = true;
        }
        self.views[v].factories.push((name, views));
    }

    fn query_views(&mut self, v: ViewId, container: &str, member: &str, views: Vec<ViewId>) {
        let container_views = format!("{container}.{member}");
        self.views[v].query_entries.push(QueryEntry::Views {
            views,
            container: container.to_string(),
            container_views,
        });
    }

    fn template(&mut self, v: ViewId, n: &'a Template, parent: &Parent, injector: &str) {
        let inline = n.tag_name.as_deref().is_some_and(|t| t != "ng-template");
        let mut selected = self.match_directives(Target::Template(n));
        if selected
            .iter()
            .any(|d| self.directive(*d).meta.is_component())
        {
            self.error(n.offset, "Components cannot be used on <ng-template>");
            selected.retain(|d| !self.directive(*d).meta.is_component());
        }
        let directives = self.with_host_directives(n.offset, None, &selected);
        let node = self.node;
        let anchor = self.comment_anchor(v);
        let placeholder = is_placeholder(parent, n.i18n.as_ref());
        if !placeholder {
            self.append(v, parent, &anchor);
        }
        let view = self.new_view(v, "Template", ViewKind::Template, "injector");
        let has_directives = !directives.others.is_empty();
        let needs_ref = has_directives
            || !n.references.is_empty()
            || self.visible_queries(has_directives).iter().any(|q| {
                !self
                    .query_matches(*q, Target::Template(n), &directives.others)
                    .is_empty()
            });
        let template_ref = needs_ref.then(|| {
            let t = self.next(v, "_tpl");
            self.field(v, format!("late final ngx.TemplateRef<Object?> {t};"));
            t
        });
        let (attributes, inputs) = if inline {
            (&n.template_attributes, &n.template_inputs)
        } else {
            (&n.attributes, &n.inputs)
        };
        let host = self.instantiate(
            v,
            NodeInfo {
                native: &anchor,
                directives,
                injector,
                attributes,
                inputs,
                references: &n.references,
                has_container: true,
                is_template: true,
            },
            |c, node_injector| {
                let Some(t) = &template_ref else { return };
                let line = format!(
                    "{t} = ngx.TemplateRef<Object?>(this, (c) => {}(this, c), elementRef: ngx.ElementRef({anchor}), \
                     injector: {});",
                    c.type_name(view),
                    node_injector.unwrap_or(injector)
                );
                c.create(v, line);
                if let Some(i) = node_injector {
                    c.create(v, format!("{i}.templateRef = {t};"));
                    if has_directives {
                        c.create(v, format!("{t}.declarationContainer = {i}.viewContainer;"));
                    }
                }
            },
        );
        let content_injector = host.injector.as_deref().unwrap_or(injector);
        if content_injector != "injector" {
            self.views[view].injector = Some(content_injector.to_string());
        }
        self.template_variables(view, n, &host);
        self.template_guards(v, view, &host, inputs, injector);
        self.references(
            v,
            &n.references,
            &host,
            &ReferenceTarget::Template {
                template: template_ref.as_deref(),
                anchor: &anchor,
            },
        );
        let target = Target::Template(n);
        self.check_host(target, n.offset, &host);
        self.static_inputs(v, attributes, &host);
        self.inputs(v, target, inputs, attributes, &host, &anchor, "ng-template");
        if !inline {
            self.outputs(v, target, &n.outputs, &host, &anchor, injector);
        }
        self.pre_order_hooks(v, &host);
        let active = self.enter_query_node(
            v,
            Target::Template(n),
            &host,
            &anchor,
            injector,
            template_ref.as_deref(),
            true,
        );
        let plain = n
            .tag_name
            .as_deref()
            .is_some_and(|t| split_ns_name(t).1 == "ng-template");
        match &n.i18n {
            meta if placeholder => {
                let meta = meta.as_ref();
                self.build_in_message(
                    v,
                    view,
                    &n.children,
                    parent,
                    node,
                    meta,
                    Some(&anchor),
                    !plain,
                );
            }
            Some(meta @ Meta::Message(_)) if plain => self.build_message(view, &n.children, meta),
            _ => self.build(view, &n.children, &Parent::Root),
        }
        self.leave_query_node(active);
        self.record_destroy(v, &host);
        if let Some(t) = template_ref {
            self.query_views(v, &t, "attachedViews", vec![view]);
        }
    }

    fn template_variables(&mut self, view: ViewId, n: &Template, host: &Host) {
        let guarded = host
            .directives
            .iter()
            .find(|d| self.directive(**d).meta.context_guard.is_some())
            .copied();
        for (i, x) in n.variables.iter().enumerate() {
            if n.variables[..i].iter().any(|y| y.name == x.name) && !self.meta.is_compat {
                let message = format!(
                    "Cannot redeclare variable '{}' as it was previously declared elsewhere for the same template.",
                    x.name
                );
                self.error(n.offset, message);
                continue;
            }
            let name = if x.value.is_empty() {
                "$implicit"
            } else {
                &x.value
            };
            let field = format!("v${}", x.name);
            let is_member = is_identifier(name);
            if let Some(d) = guarded.filter(|_| is_member) {
                let entry = self.directive(d);
                let non_null = entry.meta.context_guard.iter().flatten().any(|m| m == name);
                let before = format!(
                    "{}.ngTemplateContextGuard(\0declaration.{}, \0context)",
                    entry.class_ref(),
                    { host.instance(d) }
                );
                let after = format!(".{name}{}", if non_null { "!" } else { "" });
                let local = self.set_local(view, &x.name, field, Vec::new());
                self.locals[local].guard = Some((before, after));
                self.locals[local].site = host.site(d);
                continue;
            }
            let read = if is_member {
                format!("(dynamic c) => c.{name}")
            } else {
                "(dynamic c) => null".into()
            };
            self.views[view].members.push(format!(
                "dynamic get {field} => ngx.contextRead(context, {}, {read});",
                dart_string(name)
            ));
            self.set_local(view, &x.name, field, Vec::new());
        }
    }

    fn template_guards(
        &mut self,
        v: ViewId,
        view: ViewId,
        host: &Host,
        inputs: &[BoundAttribute],
        injector: &str,
    ) {
        for d in &host.directives {
            let entry = self.directive(*d);
            for (input, kind) in &entry.meta.template_guards {
                let Some(bound) = inputs
                    .iter()
                    .find(|b| b.name == *input && is_input_binding(b))
                else {
                    continue;
                };
                let mut scope = self.view_scope(v, injector);
                let mut translator = Translator::new(&mut scope, None);
                match kind {
                    TemplateGuardKind::Binding => {
                        for key in translator.when_truthy(&bound.value) {
                            self.views[view].narrowings.insert(key, Narrowing::NonNull);
                        }
                    }
                    TemplateGuardKind::Invocation => {
                        if let Some(key) = translator.path_key(&bound.value) {
                            let guard = format!("{}.ngTemplateGuard_{input}", entry.class_ref());
                            let narrowing = Narrowing::Guard {
                                guard,
                                owner: v,
                                field: host.instance(*d),
                            };
                            self.views[view].narrowings.insert(key, narrowing);
                        }
                    }
                }
            }
        }
    }

    fn if_block(&mut self, v: ViewId, branches: &'a [IfBranch], parent: &Parent, injector: &str) {
        let metas: Vec<Option<&Meta>> = branches.iter().map(|b| b.i18n.as_ref()).collect();
        let anchors = self.branch_anchors(v, parent, &metas);
        let anchor = anchors
            .first()
            .cloned()
            .unwrap_or_else(|| self.anchor(v, parent));
        let c = self.next(v, "_c");
        let factory = self.next(v, "_if");
        self.field(v, format!("late final ngx.ConditionalContainer {c};"));
        self.conditional_container(v, &c, &anchor, &factory, &anchors);
        let b = self.next(v, "b");
        self.update(v, format!("final int {b};"));
        let mut views = Vec::new();
        let mut has_else = false;
        let mut falsy: Vec<String> = Vec::new();
        for (i, branch) in branches.iter().enumerate() {
            let view = self.new_view(v, "If", ViewKind::Embedded, injector);
            views.push(view);
            let mut keys = falsy.clone();
            if let Some(e) = &branch.expression {
                let mut scope = self.view_scope(v, injector);
                let mut translator = Translator::new(&mut scope, None);
                keys.extend(translator.when_truthy(e));
                falsy.extend(translator.when_falsy(e));
            }
            for key in keys {
                self.views[view].narrowings.insert(key, Narrowing::NonNull);
            }
            let otherwise = if i == 0 { "" } else { "else " };
            match &branch.expression {
                None => {
                    has_else = true;
                    self.update_block(v, otherwise.trim_end(), &format!("{b} = {i};"));
                }
                Some(e) => {
                    let condition = if let Some(alias) = &branch.alias {
                        let f = self.next(v, "_ifv");
                        let (code, uses) = self.record_locals(|c| c.value(v, e, injector));
                        self.field(v, format!("late var {f} = {code};"));
                        self.field(view, format!("late var v${alias} = declaration.{f}!;"));
                        self.views[view]
                            .update_prologue
                            .push(format!("v${alias} = declaration.{f}!;"));
                        let local = self.set_local(view, alias, format!("v${alias}"), uses);
                        self.locals[local].source = Some(Source {
                            ast: e,
                            view: v,
                            is_item: false,
                        });
                        format!("ngx.truthy({f} = {code})")
                    } else {
                        self.condition(v, e, injector)
                    };
                    self.update_block(
                        v,
                        &format!("{otherwise}if ({condition})"),
                        &format!("{b} = {i};"),
                    );
                }
            }
            let anchor = anchors.get(i).map(String::as_str);
            self.build_in_message(
                v,
                view,
                &branch.children,
                parent,
                node_key(branch),
                metas[i],
                anchor,
                false,
            );
        }
        if !has_else {
            self.update_block(v, "else", &format!("{b} = -1;"));
        }
        self.update(v, format!("{c}.branch({b});"));
        self.branch_factory(v, factory, views.clone());
        self.query_views(v, &c, "views", views);
    }

    /// The paths of the scope of `v` that `find` knows not to be null.
    fn narrowing(
        &mut self,
        v: ViewId,
        injector: &str,
        find: impl FnOnce(&mut Translator<'_, ViewScope<'_, 'a>>) -> Vec<String>,
    ) -> Vec<String> {
        let mut scope = self.view_scope(v, injector);
        find(&mut Translator::new(&mut scope, None))
    }

    fn switch_block(
        &mut self,
        v: ViewId,
        expression: &Expr,
        groups: &'a [SwitchGroup],
        parent: &Parent,
        injector: &str,
    ) {
        let metas: Vec<Option<&Meta>> = groups.iter().map(|g| g.i18n.as_ref()).collect();
        let anchors = self.branch_anchors(v, parent, &metas);
        let anchor = anchors
            .first()
            .cloned()
            .unwrap_or_else(|| self.anchor(v, parent));
        let c = self.next(v, "_c");
        let factory = self.next(v, "_sw");
        self.field(v, format!("late final ngx.ConditionalContainer {c};"));
        self.conditional_container(v, &c, &anchor, &factory, &anchors);
        let value = self.next(v, "sw");
        let code = self.value(v, expression, injector);
        self.update(v, format!("final {value} = {code};"));
        let b = self.next(v, "b");
        self.update(v, format!("final int {b};"));
        let mut views = Vec::new();
        let mut default = "-1".to_string();
        let mut first = true;
        // As in a `switch`, a case is narrowed by the expression being equal to one
        // of its values and different from the preceding ones, and `@default` by it
        // being different from all of them.
        let mut all_different = Vec::new();
        for e in groups.iter().flat_map(|g| g.cases.iter().flatten()) {
            all_different.extend(self.narrowing(v, injector, |t| t.when_different(expression, e)));
        }
        let mut different: Vec<String> = Vec::new();
        for (i, g) in groups.iter().enumerate() {
            let view = self.new_view(v, "Case", ViewKind::Embedded, injector);
            views.push(view);
            let mut narrowed: Option<Vec<String>> = None;
            for case in &g.cases {
                let keys = match case {
                    None => all_different.clone(),
                    Some(e) => {
                        let mut keys = different.clone();
                        keys.extend(self.narrowing(v, injector, |t| t.when_equal(expression, e)));
                        keys
                    }
                };
                narrowed = Some(match narrowed {
                    None => keys,
                    Some(previous) => previous.into_iter().filter(|k| keys.contains(k)).collect(),
                });
                if let Some(e) = case {
                    let keys = self.narrowing(v, injector, |t| t.when_different(expression, e));
                    different.extend(keys);
                }
            }
            for key in narrowed.into_iter().flatten() {
                self.views[view].narrowings.insert(key, Narrowing::NonNull);
            }
            let mut conditions = Vec::new();
            for case in &g.cases {
                match case {
                    None => default = i.to_string(),
                    Some(e) => {
                        conditions.push(format!("{value} == {}", self.value(v, e, injector)))
                    }
                }
            }
            if !conditions.is_empty() {
                let otherwise = if first { "" } else { "else " };
                self.update_block(
                    v,
                    &format!("{otherwise}if ({})", conditions.join(" || ")),
                    &format!("{b} = {i};"),
                );
                first = false;
            }
            let anchor = anchors.get(i).map(String::as_str);
            let node = node_key(g);
            self.build_in_message(v, view, &g.children, parent, node, metas[i], anchor, false);
        }
        if first {
            self.update(v, format!("{b} = {default};"));
        } else {
            self.update_block(v, "else", &format!("{b} = {default};"));
        }
        self.update(v, format!("{c}.branch({b});"));
        self.branch_factory(v, factory, views.clone());
        self.query_views(v, &c, "views", views);
    }

    fn for_block(&mut self, v: ViewId, n: &'a ForLoop, parent: &Parent, injector: &str) {
        let node = self.node;
        let placeholder = self.block_anchor(v, parent, n.i18n.as_ref());
        let anchor = placeholder
            .clone()
            .unwrap_or_else(|| self.anchor(v, parent));
        let cast = self.next(v, "_forcast");
        let (source, uses) = self.record_locals(|c| c.value(v, &n.expression, injector));
        self.field(
            v,
            format!("late final {cast} = ngx.caster(() => {source});"),
        );
        let c = self.next(v, "_c");
        self.field(v, format!("late final ngx.RepeaterContainer<Object?> {c};"));
        let view = self.new_view(v, "For", ViewKind::ForItem, injector);
        let item = format!("v${}", n.item);
        self.field(
            view,
            format!("late var {item} = declaration.{cast}($implicit);"),
        );
        self.views[view]
            .implicit_changed
            .push(format!("{item} = declaration.{cast}($implicit);"));
        let local = self.set_local(view, &n.item, item, uses);
        self.locals[local].source = Some(Source {
            ast: &n.expression,
            view: v,
            is_item: true,
        });
        for (name, member) in LOOP_CONTEXT {
            self.set_local(view, name, member.to_string(), Vec::new());
        }
        for x in &n.context {
            if let Some((_, member)) = LOOP_CONTEXT.iter().find(|(k, _)| *k == x.value) {
                self.set_local(view, &x.name, (*member).to_string(), Vec::new());
            }
        }
        let track = self.track_function(v, n, &cast, injector);
        let mut empty_arguments = String::new();
        let mut empty = None;
        if let Some(children) = &n.empty {
            let meta = n.empty_i18n.as_ref();
            let empty_placeholder = self.block_anchor(v, parent, meta);
            let place = match parent {
                Parent::Branches(branches) => &branches[1],
                parent => parent,
            };
            let empty_anchor = empty_placeholder
                .clone()
                .unwrap_or_else(|| self.anchor(v, place));
            let container = self.next(v, "_ce");
            let factory = self.next(v, "_empty");
            let empty_view = self.new_view(v, "Empty", ViewKind::Embedded, injector);
            self.field(
                v,
                format!("late final ngx.ConditionalContainer {container};"),
            );
            self.conditional_container(v, &container, &empty_anchor, &factory, &[]);
            empty_arguments = format!(
                ", emptyContainer: {container}, createEmpty: {factory}{}",
                self.type_arguments
            );
            self.branch_factory(v, factory, vec![empty_view]);
            let anchor = empty_placeholder.as_deref();
            let node = node_key(children);
            self.build_in_message(v, empty_view, children, parent, node, meta, anchor, false);
            empty = Some((container, empty_view));
        }
        let factory = self.next(v, "_for");
        let member = format!(
            "@pragma('dart2js:as:trust')\n  static ngx.ForView<ngx.View, Object?> {factory}{}(ngx.View host, \
             Object? item, int i, int n) => {}(host as {}, item, i, n);",
            self.type_parameters,
            self.type_name(view),
            self.type_name(v)
        );
        self.views[v].members.push(member);
        let line = format!(
            "addContainer({c} = ngx.RepeaterContainer<Object?>(this, {anchor}, {track}, \
             {factory}{}{empty_arguments}));",
            self.type_arguments
        );
        self.create(v, line);
        self.update(v, format!("{c}.update({source});"));
        let meta = n.i18n.as_ref();
        self.build_in_message(
            v,
            view,
            &n.children,
            parent,
            node,
            meta,
            placeholder.as_deref(),
            false,
        );
        self.query_views(v, &c, "views", vec![view]);
        if let Some((container, view)) = empty {
            self.query_views(v, &container, "views", vec![view]);
        }
    }

    fn track_function(&mut self, v: ViewId, n: &ForLoop, cast: &str, injector: &str) -> String {
        let index_names = || {
            n.context
                .iter()
                .filter(|x| x.value == "$index")
                .map(|x| x.name.as_str())
        };
        if let Ast::PropertyRead(r, name) = n.track.unwrapped()
            && matches!(r.ast, Ast::ImplicitReceiver)
        {
            if name.text == n.item {
                return "ngx.trackByItem".to_string();
            }
            if name == "$index" || index_names().any(|x| name == x) {
                return "ngx.trackByIndex".to_string();
            }
        }
        let mut names = vec![
            (n.item.clone(), format!("{cast}($$item)")),
            ("$index".to_string(), "$$i".to_string()),
        ];
        names.extend(index_names().map(|x| (x.to_string(), "$$i".to_string())));
        let mut forbidden = Vec::new();
        declared_names(&n.children, &mut forbidden);
        let others = n.context.iter().filter(|x| x.value != "$index");
        forbidden.extend(others.map(|x| x.name.clone()));
        let mut allowed = vec![n.item.as_str()];
        for (name, _) in LOOP_CONTEXT {
            if name == "$index" {
                allowed.push(name);
            } else {
                forbidden.push(name.to_string());
            }
        }
        allowed.extend(index_names().filter(|x| *x != "$index"));
        let allowed: Vec<String> = allowed.iter().map(|n| format!("'{n}'")).collect();
        forbidden.retain(|f| !names.iter().any(|(n, _)| n == f));
        let mut scope = ViewScope {
            component: self,
            view: v,
            injector,
            track: Some(Track {
                names,
                forbidden,
                allowed: allowed.join(", "),
            }),
        };
        format!(
            "($$i, $$item) => {}",
            Translator::new(&mut scope, None).value(&n.track)
        )
    }

    fn let_declaration(&mut self, v: ViewId, name: &str, value: &Expr, injector: &str) {
        let (code, uses) = self.record_locals(|c| c.value(v, value, injector));
        if let Some(local) = self.views[v].lets.get(&std::ptr::from_ref(value)) {
            let local = &mut self.locals[*local];
            local.uses.extend(uses);
            local.kind = LocalKind::Let { defined: true };
        }
        self.field(v, format!("late var v${name} = {code};"));
        self.update(v, format!("v${name} = {code};"));
    }

    fn defer_block(&mut self, v: ViewId, n: &'a Defer, parent: &Parent, injector: &str) {
        let node = self.node;
        let anchor = self.anchor(v, parent);
        let c = self.next(v, "_c");
        let factory = self.next(v, "_df");
        let details = self.next(v, "_dd");
        let mut root: Option<&'a Element> = None;
        if n.triggers
            .dom()
            .chain(n.prefetch.dom())
            .any(|t| t.reference.is_none())
        {
            let keeps_blanks = self.keeps_blanks();
            let placeholder = n.placeholder.iter().flat_map(|p| &p.children);
            let mut roots = placeholder.filter(|n| keeps_blanks || !n.is_blank());
            if let (Some(Node::Element(e)), None) = (roots.next(), roots.next()) {
                root = Some(e);
            } else {
                let message = "Trigger with no target can only be placed on an @defer that has a @placeholder block \
                               with exactly one root element node";
                self.error(n.offset, message);
            }
        }
        let mut view = |suffix: &str,
                        children: &'a [Node],
                        meta: &'a Option<Meta>,
                        trigger: Option<&'a Element>| {
            self.defer_view(
                v,
                suffix,
                children,
                trigger,
                injector,
                (parent, node, meta.as_ref()),
            )
        };
        let main = view("Defer", &n.children, &n.i18n, None);
        let loading = n
            .loading
            .as_ref()
            .map(|b| view("DeferLoading", &b.children, &b.i18n, None));
        let placeholder = n
            .placeholder
            .as_ref()
            .map(|b| view("DeferPlaceholder", &b.children, &b.i18n, root));
        let error = n
            .error
            .as_ref()
            .map(|b| view("DeferError", &b.children, &b.i18n, None));
        let mut args = Vec::new();
        for (exists, name) in [
            (placeholder.is_some(), "Placeholder"),
            (loading.is_some(), "Loading"),
            (error.is_some(), "Error"),
        ] {
            if exists {
                args.push(format!("has{name}: true"));
            }
        }
        let times = [
            (
                "placeholderMinimumTime",
                n.placeholder.as_ref().and_then(|b| b.minimum),
            ),
            (
                "loadingMinimumTime",
                n.loading.as_ref().and_then(|b| b.minimum),
            ),
            ("loadingAfterTime", n.loading.as_ref().and_then(|b| b.after)),
        ];
        args.extend(
            times
                .into_iter()
                .filter_map(|(name, time)| Some(format!("{name}: {}", time?))),
        );
        if !n.hydrate.is_empty() {
            args.push("hasHydrateTriggers: true".to_string());
        }
        if let Some((_, prefixes)) = self
            .scope
            .defer_dependencies
            .iter()
            .find(|(d, _)| std::ptr::eq(*d, n))
        {
            let load: Vec<String> = prefixes
                .iter()
                .map(|p| format!("{p}.loadLibrary().then((_) => {p}.ngxInit())"))
                .collect();
            args.push(format!("dependencyResolverFn: () => [{}]", load.join(", ")));
        }
        args.push(format!("componentName: {}", dart_string(self.meta.name())));
        let member = format!(
            "static final {details} = ngx.DeferBlockDetails({});",
            args.join(", ")
        );
        self.views[v].members.push(member);
        let mut states =
            format!("ngx.View? {factory}(ngx.DeferBlockState state) => switch (state) {{\n");
        for (state, view) in [
            ("placeholder", placeholder),
            ("loading", loading),
            ("complete", Some(main)),
            ("error", error),
        ] {
            let view = view.map_or("null".to_string(), |v| {
                format!("{}(this)", self.type_name(v))
            });
            states.push_str(&format!("        ngx.DeferBlockState.{state} => {view},\n"));
        }
        states.push_str("      };");
        self.views[v].members.push(states);
        self.field(v, format!("late final ngx.DeferBlock {c};"));
        self.create(
            v,
            format!("addContainer({c} = ngx.DeferBlock(this, {anchor}, {details}, {factory}));"),
        );
        self.hydrate_triggers(v, &c, &n.hydrate, injector);
        for (triggers, prefetch) in [(&n.triggers, false), (&n.prefetch, true)] {
            self.defer_triggers(
                v,
                &c,
                triggers,
                prefetch,
                root.zip(placeholder),
                placeholder,
                n.offset,
                injector,
            );
        }
        if n.triggers.is_empty() {
            self.create(v, format!("{c}.onIdle();"));
        }
        for (name, triggers) in [("when", &n.triggers), ("prefetchWhen", &n.prefetch)] {
            if let Some(e) = &triggers.when {
                let code = self.value(v, e, injector);
                self.update(v, format!("{c}.{name}({code});"));
            }
        }
        let views = [Some(main), loading, placeholder, error]
            .into_iter()
            .flatten()
            .collect();
        self.query_views(v, &c, "views", views);
    }

    fn defer_view(
        &mut self,
        v: ViewId,
        suffix: &str,
        children: &'a [Node],
        trigger: Option<&'a Element>,
        injector: &str,
        (parent, node, meta): (&Parent, usize, Option<&Meta>),
    ) -> ViewId {
        let view = self.new_view(v, suffix, ViewKind::Embedded, injector);
        if let Some(e) = trigger {
            let field = self.next(view, "_te");
            self.views[view]
                .trigger_fields
                .insert(std::ptr::from_ref(e), field);
        }
        let anchor = self.block_anchor(v, parent, meta);
        self.build_in_message(
            v,
            view,
            children,
            parent,
            node,
            meta,
            anchor.as_deref(),
            false,
        );
        view
    }

    fn hydrate_triggers(&mut self, v: ViewId, c: &str, t: &Triggers, injector: &str) {
        let number = |n: Option<i64>| n.map_or(String::new(), |n| n.to_string());
        let mut lines = Vec::new();
        if t.never {
            lines.push("hydrateNever();".to_string());
        }
        if let Some(timeout) = t.idle {
            lines.push(format!("hydrateOnIdle({});", number(timeout)));
        }
        if t.immediate.is_some() {
            lines.push("hydrateOnImmediate();".to_string());
        }
        if t.timer.is_some() {
            lines.push(format!("hydrateOnTimer({});", number(t.timer)));
        }
        if t.hover.is_some() {
            lines.push("hydrateOnHover();".to_string());
        }
        if t.interaction.is_some() {
            lines.push("hydrateOnInteraction();".to_string());
        }
        if let Some(viewport) = &t.viewport {
            let options = viewport
                .options
                .as_ref()
                .map_or(String::new(), |o| self.value(v, o, injector));
            lines.push(format!("hydrateOnViewport({options});"));
        }
        for l in lines {
            self.create(v, format!("{c}.{l}"));
        }
        if let Some(e) = &t.when {
            let code = self.value(v, e, injector);
            self.update(v, format!("{c}.hydrateWhen({code});"));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn defer_triggers(
        &mut self,
        v: ViewId,
        c: &str,
        t: &Triggers,
        prefetch: bool,
        root: Option<(&Element, ViewId)>,
        placeholder: Option<ViewId>,
        offset: usize,
        injector: &str,
    ) {
        let call = |name: &str, arguments: &str| {
            let name = if prefetch {
                format!("prefetchO{}", &name[1..])
            } else {
                name.to_string()
            };
            format!("{c}.{name}({arguments});")
        };
        if let Some(timeout) = t.idle {
            self.create(
                v,
                call("onIdle", &timeout.map_or(String::new(), |t| t.to_string())),
            );
        }
        if t.immediate.is_some() {
            self.create(v, call("onImmediate", ""));
        }
        if let Some(delay) = t.timer {
            self.create(v, call("onTimer", &delay.to_string()));
        }
        for (name, trigger) in [("onHover", &t.hover), ("onInteraction", &t.interaction)] {
            if let Some(trigger) = trigger {
                let target = self.trigger_target(v, c, trigger, root, placeholder, offset);
                self.create(v, call(name, &target));
            }
        }
        if let Some(viewport) = &t.viewport {
            let options = match &viewport.options {
                Some(o) => format!(", options: {}", self.value(v, o, injector)),
                None => String::new(),
            };
            let target = self.trigger_target(v, c, &viewport.trigger, root, placeholder, offset);
            self.create(v, call("onViewport", &format!("{target}{options}")));
        }
    }

    /// The function that finds the element of a trigger.
    fn trigger_target(
        &mut self,
        v: ViewId,
        c: &str,
        trigger: &DomTrigger,
        root: Option<(&Element, ViewId)>,
        placeholder: Option<ViewId>,
        offset: usize,
    ) -> String {
        let in_placeholder = |this: &Self, view: ViewId, e: *const Element| {
            let field = &this.views[view].trigger_fields[&e];
            format!(
                "() => ({c}.placeholderView as {}?)?.{field}",
                this.type_name(view)
            )
        };
        let Some(reference) = &trigger.reference else {
            let Some((e, view)) = root else {
                return "() => null, hasReference: false".to_string();
            };
            return format!(
                "{}, hasReference: false, inPlaceholder: true",
                in_placeholder(self, view, e)
            );
        };
        if let Some(view) = placeholder
            && let Some(e) = self.views[view].trigger_targets.get(reference)
        {
            return format!(
                "{}, hasReference: true, inPlaceholder: true",
                in_placeholder(self, view, *e)
            );
        }
        let found = self.chain(v).enumerate().find_map(|(depth, v)| {
            let e = self.views[v].trigger_targets.get(reference)?;
            Some(format!(
                "{}{}",
                "declaration.".repeat(depth),
                self.views[v].trigger_fields[e]
            ))
        });
        if found.is_none() {
            self.error(
                offset,
                format!("Trigger cannot find reference \"{reference}\"."),
            );
        }
        format!(
            "() => {}, hasReference: true",
            found.as_deref().unwrap_or("null")
        )
    }

    fn boundary_block(
        &mut self,
        v: ViewId,
        children: &'a [Node],
        errors: &'a [BoundaryError],
        meta: Option<&'a Meta>,
        parent: &Parent,
        injector: &str,
    ) {
        let node = self.node;
        let metas: Vec<Option<&Meta>> = std::iter::once(meta)
            .chain(errors.iter().map(|e| e.i18n.as_ref()))
            .collect();
        let anchors = self.branch_anchors(v, parent, &metas);
        let anchor = anchors
            .first()
            .cloned()
            .unwrap_or_else(|| self.anchor(v, parent));
        let c = self.next(v, "_c");
        let factory = self.next(v, "_bnd");
        self.field(v, format!("late final ngx.BoundaryContainer {c};"));
        let list = anchor_list(&anchors);
        self.create(
            v,
            format!("addContainer({c} = ngx.BoundaryContainer(this, {anchor}, {factory}{list}));"),
        );
        let primary = self.new_view(v, "Boundary", ViewKind::Embedded, injector);
        let anchor = anchors.first().map(String::as_str);
        self.build_in_message(v, primary, children, parent, node, meta, anchor, false);
        let mut views = vec![primary];
        let mut conditional = Vec::new();
        let mut branch_of_error = "-1".to_string();
        for (i, block) in errors.iter().enumerate() {
            let view = self.new_view(v, "BoundaryError", ViewKind::BoundaryError, injector);
            for x in &block.variables {
                self.set_local(view, &x.name, format!("context.{}", x.value), Vec::new());
            }
            match &block.expression {
                None => branch_of_error = (i + 1).to_string(),
                Some(e) => {
                    let outer = self.views[v].locals.clone();
                    for x in &block.variables {
                        let member = if x.value == "$error" {
                            "caughtError"
                        } else {
                            "reset"
                        };
                        self.set_local(v, &x.name, format!("{c}.{member}"), Vec::new());
                    }
                    conditional.push((self.condition(v, e, injector), i + 1));
                    self.views[v].locals = outer;
                }
            }
            let anchor = anchors.get(i + 1).map(String::as_str);
            self.build_in_message(
                v,
                view,
                &block.children,
                parent,
                node_key(block),
                metas[i + 1],
                anchor,
                false,
            );
            views.push(view);
        }
        for (condition, branch) in conditional.iter().rev() {
            branch_of_error = format!("{condition} ? {branch} : {branch_of_error}");
        }
        if !conditional.is_empty() {
            branch_of_error = format!("({branch_of_error})");
        }
        self.update(
            v,
            format!("{c}.update({c}.error == null ? 0 : {branch_of_error});"),
        );
        let mut b = format!(
            "ngx.View {factory}(int branch, ngx.BoundaryErrorContext? context) {{\n    switch (branch) {{\n"
        );
        for (i, view) in views.iter().enumerate() {
            let context = if i == 0 { "" } else { ", context!" };
            let class = &self.views[*view].class_name;
            b.push_str(&format!(
                "      case {i}:\n        return {class}(this{context});\n"
            ));
        }
        b.push_str("    }\n    throw StateError('unknown branch $branch');\n  }");
        self.views[v].members.push(b);
        self.query_views(v, &c, "views", views);
    }

    fn check_query_member(&mut self, q: &QueryMeta) -> bool {
        let private = q.property_name.starts_with('_');
        if private {
            let message = private_query_message(&q.property_name, self.meta.name());
            self.coded_error(0.into(), "NGX0003", message);
        }
        !private
    }

    fn add_query(
        &mut self,
        meta: &'a QueryMeta,
        owner: ViewId,
        field: String,
        ty: String,
        declared_by: Option<(usize, DirectiveId)>,
    ) {
        let (references, type_name) = match &meta.predicate {
            Predicate::References(l) => {
                let names = l
                    .iter()
                    .flat_map(|s| s.split(','))
                    .map(trim)
                    .filter(|s| !s.is_empty());
                (Some(names.map(str::to_string).collect()), None)
            }
            Predicate::Type(t) => (None, Some(simple_type_name(t))),
        };
        let read_name = meta.read.as_deref().map(simple_type_name);
        self.queries.push(Query {
            meta,
            owner,
            field,
            ty,
            host: declared_by.map(|(host, _)| host),
            directive: declared_by.map(|(_, d)| d),
            references,
            type_name,
            read_name,
        });
    }

    fn declare_view_queries(&mut self, v: ViewId) {
        let m = self.meta;
        for q in &m.view_queries {
            if !self.check_query_member(q) {
                continue;
            }
            let ty = if q.is_signal {
                "Object?".to_string()
            } else {
                members::query_result_type(m, q)
            };
            let (id, field) = (self.queries.len(), self.next(v, "_vq"));
            self.field(v, format!("late final ngx.Query<{ty}> {field};"));
            let distinct = if q.emit_distinct_changes_only {
                ""
            } else {
                ", emitDistinctChangesOnly: false"
            };
            self.create(v, format!("{field} = ngx.Query<{ty}>(_qc{id}{distinct});"));
            self.create(v, format!("addCleanup({field}.destroy);"));
            let target = format!("ctx.{}", q.property_name);
            if q.is_signal {
                self.create(v, format!("ngx.bindQuerySignal({target}, {field}, this);"));
            } else {
                let assign = members::query_assign(m, q, &target, &format!("{field}.list"));
                let statement = format!("if ({field}.refresh()) {assign}");
                self.views[v].view_refresh.push(Refresh {
                    query: id,
                    is_compat: m.is_compat,
                    statement,
                });
            }
            self.add_query(q, v, field, ty, None);
        }
    }

    /// The queries that look at the current node, which may have directives.
    fn visible_queries(&self, has_directives: bool) -> Vec<usize> {
        let of_view = (0..self.queries.len()).filter(|q| self.queries[*q].host.is_none());
        let of_content = self.active_queries.iter().copied().filter(|q| {
            let q = &self.queries[*q];
            let Some(i) = self.ancestors.iter().rposition(|a| Some(a.id) == q.host) else {
                return false;
            };
            if q.directive
                .is_some_and(|d| self.directive(d).meta.is_compat)
            {
                // In AngularDart the parent of the nodes of a template is the
                // one of the template, whose directives do not find them, and
                // only the nodes with directives count, the current one
                // included.
                if self.ancestors[i].is_template {
                    return false;
                }
                let between = self.ancestors[i + 1..].iter();
                let between = between.filter(|a| a.has_directives && !a.is_template);
                return q.meta.descendants || between.count() + usize::from(has_directives) <= 1;
            }
            q.meta.descendants || self.ancestors[i + 1..].iter().all(|a| a.transparent)
        });
        of_view.chain(of_content).collect()
    }

    /// The token with the source `token` in `unit`, or the string `text`, when one
    /// of the directives provides it.
    fn provided_token(
        &self,
        directives: &[DirectiveId],
        token: &str,
        unit: Option<&Arc<Library>>,
        text: Option<&str>,
    ) -> Option<Found> {
        let decoded = if text.is_none() && is_string_literal(token) {
            let library = scan_dart_library(&format!("const token = {token};"));
            let value = library.variables.first()?.initializer.as_ref()?;
            value.as_string().map(str::to_string)
        } else {
            None
        };
        let name = simple_type_name(token);
        let wanted = Token {
            name: &name,
            text: text.or(decoded.as_deref()),
        };
        directives.iter().find_map(|d| {
            let m = &self.directive(*d).meta;
            let providers = m.providers_expr.as_ref()?;
            let is_multi = self.provides(m.class.unit(), providers, &wanted, &mut Vec::new())?;
            let program = &self.compiler.program;
            let token = match unit {
                Some(unit) => self.names.borrow_mut().source_text(program, unit, token),
                None => token.to_string(),
            };
            Some(Found::Token(token, is_multi))
        })
    }

    /// Whether an expression with providers of `lib` provides a token, itself or
    /// through a constant list. Returns whether the token has several values.
    fn provides(
        &self,
        lib: &Arc<Library>,
        e: &ConstExpr,
        token: &Token<'_>,
        visited: &mut Vec<String>,
    ) -> Option<bool> {
        let (name, prefix) = match &e.kind {
            ExprKind::List(l, _) => {
                return l.iter().find_map(|x| self.provides(lib, x, token, visited));
            }
            ExprKind::Spread(x) => return self.provides(lib, x, token, visited),
            ExprKind::Instantiation(i) => {
                let is_provider = i.type_name.ends_with("Provider") || i.type_name == "provide";
                let first = i.arguments.positional.first()?;
                let multi = i.arguments.get("multi").map(|m| &m.kind);
                return (is_provider && token.is(first))
                    .then_some(matches!(multi, Some(ExprKind::Bool(true))));
            }
            _ if token.is(e) => return Some(false),
            ExprKind::Identifier { name, prefix } => (name, prefix.as_deref()),
            ExprKind::PropertyAccess { target, name } => match &target.kind {
                ExprKind::Identifier {
                    name: prefix,
                    prefix: None,
                } => (name, Some(prefix.as_str())),
                _ => return None,
            },
            _ => return None,
        };
        let program = &self.compiler.program;
        let found = program.resolve(lib, name, prefix).ok()??;
        let key = format!("{}#{name}", found.library.uri);
        if found.kind != DeclarationKind::Variable || visited.contains(&key) {
            return None;
        }
        visited.push(key);
        let mut units = vec![Arc::clone(&found.library)];
        units.extend(program.parts_of(&found.library));
        units.iter().find_map(|unit| {
            let variable = unit.info.variables.iter().find(|x| x.name == *name)?;
            let list = variable.initializer.as_ref()?;
            Some(self.provides(unit, list, token, visited))
        })?
    }

    fn query_matches(&self, q: usize, node: Target<'_>, directives: &[DirectiveId]) -> Vec<Found> {
        let q = &self.queries[q];
        let is_template = matches!(node, Target::Template(_));
        let meta = |d: DirectiveId| &self.directive(d).meta;
        let default = || {
            if is_template {
                Found::TemplateRef
            } else {
                Found::ElementRef
            }
        };
        let found = |value: Option<DirectiveId>| match q.read_name.as_deref() {
            None => Some(value.map_or_else(default, Found::Directive)),
            Some("ElementRef") => Some(Found::ElementRef),
            Some("ViewContainerRef") => Some(Found::ViewContainerRef),
            Some("TemplateRef") => is_template.then_some(Found::TemplateRef),
            Some(read) => directives
                .iter()
                .find(|d| meta(**d).name() == read)
                .map(|d| Found::Directive(*d))
                .or_else(|| {
                    let read = q.meta.read.as_deref()?;
                    self.provided_token(directives, read, Some(&q.meta.unit), None)
                }),
        };
        if let Some(names) = &q.references {
            let mut out = Vec::new();
            for name in names {
                if let Some(r) = node.references().iter().find(|r| r.name == *name) {
                    let value = directives.iter().rfind(|d| {
                        if r.value.is_empty() {
                            meta(**d).is_component()
                        } else {
                            meta(**d).export_as.contains(&r.value)
                        }
                    });
                    // An unknown exported name is an error of the reference.
                    if value.is_some() || r.value.is_empty() {
                        out.extend(found(value.copied()));
                    }
                }
                // Strings can be tokens too.
                if let Some(t) =
                    self.provided_token(directives, &dart_string(name), None, Some(name))
                {
                    out.extend(if q.read_name.is_none() {
                        Some(t)
                    } else {
                        found(None)
                    });
                }
            }
            return out;
        }
        let Some(ty) = q.type_name.as_deref() else {
            return Vec::new();
        };
        if ty == "TemplateRef" {
            return if is_template {
                found(None).into_iter().collect()
            } else {
                Vec::new()
            };
        }
        if let Some(d) = directives.iter().find(|d| meta(**d).name() == ty) {
            return found(Some(*d)).into_iter().collect();
        }
        let Predicate::Type(t) = &q.meta.predicate else {
            return Vec::new();
        };
        let provided = self
            .provided_token(directives, t, Some(&q.meta.unit), None)
            .and_then(|t| {
                if q.read_name.is_none() {
                    Some(t)
                } else {
                    found(None)
                }
            });
        provided.into_iter().collect()
    }

    fn query_native(&mut self, v: ViewId, native: &str) -> String {
        if let Some(f) = self.views[v].query_natives.get(native) {
            return f.clone();
        }
        let f = self.next(v, "_qn");
        self.field(v, format!("late final Object {f};"));
        self.create(v, format!("{f} = {native};"));
        self.views[v]
            .query_natives
            .insert(native.to_string(), f.clone());
        f
    }

    #[allow(clippy::too_many_arguments)]
    fn query_value(
        &mut self,
        v: ViewId,
        q: usize,
        found: &Found,
        host: &Host,
        native: &str,
        injector: &str,
        template_ref: Option<&str>,
    ) -> String {
        match found {
            Found::Directive(d) => host.instance(*d),
            Found::Token(t, is_multi) => {
                let injector = host.injector.as_deref().unwrap_or(injector);
                let value = format!("{injector}.get<Object?>({t})");
                if *is_multi {
                    format!("...{value} as List<Object?>")
                } else {
                    value
                }
            }
            Found::TemplateRef => template_ref.unwrap_or("null").to_string(),
            Found::ViewContainerRef => {
                if let Some(i) = &host.injector {
                    return format!("{i}.get<ngx.ViewContainerRef>(ngx.ViewContainerRef)");
                }
                let f = self.next(v, "_qv");
                let native = self.query_native(v, native);
                self.field(
                    v,
                    format!(
                        "late final ngx.ViewContainerRef {f} = \
                         ngx.NodeInjector({injector}, {native}, renderer: renderer, view: this)\
                         .get<ngx.ViewContainerRef>(ngx.ViewContainerRef);"
                    ),
                );
                f
            }
            Found::ElementRef => {
                let declaring = self.queries[q].directive;
                let declaring = declaring.map_or(self.meta, |d| &self.directive(d).meta);
                if declaring.is_compat
                    && is_dom_element_type(
                        &self.compiler.program,
                        declaring.class.unit(),
                        trim(&self.queries[q].ty),
                    )
                {
                    return format!("({} as dynamic)", self.query_native(v, native));
                }
                let argument = members::element_ref_argument(&self.queries[q].ty);
                let native = self.query_native(v, native);
                match argument {
                    Some(a) if a != "Object" => format!("ngx.ElementRef<{a}>({native} as {a})"),
                    _ => format!("ngx.ElementRef<Object>({native})"),
                }
            }
        }
    }

    /// Records what the queries find at a node and declares the queries of its
    /// directives. Returns the state for [`Component::leave_query_node`].
    #[allow(clippy::too_many_arguments)]
    fn enter_query_node(
        &mut self,
        v: ViewId,
        node: Target<'_>,
        host: &Host,
        native: &str,
        injector: &str,
        template_ref: Option<&str>,
        transparent: bool,
    ) -> usize {
        let directives: Vec<DirectiveId> = host.all().collect();
        let mut values = Vec::new();
        let mut find = |c: &mut Self, q: usize| {
            let found = c.query_matches(q, node, &directives);
            let codes: Vec<String> = found
                .iter()
                .map(|f| c.query_value(v, q, f, host, native, injector, template_ref))
                .collect();
            if !codes.is_empty() {
                values.push((q, codes));
            }
        };
        for q in self.visible_queries(!directives.is_empty()) {
            find(self, q);
        }
        let id = self.hosts;
        self.hosts += 1;
        let active = self.active_queries.len();
        for d in directives.iter().copied() {
            let entry = self.directive(d);
            for (i, q) in entry.meta.content_queries.iter().enumerate() {
                if q.property_name.starts_with('_') {
                    continue;
                }
                let (n, field) = (self.queries.len(), self.next(v, "_cq"));
                let (instance, def) = (host.instance(d), entry.def_ref());
                self.field(v, format!("late final ngx.Query<Object?> {field};"));
                self.create(
                    v,
                    format!("{field} = {def}.createContentQuery!({i}, {instance}, _qc{n}, this);"),
                );
                self.create(v, format!("addCleanup({field}.destroy);"));
                if !q.is_signal {
                    let statement =
                        format!("{def}.refreshContentQuery!({i}, {instance}, {field});");
                    self.views[v].content_refresh.push(Refresh {
                        query: n,
                        is_compat: entry.meta.is_compat,
                        statement,
                    });
                }
                let ty = if q.is_signal {
                    "Object?".to_string()
                } else {
                    members::query_result_type(&entry.meta, q)
                };
                self.add_query(q, v, field, ty, Some((id, d)));
                self.active_queries.push(n);
                // The content queries of an AngularDart directive select its
                // own element too.
                if entry.meta.is_compat {
                    find(self, n);
                }
            }
        }
        if !values.is_empty() {
            self.views[v].query_entries.push(QueryEntry::Match(values));
        }
        self.ancestors.push(Ancestor {
            id,
            transparent,
            has_directives: !directives.is_empty(),
            is_template: matches!(node, Target::Template(_)),
        });
        active
    }

    fn leave_query_node(&mut self, active: usize) {
        self.ancestors.pop();
        self.active_queries.truncate(active);
    }

    fn local_dependencies(&self, local: usize, visiting: &mut Vec<usize>) -> Vec<usize> {
        let l = &self.locals[local];
        if let Some(d) = l.dependencies.get() {
            return d.clone();
        }
        if visiting.contains(&local) {
            return Vec::new();
        }
        visiting.push(local);
        let mut out: Vec<usize> = l.site.into_iter().collect();
        for u in &l.uses {
            for s in self.local_dependencies(*u, visiting) {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        l.dependencies.get_or_init(|| out).clone()
    }

    fn argument_dependencies(&self, a: &SiteArgument) -> Vec<usize> {
        a.uses
            .iter()
            .flat_map(|l| self.local_dependencies(*l, &mut Vec::new()))
            .collect()
    }

    /// Whether an argument depends on the type that `target` infers.
    fn reaches(&self, a: &SiteArgument, target: usize) -> bool {
        let mut seen = Vec::new();
        let mut stack = self.argument_dependencies(a);
        while let Some(s) = stack.pop() {
            if s == target {
                return true;
            }
            if !seen.contains(&s) {
                seen.push(s);
                stack.extend(
                    self.sites[s]
                        .arguments
                        .iter()
                        .flat_map(|a| self.argument_dependencies(a)),
                );
            }
        }
        false
    }

    fn type_constructors(&mut self) {
        for s in 0..self.sites.len() {
            let keep: Vec<bool> = self.sites[s]
                .arguments
                .iter()
                .map(|a| !self.reaches(a, s))
                .collect();
            let mut keep = keep.into_iter();
            self.sites[s]
                .arguments
                .retain(|_| keep.next().unwrap_or(true));
        }
        for s in 0..self.sites.len() {
            let site = &self.sites[s];
            let arguments: Vec<String> = site
                .arguments
                .iter()
                .map(|a| format!("{}: false ? ({}).ngxWitness : null", a.name, a.code))
                .collect();
            let constructor = self.directive(site.directive).type_ctor_ref();
            let text = format!(
                "late final {} = {constructor}{}({});",
                site.field,
                site.type_arguments.as_deref().unwrap_or(""),
                arguments.join(", ")
            );
            self.field(self.sites[s].view, text);
        }
    }

    // Everything below runs after all views are built.

    fn participates(&self, v: ViewId, q: usize) -> bool {
        if let Some(p) = self.participation.borrow().get(&(v, q)) {
            return *p;
        }
        let participates = self.views[self.queries[q].owner].depth <= self.views[v].depth
            && self.views[v].query_entries.iter().any(|e| match e {
                QueryEntry::Match(values) => values.iter().any(|(id, _)| *id == q),
                QueryEntry::Views { views, .. } => views.iter().any(|v| self.participates(*v, q)),
            });
        self.participation.borrow_mut().insert((v, q), participates);
        participates
    }

    fn query_path(&self, v: ViewId, q: usize) -> String {
        let q = &self.queries[q];
        let up = self.views[v].depth - self.views[q.owner].depth;
        format!("{}{}", "declaration.".repeat(up), q.field)
    }

    /// The body of `createView`, with the registration of queries at its end.
    fn create_body(&self, v: ViewId) -> &str {
        let view = &self.views[v];
        view.create_body.get_or_init(|| {
            let mut w = CodeWriter::default();
            w.raw(view.create.as_str());
            for e in &view.query_entries {
                let QueryEntry::Views {
                    views, container, ..
                } = e
                else {
                    continue;
                };
                let paths: Vec<String> = (0..self.queries.len())
                    .filter(|q| self.views[self.queries[*q].owner].depth <= view.depth)
                    .filter(|q| views.iter().any(|v| self.participates(*v, *q)))
                    .map(|q| self.query_path(v, q))
                    .collect();
                if !paths.is_empty() {
                    w.line(format!("{container}.queries = [{}];", paths.join(", ")));
                }
            }
            for q in (0..self.queries.len()).filter(|q| self.participates(v, *q)) {
                w.line(format!("{}.setDirty();", self.query_path(v, q)));
            }
            for r in view
                .content_refresh
                .iter()
                .chain(&view.view_refresh)
                .filter(|r| self.is_static_query(v, r) && self.is_refreshed(v, r))
            {
                w.line(&r.statement);
            }
            w.into_string()
        })
    }

    /// Whether the result of a query is set once, when the view is created.
    /// AngularDart does so when no embedded view can change it.
    fn is_static_query(&self, v: ViewId, r: &Refresh) -> bool {
        self.queries[r.query].meta.is_static
            || r.is_compat && !self.finds_in_nested_views(v, r.query)
    }

    /// Whether the results of a query, or the first one of a query for one,
    /// come from nested views.
    fn finds_in_nested_views(&self, v: ViewId, q: usize) -> bool {
        for e in &self.views[v].query_entries {
            match e {
                QueryEntry::Match(values) => {
                    if self.queries[q].meta.first && values.iter().any(|(id, _)| *id == q) {
                        return false;
                    }
                }
                QueryEntry::Views { views, .. } => {
                    if views.iter().any(|v| self.participates(*v, q)) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Whether the member of a query is written. AngularDart leaves the one of
    /// a query for one result that no node can match.
    fn is_refreshed(&self, v: ViewId, r: &Refresh) -> bool {
        !(r.is_compat && self.queries[r.query].meta.first) || self.participates(v, r.query)
    }

    /// Whether the view is only fixed content, which needs no class.
    fn is_static(&self, v: ViewId) -> bool {
        let view = &self.views[v];
        *view.is_static.get_or_init(|| {
            view.kind == ViewKind::Embedded
                && view.in_factory
                && !self.meta.is_compat
                && view.fields.is_empty()
                && view.members.is_empty()
                && view.factories.is_empty()
                && view.implicit_changed.is_empty()
                && view.update_prologue.is_empty()
                && trim(view.update.as_str()).is_empty()
                && self
                    .create_body(v)
                    .split('\n')
                    .map(trim)
                    .all(|l| l.is_empty() || is_static_line(l))
        })
    }

    fn emit_static(&self, v: ViewId, out: &mut CodeWriter) {
        out.open(format!(
            "void {}(ngx.StaticEmbeddedView view, ngx.Renderer nr)",
            self.views[v].class_name
        ));
        for l in self
            .create_body(v)
            .split('\n')
            .map(trim)
            .filter(|l| !l.is_empty())
        {
            out.line(if l.starts_with("final ") {
                l.replacen(" = ", " = view.", 1)
            } else {
                format!("view.{l}")
            });
        }
        out.close();
    }

    fn new_branch_view(&self, owner: ViewId, v: ViewId) -> String {
        let owner = self.type_name(owner);
        if !self.is_static(v) {
            return format!("{}(host as {owner})", self.type_name(v));
        }
        let injector = self.views[v]
            .injector
            .as_ref()
            .map_or(String::new(), |i| format!(", (host as {owner}).{i}"));
        format!(
            "ngx.StaticEmbeddedView(host, {}{injector})",
            self.views[v].class_name
        )
    }

    fn factory_member(&self, v: ViewId, name: &str, views: &[ViewId]) -> String {
        let mut b = format!(
            "@pragma('dart2js:as:trust')\n  static ngx.View {name}{}(ngx.View host, int branch) {{\n",
            self.type_parameters
        );
        if let [single] = views {
            b.push_str(&format!(
                "    return {};\n  }}",
                self.new_branch_view(v, *single)
            ));
            return b;
        }
        b.push_str("    switch (branch) {\n");
        for (i, branch) in views.iter().enumerate() {
            b.push_str(&format!(
                "      case {i}:\n        return {};\n",
                self.new_branch_view(v, *branch)
            ));
        }
        b.push_str("    }\n    throw StateError('unknown branch $branch');\n  }");
        b
    }

    fn emit(&self, v: ViewId, out: &mut CodeWriter) {
        let view = &self.views[v];
        let parent = view.parent.map_or(String::new(), |p| self.type_name(p));
        let (base, constructor) = match view.kind {
            ViewKind::Component => (
                format!("ngx.ComponentView<{}>", self.meta.class.type_name()),
                "super.ref",
            ),
            ViewKind::Embedded => (format!("ngx.EmbeddedView<{parent}>"), "super.declaration"),
            ViewKind::ForItem => (
                format!("ngx.ForView<{parent}, Object?>"),
                "super.declaration, super.$implicit, super.index, super.count",
            ),
            ViewKind::BoundaryError => (
                format!("ngx.BoundaryErrorView<{parent}>"),
                "super.declaration, super.context",
            ),
            ViewKind::Template => (
                format!("ngx.TemplateView<{parent}, Object?>"),
                "super.declaration, super.context",
            ),
        };
        let context = if self.type_arguments.is_empty() {
            self.meta.class.type_name()
        } else {
            format!("{}{}", self.meta.name(), self.type_arguments)
        };
        let mixin = if self.meta.is_compat && view.kind != ViewKind::BoundaryError {
            " with ngxc.ViewCrashDetection"
        } else {
            ""
        };
        out.open(format!(
            "final class {}{} extends {base}{mixin}",
            view.class_name, self.type_parameters
        ));
        out.line(format!("{}({constructor});", view.class_name));
        out.blank();
        if view.kind == ViewKind::Component {
            if !self.type_arguments.is_empty() {
                out.line("@override");
                out.line(format!(
                    "late final {context} ctx = ref.instance as {context};"
                ));
            }
        } else {
            out.line(format!("{context} get ctx => declaration.ctx;"));
            if let Some(i) = &view.injector {
                out.line("@override");
                out.line(format!(
                    "ngx.Injector get declarationInjector => declaration.{i};"
                ));
            }
        }
        view.fields
            .iter()
            .chain(&view.members)
            .for_each(|l| out.line(l));
        for (name, views) in &view.factories {
            out.line(self.factory_member(v, name, views));
        }
        self.emit_queries(v, out);
        let mut method = |name: &str, lines: Vec<&String>| {
            if !lines.is_empty() {
                out.line("@override");
                out.open(format!("void {name}()"));
                lines.into_iter().for_each(|l| out.line(l));
                out.close();
            }
        };
        let dynamic = |l: &[Refresh]| {
            l.iter()
                .filter(|r| !self.is_static_query(v, r) && self.is_refreshed(v, r))
                .map(|r| r.statement.clone())
                .collect::<Vec<_>>()
        };
        method(
            "refreshContentQueries",
            dynamic(&view.content_refresh).iter().collect(),
        );
        method(
            "refreshViewQueries",
            dynamic(&view.view_refresh).iter().collect(),
        );
        method("implicitChanged", view.implicit_changed.iter().collect());
        out.blank();
        out.line("@override");
        out.open("void createView()");
        out.line("final r = renderer;");
        out.line("final nr = nodeRenderer;");
        if view.kind == ViewKind::Component {
            out.line("final host = hostElement;");
        }
        raw_body(self.create_body(v), out);
        if !view.destroyed.is_empty() {
            out.line("_ngxCreated = true;");
        }
        out.close();
        if !view.destroyed.is_empty() {
            out.line("bool _ngxCreated = false;");
            out.blank();
            out.line("@override");
            out.open("void destroyComponentsAndDirectives()");
            out.open("if (_ngxCreated)");
            out.line("destroyContainers();");
            for c in &view.destroyed_components {
                out.line(format!("{c}.componentView.destroyInternal();"));
            }
            for f in &view.destroyed {
                out.line(format!("{f}.destroy();"));
            }
            out.close();
            out.line("super.destroyComponentsAndDirectives();");
            out.close();
        }
        if !trim(view.update.as_str()).is_empty() || !view.update_prologue.is_empty() {
            out.blank();
            out.line("@override");
            out.open("void updateView()");
            out.line("final r = renderer;");
            out.line("final ctx = this.ctx;");
            view.update_prologue.iter().for_each(|l| out.line(l));
            raw_body(view.update.as_str(), out);
            out.close();
        }
        out.close();
    }

    fn emit_queries(&self, v: ViewId, out: &mut CodeWriter) {
        for q in 0..self.queries.len() {
            if self.queries[q].owner != v && !self.participates(v, q) {
                continue;
            }
            out.open(format!("void _qc{q}(List<Object?> out)"));
            for e in &self.views[v].query_entries {
                match e {
                    QueryEntry::Match(values) => {
                        for code in values
                            .iter()
                            .filter(|(id, _)| *id == q)
                            .flat_map(|(_, l)| l)
                        {
                            out.line(match code.strip_prefix("...") {
                                Some(list) => format!("out.addAll({list});"),
                                None => format!("out.add({code});"),
                            });
                        }
                    }
                    QueryEntry::Views {
                        views,
                        container_views,
                        ..
                    } => {
                        let views: Vec<ViewId> = views
                            .iter()
                            .copied()
                            .filter(|x| self.participates(*x, q))
                            .collect();
                        if views.is_empty() {
                            continue;
                        }
                        out.open(format!("for (final v in {container_views})"));
                        for (i, x) in views.iter().enumerate() {
                            let keyword = if i == 0 { "if" } else { "else if" };
                            out.line(format!(
                                "{keyword} (v is {}) v._qc{q}(out);",
                                self.type_name(*x)
                            ));
                        }
                        out.close();
                    }
                }
            }
            out.close();
        }
    }
}

/// Writes the lines of a method body.
pub(super) fn raw_body(code: &str, out: &mut CodeWriter) {
    for l in code.split('\n').filter(|l| !l.is_empty()) {
        out.raw("    ");
        out.raw(l);
        out.raw("\n");
    }
}
