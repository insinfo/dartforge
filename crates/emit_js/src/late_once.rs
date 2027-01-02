//! Production profile: `late` instance fields that every constructor sets
//! before the object can be seen (`docs/JS-PRODUCAO-VELOCIDADE.md` §16.13).
//!
//! A `late` field without an initializer checks each read (`LateError` while
//! it is unset) and, when `final`, each write (`LateError` on the second
//! one). Neither check can fail for a field `x` of a class `C` when:
//!
//! 1. every generative constructor of `C` that does not redirect sets `x`
//!    exactly once, in its initializer list, by a field parameter, or by a
//!    statement `x = e;` / `this.x = e;` at the top level of its body;
//!    No statement before the write can `return` from the constructor.
//! 2. nothing that runs before that write can reach the object: neither the
//!    statements of the body before it nor `e` mention `this` (explicitly,
//!    through an implicit member access, a `super` access or a closure that
//!    would capture it), except for plain accesses to non-virtual fields (a
//!    write, or the read of a field that is not `late`), which run no code of
//!    the program and do not give the object away; and the constructors of the
//!    superclasses, which run before the body, do not mention it either;
//! 3. for a `late final` field, those writes are the only writes of its name
//!    in the whole program (`crate::field_writes`, by name: a private name in
//!    its library, a write by JavaScript through a wrapper included), so no
//!    second write exists;
//! 4. the field is not virtual: nothing overrides it and it overrides
//!    nothing, and its class is a plain class of the program (no mixin, no
//!    native or SDK class).
//!
//! Until the write, the object is only known to the constructors that are
//! running, which do not let it out (2), so no read can happen; the write
//! happens in every construction (1), once (3), and no subclass can turn
//! the access into code (4). A constructor that throws before the write
//! loses the object, which nobody saw. The field is then a plain property,
//! like a non-`late` one.

use crate::ctx::Ctx;
use dartforge_elements::model::{ClassId, ClassKind, UnitId, VariableId, VariableRef};
use dartforge_frontend::ast::{self, AssignOp, ExprId, ExprKind, MemberKind, StmtKind};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::{MemberRef, Resolved};
use rustc_hash::FxHashSet as HashSet;

/// `DARTFORGE_JSPROD_LATE_ONCE=0` keeps the checks.
fn enabled() -> bool {
    dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_ONCE").is_none_or(|v| v != "0")
}

/// The fields of the program proven by the rules of the module.
pub(crate) fn compute(ctx: &Ctx) -> HashSet<VariableId> {
    let mut out = HashSet::default();
    if !ctx.production() || ctx.sdk.is_none() || !enabled() {
        return out;
    }
    for ci in 0..ctx.program.classes.len() {
        let c = ClassId(ci as u32);
        if !plain_class(ctx, c) {
            continue;
        }
        let members = crate::own_sdk::class_members(ctx, c);
        for &(unit, member) in &members {
            let MemberKind::Field(list) = &ctx.program.unit(unit).ast.member(member).kind else {
                continue;
            };
            if !list.late || list.static_ || list.external {
                continue;
            }
            for (index, d) in list.variables.iter().enumerate() {
                if d.initializer.is_some() {
                    continue;
                }
                let Some(v) = field_variable(ctx, c, unit, member, index) else {
                    continue;
                };
                if proven(ctx, c, v, &members) {
                    out.insert(v);
                }
            }
        }
    }
    out
}

/// A class of the program whose fields can be plain properties.
fn plain_class(ctx: &Ctx, c: ClassId) -> bool {
    let class = ctx.program.class(c);
    class.kind == ClassKind::Class
        && class.decl.is_some()
        && !ctx.libs[class.library.0 as usize].is_sdk
        && !ctx.is_mixed_in(c)
        && !crate::own_sdk::is_native_class(ctx, c)
}

/// The variable of the `index`-th declaration of the field `member`.
fn field_variable(
    ctx: &Ctx,
    c: ClassId,
    unit: UnitId,
    member: ast::MemberId,
    index: usize,
) -> Option<VariableId> {
    ctx.program
        .class(c)
        .instance_members
        .values()
        .find_map(|&f| {
            let v = ctx.program.function(f).variable?;
            let var = ctx.program.variable(v);
            matches!(var.node, VariableRef::Field { unit: u, member: m, index: i }
            if u == unit && m == member && i == index)
            .then_some(v)
        })
}

