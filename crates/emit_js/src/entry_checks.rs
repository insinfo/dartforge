//! The functions that check their arguments on entry, because JavaScript may
//! call them with anything.
//!
//! A Dart function that JavaScript gets as it is, without `toJS`, is called with
//! any arguments, and its body trusts the declared types (docs/PENDENCIAS.md
//! JS58). JavaScript only gets one out of a value whose static type is no longer a
//! function type: `Object`, `dynamic`, a type parameter, an element of a container
//! that became one of these. This module finds the functions that lose their type
//! that way and writes the check of their parameters. One function too many only
//! checks what is always true.
//!
//! Only in the production profile where parameters are checked (`-O1` and `-O2`):
//! `-O3` trusts the arguments, as `dart2js` does also with `toJS`.

use crate::body::FnEmitter;
use crate::ctx::Ctx;
use crate::ty::Ty;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionKind, FunctionRef, UnitId, VariableId,
    VariableRef,
};
use dartforge_frontend::ast::{self, ExprKind};
use dartforge_intern::SymbolId;
use dartforge_js_ir::kernel::{
    ArgsId, AsFlags, Body, ConstValue, Expr, ExprId, FuncId, Initializer, Member, Owner, Stmt,
    VarId, VarKind,
};
use dartforge_js_ir::lower::{Facts, Input, lower_field, lower_function};
use dartforge_types::resolved::{MemberRef, Resolved};
use rustc_hash::{FxHashMap, FxHashSet};

/// A function that may be a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Callable {
    Member(FunctionElementId),
    /// A closure or a local function.
    Closure(UnitId, ast::FunctionId),
}

/// The functions that check their arguments in one emission.
#[derive(Default)]
pub(crate) struct Checked {
    all: bool,
    functions: FxHashSet<Callable>,
}

impl Checked {
    pub(crate) fn contains(&self, f: Callable) -> bool {
        self.all || self.functions.contains(&f)
    }
}

/// What the functions of the program do with functions. Nothing in it depends on
/// what an emission keeps: every body is read whole.
#[derive(Default)]
pub(crate) struct Uses {
    /// The types of function that some body loses.
    types: Vec<Ty>,
    functions: Vec<Option<Box<Summary>>>,
    variables: Vec<Option<Box<Summary>>>,
    /// The members that override one another have the same number: functions and
    /// then variables.
    family: Vec<u32>,
    /// The instance members of the program, without the `_=` of a setter.
    by_name: FxHashMap<SymbolId, Vec<Member>>,
    /// What the type of a member loses in the one that it overrides.
    overrides: Vec<(FunctionElementId, u32)>,
    /// What `noSuchMethod` gets.
    forwarded: Vec<u32>,
}

/// What one body does with functions.
#[derive(Default)]
struct Summary {
    closures: Vec<(Callable, Ty)>,
    torn_off: Vec<FunctionElementId>,
    /// The types that values of an unknown origin lose.
    lost: Vec<Ty>,
    /// The same, in [`Uses::types`].
    types: Vec<u32>,
    lost_functions: Vec<Callable>,
    /// The members read or called without a type.
    names: Vec<SymbolId>,
}

impl Summary {
    fn is_empty(&self) -> bool {
        self.closures.is_empty()
            && self.torn_off.is_empty()
            && self.lost.is_empty()
            && self.lost_functions.is_empty()
            && self.names.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Positional(u32),
    Named(SymbolId),
}

/// The bodies are read whole, also what the pipeline does not write.
struct ReadFacts<'c, 'a>(&'c Ctx<'a>);

impl Facts for ReadFacts<'_, '_> {
    fn condition(&self, _: UnitId, _: ast::ExprId) -> Option<bool> {
        None
    }
    fn asserts(&self) -> bool {
        true
    }
    fn mixed_in(&self, c: ClassId) -> bool {
        self.0.is_mixed_in(c)
    }
    fn only_read(&self) -> bool {
        true
    }
}

/// Where a value goes.
#[derive(Debug, Clone)]
enum To {
    Var(VarId),
    /// A parameter of a function of the program.
    Param(FunctionElementId, Key),
    /// A field or setter of the program.
    Value(Member),
    /// The result of a function of the body.
    Result(FuncId),
    /// A parameter of a function of the SDK.
    Sdk(FunctionElementId, Ty),
    /// `toJS`: JavaScript gets another function.
    Converted,
    /// Only the static type changes.
    Cast(Ty),
}

struct Code {
    body: Body,
    edges: Vec<(ExprId, To)>,
    /// The function of each local function.
    local_functions: FxHashMap<VarId, FuncId>,
}

const CONVERSIONS: [&str; 4] = [
    "toJS",
    "toJSCaptureThis",
    "allowInterop",
    "allowInteropCaptureThis",
];
/// Members of the SDK that neither keep an argument nor give it to anyone.
const LOOKS_ONLY: [&str; 16] = [
    "identical",
    "identityHashCode",
    "print",
    "contains",
    "containsKey",
    "containsValue",
    "remove",
    "[]",
    "==",
    "hash",
    "hashAll",
    "write",
    "writeln",
    "safeToString",
    "lookup",
    "checkNotNullParameter",
];

/// `DARTFORGE_JSPROD_ENTRY_CHECKS=all` checks every function, to prove that no
/// right call throws; `0` checks none.
fn mode() -> Option<&'static str> {
    dartforge_elements::env_switch!("DARTFORGE_JSPROD_ENTRY_CHECKS")
}

impl Ctx<'_> {
    /// Whether the function checks its arguments on entry in this emission.
    pub(crate) fn checks_on_entry(&self, f: Callable) -> bool {
        self.checked_on_entry(|| checked(self)).contains(f)
    }
}

impl FnEmitter<'_, '_> {
    /// The checks of the parameters of `f`, already declared: the text of the ones
    /// of a covariant parameter, which are not repeated.
    pub(crate) fn entry_checks(&self, f: Callable, params: &[ast::Parameter]) -> String {
        let ctx = self.ctx;
        let mut out = String::new();
        if params.is_empty()
            || !self.checks.parameters
            || ctx.program.library(self.lib).is_sdk
            || !ctx.checks_on_entry(f)
        {
            return out;
        }
        let member = match f {
            Callable::Member(m) => Some(m),
            Callable::Closure(..) => None,
        };
        for (i, p) in params.iter().enumerate() {
            let Some(name) = p.name else { continue };
            let Some(local) = self.param_local(name) else {
                continue;
            };
            if member.is_some_and(|m| crate::own_sdk::checks_covariance(self, m, i, p, &local.ty)) {
                continue;
            }
            let mut ty = local.ty.clone();
            if p.function_nullable {
                ty = ty.with_nullable(true);
            }
            if let Some(ty) = testable(ctx, &ty).filter(|t| !crate::own_sdk::is_top(ctx, t)) {
                out.push_str(&format!("{1}[_as]({0});\n", local.js, self.rti(&ty)));
            }
        }
        out
    }
}

