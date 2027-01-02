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
    ClassId, ClassKind, FunctionElementId, FunctionKind, FunctionRef, UnitId, VariableId,
    VariableRef,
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
pub(crate) fn list_element(ctx: &Ctx, ty: &Ty) -> Option<Ty> {
    match ty {
        Ty::Iface { class, args, .. } if Some(*class) == ctx.list_ && args.len() == 1 => {
            Some(args[0].clone())
        }
        _ => None,
    }
}

/// A final variable of user code, not a `late` instance field, whose
/// initializer is a fresh list literal: the element type.
fn literal_list_variable(ctx: &Ctx, vid: VariableId) -> Option<Ty> {
    let v = ctx.program.variable(vid);
    let late_instance = v.late && v.class.is_some() && !v.static_;
    if !v.final_ || late_instance || v.const_ || v.external || ctx.libs[v.library.0 as usize].is_sdk
    {
        return None;
    }
    let (unit, list, index) = declaration(ctx, vid)?;
    let init = list.variables.get(index)?.initializer?;
    if !fresh_list_literal(&ctx.program.unit(unit).ast, init, list.ty.is_some()) {
        return None;
    }
    list_element(ctx, &ctx.var_ty(vid))
}

/// The expression that the getter `f` returns, without its parentheses,
/// when its body is `=> e` or `{ return e; }` and it is not asynchronous.
fn getter_body(ctx: &Ctx, f: FunctionElementId) -> Option<(UnitId, ExprId)> {
    let FunctionRef::Function { unit, function } = ctx.program.function(f).node else {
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
    Some((unit, e))
}

/// Whether the getter `f`, which returns a field proven to hold arrays, takes
/// it from its own `this`: the implicit getter of the field, or a forwarding
/// getter `=> v` or `=> this.v` ([`FnEmitter::proven_array_getter`]), not
/// `=> _d.v`, whose object may have narrower type arguments than `_d`'s
/// declared type (JS311).
pub(crate) fn getter_reads_own_field(ctx: &Ctx, f: FunctionElementId) -> bool {
    ctx.program.function(f).variable.is_some()
        || getter_body(ctx, f).is_some_and(|(unit, e)| {
            let ast = &ctx.program.unit(unit).ast;
            match &ast.expr(e).kind {
                ExprKind::Identifier(_) => true,
                ExprKind::Property { target, .. } => {
                    matches!(ast.expr(*target).kind, ExprKind::This)
                }
                _ => false,
            }
        })
}

/// The field that the forwarding getter `f` returns (`=> v`, `=> this.v`,
/// `=> _d.v`), by the resolution of its body, as
/// [`FnEmitter::proven_array_getter`] reads it.
fn forwarded_field(ctx: &Ctx, f: FunctionElementId) -> Option<VariableId> {
    let (unit, e) = getter_body(ctx, f)?;
    match ctx.bodies.units.get(unit.0 as usize)?.get_resolved(e)? {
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
}

/// The variable whose value the getter `f` returns: its own field, or the
/// one a forwarding getter returns.
pub(crate) fn getter_variable(ctx: &Ctx, f: FunctionElementId) -> Option<VariableId> {
    ctx.program
        .function(f)
        .variable
        .or_else(|| forwarded_field(ctx, f))
}

/// Whether every array that the proven variable `v` holds has `v`'s declared
/// element type as its reified one: its initializer has `v`'s type
/// ([`initializer_exact`]), and it is a final variable, whose only other
/// value is that of a constructor's initializer list (a fresh literal without
/// type arguments, whose context is the field's type), or a field that every
/// write gives a literal of its own type
/// ([`crate::field_writes::fresh_list_field_exact`]) (JS311).
pub(crate) fn variable_exact(ctx: &Ctx, v: VariableId) -> bool {
    initializer_exact(ctx, v)
        && (ctx.program.variable(v).final_ || crate::field_writes::fresh_list_field_exact(ctx, v))
}

/// The initializer of the instance field `v` has `v`'s type as its static
/// type. Under a declared type it does: [`fresh_list_literal`] leaves out
/// explicit type arguments there, and a literal without them takes the
/// declared type from the context. Without one, the field takes its type
/// from the member it overrides when there is one, not from the initializer:
/// `final stash = <int>[];` under `List<Object> get stash;` is a
/// `List<Object>` that holds a `List<int>`. A top-level or static variable
/// without a declared type has its initializer's type.
fn initializer_exact(ctx: &Ctx, v: VariableId) -> bool {
    let var = ctx.program.variable(v);
    if var.static_ || !matches!(var.node, VariableRef::Field { .. }) {
        return true;
    }
    let Some((unit, list, index)) = declaration(ctx, v) else {
        return true;
    };
    let Some(init) = list.variables.get(index).and_then(|d| d.initializer) else {
        return true;
    };
    list.ty.is_some()
        || ctx
            .bodies
            .units
            .get(unit.0 as usize)
            .and_then(|u| u.get_type(init))
            .is_some_and(|t| ctx.ty_of(t) == ctx.var_ty(v).non_null())
}

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// `JSArray<E>` when the expression `e` can only be a growable
    /// JavaScript array made by a list literal (see the module).
    pub(crate) fn proven_array(&self, e: ExprId) -> Option<Ty> {
        self.array_type(|s| s.proven_array_element(e))
    }

    /// Whether [`Self::proven_array`] holds for `e` and its element type is
    /// the array's own, so that an element of that static type may be stored
    /// without the array's check (`add` as `push`). The reads (`length`, `[]`,
    /// `for-in`) only ask whether it is an array (JS311).
    pub(crate) fn proven_array_exact(&self, e: ExprId) -> bool {
        self.proven_array(e)
            .is_some_and(|array| self.array_element_exact(e, array.has_no_params()))
    }

    /// Whether the element type of the proven array `e`
    /// ([`Self::proven_array_element`]; `plain`: it has no type parameters) is
    /// the array's reified one. The element type of a field is its declared
    /// one, so it is when it is `plain`, or when the field is read from the
    /// class's own `this` ([`FnEmitter::own_receiver`]; inside an extension
    /// the implicit receiver is the extension's), directly or by a getter that
    /// returns it from its own `this` ([`getter_reads_own_field`]). Through another
    /// receiver the static type arguments may be wider than the object's
    /// (`Box<Object> b = Box<int>()`: `b.items` is a `List<int>` seen as a
    /// `List<Object>`), and so through a getter that returns the field of
    /// another object (`=> _d.items`). A local keeps the answer of its
    /// initializer (`Local::wide_array`).
    pub(crate) fn array_element_exact(&self, e: ExprId, plain: bool) -> bool {
        match &self.expr(e).kind {
            ExprKind::Parenthesized(i) => self.array_element_exact(*i, plain),
            ExprKind::Unary {
                op: ast::UnaryOp::NullAssert,
                operand,
            } => self.array_element_exact(*operand, plain),
            ExprKind::Identifier(name) if self.lookup_local(name.sym).is_some() => {
                self.lookup_local(name.sym).is_some_and(|l| !l.wide_array)
            }
            kind => {
                self.proven_variable(e)
                    .is_some_and(|v| variable_exact(self.ctx, v))
                    && match kind {
                        ExprKind::Identifier(_) => {
                            plain || (self.extension_this.is_none() && self.read_of_own_field(e))
                        }
                        ExprKind::Property { target, .. } => {
                            plain || (self.own_receiver(Some(*target)) && self.read_of_own_field(e))
                        }
                        _ => plain,
                    }
            }
        }
    }

    /// The variable whose value the read `e` of a proven array gives: a
    /// static, a top-level variable, or a field read directly, by its
    /// implicit getter or by a forwarding getter ([`getter_variable`]).
    fn proven_variable(&self, e: ExprId) -> Option<VariableId> {
        use dartforge_elements::model::Element;
        match &self.expr(e).kind {
            ExprKind::Identifier(name) => {
                match self.target_from_resolution(name.sym, self.common_resolution(e)?)? {
                    IdentTarget::Element(Element::Variable(v))
                    | IdentTarget::Static(_, MemberKind::Field(v)) => Some(v),
                    IdentTarget::ThisMember(m) => match m.kind {
                        MemberKind::Field(v) => Some(v),
                        MemberKind::Getter(f) => getter_variable(self.ctx, f),
                        _ => None,
                    },
                    _ => None,
                }
            }
            ExprKind::Property { .. } => match self.common_resolution(e)? {
                Resolved::Member {
                    member: MemberRef::Variable(v),
                    ..
                } => Some(*v),
                Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                } => getter_variable(self.ctx, *f),
                Resolved::Element(Element::Variable(v)) => Some(*v),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether the read `e` of a proven array from `this` takes the field
    /// itself: a static, the field, its implicit getter, or a getter that
    /// returns it from its own `this` ([`getter_reads_own_field`]).
    fn read_of_own_field(&self, e: ExprId) -> bool {
        let f = match &self.expr(e).kind {
            ExprKind::Identifier(name) => {
                match self
                    .common_resolution(e)
                    .and_then(|r| self.target_from_resolution(name.sym, r))
                {
                    Some(IdentTarget::ThisMember(m)) => match m.kind {
                        MemberKind::Getter(f) => f,
                        _ => return true,
                    },
                    Some(_) => return true,
                    None => return false,
                }
            }
            ExprKind::Property { .. } => match self.common_resolution(e) {
                Some(Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                }) => *f,
                Some(_) => return true,
                None => return false,
            },
            _ => return false,
        };
        getter_reads_own_field(self.ctx, f)
    }

    /// The same for a read of the variable `v`, when `v` is static or `plain`:
    /// every object that the read may see has this field for the name.
    pub(crate) fn proven_array_variable(&self, v: VariableId, plain: bool) -> Option<Ty> {
        let var = self.ctx.program.variable(v);
        self.array_type(|s| {
            if var.static_ || var.class.is_none() {
                literal_list_variable(s.ctx, v)
            } else if plain {
                s.held_field_array(MemberKind::Field(v))
            } else {
                None
            }
        })
    }

    /// The same for a read through the getter `f` of a receiver of static type
    /// `recv` (`this`: of the `this` of the function).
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
            let owner = var.class?;
            ((this && s.this_holds(owner))
                || crate::accessor_inline::single_target(s.ctx, recv, owner, &[var.name]))
            .then(|| s.held_field_array(MemberKind::Field(v)))?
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
                    IdentTarget::ExtField(_, v) => literal_list_variable(self.ctx, v),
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
                    // `prefix.x`, and `E.x` with the field of an extension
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
                // The class's own `this`; the `this` of an extension or an
                // extension type is any object of the type it is on, which
                // another class may implement with a field or a getter of its
                // own, and takes the path of another receiver (JS334).
                if matches!(self.expr(*target).kind, ExprKind::This)
                    && self.extension_this.is_none()
                {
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
                self.held_field_array(MemberKind::Field(v))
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
        let (unit, e) = getter_body(ctx, f)?;
        let ast = &ctx.program.unit(unit).ast;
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
        self.held_field_array(MemberKind::Field(v))
    }

    /// [`Self::held_field_array`] of a field read from `this`.
    fn this_field_array(&self, kind: MemberKind) -> Option<Ty> {
        let v = match kind {
            MemberKind::Field(v) => v,
            MemberKind::Getter(f) => self.ctx.program.function(f).variable?,
            _ => return None,
        };
        self.this_holds(self.ctx.program.variable(v).class?)
            .then(|| self.held_field_array(kind))?
    }

    /// A final instance field stored as a plain property of the object that is
    /// read and initialized by a fresh list literal: the element type.
    fn held_field_array(&self, kind: MemberKind) -> Option<Ty> {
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
    /// field's class instead of the arguments of the receiver (JS335). Or the class
    /// of the list of the browser that it is.
    pub(crate) fn array_view(&self, e: ExprId, recv_ty: &Ty) -> Ty {
        self.array_type(|s| {
            let declared = s.proven_array_element(e)?;
            Some(list_element(s.ctx, recv_ty).unwrap_or(declared))
        })
        .or_else(|| self.host_list_value(e).map(Ty::iface))
        .unwrap_or_else(|| recv_ty.clone())
    }

    /// The class of the list of the browser that `e` is: what a native member gives, by
    /// its annotation ([`Ctx::returned_list`]), or a final local with this value.
    /// dart2js reads the same annotation (`fromNativeBehavior` of `ssa/types.dart`).
    pub(crate) fn host_list_value(&self, e: ExprId) -> Option<ClassId> {
        if !self.ctx.finds_native_classes() {
            return None;
        }
        let member = |access: ExprId, target: ExprId, name: ast::Name, kind: FunctionKind| {
            if !self.member_of_class(access) {
                return None;
            }
            let recv = self.common_type(target)?;
            let name = self.name(name.sym);
            let (f, _) = self.ctx.host_member(&recv, name, false, self.lib)?;
            (self.ctx.program.function(f).kind == kind)
                .then(|| self.ctx.returned_list(f))
                .flatten()
        };
        match &self.expr(e).kind {
            ExprKind::Parenthesized(i) => self.host_list_value(*i),
            // `x!` is the value of `x`.
            ExprKind::Unary {
                op: ast::UnaryOp::NullAssert,
                operand,
            } => self.host_list_value(*operand),
            ExprKind::Identifier(name) => {
                let r = self.common_resolution(e)?;
                match self.target_from_resolution(name.sym, r)? {
                    IdentTarget::Local(..) => self.lookup_local(name.sym)?.host_list,
                    _ => None,
                }
            }
            ExprKind::Property {
                target,
                name,
                null_aware: false,
            } => member(e, *target, *name, FunctionKind::Getter),
            ExprKind::Call { target: access, .. } => match &self.expr(*access).kind {
                ExprKind::Property {
                    target,
                    name,
                    null_aware: false,
                } => member(*access, *target, *name, FunctionKind::Function),
                _ => None,
            },
            _ => None,
        }
    }

    /// The access `e` is of a member that a class declares, and not an extension type: the
    /// type of the receiver is then the one that it represents, whose member of the same
    /// name is another.
    pub(crate) fn member_of_class(&self, e: ExprId) -> bool {
        matches!(self.common_resolution(e), Some(Resolved::Member { class, .. })
            if self.ctx.program.class(*class).kind != ClassKind::ExtensionType)
    }

    /// `ty` is a class whose objects are all lists of the browser ([`Ctx::host_list`]).
    pub(crate) fn host_list_receiver(&self, ty: &Ty) -> bool {
        matches!(ty, Ty::Iface { class, nullable: false, .. } if self.ctx.host_list(*class))
    }
}
