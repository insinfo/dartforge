//! Typed call and the entry that only checks what the static caller does not
//! guarantee (N17, docs/NATIVO-PLANO.md §9).
//!
//! **The Dart rule.** In a call whose receiver has a known static type,
//! the analyzer has already guaranteed that each argument is a subtype of the type
//! of the parameter in the interface — except for *covariant* parameters: those
//! declared `covariant` (or that inherit the keyword from an overridden member)
//! and those that mention a type parameter of the class (the covariance of
//! generic classes: `List<Object?> l = <int>[]; l.add('x')` passes
//! analysis and throws `TypeError` at run time). That is why the VM compiles two
//! entries per method: the *checked entry*, for the dynamic forwarders
//! (`dyn:m`), which checks everything, and the *unchecked entry*, for typed
//! calls, which only checks the covariant ones. A `dynamic` argument in a
//! typed call gets from the CFE an implicit cast around it (`as T`, with
//! the `T` of the invocation), evaluated right after the argument itself.
//!
//! **Here.** The call by selector of a member of the source SDK with a
//! typed receiver uses the selector `t` + the usual one (`tc:m`, `ts:x`); the
//! class table binds it to the `$tc`/`$ts` entry of the method when it
//! exists — only when the `$c` checks some parameter that the typed one waives
//! ([`needs_typed_entry`]) — and the runtime (`dartforge_selector`) falls back to the
//! selector without the `t` when the class does not have the typed one (methods with nothing to
//! waive, `noSuchMethod` forwarders, program classes). The
//! typed entry does not check the arity either (`dartforge_args_match`): a
//! valid override accepts the arguments of the interface.
//!
//! The implicit cast of `dynamic` arguments (and the rule for when the call
//! can be typed) is that of `FnBuilder::implicit_argument_cast`, with the
//! type of the parameter in the invocation that inference recorded
//! (`UnitBodyTypes::parameter_types`). Only a call whose arguments
//! all have a guaranteed type (`checked_args`) uses the typed selector; the
//! other goes back to the one that checks everything.

use super::assignment::IndexWrite;
use super::fn_builder::FnBuilder;
use super::members::Evaluated;
use crate::context::Context;
use crate::hir::*;
use dartforge_elements::model::{ClassId, ClassKind, FunctionElementId, FunctionRef, VariableId};
use dartforge_frontend::ast::MemberKind;
use dartforge_frontend::ast::{self, ParameterKind};
use dartforge_intern::SymbolId;
use dartforge_types::TypeId;
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::table::{Type as T, TypeParamId, TypeParamOwner};
use std::collections::HashMap;

/// `t` does not mention a type parameter (neither of the class, nor of the function, nor the
/// bound ones of a generic function type): the recipe is constant, so a value
/// cast to it has exactly the static type.
pub(super) fn closed(ctx: &Context, t: TypeId) -> bool {
    match ctx.table.get(t) {
        T::TypeParameter { .. } | T::Intersection { .. } => false,
        T::Interface { args, .. } | T::ExtensionType { args, .. } => {
            args.iter().all(|a| closed(ctx, *a))
        }
        T::FutureOr { arg, .. } => closed(ctx, *arg),
        T::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            type_params.is_empty()
                && closed(ctx, *ret)
                && positional
                    .iter()
                    .chain(optional.iter())
                    .all(|p| closed(ctx, *p))
                && named.iter().all(|(_, p, _)| closed(ctx, *p))
        }
        T::Record {
            positional, named, ..
        } => {
            positional.iter().all(|p| closed(ctx, *p)) && named.iter().all(|(_, p)| closed(ctx, *p))
        }
        T::Dynamic | T::Void | T::Never | T::Null => true,
    }
}

/// The top (`dynamic`, `void`, `Object?`): nothing to check.
fn top(ctx: &Context, t: TypeId) -> bool {
    is_top(ctx, t)
}

/// `t` is a top type (`dynamic`, `Object?`, `void`): no check accepts less.
pub(crate) fn is_top(ctx: &Context, t: TypeId) -> bool {
    t == ctx.core.dynamic_ || t == ctx.core.object_nullable || matches!(ctx.table.get(t), T::Void)
}

/// The parameters of `fid` written `covariant` (by index in the declaration),
/// including the implicit setter of a `covariant` field.
fn declared_covariant(ctx: &Context, fid: usize) -> Vec<(usize, Option<SymbolId>)> {
    let f = &ctx.program.functions[fid];
    let mut exit = Vec::new();
    match f.node {
        FunctionRef::Function { unit, function } => {
            let af = ctx.program.unit(unit).ast.function(function);
            for (i, p) in af.parameters.as_deref().unwrap_or(&[]).iter().enumerate() {
                if p.covariant {
                    let name = (p.kind == ParameterKind::Named)
                        .then(|| p.external_name().map(|n| n.sym))
                        .flatten();
                    exit.push((i, name));
                }
            }
        }
        FunctionRef::None => {
            if let Some(v) = f.variable
                && let dartforge_elements::model::VariableRef::Field { unit, member, .. } =
                    ctx.program.variables[v.0 as usize].node
                && let MemberKind::Field(vl) = &ctx.program.unit(unit).ast.member(member).kind
                && vl.covariant
            {
                exit.push((0, None));
            }
        }
        FunctionRef::Constructor { .. } => {}
    }
    exit
}

/// `t` mentions a type parameter of class `c` in a covariant (or
/// invariant) position: what makes the parameter of type `t` *generic
/// covariant* (the kernel's `isGenericCovariantImpl`). `positive` is the
/// current polarity: the parameter of a function type inverts it.
fn mentions_covariant(ctx: &Context, t: TypeId, c: ClassId, positive: bool) -> bool {
    mentions_class_param(ctx, t, c, positive, false)
}

/// [`mentions_covariant`], and the parameter it mentions is covariant by
/// class: an `in` or `inout` parameter of the `variance` experiment is sound
/// where the variance check lets it be, so it makes no parameter covariant
/// (the CFE's `isCovariantByClass` stays false, and the tear-off keeps the
/// declared type). The dynamic entry still checks it.
fn mentions_covariant_by_class(ctx: &Context, t: TypeId, c: ClassId) -> bool {
    mentions_class_param(ctx, t, c, true, true)
}

fn mentions_class_param(
    ctx: &Context,
    t: TypeId,
    c: ClassId,
    positive: bool,
    by_class: bool,
) -> bool {
    let rec = |t: TypeId, positive: bool| mentions_class_param(ctx, t, c, positive, by_class);
    match ctx.table.get(t) {
        T::TypeParameter { param, .. } | T::Intersection { param, .. } => {
            let data = ctx.table.param(*param);
            positive
                && matches!(data.owner, TypeParamOwner::Class(d) if d == c)
                && !(by_class
                    && matches!(
                        data.variance,
                        dartforge_types::table::Variance::Contravariant
                            | dartforge_types::table::Variance::Invariant
                    ))
        }
        T::Interface { args, .. } | T::ExtensionType { args, .. } => {
            args.iter().any(|a| rec(*a, positive))
        }
        T::FutureOr { arg, .. } => rec(*arg, positive),
        T::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            // A bound of the function's own type parameters is an invariant
            // position (`void Function<S extends T>(S)`).
            type_params.iter().any(|&p| {
                let bound = ctx.table.param(p).bound;
                rec(bound, true) || rec(bound, false)
            }) || rec(*ret, positive)
                || positional
                    .iter()
                    .chain(optional.iter())
                    .any(|p| rec(*p, !positive))
                || named.iter().any(|(_, p, _)| rec(*p, !positive))
        }
        T::Record {
            positional, named, ..
        } => {
            positional.iter().any(|p| rec(*p, positive))
                || named.iter().any(|(_, p)| rec(*p, positive))
        }
        T::Dynamic | T::Void | T::Never | T::Null => false,
    }
}

/// The parameter of `g` that corresponds to the `i`-th one of `fid` (same position
/// among the positionals, or same name among the named ones).
fn corresponding(ctx: &Context, fid: usize, i: usize, g: usize) -> Option<usize> {
    let p = ctx.outline.functions.get(fid)?.parameters.get(i)?;
    let gp = &ctx.outline.functions.get(g)?.parameters;
    if p.kind == ParameterKind::Named {
        gp.iter()
            .position(|q| q.kind == ParameterKind::Named && q.external_name == p.external_name)
    } else {
        (gp.get(i)?.kind != ParameterKind::Named).then_some(i)
    }
}