/// What can be tested of a value of type `t`: `None` is nothing. The type of a
/// JavaScript object is erased, and says nothing of the object.
fn testable(ctx: &Ctx, t: &Ty) -> Option<Ty> {
    match t {
        Ty::Dynamic | Ty::Void | Ty::Never => None,
        Ty::Null => Some(Ty::Null),
        Ty::Param { .. } => {
            (!mentions_interop(ctx, &ctx.resolve_param_bound(t))).then(|| t.clone())
        }
        Ty::Iface {
            class,
            args,
            nullable,
        } => {
            if is_interop(ctx, *class) {
                // `JSString` and the like are values of Dart.
                let erased = ctx.erase_ext(*class, args)?.non_null();
                let class = erased.class()?;
                let primitives = [ctx.string_, ctx.bool_, ctx.num_, ctx.int_, ctx.double_];
                return (primitives.contains(&Some(class))).then(|| {
                    if *nullable {
                        erased.with_nullable(true)
                    } else {
                        erased
                    }
                });
            }
            let args = (args.iter())
                .map(|a| testable(ctx, a).unwrap_or_else(|| ctx.t_object_q()))
                .collect();
            Some(Ty::Iface {
                class: *class,
                args,
                nullable: *nullable,
            })
        }
        // The parameters would need a wider type, not a narrower one.
        Ty::Fn { nullable, .. } if mentions_interop(ctx, t) => Some(Ty::Iface {
            class: ctx.function_?,
            args: Vec::new(),
            nullable: *nullable,
        }),
        Ty::Fn { .. } => Some(t.clone()),
        Ty::Record {
            pos,
            named,
            nullable,
        } => {
            let part = |t: &Ty| testable(ctx, t).unwrap_or_else(|| ctx.t_object_q());
            Some(Ty::Record {
                pos: pos.iter().map(part).collect(),
                named: named.iter().map(|(n, t)| (n.clone(), part(t))).collect(),
                nullable: *nullable,
            })
        }
        Ty::FutureOr { arg, nullable } => Some(Ty::FutureOr {
            arg: Box::new(testable(ctx, arg)?),
            nullable: *nullable,
        }),
    }
}

fn is_interop(ctx: &Ctx, c: ClassId) -> bool {
    ctx.interop_ext_types.contains(&c)
        || ctx.is_js_class(c)
        || ctx
            .program
            .library(ctx.program.class(c).library)
            .uri
            .starts_with("dart:_interceptors")
}

fn mentions_interop(ctx: &Ctx, t: &Ty) -> bool {
    match t {
        Ty::Iface { class, args, .. } => {
            is_interop(ctx, *class) || args.iter().any(|a| mentions_interop(ctx, a))
        }
        Ty::Fn {
            ret,
            pos,
            opt,
            named,
            ..
        } => {
            mentions_interop(ctx, ret)
                || pos.iter().chain(opt).any(|a| mentions_interop(ctx, a))
                || named.iter().any(|n| mentions_interop(ctx, &n.1))
        }
        Ty::Record { pos, named, .. } => {
            pos.iter().any(|a| mentions_interop(ctx, a))
                || named.iter().any(|n| mentions_interop(ctx, &n.1))
        }
        Ty::FutureOr { arg, .. } => mentions_interop(ctx, arg),
        Ty::Param { .. } => {
            let bound = ctx.resolve_param_bound(t);
            !matches!(bound, Ty::Param { .. })
                && !bound.mentions_params()
                && mentions_interop(ctx, &bound)
        }
        _ => false,
    }
}

// --- One emission -----------------------------------------------------------

/// JavaScript may be reached: some library of the program imports one of the
/// platform other than these.
fn meets_javascript(ctx: &Ctx) -> bool {
    const DART_ONLY: [&str; 8] = [
        "dart:core",
        "dart:async",
        "dart:collection",
        "dart:convert",
        "dart:developer",
        "dart:isolate",
        "dart:math",
        "dart:typed_data",
    ];
    let program = ctx.program;
    (program.libraries.iter().filter(|l| !l.is_sdk)).any(|l| {
        (l.imports.iter().map(|i| i.library))
            .chain(l.exports.iter().map(|e| e.library))
            .any(|i| {
                let i = program.library(i);
                i.is_sdk && !DART_ONLY.contains(&i.uri.as_str())
            })
    }) || (program.functions.iter())
        .any(|f| f.external && f.variable.is_none() && !program.library(f.library).is_sdk)
        || (program.variables.iter()).any(|v| v.external && !program.library(v.library).is_sdk)
}

fn checked(ctx: &Ctx) -> Checked {
    let mut result = Checked::default();
    if !ctx.production()
        || !crate::checks::Checks::level_default(ctx).parameters
        || mode() == Some("0")
    {
        return result;
    }
    if mode() == Some("all") {
        result.all = true;
        return result;
    }
    if !meets_javascript(ctx) {
        return result;
    }
    let start = std::time::Instant::now();
    let uses = ctx.function_uses(|| read(ctx));
    let read = start.elapsed();
    result.functions = uses.checked(ctx);
    if dartforge_elements::env_switch!("DARTFORGE_JSPROD_TRACE").is_some() {
        eprintln!(
            "[jsprod] {} function(s) checked on entry ({read:?} reading, {:?} in all)",
            result.functions.len(),
            start.elapsed()
        );
    }
    result
}

impl Uses {
    fn member_index(&self, ctx: &Ctx, m: Member) -> usize {
        member_index(ctx, m) as usize
    }

    /// The functions that lose their type in what this emission keeps.
    fn checked(&self, ctx: &Ctx) -> FxHashSet<Callable> {
        let live = |f: FunctionElementId| ctx.fn_state(f) == crate::filter::State::Live;
        let mut lost_types = vec![false; self.types.len()];
        let mut more_types: Vec<Ty> = Vec::new();
        let mut result: FxHashSet<Callable> = FxHashSet::default();
        let mut torn_off: Vec<FunctionElementId> = Vec::new();
        let mut names: FxHashSet<SymbolId> = FxHashSet::default();
        let functions = (self.functions.iter().enumerate())
            .filter(|(i, s)| s.is_some() && live(FunctionElementId(*i as u32)));
        let variables = self.variables.iter().enumerate().filter(|(i, s)| {
            let v = VariableId(*i as u32);
            s.is_some()
                && (ctx.program.variable(v).const_
                    || ctx.var_state(v) == crate::filter::State::Live)
        });
        let summaries: Vec<&Summary> = (functions.chain(variables))
            .filter_map(|(_, s)| s.as_deref())
            .collect();
        for s in &summaries {
            for &t in &s.types {
                lost_types[t as usize] = true;
            }
            result.extend(&s.lost_functions);
            torn_off.extend(&s.torn_off);
            names.extend(&s.names);
        }
        for &(f, t) in &self.overrides {
            lost_types[t as usize] |= live(f);
        }
        for &t in &self.forwarded {
            lost_types[t as usize] = true;
        }
        for m in names.iter().filter_map(|n| self.by_name.get(n)).flatten() {
            let Member::Function(f) = *m else { continue };
            if is_method(ctx, f) {
                result.insert(Callable::Member(f));
            }
            flow(ctx, &result_ty(ctx, f), &Ty::Dynamic, &mut more_types);
        }
        // The overrides of a torn off method are torn off as well.
        let families: FxHashSet<u32> = (torn_off.iter())
            .map(|&f| self.family[self.member_index(ctx, Member::Function(f))])
            .collect();
        torn_off.extend(self.by_name.values().flatten().filter_map(|m| match *m {
            Member::Function(f)
                if is_method(ctx, f)
                    && families.contains(&self.family[self.member_index(ctx, *m)]) =>
            {
                Some(f)
            }
            _ => None,
        }));
        torn_off.sort_unstable_by_key(|f| f.0);
        torn_off.dedup();

        let mut lost: Vec<&Ty> = (self.types.iter().zip(&lost_types))
            .filter_map(|(t, lost)| lost.then_some(t))
            .collect();
        let known: FxHashSet<&Ty> = lost.iter().copied().collect();
        let more_types: FxHashSet<Ty> = (more_types.into_iter())
            .filter(|t| !known.contains(t))
            .collect();
        lost.extend(&more_types);
        let mut known: FxHashMap<(Ty, bool), bool> = FxHashMap::default();
        let mut loses = |t: Ty, method: bool| {
            let t = (t, method);
            if let Some(&known) = known.get(&t) {
                return known;
            }
            let is = lost.iter().any(|l| may_be(ctx, &t.0, l, method));
            known.insert(t, is);
            is
        };
        for s in &summaries {
            for (f, t) in &s.closures {
                if !result.contains(f) && loses(t.clone(), false) {
                    result.insert(*f);
                }
            }
        }
        for f in torn_off {
            let callable = Callable::Member(f);
            let e = ctx.program.function(f);
            let method = e.class.is_some() && !e.static_ && e.kind == FunctionKind::Function;
            if !is_sdk(ctx, f) && !result.contains(&callable) && loses(ctx.fn_ty(f), method) {
                result.insert(callable);
            }
        }
        // A redirecting factory passes on what it gets.
        let mut open: Vec<Callable> = result.iter().copied().collect();
        while let Some(f) = open.pop() {
            if let Callable::Member(f) = f
                && let Some(target) = redirection(ctx, f)
                && result.insert(Callable::Member(target))
            {
                open.push(Callable::Member(target));
            }
        }
        result
    }
}

