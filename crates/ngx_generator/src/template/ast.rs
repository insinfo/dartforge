//! The syntax tree that the view generator reads.

use std::sync::Arc;

use super::i18n::{Message, Meta};
use super::schema::SecurityContext;
use crate::expr::{Expr, Position};

/// An attribute with a fixed value.
#[derive(Clone, Debug)]
pub struct TextAttribute {
    pub name: String,
    pub value: String,
    pub offset: Position,
    /// The end of the attribute, after its closing quote.
    pub end: Position,
    pub i18n: Option<Arc<Message>>,
}

/// The target of a binding.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BindingKind {
    Property,
    Attribute,
    Class,
    Style,
    TwoWay,
    LegacyAnimation,
    Animation,
}

/// `[name]="value"` and its variants.
#[derive(Debug)]
pub struct BoundAttribute {
    pub name: String,
    pub kind: BindingKind,
    pub security: SecurityContext,
    pub value: Expr,
    pub unit: Option<String>,
    pub offset: Position,
    /// The end of the binding: after the closing quote of its attribute.
    pub end: Position,
    /// Where the name starts, after the brackets.
    pub key: Position,
    pub i18n: Option<Arc<Message>>,
}

/// The kind of an event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EventKind {
    Regular,
    TwoWay,
    LegacyAnimation,
    Animation,
}

/// `(name)="handler"`.
#[derive(Debug)]
pub struct BoundEvent {
    pub name: String,
    pub kind: EventKind,
    pub handler: Expr,
    /// The global target of a regular event, as in `window:resize`, or the phase
    /// of an animation event.
    pub target: Option<String>,
    pub offset: usize,
    pub end: usize,
}

/// `#name="value"`.
#[derive(Debug)]
pub struct Reference {
    pub name: String,
    pub value: String,
    pub offset: usize,
}

/// `let-name="value"`.
#[derive(Debug)]
pub struct Variable {
    pub name: String,
    pub value: String,
}

/// An element.
#[derive(Debug)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<TextAttribute>,
    pub inputs: Vec<BoundAttribute>,
    pub outputs: Vec<BoundEvent>,
    pub references: Vec<Reference>,
    pub children: Vec<Node>,
    pub offset: usize,
    pub i18n: Option<Meta>,
}

/// An `<ng-template>`, or the template of a structural directive.
#[derive(Debug)]
pub struct Template {
    /// The element name. `None` for a structural directive on an `<ng-template>`.
    pub tag_name: Option<String>,
    /// The attributes, of the wrapped element for a structural directive.
    pub attributes: Vec<TextAttribute>,
    pub inputs: Vec<BoundAttribute>,
    pub outputs: Vec<BoundEvent>,
    /// The fixed part of the structural directive.
    pub template_attributes: Vec<TextAttribute>,
    /// The bound part of the structural directive.
    pub template_inputs: Vec<BoundAttribute>,
    pub references: Vec<Reference>,
    pub variables: Vec<Variable>,
    pub children: Vec<Node>,
    pub offset: usize,
    pub i18n: Option<Meta>,
}

/// An `<ng-content>`.
#[derive(Debug)]
pub struct Content {
    pub attributes: Vec<TextAttribute>,
    /// Only in AngularDart templates: Angular has none.
    pub references: Vec<Reference>,
    pub slot: usize,
    pub children: Vec<Node>,
    pub offset: usize,
    pub i18n: Option<Meta>,
}

/// A branch of `@if`.
#[derive(Debug)]
pub struct IfBranch {
    pub expression: Option<Expr>,
    pub alias: Option<String>,
    pub children: Vec<Node>,
    pub offset: usize,
    pub i18n: Option<Meta>,
}

/// A body of `@switch`. An absent expression is `@default`.
#[derive(Debug)]
pub struct SwitchGroup {
    pub cases: Vec<Option<Expr>>,
    pub children: Vec<Node>,
    /// Where the last case starts.
    pub offset: usize,
    pub i18n: Option<Meta>,
}

/// `@for`.
#[derive(Debug)]
pub struct ForLoop {
    pub item: String,
    pub expression: Expr,
    pub track: Expr,
    /// Names and the context variables they stand for.
    pub context: Vec<Variable>,
    pub children: Vec<Node>,
    pub offset: usize,
    pub empty: Option<Vec<Node>>,
    pub empty_offset: usize,
    pub i18n: Option<Meta>,
    pub empty_i18n: Option<Meta>,
}

/// An ICU message.
#[derive(Debug)]
pub struct Icu {
    pub message: Arc<Message>,
    /// The values the message selects by.
    pub variables: Vec<(String, Expr)>,
    /// The texts of the other placeholders.
    pub placeholders: Vec<(String, Node)>,
}

/// A trigger that listens to an element, the one called `reference` or the
/// root of the placeholder.
#[derive(Debug)]
pub struct DomTrigger {
    pub reference: Option<String>,
}

/// `on viewport`.
#[derive(Debug)]
pub struct Viewport {
    pub trigger: DomTrigger,
    pub options: Option<Expr>,
}

/// What starts a `@defer` block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TriggerKind {
    Idle,
    Immediate,
    Timer,
    Hover,
    Interaction,
    Viewport,
    When,
    Never,
}

/// The triggers of one kind of a `@defer` block.
#[derive(Debug, Default)]
pub struct Triggers {
    pub idle: Option<Option<i64>>,
    pub immediate: Option<()>,
    pub timer: Option<i64>,
    pub hover: Option<DomTrigger>,
    pub interaction: Option<DomTrigger>,
    pub viewport: Option<Viewport>,
    pub when: Option<Expr>,
    /// The text of `when`.
    pub when_source: String,
    pub never: bool,
    /// Each trigger and where it starts, in the order of the source.
    pub places: Vec<(TriggerKind, usize)>,
}