/// What makes a parameter covariant, and so, after the ones that are not, the
/// order in which the VM checks it ([`method_checks`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Covariance {
    /// The keyword `covariant`.
    Written,
    /// A type parameter of the class in its type.
    ByClass,
}

/// The `j`-th parameter of `g` is covariant in `g` itself: written
/// `covariant`, or generic covariant of the class of `g`.
fn covariant_in(ctx: &Context, g: usize, j: usize) -> bool {
    [Covariance::Written, Covariance::ByClass]
        .into_iter()
        .any(|how| covariant_as(ctx, g, j, how))
}

/// [`covariant_in`], for one of the reasons.
fn covariant_as(ctx: &Context, g: usize, j: usize, how: Covariance) -> bool {
    let Some(q) = ctx
        .outline
        .functions
        .get(g)
        .and_then(|o| o.parameters.get(j))
    else {
        return false;
    };
    match how {
        Covariance::Written => {
            let name = (q.kind == ParameterKind::Named)
                .then_some(q.external_name)
                .flatten();
            declared_covariant(ctx, g).iter().any(|(k, n)| match name {
                Some(x) => *n == Some(x),
                None => n.is_none() && *k == j,
            })
        }
        Covariance::ByClass => ctx.program.functions[g]
            .class
            .is_some_and(|c| mentions_covariant_by_class(ctx, q.ty, c)),
    }
}

/// The members of an extension type are static functions: the static type of the
/// receiver gives them its type arguments, and no other member overrides them.
fn of_extension_type(ctx: &Context, fid: usize) -> bool {
    let class = ctx.program.functions[fid].class;
    class.is_some_and(|c| ctx.is_extension_type(c))
}

/// Parameter `i` of `fid` is covariant: in the member itself, or because the
/// corresponding one of a same-named member of some supertype of the class is
/// (covariance is inherited through overriding: `ParameterElement.isCovariant`
/// and the `isGenericCovariantImpl` that the CFE propagates). No parameter of a
/// member of an extension type is.
fn inherited_covariant(ctx: &Context, fid: usize, i: usize) -> bool {
    if of_extension_type(ctx, fid) {
        return false;
    }
    [Covariance::Written, Covariance::ByClass]
        .into_iter()
        .any(|how| covariant_for(ctx, fid, i, how))
}

/// [`inherited_covariant`], for one of the reasons.
fn covariant_for(ctx: &Context, fid: usize, i: usize, how: Covariance) -> bool {
    let there = |ctx: &Context, g, j| covariant_as(ctx, g, j, how);
    !of_extension_type(ctx, fid)
        && (there(ctx, fid, i)
            || (ctx.program.functions[fid].class)
                .is_some_and(|c| overridden_with(ctx, c, fid, i, there)))
}

/// A same-named member of some supertype of class `c` makes parameter `i` of
/// `fid` covariant.
fn covariant_through(ctx: &Context, c: ClassId, fid: usize, i: usize) -> bool {
    overridden_with(ctx, c, fid, i, covariant_in)
}

/// The name of `fid` among the members of a class: that of a setter has a suffix.
fn member_key(ctx: &Context, fid: usize) -> Option<SymbolId> {
    let f = &ctx.program.functions[fid];
    let name = ctx.symbol_name(f.name);
    // The accessors of a field have its name: the one with a parameter is the setter.
    let setter = f.kind == dartforge_elements::model::FunctionKind::Setter
        || f.variable.is_some()
            && (ctx.outline.functions.get(fid)).is_some_and(|o| !o.parameters.is_empty());
    if setter && !name.ends_with("_=") {
        ctx.interner.lookup(&format!("{name}_="))
    } else {
        Some(f.name)
    }
}

/// `test` holds for the parameter that corresponds to the `i`-th one of `fid`
/// in a same-named member of some supertype of class `c`.
fn overridden_with(
    ctx: &Context,
    c: ClassId,
    fid: usize,
    i: usize,
    test: impl Fn(&Context, usize, usize) -> bool,
) -> bool {
    any_overridden(ctx, c, fid, |g| {
        corresponding(ctx, fid, i, g).is_some_and(|j| test(ctx, g, j))
    })
}

/// `test` holds for a member of some supertype of class `c` with the name of `fid`.
fn any_overridden(ctx: &Context, c: ClassId, fid: usize, test: impl Fn(usize) -> bool) -> bool {
    let library = ctx.program.functions[fid].library;
    let Some(data) = ctx.outline.hierarchy.get(c) else {
        return false;
    };
    let Some(key) = member_key(ctx, fid) else {
        return false;
    };
    // `c` itself counts with a declaration of its own other than `fid` (an
    // abstract redeclaration over an inherited implementation).
    data.supertypes.keys().chain(std::iter::once(&c)).any(|&s| {
        ctx.declared_for(s, key, library).is_some_and(|g| {
            let g = g.0 as usize;
            g != fid && (s != c || ctx.program.functions[g].abstract_) && test(g)
        })
    })
}

/// What a member that the front end makes over an inherited one checks besides what that one
/// does. It makes one only where there is something (`ForwardingNode.finalize`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MadeOver {
    /// The parameters that have another reason to be covariant.
    parameters: Vec<(usize, Covariance)>,
    /// The type parameters whose bounds the method checks.
    bounds: Vec<usize>,
    /// The member is the copy of a mixin member that the application has, with its body.
    copied: bool,
}