/// The rules 1 to 4 for the field `v` of `c`.
fn proven(ctx: &Ctx, c: ClassId, v: VariableId, members: &[(UnitId, ast::MemberId)]) -> bool {
    let var = ctx.program.variable(v);
    let name = ctx.interner.resolve(var.name);
    let private = name.starts_with('_');
    let non_virtual = if private {
        !crate::module::private_field_is_virtual(ctx, c, name)
    } else {
        crate::own_sdk::non_virtual_field(ctx, c, var.name)
    };
    if !non_virtual || !supers_keep_this(ctx, c) {
        return false;
    }
    let mut writes = 0u32;
    let mut constructors = 0;
    for &(unit, member) in members {
        let ast = &ctx.program.unit(unit).ast;
        let MemberKind::Constructor(k) = &ast.member(member).kind else {
            continue;
        };
        if k.factory {
            continue;
        }
        if k.external || k.primary_body_part {
            return false;
        }
        if k.initializers
            .iter()
            .any(|i| matches!(i, ast::Initializer::Redirect { .. }))
        {
            continue;
        }
        constructors += 1;
        match constructor_write(ctx, c, unit, k, var.name) {
            Some(n) => writes += n,
            None => return false,
        }
    }
    if constructors == 0 {
        // The implicit constructor sets nothing.
        return false;
    }
    if var.final_ {
        let key = (private.then_some(var.library), var.name);
        if ctx.field_writes().sites(&key) != writes {
            return false;
        }
    }
    true
}

/// The writes of `x` that the constructor `k` of `c` makes before the object
/// can be seen (rule 1 and 2): one, or `None` when the constructor does not
/// set it that way.
fn constructor_write(
    ctx: &Ctx,
    c: ClassId,
    unit: UnitId,
    k: &ast::Constructor,
    x: SymbolId,
) -> Option<u32> {
    let early = k
        .parameters
        .iter()
        .filter(|p| p.this_ && p.name.is_some_and(|n| n.sym == x))
        .count()
        + k.initializers
            .iter()
            .filter(|i| matches!(i, ast::Initializer::Field { name, .. } if name.sym == x))
            .count();
    if early > 0 {
        // Before the superclass constructor and the body: nothing can see
        // the object yet. A second write in the body is counted by rule 3
        // (or is a compile-time error).
        return (early == 1).then_some(1);
    }
    let ast = &ctx.program.unit(unit).ast;
    let ast::FunctionBody::Block(b) = k.body else {
        return None;
    };
    let StmtKind::Block(stmts) = &ast.stmt(b).kind else {
        return None;
    };
    let mut before = Vec::new();
    for &s in stmts.iter() {
        if let StmtKind::Expression(e) = &ast.stmt(s).kind
            && let ExprKind::Assign {
                op: AssignOp::Assign,
                target,
                value,
            } = &ast.expr(*e).kind
            && writes_this_field(ctx, unit, *target, x)
        {
            before.push(ast.expr(*value).span);
            return (keeps_this(ctx, c, unit, &before) && !returns_before(ast, &before))
                .then_some(1);
        }
        before.push(ast.stmt(s).span);
    }
    None
}

/// A `return` of the constructor inside `spans` (one of a closure or a local
/// function does not count): it would end the construction without the
/// write, with the object then visible to its creator. A `break` or
/// `continue` before the write only reaches a statement enclosing it, which
/// is itself before the write, so control still reaches the write; a
/// `throw` loses the object.
fn returns_before(ast: &ast::Ast, spans: &[dartforge_diagnostics::Span]) -> bool {
    let inside = |s: dartforge_diagnostics::Span, r: &dartforge_diagnostics::Span| {
        r.start <= s.start && s.end <= r.end
    };
    let in_region = |s: dartforge_diagnostics::Span| spans.iter().any(|r| inside(s, r));
    // The bodies of closures and local functions in the region.
    let mut nested: Vec<dartforge_diagnostics::Span> = Vec::new();
    for x in ast.exprs.iter() {
        if matches!(x.kind, ExprKind::FunctionExpression(_)) && in_region(x.span) {
            nested.push(x.span);
        }
    }
    for st in ast.stmts.iter() {
        if matches!(st.kind, StmtKind::Function(_)) && in_region(st.span) {
            nested.push(st.span);
        }
    }
    ast.stmts.iter().any(|st| {
        matches!(st.kind, StmtKind::Return(_))
            && in_region(st.span)
            && !nested.iter().any(|r| inside(st.span, r))
    })
}

