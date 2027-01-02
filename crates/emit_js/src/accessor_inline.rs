//! Production profile: trivial accessors written where they are called, and
//! the repeated reads of a final field of `this` kept in a local
//! (`docs/JS-PRODUCAO-VELOCIDADE.md` §16).
//!
//! ngx_next keeps the state of a view in one object (`View._d`, a
//! `_ViewData`) and reads it through one-line accessors
//! (`int get _flags => _d.flags`, marked `@pragma('dart2js:prefer-inline')`).
//! The methods of the base class run for every view class of the program, so
//! V8 sees each `this.x` in them with dozens of maps (megamorphic): every
//! accessor is a call through the stub cache, never inlined, and every
//! `this._d` a lookup. `dart2js` inlines the accessors and reads `this._d`
//! once per method (its `t1`). Here, only in the production profile:
//!
//! * **Getters.** A getter whose body is a chain of reads that starts at
//!   `this` (`=> _d.flags`, `=> ref.instance`), or an operation of such reads
//!   with literals and `const` fields (`=> _flags & ViewFlags.destroyed != 0`),
//!   is written in place of `recv.name` when the call has one target in the
//!   closed world: no class that is a subtype of the receiver's static class
//!   declares the member (other than the one that declares this getter), no
//!   mixin declares it, and no class with its own `noSuchMethod` is such a
//!   subtype. The body is read in the getter's library (private names are
//!   its own) and each read goes through the same emission as written by
//!   hand, so a nested trivial getter is inlined too. The receiver is
//!   evaluated once, at the same point: the body must mention `this` once, or
//!   the receiver must be `this` or a local (only `this` when a read of the
//!   body may run code that assigns the local); a body that evaluates something
//!   before `this` (an operation) needs such a receiver as well. A getter with
//!   `@pragma('dart2js:never-inline')` (or `noInline`) is left alone, and so
//!   is one whose body converts a value: a downcast of `dynamic`, by the types
//!   that the class declares (those of the receiver say less: a `C<dynamic>`
//!   may be a `C<int>`), or the instantiation or the tear-off of a function.
//! * **Setters.** A setter `=> chain.f = value` (or the block with that one
//!   statement), with `value` its parameter and `chain` reads of final fields
//!   from `this`, is written at an assignment `recv.name = v` with the same
//!   rules: `recv.chain.f = v`. The original evaluates `v` before
//!   the chain; final fields read the same before and after, without effects.
//! * **Final fields of `this`.** In a synchronous instance method, a final
//!   field of `this` stored as a plain property (not `late`, not overridden,
//!   not of a mixin) read twice or more is read once at the start of the body
//!   (`const t$hf0_ = this._d;`). The initializer lists of all the classes of
//!   an object run before any body, so a method always sees the field
//!   initialized and with its final value; reading a data property has no
//!   effect. Reads inside closures keep `this.x`.
//!
//! `DARTFORGE_JSPROD_INLINE_ACCESSORS=0` and `DARTFORGE_JSPROD_THIS_FIELDS=0`
//! turn them off.

use crate::body::FnEmitter;
use crate::checks::Checks;
use crate::ctx::{Ctx, Member, MemberKind};
use crate::field_holders;
use crate::js::{Js, P_ASSIGN, P_PRIMARY};
use crate::ty::Ty;
use dartforge_elements::model::{
    ClassId, ClassKind, FunctionElementId, FunctionKind, FunctionRef, UnitId, VariableId,
    VariableRef,
};
use dartforge_frontend::ast::{self, BinaryOp, ExprId, ExprKind, FunctionBody, StmtKind};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::table::Type;
use rustc_hash::FxHashMap as HashMap;

/// The largest body (in expression nodes) that is inlined.
const MAX_NODES: u32 = 12;
/// How deep inlined bodies may nest.
const MAX_DEPTH: u32 = 4;
/// Delimiter of the placeholder of a hoisted read of a field of `this`: a
/// control character, which the emitter writes escaped in every string
/// literal and which no name contains, so the text search of
/// [`FnEmitter::finish_this_fields`] finds only placeholders.
const MARK: char = '\u{1}';
/// Prefix of the JS name of a hoisted read (a name of the program that starts
/// with `t$` is renamed by the emitter).
const TOKEN: &str = "t$hf";

/// What one emission context remembers about accessors.
#[derive(Default)]
pub struct Memo {
    getters: HashMap<FunctionElementId, Option<Getter>>,
    setters: HashMap<FunctionElementId, Option<Setter>>,
}

/// An inlinable getter body.
#[derive(Clone, Copy)]
struct Getter {
    unit: UnitId,
    expr: ExprId,
    /// Only reads from `this` (the receiver is evaluated first).
    chain: bool,
    /// How many times the body evaluates `this`.
    this_uses: u32,
    /// Every read of the body is of a plain field, or of a getter like this
    /// one: no code of the program runs between two of them.
    pure: bool,
    /// The body evaluates `this` after a read that may run code of the program.
    this_after_code: bool,
}

/// An inlinable setter body: `target = parameter`.
#[derive(Clone, Copy)]
struct Setter {
    unit: UnitId,
    /// The assignment's target (`chain.f` or an implicit-`this` `f`).
    target: ExprId,
}

fn accessors_on(ctx: &Ctx) -> bool {
    ctx.production()
        && ctx.sdk.is_some()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_INLINE_ACCESSORS")
            .is_none_or(|v| v != "0")
}

fn this_fields_on(ctx: &Ctx) -> bool {
    ctx.production()
        && ctx.sdk.is_some()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_THIS_FIELDS").is_none_or(|v| v != "0")
}

