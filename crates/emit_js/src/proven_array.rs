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
use dartforge_elements::model::{
    FunctionElementId, FunctionKind, FunctionRef, UnitId, VariableId, VariableRef,
};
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

/// `r` is a constant whose initializer is a list literal: a JavaScript array
/// that nothing changes.
pub(crate) fn constant_list(ctx: &Ctx, r: &Resolved) -> bool {
    use dartforge_elements::model::Element;
    let v = match r {
        Resolved::Element(Element::Variable(v)) => Some(*v),
        Resolved::Element(Element::Function(f)) => ctx.program.function(*f).variable,
        Resolved::Member { member, .. } => match *member {
            MemberRef::Variable(v) => Some(v),
            MemberRef::Function(f) => ctx.program.function(f).variable,
        },
        _ => None,
    };
    let Some((v, vid)) = v.map(|v| (ctx.program.variable(v), v)) else {
        return false;
    };
    let Some((unit, init)) = (v.const_).then(|| initializer(ctx, vid)).flatten() else {
        return false;
    };
    let ast = &ctx.program.unit(unit).ast;
    let mut e = init;
    while let ExprKind::Parenthesized(i) = &ast.expr(e).kind {
        e = *i;
    }
    matches!(ast.expr(e).kind, ExprKind::List { .. })
}

/// The initializer of a top-level variable or field.
fn initializer(ctx: &Ctx, vid: VariableId) -> Option<(UnitId, ExprId)> {
    let (unit, list, index) = declaration(ctx, vid)?;
    Some((unit, list.variables.get(index)?.initializer?))
}

