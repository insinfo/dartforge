//! Production profile: the values the program stores in its instance fields
//! (`docs/JS-PRODUCAO-VELOCIDADE.md` §16.11).
//!
//! The question is asked of a field, but answered by its **name**: one pass
//! over the expressions and statements of every unit (the SDK's included)
//! collects each name that is written somewhere with a value that is not a
//! fresh list literal or `null`, whatever the write resolves to. A field is
//! only written through its name: an assignment (`x = e`, `o.x = e`,
//! `o?.x = e`, cascades, `super.x = e`, `x ??= e` and the compound ones), an
//! increment, a `for (x in …)` loop variable, a constructor's field parameter
//! (`this.x`) or initializer list, and the declaration's own initializer. A
//! setter (explicit, of an interface, of an extension, reached through
//! `dynamic` or `noSuchMethod`) is written through its name too, and what its
//! body stores is written through the stored field's name, so following
//! setters is not needed: the name of the field is in the body. The one
//! exception is a setter whose whole body stores its parameter
//! (`set _s(T v) => _d.x = v;`, `forwarding_write`): that write is fresh when
//! every write of the setter's name is, the setter is the only declaration
//! the name can write and its parameter has the field's type (§16.16).
//!
//! A private name is the same member only within its library, so it is keyed
//! by the library. A pattern assignment (`(a, b) = e`) only assigns locals.
//!
//! [`fresh_list_field`] is the question asked of it: every stored value is a
//! fresh list literal without type arguments (its reified type is then the
//! field's own, from the context) or `null`. Such a field only ever holds a
//! growable `JSArray` or `null` ([`crate::proven_array`]).

use crate::ctx::Ctx;
use dartforge_elements::model::{
    FunctionElementId, FunctionKind, FunctionRef, LibraryId, UnitId, VariableId, VariableRef,
};
use dartforge_frontend::ast::{
    self, AssignOp, BinaryOp, CollectionElement, ExprId, ExprKind, ForInTarget, StmtKind,
};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::Resolved;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

/// A member name: a private one with its library.
pub(crate) type Key = (Option<LibraryId>, SymbolId);

/// The names the program writes with a value other than a fresh list literal
/// or `null`, and how many write sites each name has.
#[derive(Default)]
pub struct Writes {
    spoiled: HashSet<Key>,
    /// Every write site of each name, whatever the value: an assignment of
    /// any operator, an increment, a `for`-in variable, a field parameter and
    /// an initializer-list entry (`crate::late_once`).
    sites: HashMap<Key, u32>,
    /// The forwarding setters that write each name (`set s(T v) => o.x =
    /// v;`): the write stores whatever the setter receives, so it is fresh
    /// when every write of the setter's name is ([`fresh_list_field`]).
    forwards: HashMap<Key, Vec<(Key, FunctionElementId)>>,
    /// The declarations that can be written through each name of a
    /// forwarding setter: setters (of classes, extensions or top-level) and
    /// variables (fields and top-level ones, with their implicit setters).
    setter_declarations: HashMap<Key, u32>,
}

/// The write `o.x = v` that is the whole body of the instance setter `f`
/// (`set s(T v) => o.x = v;` or `{ o.x = v; }`), with `v` its parameter.
fn forwarding_write(ctx: &Ctx, f: FunctionElementId) -> Option<(UnitId, ExprId)> {
    let fe = ctx.program.function(f);
    if fe.kind != FunctionKind::Setter
        || fe.static_
        || fe.abstract_
        || fe.external
        || fe.class.is_none()
    {
        return None;
    }
    let FunctionRef::Function { unit, function } = fe.node else {
        return None;
    };
    let ast = &ctx.program.unit(unit).ast;
    let func = ast.function(function);
    let mut e = match func.body {
        ast::FunctionBody::Expression(e) => e,
        ast::FunctionBody::Block(b) => match &ast.stmt(b).kind {
            StmtKind::Block(stmts) if stmts.len() == 1 => match &ast.stmt(stmts[0]).kind {
                StmtKind::Expression(e) => *e,
                _ => return None,
            },
            _ => return None,
        },
        _ => return None,
    };
    while let ExprKind::Parenthesized(i) = &ast.expr(e).kind {
        e = *i;
    }
    let ExprKind::Assign {
        op: AssignOp::Assign,
        value,
        ..
    } = &ast.expr(e).kind
    else {
        return None;
    };
    // The value is the parameter, as written: an expression body declares no
    // local, so a local of that name is the parameter (as in
    // `accessor_inline`'s setters).
    let parameter = func
        .parameters
        .as_deref()
        .and_then(|p| p.first())
        .and_then(|p| p.name)
        .map(|n| n.sym)?;
    let resolved = ctx.bodies.units.get(unit.0 as usize)?;
    (matches!(ast.expr(*value).kind, ExprKind::Identifier(n) if n.sym == parameter)
        && matches!(
            resolved.get_resolved(*value),
            Some(Resolved::Parameter { .. } | Resolved::Local(_))
        ))
    .then_some((unit, e))
}

