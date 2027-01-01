//! The libraries whose bodies the constants of some others need.
//!
//! The evaluation reads, of a constant of another library, its initializer and,
//! of a `const` constructor, its parameters and initializers and the fields of
//! its class, and the same of the superclasses. Without the bodies of that
//! library the value is unknown, and an error that depends on it is missed.
//! [`Citations`] follows exactly those pieces: the other expressions of a cited
//! library cite constants that nobody evaluates here, and following them would
//! reach most of a program (each component of an application cites its
//! children's definitions, for instance).
//!
//! A constructor also has the default values that its `super.x` take from the
//! constructors above ([`crate::super_parameters`]).

use crate::BodyRef;
use crate::resolved::{BodyTypes, MemberRef, Resolved};
use crate::super_parameters::{declaration, written_default};
use dartforge_diagnostics::Span;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionRef, LibraryId, Program, UnitId,
    VariableId, VariableRef,
};
use dartforge_frontend::ast;
use dartforge_intern::Interner;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// What an expression cites whose value is in a declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Cited {
    /// The initializer of a `const` variable.
    Variable(VariableId),
    /// The `const` constructors of a class and its fields; of an enum, also its
    /// constants.
    Class(ClassId),
    /// The default value of a parameter of a constructor, by its index.
    Default(FunctionElementId, usize),
}

/// The walk over the constants that some libraries cite, across libraries.
#[derive(Debug, Default)]
pub struct Citations {
    seen: HashSet<Cited>,
    /// Cited, and not looked at yet: the bodies may be missing.
    pending: Vec<Cited>,
    /// The libraries with every expression looked at from the start.
    whole: HashSet<LibraryId>,
    /// The same as `pending`, of the SDK, when the walk is over the SDK
    /// ([`Citations::of_sdk`]).
    sdk: Option<Vec<Cited>>,
}

impl Citations {
    /// The constants that the expressions of the libraries `of` cite. `bodies`
    /// has their bodies.
    pub fn new(
        program: &Program,
        interner: &Interner,
        bodies: &BodyTypes,
        of: &[LibraryId],
    ) -> Citations {
        Citations::walk(program, interner, bodies, of, None)
    }

    /// The constants of the SDK that the expressions of the libraries `of`
    /// cite; the walk goes on with [`Citations::follow_sdk`].
    pub fn of_sdk(
        program: &Program,
        interner: &Interner,
        bodies: &BodyTypes,
        of: &[LibraryId],
    ) -> Citations {
        Citations::walk(program, interner, bodies, of, Some(Vec::new()))
    }

    fn walk(
        program: &Program,
        interner: &Interner,
        bodies: &BodyTypes,
        of: &[LibraryId],
        sdk: Option<Vec<Cited>>,
    ) -> Citations {
        let mut c = Citations {
            whole: of.iter().copied().collect(),
            sdk,
            ..Citations::default()
        };
        for (i, k) in program.classes.iter().enumerate() {
            let id = ClassId(i as u32);
            if c.whole.contains(&k.library) && has_const_constructor(program, id) {
                c.superclasses(program, id);
            }
            if c.whole.contains(&k.library) {
                for (_, f) in k.constructors() {
                    c.defaults(program, interner, f);
                }
            }
        }
        for &lib in of {
            for &u in &program.library(lib).units {
                c.expressions(program, bodies, u, None);
            }
            for &u in &program.library(lib).units {
                for m in &program.unit(u).ast.members {
                    if let ast::MemberKind::Constructor(k) = &m.kind {
                        c.redirect(program, u, k);
                    }
                }
            }
        }
        c
    }

    /// The libraries of the constants still to be looked at, in the program's
    /// order. The walk goes on ([`Citations::follow`]) when the bodies of all of
    /// them are there; it is over when there is none.
    pub fn libraries(&self, program: &Program) -> Vec<LibraryId> {
        let libs: BTreeSet<u32> = (self.pending.iter())
            .map(|c| library_of(program, *c).0)
            .collect();
        libs.into_iter().map(LibraryId).collect()
    }