/// The constructor that a redirecting factory (`factory C() = D;`) creates.
fn redirection(ctx: &Ctx, f: FunctionElementId) -> Option<FunctionElementId> {
    let FunctionRef::Constructor { unit, member } = ctx.program.function(f).node else {
        return None;
    };
    let ast::MemberKind::Constructor(k) = &ctx.program.unit(unit).ast.member(member).kind else {
        return None;
    };
    let (class, name) = dartforge_types::redirection::aliased_class_and_constructor(
        ctx.program,
        ctx.outline,
        ctx.table,
        unit,
        k.redirect.as_ref()?,
    )?;
    let name = ctx.constructor_symbol(name)?;
    (ctx.program.constructor_or_forwarded(class, name)).map(|(f, _)| f)
}

// --- The bodies -------------------------------------------------------------

/// Reads every body of the program, over the threads of the emission.
fn read(ctx: &Ctx) -> Uses {
    let (functions, variables) = (ctx.program.functions.len(), ctx.program.variables.len());
    let count = functions + variables;
    let jobs = dartforge_elements::parallel::jobs();
    // Shared, and computed before the threads need it.
    ctx.class_supers(ClassId(0));
    ctx.class_subs(ClassId(0));
    let seed = ctx.seed();
    let read = dartforge_elements::parallel::run(jobs, count, 256, |queue, out| {
        let ctx = seed.whole();
        let reader = Reader { ctx: &ctx };
        while let Some(range) = queue.take() {
            for i in range {
                let summary = match i.checked_sub(functions) {
                    None => reader.function(FunctionElementId(i as u32)),
                    Some(v) => reader.variable(VariableId(v as u32)),
                };
                out.push((i, summary.filter(|s| !s.is_empty()).map(Box::new)));
            }
        }
    });
    let mut uses = Uses {
        functions: read,
        ..Uses::default()
    };
    uses.variables = uses.functions.split_off(functions);
    let mut ids: FxHashMap<Ty, u32> = FxHashMap::default();
    let mut id = |t: Ty| {
        let next = ids.len() as u32;
        *ids.entry(t).or_insert(next)
    };
    for s in uses
        .functions
        .iter_mut()
        .chain(&mut uses.variables)
        .flatten()
    {
        s.types = s.lost.drain(..).map(&mut id).collect();
        s.lost = Vec::new();
    }
    families(ctx, &mut uses, &mut id);
    let mut types: Vec<(Ty, u32)> = ids.into_iter().collect();
    types.sort_unstable_by_key(|t| t.1);
    uses.types = types.into_iter().map(|t| t.0).collect();
    uses
}

struct Reader<'c, 'a> {
    ctx: &'c Ctx<'a>,
}

impl Reader<'_, '_> {
    fn input<'i>(&'i self, facts: &'i ReadFacts<'i, 'i>) -> Input<'i> {
        Input {
            program: self.ctx.program,
            interner: self.ctx.interner,
            table: self.ctx.table,
            core: self.ctx.core,
            outline: self.ctx.outline,
            bodies: self.ctx.bodies,
            facts,
        }
    }

    fn function(&self, f: FunctionElementId) -> Option<Summary> {
        let ctx = self.ctx;
        let e = ctx.program.function(f);
        if is_sdk(ctx, f) || e.kind == FunctionKind::ImplicitAccessor || e.external || e.abstract_ {
            return None;
        }
        match lower_function(self.input(&ReadFacts(ctx)), f) {
            Ok(body) => Some(self.summary(Owner::Function(f), body)),
            Err(why) if why.0 == "no body" => None,
            Err(_) => {
                let (unit, span) = match e.node {
                    FunctionRef::Function { unit, function } => {
                        (unit, ctx.program.unit(unit).ast.function(function).span)
                    }
                    FunctionRef::Constructor { unit, member } => {
                        (unit, ctx.program.unit(unit).ast.member(member).span)
                    }
                    FunctionRef::None => return None,
                };
                let mut summary = self.refused(unit, span.start, span.end);
                let data = &ctx.outline.functions[f.0 as usize];
                for p in data.parameters.iter() {
                    flow(ctx, &ctx.ty_of(p.ty), &Ty::Dynamic, &mut summary.lost);
                }
                if let Some(x) = e.extension {
                    let on = ctx.ty_of(ctx.outline.extensions[x.0 as usize].on);
                    flow(ctx, &on, &Ty::Dynamic, &mut summary.lost);
                }
                unique(&mut summary.lost);
                Some(summary)
            }
        }
    }

    fn variable(&self, v: VariableId) -> Option<Summary> {
        let ctx = self.ctx;
        let e = ctx.program.variable(v);
        if ctx.program.library(e.library).is_sdk || e.external {
            return None;
        }
        let (unit, span) = match e.node {
            VariableRef::None | VariableRef::Representation { .. } => return None,
            VariableRef::EnumConstant { unit, decl, index } => {
                match &ctx.program.unit(unit).ast.decl(decl).kind {
                    ast::DeclKind::Enum(e) => (unit, e.constants.get(index)?.span),
                    _ => return None,
                }
            }
            VariableRef::TopLevel { unit, decl, index } => {
                match &ctx.program.unit(unit).ast.decl(decl).kind {
                    ast::DeclKind::Variables(l) => (unit, self.initializer(unit, l, index)?),
                    _ => return None,
                }
            }
            VariableRef::Field {
                unit,
                member,
                index,
            } => match &ctx.program.unit(unit).ast.member(member).kind {
                ast::MemberKind::Field(l) => (unit, self.initializer(unit, l, index)?),
                _ => return None,
            },
        };
        if !matches!(e.node, VariableRef::EnumConstant { .. })
            && let Ok(body) = lower_field(self.input(&ReadFacts(ctx)), v)
        {
            return Some(self.summary(Owner::Field(v), body));
        }
        Some(self.refused(unit, span.start, span.end))
    }