impl MadeOver {
    /// What the interfaces of the classes `over` add to `fid`, which class `c` or one below
    /// it in `over` inherits. Where the interface of one of them, which has those of the next
    /// ones too, gives the method more parameters, the front end makes none: the inherited
    /// one cannot take them. Where `over` is what `c` extends, a class under the mixin that
    /// declares `fid` may have an implementation too, and the application has its reasons.
    pub fn find(ctx: &Context, c: ClassId, over: &[ClassId], fid: usize) -> Self {
        let signature = &ctx.outline.functions[fid];
        let id = |f: usize| FunctionElementId(f as u32);
        let more = |g: usize| ctx.outline.takes_more_than(id(g), id(fid));
        let passes_on =
            |from: usize| !(over[from..].iter()).any(|&c| any_overridden(ctx, c, fid, more));
        let library = ctx.program.functions[fid].library;
        let key = member_key(ctx, fid);
        let implemented: Vec<usize> = (over.iter().filter(|&&o| o != c))
            .filter_map(|&o| ctx.declared_for(o, key?, library))
            .map(|g| g.0 as usize)
            .filter(|&g| g != fid && !ctx.program.functions[g].abstract_)
            .collect();
        let reasons = [Covariance::Written, Covariance::ByClass];
        let parameters: Vec<(usize, Covariance)> = (0..signature.parameters.len())
            .flat_map(|i| reasons.map(|how| (i, how)))
            .filter(|&(i, how)| !covariant_for(ctx, fid, i, how))
            .filter(|&(i, how)| {
                let there = |ctx: &Context, g, j| covariant_as(ctx, g, j, how);
                let below =
                    |&g: &usize| corresponding(ctx, fid, i, g).is_some_and(|j| there(ctx, g, j));
                !of_extension_type(ctx, fid)
                    && (implemented.iter().any(below)
                        || (over.iter().enumerate())
                            .any(|(k, &c)| overridden_with(ctx, c, fid, i, there) && passes_on(k)))
            })
            .collect();
        let bounds: Vec<usize> = (0..signature.type_params.len())
            .filter(|&i| !covariant_bound(ctx, fid, i))
            .filter(|&i| {
                let there = |g: usize| bound_mentions_class(ctx, g, i);
                !of_extension_type(ctx, fid)
                    && (implemented.iter().any(|&g| there(g))
                        || (over.iter().enumerate())
                            .any(|(k, &c)| any_overridden(ctx, c, fid, there) && passes_on(k)))
            })
            .collect();
        let copied = copied_from_mixin(ctx, c, fid, &parameters, &bounds);
        Self {
            parameters,
            bounds,
            copied,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.parameters.is_empty() && self.bounds.is_empty()
    }

    /// The parameters that are covariant for a reason that the inherited member has not.
    pub fn parameters(&self) -> Vec<usize> {
        self.parameters.iter().map(|(i, _)| *i).collect()
    }

    /// Those of [`Self::parameters`] that take more than the inherited member `fid` does:
    /// only the keyword `covariant` lets an interface have them so.
    pub fn widened(&self, ctx: &Context, fid: usize) -> Vec<usize> {
        let word = Covariance::Written;
        let mut out = self.parameters();
        out.retain(|&i| self.parameters.contains(&(i, word)) || covariant_for(ctx, fid, i, word));
        out.dedup();
        out
    }

    /// What tells this member from the others that an object may have over the inherited
    /// one: each has more than the one of the superclass.
    pub fn name(&self) -> String {
        let parameters = self.parameters.iter().map(|(i, how)| match how {
            Covariance::Written => format!("w{i}"),
            Covariance::ByClass => format!("c{i}"),
        });
        let bounds = self.bounds.iter().map(|i| format!("b{i}"));
        let copied = self.copied.then(|| "m".to_string());
        parameters.chain(bounds).chain(copied).collect()
    }
}

/// The member of class `c` that checks for `fid`, with the covariant `parameters` and
/// `bounds` that `fid` has not, is the copy of a mixin member that the application has,
/// with its body: what makes them covariant is already in the superclass or in the mixins.
/// That of `class C = S with M implements I` is `C` itself.
fn copied_from_mixin(
    ctx: &Context,
    c: ClassId,
    fid: usize,
    parameters: &[(usize, Covariance)],
    bounds: &[usize],
) -> bool {
    let class = |c: ClassId| &ctx.program.classes[c.0 as usize];
    let Some(mixin) = ctx.program.functions[fid].class else {
        return false;
    };
    let application = std::iter::successors(Some(c), |&c| class(c).supertype_class).find_map(|c| {
        let mixins = &class(c).mixin_classes;
        Some((c, mixins.iter().rposition(|&m| applies(ctx, m, mixin))?))
    });
    let Some((applied, place)) = application else {
        return false;
    };
    let data = class(applied);
    let named = data.kind == ClassKind::MixinApplication && place + 1 == data.mixin_classes.len();
    let under: Vec<ClassId> = match data.supertype_class {
        _ if named => vec![applied],
        superclass => (superclass.into_iter())
            .chain(data.mixin_classes[..=place].iter().copied())
            .collect(),
    };
    let Some(key) = member_key(ctx, fid) else {
        return false;
    };
    let library = ctx.program.functions[fid].library;
    let there = |test: &dyn Fn(usize) -> bool| {
        under.iter().any(|&u| {
            let above = ctx.outline.hierarchy.get(u).into_iter();
            (above.flat_map(|d| d.supertypes.keys()).chain([&u]))
                .filter_map(|&s| ctx.declared_for(s, key, library))
                .any(|g| g.0 as usize != fid && test(g.0 as usize))
        })
    };
    (parameters.iter()).all(|&(i, how)| {
        there(&|g: usize| {
            corresponding(ctx, fid, i, g).is_some_and(|j| covariant_as(ctx, g, j, how))
        })
    }) && (bounds.iter()).all(|&i| there(&|g: usize| bound_mentions_class(ctx, g, i)))
}

/// `m` is `mixin`, or a class that applies it and is a mixin too (`mixin class A = S with
/// M`), whose own members have the copies.
fn applies(ctx: &Context, m: ClassId, mixin: ClassId) -> bool {
    m == mixin || super::members::linearization(ctx, m).contains(&mixin)
}

/// The bound of the type parameter `i` of `fid` is checked by the method, and not before a
/// dynamic call: it uses a type parameter of the class, in `fid` or in a member that `fid`
/// overrides.
fn covariant_bound(ctx: &Context, fid: usize, i: usize) -> bool {
    !of_extension_type(ctx, fid)
        && (bound_mentions_class(ctx, fid, i)
            || (ctx.program.functions[fid].class)
                .is_some_and(|c| any_overridden(ctx, c, fid, |g| bound_mentions_class(ctx, g, i))))
}

/// The bound of the type parameter `i` of `g` uses a type parameter of its class where a
/// wider class gives a wider bound (`buildTypeParametersAndFormals` in the front end).
fn bound_mentions_class(ctx: &Context, g: usize, i: usize) -> bool {
    let parameter = ctx.outline.functions[g].type_params.get(i);
    let bound = parameter.map(|&p| ctx.table.param(p).bound);
    (ctx.program.functions[g].class.zip(bound))
        .is_some_and(|(c, bound)| mentions_covariant(ctx, bound, c, true))
}

/// The type parameters of `fid` with a bound that does not accept everything.
fn bounded(ctx: &Context, fid: usize) -> Vec<usize> {
    (ctx.outline.functions[fid].type_params.iter().enumerate())
        .filter(|&(_, &p)| {
            let p = ctx.table.param(p);
            p.explicit && !top(ctx, p.bound)
        })
        .map(|(i, _)| i)
        .collect()
}

/// Class `cid` inherits the implementation `fid` from another class while its own
/// interface gives some parameter of it, or the bound of some type parameter, a reason to
/// be covariant that `fid` does not have (`class D extends C implements I<B>` with
/// `C.f(B x)` and `I<T>.f(T x)`): where the VM puts a forwarding stub in `cid` that
/// checks the arguments against the implementation's parameters, the table of `cid` has entries of its own
/// (`sdk_source::created_symbol`), with the checks of [`entry_checks`] in `cid`. For an
/// implementation of the SDK, a typed call enters by the one that checks everything.
pub fn covariance_stub(ctx: &Context, cid: ClassId, fid: usize) -> bool {
    let f = &ctx.program.functions[fid];
    if f.class == Some(cid)
        || f.static_
        || f.variable.is_some()
        || ctx
            .program
            .library(ctx.program.classes[cid.0 as usize].library)
            .is_sdk
        || !super::user_function(ctx, fid)
    {
        return false;
    }
    !MadeOver::find(ctx, cid, &[cid], fid).is_empty()
}

/// The `$c` entry checks parameter `ty` of `fid`
/// ([`FnBuilder::check_entry_arguments`]): a nominal type (class),
/// or a type that mentions a type parameter of the class in a covariant
/// position (`T`, `FutureOr<T>`, `T Function()`), a function, record or
/// `FutureOr` type, outside the top. A type that mentions the function's own
/// type parameters is checked with the call's type arguments
/// ([`checked_with_type_arguments`]). An extension type is checked as the type
/// that represents it.
pub fn checked_at_entry(ctx: &Context, fid: usize, ty: TypeId) -> bool {
    let ty = ctx.erase(ty);
    let f = &ctx.program.functions[fid];
    let generic = f
        .class
        .is_some_and(|c| mentions_covariant(ctx, ty, c, true));
    // `Null` and `Never` are checked as a class is (`(takesNull as
    // dynamic)(3)` is a `TypeError`).
    // A function, record or `FutureOr` type is checked too: the VM's dynamic
    // entry checks every parameter (`mv.transform((_) => mv)` against
    // `MyView Function(Object)`). One that mentions the function's own type
    // parameters is checked with the call's type arguments
    // (`check_method_type_arguments`), not here.
    let structural = matches!(
        ctx.table.get(ty),
        T::Function { .. } | T::Record { .. } | T::FutureOr { .. }
    ) && !mentions_function_params(ctx, ty, &[]);
    let nominal = matches!(ctx.table.get(ty), T::Interface { .. } | T::Null | T::Never);
    !top(ctx, ty) && (generic || nominal || structural)
}

/// The entry checks parameter `ty` of the generic function `fid` with the
/// type arguments of the call ([`FnBuilder::check_method_type_arguments`]):
/// a type, outside the top, that mentions the function's own type parameters,
/// alone (`S x` of `m<S>`) or with those of the class (`R f(E x)` of `map`).
pub fn checked_with_type_arguments(ctx: &Context, fid: usize, ty: TypeId) -> bool {
    let own = &ctx.outline.functions[fid].type_params;
    !own.is_empty() && !top(ctx, ty) && mentions_params(ctx, ty, own)
}

/// `t` mentions one of the type parameters `params`.
pub fn mentions_params(ctx: &Context, t: TypeId, params: &[TypeParamId]) -> bool {
    let m = |x: &TypeId| mentions_params(ctx, *x, params);
    match ctx.table.get(t) {
        T::TypeParameter { param, .. } => params.contains(param),
        T::Intersection { param, bound, .. } => params.contains(param) || m(bound),
        T::Interface { args, .. } | T::ExtensionType { args, .. } => args.iter().any(m),
        T::FutureOr { arg, .. } => m(arg),
        T::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            type_params.iter().any(|p| m(&ctx.table.param(*p).bound))
                || m(ret)
                || positional.iter().chain(optional.iter()).any(m)
                || named.iter().any(|(_, x, _)| m(x))
        }
        T::Record {
            positional, named, ..
        } => positional.iter().any(m) || named.iter().any(|(_, x)| m(x)),
        _ => false,
    }
}

