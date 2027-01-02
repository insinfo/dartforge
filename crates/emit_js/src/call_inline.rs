//! Production profile: calls of small top-level functions written in place,
//! and the identity guard (`docs/JS-PRODUCAO-VELOCIDADE.md` §16.9).
//!
//! * **`prefer-inline`.** A top-level function marked
//!   `@pragma('dart2js:prefer-inline')` or `@pragma('vm:prefer-inline')`,
//!   synchronous, not generic, with positional parameters only (the optional
//!   ones without a default value), whose body is a run of
//!   `if (c) return <bool literal>;` and a final `return e;` (or `=> e`), is
//!   written at the call: the arguments are evaluated once, in order (a
//!   literal, a plain name or a plain field of `this` is read in place,
//!   anything else into a temporary, as is an argument the body reads after
//!   something that runs code), and the body
//!   becomes `c ? lit : e` (`!c && e`, `c || e`). An `if` whose condition the
//!   world proves `false` (ngx_next's `ngDevModeEnabled && …` in production)
//!   is left out; any other statement keeps the call. The body is read in the
//!   function's library, with the parameters bound to the arguments, so a
//!   nested call goes through the same emission (and is inlined or guarded
//!   in turn). A parameter that the body calls keeps its declared type.
//!   `DARTFORGE_JSPROD_PREFER_INLINE=0` turns it off.
//! * **Identity guard.** A top-level function whose first statement is
//!   `if (identical(p, q)) return <bool literal>;`, with `p` and `q`
//!   parameters, is called as `a === b || f(a, b)` (`a !== b && f(a, b)` for
//!   `false`): when `a === b`, the runtime's `identical` (`a == null ? b ==
//!   null : a === b`) is true and the function returns the literal before
//!   doing anything else. `NaN`, `null` against `undefined` and the other
//!   cases where `===` is false still go through the call; `0 === -0` is
//!   true, as is the runtime's `identical(0, -0)`.
//!   `DARTFORGE_JSPROD_IDENTITY_GUARD=0` turns it off.
//!
//! ngx_next's views call `bindingUpdated(old, value)` (prefer-inline) for
//! every binding of every change detection, and it calls `looseIdentical`,
//! whose first statement is the identity test: the binding that did not
//! change costs one comparison instead of three calls.
//!
//! `DARTFORGE_JSPROD_INLINE_WHY=1` prints why a function is not guarded.

use crate::body::FnEmitter;
use crate::ctx::Ctx;
use crate::js::{Js, P_AND, P_ASSIGN};
use crate::ty::Ty;
use dartforge_elements::model::Element;
use dartforge_elements::model::{FunctionElementId, FunctionKind, FunctionRef, UnitId};
use dartforge_frontend::ast::{
    self, ExprId, ExprKind, FunctionBody, ParameterKind, StmtId, StmtKind,
};
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::table::Type;

/// The most `if (c) return lit;` statements an inlined body may keep.
const MAX_GUARDS: usize = 2;
/// The largest expression (in nodes) of an inlined condition or result.
const MAX_NODES: u32 = 8;
/// How deep inlined bodies may nest.
const MAX_DEPTH: u32 = 3;

fn inline_on(ctx: &Ctx) -> bool {
    ctx.production()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_PREFER_INLINE")
            .is_none_or(|v| v != "0")
}

fn guard_on(ctx: &Ctx) -> bool {
    ctx.production()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_IDENTITY_GUARD")
            .is_none_or(|v| v != "0")
}