/// A class of the program (not of the SDK, not native, not interop, not a
/// mixin or an extension type): its members are only reached the Dart way.
fn program_class(ctx: &Ctx, c: ClassId) -> bool {
    let class = ctx.program.class(c);
    class.kind == ClassKind::Class
        && !ctx.libs[class.library.0 as usize].is_sdk
        && !ctx.is_js_class(c)
        && !crate::own_sdk::is_native_class(ctx, c)
        && !ctx.is_mixed_in(c)
}

/// Every instance of the static class of `recv_ty` answers `name` with the
/// member that class `owner` declares.
pub(crate) fn single_target(ctx: &Ctx, recv_ty: &Ty, owner: ClassId, names: &[SymbolId]) -> bool {
    let Ty::Iface {
        class: c,
        nullable: false,
        ..
    } = recv_ty
    else {
        return false;
    };
    let c = *c;
    if !program_class(ctx, c) || !program_class(ctx, owner) {
        return false;
    }
    let Some(&first) = names.first() else {
        return false;
    };
    let key = (c, owner, first);
    if let Some(&known) = ctx
        .single_targets()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&key)
    {
        return known;
    }
    let below = |k: ClassId| {
        k == c
            || ctx
                .class_supers(k)
                .binary_search_by_key(&c.0, |x| x.0)
                .is_ok()
    };
    let mut single = true;
    'names: for &name in names {
        // A setter that checks the value and calls `owner`'s.
        if ctx
            .setter_stubs()
            .classes_with(name)
            .iter()
            .any(|&d| below(d))
        {
            single = false;
            break 'names;
        }
        for &d in ctx
            .member_declarers()
            .get(&name)
            .map_or(&[][..], Vec::as_slice)
        {
            if d == owner {
                continue;
            }
            let class = ctx.program.class(d);
            if class.kind == ClassKind::Mixin || ctx.is_mixed_in(d) || below(d) {
                single = false;
                break 'names;
            }
        }
        // A class below the receiver's may reach it only through `implements`
        // and inherit the member from a class that is not below it (`class D
        // extends Base implements C`): its superclass chain must reach
        // `owner` before any other concrete declaration of the name. Mixins
        // declaring the name were rejected above, so the chain walks
        // superclasses only.
        let mut from = std::iter::once(&c).chain(ctx.class_subs(c));
        if !from.all(|&k| inherits_from(ctx, k, owner, name)) {
            single = false;
            break 'names;
        }
    }
    if single {
        single = !ctx.user_nsm_classes().iter().any(|&k| below(k));
    }
    ctx.single_targets()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(key, single);
    single
}

/// Whether every object of class `k` gets the member `name` from the class
/// `owner`: the superclass chain of `k` reaches it before any other concrete
/// declaration of the name. Mixins are not looked at.
///
/// No object has an abstract class, a mixin (`mixin M on Owner` is a subtype
/// whose chain does not reach `Owner`) or an extension type as its class.
///
/// A chain that ends without either is that of a class that implements the
/// interface of a class of another library with private members: nobody can
/// declare them there, and an access throws `NoSuchMethodError`.
pub(crate) fn inherits_from(ctx: &Ctx, k: ClassId, owner: ClassId, name: SymbolId) -> bool {
    let class = ctx.program.class(k);
    if class.modifiers.is_abstract()
        || matches!(class.kind, ClassKind::Mixin | ClassKind::ExtensionType)
    {
        return true;
    }
    let library = ctx.lib_of_class(owner);
    if (ctx.outline.unfit_private_members).contains_key(&(k, name, library)) {
        return false;
    }
    // More steps than classes: a cyclic hierarchy, already an error.
    std::iter::successors(Some(k), |&x| ctx.superclass_of(x))
        .take(ctx.program.classes.len())
        .find(|&x| {
            let member = ctx.declared_for(x, name, library);
            x == owner || member.is_some_and(|m| !ctx.program.function(m).abstract_)
        })
        == Some(owner)
}

/// The `dart2js` pragmas that forbid inlining.
fn never_inline(ctx: &Ctx, fid: FunctionElementId) -> bool {
    crate::checks::function_pragmas(ctx, fid).contains(&crate::checks::Pragma::NeverInline)
}

/// The expression a member body returns: `=> e`, or `{ return e; }`
/// (`{ e; }` for a setter).
fn body_expr(ctx: &Ctx, fid: FunctionElementId) -> Option<(UnitId, ExprId)> {
    let f = ctx.program.function(fid);
    let name = ctx.interner.resolve(f.name);
    if f.static_ || f.abstract_ || f.external || f.variable.is_some() || f.patched_by.is_some() {
        return why("modifiers", name);
    }
    let FunctionRef::Function { unit, function } = f.node else {
        return why("no function node", name);
    };
    let ast = &ctx.program.unit(unit).ast;
    let af = ast.function(function);
    if af.modifier != dartforge_frontend::ast::AsyncModifier::None || !af.type_params.is_empty() {
        return None;
    }
    let e = match af.body {
        FunctionBody::Expression(e) => e,
        FunctionBody::Block(s) => {
            let StmtKind::Block(stmts) = &ast.stmt(s).kind else {
                return None;
            };
            let [only] = stmts.as_ref() else {
                return None;
            };
            match ast.stmt(*only).kind {
                StmtKind::Return(Some(e)) => e,
                StmtKind::Expression(e) if af.parameters.as_ref().is_some_and(|p| p.len() == 1) => {
                    e
                }
                _ => return None,
            }
        }
        _ => return why("body form", name),
    };
    if never_inline(ctx, fid) {
        return None;
    }
    Some((unit, e))
}

fn resolved<'a>(ctx: &Ctx<'a>, unit: UnitId, e: ExprId) -> Option<&'a Resolved> {
    ctx.bodies.units.get(unit.0 as usize)?.get_resolved(e)
}