    fn initializer(
        &self,
        unit: UnitId,
        list: &ast::VariableList,
        index: usize,
    ) -> Option<dartforge_frontend::Span> {
        let value = list.variables.get(index)?.initializer?;
        Some(self.ctx.program.unit(unit).ast.expr(value).span)
    }

    /// A body without a Kernel form: whatever it has may go anywhere.
    fn refused(&self, unit: UnitId, start: usize, end: usize) -> Summary {
        let ctx = self.ctx;
        let ast = &ctx.program.unit(unit).ast;
        let bodies = ctx.bodies.units.get(unit.0 as usize);
        let mut s = Summary::default();
        let inside = |span: dartforge_frontend::Span| span.start >= start && span.end <= end;
        for (i, f) in ast.functions.iter().enumerate() {
            if inside(f.span) {
                (s.lost_functions).push(Callable::Closure(unit, ast::FunctionId(i as u32)));
            }
        }
        let called = called(ast, start, end);
        for (i, x) in ast.exprs.iter().enumerate() {
            if !inside(x.span) {
                continue;
            }
            let e = ast::ExprId(i as u32);
            let resolved = bodies.and_then(|b| b.get_resolved(e));
            let function = match resolved {
                Some(
                    Resolved::Element(Element::Function(f))
                    | Resolved::Constructor(f)
                    | Resolved::ForwardedConstructor { constructor: f, .. }
                    | Resolved::ExtensionMember { member: f, .. }
                    | Resolved::Member {
                        member: MemberRef::Function(f),
                        ..
                    },
                ) => Some(*f),
                _ => None,
            };
            // A member that is called is not a value.
            let is_callee = called.contains(&e.0) && function.is_some();
            if !is_callee && let Some(t) = bodies.and_then(|b| b.get_type(e)) {
                flow(ctx, &ctx.ty_of(t), &Ty::Dynamic, &mut s.lost);
            }
            if let Some(f) = function {
                let is_name = matches!(x.kind, ExprKind::Identifier(_) | ExprKind::Property { .. });
                if is_name && !is_callee && is_method(ctx, f) && !is_sdk(ctx, f) {
                    s.torn_off.push(f);
                    s.lost_functions.push(Callable::Member(f));
                }
            }
            if matches!(resolved, Some(Resolved::Dynamic) | None)
                && let ExprKind::Property { name, .. } | ExprKind::Identifier(name) = &x.kind
            {
                s.names.push(name.sym);
            }
        }
        unique(&mut s.lost);
        unique(&mut s.names);
        s
    }

    fn summary(&self, owner: Owner, body: Body) -> Summary {
        let ctx = self.ctx;
        let c = self.code(owner, body);
        let b = &c.body;
        let mut s = Summary::default();
        for (e, to) in &c.edges {
            let from = ctx.ty_of(b.ty(*e));
            if !has_functions_or_params(&from) && !matches!(from, Ty::Iface { .. }) {
                continue;
            }
            if matches!(to, To::Converted) {
                if let Ty::Fn { ret, .. } = &from {
                    flow(ctx, ret, &Ty::Dynamic, &mut s.lost);
                }
                continue;
            }
            let Some(to) = self.to_ty(b, to) else {
                continue;
            };
            let first = s.lost.len();
            flow(ctx, &from, &to, &mut s.lost);
            // Of a function that is known, only that one loses its type.
            if let Some(f) = self.origin(&c, *e) {
                let itself = from.non_null();
                if (s.lost[first..].iter()).any(|t| t.non_null() == itself) {
                    s.lost_functions.push(f);
                    let mut i = first;
                    while i < s.lost.len() {
                        if s.lost[i].non_null() == itself {
                            s.lost.remove(i);
                        } else {
                            i += 1;
                        }
                    }
                }
            }
        }
        for (n, e) in b.exprs.iter().enumerate() {
            match *e {
                Expr::Function(f) => {
                    if let Some(f) = closure(b, f) {
                        s.closures.push((f, ctx.ty_of(b.types[n])));
                    }
                }
                Expr::VariableGet(v) => {
                    if b.var(v).kind == VarKind::LocalFunction
                        && let Some(f) = c.local_functions.get(&v).and_then(|&f| closure(b, f))
                    {
                        s.closures.push((f, ctx.ty_of(b.var(v).ty)));
                    }
                    if b.var(v).ty != b.types[n] {
                        let (from, to) = (ctx.ty_of(b.var(v).ty), ctx.ty_of(b.types[n]));
                        flow(ctx, &from, &to, &mut s.lost);
                    }
                }
                Expr::InstanceTearOff { target, .. }
                | Expr::SuperTearOff { target }
                | Expr::StaticTearOff { target }
                | Expr::ConstructorTearOff { target } => s.torn_off.push(target),
                Expr::DynamicGet { name, .. } | Expr::DynamicInvocation { name, .. } => {
                    s.names.push(name);
                }
                _ => {}
            }
        }
        for k in &b.constants {
            match (&k.value, k.source) {
                (ConstValue::TearOff { target }, _) => s.torn_off.push(*target),
                (
                    ConstValue::Null
                    | ConstValue::Bool(_)
                    | ConstValue::Int(_)
                    | ConstValue::Double(_)
                    | ConstValue::String(_),
                    _,
                ) => {}
                // What it is made of is not in the body.
                (_, Some((unit, e))) => {
                    let functions = functions_named(ctx, unit, e);
                    s.torn_off.extend(&functions);
                    s.lost_functions
                        .extend(functions.into_iter().map(Callable::Member));
                }
                _ => {}
            }
        }
        for x in &b.stmts {
            if let Stmt::ForIn { var, iterable, .. } = *x
                && let Some(Ty::Iface { args, .. }) = elements_of(ctx, &ctx.ty_of(b.ty(iterable)))
            {
                for a in &args {
                    flow(ctx, a, &ctx.ty_of(b.var(var).ty), &mut s.lost);
                }
            }
        }
        unique(&mut s.lost);
        unique(&mut s.names);
        unique(&mut s.torn_off);
        s.closures.dedup_by(|a, b| a.0 == b.0);
        s
    }

    fn code(&self, owner: Owner, body: Body) -> Code {
        let mut c = Code {
            body,
            edges: Vec::new(),
            local_functions: FxHashMap::default(),
        };
        let mut edges = Vec::new();
        let b = &c.body;
        for (i, v) in b.vars.iter().enumerate() {
            if let Some(d) = v.default {
                edges.push((d, To::Var(VarId(i as u32))));
            }
        }
        // The function of each statement: only `return` and `yield` ask.
        for (i, f) in b.functions.iter().enumerate() {
            let mut open: Vec<_> = f.body.into_iter().collect();
            while let Some(s) = open.pop() {
                self.statement(b, s, FuncId(i as u32), &mut edges, &mut open);
            }
        }
        let mut n = 0;
        // Statements of block expressions belong to some function: a `return`
        // cannot be in them.
        while n < b.exprs.len() {
            if let Expr::Block { stmts, .. } = b.exprs[n] {
                let mut open = b.list(stmts).to_vec();
                while let Some(s) = open.pop() {
                    self.statement(b, s, FuncId(0), &mut edges, &mut open);
                }
            }
            n += 1;
        }
        for s in &b.stmts {
            if let Stmt::Function { var, function } = *s {
                c.local_functions.insert(var, function);
            }
        }
        for i in 0..b.exprs.len() {
            self.expression(b, ExprId(i as u32), &c.local_functions, &mut edges);
        }
        for i in &b.initializers {
            match *i {
                Initializer::Field { field, value } => {
                    edges.push((value, To::Value(Member::Field(field))));
                }
                Initializer::Super {
                    target: Some(target),
                    args,
                    ..
                }
                | Initializer::Redirecting { target, args } => {
                    self.call(b, None, target, args, &mut edges);
                }
                Initializer::Local { var, value } => edges.push((value, To::Var(var))),
                Initializer::Super { .. } | Initializer::Assert { .. } => {}
            }
        }
        if let (Some(value), Owner::Field(v)) = (b.value, owner) {
            edges.push((value, To::Value(Member::Field(v))));
        }
        c.edges = edges;
        c
    }