/// A top-level function's unit, AST node and parameters (positional only,
/// optional ones without a default), when it is synchronous and not generic.
fn plain_function<'a>(
    ctx: &Ctx<'a>,
    fid: FunctionElementId,
) -> Option<(UnitId, &'a ast::Function, &'a [ast::Parameter])> {
    let f = ctx.program.function(fid);
    if f.class.is_some()
        || f.extension.is_some()
        || f.kind != FunctionKind::Function
        || f.external
        || f.patched_by.is_some()
    {
        return None;
    }
    let FunctionRef::Function { unit, function } = f.node else {
        return None;
    };
    let af = ctx.program.unit(unit).ast.function(function);
    if af.modifier != ast::AsyncModifier::None || !af.type_params.is_empty() {
        return None;
    }
    let params = af.parameters.as_deref().unwrap_or(&[]);
    if params.iter().any(|p| {
        p.kind == ParameterKind::Named
            || p.default_value.is_some()
            || p.this_
            || p.super_
            || p.name.is_none()
            || p.function_parameters.is_some()
    }) {
        return None;
    }
    Some((unit, af, params))
}

/// The statements of a body (`=> e` is `return e;`).
fn statements(ast: &ast::Ast, body: &FunctionBody) -> Option<Vec<StmtId>> {
    match body {
        FunctionBody::Block(s) => match &ast.stmt(*s).kind {
            StmtKind::Block(stmts) => Some(stmts.to_vec()),
            _ => None,
        },
        _ => None,
    }
}

/// `return <bool literal>;`, alone or in a block.
fn returns_bool(ast: &ast::Ast, s: StmtId) -> Option<bool> {
    match &ast.stmt(s).kind {
        StmtKind::Return(Some(e)) => match ast.expr(*e).kind {
            ExprKind::Bool(b) => Some(b),
            _ => None,
        },
        StmtKind::Block(stmts) => match stmts.as_ref() {
            [only] => returns_bool(ast, *only),
            _ => None,
        },
        _ => None,
    }
}

/// The size of an expression an inlined body may contain: parameters,
/// literals, `!`, `&&`, `||` and calls of top-level functions with such
/// arguments.
fn small(ast: &ast::Ast, e: ExprId, nodes: &mut u32) -> bool {
    *nodes += 1;
    if *nodes > MAX_NODES {
        return false;
    }
    match &ast.expr(e).kind {
        ExprKind::Parenthesized(x) => small(ast, *x, nodes),
        ExprKind::Identifier(_) | ExprKind::Bool(_) | ExprKind::Null => true,
        ExprKind::Unary {
            op: ast::UnaryOp::Not,
            operand,
        } => small(ast, *operand, nodes),
        ExprKind::Binary {
            op: ast::BinaryOp::And | ast::BinaryOp::Or,
            left,
            right,
        } => small(ast, *left, nodes) && small(ast, *right, nodes),
        ExprKind::Call { target, arguments } => {
            matches!(ast.expr(*target).kind, ExprKind::Identifier(_))
                && arguments.type_args.is_empty()
                && arguments
                    .args
                    .iter()
                    .all(|a| a.name.is_none() && small(ast, a.value, nodes))
        }
        _ => false,
    }
}

/// Marks in `called` the parameters of `params` that the body calls in `e`
/// ([`small`]).
fn called_params(
    ctx: &Ctx,
    unit: UnitId,
    params: &[ast::Parameter],
    e: ExprId,
    called: &mut [bool],
) {
    match &ctx.program.unit(unit).ast.expr(e).kind {
        ExprKind::Parenthesized(x) | ExprKind::Unary { operand: x, .. } => {
            called_params(ctx, unit, params, *x, called);
        }
        ExprKind::Binary { left, right, .. } => {
            called_params(ctx, unit, params, *left, called);
            called_params(ctx, unit, params, *right, called);
        }
        ExprKind::Call { target, arguments } => {
            if let Some(i) = is_param(ctx, unit, params, *target) {
                called[i as usize] = true;
            }
            for a in arguments.args.iter() {
                called_params(ctx, unit, params, a.value, called);
            }
        }
        _ => {}
    }
}

/// The position of the parameter `e` of `unit` reads (the first statement
/// of the body: nothing declared before it can shadow a parameter).
fn is_param(ctx: &Ctx, unit: UnitId, params: &[ast::Parameter], e: ExprId) -> Option<u32> {
    let ast = &ctx.program.unit(unit).ast;
    match &ast.expr(e).kind {
        ExprKind::Parenthesized(x) => is_param(ctx, unit, params, *x),
        ExprKind::Identifier(n) => {
            match ctx.bodies.units.get(unit.0 as usize)?.get_resolved(e)? {
                Resolved::Parameter { .. } | Resolved::Local(_) => {}
                _ => return None,
            }
            params
                .iter()
                .position(|p| p.name.is_some_and(|m| m.sym == n.sym))
                .map(|i| i as u32)
        }
        _ => None,
    }
}