fn is_static(ctx: &Ctx, member: MemberRef) -> bool {
    match member {
        MemberRef::Variable(v) => ctx.program.variable(v).static_,
        MemberRef::Function(f) => ctx.program.function(f).static_,
    }
}

/// A `const` static field: reading it has no effect.
fn const_static(ctx: &Ctx, member: MemberRef) -> bool {
    matches!(member, MemberRef::Variable(v) if ctx.program.variable(v).static_ && ctx.program.variable(v).const_)
}

const OPERATORS: [BinaryOp; 9] = [
    BinaryOp::BitAnd,
    BinaryOp::BitOr,
    BinaryOp::BitXor,
    BinaryOp::Eq,
    BinaryOp::NotEq,
    BinaryOp::Lt,
    BinaryOp::Gt,
    BinaryOp::LtEq,
    BinaryOp::GtEq,
];

/// The type of `e` is `dynamic` as the class has it. A `T` that is `dynamic` only
/// in the type of the receiver is another thing: the class converts nothing there.
fn is_dynamic(ctx: &Ctx, unit: UnitId, e: ExprId) -> bool {
    (ctx.bodies.units.get(unit.0 as usize))
        .and_then(|types| types.get_type(e))
        .is_none_or(|t| matches!(ctx.table.get(t), Type::Dynamic))
}

/// What [`shape`] counts in a body.
struct Count {
    /// The member checks its implicit downcasts.
    downcasts: bool,
    nodes: u32,
    /// The evaluations of `this`.
    this_uses: u32,
    /// No read runs code of the program.
    pure: bool,
    /// An evaluation of `this` comes after one that may run such code.
    this_after_code: bool,
}

impl Count {
    fn new(ctx: &Ctx, fid: FunctionElementId) -> Count {
        Count {
            downcasts: Checks::of_function(ctx, fid).downcasts,
            nodes: 0,
            this_uses: 0,
            pure: true,
            this_after_code: false,
        }
    }

    /// One more evaluation of `this`; the body is visited in the order in which
    /// it runs.
    fn this(&mut self) {
        self.this_uses += 1;
        self.this_after_code |= !self.pure;
    }
}

/// Whether the read of an instance member runs no code of the program: a plain
/// field that the receiver has (`holds`, asked of the class of the field), or the
/// only target of an inlinable getter whose reads are such.
fn effect_free_read(ctx: &Ctx, member: MemberRef, holds: impl FnOnce(ClassId) -> bool) -> bool {
    let (class, field, fid) = match member {
        MemberRef::Variable(v) => (ctx.program.variable(v).class, Some(v), None),
        MemberRef::Function(f) => {
            let fun = ctx.program.function(f);
            (fun.class, fun.variable, Some(f))
        }
    };
    let Some(class) = class else { return false };
    if let Some(v) = field {
        return plain_field(ctx, class, v) && holds(class);
    }
    let Some(fid) = fid.filter(|&f| ctx.program.function(f).kind == FunctionKind::Getter) else {
        return false;
    };
    let receiver = Ty::Iface {
        class,
        args: vec![],
        nullable: false,
    };
    getter(ctx, fid).is_some_and(|g| g.pure)
        && single_target(ctx, &receiver, class, &[ctx.program.function(fid).name])
}

/// Every object that the receiver `e` can be, in the body of a member of `class`,
/// has the fields that `owner` declares.
fn receiver_holds(
    ctx: &Ctx,
    unit: UnitId,
    class: Option<ClassId>,
    e: ExprId,
    owner: ClassId,
) -> bool {
    match ctx.program.unit(unit).ast.expr(e).kind {
        ExprKind::Parenthesized(x) => receiver_holds(ctx, unit, class, x, owner),
        ExprKind::This => class.is_some_and(|c| field_holders::this_holds(ctx, c, owner)),
        _ => (ctx.bodies.units.get(unit.0 as usize))
            .and_then(|u| u.get_type(e))
            .map(|t| ctx.resolve_param_bound(&ctx.ty_of(t)))
            .is_some_and(|t| field_holders::receiver_holds(ctx, &t, owner)),
    }
}

/// Checks the shape of the body of a getter of `class`: `Some(chain)` when it is
/// inlinable, counting the nodes and the evaluations of `this`. A body that converts
/// a value (to a function, or from `dynamic` to what an operator takes) is not.
fn shape(
    ctx: &Ctx,
    unit: UnitId,
    class: Option<ClassId>,
    e: ExprId,
    count: &mut Count,
) -> Option<bool> {
    count.nodes += 1;
    if count.nodes > MAX_NODES {
        return None;
    }
    if crate::checks::converted(ctx, unit, e) {
        return None;
    }
    let ast = &ctx.program.unit(unit).ast;
    match &ast.expr(e).kind {
        ExprKind::Parenthesized(x) => shape(ctx, unit, class, *x, count),
        ExprKind::This => {
            count.this();
            Some(true)
        }
        ExprKind::Identifier(_) => match resolved(ctx, unit, e)? {
            Resolved::Member {
                member,
                via_super: false,
                ..
            } => {
                if is_static(ctx, *member) {
                    const_static(ctx, *member).then_some(false)
                } else {
                    count.this();
                    count.pure &= effect_free_read(ctx, *member, |owner| {
                        class.is_some_and(|c| field_holders::this_holds(ctx, c, owner))
                    });
                    Some(true)
                }
            }
            _ => None,
        },
        ExprKind::Property {
            target,
            null_aware: false,
            ..
        } => match resolved(ctx, unit, e)? {
            Resolved::Member {
                member,
                via_super: false,
                ..
            } => {
                if is_static(ctx, *member) {
                    // Until its library is loaded, a read through a deferred
                    // prefix throws.
                    (const_static(ctx, *member)
                        && !(ctx.bodies).through_deferred_prefix(ctx.program, unit, *target))
                    .then_some(false)
                } else {
                    // The receiver of a read is itself a chain.
                    let chain = shape(ctx, unit, class, *target, count)?;
                    count.pure &= effect_free_read(ctx, *member, |owner| {
                        receiver_holds(ctx, unit, class, *target, owner)
                    });
                    chain.then_some(true)
                }
            }
            _ => None,
        },
        ExprKind::Int(span) => {
            let text = &ctx.program.unit(unit).source[span.start..span.end];
            (text.len() <= 9 && text.bytes().all(|b| b.is_ascii_digit())).then_some(false)
        }
        ExprKind::Bool(_) | ExprKind::Null => Some(false),
        // An operator of an extension, or of an extension type, is a function:
        // the values alone do not tell it.
        ExprKind::Binary { op, left, right }
            if OPERATORS.contains(op)
                && !resolved(ctx, unit, e).is_some_and(|r| r.is_extension_member(ctx.program)) =>
        {
            shape(ctx, unit, class, *left, count)?;
            shape(ctx, unit, class, *right, count)?;
            let types = ctx.bodies.units.get(unit.0 as usize)?;
            let receiver = types.get_type(*left).map(|t| ctx.ty_of(t));
            // The operand of a number is converted where the operator is written.
            if count.downcasts
                && is_dynamic(ctx, unit, *right)
                && !(receiver.as_ref()).is_some_and(|t| ctx.is_num_like_nullable(t))
                && (types.parameter_types.get(right))
                    .is_some_and(|&t| !crate::own_sdk::is_top(ctx, &ctx.ty_of(t)))
            {
                return None;
            }
            // The operator of any other class is code of the program.
            count.pure &= receiver.is_some_and(|t| ctx.is_js_primitive(&t.non_null()));
            Some(false)
        }
        _ => None,
    }
}

