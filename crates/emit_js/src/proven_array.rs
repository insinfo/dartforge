//! Production profile: lists that can only be JavaScript arrays, proven by
//! the flow of values (`docs/JS-PRODUCAO-VELOCIDADE.md` §16.5).
//!
//! `List` has other implementations in almost every program (`CastList`,
//! `CodeUnits`, the wrappers of `package:web`), so the world cannot say that
//! every `List` is a `JSArray` and `list.length`, `list[i]` and `list.add(v)`
//! go through the extension members (`list[dartx.length]`). `dart2js` follows
//! the values instead: a list made by a literal and kept in a final variable
//! is a growable `JSArray`, and it writes `list.length`, `list[i]` and
//! `list.push(v)`. Here, a read of
//!
//! * a final (not `late`, not `const`, not `external`) top-level variable or
//!   static field whose initializer is a non-`const` list literal;
//! * a final instance field with such an initializer, stored as a plain
//!   property (not overridden, not overriding, not of a mixin:
//!   [`crate::accessor_inline::stable_field`]), read from `this` (implicit
//!   or explicit), whose dynamic class is a subclass of the declaring one,
//!   or from a receiver whose static class and every class below it reach
//!   only this declaration ([`crate::accessor_inline::single_target`]: no
//!   other class declares the name, no mixin, no `noSuchMethod`);
//! * a final local with such an initializer
//!
//! has the static type `JSArray<E>` for the native paths that already exist
//! for receivers the world proves arrays (`length`, `isEmpty`,
//! `isNotEmpty`, the index read, the indexed `for`-in), and `add(v)` on it is
//! `push(v)`: a list literal is growable, nothing makes an existing array
//! fixed or unmodifiable, and the argument has the static type of the
//! elements, which is the array's reified one. For that, the reified type
//! must be the static one: a literal with explicit type arguments under a
//! declared type (`final List<num> xs = <int>[]`) is left out. The refined
//! type is only used for those decisions; the type of the read stays the
//! declared one (the inference of other literals and the reified types keep
//! seeing `List<E>`). Libraries of the SDK are left out, and so is the
//! experimental append of fresh lists, which reproduces the original `add`.
//! `DARTFORGE_JSPROD_PROVEN_ARRAYS=0` turns it off.

use crate::body::FnEmitter;
use crate::ctx::{Ctx, MemberKind};
use crate::expr::IdentTarget;
use crate::ty::Ty;
use dartforge_elements::model::{VariableId, VariableRef};
use dartforge_frontend::ast::{self, ExprId, ExprKind};
use dartforge_types::resolved::{MemberRef, Resolved};

/// The switch: on unless `DARTFORGE_JSPROD_PROVEN_ARRAYS=0`.
fn on() -> bool {
    dartforge_elements::env_switch!("DARTFORGE_JSPROD_PROVEN_ARRAYS").is_none_or(|v| v != "0")
}

/// `e` is a non-`const` list literal whose reified element type is the
/// static one of the variable it initializes (`declared`: the variable has a
/// declared type).
pub(crate) fn fresh_list_literal(a: &ast::Ast, e: ExprId, declared: bool) -> bool {
    match &a.expr(e).kind {
        ExprKind::Parenthesized(i) => fresh_list_literal(a, *i, declared),
        ExprKind::List {
            const_: false,
            type_args,
            ..
        } => !declared || type_args.is_empty(),
        _ => false,
    }
}

/// The element type of `ty` when it is `List<E>`.
fn list_element(ctx: &Ctx, ty: &Ty) -> Option<Ty> {
    match ty {
        Ty::Iface { class, args, .. } if Some(*class) == ctx.list_ && args.len() == 1 => {
            Some(args[0].clone())
        }
        _ => None,
    }
}