fn why<T>(what: &str, ctx: &Ctx, fid: FunctionElementId) -> Option<T> {
    if dartforge_elements::env_switch!("DARTFORGE_JSPROD_INLINE_WHY").is_some_and(|v| v != "0") {
        eprintln!(
            "call_inline: {}: {what}",
            ctx.interner.resolve(ctx.program.function(fid).name)
        );
    }
    None
}

/// `target` names `identical` of `dart:core`.
fn core_identical(ctx: &Ctx, unit: UnitId, target: ExprId) -> bool {
    let Some(Some(Resolved::Element(Element::Function(id)))) = ctx
        .bodies
        .units
        .get(unit.0 as usize)
        .map(|u| u.get_resolved(target))
    else {
        return false;
    };
    let g = ctx.program.function(*id);
    g.class.is_none()
        && ctx.interner.resolve(g.name) == "identical"
        && ctx.program.library(g.library).uri == "dart:core"
}

/// Marks in `late` the parameters `e` reads after code of the program has run
/// (`called`), in evaluation order: that code may change what a name or a
/// field holds, so such an argument is read once, before the body. A call
/// reads what it calls before its arguments. `identical` changes nothing.
fn reads_after_call(
    ctx: &Ctx,
    unit: UnitId,
    params: &[ast::Parameter],
    e: ExprId,
    called: &mut bool,
    late: &mut [bool],
) {
    let ast = &ctx.program.unit(unit).ast;
    match &ast.expr(e).kind {
        ExprKind::Parenthesized(x)
        | ExprKind::Unary {
            op: ast::UnaryOp::Not,
            operand: x,
        } => reads_after_call(ctx, unit, params, *x, called, late),
        ExprKind::Identifier(_) => match is_param(ctx, unit, params, e) {
            Some(i) => late[i as usize] |= *called,
            // Any other name but a `const` variable may run code: a getter,
            // or the lazy initializer of a top-level or static variable.
            None => *called |= !const_variable(ctx, unit, e),
        },
        ExprKind::Binary { left, right, .. } => {
            reads_after_call(ctx, unit, params, *left, called, late);
            reads_after_call(ctx, unit, params, *right, called, late);
        }
        ExprKind::Call { target, arguments } => {
            if !names_declaration(ctx, unit, *target) {
                reads_after_call(ctx, unit, params, *target, called, late);
                *called |= !gives_function(ctx, unit, *target);
            }
            for a in arguments.args.iter() {
                reads_after_call(ctx, unit, params, a.value, called, late);
            }
            *called |= !core_identical(ctx, unit, *target);
        }
        _ => {}
    }
}

/// `e` names a declaration: reading it runs no code. A function of JavaScript
/// is a property of the global object, which may be a getter.
fn names_declaration(ctx: &Ctx, unit: UnitId, e: ExprId) -> bool {
    let resolved = ctx
        .bodies
        .units
        .get(unit.0 as usize)
        .and_then(|u| u.get_resolved(e));
    match resolved {
        Some(Resolved::Element(Element::Function(f))) => {
            ctx.program.function(*f).kind == FunctionKind::Function && !ctx.is_js_member(*f)
        }
        Some(Resolved::Element(
            Element::Class(_) | Element::Typedef(_) | Element::Extension(_),
        )) => true,
        _ => false,
    }
}

/// The value of `e` is a function: calling it reads no `call`, which may be
/// the getter of an extension.
fn gives_function(ctx: &Ctx, unit: UnitId, e: ExprId) -> bool {
    let unit = ctx.bodies.units.get(unit.0 as usize);
    unit.and_then(|u| u.get_type(e)).is_some_and(|t| {
        matches!(
            ctx.table.get(t),
            Type::Function {
                nullable: false,
                ..
            }
        )
    })
}

