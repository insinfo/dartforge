//! What a compiler refuses in a constant before it evaluates it.
//!
//! The front end looks at the form of a constant while it builds the expression: every use
//! of `constantContext` in `pkg/front_end/lib/src/kernel/body_builder.dart` and
//! `expression_generator.dart` of 3.14.5. It evaluates the constant later, and then only
//! what the chosen sides of `?:`, `&&`, `||`, `??` and `if` reach. So the side that is not
//! chosen may have an evaluation that would fail (`1 ~/ 0`) or that no constant can have
//! (`'a'.isEmpty`, `list[0]`, a static field that is not `const`), but not a call, a
//! closure, an assignment or a variable that is not `const`.

use super::evaluation::Engine;
use crate::resolved::{MemberRef, Resolved};
use dartforge_diagnostics::Span;
use dartforge_elements::model::{Element, FunctionElementId, FunctionKind, UnitId};
use dartforge_frontend::ast::{self, CollectionElement, ExprId, ExprKind};

/// Where an expression is.
#[derive(Clone, Copy)]
pub(super) struct Place {
    /// In an initializer of a `const` constructor, which reads the parameters.
    pub constructor: bool,
    /// The creations and the literals have a `const` that is not written. Not so in a
    /// default value and in the initializer of a field or of a `const` constructor.
    pub in_const: bool,
    /// What is written with `const` is a constant of its own, with its own verification.
    pub apart: bool,
}

impl Place {
    /// The place of the parts of what is written with `const` in this one.
    fn inside(self, const_: bool) -> Self {
        Self {
            constructor: self.constructor && !const_,
            in_const: self.in_const || const_,
            apart: self.apart,
        }
    }
}

/// The parts of `e`, in the order of the text, that no constant may have.
pub(super) fn refused(m: &Engine<'_>, u: UnitId, e: ExprId, place: Place) -> Vec<Span> {
    let mut f = Forms {
        m,
        u,
        a: m.ast(u),
        nodes: Vec::new(),
    };
    f.expr(e, place);
    f.nodes
}

struct Forms<'m, 'a> {
    m: &'m Engine<'a>,
    u: UnitId,
    a: &'a ast::Ast,
    nodes: Vec<Span>,
}

impl Forms<'_, '_> {
    fn refuse(&mut self, e: ExprId) {
        self.nodes.push(self.a.expr(e).span);
    }

    fn all(&mut self, parts: impl IntoIterator<Item = ExprId>, place: Place) {
        for x in parts {
            self.expr(x, place);
        }
    }