    /// Looks at the constants cited so far, whose libraries
    /// ([`Citations::libraries`]) have their bodies in `bodies`.
    pub fn follow(&mut self, program: &Program, bodies: &BodyTypes) {
        let pending = std::mem::take(&mut self.pending);
        self.follow_each(program, bodies, pending);
    }

    /// Looks at the constants of the SDK cited so far, whose declarations
    /// ([`Citations::sdk_pieces`]) have their bodies in `bodies`.
    pub fn follow_sdk(&mut self, program: &Program, bodies: &BodyTypes) {
        let pending = self.sdk.as_mut().map(std::mem::take).unwrap_or_default();
        self.follow_each(program, bodies, pending);
    }

    /// The declarations of the SDK that hold the constants still to be looked
    /// at: the initializers and the `const` constructors.
    pub fn sdk_pieces(&self, program: &Program) -> Vec<BodyRef> {
        let mut pieces = Vec::new();
        for cited in self.sdk.iter().flatten() {
            match *cited {
                Cited::Variable(v) => pieces.push(BodyRef::Variable(v)),
                Cited::Default(f, _) => pieces.push(BodyRef::Function(f)),
                Cited::Class(k) => {
                    let class = program.class(k);
                    let constructors = class.constructors().into_iter().map(|(_, f)| f);
                    let constant = constructors.filter(|&f| program.function(f).const_);
                    pieces.extend(constant.map(BodyRef::Function));
                    let fields = (class.fields.iter())
                        .filter(|&&v| !program.variable(v).static_ && has_initializer(program, v));
                    let variables = fields.chain(&class.enum_constants);
                    pieces.extend(variables.map(|&v| BodyRef::Variable(v)));
                }
            }
        }
        pieces
    }

    fn follow_each(&mut self, program: &Program, bodies: &BodyTypes, pending: Vec<Cited>) {
        let mut spans: BTreeMap<u32, Vec<Span>> = BTreeMap::new();
        for cited in pending {
            match cited {
                Cited::Variable(v) => {
                    if let Some((u, span)) = variable_span(program, v) {
                        spans.entry(u.0).or_default().push(span);
                    }
                }
                Cited::Class(k) => self.class(program, k, &mut spans),
                Cited::Default(f, i) => {
                    if let Some((u, span)) = default_span(program, f, i) {
                        spans.entry(u.0).or_default().push(span);
                    }
                }
            }
        }
        for (u, mut of_unit) in spans {
            // Disjoint and in order, to find the one around an expression.
            of_unit.sort_by_key(|s| (s.start, std::cmp::Reverse(s.end)));
            let mut outer: Vec<Span> = Vec::new();
            for s in of_unit {
                if outer.last().is_none_or(|o| s.end > o.end) {
                    outer.push(s);
                }
            }
            self.expressions(program, bodies, UnitId(u), Some(&outer));
        }
    }

