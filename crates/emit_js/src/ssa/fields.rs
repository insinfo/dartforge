//! The values a private field may hold, from every place that writes it.
//!
//! A field of type `Object?` says nothing of what it holds, but its writes do:
//! the bindings of an ngx_next view are `Object? _b2 = unset` and `_b2 = v`,
//! where `v` is a `String`. The part of the global inference of `dart2js` that
//! this answers is `FieldTypeInformation` (`inferrer/type_graph_nodes.dart`): the
//! union of the assignments. Its argument:
//!
//! * a private name is only written in its library, and in the program only by an
//!   expression with that name, a field parameter, an initializer list, the
//!   initializer of the declaration, or nothing at all (`null`);
//! * a write that resolves to a member of a class writes a field that some
//!   instantiated class has together with it: an override, or what a class
//!   inherits while it implements (or mixes in) the class of the other; any other
//!   write, `dynamic` included, reaches all of the name;
//! * what a write stores is in the set of the static type of its value, which is
//!   what the rest of the pipeline takes for granted of that value too. A field
//!   whose type is not a top type may convert it (a tear-off of `call`), so only
//!   `Object?`, `Object` and `dynamic` are asked;
//! * JavaScript writes, with any value, a field that a wrapper exports
//!   (`@JSExport` may be on a private field): such a field is not asked;
//! * a compound assignment, an increment and a `for`-`in` variable are not read:
//!   such a field has the set of its declared type.

use crate::ctx::Ctx;
use crate::field_writes::Key;
use crate::module::FieldForm;
use dartforge_elements::model::{Element, UnitId, VariableId, VariableRef};
use dartforge_frontend::ast::{
    self, AssignOp, BinaryOp, CollectionElement, ExprId, ExprKind, ForInTarget, StmtKind,
};
use dartforge_js_ir::value::{Classes, Value};
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::table::{Type, TypeId};
use rustc_hash::FxHashMap;

/// The fields whose set is smaller than the one of their type.
pub(super) fn values(
    ctx: &Ctx,
    classes: &Classes,
    declared: &dyn Fn(TypeId) -> Value,
) -> FxHashMap<VariableId, Value> {
    let program = ctx.program;
    let mut asked: FxHashMap<Key, Vec<VariableId>> = FxHashMap::default();
    let mut found: FxHashMap<VariableId, Value> = FxHashMap::default();
    let reader = Reader { ctx, declared };
    for (i, v) in program.variables.iter().enumerate() {
        let f = VariableId(i as u32);
        let (
            Some(c),
            VariableRef::Field {
                unit,
                member,
                index,
            },
        ) = (v.class, v.node)
        else {
            continue;
        };
        if v.static_
            || v.late
            || v.external
            || program.library(v.library).is_sdk
            || !ctx.interner.resolve(v.name).starts_with('_')
            || ctx
                .field_writes()
                .written_by_javascript(&(Some(v.library), v.name))
            || !is_open(ctx, classes, f)
            || crate::module::field_form(ctx, c, f) != FieldForm::Plain
        {
            continue;
        }
        let ast::MemberKind::Field(list) = &program.unit(unit).ast.member(member).kind else {
            continue;
        };
        let initial = match list.variables.get(index).and_then(|d| d.initializer) {
            Some(e) => reader.value(unit, e),
            None => Value::NULL,
        };
        asked.entry((Some(v.library), v.name)).or_default().push(f);
        found.insert(f, initial);
    }
    if asked.is_empty() {
        return found;
    }
    for (i, u) in program.units.iter().enumerate() {
        let unit = UnitId(i as u32);
        let library = program.unit(unit).library;
        if program.library(library).is_sdk {
            continue;
        }
        let ast = &u.ast;
        let mut write = |key: Key, target: Option<&Resolved>, stored: Value| {
            let Some(fields) = asked.get(&key) else {
                return;
            };
            // The class that declares the field or the setter: the object is one of
            // its instances.
            let to = match target {
                Some(Resolved::Member { member, .. }) => match member {
                    MemberRef::Variable(v) => program.variable(*v).class,
                    MemberRef::Function(f) => program.function(*f).class,
                },
                _ => None,
            };
            for f in fields {
                let class = program.variable(*f).class;
                // An object may have both: a mixin, or a field inherited by a
                // class that implements the one the write names.
                let reached = match (class, to) {
                    (Some(c), Some(to)) => {
                        c == to || !classes.disjoint(classes.instances(c), classes.instances(to))
                    }
                    _ => true,
                };
                if reached && let Some(v) = found.get_mut(f) {
                    *v = classes.union(*v, stored);
                }
            }
        };
        let resolved = ctx.bodies.units.get(i);
        // The name that the target `e` writes, and what it resolves to.
        let target = |mut e: ExprId| loop {
            match &ast.expr(e).kind {
                ExprKind::Parenthesized(x) => e = *x,
                ExprKind::Identifier(n) | ExprKind::Property { name: n, .. } => {
                    let r = resolved.and_then(|r| r.get_resolved(e));
                    return match r {
                        Some(Resolved::Local(_) | Resolved::Parameter { .. }) => None,
                        r => Some(((Some(library), n.sym), r)),
                    };
                }
                _ => return None,
            }
        };
        let any = classes.any();
        let mut loops = Vec::new();
        for x in &ast.exprs {
            match &x.kind {
                ExprKind::Assign {
                    op,
                    target: t,
                    value,
                } => {
                    if let Some((key, r)) = target(*t)
                        && asked.contains_key(&key)
                    {
                        let stored = match op {
                            AssignOp::Assign | AssignOp::Compound(BinaryOp::IfNull) => {
                                reader.value(unit, *value)
                            }
                            _ => any,
                        };
                        write(key, r, stored);
                    }
                }
                ExprKind::Unary {
                    op:
                        ast::UnaryOp::PrefixInc
                        | ast::UnaryOp::PrefixDec
                        | ast::UnaryOp::PostfixInc
                        | ast::UnaryOp::PostfixDec,
                    operand,
                } => {
                    if let Some((key, r)) = target(*operand) {
                        write(key, r, any);
                    }
                }
                ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } => {
                    elements.iter().for_each(|e| loop_targets(e, &mut loops));
                }
                _ => {}
            }
        }
        for s in &ast.stmts {
            if let StmtKind::ForIn {
                target: ForInTarget::Expression(t),
                ..
            } = &s.kind
            {
                loops.push(*t);
            }
        }
        for t in loops {
            if let Some((key, r)) = target(t) {
                write(key, r, any);
            }
        }
        for m in &ast.members {
            let ast::MemberKind::Constructor(c) = &m.kind else {
                continue;
            };
            for p in c.parameters.iter().filter(|p| p.this_) {
                if let Some(n) = p.name {
                    write((Some(library), n.sym), None, any);
                }
            }
            for i in &c.initializers {
                if let ast::Initializer::Field { name, value, .. } = i {
                    write((Some(library), name.sym), None, reader.value(unit, *value));
                }
            }
        }
    }
    found.retain(|_, v| !classes.is_in(any_but_null(classes), *v));
    found
}