/// `t` mentions a type parameter of a function (a generic method or
/// function, or an enclosing generic closure) other than `bound`, those of the
/// generic function types around it.
fn mentions_function_params(ctx: &Context, t: TypeId, bound: &[TypeParamId]) -> bool {
    let m = |x: &TypeId| mentions_function_params(ctx, *x, bound);
    match ctx.table.get(t) {
        T::TypeParameter { param, .. } | T::Intersection { param, .. } => {
            !bound.contains(param)
                && !matches!(ctx.table.param(*param).owner, TypeParamOwner::Class(_))
        }
        T::Interface { args, .. } | T::ExtensionType { args, .. } => args.iter().any(m),
        T::FutureOr { arg, .. } => m(arg),
        T::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            let bound = [bound, &type_params[..]].concat();
            let m = |x: &TypeId| mentions_function_params(ctx, *x, &bound);
            m(ret)
                || positional.iter().chain(optional.iter()).any(m)
                || named.iter().any(|(_, p, _)| m(p))
        }
        T::Record {
            positional, named, ..
        } => positional.iter().any(m) || named.iter().any(|(_, p)| m(p)),
        T::Dynamic | T::Void | T::Never | T::Null => false,
    }
}

/// Parameter `i` of `fid` is covariant in the method that class `c` forwards to
/// `noSuchMethod`: in any member of its interface with the name.
pub fn covariant_in_forwarder(ctx: &Context, c: ClassId, fid: usize, i: usize) -> bool {
    covariant_in(ctx, fid, i) || covariant_through(ctx, c, fid, i)
}

/// Parameter `i` of `fid` needs a check even in a typed
/// call: it is covariant (see `inherited_covariant`).
pub fn covariant_parameter(ctx: &Context, fid: usize, i: usize) -> bool {
    inherited_covariant(ctx, fid, i)
}

/// What the entry of a member checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryCheck {
    /// The argument of the type parameter with this index, against its bound.
    Bound(usize),
    /// The argument of the parameter with this index.
    Parameter(usize),
}

/// What the entry of `fid` checks, in the order of the VM: the dynamic entry checks what is
/// not covariant, the bounds first, and calls the method, which checks the rest
/// ([`method_checks`]). With `only_covariants` (the typed entry), without the first ones.
/// The member may be one that the front end makes over the inherited `fid`, or to pass the
/// call to `noSuchMethod`: every member of the interface of its class makes its parameters
/// covariant (`made_over`).
pub fn entry_checks(
    ctx: &Context,
    fid: usize,
    made_over: Option<&MadeOver>,
    only_covariants: bool,
) -> Vec<EntryCheck> {
    let parameters = &ctx.outline.functions[fid].parameters;
    let covariant = |i: usize| {
        covariant_parameter(ctx, fid, i)
            || made_over.is_some_and(|m| m.parameters.iter().any(|(j, _)| *j == i))
    };
    let checked = (parameters.iter().enumerate())
        .filter(|(_, p)| {
            checked_at_entry(ctx, fid, p.ty) || checked_with_type_arguments(ctx, fid, p.ty)
        })
        .map(|(i, _)| i);
    let (last, first): (Vec<usize>, Vec<usize>) = checked.partition(|&i| covariant(i));
    let (last_bounds, first_bounds): (Vec<usize>, Vec<usize>) = (bounded(ctx, fid).into_iter())
        .partition(|i| {
            covariant_bound(ctx, fid, *i) || made_over.is_some_and(|m| m.bounds.contains(i))
        });
    let mut order = Vec::new();
    if !only_covariants {
        order.extend(first_bounds.into_iter().map(EntryCheck::Bound));
        order.extend(first.into_iter().map(EntryCheck::Parameter));
    }
    order.extend(method_checks(ctx, fid, made_over, last_bounds, last));
    order
}

/// Parameter `i` of `fid` has the keyword `covariant`, written in the member or in one
/// that it overrides.
fn written_covariant(ctx: &Context, fid: usize, i: usize) -> bool {
    covariant_for(ctx, fid, i, Covariance::Written)
}

/// The covariant `bounds` and `parameters` of `fid` in the order of the VM. A call that
/// knows the type arguments of the receiver enters the method after the checks of the ones
/// covariant by the class. Where nothing else comes before these, the VM has them first,
/// with an entry of their own; otherwise the method skips them by a test, after the checks
/// of the ones with the keyword `covariant` (`ChooseEntryPointStyle`).
fn method_checks(
    ctx: &Context,
    fid: usize,
    made_over: Option<&MadeOver>,
    bounds: Vec<usize>,
    parameters: Vec<usize>,
) -> Vec<EntryCheck> {
    let (written, by_class): (Vec<usize>, Vec<usize>) = (parameters.into_iter()).partition(|&i| {
        written_covariant(ctx, fid, i)
            || made_over.is_some_and(|m| m.parameters.contains(&(i, Covariance::Written)))
    });
    let after = written.is_empty()
        || bounds.is_empty() && by_class.is_empty()
        || prepares_arguments(ctx, fid, made_over);
    let written = written.into_iter().map(EntryCheck::Parameter);
    let of_class = (bounds.into_iter().map(EntryCheck::Bound))
        .chain(by_class.into_iter().map(EntryCheck::Parameter));
    if after {
        written.chain(of_class).collect()
    } else {
        of_class.chain(written).collect()
    }
}

/// The VM does something in method `fid` before it checks the arguments: it reads the type
/// arguments or the optional ones, makes the state of an `async` or generator body, or the
/// context of a closure that uses a parameter or `this`. The one that the front end makes
/// has no body of the program, unless it is a copy.
fn prepares_arguments(ctx: &Context, fid: usize, made_over: Option<&MadeOver>) -> bool {
    let signature = &ctx.outline.functions[fid];
    if !signature.type_params.is_empty()
        || (signature.parameters.iter()).any(|p| p.kind != ParameterKind::Required)
    {
        return true;
    }
    let f = &ctx.program.functions[fid];
    let FunctionRef::Function { unit, function } = f.node else {
        return false;
    };
    let class = f.class.map(|c| &ctx.outline.classes[c.0 as usize]);
    let class_params = class.map_or(&[][..], |c| &c.type_params[..]);
    made_over.is_none_or(|m| m.copied)
        && (ctx.program.unit(unit).ast.function(function).modifier != ast::AsyncModifier::None
            || super::capture::uses_parameters_in_closure(ctx, unit, function, class_params))
}

/// The parameters of `fid`, the member that `super` finds in `above`, the classes under an
/// application of `mixin`, that may take less than those of the member that the `on` types of
/// `mixin` have: the keyword `covariant`, in `fid` or in any declaration of the superclass,
/// lets an override do that. A parameter that only a type parameter of the class makes
/// covariant does not: the superclass has the type arguments of the `on` type.
pub(super) fn narrowed_parameters(
    ctx: &Context,
    mixin: ClassId,
    above: &[ClassId],
    fid: usize,
) -> Vec<usize> {
    let count = (ctx.outline.functions.get(fid)).map_or(0, |o| o.parameters.len());
    let Some(key) = member_key(ctx, fid).filter(|_| count > 0) else {
        return Vec::new();
    };
    let library = ctx.program.functions[fid].library;
    let others = |c: ClassId| {
        let above = ctx.outline.hierarchy.get(c).into_iter();
        (above.flat_map(|d| d.supertypes.keys().copied()))
            .filter_map(|s| ctx.declared_for(s, key, library))
            .map(|g| g.0 as usize)
            .filter(|&g| g != fid)
    };
    // `super` was resolved to `fid` itself.
    if others(mixin).next().is_none() {
        return Vec::new();
    }
    let own = above
        .iter()
        .filter_map(|&c| ctx.declared_for(c, key, library));
    let declared: std::collections::HashSet<usize> = (above.iter().flat_map(|&c| others(c)))
        .chain(own.map(|g| g.0 as usize))
        .collect();
    (0..count)
        .filter(|&i| {
            written_covariant(ctx, fid, i)
                || declared.iter().any(|&g| {
                    corresponding(ctx, fid, i, g)
                        .is_some_and(|j| covariant_as(ctx, g, j, Covariance::Written))
                })
        })
        .collect()
}