    /// Cites what the expressions of `unit` resolved to: all of them, or those
    /// inside one of `spans`.
    fn expressions(
        &mut self,
        program: &Program,
        bodies: &BodyTypes,
        unit: UnitId,
        spans: Option<&[Span]>,
    ) {
        let Some(b) = bodies.units.get(unit.0 as usize) else {
            return;
        };
        for (i, e) in program.unit(unit).ast.exprs.iter().enumerate() {
            if let Some(spans) = spans {
                let after = spans.partition_point(|s| s.start <= e.span.start);
                if after == 0 || spans[after - 1].end < e.span.end {
                    continue;
                }
            }
            match b.get_resolved(ast::ExprId(i as u32)) {
                Some(Resolved::Element(Element::Variable(v)))
                | Some(Resolved::Member {
                    member: MemberRef::Variable(v),
                    ..
                }) => self.variable(program, *v),
                Some(Resolved::Element(Element::Function(f)))
                | Some(Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                }) => self.function(program, *f),
                Some(Resolved::Constructor(f)) => {
                    let fe = program.function(*f);
                    if let (true, Some(k)) = (fe.const_, fe.class) {
                        self.cite(program, Cited::Class(k));
                    }
                }
                // A creation through a constructor that a mixin application
                // forwards has no resolution: its class does (`E(1)`), or is
                // written as a type (`const E(1)`).
                Some(Resolved::Element(el @ (Element::Class(_) | Element::Typedef(_)))) => {
                    self.application(program, class_of(program, *el, 0));
                }
                None => {
                    if let ast::ExprKind::InstanceCreation { ty, .. } = &e.kind {
                        self.application(program, written_class(program, unit, *ty, 0));
                    }
                }
                _ => {}
            }
        }
    }

    /// Cites `class` when it is a mixin application with a `const` constructor
    /// to forward.
    fn application(&mut self, program: &Program, class: Option<ClassId>) {
        if let Some(k) = class.filter(|&k| {
            program.class(k).kind == ClassKind::MixinApplication
                && has_const_constructor(program, k)
        }) {
            self.cite(program, Cited::Class(k));
        }
    }

    fn variable(&mut self, program: &Program, v: VariableId) {
        let var = program.variable(v);
        if matches!(var.node, VariableRef::EnumConstant { .. })
            && let Some(k) = var.class
        {
            self.cite(program, Cited::Class(k));
        } else if var.const_ {
            self.cite(program, Cited::Variable(v));
        }
    }

    fn function(&mut self, program: &Program, f: FunctionElementId) {
        let fe = program.function(f);
        if let Some(v) = fe.variable {
            self.variable(program, v);
        } else if let Some(k) = super::enum_values_owner(program, fe) {
            self.cite(program, Cited::Class(k));
        }
    }

    /// The pieces of class `k` that the creation of a constant reads.
    fn class(&mut self, program: &Program, k: ClassId, spans: &mut BTreeMap<u32, Vec<Span>>) {
        self.superclasses(program, k);
        let class = program.class(k);
        for (_, f) in class.constructors() {
            let fe = program.function(f);
            let (true, FunctionRef::Constructor { unit, member }) = (fe.const_, fe.node) else {
                continue;
            };
            let m = program.unit(unit).ast.member(member);
            spans.entry(unit.0).or_default().push(m.span);
            if let ast::MemberKind::Constructor(c) = &m.kind {
                self.redirect(program, unit, c);
            }
        }
        let fields = (class.fields.iter()).filter(|v| !program.variable(**v).static_);
        for &v in fields.chain(&class.enum_constants) {
            if let Some((u, span)) = variable_span(program, v) {
                spans.entry(u.0).or_default().push(span);
            }
        }
    }

    /// A constructor calls that of the superclass without naming it.
    fn superclasses(&mut self, program: &Program, k: ClassId) {
        let class = program.class(k);
        for &s in class.supertype_class.iter().chain(&class.mixin_classes) {
            self.cite(program, Cited::Class(s));
        }
    }

    /// The default values that the parameters `super.x` of `f` take.
    fn defaults(&mut self, program: &Program, interner: &Interner, f: FunctionElementId) {
        let Some(k) = declaration(program, f) else {
            return;
        };
        for (i, p) in k.parameters.iter().enumerate() {
            if p.super_
                && p.default_value.is_none()
                && let Some((owner, j)) = written_default(program, interner, f, i)
            {
                self.cite(program, Cited::Default(owner, j));
            }
        }
    }

    /// The target of `const factory C() = D.name;`, which is written as a type.
    fn redirect(&mut self, program: &Program, unit: UnitId, c: &ast::Constructor) {
        let Some(r) = c.redirect.as_ref().filter(|_| c.const_) else {
            return;
        };
        if let Some(k) = written_class(program, unit, r.ty, 0) {
            self.cite(program, Cited::Class(k));
        }
    }

    fn cite(&mut self, program: &Program, cited: Cited) {
        let lib = library_of(program, cited);
        if self.whole.contains(&lib) {
            return;
        }
        // The other walk sees the constants of the SDK.
        let pending = match (&mut self.sdk, program.library(lib).is_sdk) {
            (None, false) => &mut self.pending,
            (Some(sdk), true) => sdk,
            _ => return,
        };
        if self.seen.insert(cited) {
            pending.push(cited);
        }
    }
}