    fn expr(&mut self, e: ExprId, place: Place) {
        let a = self.a;
        match &a.expr(e).kind {
            ExprKind::Int(_)
            | ExprKind::Double(_)
            | ExprKind::Bool(_)
            | ExprKind::Null
            | ExprKind::Symbol(_)
            | ExprKind::CascadeTarget
            | ExprKind::DotShorthand { .. } => {}
            ExprKind::String(text) => {
                for p in text.parts.iter() {
                    if let ast::StringPart::Interpolation(x) = p {
                        self.expr(*x, place);
                    }
                }
            }
            ExprKind::Identifier(_) => {
                if !self.constant_name(e, place) {
                    self.refuse(e);
                }
            }
            ExprKind::Parenthesized(x) => self.expr(*x, place),
            ExprKind::List {
                const_, elements, ..
            }
            | ExprKind::SetOrMap {
                const_, elements, ..
            } => {
                if *const_ && place.apart {
                    return;
                }
                if !(*const_ || place.in_const) {
                    self.refuse(e);
                }
                for x in elements.iter() {
                    self.element(x, place.inside(*const_));
                }
            }
            ExprKind::Record {
                const_,
                positional,
                named,
            } => {
                if *const_ && place.apart {
                    return;
                }
                let place = place.inside(*const_);
                self.all(positional.iter().copied(), place);
                self.all(named.iter().map(|(_, x)| *x), place);
            }
            ExprKind::InstanceCreation {
                keyword,
                ty,
                constructor,
                arguments,
            } => {
                let name = self
                    .m
                    .program
                    .written_constructor(self.u, *ty, *constructor);
                let name = name.map(|n| n.sym);
                let const_ = match self.m.resolved(self.u, e) {
                    Some(Resolved::Constructor(f)) => Some(self.is_const(*f)),
                    _ => match self.m.forwarded_constructor(self.u, e, name) {
                        Some((_, t)) => Some(self.m.forwards_const(t)),
                        None => (self.m.created_extension_primary(self.u, e, name))
                            .map(|(_, const_)| const_),
                    },
                };
                match keyword {
                    Some(ast::CreationKeyword::New) => self.refuse(e),
                    Some(ast::CreationKeyword::Const) => {
                        self.creation(e, const_, true, arguments, place)
                    }
                    None => self.creation(e, const_, false, arguments, place),
                }
            }
            ExprKind::Call { target, arguments } => {
                let (u, m) = (self.u, self.m);
                let const_ = match m.resolved(u, e) {
                    Some(Resolved::Constructor(f)) => Some(self.is_const(*f)),
                    _ => match m.forwarded_call(u, e, *target) {
                        Some((_, t)) => Some(m.forwards_const(t)),
                        None => m.called_extension_primary(u, *target).map(|(_, c)| c),
                    },
                };
                if m.behind_deferred_prefix(u, *target) {
                    self.refuse(*target);
                } else if let ExprKind::DotShorthand {
                    const_: keyword, ..
                } = a.expr(*target).kind
                {
                    // `.id(…)` is known to be a creation or a call only later, with its
                    // context: what it lacks is an error of who evaluates it.
                    if keyword && place.apart {
                        return;
                    }
                    if const_ == Some(false) && (keyword || place.in_const) {
                        self.refuse(e);
                    }
                    let place = place.inside(keyword);
                    self.all(arguments.args.iter().map(|x| x.value), place);
                } else if const_.is_some() {
                    self.creation(e, const_, false, arguments, place);
                } else if m.core_identical(u, *target) {
                    self.all(arguments.args.iter().map(|x| x.value), place);
                } else {
                    self.refuse(e);
                }
            }
            ExprKind::Property { target, name, .. } => {
                if self.m.behind_deferred_prefix(self.u, e) {
                    self.refuse(e);
                } else if self.names_a_library(*target) {
                    if !self.constant_name(e, place) {
                        self.refuse(e);
                    }
                } else if !self.names_a_declaration(*target) {
                    if self.m.interner.resolve(name.sym) != "length" && self.is_a_read(*target) {
                        self.refuse(e);
                    } else {
                        self.expr(*target, place);
                    }
                }
            }
            ExprKind::TypeArguments { target, .. } => {
                if self.m.behind_deferred_prefix(self.u, e) {
                    self.refuse(e);
                } else if !self.names_a_declaration(*target) {
                    self.expr(*target, place);
                }
            }
            ExprKind::Index { target, index, .. } => self.all([*target, *index], place),
            ExprKind::Unary { operand, .. } => self.expr(*operand, place),
            ExprKind::Binary { left, right, .. } => self.all([*left, *right], place),
            ExprKind::Conditional {
                condition,
                then,
                else_,
            } => self.all([*condition, *then, *else_], place),
            ExprKind::Is { value, .. } | ExprKind::As { value, .. } | ExprKind::Await(value) => {
                self.expr(*value, place)
            }
            ExprKind::Cascade {
                target, sections, ..
            } => {
                self.expr(*target, place);
                self.all(sections.iter().copied(), place);
            }
            ExprKind::Switch { value, cases } => {
                self.expr(*value, place);
                for case in cases.iter() {
                    self.all(case.guard, place);
                    self.expr(case.body, place);
                }
            }
            ExprKind::This
            | ExprKind::Super
            | ExprKind::FunctionExpression(_)
            | ExprKind::Assign { .. }
            | ExprKind::PatternAssign { .. }
            | ExprKind::Throw(_)
            | ExprKind::Rethrow => self.refuse(e),
        }
    }

    /// The creation `e` by a constructor that is `const` or not (`None`: one that does not
    /// exist, which has an error of its own).
    fn creation(
        &mut self,
        e: ExprId,
        const_: Option<bool>,
        keyword: bool,
        arguments: &ast::Arguments,
        place: Place,
    ) {
        if keyword && place.apart {
            return;
        }
        if const_ == Some(false) || !(keyword || place.in_const) {
            self.refuse(e);
        }
        let place = place.inside(keyword);
        self.all(arguments.args.iter().map(|x| x.value), place);
    }