/// The declaration of a top-level variable or field: its list and its place
/// in it.
fn declaration<'a>(
    ctx: &Ctx<'a>,
    vid: VariableId,
) -> Option<(UnitId, &'a ast::VariableList, usize)> {
    match ctx.program.variable(vid).node {
        VariableRef::TopLevel { unit, decl, index } => {
            match &ctx.program.unit(unit).ast.decl(decl).kind {
                ast::DeclKind::Variables(l) => Some((unit, l, index)),
                _ => None,
            }
        }
        VariableRef::Field {
            unit,
            member,
            index,
        } => match &ctx.program.unit(unit).ast.member(member).kind {
            ast::MemberKind::Field(l) => Some((unit, l, index)),
            _ => None,
        },
        _ => None,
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
    let (unit, list, index) = declaration(ctx, vid)?;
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
        self.array_type(|s| s.proven_array_element(e))
    }

    /// The same for a read of the variable `v`, when `v` is static or `plain`:
    /// every object that the read may see has this field for the name.
    pub(crate) fn proven_array_variable(&self, v: VariableId, plain: bool) -> Option<Ty> {
        let var = self.ctx.program.variable(v);
        self.array_type(|s| {
            if var.static_ || var.class.is_none() {
                literal_list_variable(s.ctx, v)
            } else if plain {
                s.this_field_array(MemberKind::Field(v))
            } else {
                None
            }
        })
    }

    /// The same for a read through the getter `f` of a receiver of static type
    /// `recv` (`this`: of the `this` of the function, whose class extends the one
    /// of the field).
    pub(crate) fn proven_array_getter(
        &self,
        f: FunctionElementId,
        recv: &Ty,
        this: bool,
    ) -> Option<Ty> {
        let Some(v) = self.ctx.program.function(f).variable else {
            return self.array_type(|s| s.forwarding_getter_array(f, recv));
        };
        let var = self.ctx.program.variable(v);
        if var.static_ || var.class.is_none() {
            return self.proven_array_variable(v, false);
        }
        self.array_type(|s| {
            (this || crate::accessor_inline::single_target(s.ctx, recv, var.class?, &[var.name]))
                .then(|| s.this_field_array(MemberKind::Field(v)))?
        })
    }

    fn array_type(&self, element: impl FnOnce(&Self) -> Option<Ty>) -> Option<Ty> {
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
        let element = element(self)?;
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
            // `x!` is the value of `x`.
            ExprKind::Unary {
                op: ast::UnaryOp::NullAssert,
                operand,
            } => self.proven_array_element(*operand),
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
                    IdentTarget::ThisMember(m) => match m.kind {
                        MemberKind::Getter(f)
                            if self.ctx.program.function(f).variable.is_none() =>
                        {
                            let class = self.class?;
                            let this_ty = Ty::Iface {
                                class,
                                args: Vec::new(),
                                nullable: false,
                            };
                            self.forwarding_getter_array(f, &this_ty)
                        }
                        kind => self.this_field_array(kind),
                    },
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
                        MemberRef::Function(f) => match self.ctx.program.function(f).variable {
                            Some(v) => v,
                            None => {
                                let recv = self.common_type(*target)?;
                                return self.forwarding_getter_array(f, &recv);
                            }
                        },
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

    /// The getter `f`, called on a receiver of static type `recv`, only
    /// returns the value of a field proven to hold arrays (§16.16): every
    /// instance of `recv`'s class answers with `f` (`single_target`), its body
    /// is `=> v` or `=> r.v` with `r` `this` or a field of `this`, the read of
    /// `v` has one target too, and the getter's declared type is the field's
    /// (the array's reified type).
    fn forwarding_getter_array(&self, f: FunctionElementId, recv: &Ty) -> Option<Ty> {
        let ctx = self.ctx;
        let fe = ctx.program.function(f);
        let owner = fe.class?;
        if fe.kind != FunctionKind::Getter
            || fe.static_
            || fe.abstract_
            || fe.external
            || fe.variable.is_some()
            || fe.patched_by.is_some()
            || !crate::accessor_inline::single_target(ctx, recv, owner, &[fe.name])
        {
            return None;
        }
        let FunctionRef::Function { unit, function } = fe.node else {
            return None;
        };
        let ast = &ctx.program.unit(unit).ast;
        let af = ast.function(function);
        if af.modifier != ast::AsyncModifier::None {
            return None;
        }
        let mut e = match af.body {
            ast::FunctionBody::Expression(e) => e,
            ast::FunctionBody::Block(b) => match &ast.stmt(b).kind {
                ast::StmtKind::Block(stmts) if stmts.len() == 1 => match &ast.stmt(stmts[0]).kind {
                    ast::StmtKind::Return(Some(e)) => *e,
                    _ => return None,
                },
                _ => return None,
            },
            _ => return None,
        };
        while let ExprKind::Parenthesized(i) = &ast.expr(e).kind {
            e = *i;
        }
        let resolved = ctx.bodies.units.get(unit.0 as usize)?;
        // The field a resolution names (directly or by its implicit getter).
        let field = |r: Option<&Resolved>| -> Option<VariableId> {
            match r? {
                Resolved::Member {
                    member,
                    via_super: false,
                    ..
                } => match *member {
                    MemberRef::Variable(v) => Some(v),
                    MemberRef::Function(g) => ctx.program.function(g).variable,
                },
                _ => None,
            }
        };
        let owner_ty = Ty::Iface {
            class: owner,
            args: Vec::new(),
            nullable: false,
        };
        let (v, holder) = match &ast.expr(e).kind {
            // `=> v`: a field of `this`.
            ExprKind::Identifier(_) => (field(resolved.get_resolved(e))?, owner_ty),
            ExprKind::Property {
                target,
                null_aware: false,
                ..
            } => {
                let v = field(resolved.get_resolved(e))?;
                let holder = match &ast.expr(*target).kind {
                    ExprKind::This => owner_ty,
                    // `=> _d.v`: `_d` a field of `this`, read with its
                    // declared type.
                    ExprKind::Identifier(_) => ctx.var_ty(field(resolved.get_resolved(*target))?),
                    _ => return None,
                };
                (v, holder)
            }
            _ => return None,
        };
        let var = ctx.program.variable(v);
        if var.static_
            || !crate::accessor_inline::single_target(ctx, &holder, var.class?, &[var.name])
            || ctx.ty_of(ctx.outline.functions[f.0 as usize].return_type) != ctx.var_ty(v)
        {
            return None;
        }
        self.this_field_array(MemberKind::Field(v))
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
    /// proven array. `E` comes from `recv_ty`, a `List<E>`: the element type of
    /// the proof is the declared one, which may name the type parameters of the
    /// field's class instead of the arguments of the receiver (JS335).
    pub(crate) fn array_view(&self, e: ExprId, recv_ty: &Ty) -> Ty {
        self.array_type(|s| {
            let declared = s.proven_array_element(e)?;
            Some(list_element(s.ctx, recv_ty).unwrap_or(declared))
        })
        .unwrap_or_else(|| recv_ty.clone())
    }
}
