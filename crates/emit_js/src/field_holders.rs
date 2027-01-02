//! Which objects have the storage of an instance field.
//!
//! A field that nothing overrides is a data property of the objects that the
//! constructors of its class initialize ([`crate::module::FieldForm`]): those
//! whose superclasses, or the mixins applied to them, include that class. A
//! class that only implements it has a member of the same name and of its own,
//! which may be a getter, and the static type of both is the same. So how the
//! field is stored is one question, and whether the object that a read finds has
//! it is another: an optimization that needs a read without effects, a value that
//! does not change or a value that only the field's own writes give asks both.

use crate::ctx::Ctx;
use crate::ty::Ty;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{
    ClassId, ClassKind, FunctionElementId, FunctionRef, LibraryId, VariableId,
};
use dartforge_frontend::ast::ExprKind;
use dartforge_intern::SymbolId;
use rustc_hash::FxHashMap as HashMap;
use std::sync::{Mutex, OnceLock};

/// What one emission remembers, for all its contexts.
#[derive(Default)]
pub(crate) struct Memo {
    /// The classes that apply each mixin, in id order.
    appliers: OnceLock<HashMap<ClassId, Vec<ClassId>>>,
    /// The mixins whose members access `super.name`, by name; in production only
    /// the members that are emitted.
    super_accesses: OnceLock<HashMap<SymbolId, Vec<ClassId>>>,
    /// The answers of [`receiver_holds`], by class and class of the field.
    receivers: Mutex<HashMap<(ClassId, ClassId), bool>>,
}

impl Memo {
    fn appliers(&self, ctx: &Ctx, m: ClassId) -> &[ClassId] {
        self.appliers
            .get_or_init(|| {
                let mut out: HashMap<ClassId, Vec<ClassId>> = HashMap::default();
                for k in (0..ctx.program.classes.len() as u32).map(ClassId) {
                    for m in ctx.applied_mixins(k) {
                        let classes = out.entry(m).or_default();
                        if classes.last() != Some(&k) {
                            classes.push(k);
                        }
                    }
                }
                out
            })
            .get(&m)
            .map_or(&[], Vec::as_slice)
    }

    fn super_accesses(&self, ctx: &Ctx, name: SymbolId) -> &[ClassId] {
        self.super_accesses
            .get_or_init(|| find_super_accesses(ctx))
            .get(&name)
            .map_or(&[], Vec::as_slice)
    }
}

fn find_super_accesses(ctx: &Ctx) -> HashMap<SymbolId, Vec<ClassId>> {
    // The members of the mixins, by unit.
    let mut members: HashMap<u32, Vec<(Span, ClassId)>> = HashMap::default();
    for (i, class) in ctx.program.classes.iter().enumerate() {
        if class.kind != ClassKind::Mixin || class.decl.is_none() {
            continue;
        }
        let m = ClassId(i as u32);
        for (unit, member) in crate::own_sdk::class_members(ctx, m) {
            let span = ctx.program.unit(unit).ast.member(member).span;
            members.entry(unit.0).or_default().push((span, m));
        }
    }
    // The members that the program does not reach have no text. The dead
    // declarations of the library (`patched_by`) keep the answer of their mixin.
    let mut dead: HashMap<u32, Vec<Span>> = HashMap::default();
    for (i, function) in ctx.program.functions.iter().enumerate() {
        let of_mixin =
            (function.class).is_some_and(|c| ctx.program.class(c).kind == ClassKind::Mixin);
        if of_mixin
            && function.patched_by.is_none()
            && ctx.fn_state(FunctionElementId(i as u32)) == crate::filter::State::Dead
            && let FunctionRef::Function { unit, function } = function.node
        {
            let span = ctx.program.unit(unit).ast.function(function).span;
            dead.entry(unit.0).or_default().push(span);
        }
    }
    let mut out: HashMap<SymbolId, Vec<ClassId>> = HashMap::default();
    for (unit, members) in members {
        let dead = dead.get(&unit).map_or(&[][..], Vec::as_slice);
        let ast = &ctx.program.units[unit as usize].ast;
        for e in ast.exprs.iter() {
            let ExprKind::Property { target, name, .. } = &e.kind else {
                continue;
            };
            let within = |span: &Span| span.start <= e.span.start && e.span.end <= span.end;
            if !matches!(ast.expr(*target).kind, ExprKind::Super) || dead.iter().any(within) {
                continue;
            }
            for &(span, m) in &members {
                if within(&span) {
                    let mixins = out.entry(name.sym).or_default();
                    if !mixins.contains(&m) {
                        mixins.push(m);
                    }
                }
            }
        }
    }
    out
}

/// `k` and its superclasses.
fn superclasses(ctx: &Ctx, k: ClassId) -> impl Iterator<Item = ClassId> {
    // More steps than classes: a cyclic hierarchy, already an error.
    std::iter::successors(Some(k), move |&x| ctx.superclass_of(x)).take(ctx.program.classes.len())
}