/// Method `fid` gets the typed entry: its `$c` checks some
/// parameter that the typed call waives.
pub fn needs_typed_entry(ctx: &Context, fid: usize) -> bool {
    let Some(o) = ctx.outline.functions.get(fid) else {
        return false;
    };
    o.parameters.iter().enumerate().any(|(i, p)| {
        (checked_at_entry(ctx, fid, p.ty) || checked_with_type_arguments(ctx, fid, p.ty))
            && !covariant_parameter(ctx, fid, i)
    })
}

/// The selector of the typed call corresponding to `selector` (`c:m` → `tc:m`).
pub fn typed_selector(selector: &str) -> String {
    format!("t{selector}")
}

/// What an expression reads of an object ([`FnBuilder::object_read`]).
struct ObjectRead {
    /// The expression of the object; `None` is the implicit `this`.
    receiver: Option<ast::ExprId>,
    member: MemberRef,
    /// The value is what the call of the member returns.
    called: bool,
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// After evaluating the operand `value` (expression `expr`) that a parameter
    /// receives — an argument of a call or of `super(…)`/`this(…)`, the operand
    /// of an operator, an index —: if its static type is `dynamic`, the CFE's
    /// implicit cast to the type of the parameter in the invocation, which
    /// inference recorded (`UnitBodyTypes::parameter_types`) in the scope of
    /// the caller; and the checked mark when the type becomes guaranteed.
    pub(super) fn implicit_argument_cast(&mut self, expr: ast::ExprId, value: &Operand) {
        let Some(static_ty) = self.ctx.get_type(self.unit_id, expr) else {
            return;
        };
        if static_ty != self.ctx.core.dynamic_ {
            self.mark_checked(value);
            return;
        }
        let Some(&t) = self
            .ctx
            .bodies
            .units
            .get(self.unit_id.0 as usize)
            .and_then(|u| u.parameter_types.get(&expr))
        else {
            return;
        };
        self.implicit_downcast(expr, value, t);
        // A variable out of reach is written `dynamic` in the recipe: the
        // check only gets weaker, so the value is not marked.
        if closed(self.ctx, t) {
            self.mark_checked(value);
        }
    }

    /// The cast of the operand `expr` of a relational pattern, `value`, to the parameter of
    /// its operator, an extension's: recorded when its type is not that of the parameter,
    /// whatever it is, since the operand has no context there.
    pub(super) fn cast_to_parameter(&mut self, expr: ast::ExprId, value: &Operand) {
        let units = &self.ctx.bodies.units;
        let recorded = units[self.unit_id.0 as usize].parameter_types.get(&expr);
        if let Some(t) = recorded.copied() {
            let rti = self.type_rti(t);
            let v = self.coerce(value.clone(), Type::Ref);
            self.cast_rti_in(v, rti, super::rti::CastContext::How);
            if !closed(self.ctx, t) {
                return;
            }
        }
        self.mark_checked(value);
    }

    /// The conversion of the `dynamic` index of a compound assignment to the
    /// type that `[]=` takes, after that of `[]` or before it.
    pub(super) fn implicit_index_write_cast(&mut self, index: ast::ExprId, value: &Operand) {
        if let Some(t) = self.index_write_type(index) {
            self.implicit_downcast(index, value, t);
        }
    }

    /// The conversion of the index of a compound assignment to what `[]=` takes,
    /// before the call: the cast of a `dynamic` one, or the function that the value
    /// becomes, which [`Self::index_for_write`] gives to the call. Both may throw (a
    /// generic `call` checks the bounds of its type arguments).
    pub(super) fn convert_written_index(&mut self, index: ast::ExprId, value: &Operand) {
        self.implicit_index_write_cast(index, value);
        let ctx = self.ctx;
        let functions = &ctx.bodies.units[self.unit_id.0 as usize].index_functions;
        if let Some(conversion) = functions.get(&index).and_then(|f| f.write.as_ref()) {
            let span = dartforge_diagnostics::Span { start: 0, end: 0 };
            let function = self.convert_to_function(conversion, value, span);
            self.index_written.push((index, function));
        }
    }

    /// The type of `UnitBodyTypes::index_write_types`.
    fn index_write_type(&self, index: ast::ExprId) -> Option<TypeId> {
        let unit = self.ctx.bodies.units.get(self.unit_id.0 as usize)?;
        unit.index_write_types.get(&index).copied()
    }

    /// The conversions of the index `value` of `a[index] op= v`, or of
    /// `a[index] = v`, that come before the read; `write` says when that of `[]=`
    /// comes.
    pub(super) fn compound_index_casts(
        &mut self,
        index: ast::ExprId,
        value: &Operand,
        write: IndexWrite,
    ) {
        if write == IndexWrite::BeforeRead {
            self.convert_written_index(index, value);
        }
        self.implicit_argument_cast(index, value);
        self.index_before_value =
            (write == IndexWrite::BeforeValue).then(|| (index, value.clone()));
        if let Operand::Val(id) = value
            && let Some(t) = self.index_write_type(index)
            && !closed(self.ctx, t)
        {
            // The mark is of the type that `[]` takes.
            self.checked_args.remove(id);
        }
    }

    /// The type of `value` is guaranteed by the static type (see `checked_args`).
    pub(super) fn mark_checked(&mut self, value: &Operand) {
        if let Operand::Val(id) = value {
            self.checked_args.insert(*id);
        }
    }

    /// `value`, the result of `expr`, has its type guaranteed by the static type
    /// when the expression is not `dynamic` (operands of operators and of
    /// indexing, which do not go through `evaluate_args`).
    pub(super) fn mark_if_typed(&mut self, expr: ast::ExprId, value: &Operand) {
        if self
            .ctx
            .get_type(self.unit_id, expr)
            .is_some_and(|t| t != self.ctx.core.dynamic_)
        {
            self.mark_checked(value);
        }
    }

    /// All arguments have a guaranteed type (constants or marked):
    /// the call may use the typed entry ([`Self::typed_entry_serves`]).
    pub(super) fn all_checked(&self, evaluated: &[Evaluated]) -> bool {
        // An unboxed scalar (`i64`, `double`, `bool`) already tells the type.
        evaluated.iter().all(|(_, v)| match v {
            Operand::Constant(_) => true,
            Operand::Val(id) => self.checked_args.contains(id) || self.operand_type(v) != Type::Ref,
        })
    }

    /// The entry that only checks the covariant parameters serves a call by selector
    /// with these arguments. Not while a live object may be of a class that left the
    /// program (`Context::has_strangers`): the parameters of its members are those of
    /// another text, and only its full entry checks them.
    pub(super) fn typed_entry_serves(&self, evaluated: &[Evaluated]) -> bool {
        !self.ctx.any_strangers() && self.all_checked(evaluated)
    }

    /// The value `v` that a selector gave for a member of `class` declared with the type
    /// `t`, of an object that may be of a class that left the program
    /// (`Context::has_strangers`): its own member is that of another text and may give
    /// another type. A type that has type parameters is checked where the static type of
    /// the receiver is known ([`Self::is_contravariant`]).
    pub(super) fn check_stranger_value(&mut self, class: Option<ClassId>, t: TypeId, v: &Operand) {
        if self.is_terminated()
            || !class.is_some_and(|c| self.ctx.has_strangers(c))
            || top(self.ctx, t)
            || !closed(self.ctx, t)
        {
            return;
        }
        let rti = self.type_rti(t);
        let v = self.coerce(v.clone(), Type::Ref);
        self.cast_rti_in(v, rti, super::rti::CastContext::Implicit);
    }

    /// [`Self::check_stranger_value`] of `v`, what a read or a call of the member `fid`
    /// gave.
    pub(super) fn check_stranger_result(&mut self, fid: usize, v: &Operand) {
        let f = &self.ctx.program.functions[fid];
        let t = match f.variable {
            Some(field) => super::members::variable_type(self.ctx, field),
            None => match self.ctx.outline.functions.get(fid) {
                Some(o) => o.return_type,
                None => return,
            },
        };
        self.check_stranger_value(f.class, t, v);
    }