impl Triggers {
    /// Whether no trigger is defined.
    pub fn is_empty(&self) -> bool {
        !self.never && self.has_only_never()
    }

    /// Whether `never` is the only trigger that can be defined.
    pub fn has_only_never(&self) -> bool {
        self.idle.is_none()
            && self.immediate.is_none()
            && self.timer.is_none()
            && self.dom().next().is_none()
            && self.when.is_none()
    }

    /// The triggers that listen to an element.
    pub fn dom(&self) -> impl Iterator<Item = &DomTrigger> {
        self.hover
            .iter()
            .chain(&self.interaction)
            .chain(self.viewport.as_ref().map(|v| &v.trigger))
    }
}

/// A secondary block of `@defer`. Times are in milliseconds.
#[derive(Debug)]
pub struct DeferBranch {
    pub children: Vec<Node>,
    pub minimum: Option<i64>,
    pub after: Option<i64>,
    pub i18n: Option<Meta>,
}

/// `@defer`.
#[derive(Debug)]
pub struct Defer {
    pub children: Vec<Node>,
    pub triggers: Triggers,
    pub prefetch: Triggers,
    pub hydrate: Triggers,
    pub placeholder: Option<DeferBranch>,
    pub loading: Option<DeferBranch>,
    pub error: Option<DeferBranch>,
    pub offset: usize,
    pub i18n: Option<Meta>,
}

/// An `@error` block of `@boundary`.
#[derive(Debug)]
pub struct BoundaryError {
    /// Names and what they stand for, `$error` or `$reset`.
    pub variables: Vec<Variable>,
    pub expression: Option<Expr>,
    pub children: Vec<Node>,
    pub i18n: Option<Meta>,
}

/// A node of a template.
#[derive(Debug)]
pub enum Node {
    Element(Element),
    Template(Template),
    Content(Content),
    Text(String),
    /// The expression and, in a message, the names of the placeholders.
    BoundText(Expr, Vec<String>),
    Icu(Box<Icu>),
    If(Vec<IfBranch>),
    Switch {
        expression: Expr,
        groups: Vec<SwitchGroup>,
    },
    For(Box<ForLoop>),
    Let {
        name: String,
        value: Expr,
        offset: usize,
    },
    Defer(Box<Defer>),
    Boundary {
        children: Vec<Node>,
        errors: Vec<BoundaryError>,
        offset: usize,
        i18n: Option<Meta>,
    },
    /// A block that cannot be generated; the component is refused.
    Unsupported(Vec<Node>),
}

impl Node {
    /// Whether the node is a text of only white space.
    pub fn is_blank(&self) -> bool {
        matches!(self, Node::Text(t) if crate::names::trim(t).is_empty())
    }

    /// Calls `f` with each list of children.
    pub fn child_lists<'a>(&'a self, mut f: impl FnMut(&'a [Node])) {
        match self {
            Node::Element(e) => f(&e.children),
            Node::Template(t) => f(&t.children),
            Node::Content(c) => f(&c.children),
            Node::If(branches) => branches.iter().for_each(|b| f(&b.children)),
            Node::Switch { groups, .. } => groups.iter().for_each(|g| f(&g.children)),
            Node::For(l) => {
                f(&l.children);
                if let Some(e) = &l.empty {
                    f(e);
                }
            }
            Node::Defer(d) => {
                f(&d.children);
                [&d.placeholder, &d.loading, &d.error]
                    .into_iter()
                    .flatten()
                    .for_each(|b| f(&b.children));
            }
            Node::Boundary {
                children, errors, ..
            } => {
                f(children);
                errors.iter().for_each(|e| f(&e.children));
            }
            Node::Unsupported(children) => f(children),
            Node::Text(_) | Node::BoundText(..) | Node::Icu(_) | Node::Let { .. } => {}
        }
    }

    /// Calls `f` with each expression of the node itself.
    pub fn expressions(&self, f: &mut impl FnMut(&Expr)) {
        match self {
            Node::Element(e) => {
                e.inputs.iter().for_each(|i| f(&i.value));
                e.outputs.iter().for_each(|o| f(&o.handler));
            }
            Node::Template(t) => {
                t.inputs
                    .iter()
                    .chain(&t.template_inputs)
                    .for_each(|i| f(&i.value));
                t.outputs.iter().for_each(|o| f(&o.handler));
            }
            Node::BoundText(a, _) | Node::Let { value: a, .. } => f(a),
            Node::If(branches) => branches
                .iter()
                .filter_map(|b| b.expression.as_ref())
                .for_each(f),
            Node::Switch { expression, groups } => {
                f(expression);
                groups.iter().flat_map(|g| &g.cases).flatten().for_each(f);
            }
            Node::For(l) => {
                f(&l.expression);
                f(&l.track);
            }
            Node::Defer(d) => [&d.triggers, &d.prefetch, &d.hydrate]
                .into_iter()
                .filter_map(|t| t.when.as_ref())
                .for_each(f),
            Node::Boundary { errors, .. } => errors
                .iter()
                .filter_map(|e| e.expression.as_ref())
                .for_each(f),
            // The official compiler ignores the expressions of ICU messages too.
            Node::Content(_) | Node::Text(_) | Node::Icu(_) | Node::Unsupported(_) => {}
        }
    }
}