/// `e` names a `const` variable: reading it runs no code.
fn const_variable(ctx: &Ctx, unit: UnitId, e: ExprId) -> bool {
    let resolved = ctx
        .bodies
        .units
        .get(unit.0 as usize)
        .and_then(|u| u.get_resolved(e));
    let v = match resolved {
        Some(Resolved::Element(Element::Variable(v))) => *v,
        Some(Resolved::Member {
            member: MemberRef::Variable(v),
            ..
        }) => *v,
        Some(Resolved::Member {
            member: MemberRef::Function(f),
            ..
        }) => match ctx.program.function(*f).variable {
            Some(v) => v,
            None => return false,
        },
        _ => return false,
    };
    ctx.program.variable(v).const_
}

/// `if (identical(p, q)) return lit;` as the first statement of `fid`:
/// `(p, q, lit)` (parameter positions).
fn identity_guard(ctx: &Ctx, fid: FunctionElementId) -> Option<(u32, u32, bool)> {
    let Some((unit, af, params)) = plain_function(ctx, fid) else {
        return why("plain", ctx, fid);
    };
    let ast = &ctx.program.unit(unit).ast;
    let Some(first) = statements(ast, &af.body).and_then(|v| v.first().copied()) else {
        return why("stmts", ctx, fid);
    };
    let StmtKind::If {
        condition,
        case_pattern: None,
        guard: None,
        then,
        else_: None,
    } = &ast.stmt(first).kind
    else {
        return why("g1", ctx, fid);
    };
    let lit = returns_bool(ast, *then)?;
    let ExprKind::Call { target, arguments } = &ast.expr(*condition).kind else {
        return why("g2", ctx, fid);
    };
    if !core_identical(ctx, unit, *target) {
        return why("g3", ctx, fid);
    }
    let [a, b] = arguments.args.as_ref() else {
        return why("g5", ctx, fid);
    };
    if a.name.is_some() || b.name.is_some() {
        return why("g6", ctx, fid);
    }
    Some((
        is_param(ctx, unit, params, a.value)?,
        is_param(ctx, unit, params, b.value)?,
        lit,
    ))
}

/// [`identity_guard`] of a function whose calls [`FnEmitter::identity_guarded_call`]
/// would write with it.
pub(crate) fn guard_of(ctx: &Ctx, fid: FunctionElementId) -> Option<(usize, usize, bool)> {
    if !guard_on(ctx) || crate::own_sdk::no_reify_generic_fn(ctx, fid) {
        return None;
    }
    identity_guard(ctx, fid).map(|(p, q, lit)| (p as usize, q as usize, lit))
}

/// The arguments of an inlined or guarded call: the assignments that
/// evaluate them in order, and each one's name (or literal) and type.
type Evaluated = (Vec<String>, Vec<(String, Ty)>);