fn getter(ctx: &Ctx, fid: FunctionElementId) -> Option<Getter> {
    if let Some(g) = ctx.accessor_memo.borrow().getters.get(&fid) {
        return *g;
    }
    // A getter that reads itself does not get past this entry.
    ctx.accessor_memo.borrow_mut().getters.insert(fid, None);
    let found = body_expr(ctx, fid).and_then(|(unit, expr)| {
        let mut count = Count::new(ctx, fid);
        let class = ctx.program.function(fid).class;
        let chain = shape(ctx, unit, class, expr, &mut count)?;
        // The object may have the type `int` where the caller sees a `T` as `Object?`
        // or `dynamic`, which takes anything (JS250).
        if count.downcasts
            && is_dynamic(ctx, unit, expr)
            && !matches!(ctx.fn_ty(fid), Ty::Fn { ret, .. } if crate::own_sdk::is_top(ctx, &ret))
        {
            let name = ctx.program.function(fid).name;
            return why("implicit cast", ctx.interner.resolve(name));
        }
        Some(Getter {
            unit,
            expr,
            chain,
            this_uses: count.this_uses,
            pure: count.pure,
            this_after_code: count.this_after_code,
        })
    });
    ctx.accessor_memo.borrow_mut().getters.insert(fid, found);
    found
}

fn setter(ctx: &Ctx, fid: FunctionElementId) -> Option<Setter> {
    if let Some(s) = ctx.accessor_memo.borrow().setters.get(&fid) {
        return *s;
    }
    let name = ctx.interner.resolve(ctx.program.function(fid).name);
    let found = body_expr(ctx, fid).and_then(|(unit, expr)| {
        let ast = &ctx.program.unit(unit).ast;
        let ExprKind::Assign {
            op: dartforge_frontend::ast::AssignOp::Assign,
            target,
            value,
        } = &ast.expr(expr).kind
        else {
            return why("not an assignment", name);
        };
        // The value is the setter's (only) parameter, as written.
        // The body declares no local, so a local is the parameter; the name
        // says it too.
        let parameter = match ctx.program.function(fid).node {
            FunctionRef::Function { function, .. } => ast
                .function(function)
                .parameters
                .as_deref()
                .and_then(|p| p.first())
                .and_then(|p| p.name)
                .map(|n| n.sym),
            _ => None,
        };
        let value_is_param = matches!(ast.expr(*value).kind, ExprKind::Identifier(n) if Some(n.sym) == parameter)
            && matches!(
                resolved(ctx, unit, *value),
                Some(Resolved::Parameter { .. } | Resolved::Local(_))
            );
        if !value_is_param {
            return why(&format!("value {:?}", resolved(ctx, unit, *value)), name);
        }
        if crate::checks::converted(ctx, unit, *value) {
            return why("converted value", name);
        }
        match &ast.expr(*target).kind {
            ExprKind::Identifier(_) => {}
            ExprKind::Property {
                target: chain,
                null_aware: false,
                ..
            } => {
                let class = ctx.program.function(fid).class;
                if shape(ctx, unit, class, *chain, &mut Count::new(ctx, fid)) != Some(true) {
                    return why("target chain", name);
                }
            }
            _ => return why("target form", name),
        }
        Some(Setter {
            unit,
            target: *target,
        })
    });
    ctx.accessor_memo.borrow_mut().setters.insert(fid, found);
    found
}

/// What the direct emitter writes in place of a read through `fid`, or of a call
/// of it without arguments, has the receiver more or less than once: it does so
/// only for a plain name ([`pure_receiver`]).
pub(crate) fn needs_name(ctx: &Ctx, fid: FunctionElementId) -> bool {
    let f = ctx.program.function(fid);
    match f.variable {
        Some(v) => ctx.program.variable(v).late && late_read_on(ctx),
        None if f.kind == FunctionKind::Getter => {
            accessors_on(ctx) && getter(ctx, fid).is_some_and(|g| !g.chain || g.this_uses != 1)
        }
        None => accessors_on(ctx) && has_empty_body(ctx, fid),
    }
}