/// `target` is `x` or `this.x`, not a local or a parameter.
fn writes_this_field(ctx: &Ctx, unit: UnitId, target: ExprId, x: SymbolId) -> bool {
    let ast = &ctx.program.unit(unit).ast;
    match &ast.expr(target).kind {
        ExprKind::Identifier(n) if n.sym == x => !matches!(
            resolved(ctx, unit, target),
            Some(Resolved::Local(_) | Resolved::Parameter { .. })
        ),
        ExprKind::Property {
            target: t, name, ..
        } if name.sym == x => {
            matches!(ast.expr(*t).kind, ExprKind::This)
        }
        _ => false,
    }
}

fn resolved(ctx: &Ctx, unit: UnitId, e: ExprId) -> Option<Resolved> {
    ctx.bodies
        .units
        .get(unit.0 as usize)
        .and_then(|r| r.get_resolved(e))
        .cloned()
}

/// The constructors of the superclasses of `c` (up to `Object`) do not let
/// the object out (rule 2): their bodies keep `this` ([`keeps_this`]).
/// Their initializer lists cannot mention it. A mixin application runs no
/// code of its own. A superclass of the SDK other than `Object` is refused.
fn supers_keep_this(ctx: &Ctx, c: ClassId) -> bool {
    let mut k = ctx.program.class(c).supertype_class;
    while let Some(s) = k {
        if Some(s) == ctx.object {
            return true;
        }
        let class = ctx.program.class(s);
        if ctx.libs[class.library.0 as usize].is_sdk || crate::own_sdk::is_native_class(ctx, s) {
            return false;
        }
        if class.decl.is_some() {
            for (unit, member) in crate::own_sdk::class_members(ctx, s) {
                let ast = &ctx.program.unit(unit).ast;
                let MemberKind::Constructor(ctor) = &ast.member(member).kind else {
                    continue;
                };
                if ctor.factory {
                    continue;
                }
                if ctor.external {
                    return false;
                }
                let span = match ctor.body {
                    ast::FunctionBody::Block(b) => ast.stmt(b).span,
                    ast::FunctionBody::Expression(e) => ast.expr(e).span,
                    ast::FunctionBody::Empty => continue,
                    ast::FunctionBody::Native(_) => return false,
                };
                if !keeps_this(ctx, s, unit, &[span]) {
                    return false;
                }
            }
        }
        k = class.supertype_class;
    }
    true
}