/// A fresh list literal without type arguments, or `null`.
fn fresh_or_null(ast: &ast::Ast, e: ExprId) -> bool {
    match &ast.expr(e).kind {
        ExprKind::Parenthesized(i) => fresh_or_null(ast, *i),
        ExprKind::Null => true,
        ExprKind::List {
            const_: false,
            type_args,
            ..
        } => type_args.is_empty(),
        _ => false,
    }
}

impl Writes {
    /// The write sites of the name `k` in the whole program.
    pub(crate) fn sites(&self, k: &Key) -> u32 {
        self.sites.get(k).copied().unwrap_or(0)
    }

    pub(crate) fn compute(ctx: &Ctx) -> Writes {
        let p = ctx.program;
        let mut w = Writes::default();
        let forwarders: HashMap<(UnitId, ExprId), FunctionElementId> = (0..p.functions.len()
            as u32)
            .map(FunctionElementId)
            .filter_map(|f| forwarding_write(ctx, f).map(|at| (at, f)))
            .collect();
        let key_of = |name: SymbolId, library: LibraryId| {
            let private = ctx.interner.resolve(name).starts_with('_');
            (private.then_some(library), name)
        };
        let names: HashSet<Key> = forwarders
            .values()
            .map(|&f| key_of(p.function(f).name, p.function(f).library))
            .collect();
        for f in p.functions.iter() {
            let k = key_of(f.name, f.library);
            if f.kind == FunctionKind::Setter && names.contains(&k) {
                *w.setter_declarations.entry(k).or_default() += 1;
            }
        }
        for v in p.variables.iter() {
            let k = key_of(v.name, v.library);
            if names.contains(&k) {
                *w.setter_declarations.entry(k).or_default() += 1;
            }
        }
        for (ui, u) in p.units.iter().enumerate() {
            let unit = UnitId(ui as u32);
            let library = p.unit(unit).library;
            let ast = &u.ast;
            let resolved = ctx.bodies.units.get(ui);
            let key = |sym: SymbolId| {
                let private = ctx.interner.resolve(sym).starts_with('_');
                (private.then_some(library), sym)
            };
            // The name written by the target `e`; a local or a parameter is
            // not a field.
            let name = |e: ExprId| -> Option<Key> {
                let mut e = e;
                loop {
                    match &ast.expr(e).kind {
                        ExprKind::Parenthesized(i) => e = *i,
                        ExprKind::Identifier(n) => {
                            let local = resolved.and_then(|r| r.get_resolved(e)).is_some_and(|r| {
                                matches!(r, Resolved::Local(_) | Resolved::Parameter { .. })
                            });
                            return (!local).then(|| key(n.sym));
                        }
                        ExprKind::Property { name, .. } => return Some(key(name.sym)),
                        _ => return None,
                    }
                }
            };
            let mut loop_targets: Vec<ExprId> = Vec::new();
            fn element_targets(el: &CollectionElement, out: &mut Vec<ExprId>) {
                match el {
                    CollectionElement::If { then, else_, .. } => {
                        element_targets(then, out);
                        if let Some(e) = else_ {
                            element_targets(e, out);
                        }
                    }
                    CollectionElement::For { body, .. } => element_targets(body, out),
                    CollectionElement::ForIn { target, body, .. } => {
                        if let ForInTarget::Expression(t) = target {
                            out.push(*t);
                        }
                        element_targets(body, out);
                    }
                    _ => {}
                }
            }
            for (xi, x) in ast.exprs.iter().enumerate() {
                match &x.kind {
                    ExprKind::Assign { op, target, value } => {
                        let fresh =
                            matches!(op, AssignOp::Assign | AssignOp::Compound(BinaryOp::IfNull))
                                && fresh_or_null(ast, *value);
                        if let Some(k) = name(*target) {
                            *w.sites.entry(k).or_default() += 1;
                            let forward = forwarders.get(&(unit, ExprId(xi as u32)));
                            if let Some(&f) = forward {
                                let fe = p.function(f);
                                let setter = key_of(fe.name, fe.library);
                                w.forwards.entry(k).or_default().push((setter, f));
                            } else if !fresh {
                                w.spoiled.insert(k);
                            }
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
                        if let Some(k) = name(*operand) {
                            *w.sites.entry(k).or_default() += 1;
                            w.spoiled.insert(k);
                        }
                    }
                    ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } => {
                        for el in elements.iter() {
                            element_targets(el, &mut loop_targets);
                        }
                    }
                    _ => {}
                }
            }
            for s in ast.stmts.iter() {
                if let StmtKind::ForIn {
                    target: ForInTarget::Expression(t),
                    ..
                } = &s.kind
                {
                    loop_targets.push(*t);
                }
            }
            for t in loop_targets {
                if let Some(k) = name(t) {
                    *w.sites.entry(k).or_default() += 1;
                    w.spoiled.insert(k);
                }
            }
            // The field parameters and the initializer lists of constructors.
            for m in ast.members.iter() {
                let ast::MemberKind::Constructor(c) = &m.kind else {
                    continue;
                };
                for prm in c.parameters.iter() {
                    if prm.this_
                        && let Some(n) = prm.name
                    {
                        *w.sites.entry(key(n.sym)).or_default() += 1;
                        w.spoiled.insert(key(n.sym));
                    }
                }
                for init in c.initializers.iter() {
                    if let ast::Initializer::Field { name, value, .. } = init {
                        *w.sites.entry(key(name.sym)).or_default() += 1;
                        if !fresh_or_null(ast, *value) {
                            w.spoiled.insert(key(name.sym));
                        }
                    }
                }
            }
        }
        w
    }
}