/// Whether `k` declares a `const` constructor, or forwards one.
fn has_const_constructor(program: &Program, k: ClassId) -> bool {
    program.constructors_class(k).is_some_and(|k| {
        let mut constructors = program.class(k).constructors.values();
        constructors.any(|f| program.function(*f).const_)
    })
}

/// The class that the written type `ty` of `unit` names, also through type
/// aliases: `p.D`, `D` or `D.name` (the last two may read as the same thing).
fn written_class(
    program: &Program,
    unit: UnitId,
    ty: ast::TypeId,
    depth: usize,
) -> Option<ClassId> {
    let ast::TypeKind::Named { name, .. } = &program.unit(unit).ast.ty(ty).kind else {
        return None;
    };
    let of_prefix = match &name[..] {
        [p, n, ..] => program.lookup_prefixed_in_unit(unit, p.sym, n.sym),
        _ => None,
    };
    let binding = of_prefix.or_else(|| program.lookup_in_unit(unit, name.first()?.sym));
    class_of(program, binding?.getter?, depth)
}

/// The class that `el` is, or that it is an alias of. A cycle of aliases, an
/// error reported elsewhere, ends at the 64th.
fn class_of(program: &Program, el: Element, depth: usize) -> Option<ClassId> {
    match el {
        Element::Class(k) => Some(k),
        Element::Typedef(td) if depth < 64 => {
            let decl = program.typedef(td).decl;
            match &program.unit(decl.unit).ast.decl(decl.decl).kind {
                ast::DeclKind::Typedef(ast::TypedefDecl {
                    kind: ast::TypedefKind::Alias(ty),
                    ..
                }) => written_class(program, decl.unit, *ty, depth + 1),
                _ => None,
            }
        }
        _ => None,
    }
}

fn library_of(program: &Program, cited: Cited) -> LibraryId {
    match cited {
        Cited::Variable(v) => program.variable(v).library,
        Cited::Class(k) => program.class(k).library,
        Cited::Default(f, _) => program.function(f).library,
    }
}

/// Where the default value of the parameter `i` of the constructor `f` is.
fn default_span(program: &Program, f: FunctionElementId, i: usize) -> Option<(UnitId, Span)> {
    let FunctionRef::Constructor { unit, .. } = program.function(f).node else {
        return None;
    };
    let value = declaration(program, f)?.parameters.get(i)?.default_value?;
    Some((unit, program.unit(unit).ast.expr(value).span))
}

fn has_initializer(program: &Program, v: VariableId) -> bool {
    variable_span(program, v).is_some()
}

/// Where the initializer of `v` is (of an enum constant, its arguments).
fn variable_span(program: &Program, v: VariableId) -> Option<(UnitId, Span)> {
    let of_list = |u: UnitId, list: &ast::VariableList, index: usize| {
        let e = list.variables.get(index)?.initializer?;
        Some((u, program.unit(u).ast.expr(e).span))
    };
    match program.variable(v).node {
        VariableRef::TopLevel { unit, decl, index } => {
            match &program.unit(unit).ast.decl(decl).kind {
                ast::DeclKind::Variables(l) => of_list(unit, l, index),
                _ => None,
            }
        }
        VariableRef::Field {
            unit,
            member,
            index,
        } => match &program.unit(unit).ast.member(member).kind {
            ast::MemberKind::Field(l) => of_list(unit, l, index),
            _ => None,
        },
        VariableRef::EnumConstant { unit, decl, index } => {
            match &program.unit(unit).ast.decl(decl).kind {
                ast::DeclKind::Enum(e) => e.constants.get(index).map(|c| (unit, c.span)),
                _ => None,
            }
        }
        _ => None,
    }
}