    fn statement(
        &self,
        b: &Body,
        s: dartforge_js_ir::kernel::StmtId,
        function: FuncId,
        edges: &mut Vec<(ExprId, To)>,
        open: &mut Vec<dartforge_js_ir::kernel::StmtId>,
    ) {
        match b.stmt(s) {
            Stmt::Return(Some(e)) | Stmt::Yield { value: e, .. } => {
                edges.push((e, To::Result(function)));
            }
            Stmt::Variable {
                var,
                value: Some(e),
            } => edges.push((e, To::Var(var))),
            _ => {}
        }
        b.for_each_in(s, &mut |_| {}, &mut |s| open.push(s));
    }

    fn expression(
        &self,
        b: &Body,
        e: ExprId,
        local_functions: &FxHashMap<VarId, FuncId>,
        edges: &mut Vec<(ExprId, To)>,
    ) {
        let ctx = self.ctx;
        match b.expr(e) {
            Expr::VariableSet { var, value } | Expr::Let { var, value, .. } => {
                edges.push((value, To::Var(var)));
            }
            Expr::InstanceSet { target, value, .. }
            | Expr::SuperSet { target, value }
            | Expr::StaticSet { target, value } => edges.push((value, self.write(target))),
            Expr::DynamicSet { value, .. } => edges.push((value, To::Cast(Ty::Dynamic))),
            Expr::DynamicInvocation { args, .. } => {
                let a = b.arguments(args);
                for &x in b.list(a.positional) {
                    edges.push((x, To::Cast(Ty::Dynamic)));
                }
                for &(_, x) in b.list(a.named) {
                    edges.push((x, To::Cast(Ty::Dynamic)));
                }
            }
            Expr::InstanceInvocation {
                receiver,
                target,
                args,
                ..
            } => self.call(b, Some(receiver), target, args, edges),
            Expr::SuperInvocation { target, args }
            | Expr::StaticInvocation { target, args }
            | Expr::ConstructorInvocation { target, args } => {
                self.call(b, None, target, args, edges);
            }
            Expr::InstanceGetterInvocation { target, args, .. } => {
                let ty = match target {
                    Member::Field(v) => ctx.var_ty(v),
                    Member::Function(f) => result_ty(ctx, f),
                };
                self.call_value(b, &ty, args, edges);
            }
            Expr::FunctionInvocation { function, args, .. } => {
                self.call_value(b, &ctx.ty_of(b.ty(function)), args, edges);
            }
            Expr::LocalFunctionInvocation { var, args } => {
                let a = b.arguments(args);
                let Some(f) = local_functions.get(&var) else {
                    return;
                };
                let f = b.function(*f);
                for (&x, &v) in b.list(a.positional).iter().zip(b.list(f.positional)) {
                    edges.push((x, To::Var(v)));
                }
                for &(n, x) in b.list(a.named) {
                    for &v in b.list(f.named) {
                        if b.var(v).name == Some(n) {
                            edges.push((x, To::Var(v)));
                        }
                    }
                }
            }
            Expr::EqualsCall { right, .. } => edges.push((right, To::Cast(ctx.t_object_q()))),
            Expr::Conditional {
                then, otherwise, ..
            } => {
                let ty = ctx.ty_of(b.ty(e));
                edges.push((then, To::Cast(ty.clone())));
                edges.push((otherwise, To::Cast(ty)));
            }
            Expr::As { value, ty, .. } => edges.push((value, To::Cast(ctx.ty_of(ty)))),
            Expr::Throw(value) => edges.push((value, To::Cast(Ty::Dynamic))),
            Expr::Instantiation { function, types } => {
                if b.list(types).iter().any(|&t| has_functions(&ctx.ty_of(t))) {
                    edges.push((function, To::Cast(Ty::Dynamic)));
                }
            }
            Expr::ListLiteral { element, items } | Expr::SetLiteral { element, items } => {
                for &x in b.list(items) {
                    edges.push((x, To::Cast(ctx.ty_of(element))));
                }
            }
            Expr::MapLiteral {
                key,
                value,
                entries,
            } => {
                for &(k, v) in b.list(entries) {
                    edges.push((k, To::Cast(ctx.ty_of(key))));
                    edges.push((v, To::Cast(ctx.ty_of(value))));
                }
            }
            Expr::RecordLiteral { positional, named } => {
                for &x in b.list(positional) {
                    edges.push((x, To::Cast(ctx.ty_of(b.ty(x)))));
                }
                for &(_, x) in b.list(named) {
                    edges.push((x, To::Cast(ctx.ty_of(b.ty(x)))));
                }
            }
            _ => {}
        }
    }

    fn write(&self, m: Member) -> To {
        let program = self.ctx.program;
        let (external, sdk, class) = match m {
            Member::Field(v) => {
                let v = program.variable(v);
                (v.external, program.library(v.library).is_sdk, v.class)
            }
            Member::Function(f) => (
                program.function(f).external || self.ctx.is_js_member(f),
                is_sdk(self.ctx, f),
                program.function(f).class,
            ),
        };
        if external || class.is_some_and(|c| self.ctx.is_js_class(c)) {
            return To::Cast(Ty::Dynamic);
        }
        if sdk {
            // The type is that of the class: what loses a type is seen as if it
            // were a parameter of one.
            return To::Cast(match m {
                Member::Field(v) => self.ctx.var_ty(v),
                Member::Function(f) => param_ty(self.ctx, f, Key::Positional(0)),
            });
        }
        To::Value(m)
    }