/// The instance field `v` of user code only ever holds a fresh list literal
/// (or `null`): its declaration's initializer is one (or absent, for a
/// nullable field) and so is every value the program writes through its
/// name.
pub(crate) fn fresh_list_field(ctx: &Ctx, v: VariableId) -> bool {
    let var = ctx.program.variable(v);
    if var.static_ || var.class.is_none() || var.late || var.external || var.const_ {
        return false;
    }
    if ctx.libs[var.library.0 as usize].is_sdk {
        return false;
    }
    let VariableRef::Field {
        unit,
        member,
        index,
    } = var.node
    else {
        return false;
    };
    let ast = &ctx.program.unit(unit).ast;
    let ast::MemberKind::Field(list) = &ast.member(member).kind else {
        return false;
    };
    // Without an initializer, a nullable field starts as `null` and a
    // non-nullable one is set by every generative constructor (its
    // initializer list or a field parameter: both in the scan).
    if let Some(i) = list.variables.get(index).and_then(|d| d.initializer)
        && !crate::proven_array::fresh_list_literal(ast, i, list.ty.is_some())
    {
        return false;
    }
    let private = ctx.interner.resolve(var.name).starts_with('_');
    let key = (private.then_some(var.library), var.name);
    let w = ctx.field_writes();
    if w.spoiled.contains(&key) {
        return false;
    }
    // A forwarding setter stores what it receives: fresh when every write of
    // its own name is fresh (none forwarded again), it is the only
    // declaration that name can write (so every write's context is its
    // parameter) and its parameter has the field's type, so the literal's
    // reified type, taken from that context, is the field's.
    let ty = ctx.var_ty(v);
    w.forwards.get(&key).is_none_or(|fs| {
        fs.iter().all(|(setter, f)| {
            !w.spoiled.contains(setter)
                && !w.forwards.contains_key(setter)
                && w.setter_declarations.get(setter) == Some(&1)
                && ctx.outline.functions[f.0 as usize]
                    .parameters
                    .first()
                    .is_some_and(|prm| ctx.ty_of(prm.ty) == ty)
        })
    })
}