    fn element(&mut self, x: &CollectionElement, place: Place) {
        match x {
            CollectionElement::Expression(x)
            | CollectionElement::NullAwareExpression(x)
            | CollectionElement::Spread { value: x, .. } => self.expr(*x, place),
            CollectionElement::MapEntry { key, value, .. } => self.all([*key, *value], place),
            CollectionElement::If {
                condition,
                case_pattern: None,
                then,
                else_,
                ..
            } => {
                self.expr(*condition, place);
                self.element(then, place);
                if let Some(x) = else_ {
                    self.element(x, place);
                }
            }
            CollectionElement::If { .. }
            | CollectionElement::For { .. }
            | CollectionElement::ForIn { .. } => {
                self.nodes.push(self.m.element_span(self.u, x));
            }
        }
    }

    fn is_const(&self, constructor: FunctionElementId) -> bool {
        let program = self.m.program;
        program.function(program.public(constructor)).const_
    }

    /// `e` is the prefix of an import.
    fn names_a_library(&self, e: ExprId) -> bool {
        matches!(
            self.m.resolved(self.u, e),
            Some(Resolved::Prefix(_) | Resolved::Element(Element::Prefix(..)))
        )
    }

    /// `e` is a class, an alias or an extension, with type arguments or not: what it
    /// declares is read without a look at its form, `const` or not.
    fn names_a_declaration(&self, e: ExprId) -> bool {
        let e = match &self.a.expr(e).kind {
            ExprKind::TypeArguments { target, .. } => *target,
            _ => e,
        };
        matches!(
            self.m.resolved(self.u, e),
            Some(Resolved::Element(
                Element::Class(_) | Element::Typedef(_) | Element::Extension(_)
            ))
        )
    }

    /// Whether the front end has `e` as something that it can still read, write or call (a
    /// `Generator`) and not as a value. Of a member of such a one only `length` is read in
    /// a constant; that of a value has no such check.
    fn is_a_read(&self, e: ExprId) -> bool {
        match &self.a.expr(e).kind {
            ExprKind::Identifier(_)
            | ExprKind::Parenthesized(_)
            | ExprKind::Index { .. }
            | ExprKind::This
            | ExprKind::Super => true,
            // The tear-off of a constructor is a value.
            ExprKind::Property { .. } => {
                !matches!(
                    self.m.resolved(self.u, e),
                    Some(Resolved::Constructor(_) | Resolved::ForwardedConstructor { .. })
                ) && self.m.extension_primary_tearoff(self.u, e).is_none()
            }
            // `X(a)`, which says the extension of the member.
            ExprKind::Call { target, .. } => matches!(
                self.m.resolved(self.u, *target),
                Some(Resolved::Element(Element::Extension(_)))
            ),
            _ => false,
        }
    }

    /// A name without a receiver, or after the prefix of an import, that a constant may
    /// have: a constant, a function, a type or, in a constructor, a parameter.
    fn constant_name(&self, e: ExprId, place: Place) -> bool {
        let (m, u) = (self.m, self.u);
        match m.resolved(u, e) {
            Some(Resolved::Parameter { .. }) => place.constructor,
            Some(Resolved::Local(_)) => place.constructor || m.constant_local(u, e),
            Some(
                Resolved::Element(Element::Variable(v))
                | Resolved::Member {
                    member: MemberRef::Variable(v),
                    ..
                },
            ) => m.program.variable(*v).const_,
            Some(
                Resolved::Element(Element::Function(f))
                | Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                }
                | Resolved::ExtensionMember { member: f, .. },
            ) => {
                let f = m.program.function(*f);
                if super::enum_values_owner(m.program, f).is_some() {
                    return true;
                }
                match f.kind {
                    FunctionKind::ImplicitAccessor => {
                        f.variable.is_some_and(|v| m.program.variable(v).const_)
                    }
                    FunctionKind::Function => {
                        f.static_ || f.class.is_none() && f.extension.is_none()
                    }
                    _ => false,
                }
            }
            Some(
                Resolved::Element(Element::Class(_) | Element::Typedef(_))
                | Resolved::TypeParameter(_),
            ) => true,
            _ => m.core_type_literal(u, e).is_some(),
        }
    }
}