/// No expression inside `spans` (of the unit `unit`, in a constructor of `c`)
/// can reach the object under construction: no `this`, no `super`, no
/// implicit access to an instance member, of `c` or of an extension. The
/// exception is a plain access to a non-virtual field, which runs no code of
/// the program: a write `y = e` / `this.y = e` (its value is checked like
/// the rest), or the read of a field that is not `late`. Neither gives the
/// object away: a field only holds `this` if a value `this` was written, and
/// that `this` is refused.
/// Closures and local functions are inside the spans, so a closure that would
/// capture `this` is refused too.
fn keeps_this(ctx: &Ctx, c: ClassId, unit: UnitId, spans: &[dartforge_diagnostics::Span]) -> bool {
    let ast = &ctx.program.unit(unit).ast;
    let inside =
        |s: dartforge_diagnostics::Span| spans.iter().any(|r| r.start <= s.start && s.end <= r.end);
    // The plain field accesses, and their `this`: a write `y = e` to a
    // field, and a read of a field that is not `late` (whose read runs no
    // initializer).
    let mut allowed: HashSet<ExprId> = HashSet::default();
    let mut allow = |e: ExprId, write: bool| {
        let this_ = match &ast.expr(e).kind {
            ExprKind::Identifier(_) => None,
            ExprKind::Property { target: t, .. } if matches!(ast.expr(*t).kind, ExprKind::This) => {
                Some(*t)
            }
            _ => return,
        };
        if plain_field(ctx, c, unit, e).is_some_and(|late| write || !late) {
            allowed.insert(e);
            allowed.extend(this_);
        }
    };
    for (i, x) in ast.exprs.iter().enumerate() {
        if !inside(x.span) {
            continue;
        }
        match &x.kind {
            ExprKind::Assign {
                op: AssignOp::Assign,
                target,
                ..
            } => allow(*target, true),
            ExprKind::Identifier(_) | ExprKind::Property { .. } => allow(ExprId(i as u32), false),
            _ => {}
        }
    }
    for (i, x) in ast.exprs.iter().enumerate() {
        if !inside(x.span) {
            continue;
        }
        let id = ExprId(i as u32);
        let reaches = match &x.kind {
            ExprKind::This => !allowed.contains(&id),
            ExprKind::Super => true,
            ExprKind::Identifier(n) => {
                !allowed.contains(&id) && identifier_reaches_this(ctx, c, unit, id, n.sym)
            }
            _ => false,
        };
        if reaches {
            return false;
        }
    }
    true
}

/// The identifier `id` (`name`) is an implicit access to an instance member
/// of `c` (or an extension member through `this`), or is unresolved and
/// names one.
fn identifier_reaches_this(
    ctx: &Ctx,
    c: ClassId,
    unit: UnitId,
    id: ExprId,
    name: SymbolId,
) -> bool {
    match resolved(ctx, unit, id) {
        Some(Resolved::Member { member, .. }) => !static_member(ctx, &member),
        Some(Resolved::ExtensionMember { .. }) => true,
        Some(_) => false,
        None => instance_member_named(ctx, c, name),
    }
}

fn static_member(ctx: &Ctx, m: &MemberRef) -> bool {
    match m {
        MemberRef::Variable(v) => ctx.program.variable(*v).static_,
        MemberRef::Function(f) => ctx.program.function(*f).static_,
    }
}

/// `c` or one of its superclasses declares an instance member `name` (or
/// its setter).
fn instance_member_named(ctx: &Ctx, c: ClassId, name: SymbolId) -> bool {
    let setter = ctx.sym(&format!("{}_=", ctx.interner.resolve(name)));
    let mut seen = HashSet::default();
    let mut queue = vec![c];
    while let Some(k) = queue.pop() {
        if !seen.insert(k) {
            continue;
        }
        let class = ctx.program.class(k);
        if class.instance_members.contains_key(&name)
            || setter.is_some_and(|s| class.instance_members.contains_key(&s))
        {
            return true;
        }
        queue.extend(class.supertype_class);
        queue.extend(class.mixin_classes.iter().copied());
    }
    false
}

/// `e` (`y` or `this.y`) accesses an instance field of `c` or of a superclass
/// (not of a class that it implements) that nothing overrides and that overrides
/// nothing, so the access stores or loads and runs no code of the program (but the
/// read of a `late` field may run its initializer): `Some(late)`.
fn plain_field(ctx: &Ctx, c: ClassId, unit: UnitId, e: ExprId) -> Option<bool> {
    let v = match resolved(ctx, unit, e)? {
        Resolved::Member {
            member: MemberRef::Variable(v),
            via_super: false,
            ..
        } => v,
        Resolved::Member {
            member: MemberRef::Function(f),
            via_super: false,
            ..
        } => ctx.program.function(f).variable?,
        _ => return None,
    };
    let var = ctx.program.variable(v);
    let owner = var.class?;
    if var.static_ || !crate::field_holders::this_holds(ctx, c, owner) || !plain_class(ctx, owner) {
        return None;
    }
    let name = ctx.interner.resolve(var.name);
    let non_virtual = if name.starts_with('_') {
        !crate::module::private_field_is_virtual(ctx, owner, name)
    } else {
        crate::own_sdk::non_virtual_field(ctx, owner, var.name)
    };
    non_virtual.then_some(var.late)
}