    /// Before the direct call to the program member `target` (dispatch of
    /// `call_member`): each argument of a covariant parameter of `target`
    /// checked against the type declared on it — evaluated with the receiver
    /// `recv`, whose type arguments hold for those of the class —, with the
    /// VM message (" of 'name'"), before converting the argument to the
    /// representation of the parameter. It is the check the VM does at the entry
    /// of the method; here the call is direct, so it goes at the call
    /// site, per implementation.
    pub(super) fn check_target_covariants(
        &mut self,
        target: usize,
        recv: &Operand,
        evaluated: &[Evaluated],
    ) {
        let ctx = self.ctx;
        let passed =
            (self.armed_tuple.as_ref()).is_some_and(|t| *t != Operand::Constant(Constant::Int(0)));
        let bounds = if self.bounds_hold || !passed {
            Vec::new()
        } else {
            (bounded(ctx, target).into_iter())
                .filter(|&i| covariant_bound(ctx, target, i))
                .collect()
        };
        let checked = |i| covariant_parameter(ctx, target, i);
        self.check_target(target, recv, evaluated, &checked, bounds);
    }

    /// [`Self::check_target_covariants`], of the parameters that `checked` says, without
    /// the bounds.
    pub(super) fn check_target_parameters(
        &mut self,
        target: usize,
        recv: &Operand,
        evaluated: &[Evaluated],
        checked: &dyn Fn(usize) -> bool,
    ) {
        self.check_target(target, recv, evaluated, checked, Vec::new());
    }