    fn call(
        &self,
        b: &Body,
        receiver: Option<ExprId>,
        target: FunctionElementId,
        args: ArgsId,
        edges: &mut Vec<(ExprId, To)>,
    ) {
        let ctx = self.ctx;
        let e = ctx.program.function(target);
        let a = b.arguments(args);
        let mut list: Vec<(Key, ExprId)> = (b.list(a.positional).iter().enumerate())
            .map(|(i, &x)| (Key::Positional(i as u32), x))
            .collect();
        list.extend(b.list(a.named).iter().map(|&(n, x)| (Key::Named(n), x)));
        let name = ctx.name(e.name);
        let library = &ctx.program.library(e.library).uri;
        let interop = library.starts_with("dart:js") || library.starts_with("dart:_js");
        if is_sdk(ctx, target) && interop && CONVERSIONS.contains(&name) {
            edges.extend(list.iter().map(|&(_, x)| (x, To::Converted)));
            return;
        }
        if e.external && !is_sdk(ctx, target)
            || is_sdk(ctx, target) && interop
            || ctx.is_js_member(target)
            || e.class.is_some_and(|c| ctx.is_js_class(c))
        {
            edges.extend(list.iter().map(|&(_, x)| (x, To::Cast(Ty::Dynamic))));
            return;
        }
        if !is_sdk(ctx, target) {
            edges.extend(list.iter().map(|&(k, x)| (x, To::Param(target, k))));
            return;
        }
        let types: Vec<Ty> = b.list(a.types).iter().map(|&t| ctx.ty_of(t)).collect();
        let mut map = no_arguments();
        let mut own: Vec<u32> = Vec::new();
        if let Some(x) = e.extension {
            own.extend(
                ctx.outline.extensions[x.0 as usize]
                    .type_params
                    .iter()
                    .map(|p| p.0),
            );
        }
        if let Some(c) = e.class {
            let params = &ctx.class_params[c.0 as usize];
            if let Some(r) = receiver {
                if let Some(Ty::Iface { args, .. }) = ctx.as_super(&ctx.ty_of(b.ty(r)), c) {
                    for (p, t) in params.iter().zip(args) {
                        map.insert(p.id, t);
                    }
                }
            } else if !e.static_ || e.factory {
                own.extend(params.iter().map(|p| p.id));
            }
        }
        let data = &ctx.outline.functions[target.0 as usize];
        own.extend(data.type_params.iter().map(|p| p.0));
        own.dedup();
        for (p, t) in own.into_iter().zip(types.iter()) {
            map.insert(p, t.clone());
        }
        // A view of the elements with another type.
        if matches!(name, "cast" | "whereType" | "castFrom" | "retype") {
            if let Some(r) = receiver {
                edges.push((r, To::Cast(Ty::Dynamic)));
            }
            edges.extend(list.iter().map(|&(_, x)| (x, To::Cast(Ty::Dynamic))));
        }
        for (k, x) in list {
            let ty = param_ty(ctx, target, k).subst(&map);
            edges.push((x, To::Sdk(target, ty)));
        }
    }

    fn call_value(&self, b: &Body, ty: &Ty, args: ArgsId, edges: &mut Vec<(ExprId, To)>) {
        let a = b.arguments(args);
        let generic = !b.list(a.types).is_empty();
        for (i, &x) in b.list(a.positional).iter().enumerate() {
            let to = match ty {
                Ty::Fn { pos, opt, .. } if !generic => pos.iter().chain(opt).nth(i).cloned(),
                _ => None,
            };
            edges.push((x, To::Cast(to.unwrap_or(Ty::Dynamic))));
        }
        for &(n, x) in b.list(a.named) {
            let to = match ty {
                Ty::Fn { named, .. } if !generic => {
                    let n = self.ctx.name(n);
                    named.iter().find(|(m, _, _)| m == n).map(|x| x.1.clone())
                }
                _ => None,
            };
            edges.push((x, To::Cast(to.unwrap_or(Ty::Dynamic))));
        }
    }

    /// The function that an expression certainly is.
    fn origin(&self, c: &Code, mut e: ExprId) -> Option<Callable> {
        loop {
            return match c.body.expr(e) {
                Expr::Function(f) => closure(&c.body, f),
                Expr::VariableGet(v) => {
                    (c.local_functions.get(&v)).and_then(|&f| closure(&c.body, f))
                }
                Expr::StaticTearOff { target } | Expr::ConstructorTearOff { target } => {
                    Some(Callable::Member(target))
                }
                Expr::Constant(k) => match c.body.constant(k).value {
                    ConstValue::TearOff { target } => Some(Callable::Member(target)),
                    _ => None,
                },
                Expr::Let { body, .. } => {
                    e = body;
                    continue;
                }
                Expr::Block { value, .. } => {
                    e = value;
                    continue;
                }
                Expr::As { value, flags, .. } if flags.has(AsFlags::UNCHECKED) => {
                    e = value;
                    continue;
                }
                _ => None,
            };
        }
    }

    fn to_ty(&self, b: &Body, to: &To) -> Option<Ty> {
        let ctx = self.ctx;
        Some(match to {
            To::Var(v) => ctx.ty_of(b.var(*v).ty),
            To::Param(f, k) => param_ty(ctx, *f, *k),
            To::Value(Member::Field(v)) => ctx.var_ty(*v),
            To::Value(Member::Function(f)) => param_ty(ctx, *f, Key::Positional(0)),
            To::Result(f) => {
                let f = b.function(*f);
                let emitted = ctx.ty_of(f.emitted_type);
                match f.modifier {
                    ast::AsyncModifier::Async => Ty::FutureOr {
                        arg: Box::new(emitted),
                        nullable: false,
                    },
                    _ => emitted,
                }
            }
            To::Sdk(f, ty) => {
                let e = ctx.program.function(*f);
                let name = ctx.name(e.name);
                // The program may override it.
                let overridden = e.class.is_some_and(|c| {
                    !e.static_ && (ctx.class_subs(c).iter()).any(|&k| !is_sdk_class(ctx, k))
                });
                // The SDK calls what it gets as a `Function`; it gives none back.
                if is_function_class(ctx, ty) || LOOKS_ONLY.contains(&name) && !overridden {
                    return None;
                }
                ty.clone()
            }
            To::Cast(ty) => ty.clone(),
            To::Converted => return None,
        })
    }
}

/// The `Iterable<E>` or `Stream<E>` that `t` is.
fn elements_of(ctx: &Ctx, t: &Ty) -> Option<Ty> {
    (ctx.iterable_.and_then(|c| ctx.as_super(t, c)))
        .or_else(|| ctx.stream_.and_then(|c| ctx.as_super(t, c)))
}

fn closure(b: &Body, f: FuncId) -> Option<Callable> {
    Some(Callable::Closure(b.unit, b.function(f).source?))
}

fn unique<T: std::hash::Hash + Eq + Clone>(list: &mut Vec<T>) {
    let mut seen = FxHashSet::default();
    list.retain(|x| seen.insert(x.clone()));
}

// --- The members ------------------------------------------------------------

fn member_index(ctx: &Ctx, m: Member) -> u32 {
    match m {
        Member::Function(f) => match ctx.program.function(f).variable {
            Some(v) => member_index(ctx, Member::Field(v)),
            None => f.0,
        },
        Member::Field(v) => ctx.program.functions.len() as u32 + v.0,
    }
}

fn find(family: &[u32], mut i: u32) -> u32 {
    while family[i as usize] != i {
        i = family[i as usize];
    }
    i
}

fn base_name(ctx: &Ctx, n: SymbolId) -> SymbolId {
    let s = ctx.name(n);
    let base = s.strip_suffix("_=").unwrap_or(s);
    ctx.sym(base).unwrap_or(n)
}