/// An object of class `k` has the fields that `owner` declares.
fn carries(ctx: &Ctx, k: ClassId, owner: ClassId) -> bool {
    let mixin = ctx.is_mixed_in(owner);
    superclasses(ctx, k).any(|x| x == owner || (mixin && ctx.applied_mixins(x).contains(&owner)))
}

/// Every object that runs a member of `c` has, as `this`, the fields that `owner`
/// declares. The `this` of a mixin is an object of a class that applies it, which
/// may only implement what the mixin is `on`.
pub(crate) fn this_holds(ctx: &Ctx, c: ClassId, owner: ClassId) -> bool {
    (ctx.program.class(c).kind == ClassKind::Mixin || carries(ctx, c, owner))
        && ctx
            .field_holders()
            .appliers(ctx, c)
            .iter()
            .all(|&k| carries(ctx, k, owner))
}

/// Every object of the static type `receiver` has the fields that `owner`
/// declares.
pub(crate) fn receiver_holds(ctx: &Ctx, receiver: &Ty, owner: ClassId) -> bool {
    let Ty::Iface {
        class: c,
        nullable: false,
        ..
    } = receiver
    else {
        return false;
    };
    let c = *c;
    if ctx.program.class(c).kind == ClassKind::ExtensionType {
        return false;
    }
    let known = || {
        ctx.field_holders()
            .receivers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    };
    if let Some(&holds) = known().get(&(c, owner)) {
        return holds;
    }
    // No object has an abstract or a sealed class, a mixin or an extension type as its class.
    let holds = std::iter::once(&c).chain(ctx.class_subs(c)).all(|&k| {
        let class = ctx.program.class(k);
        class.modifiers.abstract_
            || class.modifiers.sealed
            || matches!(class.kind, ClassKind::Mixin | ClassKind::ExtensionType)
            || carries(ctx, k, owner)
    });
    known().insert((c, owner), holds);
    holds
}

/// The field that `super.name` is in a member of `c`, with the class that declares
/// it, when every object that runs the member has it. The declarations are asked for
/// in the order in which a call finds them, without the interfaces: one that `c`
/// implements may declare the name too, and its field is not the one that is read.
///
/// In a mixin it has to be the same field in every class that applies it: the one
/// that the first of them has above the mixin. A field that is not virtual has no
/// other declaration above or below it, so it is then the one of the others too.
pub(crate) fn super_field(ctx: &Ctx, c: ClassId, name: SymbolId) -> Option<(ClassId, VariableId)> {
    let library = ctx.lib_of_class(c);
    if ctx.program.class(c).kind != ClassKind::Mixin {
        return field_above(ctx, c, &ctx.applied_mixins(c), name, library);
    }
    if !ctx.production() {
        return None;
    }
    let appliers = ctx.field_holders().appliers(ctx, c);
    let &first = appliers.first()?;
    let applied = ctx.applied_mixins(first);
    let at = applied.iter().position(|&x| x == c)?;
    let (owner, v) = field_above(ctx, first, &applied[..at], name, library)?;
    appliers
        .iter()
        .all(|&k| carries(ctx, k, owner))
        .then_some((owner, v))
}

/// What `name` is in the superclass of `k` with the mixins `applied` over it, if it
/// is a field.
fn field_above(
    ctx: &Ctx,
    k: ClassId,
    applied: &[ClassId],
    name: SymbolId,
    library: LibraryId,
) -> Option<(ClassId, VariableId)> {
    let above = superclasses(ctx, k).skip(1).flat_map(|x| {
        let mixins = ctx.applied_mixins(x);
        std::iter::once(x).chain(mixins.into_iter().rev())
    });
    let (owner, f) = (applied.iter().rev().copied()).chain(above).find_map(|x| {
        let f = ctx.declared_for(x, name, library)?;
        (!ctx.program.function(f).abstract_).then_some((x, f))
    })?;
    Some((owner, ctx.program.function(f).variable?))
}

/// A mixin reads the field `name` of `c` with the `super` of JavaScript, which
/// looks in the prototypes: an accessor has to be there. The mixin has one text
/// for all the classes that apply it, and only some of them have the field (see
/// [`super_field`], which answers the other ones).
///
/// In development every private field that a mixin of its library may read so has
/// its accessors: a module does not change when one that depends on it does.
pub(crate) fn read_through_prototype(ctx: &Ctx, c: ClassId, name: SymbolId) -> bool {
    let holders = ctx.field_holders();
    let private = ctx.name(name).starts_with('_');
    holders.super_accesses(ctx, name).iter().any(|&m| {
        if private && ctx.lib_of_class(m) != ctx.lib_of_class(c) {
            return false;
        }
        let appliers = holders.appliers(ctx, m);
        !ctx.production()
            || (appliers.iter().any(|&k| k != c && carries(ctx, k, c))
                && !appliers.iter().all(|&k| carries(ctx, k, c)))
    })
}