/// A receiver the inlined body may evaluate in any order, or more than once.
fn pure_receiver(recv: &Js) -> bool {
    crate::expr::is_simple(&recv.code)
}

/// A method of an instance that does nothing.
fn has_empty_body(ctx: &Ctx, fid: FunctionElementId) -> bool {
    let f = ctx.program.function(fid);
    if f.static_ || f.abstract_ || f.external || f.patched_by.is_some() {
        return false;
    }
    let FunctionRef::Function { unit, function } = f.node else {
        return false;
    };
    let ast = &ctx.program.unit(unit).ast;
    let af = ast.function(function);
    af.modifier == dartforge_frontend::ast::AsyncModifier::None
        && matches!(af.body, FunctionBody::Block(s)
            if matches!(&ast.stmt(s).kind, StmtKind::Block(stmts) if stmts.is_empty()))
        && !never_inline(ctx, fid)
}

/// The same declaration as the analysis resolved (an implicit accessor is
/// its field).
fn same_declaration(ctx: &Ctx, kind: MemberKind, member: MemberRef) -> bool {
    let function_variable = |f: FunctionElementId| ctx.program.function(f).variable;
    let (f, v) = match kind {
        MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f) => {
            (Some(f), function_variable(f))
        }
        MemberKind::Field(v) => (None, Some(v)),
    };
    match member {
        MemberRef::Function(g) => f == Some(g) || (v.is_some() && function_variable(g) == v),
        MemberRef::Variable(w) => v == Some(w),
    }
}

/// `DARTFORGE_JSPROD_ACCESSORS_WHY=1`: why an accessor was not inlined.
fn why<T>(what: &str, name: &str) -> Option<T> {
    if dartforge_elements::env_switch!("DARTFORGE_JSPROD_ACCESSORS_WHY").is_some_and(|v| v != "0") {
        eprintln!("accessor_inline: {name}: {what}");
    }
    None
}

/// A final instance field stored as a plain data property on every instance
/// that has it: not `late`, not overridden, not overriding, not of a mixin. The
/// object that is read may be one that only implements its class
/// ([`crate::field_holders`]).
pub(crate) fn stable_field(ctx: &Ctx, m: &Member) -> bool {
    let MemberKind::Field(v) = m.kind else {
        return false;
    };
    ctx.program.variable(v).final_ && plain_field(ctx, m.class, v)
}

/// An instance field of `class` stored as a plain data property on every
/// instance that has it (final or not): not `late`, not overridden, not
/// overriding, not of a mixin. Reading it there has no effect; the object that is
/// read may be one that only implements `class` ([`crate::field_holders`]).
pub(crate) fn plain_field(ctx: &Ctx, class: ClassId, v: VariableId) -> bool {
    let var = ctx.program.variable(v);
    if var.late || var.static_ || var.external || !program_class(ctx, class) {
        return false;
    }
    crate::module::field_form(ctx, class, v) == crate::module::FieldForm::Plain
}

/// `DARTFORGE_JSPROD_LATE_READ=1` reads the storage of a `late` field before
/// its getter. Off by default: each read site repeats the storage and the
/// getter, which costs 4.5% of gzip on the synth1000
/// (`docs/JS-PRODUCAO-VELOCIDADE.md` §16.11).
fn late_read_on(ctx: &Ctx) -> bool {
    ctx.production()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_READ").is_some_and(|v| v == "1")
}