/// The members that may be the same one for a caller, and what the types of
/// one lose in another.
fn families(ctx: &Ctx, uses: &mut Uses, id: &mut dyn FnMut(Ty) -> u32) {
    let count = ctx.program.functions.len() + ctx.program.variables.len();
    uses.family = (0..count as u32).collect();
    let mut losses = Vec::new();
    for i in 0..ctx.program.classes.len() as u32 {
        let k = ClassId(i);
        let class = ctx.program.class(k);
        if ctx.program.library(class.library).is_sdk {
            continue;
        }
        if class.kind == ClassKind::ExtensionType {
            for (&n, &f) in &class.instance_members {
                let base = base_name(ctx, n);
                uses.by_name
                    .entry(base)
                    .or_default()
                    .push(Member::Function(f));
            }
            continue;
        }
        let forwards = ctx.has_user_nsm(k);
        let this = ctx.this_ty(k);
        let mut found: FxHashMap<(SymbolId, Option<u32>), Vec<(ClassId, FunctionElementId)>> =
            FxHashMap::default();
        for &s in std::iter::once(&k).chain(ctx.class_supers(k)) {
            let class = ctx.program.class(s);
            for (&n, &f) in &class.instance_members {
                let base = base_name(ctx, n);
                let private = ctx.name(base).starts_with('_').then_some(class.library.0);
                found.entry((base, private)).or_default().push((s, f));
            }
        }
        for ((name, _), list) in found {
            let first = member_index(ctx, Member::Function(list[0].1));
            for &(c, f) in &list {
                let (a, b) = (
                    find(&uses.family, first),
                    find(&uses.family, member_index(ctx, Member::Function(f))),
                );
                if a != b {
                    uses.family[b as usize] = a;
                }
                if c == k {
                    uses.by_name
                        .entry(name)
                        .or_default()
                        .push(Member::Function(f));
                }
            }
            if forwards {
                // `noSuchMethod` may get the arguments of any of them.
                for &(c, f) in &list {
                    let Some(Ty::Iface { args, .. }) = ctx.as_super(&this, c) else {
                        continue;
                    };
                    let params = ctx.class_params[c.0 as usize].iter().map(|p| p.id);
                    let map = params.zip(args).collect();
                    let mut out = Vec::new();
                    if let Ty::Fn {
                        pos, opt, named, ..
                    } = ctx.fn_ty(f).subst(&map)
                    {
                        let named = named.iter().map(|n| &n.1);
                        for t in pos.iter().chain(&opt).chain(named) {
                            flow(ctx, t, &Ty::Dynamic, &mut out);
                        }
                    }
                    uses.forwarded.extend(out.into_iter().map(&mut *id));
                }
            }
            if list.len() == 1 {
                continue;
            }
            // Every pair: which one runs is not asked.
            for &(_, from) in &list {
                if is_sdk(ctx, from) || ctx.program.function(from).abstract_ {
                    continue;
                }
                for &(c, to) in &list {
                    if from == to {
                        continue;
                    }
                    let map = match ctx.as_super(&this, c) {
                        Some(Ty::Iface { args, .. }) => (ctx.class_params[c.0 as usize].iter())
                            .map(|p| p.id)
                            .zip(args)
                            .collect(),
                        _ => no_arguments(),
                    };
                    losses.push((from, to, ctx.fn_ty(to).subst(&map)));
                }
            }
        }
    }
    let mut seen = FxHashSet::default();
    losses.retain(|l| seen.insert(l.clone()));
    for (from, to, inherited) in losses {
        let mut out = Vec::new();
        // What the member gives, and what a write gives to it.
        let value = |f: FunctionElementId, t: &Ty| match (ctx.program.function(f).kind, t) {
            (FunctionKind::Setter, _) => None,
            (FunctionKind::Getter, Ty::Fn { ret, .. }) => Some((**ret).clone()),
            (_, t) => Some(t.clone()),
        };
        let written = |f: FunctionElementId, t: &Ty| match (ctx.program.function(f).kind, t) {
            (FunctionKind::Setter, Ty::Fn { pos, .. }) => pos.first().cloned(),
            (FunctionKind::ImplicitAccessor, t) => Some(t.clone()),
            _ => None,
        };
        let own = ctx.fn_ty(from);
        if let (Some(a), Some(b)) = (value(from, &own), value(to, &inherited)) {
            flow(ctx, &a, &b, &mut out);
        }
        if let (Some(a), Some(b)) = (written(from, &own), written(to, &inherited)) {
            flow(ctx, &b, &a, &mut out);
        }
        (uses.overrides).extend(out.into_iter().map(|t| (from, id(t))));
    }
    unique(&mut uses.overrides);
    unique(&mut uses.forwarded);
    for i in 0..count {
        uses.family[i] = find(&uses.family, i as u32);
    }
}

fn is_sdk(ctx: &Ctx, f: FunctionElementId) -> bool {
    ctx.program.library(ctx.program.function(f).library).is_sdk
}

fn is_sdk_class(ctx: &Ctx, c: ClassId) -> bool {
    ctx.program.library(ctx.program.class(c).library).is_sdk
}

fn no_arguments() -> rustc_hash::FxHashMap<u32, Ty> {
    rustc_hash::FxHashMap::default()
}

fn is_method(ctx: &Ctx, f: FunctionElementId) -> bool {
    !matches!(
        ctx.program.function(f).kind,
        FunctionKind::ImplicitAccessor | FunctionKind::Getter | FunctionKind::Setter
    )
}

fn result_ty(ctx: &Ctx, f: FunctionElementId) -> Ty {
    match ctx.program.function(f).variable {
        Some(v) => ctx.var_ty(v),
        None => ctx.ty_of(ctx.outline.functions[f.0 as usize].return_type),
    }
}

/// The declared type of a parameter, in terms of the parameters of the class.
fn param_ty(ctx: &Ctx, f: FunctionElementId, key: Key) -> Ty {
    let e = ctx.program.function(f);
    if let Some(v) = e.variable {
        return ctx.var_ty(v);
    }
    let data = &ctx.outline.functions[f.0 as usize];
    let ty = match key {
        Key::Positional(0) if e.extension.is_some() && !e.static_ => {
            e.extension.map(|x| ctx.outline.extensions[x.0 as usize].on)
        }
        Key::Positional(i) => {
            let i = i - u32::from(e.extension.is_some() && !e.static_);
            data.parameters.get(i as usize).map(|p| p.ty)
        }
        Key::Named(n) => (data.parameters.iter())
            .find(|p| p.external_name.or(p.name) == Some(n))
            .map(|p| p.ty),
    };
    ty.map_or(Ty::Dynamic, |t| ctx.ty_of(t))
}

fn is_function_class(ctx: &Ctx, t: &Ty) -> bool {
    matches!(t, Ty::Iface { class, .. } if ctx.class_name(*class) == "Function")
}

/// The targets of the calls between two offsets.
fn called(ast: &ast::Ast, start: usize, end: usize) -> FxHashSet<u32> {
    (ast.exprs.iter())
        .filter(|x| x.span.start >= start && x.span.end <= end)
        .filter_map(|x| match &x.kind {
            ExprKind::Call { target, .. } => Some(target.0),
            _ => None,
        })
        .collect()
}

/// The functions of the program that a constant expression names.
fn functions_named(ctx: &Ctx, unit: UnitId, e: ast::ExprId) -> Vec<FunctionElementId> {
    let ast = &ctx.program.unit(unit).ast;
    let span = ast.expr(e).span;
    let Some(bodies) = ctx.bodies.units.get(unit.0 as usize) else {
        return Vec::new();
    };
    let called = called(ast, span.start, span.end);
    let mut out = Vec::new();
    for (i, x) in ast.exprs.iter().enumerate() {
        if x.span.start < span.start || x.span.end > span.end {
            continue;
        }
        let e = ast::ExprId(i as u32);
        let f = match bodies.get_resolved(e) {
            Some(
                Resolved::Element(Element::Function(f))
                | Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                },
            ) => Some(*f),
            // Not the one that a constant creation calls.
            Some(Resolved::Constructor(f))
                if matches!(x.kind, ExprKind::Property { .. }) && !called.contains(&e.0) =>
            {
                Some(*f)
            }
            Some(Resolved::ForwardedConstructor { constructor, .. }) => Some(*constructor),
            _ => None,
        };
        out.extend(f.filter(|&f| is_method(ctx, f) && !is_sdk(ctx, f)));
    }
    out
}