/// A final, non-`late` variable of user code whose initializer is a fresh
/// list literal: the element type.
fn literal_list_variable(ctx: &Ctx, vid: VariableId) -> Option<Ty> {
    let v = ctx.program.variable(vid);
    if !v.final_ || v.late || v.const_ || v.external || ctx.libs[v.library.0 as usize].is_sdk {
        return None;
    }
    let (unit, list, index) = match v.node {
        VariableRef::TopLevel { unit, decl, index } => {
            match &ctx.program.unit(unit).ast.decl(decl).kind {
                ast::DeclKind::Variables(l) => (unit, l, index),
                _ => return None,
            }
        }
        VariableRef::Field {
            unit,
            member,
            index,
        } => match &ctx.program.unit(unit).ast.member(member).kind {
            ast::MemberKind::Field(l) => (unit, l, index),
            _ => return None,
        },
        _ => return None,
    };
    let init = list.variables.get(index)?.initializer?;
    if !fresh_list_literal(&ctx.program.unit(unit).ast, init, list.ty.is_some()) {
        return None;
    }
    list_element(ctx, &ctx.var_ty(vid))
}

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// `JSArray<E>` when the expression `e` can only be a growable
    /// JavaScript array made by a list literal (see the module).
    pub(crate) fn proven_array(&self, e: ExprId) -> Option<Ty> {
        // The experimental append of fresh lists (`fresh_list_append.rs`)
        // reproduces the original `add`, and so it keeps the whole path.
        if !self.ctx.production()
            || self.in_foreign_js
            || !on()
            || crate::fresh_list_append::enabled(self.ctx)
        {
            return None;
        }
        let js_array = self.ctx.js_array?;
        if !self
            .ctx
            .filter
            .is_some_and(|f| f.indexable_primitive(js_array))
        {
            return None;
        }
        let element = self.proven_array_element(e)?;
        Some(Ty::Iface {
            class: js_array,
            args: vec![element],
            nullable: false,
        })
    }

    /// [`Self::proven_array`]'s element type.
    pub(crate) fn proven_array_element(&self, e: ExprId) -> Option<Ty> {
        match &self.expr(e).kind {
            ExprKind::Parenthesized(i) => self.proven_array_element(*i),
            ExprKind::Identifier(name) => {
                let r = self.common_resolution(e)?;
                if self.ctx.is_write_target(self.unit, e) {
                    return None;
                }
                match self.target_from_resolution(name.sym, r)? {
                    IdentTarget::Local(..) => {
                        let l = self.lookup_local(name.sym)?;
                        if !l.array {
                            return None;
                        }
                        list_element(self.ctx, &l.ty)
                    }
                    IdentTarget::Element(dartforge_elements::model::Element::Variable(v))
                    | IdentTarget::Static(_, MemberKind::Field(v)) => {
                        literal_list_variable(self.ctx, v)
                    }
                    IdentTarget::ThisMember(m) => self.this_field_array(m.kind),
                    _ => None,
                }
            }
            ExprKind::Property {
                target,
                null_aware: false,
                ..
            } => {
                let v = match self.common_resolution(e)? {
                    Resolved::Member {
                        member,
                        via_super: false,
                        ..
                    } => match *member {
                        MemberRef::Variable(v) => v,
                        // The implicit getter of the field.
                        MemberRef::Function(f) => self.ctx.program.function(f).variable?,
                    },
                    // `prefix.x`
                    Resolved::Element(dartforge_elements::model::Element::Variable(v))
                        if self.ctx.program.variable(*v).class.is_none() =>
                    {
                        *v
                    }
                    _ => return None,
                };
                let var = self.ctx.program.variable(v);
                if var.static_ || var.class.is_none() {
                    return literal_list_variable(self.ctx, v);
                }
                if matches!(self.expr(*target).kind, ExprKind::This) {
                    return self.this_field_array(MemberKind::Field(v));
                }
                // Another receiver: its static class and every class below
                // it reach this declaration only (no override, no
                // implementation, no `noSuchMethod`).
                let class = var.class?;
                let recv = self.common_type(*target)?;
                if !crate::accessor_inline::single_target(self.ctx, &recv, class, &[var.name]) {
                    return None;
                }
                self.this_field_array(MemberKind::Field(v))
            }
            _ => None,
        }
    }

    /// A final instance field read from `this`, stored as a plain property
    /// and initialized by a fresh list literal: the element type.
    fn this_field_array(&self, kind: MemberKind) -> Option<Ty> {
        let v = match kind {
            MemberKind::Field(v) => v,
            // The implicit getter of the field.
            MemberKind::Getter(f) => self.ctx.program.function(f).variable?,
            _ => return None,
        };
        let kind = MemberKind::Field(v);
        let class = self.ctx.program.variable(v).class?;
        let m = crate::ctx::Member {
            class,
            kind,
            subst: Default::default(),
        };
        if crate::accessor_inline::stable_field(self.ctx, &m) {
            return literal_list_variable(self.ctx, v);
        }
        // Not final: every value the program stores in it is a fresh list
        // literal or `null` (`crate::field_writes`).
        if crate::accessor_inline::plain_field(self.ctx, class, v)
            && !self.ctx.program.variable(v).final_
            && crate::field_writes::fresh_list_field(self.ctx, v)
        {
            return list_element(self.ctx, &self.ctx.var_ty(v));
        }
        None
    }

    /// `recv_ty`, or `JSArray<E>` when the receiver expression `e` is a
    /// proven array.
    pub(crate) fn array_view(&self, e: ExprId, recv_ty: &Ty) -> Ty {
        self.proven_array(e).unwrap_or_else(|| recv_ty.clone())
    }
}