    /// [`Self::check_target_covariants`], of the parameters that `checked` says and of the
    /// type arguments of the call for the type parameters `bounds`.
    fn check_target(
        &mut self,
        target: usize,
        recv: &Operand,
        evaluated: &[Evaluated],
        checked: &dyn Fn(usize) -> bool,
        bounds: Vec<usize>,
    ) {
        if !super::user_function(self.ctx, target) {
            return;
        }
        let Some(o) = self.ctx.outline.functions.get(target) else {
            return;
        };
        let generic = !o.type_params.is_empty();
        let params = o.parameters.clone();
        let mut tuple = None;
        let mut positionals = evaluated
            .iter()
            .filter(|(n, _)| n.is_none())
            .map(|(_, v)| v.clone());
        let mut checks: Vec<(usize, Operand)> = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let v = if p.kind == ParameterKind::Named {
                evaluated
                    .iter()
                    .find(|(n, _)| n.is_some() && *n == p.external_name)
                    .map(|(_, v)| v.clone())
            } else {
                positionals.next()
            };
            if let Some(v) = v
                && !top(self.ctx, p.ty)
                && checked(i)
            {
                checks.push((i, v));
            }
        }
        let type_params = o.type_params.to_vec();
        let parameters = checks.iter().map(|(i, _)| *i).collect();
        for check in method_checks(self.ctx, target, None, bounds, parameters) {
            if self.is_terminated() {
                break;
            }
            let i = match check {
                EntryCheck::Parameter(i) => i,
                EntryCheck::Bound(i) => {
                    let r = self.coerce(recv.clone(), Type::Ref);
                    let class_by_tuple = std::mem::replace(&mut self.class_by_tuple, false);
                    let tuple = self.armed_tuple.clone();
                    self.with_member_type_context(target, Some(r), tuple, |b| {
                        b.check_type_argument_bounds(&type_params[i..=i]);
                    });
                    self.class_by_tuple = class_by_tuple;
                    continue;
                }
            };
            let v = (checks.iter().find(|(j, _)| *j == i)).expect("a checked argument");
            let v = v.1.clone();
            let p = &params[i];
            // An unboxed scalar in the representation of the parameter already belongs to it.
            let repr = self.repr(p.ty);
            if repr != Type::Ref && self.operand_type(&v) == repr {
                continue;
            }
            let r = self.coerce(recv.clone(), Type::Ref);
            // The setter of a field has no written parameter: it is `value`.
            let name = p.name.map_or("value", |n| self.ctx.symbol_name(n));
            let context = super::rti::CastContext::Parameter(name.to_string());
            if generic && checked_with_type_arguments(self.ctx, target, p.ty) {
                // The type arguments of the call, the same that `call_direct`
                // passes (the bounds without them).
                let t = tuple
                    .get_or_insert_with(|| {
                        let zero = Operand::Constant(Constant::Int(0));
                        match self.armed_tuple.clone().filter(|t| *t != zero) {
                            Some(t) => t,
                            None => self.tuple_or_bounds_of(target, zero, &r),
                        }
                    })
                    .clone();
                let typ =
                    self.with_member_type_context(target, Some(r), Some(t), |b| b.type_rti(p.ty));
                let v = self.coerce(v, Type::Ref);
                self.cast_rti_in(v, typ, context);
                continue;
            }
            let saved = (
                self.this_param.replace(r),
                std::mem::replace(
                    &mut self.enclosing_class,
                    self.ctx.program.functions[target].class,
                ),
                std::mem::replace(&mut self.class_by_tuple, false),
                self.type_tuple.take(),
            );
            let typ = self.type_rti(p.ty);
            (
                self.this_param,
                self.enclosing_class,
                self.class_by_tuple,
                self.type_tuple,
            ) = saved;
            let v = self.coerce(v, Type::Ref);
            self.cast_rti_in(v, typ, context);
        }
    }

    /// The implicit downcast that the CFE inserts where a `dynamic` value (the
    /// static type of `e`) meets a context of type `target`: an assignment to a
    /// variable, a `return`, an initializer.
    pub(super) fn implicit_downcast(&mut self, e: ast::ExprId, value: &Operand, target: TypeId) {
        if self.dynamic_expression(e) {
            self.downcast_dynamic(value, target);
        }
    }

    /// The implicit downcast of `value`, whose static type is `dynamic`.
    pub(super) fn downcast_dynamic(&mut self, value: &Operand, target: TypeId) {
        if self.is_terminated() || top(self.ctx, target) {
            return;
        }
        let rti = self.type_rti(target);
        let v = self.coerce(value.clone(), Type::Ref);
        self.cast_rti_in(v, rti, super::rti::CastContext::Implicit);
    }

    /// Checks `value`, which `e` read, where another function may have written the
    /// variable after its promotion (`UnitBodyTypes::checked_reads`).
    pub(super) fn check_promoted_read(&mut self, e: ast::ExprId, value: &Operand) {
        let reads = &self.ctx.bodies.units[self.unit_id.0 as usize].checked_reads;
        if let Some(read) = reads.get(&e) {
            let promoted = read.promoted;
            self.downcast_dynamic(value, promoted);
        }
    }

    /// The static type to check the value of `e` against when `e` reads a
    /// member (a field, a getter, a method's result or tear-off, what an operator
    /// gives) whose declared type uses a type parameter of its class in a
    /// contravariant position, through a receiver other than the `this` of a class:
    /// the value may not have the static type (`C<Object> c = C<String>(); c.f` with
    /// `void Function(T) f`), and the CFE checks it. The `this` of an extension or of
    /// an extension type, written or not, is one more such receiver. The call of an
    /// object runs its method `call`, whatever expression gives the object.
    pub(super) fn contravariant_member_access(
        &self,
        ast: &ast::Ast,
        e: ast::ExprId,
    ) -> Option<TypeId> {
        let read = self.object_read(ast, e)?;
        if !self.is_contravariant(read.member, read.called) {
            return None;
        }
        let t = self.ctx.get_type(self.unit_id, e)?;
        (!top(self.ctx, t)).then_some(t)
    }

    /// The member of an object that `e` reads through its static type. `None` for
    /// `super` and for the `this` of a class, whose type is the object's own.
    fn object_read(&self, ast: &ast::Ast, e: ast::ExprId) -> Option<ObjectRead> {
        use ast::{BinaryOp, ExprKind, UnaryOp};
        let object = self.called_object(ast, e);
        let (receiver, access, called) = match &ast.expr(e).kind {
            ExprKind::Property { target, .. } => (Some(*target), e, false),
            ExprKind::Identifier(_) => (None, e, false),
            ExprKind::Index { target, .. } => (Some(*target), e, true),
            ExprKind::Binary { op, left, .. } => match op {
                BinaryOp::And | BinaryOp::Or | BinaryOp::IfNull => return None,
                _ => (Some(*left), e, true),
            },
            ExprKind::Unary {
                op: UnaryOp::Neg | UnaryOp::BitNot,
                operand,
            } => (Some(*operand), e, true),
            ExprKind::Call { target, .. } if object.is_some() => (Some(*target), *target, true),
            ExprKind::Call { target, .. } => match &ast.expr(*target).kind {
                ExprKind::Property { target: r, .. } => (Some(*r), *target, true),
                ExprKind::Identifier(_) => (None, *target, true),
                _ => return None,
            },
            _ => return None,
        };
        match receiver.map(|r| &ast.expr(r).kind) {
            Some(ExprKind::Super) => return None,
            None | Some(ExprKind::This) if !self.this_of_extension() => return None,
            _ => {}
        }
        let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
        let member = object.or_else(|| {
            [access, e].into_iter().find_map(|x| {
                // The index of a compound assignment resolves to the `[]` it reads.
                let resolved = match &ast.expr(x).kind {
                    ExprKind::Property { .. } | ExprKind::Identifier(_) => unit.read_accessor(x),
                    _ => unit.get_resolved(x),
                };
                match resolved? {
                    Resolved::Member {
                        member,
                        via_super: false,
                        ..
                    } => Some(*member),
                    _ => None,
                }
            })
        })?;
        Some(ObjectRead {
            receiver,
            member,
            called,
        })
    }

    /// The field that `member` is, by itself or by its implicit getter or setter.
    fn field_of(&self, member: MemberRef) -> Option<VariableId> {
        match member {
            MemberRef::Variable(v) => Some(v),
            MemberRef::Function(f) => self.ctx.program.functions[f.0 as usize].variable,
        }
    }

    /// The value that `member` gives, or what the call of it returns (`called`), uses a
    /// type parameter of its class in a contravariant position. A member of an
    /// extension type itself is a static function, with the type arguments of the
    /// receiver's static type.
    fn is_contravariant(&self, member: MemberRef, called: bool) -> bool {
        use dartforge_elements::model::FunctionKind;
        let (class, ty) = if let Some(v) = self.field_of(member) {
            let var = &self.ctx.program.variables[v.0 as usize];
            // A static one has no receiver, and the type variables of its class
            // in its type are those of the function that it holds
            // (`static const create = Box.new;`). The call of a field's value checks
            // the value (`check_contravariant_value`), not the result.
            if called || var.static_ {
                return false;
            }
            (var.class, super::members::variable_type(self.ctx, v))
        } else if let MemberRef::Function(f) = member {
            let func = &self.ctx.program.functions[f.0 as usize];
            let Some(o) = self.ctx.outline.functions.get(f.0 as usize) else {
                return false;
            };
            // A getter's value, which the call of it checks as a field's, a method's
            // result, or the return type in a method's tear-off.
            let method = matches!(func.kind, FunctionKind::Function | FunctionKind::Operator);
            if func.static_ || !method && (called || func.kind != FunctionKind::Getter) {
                return false;
            }
            // The tear-off of a generic method whose type parameter bound
            // uses a type parameter of the class (`f<U extends T>`): the
            // bound is invariant, so the reified type is checked too.
            let bounds = !called
                && method
                && func.class.is_some_and(|c| {
                    !self.ctx.is_extension_type(c)
                        && o.type_params.iter().any(|&p| {
                            let b = self.ctx.table.param(p).bound;
                            mentions_covariant(self.ctx, b, c, true)
                                || mentions_covariant(self.ctx, b, c, false)
                        })
                });
            if bounds {
                return true;
            }
            (func.class, o.return_type)
        } else {
            return false;
        };
        class.is_some_and(|c| {
            !self.ctx.is_extension_type(c)
                && (mentions_covariant(self.ctx, ty, c, false)
                    // What `check_stranger_value` leaves to the reader.
                    || self.ctx.has_strangers(c) && !closed(self.ctx, ty))
        })
    }

    /// The method `call` that `e` runs, when `e` calls an object of a class with one:
    /// `c(x)`, `o.field(x)`. That of an extension type itself is a static function; an
    /// extension type that implements a class shows the `call` of that class, and not
    /// the one of its representation, which may be a subclass that overrides it.
    fn called_object(&self, ast: &ast::Ast, e: ast::ExprId) -> Option<MemberRef> {
        let ast::ExprKind::Call { target, .. } = &ast.expr(e).kind else {
            return None;
        };
        if self.implicit_call_te(ast, *target).is_some() {
            return None;
        }
        let call = match self.called_extension_type(ast, *target) {
            Some(shown) => self.shown_method(shown, "call")?,
            None => self.call_member_of(*target)?,
        };
        let method = self.ctx.program.functions[call].kind
            == dartforge_elements::model::FunctionKind::Function;
        method.then_some(MemberRef::Function(FunctionElementId(call as u32)))
    }

    /// The extension type that is the static type of the value `e`, or that the
    /// type variable of its type is bounded by.
    fn called_extension_type(&self, ast: &ast::Ast, e: ast::ExprId) -> Option<ClassId> {
        let t = match (&ast.expr(e).kind, self.this_ext_type) {
            (ast::ExprKind::This, Some((_, t))) => t,
            _ => self.ctx.get_type_raw(self.unit_id, e)?,
        };
        match self.ctx.table.get(self.bound_of(t)) {
            T::ExtensionType { decl, .. } => Some(*decl),
            _ => None,
        }
    }

    /// The method `name` that the extension type `shown` has from the classes it
    /// implements. Of several declarations, one whose result needs the check of
    /// [`Self::contravariant_member_access`], if there is one.
    fn shown_method(&self, shown: ClassId, name: &str) -> Option<usize> {
        let sym = self.ctx.interner.lookup(name)?;
        let data = self.ctx.outline.hierarchy.get(shown)?;
        let mut supers: Vec<ClassId> = data.supertypes.keys().copied().collect();
        supers.sort_by_key(|s| s.0);
        let found: Vec<(ClassId, usize)> = supers
            .into_iter()
            .filter(|&c| c != shown && !self.ctx.is_extension_type(c))
            .filter_map(|c| {
                let f = self.ctx.declared_for(c, sym, self.library())?;
                Some((c, f.0 as usize))
            })
            .collect();
        let checked = found.iter().find(|&&(c, f)| {
            let declared = self.ctx.outline.functions.get(f);
            declared.is_some_and(|d| mentions_covariant(self.ctx, d.return_type, c, false))
        });
        checked.or(found.first()).map(|&(_, f)| f)
    }

    /// The covariance check of [`Self::contravariant_member_access`] on the
    /// value `v` that `e` read.
    pub(super) fn check_contravariant_value(
        &mut self,
        ast: &ast::Ast,
        e: ast::ExprId,
        v: &Operand,
    ) {
        if let Some(t) = self.contravariant_member_access(ast, e)
            && !self.is_terminated()
        {
            // A tear-off that inference instantiates (`void Function(A)
            // Function(int) g = c.f;`): the check is of the generic type seen
            // through the receiver, before the instantiation.
            let rti = match self.uninstantiated_tearoff_recipe(ast, e) {
                Some(r) => self.recipe_rti(&r),
                None => self.type_rti(t),
            };
            let r = self.coerce(v.clone(), Type::Ref);
            self.cast_rti_in(r, rti, super::rti::CastContext::Implicit);
        }
    }

    /// [`Self::check_contravariant_value`] of `v`, the value that the compound
    /// assignment in progress read from its target.
    pub(super) fn check_compound_read(&mut self, ast: &ast::Ast, v: &Operand) {
        let Some(target) = self.compound_target(ast) else {
            return;
        };
        let Some(read) = self.object_read(ast, target) else {
            return;
        };
        let receiver = match read.receiver {
            Some(r) => self.ctx.get_type_raw(self.unit_id, r),
            None => self.implicit_receiver(),
        };
        self.check_seen_value(receiver, read.member, read.called, None, v);
    }

    /// The same of `v`, what the operator of the compound assignment in progress
    /// gave: its receiver is the value read.
    pub(super) fn check_compound_operator(&mut self, v: &Operand) {
        let Some(e) = self.active_compound else {
            return;
        };
        let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
        let Some(Resolved::Member { member, .. }) = unit.get_resolved(e) else {
            return;
        };
        let receiver = unit.compound_receivers.get(&e).copied();
        self.check_seen_value(receiver, *member, true, None, v);
    }

    /// The covariance check of `v`, that `member` of an object of static type
    /// `receiver` gave, or what the call of it returned (`called`). `arguments` are those
    /// of the call, for the type arguments of a generic method.
    pub(super) fn check_seen_value(
        &mut self,
        receiver: Option<TypeId>,
        member: MemberRef,
        called: bool,
        arguments: Option<&ast::Arguments>,
        v: &Operand,
    ) {
        if self.is_terminated() || !self.is_contravariant(member, called) {
            return;
        }
        let mut of_call = HashMap::new();
        if let (Some(arguments), MemberRef::Function(f)) = (arguments, member)
            && let Some(o) = self.ctx.outline.functions.get(f.0 as usize)
            && let Some(types) = self.ctx.bodies.units[self.unit_id.0 as usize]
                .instantiation(arguments.span.start)
                .filter(|types| !types.is_empty())
        {
            of_call = self.replacements(&o.type_params, types);
        }
        let Some(seen) = receiver.and_then(|r| self.seen_type(r, member, called, of_call)) else {
            return;
        };
        let rti = self.recipe_rti(&seen);
        let r = self.coerce(v.clone(), Type::Ref);
        self.cast_rti_in(r, rti, super::rti::CastContext::Implicit);
    }

    /// The generic function type of `e` (`o.m`: a method tear-off, a getter, a field
    /// or the result of a call or of an operator) as the static type of `o` sees it,
    /// when inference instantiates it implicitly.
    fn uninstantiated_tearoff_recipe(
        &self,
        ast: &ast::Ast,
        e: ast::ExprId,
    ) -> Option<super::rti::Recipe> {
        let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
        unit.tearoff_instantiation(e)?;
        let read = self.object_read(ast, e)?;
        let receiver = match read.receiver {
            Some(r) => self.ctx.get_type_raw(self.unit_id, r)?,
            None => self.implicit_receiver()?,
        };
        let mut of_call = HashMap::new();
        if let ast::ExprKind::Call { arguments, .. } = &ast.expr(e).kind
            && let MemberRef::Function(f) = read.member
        {
            let params = &self.ctx.outline.functions.get(f.0 as usize)?.type_params;
            if !params.is_empty() {
                of_call = self.replacements(params, unit.instantiation(arguments.span.start)?);
            }
        }
        self.seen_type(receiver, read.member, read.called, of_call)
    }

    /// The type of `member`, or with `called` of what its call returns, as the static
    /// type `recv` of the object sees it. `of_call` has the type arguments of the call.
    fn seen_type(
        &self,
        mut recv: TypeId,
        member: MemberRef,
        called: bool,
        of_call: HashMap<TypeParamId, super::rti::Recipe>,
    ) -> Option<super::rti::Recipe> {
        // The type of a method, or of what its call gives; of a getter or a field,
        // that of the value. The target of a compound assignment resolves to the
        // implicit setter of a field, whose own return type is `void`.
        let (class, sig) = if let Some(v) = self.field_of(member) {
            (
                self.ctx.program.variables[v.0 as usize].class?,
                super::members::variable_type(self.ctx, v),
            )
        } else if let MemberRef::Function(f) = member {
            let func = &self.ctx.program.functions[f.0 as usize];
            let o = self.ctx.outline.functions.get(f.0 as usize)?;
            let method = !called && func.kind == dartforge_elements::model::FunctionKind::Function;
            (
                func.class?,
                if method { o.signature } else { o.return_type },
            )
        } else {
            return None;
        };
        let params = self
            .ctx
            .outline
            .classes
            .get(class.0 as usize)?
            .type_params
            .clone();
        // A type variable, promoted or not, has the members of its bound.
        let (rc, args) = loop {
            match self.ctx.table.get(recv) {
                T::Interface { class, args, .. } => break (*class, args),
                T::ExtensionType { decl, args, .. } => break (*decl, args),
                T::TypeParameter { param, .. } => recv = self.ctx.table.param(*param).bound,
                T::Intersection { bound, .. } => recv = *bound,
                _ => return None,
            }
        };
        if rc == class {
            if args.len() != params.len() {
                return None;
            }
            let mut subst = self.replacements(&params, args);
            subst.extend(of_call);
            return Some(self.substituted_type_recipe(sig, &subst));
        }
        // `C.T` is the argument of `C` in `R`'s supertype, where `R.U` is the
        // receiver's argument.
        let sup = *self.ctx.outline.hierarchy.get(rc)?.supertypes.get(&class)?;
        let T::Interface { args: sargs, .. } = self.ctx.table.get(sup) else {
            return None;
        };
        let rparams = &self.ctx.outline.classes.get(rc.0 as usize)?.type_params;
        if rparams.len() != args.len() || sargs.len() != params.len() {
            return None;
        }
        let outer = self.replacements(rparams, args);
        let mut subst: HashMap<TypeParamId, _> = params
            .iter()
            .zip(sargs.iter())
            .map(|(&p, &a)| (p, self.substituted_type_recipe(a, &outer)))
            .collect();
        subst.extend(of_call);
        Some(self.substituted_type_recipe(sig, &subst))
    }

    /// The static type of `e` is `dynamic`.
    pub(super) fn dynamic_expression(&self, e: ast::ExprId) -> bool {
        self.ctx.get_type(self.unit_id, e) == Some(self.ctx.core.dynamic_)
    }

    /// The value of `return e`, against the declared return type (the future
    /// value type of an `async` body).
    pub(super) fn return_downcast(&mut self, e: ast::ExprId, value: &Operand) {
        let Some(t) = self.return_context else {
            return;
        };
        let in_async = self
            .async_state
            .as_ref()
            .is_some_and(|s| s.ty == super::async_sm::BodyType::Async);
        if !in_async {
            self.implicit_downcast(e, value, t);
            return;
        }
        // In an `async` body the value of a `dynamic` `e` may be a future that
        // `_asyncReturn` awaits: the CFE checks it against `FutureOr<T>`
        // (`return fvi as dynamic` in a `Future<int>` function).
        if self.is_terminated() || top(self.ctx, t) || !self.dynamic_expression(e) {
            return;
        }
        let inner = self.type_recipe(t);
        let recipe = super::rti::Recipe {
            text: format!("O<{}>", inner.text),
            variables: inner.variables,
        };
        let rti = self.recipe_rti(&recipe);
        let v = self.coerce(value.clone(), Type::Ref);
        self.cast_rti_in(v, rti, super::rti::CastContext::Implicit);
    }

    /// Member `name` in the interface of class `c` (declared in it or in a
    /// supertype).
    pub(super) fn interface_member(&self, c: ClassId, name: &str) -> Option<usize> {
        let sym = self.ctx.interner.lookup(name)?;
        if let Some(f) = self.ctx.declared_for(c, sym, self.library()) {
            return Some(f.0 as usize);
        }
        let data = self.ctx.outline.hierarchy.get(c)?;
        let mut supers: Vec<ClassId> = data
            .supertypes
            .keys()
            .copied()
            .filter(|s| *s != c)
            .collect();
        supers.sort_by_key(|s| s.0);
        supers.into_iter().find_map(|s| {
            self.ctx
                .declared_for(s, sym, self.library())
                .map(|f| f.0 as usize)
        })
    }

    /// The single implementation of instance member `fid` of an SDK class
    /// whose member is closed (only its library implements it), with
    /// the same parameters; `None` without it.
    pub(super) fn single_implementation(&self, fid: usize) -> Option<usize> {
        let f = &self.ctx.program.functions[fid];
        let cid = f.class?;
        if f.static_
            || !self
                .ctx
                .program
                .library(self.ctx.program.classes[cid.0 as usize].library)
                .is_sdk
        {
            return None;
        }
        let name = self.ctx.symbol_name(f.name).to_string();
        if !super::sdk_source::closed_member(self.ctx, cid, &name) {
            return None;
        }
        let [super::sdk_source::Implementation::Function(g)] =
            super::sdk_source::implementations(self.ctx, cid, &name)[..]
        else {
            return None;
        };
        let n = |x: usize| {
            self.ctx
                .outline
                .functions
                .get(x)
                .map(|o| o.parameters.len())
        };
        (n(g) == n(fid)).then_some(g)
    }
}