fn has_functions(t: &Ty) -> bool {
    match t {
        Ty::Fn { .. } => true,
        Ty::Iface { args, .. } => args.iter().any(has_functions),
        Ty::Record { pos, named, .. } => {
            pos.iter().any(has_functions) || named.iter().any(|n| has_functions(&n.1))
        }
        Ty::FutureOr { arg, .. } => has_functions(arg),
        _ => false,
    }
}

fn has_functions_or_params(t: &Ty) -> bool {
    has_functions(t) || matches!(t, Ty::Param { .. })
}

/// The types of function that a value of type `from` loses as one of type `to`.
fn flow(ctx: &Ctx, from: &Ty, to: &Ty, out: &mut Vec<Ty>) {
    match (from, to) {
        (Ty::Dynamic | Ty::Void | Ty::Never | Ty::Null, _) => {}
        (Ty::Param { id, .. }, to) => {
            if matches!(to, Ty::Param { id: other, .. } if id == other) {
                return;
            }
            let bound = ctx.resolve_param_bound(from);
            if !matches!(bound, Ty::Param { .. }) {
                flow(ctx, &bound, to, out);
            }
        }
        (Ty::FutureOr { arg, .. }, Ty::FutureOr { arg: to, .. }) => flow(ctx, arg, to, out),
        (Ty::FutureOr { arg, .. }, to) => {
            flow(ctx, arg, to, out);
            flow(ctx, arg, &Ty::Dynamic, out);
        }
        (from, Ty::FutureOr { arg, .. }) => {
            if let Ty::Iface { class, args, .. } = from
                && Some(*class) == ctx.future_
            {
                args.iter().for_each(|a| flow(ctx, a, arg, out));
            } else {
                flow(ctx, from, arg, out);
            }
        }
        (
            Ty::Fn {
                ret,
                pos,
                opt,
                named,
                ..
            },
            Ty::Fn {
                ret: ret2,
                pos: pos2,
                opt: opt2,
                named: named2,
                ..
            },
        ) => {
            flow(ctx, ret, ret2, out);
            for (a, b) in pos.iter().chain(opt).zip(pos2.iter().chain(opt2)) {
                flow(ctx, b, a, out);
            }
            for (n, a, _) in named {
                if let Some((_, b, _)) = named2.iter().find(|x| x.0 == *n) {
                    flow(ctx, b, a, out);
                }
            }
        }
        (Ty::Fn { ret, .. }, _) => {
            out.push(from.clone());
            flow(ctx, ret, &Ty::Dynamic, out);
        }
        (
            Ty::Record { pos, named, .. },
            Ty::Record {
                pos: pos2,
                named: named2,
                ..
            },
        ) if pos.len() == pos2.len() && named.len() == named2.len() => {
            for (a, b) in pos.iter().zip(pos2) {
                flow(ctx, a, b, out);
            }
            for (a, b) in named.iter().zip(named2) {
                flow(ctx, &a.1, &b.1, out);
            }
        }
        (Ty::Record { pos, named, .. }, _) => {
            pos.iter().for_each(|a| flow(ctx, a, &Ty::Dynamic, out));
            for n in named {
                flow(ctx, &n.1, &Ty::Dynamic, out);
            }
        }
        (Ty::Iface { class, args, .. }, to) => {
            if let Ty::Iface {
                class: c2,
                args: args2,
                ..
            } = to
                && Some(*c2) != ctx.object
                && let Some(Ty::Iface { args: seen, .. }) = ctx.as_super(from, *c2)
            {
                for (a, b) in seen.iter().zip(args2) {
                    flow(ctx, a, b, out);
                }
                return;
            }
            // The elements of what the SDK stores. The fields of an object of the
            // program are read by name.
            if ctx
                .program
                .library(ctx.program.class(*class).library)
                .is_sdk
            {
                args.iter().for_each(|a| flow(ctx, a, &Ty::Dynamic, out));
                return;
            }
            for &s in ctx.class_supers(*class) {
                if ctx.class_params[s.0 as usize].is_empty()
                    || !ctx.program.library(ctx.program.class(s).library).is_sdk
                {
                    continue;
                }
                if let Some(Ty::Iface { args, .. }) = ctx.as_super(from, s) {
                    args.iter().for_each(|a| flow(ctx, a, &Ty::Dynamic, out));
                }
            }
        }
    }
}

/// Whether a type parameter or an object of JavaScript leaves open what it is.
fn is_open(ctx: &Ctx, t: &Ty) -> bool {
    matches!(t, Ty::Param { .. }) || t.class().is_some_and(|c| is_interop(ctx, c))
}

/// Either may be the other's subtype. A type parameter is any type.
fn related(ctx: &Ctx, a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::Dynamic | Ty::Void, _) | (_, Ty::Dynamic | Ty::Void) => true,
        _ if is_open(ctx, a) || is_open(ctx, b) => true,
        (Ty::Fn { .. }, Ty::Fn { .. }) => may_be(ctx, a, b, true) || may_be(ctx, b, a, true),
        _ if a.mentions_params() || b.mentions_params() => match (a, b) {
            (Ty::Iface { class: x, .. }, Ty::Iface { class: y, .. }) => {
                ctx.is_subclass(*x, *y) || ctx.is_subclass(*y, *x)
            }
            _ => true,
        },
        _ => ctx.is_subtype(a, b) || ctx.is_subtype(b, a),
    }
}

/// A parameter of type `a` may take what one of type `b` takes: at run time a
/// function has the type that it is seen with, and `void Function(int)` is not a
/// `void Function(Object?)`. The type of an instance method has `Object?` for a
/// parameter that some class makes covariant, so there everything `may_be`.
fn takes(ctx: &Ctx, a: &Ty, b: &Ty, method: bool) -> bool {
    if method {
        return related(ctx, &a.non_null(), &b.non_null());
    }
    let top = |t: &Ty| crate::own_sdk::is_top(ctx, t);
    if top(a) || is_open(ctx, a) || is_open(ctx, b) {
        return true;
    }
    !top(b) && related(ctx, a, &b.non_null())
}

/// A function of type `f`, an instance method or not, may be a value of the
/// function type `t`.
fn may_be(ctx: &Ctx, f: &Ty, t: &Ty, method: bool) -> bool {
    let (
        Ty::Fn {
            ret,
            pos,
            opt,
            named,
            ..
        },
        Ty::Fn {
            ret: ret2,
            pos: pos2,
            opt: opt2,
            named: named2,
            ..
        },
    ) = (f, t)
    else {
        return true;
    };
    pos.len() <= pos2.len()
        && pos.len() + opt.len() >= pos2.len() + opt2.len()
        && named2.iter().all(|n| named.iter().any(|m| m.0 == n.0))
        && named
            .iter()
            .all(|n| !n.2 || named2.iter().any(|m| m.0 == n.0))
        && (matches!(**ret2, Ty::Void) || related(ctx, &ret.non_null(), &ret2.non_null()))
        && (pos.iter().chain(opt).zip(pos2.iter().chain(opt2)))
            .all(|(a, b)| takes(ctx, a, b, method))
        && named.iter().all(|n| {
            (named2.iter().find(|m| m.0 == n.0)).is_none_or(|m| takes(ctx, &n.1, &m.1, method))
        })
}