/// The inlinable body of `fid`: the kept `(condition, literal)` pairs and
/// the final expression.
struct Body {
    unit: UnitId,
    guards: Vec<(ExprId, bool)>,
    result: ExprId,
}

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// `e` reads a plain field ([`crate::accessor_inline::plain_field`]) of
    /// `this` (`f` or `this.f`): a read without effect, never of `null`.
    pub(crate) fn this_field_read_expr(&self, e: ExprId) -> bool {
        let ast = &self.ctx.program.unit(self.unit).ast;
        let receiver_ok = match &ast.expr(e).kind {
            ExprKind::Identifier(_) => true,
            ExprKind::Property {
                target,
                null_aware: false,
                ..
            } => matches!(ast.expr(*target).kind, ExprKind::This),
            ExprKind::Parenthesized(x) => return self.this_field_read_expr(*x),
            _ => false,
        };
        if !receiver_ok || self.class.is_none() || self.extension_this.is_some() {
            return false;
        }
        let Some(Resolved::Member {
            class,
            member,
            via_super: false,
        }) = self
            .ctx
            .bodies
            .units
            .get(self.unit.0 as usize)
            .and_then(|u| u.get_resolved(e))
        else {
            return false;
        };
        // The implicit getter of the field, or the field itself.
        let v = match member {
            MemberRef::Variable(v) => Some(*v),
            MemberRef::Function(f) => self.ctx.program.function(*f).variable,
        };
        v.is_some_and(|v| crate::accessor_inline::plain_field(self.ctx, *class, v))
            && self.this_holds(*class)
    }

    /// The arguments of a call of `fid` evaluated once, in order, as plain
    /// names (a temporary for anything else), with their static types: the
    /// sequence that evaluates them and the names. `None` when an argument
    /// would need a check or the call does not fit the parameters.
    fn plain_arguments(
        &mut self,
        fid: FunctionElementId,
        params: &[ast::Parameter],
        arguments: &ast::Arguments,
        late: &[bool],
    ) -> Option<Evaluated> {
        if !arguments.type_args.is_empty()
            || arguments.args.iter().any(|a| a.name.is_some())
            || arguments.args.len() > params.len()
            || params[arguments.args.len()..]
                .iter()
                .any(|p| p.kind == ParameterKind::Required)
        {
            return why("a1", self.ctx, fid);
        }
        let Some((_, Ty::Fn { pos, opt, .. })) = self.element_ref(Element::Function(fid)) else {
            return why("a2", self.ctx, fid);
        };
        let declared: Vec<Ty> = pos.iter().chain(opt.iter()).cloned().collect();
        if declared.len() != params.len() {
            return why("a3", self.ctx, fid);
        }
        // Static types first: no argument may need a cast.
        for (a, t) in arguments.args.iter().zip(&declared) {
            let Some(at) = self.common_type(a.value) else {
                return why("a-type", self.ctx, fid);
            };
            if at.is_dynamic() || !self.proves_value(a.value, &at, t) {
                return why("a4", self.ctx, fid);
            }
        }
        let mut emitted = Vec::new();
        for (a, t) in arguments.args.iter().zip(&declared) {
            let (js, at) = self.emit_expr(a.value, Some(t));
            let ty = if !at.is_dynamic() && self.proves_value(a.value, &at, t) {
                at
            } else {
                t.clone()
            };
            emitted.push((js.code, ty));
        }
        // A plain name, or a plain field of `this`, is read where the body
        // reads it (once or more), unless a later argument has an effect
        // (it could assign that name or field): then every argument up to
        // that one goes into a temporary, in order. So does one the body
        // reads after something that runs code (`late`). Literals have no effect and need no
        // temporary either.
        let pure: Vec<bool> = arguments
            .args
            .iter()
            .zip(&emitted)
            .map(|(a, (code, _))| {
                crate::expr::is_simple(code)
                    || self.this_field_read_expr(a.value)
                    || (matches!(self.expr(a.value).kind, ExprKind::Identifier(_))
                        && self.inline_pure.contains(code))
            })
            .collect();
        let literal: Vec<bool> = arguments
            .args
            .iter()
            .map(|a| match &self.expr(a.value).kind {
                ExprKind::Null | ExprKind::Bool(_) | ExprKind::Int(_) | ExprKind::Double(_) => true,
                ExprKind::String(l) => l
                    .parts
                    .iter()
                    .all(|p| matches!(p, ast::StringPart::Text(_))),
                _ => false,
            })
            .collect();
        let last_effect = (0..emitted.len())
            .rev()
            .find(|&i| !literal[i] && (!pure[i] || late[i]));
        let mut effects = Vec::new();
        let mut values = Vec::new();
        for (i, (code, ty)) in emitted.into_iter().enumerate() {
            if literal[i] || last_effect.is_none_or(|k| i > k) {
                values.push((code, ty));
            } else {
                let tmp = self.temp();
                effects.push(format!("{tmp} = {code}"));
                values.push((tmp, ty));
            }
        }
        for t in &declared[arguments.args.len()..] {
            values.push(("null".to_string(), t.clone()));
        }
        Some((effects, values))
    }

    fn inlinable_body(&self, fid: FunctionElementId) -> Option<Body> {
        if crate::checks::function_pragmas(self.ctx, fid)
            .iter()
            .all(|p| *p != crate::checks::Pragma::PreferInline)
        {
            return None;
        }
        let (unit, af, _) = plain_function(self.ctx, fid)?;
        let ast = &self.ctx.program.unit(unit).ast;
        let (stmts, last) = match &af.body {
            FunctionBody::Expression(e) => (Vec::new(), *e),
            body => {
                let mut stmts = statements(ast, body)?;
                let StmtKind::Return(Some(e)) = ast.stmt(stmts.pop()?).kind else {
                    return None;
                };
                (stmts, e)
            }
        };
        let mut guards = Vec::new();
        for s in stmts {
            let StmtKind::If {
                condition,
                case_pattern: None,
                guard: None,
                then,
                else_: None,
            } = &ast.stmt(s).kind
            else {
                return None;
            };
            // A condition the world proves false: the statement never runs.
            let filter = self.ctx.filter.filter(|f| f.folds_conditions())?;
            if filter.const_bool(unit, *condition) == Some(false) {
                continue;
            }
            let lit = returns_bool(ast, *then)?;
            if !small(ast, *condition, &mut 0) {
                return None;
            }
            guards.push((*condition, lit));
        }
        if guards.len() > MAX_GUARDS || !small(ast, last, &mut 0) {
            return None;
        }
        Some(Body {
            unit,
            guards,
            result: last,
        })
    }

    /// A call of the top-level function `fid` written in place
    /// ([`crate::call_inline`]).
    pub(crate) fn inline_top_level_call(
        &mut self,
        fid: FunctionElementId,
        arguments: &ast::Arguments,
    ) -> Option<(Js, Ty)> {
        if !inline_on(self.ctx) || self.inline_depth >= MAX_DEPTH {
            return None;
        }
        let body = self.inlinable_body(fid)?;
        let (_, _, params) = plain_function(self.ctx, fid)?;
        let (declared, ret) = match self.element_ref(Element::Function(fid))? {
            (_, Ty::Fn { pos, opt, ret, .. }) => (pos.into_iter().chain(opt), *ret),
            _ => return None,
        };
        // The conditions are `bool` and the result is of the return type
        // already: the function would cast them (`bool f(dynamic x) => x;`),
        // the expression written in place would not.
        let saved = (self.unit, self.lib);
        self.unit = body.unit;
        self.lib = self.ctx.program.function(fid).library;
        let bool_ty = self.ctx.t_bool();
        let fits = |e: &Self, x: ExprId, t: &Ty| {
            e.common_type(x)
                .is_some_and(|xt| !xt.is_dynamic() && e.proves_value(x, &xt, t))
        };
        let typed =
            body.guards.iter().all(|g| fits(self, g.0, &bool_ty)) && fits(self, body.result, &ret);
        (self.unit, self.lib) = saved;
        if !typed {
            return why("implicit cast", self.ctx, fid);
        }
        let mut late = vec![false; params.len()];
        let mut called = false;
        let mut invoked = vec![false; params.len()];
        for e in body.guards.iter().map(|g| g.0).chain([body.result]) {
            reads_after_call(self.ctx, body.unit, params, e, &mut called, &mut late);
            called_params(self.ctx, body.unit, params, e, &mut invoked);
        }
        // Every `None` of `plain_arguments` comes before it emits anything.
        let (mut effects, mut values) = self.plain_arguments(fid, params, arguments, &late)?;
        // A call converts its arguments and its result by the type that the parameter
        // declares. The type of the argument may take more (a subclass whose `call`
        // takes an `Object?`), and the call of a `Function` or of a `dynamic` value
        // leaves the number of arguments to the run time (JS250).
        for (((_, ty), declared), _) in (values.iter_mut().zip(declared))
            .zip(invoked)
            .filter(|(_, invoked)| *invoked)
        {
            *ty = declared;
        }
        // The body is the function's: its library, its checks, no class, no extension.
        let saved = (self.unit, self.lib, self.checks);
        let saved_scope = (
            self.class.take(),
            self.extension_this.take(),
            self.current_extension.take(),
        );
        self.unit = body.unit;
        self.lib = self.ctx.program.function(fid).library;
        self.checks = crate::checks::Checks::of_function(self.ctx, fid);
        self.inline_depth += 1;
        self.push_scope();
        // Every value is a literal, a temporary or a read without effect.
        let pure_mark = self.inline_pure.len();
        for (p, (js, ty)) in params.iter().zip(values) {
            let name = p.name.expect("named parameter");
            self.inline_pure.push(js.clone());
            self.declare_js(name.sym, js, ty);
        }
        let (result, _) = self.emit_expr(body.result, Some(&ret));
        let guarded = !body.guards.is_empty();
        // After a guard, the result is an operand of `&&` or `||`: anything
        // that binds less than `&&` (also `??`, which JavaScript does not mix
        // with either) goes in parentheses.
        let mut code = if guarded {
            result.at(P_AND).into_owned()
        } else {
            String::new()
        };
        let mut paren = false;
        for (c, lit) in body.guards.into_iter().rev() {
            let (cjs, _) = self.emit_expr(c, Some(&self.ctx.t_bool()));
            let tail = if paren {
                format!("({code})")
            } else {
                code.clone()
            };
            code = match (lit, code.as_str()) {
                (false, "true") => format!("!({})", cjs.code),
                (true, "false") => format!("({})", cjs.code),
                (false, _) => format!("!({}) && {tail}", cjs.code),
                (true, _) => format!("({}) || {tail}", cjs.code),
            };
            paren = true;
        }
        self.pop_scope();
        self.inline_pure.truncate(pure_mark);
        self.inline_depth -= 1;
        (self.unit, self.lib, self.checks) = saved;
        (self.class, self.extension_this, self.current_extension) = saved_scope;
        if !guarded {
            if effects.is_empty() {
                return Some((result, ret));
            }
            code = result.into_at(P_ASSIGN);
        }
        effects.push(code);
        Some((Js::prim(format!("({})", effects.join(", "))), ret))
    }

    /// `a === b || f(a, b)` for a top-level function whose first statement
    /// is the identity test of two of its parameters ([`crate::call_inline`]).
    pub(crate) fn identity_guarded_call(
        &mut self,
        fid: FunctionElementId,
        arguments: &ast::Arguments,
    ) -> Option<(Js, Ty)> {
        if !guard_on(self.ctx) || crate::own_sdk::no_reify_generic_fn(self.ctx, fid) {
            return why("off", self.ctx, fid);
        }
        let (p, q, lit) = identity_guard(self.ctx, fid)?;
        let (_, _, params) = plain_function(self.ctx, fid)?;
        let (js, ret) = match self.element_ref(Element::Function(fid)) {
            Some((js, Ty::Fn { ret, .. })) => (js, *ret),
            _ => return why("ref", self.ctx, fid),
        };
        if (p as usize) >= arguments.args.len() || (q as usize) >= arguments.args.len() {
            return why("arity", self.ctx, fid);
        }
        why::<()>("guarded", self.ctx, fid);
        // `a === b || f(a, b)`: nothing runs between the two reads.
        // Every `None` of `plain_arguments` comes before it emits anything.
        let late = vec![false; params.len()];
        let (effects, values) = self.plain_arguments(fid, params, arguments, &late)?;
        let args: Vec<&str> = values[..arguments.args.len()]
            .iter()
            .map(|(j, _)| j.as_str())
            .collect();
        let (a, b) = (args[p as usize], args[q as usize]);
        let call = format!("{js}({})", args.join(", "));
        let guarded = if lit {
            format!("{a} === {b} || {call}")
        } else {
            format!("{a} !== {b} && {call}")
        };
        let code = if effects.is_empty() {
            format!("({guarded})")
        } else {
            format!("({}, {guarded})", effects.join(", "))
        };
        Some((Js::prim(code), ret))
    }
}