fn any_but_null(classes: &Classes) -> Value {
    classes.any().without(dartforge_js_ir::value::kind::NULL)
}

/// The type of the field is a top type.
fn is_open(ctx: &Ctx, classes: &Classes, f: VariableId) -> bool {
    let data = &ctx.outline.variables[f.0 as usize];
    let Some(t) = data.declared_type.or(data.inferred) else {
        return false;
    };
    let t = ctx.table.canonical(t);
    matches!(ctx.table.get(t), Type::Dynamic)
        || matches!(ctx.table.get(t), Type::Interface { class, .. } if *class == classes.object())
}

fn loop_targets(e: &CollectionElement, out: &mut Vec<ExprId>) {
    match e {
        CollectionElement::If { then, else_, .. } => {
            loop_targets(then, out);
            if let Some(e) = else_ {
                loop_targets(e, out);
            }
        }
        CollectionElement::For { body, .. } => loop_targets(body, out),
        CollectionElement::ForIn { target, body, .. } => {
            if let ForInTarget::Expression(t) = target {
                out.push(*t);
            }
            loop_targets(body, out);
        }
        _ => {}
    }
}

struct Reader<'r, 'a> {
    ctx: &'r Ctx<'a>,
    declared: &'r dyn Fn(TypeId) -> Value,
}

impl Reader<'_, '_> {
    /// The set of the static type of `e`; that of its initializer for a constant.
    fn value(&self, unit: UnitId, e: ExprId) -> Value {
        let program = self.ctx.program;
        let (mut unit, mut e) = (unit, e);
        // A constant that names another: no cycle in a valid program.
        for _ in 0..8 {
            let kind = &program.unit(unit).ast.expr(e).kind;
            if let ExprKind::Parenthesized(x) = kind {
                e = *x;
                continue;
            }
            if !matches!(kind, ExprKind::Identifier(_) | ExprKind::Property { .. }) {
                break;
            }
            let r = (self.ctx.bodies.units.get(unit.0 as usize)).and_then(|b| b.get_resolved(e));
            let v = match r {
                Some(Resolved::Element(Element::Variable(v))) => *v,
                Some(Resolved::Member {
                    member: MemberRef::Variable(v),
                    ..
                }) => *v,
                _ => break,
            };
            let variable = program.variable(v);
            if !variable.const_ {
                break;
            }
            let (u, list, index) = match variable.node {
                VariableRef::TopLevel { unit, decl, index } => {
                    match &program.unit(unit).ast.decl(decl).kind {
                        ast::DeclKind::Variables(l) => (unit, l, index),
                        _ => break,
                    }
                }
                VariableRef::Field {
                    unit,
                    member,
                    index,
                } => match &program.unit(unit).ast.member(member).kind {
                    ast::MemberKind::Field(l) => (unit, l, index),
                    _ => break,
                },
                _ => break,
            };
            let Some(x) = list.variables.get(index).and_then(|d| d.initializer) else {
                break;
            };
            (unit, e) = (u, x);
        }
        let types = self.ctx.bodies.units.get(unit.0 as usize);
        match types.and_then(|t| t.get_type(e)) {
            Some(t) => (self.declared)(t),
            // Not inferred: nothing is known.
            None => (self.declared)(self.ctx.core.dynamic_),
        }
    }
}