/// `DARTFORGE_JSPROD_LATE_TRUST=0` keeps the getter of a field with
/// `@pragma('dart2js:late:trust')`.
fn late_trust_on(ctx: &Ctx) -> bool {
    ctx.production()
        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LATE_TRUST").is_none_or(|v| v != "0")
}

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// `(recv[store] ?? <getter read>)` for a `late` field of a non-nullable
    /// type that nobody overrides: the storage holds `null` until the field
    /// is set or initialized, and the getter (which initializes it or throws
    /// `LateError`) only runs then. Where the storage is missing (an
    /// implementation of the class through `implements`), the read is
    /// `undefined` and the getter answers too. `js` is the getter read; the
    /// receiver is read twice, so it must be a plain name.
    ///
    /// With `@pragma('dart2js:late:trust')` and no initializer (whatever the
    /// type), the read is
    /// `recv[store]` alone, as in `dart2js`: from `this`, or from a receiver
    /// whose class reaches only this declaration ([`single_target`]), so that
    /// an implementation keeps its own getter.
    pub(crate) fn late_field_read(
        &self,
        recv: &Js,
        recv_ty: &Ty,
        m: &Member,
        js: &str,
    ) -> Option<Js> {
        let (read, trust) = (late_read_on(self.ctx), late_trust_on(self.ctx));
        if !read && !trust {
            return None;
        }
        let v = match m.kind {
            MemberKind::Field(v) => v,
            MemberKind::Getter(f) => self.ctx.program.function(f).variable?,
            _ => return None,
        };
        let var = self.ctx.program.variable(v);
        let class = var.class?;
        if !var.late || var.static_ || var.external || !program_class(self.ctx, class) {
            return None;
        }
        // A field stored as a plain property (trusted, or set by every
        // constructor) is read as such.
        if crate::module::plain_late(self.ctx, class, v).is_some() {
            return None;
        }
        let VariableRef::Field {
            unit,
            member,
            index,
        } = var.node
        else {
            return None;
        };
        let ast::MemberKind::Field(list) = &self.ctx.program.unit(unit).ast.member(member).kind
        else {
            return None;
        };
        let name = self.ctx.interner.resolve(var.name);
        let private = name.starts_with('_');
        // `crate::module::emit_class`: a private `late` field without an
        // initializer is stored by the `dart.lateField` helper instead.
        let initialized = list.variables.get(index)?.initializer.is_some();
        if private && !initialized && self.ctx.sdk.is_some() {
            return None;
        }
        // Trusted only without an initializer: the getter still runs it.
        let trusted = trust && !initialized && crate::checks::late_trusted(self.ctx, v);
        if !trusted && !read {
            return None;
        }
        let this_recv = recv.code == "this" || recv.code == "t$this";
        if trusted {
            let held = if this_recv {
                self.this_holds(class)
            } else {
                single_target(self.ctx, recv_ty, class, &[var.name])
            };
            if !held {
                return None;
            }
        } else if !crate::expr::is_simple(&recv.code)
            || self.ctx.is_potentially_nullable(&self.ctx.var_ty(v))
        {
            return None;
        }
        let virtual_ = if private {
            crate::module::private_field_is_virtual(self.ctx, class, name)
        } else {
            !crate::own_sdk::non_virtual_field(self.ctx, class, var.name)
        };
        if virtual_ {
            return None;
        }
        let cname = self.ctx.class_name(class);
        let library = self.ctx.program.class(class).library;
        let store = self.private_sym(library, &format!("_#{cname}#{name}"));
        if trusted {
            return Some(Js::new(
                format!("{}[{store}]", recv.at(P_PRIMARY)),
                P_PRIMARY,
            ));
        }
        // `recv` is a name: the older form of `??` reads the field twice.
        if self.ctx.legacy_browsers() {
            let field = format!("{}[{store}]", recv.code);
            return Some(Js::prim(format!("({field} == null ? {js} : {field})")));
        }
        Some(Js::prim(format!("({}[{store}] ?? {js})", recv.code)))
    }

    /// The body of `fid` gives a value of type `got` where it needs a `want`
    /// with no check: the type proves it, or the function trusts its implicit
    /// casts. `dynamic`, alone or inside a type, proves nothing (JS141). Not where the
    /// conversion gives the value its class ([`Ctx::adoption`]).
    fn fits_unchecked(&self, fid: FunctionElementId, got: &Ty, want: &Ty) -> bool {
        self.ctx.proves_subtype(got, want)
            || (!Checks::of_function(self.ctx, fid).downcasts
                && self.ctx.adoption(want).is_none()
                && self.ctx.fits_with_check(got, want))
    }

    /// `recv.name` through the getter of `m` (of type `ty`), written in place
    /// when it is trivial and the only target.
    pub(crate) fn inline_getter(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        m: &Member,
        ty: &Ty,
    ) -> Option<(Js, Ty)> {
        let MemberKind::Getter(fid) = m.kind else {
            return None;
        };
        if self.inline_depth >= MAX_DEPTH || !accessors_on(self.ctx) {
            return None;
        }
        let g = getter(self.ctx, fid)?;
        if (!g.chain || g.this_uses != 1) && !pure_receiver(recv) {
            return None;
        }
        // The body reads the receiver again after a getter that may assign the
        // variable that holds it.
        if g.this_after_code && !matches!(recv.code.as_str(), "this" | "t$this") {
            return None;
        }
        let name = self.ctx.program.function(fid).name;
        if !single_target(self.ctx, recv_ty, m.class, &[name]) {
            return None;
        }
        let this_ty = self.ctx.as_super(&recv_ty.non_null(), m.class)?;
        let (js, got) = self.in_body_of(g.unit, fid, m.class, |s| {
            s.inline_expr(g.expr, recv, &this_ty)
        })?;
        self.fits_unchecked(fid, &got, ty).then(|| (js, ty.clone()))
    }

    /// `recv.name = v` through a setter, written in place when it is trivial
    /// and the only target.
    pub(crate) fn inline_setter(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        name: &str,
        v: &Js,
    ) -> Option<Js> {
        if self.inline_depth >= MAX_DEPTH || !accessors_on(self.ctx) {
            return None;
        }
        let Some(m) = self.ctx.lookup_member(recv_ty, name, true, self.lib) else {
            return why("no setter", name);
        };
        let MemberKind::Setter(fid) = m.kind else {
            return why(&format!("written member {:?}", m.kind), name);
        };
        if self.ctx.is_js_member_kind(&m.kind) {
            return None;
        }
        let Some(s) = setter(self.ctx, fid) else {
            return why("setter body", name);
        };
        // A setter that checks its value (covariant parameter) is called.
        if self
            .ctx
            .sym(name)
            .is_none_or(|sym| crate::own_sdk::setter_param_checked(self.ctx, m.class, fid, sym))
        {
            return why("covariant parameter", name);
        }
        let names: Vec<SymbolId> = [self.ctx.sym(&format!("{name}_=")), self.ctx.sym(name)]
            .into_iter()
            .flatten()
            .collect();
        if names.len() != 2 || !single_target(self.ctx, recv_ty, m.class, &names) {
            return why("not the single target", name);
        }
        let this_ty = self.ctx.as_super(&recv_ty.non_null(), m.class)?;
        let param_ty = self.ctx.member_ty(&m);
        self.in_body_of(s.unit, fid, m.class, |e| {
            let ast = &e.ctx.program.unit(e.unit).ast;
            let (chain, chain_ty, field) = match &ast.expr(s.target).kind {
                ExprKind::Identifier(n) => (recv.clone(), this_ty.clone(), n.sym),
                ExprKind::Property {
                    target,
                    name: written,
                    ..
                } => {
                    let (target, field) = (*target, written.sym);
                    let Some((j, t)) = e.inline_stable_chain(target, recv, &this_ty) else {
                        return why("chain", name);
                    };
                    (j, t, field)
                }
                _ => return None,
            };
            let field = e.ctx.interner.resolve(field).to_string();
            let Some(Resolved::Member {
                class: owner,
                member,
                via_super: false,
            }) = resolved(e.ctx, e.unit, s.target)
            else {
                return None;
            };
            let Some(target) = e.ctx.lookup_member(&chain_ty, &field, true, e.lib) else {
                return why("no written member", name);
            };
            if target.class != *owner || e.ctx.is_js_member_kind(&target.kind) {
                return why("written member of another class", name);
            }
            if !same_declaration(e.ctx, target.kind, *member) {
                return why("another field declaration", name);
            }
            if !e.fits_unchecked(fid, &param_ty, &e.ctx.member_ty(&target)) {
                return why("value type", name);
            }
            if let Some(js) = e.inline_setter(&chain, &chain_ty, &field, v) {
                return Some(js);
            }
            // A covariant field stored without a setter of its own checks
            // through its key method (`module::checked_setter_key`). `chain`
            // is not the caller's `this`: it is seen through the setter's
            // receiver type, whose type arguments may be wider than the
            // object's (`Box<Object> inner = Box<int>()`), and
            // `fits_unchecked` only compares static types (JS310).
            if let Some(js) = e.checked_field_write(None, &chain, &chain_ty, &field, v) {
                return Some(js);
            }
            // What the setter's own body writes (a field's setter that checks
            // the value, or another setter, is called the same way).
            let access = e.member_access(&chain_ty, &field, true);
            let chain = e.native_receiver(&chain, &chain_ty, &field, true);
            Some(Js::new(
                format!("{}{access} = {}", chain.at(P_PRIMARY), v.at(P_ASSIGN)),
                P_ASSIGN,
            ))
        })
    }

    /// `recv.name()` of a method whose only target has an empty body: nothing
    /// to call (`void 0`, what the call returns). The receiver must have no
    /// effect to evaluate.
    pub(crate) fn empty_call(&mut self, recv: &Js, recv_ty: &Ty, m: &Member) -> Option<Js> {
        let MemberKind::Method(fid) = m.kind else {
            return None;
        };
        if !accessors_on(self.ctx) || !pure_receiver(recv) || self.ctx.is_js_member_kind(&m.kind) {
            return None;
        }
        if !has_empty_body(self.ctx, fid) {
            return None;
        }
        let name = self.ctx.program.function(fid).name;
        single_target(self.ctx, recv_ty, m.class, &[name]).then(|| Js::prim("void 0"))
    }

    /// Runs `f` with the body of the member `fid` of `class` in `unit` as the source
    /// of names, where private names are that library's, and with the checks of `fid`.
    fn in_body_of<R>(
        &mut self,
        unit: UnitId,
        fid: FunctionElementId,
        class: ClassId,
        f: impl FnOnce(&mut Self) -> Option<R>,
    ) -> Option<R> {
        let saved = (self.unit, self.lib, self.checks);
        self.unit = unit;
        self.lib = self.ctx.lib_of_class(class);
        self.checks = Checks::of_function(self.ctx, fid);
        self.inline_depth += 1;
        let r = f(self);
        self.inline_depth -= 1;
        (self.unit, self.lib, self.checks) = saved;
        r
    }

    /// The body that is written in place checks the member `m` of `target`, that it
    /// reads, or without `read` what the call of `m` returns: the declared type uses a
    /// type parameter of its class in a contravariant position
    /// ([`FnEmitter::contravariant_read_check`]). The type of the check has the type
    /// arguments of the object that runs the body. The caller only knows those of a
    /// static type, so it calls such an accessor (JS336).
    fn checks_read(&self, target: Option<ExprId>, m: &Member, read: bool) -> bool {
        let Some(mut target) = target.filter(|_| self.checks.downcasts) else {
            return false;
        };
        while let ExprKind::Parenthesized(x) = self.expr(target).kind {
            target = x;
        }
        !matches!(self.expr(target).kind, ExprKind::This) && self.contravariant_member(m, read)
    }

    /// The receiver chain of an inlined setter: reads of stable fields only.
    fn inline_stable_chain(&mut self, e: ExprId, recv: &Js, this_ty: &Ty) -> Option<(Js, Ty)> {
        let ast = &self.ctx.program.unit(self.unit).ast;
        let (target, name) = match &ast.expr(e).kind {
            ExprKind::Parenthesized(x) => return self.inline_stable_chain(*x, recv, this_ty),
            ExprKind::This => return Some((recv.clone(), this_ty.clone())),
            ExprKind::Identifier(n) => (None, n.sym),
            ExprKind::Property {
                target,
                name,
                null_aware: false,
            } => (Some(*target), name.sym),
            _ => return None,
        };
        let (base, base_ty) = match target {
            None => (recv.clone(), this_ty.clone()),
            Some(t) => self.inline_stable_chain(t, recv, this_ty)?,
        };
        if base_ty.is_nullable() {
            return None;
        }
        let name = self.ctx.interner.resolve(name).to_string();
        let Some(Resolved::Member {
            class: owner,
            member,
            via_super: false,
        }) = resolved(self.ctx, self.unit, e)
        else {
            return None;
        };
        let m = self.ctx.lookup_member(&base_ty, &name, false, self.lib)?;
        if m.class != *owner
            || !same_declaration(self.ctx, m.kind, *member)
            || !stable_field(self.ctx, &m)
            || self.checks_read(target, &m, true)
            || !target.map_or_else(
                || {
                    this_ty
                        .class()
                        .is_some_and(|c| field_holders::this_holds(self.ctx, c, m.class))
                },
                |t| receiver_holds(self.ctx, self.unit, this_ty.class(), t, m.class),
            )
        {
            return None;
        }
        Some(self.emit_member_get(&base, &base_ty, &name, Some(m)))
    }

    /// An inlined getter body, with `recv` (of type `this_ty`) as `this`.
    fn inline_expr(&mut self, e: ExprId, recv: &Js, this_ty: &Ty) -> Option<(Js, Ty)> {
        let ast = &self.ctx.program.unit(self.unit).ast;
        match &ast.expr(e).kind {
            ExprKind::Parenthesized(x) => self.inline_expr(*x, recv, this_ty),
            ExprKind::This => Some((recv.clone(), this_ty.clone())),
            ExprKind::Int(span) => {
                let text = self.text(*span).to_string();
                Some((Js::prim(text), self.ctx.t_int()))
            }
            ExprKind::Bool(b) => Some((Js::prim(b.to_string()), self.ctx.t_bool())),
            ExprKind::Null => Some((Js::prim("null"), Ty::Null)),
            ExprKind::Identifier(n) => {
                let name = self.ctx.interner.resolve(n.sym).to_string();
                self.inline_read(e, None, &name, recv, this_ty)
            }
            ExprKind::Property {
                target,
                name,
                null_aware: false,
            } => {
                let name = self.ctx.interner.resolve(name.sym).to_string();
                self.inline_read(e, Some(*target), &name, recv, this_ty)
            }
            ExprKind::Binary { op, left, right } if OPERATORS.contains(op) => {
                let (op, left, right) = (*op, *left, *right);
                let (l, lt) = self.inline_expr(left, recv, this_ty)?;
                let (r, rt) = self.inline_expr(right, recv, this_ty)?;
                let operator =
                    self.ctx
                        .lookup_member(&lt, crate::expr::binop_name(op), false, self.lib);
                if operator.is_some_and(|m| self.checks_read(Some(left), &m, false)) {
                    return None;
                }
                Some(self.emit_binop_values(op, l, &lt, r, &rt, None))
            }
            _ => None,
        }
    }

    /// A read in an inlined body: a `const` static field, or an instance
    /// member of `target` (`this` when `None`).
    fn inline_read(
        &mut self,
        e: ExprId,
        target: Option<ExprId>,
        name: &str,
        recv: &Js,
        this_ty: &Ty,
    ) -> Option<(Js, Ty)> {
        let Resolved::Member {
            class: owner,
            member,
            via_super: false,
        } = resolved(self.ctx, self.unit, e)?
        else {
            return None;
        };
        let (owner, member) = (*owner, *member);
        if is_static(self.ctx, member) {
            let MemberRef::Variable(v) = member else {
                return None;
            };
            if !const_static(self.ctx, member) {
                return None;
            }
            return Some(self.emit_static_get(owner, name, MemberKind::Field(v)));
        }
        let (base, base_ty) = match target {
            None => (recv.clone(), this_ty.clone()),
            Some(t) => self.inline_expr(t, recv, this_ty)?,
        };
        if base_ty.is_nullable() || base_ty.is_dynamic() {
            return None;
        }
        let m = self.ctx.lookup_member(&base_ty, name, false, self.lib)?;
        if m.class != owner
            || !same_declaration(self.ctx, m.kind, member)
            || !matches!(m.kind, MemberKind::Field(_) | MemberKind::Getter(_))
            || self.ctx.is_js_member_kind(&m.kind)
            || self.checks_read(target, &m, true)
        {
            return None;
        }
        Some(self.emit_member_get(&base, &base_ty, name, Some(m)))
    }

    /// Every object that `this` can be here has the fields that `owner` declares.
    pub(crate) fn this_holds(&self, owner: ClassId) -> bool {
        match (&self.extension_this, self.class) {
            (Some(t), _) => {
                let t = self.ctx.resolve_param_bound(t);
                field_holders::receiver_holds(self.ctx, &t, owner)
            }
            (None, Some(c)) => field_holders::this_holds(self.ctx, c, owner),
            (None, None) => false,
        }
    }

    /// Starts collecting the reads of final fields of `this` of a synchronous
    /// instance method body ([`Self::finish_this_fields`] closes it).
    pub(crate) fn start_this_fields(&mut self) {
        let class = self.class.map(|c| self.ctx.program.class(c).kind);
        if class == Some(ClassKind::Class)
            && !self.is_static
            && self.extension_this.is_none()
            && self.async_kind == crate::body::AsyncKind::None
            && this_fields_on(self.ctx)
        {
            self.this_fields = Some(Vec::new());
        }
    }

    /// The placeholder of `this{access}` when `m` is a stable field read
    /// directly in the method body.
    pub(crate) fn this_field_read(&mut self, recv: &Js, m: &Member, access: &str) -> Option<Js> {
        if recv.code != "this" || self.fn_depth != 0 || self.this_fields.is_none() {
            return None;
        }
        if !stable_field(self.ctx, m) || !self.this_holds(m.class) {
            return None;
        }
        let fields = self.this_fields.as_mut()?;
        let i = match fields.iter().position(|a| a == access) {
            Some(i) => i,
            None => {
                fields.push(access.to_string());
                fields.len() - 1
            }
        };
        Some(Js::prim(format!("{MARK}{i}{MARK}")))
    }

    /// Writes the collected reads into `body`: a field read twice or more is
    /// read once at the start, a field read once is read in place.
    pub(crate) fn finish_this_fields(&mut self, body: String) -> String {
        let Some(fields) = self.this_fields.take() else {
            return body;
        };
        if fields.is_empty() {
            return body;
        }
        let mut head = String::new();
        let mut out = body;
        for (i, access) in fields.iter().enumerate() {
            let mark = format!("{MARK}{i}{MARK}");
            let uses = out.matches(mark.as_str()).count();
            if uses >= 2 {
                let name = format!("{TOKEN}{i}_");
                head.push_str(&format!("const {name} = this{access};\n"));
                out = out.replace(mark.as_str(), &name);
            } else if uses == 1 {
                out = out.replacen(mark.as_str(), &format!("this{access}"), 1);
            }
        }
        head.push_str(&out);
        head
    }
}
