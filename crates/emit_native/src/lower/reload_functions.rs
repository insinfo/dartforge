//! The functions of the program when an edit changes their signatures (JIT reload).
//!
//! The code of a generation calls a function with the parameters and the result of the text
//! it was compiled from. In a session that gets edits, each signature that a function had
//! is another entry: the first one has the path of the function for a symbol, and the
//! others add a number to it. When the function of the program serves a call of an earlier
//! signature, each generation defines that entry again ([`lower`]): it converts the
//! arguments and the result, and throws a `TypeError` for one that is not of the type that
//! the other side knows. When it does not, the entry stays with the last body it had.
//!
//! A call that leaves arguments out does not know the default values that the function will
//! have. It goes to an entry of its own, for the parameters that it passes and no other
//! ([`LeftOut`]), which each generation defines again with the values of its text. When the
//! function requires one of those left out, the entry throws a `NoSuchMethodError`.

use super::fn_builder::FnBuilder;
use super::reload_variables::{letter_of, type_of};
use super::rti::{CastContext, Recipe};
use crate::context::{Context, escape_str, unescape};
use crate::hir::{Constant, Module, Operand, Terminator, Type};
use dartforge_elements::model::{ClassId, FunctionKind, FunctionRef, UnitId};
use dartforge_frontend::ast::ParameterKind;
use dartforge_types::TypeId;
use dartforge_types::resolve::ParameterTypeData;
use std::collections::HashMap;
use std::fmt::Write;

const LINE: &str = "; df.function ";

/// A function of the program with one of the signatures that it had in the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionEntry {
    /// The stable path of the function, and what the signature adds to it.
    path: String,
    suffix: String,
    /// The number of the signature ([`identity`]).
    identity: i64,
    /// Another signature may take its calls: it has no type parameters and mentions none.
    plain: bool,
    /// It is read, and not called.
    getter: bool,
    /// The register of the receiver, for a function that has one.
    this: Option<Type>,
    /// The external name, for a named one, and the register of each parameter.
    parameters: Vec<(Option<String>, Type)>,
    result: Type,
    /// The recipe of the type of the result; empty when there is nothing to check.
    recipe: String,
}

/// What the symbol of the entry of a call that leaves arguments out adds to the path, before
/// the number of its signature.
const SHAPE: &str = ".0c";

impl FunctionEntry {
    pub(crate) fn path(&self) -> &str {
        &self.path
    }

    /// It takes the calls that leave arguments out ([`LeftOut`]).
    fn of_shape(&self) -> bool {
        self.suffix.starts_with(SHAPE)
    }

    fn symbol(&self) -> String {
        format!("{}{}", self.path, self.suffix)
    }
}

/// The functions written in the IR of a generation.
pub(crate) fn of_ir(ir: &str) -> Vec<FunctionEntry> {
    let register = |text: &str| match text {
        "v" => Some(Type::Void),
        _ => type_of(text),
    };
    ir.lines()
        .filter_map(|l| {
            let mut parts = l.strip_prefix(LINE)?.split(' ');
            let path = parts.next()?.to_string();
            let suffix = parts.next()?.strip_prefix('-')?.to_string();
            let identity = u64::from_str_radix(parts.next()?, 16).ok()? as i64;
            let flags = parts.next()?;
            let this = match parts.next()? {
                "-" => None,
                t => Some(register(t)?),
            };
            let result = register(parts.next()?)?;
            let recipe = unescape(parts.next()?.strip_prefix('-')?)?;
            let parameters = parts
                .map(|p| {
                    let (name, t) = p.split_once(':')?;
                    let name = match name {
                        "" => None,
                        name => Some(unescape(name)?),
                    };
                    Some((name, register(t)?))
                })
                .collect::<Option<Vec<_>>>()?;
            Some(FunctionEntry {
                path,
                suffix,
                identity,
                plain: flags.contains('p'),
                getter: flags.contains('g'),
                this,
                parameters,
                result,
                recipe,
            })
        })
        .collect()
}

/// Writes `entries` into the IR `out`, for the next generation ([`of_ir`]).
pub(crate) fn write(out: &mut String, entries: &[FunctionEntry]) {
    let register = |t: Type| match t {
        Type::Void => "v",
        t => letter_of(t).unwrap_or("r"),
    };
    for e in entries {
        write!(
            out,
            "{LINE}{} -{} {:x} -{}{} {} {} -{}",
            e.path,
            e.suffix,
            e.identity,
            if e.plain { "p" } else { "" },
            if e.getter { "g" } else { "" },
            e.this.map_or("-", register),
            register(e.result),
            escape_str(&e.recipe)
        )
        .unwrap();
        for (name, t) in &e.parameters {
            let name = name.as_deref().map(escape_str).unwrap_or_default();
            write!(out, " {name}:{}", register(*t)).unwrap();
        }
        writeln!(out).unwrap();
    }
}

/// The function `fid` is one of the program that code calls by its symbol.
fn has_entry(ctx: &Context, fid: usize) -> bool {
    let f = &ctx.program.functions[fid];
    !f.external
        && !f.abstract_
        && ctx.entry_main != Some(fid)
        && (f.node != FunctionRef::None || f.kind == FunctionKind::SyntheticConstructor)
        && super::value_keys::of_program(ctx, f.library)
}

/// The parameters of `fid`.
fn parameters<'c>(ctx: &Context<'c>, fid: usize) -> &'c [ParameterTypeData] {
    let data = ctx.outline.functions.get(fid);
    data.map_or(&[][..], |d| &d.parameters[..])
}

/// The type of the receiver of `fid`, a member of an extension.
fn extended(ctx: &Context, fid: usize) -> Option<TypeId> {
    let f = &ctx.program.functions[fid];
    let e = f.extension.filter(|_| !f.static_)?;
    Some(ctx.outline.extensions.get(e.0 as usize)?.on)
}

/// `fid` is a member of an object of this class, or a constructor that fills one.
fn receiver(ctx: &Context, fid: usize) -> Option<ClassId> {
    let f = &ctx.program.functions[fid];
    let constructor = super::generative_constructor(ctx, fid);
    let member = !f.static_ && !matches!(f.node, FunctionRef::Constructor { .. });
    f.class.filter(|_| constructor || member)
}

/// The parameters of `fid` whose arguments a call passes, in the order of the entry: that
/// of the declaration.
fn all_passed(ctx: &Context, fid: usize) -> Vec<usize> {
    (0..parameters(ctx, fid).len()).collect()
}

/// A number for the signature of `fid`, as the callers that pass the parameters `passed`
/// see it: the kind, the receiver, these parameters with their types, and the type of the
/// result.
fn identity(ctx: &Context, fid: usize, passed: &[usize]) -> i64 {
    let f = &ctx.program.functions[fid];
    let text = |ty| ctx.type_identity_text(ty);
    let mut all = format!("{:?} {} {}", f.kind, f.static_, f.factory);
    let member = !f.static_ || matches!(f.node, FunctionRef::Constructor { .. });
    let of_type = f.class.filter(|_| member).and_then(|c| ctx.te.this.get(&c));
    if let Some(on) = extended(ctx, fid).or(of_type.copied()) {
        write!(all, " on {}", text(on)).unwrap();
    }
    if let Some(data) = ctx.outline.functions.get(fid) {
        write!(all, " {}", data.type_params.len()).unwrap();
        for p in passed.iter().map(|&i| &data.parameters[i]) {
            let name = (p.external_name)
                .filter(|_| p.kind == ParameterKind::Named)
                .map_or("", |n| ctx.symbol_name(n));
            write!(all, " {name}:{}", text(p.ty)).unwrap();
        }
        write!(all, " {}", text(data.return_type)).unwrap();
    }
    super::closures::hash_name(&all)
}

/// A call of `fid` needs no type argument, and none of its types mentions one.
fn plain(ctx: &Context, fid: usize) -> bool {
    let f = &ctx.program.functions[fid];
    let Some(data) = ctx.outline.functions.get(fid) else {
        return false;
    };
    let class = f.class.filter(|&c| f.factory || ctx.is_extension_type(c));
    let class_arguments = class.is_some_and(|c| {
        ctx.is_extension_type(c)
            || (ctx.outline.classes.get(c.0 as usize)).is_none_or(|d| !d.type_params.is_empty())
    });
    let extension = f.extension.filter(|_| !f.static_).is_some_and(|e| {
        ctx.program.extension(e).name.is_none()
            || !ctx.outline.extensions[e.0 as usize].type_params.is_empty()
    });
    let closed = |ty| super::typed_entry::closed(ctx, ty);
    !class_arguments
        && !extension
        && data.type_params.is_empty()
        && data.parameters.iter().all(|p| closed(p.ty))
        && extended(ctx, fid).is_none_or(closed)
        && (super::generative_constructor(ctx, fid) || closed(data.return_type))
}

/// What the signature of each function of the program adds to its path, for those that had
/// another one before in the session. It has a number first, as no name of Dart.
pub(crate) fn suffixes(ctx: &Context) -> HashMap<usize, String> {
    let mut all = HashMap::new();
    for fid in 0..ctx.program.functions.len() {
        if !has_entry(ctx, fid) {
            continue;
        }
        let path = super::function_path(ctx, fid);
        let had = ctx.previous_functions_of(&path);
        let mut had = had.filter(|e| !e.of_shape()).peekable();
        if had.peek().is_none() {
            continue;
        }
        let now = identity(ctx, fid, &all_passed(ctx, fid));
        let suffix = match had.find(|e| e.identity == now) {
            Some(e) => e.suffix.clone(),
            None => format!(".0s{now:x}"),
        };
        if !suffix.is_empty() {
            all.insert(fid, suffix);
        }
    }
    all
}

/// The position among the parameters of `fid` of each one of `old`, when the function takes
/// all of them.
fn positions(ctx: &Context, fid: usize, old: &FunctionEntry) -> Option<Vec<usize>> {
    let now = parameters(ctx, fid);
    let mut positional = (0..now.len()).filter(|&i| now[i].kind != ParameterKind::Named);
    let mut found = Vec::with_capacity(old.parameters.len());
    for (name, _) in &old.parameters {
        found.push(match name {
            None => positional.next()?,
            Some(name) => now.iter().position(|p| {
                p.kind == ParameterKind::Named
                    && (p.external_name).is_some_and(|n| ctx.symbol_name(n) == name)
            })?,
        });
    }
    Some(found)
}

/// The function `fid` requires a parameter that is not in `passed`.
fn lacks(ctx: &Context, fid: usize, passed: &[usize]) -> bool {
    let mut now = parameters(ctx, fid).iter().enumerate();
    now.any(|(i, p)| p.required && !passed.contains(&i))
}

/// The earlier signatures of `fid`, with the parameters that their calls pass, when the
/// function takes all of them. It may still require others ([`lacks`]).
fn earlier<'c>(ctx: &'c Context, fid: usize) -> Vec<(&'c FunctionEntry, Vec<usize>)> {
    if ctx.previous_functions.is_empty() || !has_entry(ctx, fid) {
        return Vec::new();
    }
    let path = super::function_path(ctx, fid);
    let now = identity(ctx, fid, &all_passed(ctx, fid));
    let has_this = receiver(ctx, fid).is_some() || extended(ctx, fid).is_some();
    let constructor = super::generative_constructor(ctx, fid);
    let getter = ctx.program.functions[fid].kind == FunctionKind::Getter;
    ctx.previous_functions_of(&path)
        .filter(|e| e.of_shape() || e.identity != now)
        .filter(|e| e.this.is_some() == has_this && e.getter == getter)
        .filter(|e| !constructor || e.result == Type::Void)
        .filter_map(|e| Some((e, positions(ctx, fid, e)?)))
        .collect()
}

/// The earlier signatures whose calls the function `fid` takes, in this generation, with
/// the parameters that they pass.
fn served<'c>(ctx: &'c Context, fid: usize) -> Vec<(&'c FunctionEntry, Vec<usize>)> {
    let mut all = earlier(ctx, fid);
    let plain = !all.is_empty() && plain(ctx, fid);
    all.retain(|(e, passed)| {
        !lacks(ctx, fid, passed) && ((plain && e.plain) || e.identity == identity(ctx, fid, passed))
    });
    all
}

/// The entries of the calls that leave out an argument that `fid` requires now. A
/// constructor has none: the object is not made (`lower/reload_objects.rs`).
fn refused<'c>(ctx: &'c Context, fid: usize) -> Vec<&'c FunctionEntry> {
    if super::generative_constructor(ctx, fid) {
        return Vec::new();
    }
    let all = earlier(ctx, fid).into_iter();
    all.filter(|(e, passed)| e.of_shape() && lacks(ctx, fid, passed))
        .map(|(e, _)| e)
        .collect()
}

/// The symbols of the constructor `fid` that run its body of this generation: its own,
/// those of the earlier signatures that it serves, and `shapes`, those of the calls of this
/// generation that leave arguments out ([`function_shapes`]).
pub(super) fn constructor_symbols(ctx: &Context, fid: usize, shapes: &[String]) -> Vec<String> {
    let earlier = served(ctx, fid).into_iter().map(|(e, _)| e.symbol());
    std::iter::once(super::symbol_of(ctx, fid))
        .chain(earlier)
        .chain(shapes.iter().cloned())
        .collect()
}

/// The entries of the calls that leave arguments out, by function. After [`lower`].
pub(super) fn function_shapes(ctx: &Context) -> HashMap<usize, Vec<String>> {
    let mut all: HashMap<usize, Vec<String>> = HashMap::new();
    for (symbol, (fid, _)) in shapes(ctx).iter() {
        all.entry(*fid).or_default().push(symbol.clone());
    }
    all
}

/// The entries of the calls of this generation that leave arguments out.
fn shapes<'c>(
    ctx: &'c Context,
) -> std::sync::MutexGuard<'c, std::collections::BTreeMap<String, (usize, Vec<usize>)>> {
    ctx.call_shapes.lock().unwrap_or_else(|e| e.into_inner())
}

/// A call of the program function `fid` that leaves arguments out.
pub(crate) struct LeftOut {
    fid: usize,
    /// All the arguments, with the default values of this generation.
    args: Vec<Operand>,
    /// The parameters that the call passes: the positional ones and then the named ones by
    /// name, so that the order of the declaration is not in the signature.
    passed: Vec<usize>,
}

impl LeftOut {
    /// The entry of the call, which the generation has to define.
    pub(super) fn symbol(&self, ctx: &Context) -> String {
        let path = super::function_path(ctx, self.fid);
        let symbol = format!("{path}{}", shape_suffix(ctx, self.fid, &self.passed));
        shapes(ctx)
            .entry(symbol.clone())
            .or_insert_with(|| (self.fid, self.passed.clone()));
        symbol
    }

    /// Of `args`, those of a call of the function, the ones that the entry takes.
    pub(super) fn passed_of(&self, args: Vec<Operand>) -> Vec<Operand> {
        let passed = self.passed.iter().map(|&i| &args[i]);
        // The type arguments of a class, which a factory takes after its parameters.
        passed.chain(&args[self.args.len()..]).cloned().collect()
    }
}

fn shape_suffix(ctx: &Context, fid: usize, passed: &[usize]) -> String {
    format!("{SHAPE}{:x}", identity(ctx, fid, passed))
}

/// The functions of the program for the next generation, and the entries of the signatures
/// that they had in the earlier ones.
pub(super) fn lower(ctx: &Context, module: &mut Module) {
    if !ctx.open_text {
        return;
    }
    let mut written = std::collections::HashSet::new();
    let mut defined = std::collections::HashSet::new();
    for fid in 0..ctx.program.functions.len() {
        if !has_entry(ctx, fid) {
            continue;
        }
        let Some(unit) = unit_of(ctx, fid) else {
            continue;
        };
        let path = super::function_path(ctx, fid);
        let symbol = super::symbol_of(ctx, fid);
        let suffix = symbol.strip_prefix(&path).unwrap_or_default().to_string();
        if !written.insert(symbol) {
            continue;
        }
        let entry = entry(ctx, unit, fid, &all_passed(ctx, fid), suffix);
        module.function_entries.push(entry);
        for (old, positions) in served(ctx, fid) {
            defined.insert(old.symbol());
            adapter(ctx, module, unit, fid, old, &positions);
        }
        for old in refused(ctx, fid) {
            refusal(ctx, module, unit, fid, old);
        }
    }
    // A default value may be an object whose constructor has default values too.
    loop {
        let used: Vec<(String, usize, Vec<usize>)> = (shapes(ctx).iter())
            .filter(|(symbol, _)| !written.contains(*symbol))
            .map(|(symbol, (fid, passed))| (symbol.clone(), *fid, passed.clone()))
            .collect();
        if used.is_empty() {
            break;
        }
        for (symbol, fid, passed) in used {
            let unit = unit_of(ctx, fid).expect("the function has an entry");
            let suffix = shape_suffix(ctx, fid, &passed);
            let entry = entry(ctx, unit, fid, &passed, suffix);
            if defined.insert(symbol.clone()) {
                adapter(ctx, module, unit, fid, &entry, &passed);
            }
            module.function_entries.push(entry);
            written.insert(symbol);
        }
    }
    for e in &ctx.previous_functions {
        if written.insert(e.symbol()) {
            module.function_entries.push(e.clone());
        }
    }
}

/// The entry of `fid` for the calls that pass the parameters `passed`.
fn entry(
    ctx: &Context,
    unit: UnitId,
    fid: usize,
    passed: &[usize],
    suffix: String,
) -> FunctionEntry {
    let b = FnBuilder::new(ctx, unit, String::new(), String::new(), Type::Void);
    let this = match b.static_this_repr(fid) {
        Some(extended) => Some(extended),
        None => receiver(ctx, fid).map(|_| Type::Ref),
    };
    let named = |p: &ParameterTypeData| {
        (p.external_name)
            .filter(|_| p.kind == ParameterKind::Named)
            .map(|n| ctx.symbol_name(n).to_string())
    };
    let plain = plain(ctx, fid);
    let result = ctx.outline.functions.get(fid).map(|d| d.return_type);
    let checked = result.filter(|&t| {
        plain && !super::generative_constructor(ctx, fid) && !super::typed_entry::is_top(ctx, t)
    });
    let all = parameters(ctx, fid);
    FunctionEntry {
        path: super::function_path(ctx, fid),
        suffix,
        identity: identity(ctx, fid, passed),
        plain,
        getter: ctx.program.functions[fid].kind == FunctionKind::Getter,
        this,
        parameters: (passed.iter().map(|&i| &all[i]))
            .map(|p| (named(p), b.repr(p.ty)))
            .collect(),
        result: b.return_repr(fid),
        recipe: checked.map_or_else(String::new, |t| b.type_recipe(t).text),
    }
}

/// The unit that declares `fid`.
fn unit_of(ctx: &Context, fid: usize) -> Option<UnitId> {
    let f = &ctx.program.functions[fid];
    match f.node {
        FunctionRef::Function { unit, .. } | FunctionRef::Constructor { unit, .. } => Some(unit),
        FunctionRef::None => super::sdk_source::unit_of(ctx, f.class?),
    }
}

/// The start of the entry `old` of the function `fid`: its receiver, its arguments, and the
/// type arguments of the call, which are those of the class when the flag says so.
struct Start<'a, 'c> {
    b: FnBuilder<'a, 'c>,
    this: Option<Operand>,
    values: Vec<Operand>,
    tuple: Option<(Operand, bool)>,
}

fn start<'a, 'c>(
    ctx: &'c Context<'a>,
    unit: UnitId,
    fid: usize,
    old: &FunctionEntry,
) -> Start<'a, 'c> {
    let f = &ctx.program.functions[fid];
    let symbol = old.symbol();
    let name = ctx.symbol_name(f.name).to_string();
    let mut b = FnBuilder::new(ctx, unit, symbol.clone(), name, old.result);
    // The function of the text has its own frame.
    b.stack_trace.marks |= crate::hir::stack_trace_marks::HIDDEN;
    if ctx.arc_memory && old.result == Type::Ref {
        b.dart_ref_returns.insert(symbol);
    }
    let this = (old.this).map(|t| Operand::Val(b.add_param_dart("this".to_string(), t)));
    let values: Vec<Operand> = (old.parameters.iter())
        .map(|(_, t)| Operand::Val(b.add_param_dart("arg".to_string(), *t)))
        .collect();
    let of_class = f.class.is_some_and(|c| {
        matches!(f.node, FunctionRef::Constructor { .. })
            && (f.factory || ctx.is_extension_type(c))
            && b.generic_class(c)
    });
    let tuple = (b.generic_function(fid) || of_class).then(|| {
        (
            Operand::Val(b.add_param_rti("$types".to_string())),
            of_class,
        )
    });
    Start {
        b,
        this,
        values,
        tuple,
    }
}

/// The entry `old` of the function `fid`, which requires an argument that the calls of `old`
/// leave out.
fn refusal(ctx: &Context, module: &mut Module, unit: UnitId, fid: usize, old: &FunctionEntry) {
    let Start { mut b, .. } = start(ctx, unit, fid, old);
    let name = ctx.symbol_name(ctx.program.functions[fid].name);
    b.throw_nsm(name);
    let value = b.default_return_operand_opt();
    b.terminate(Terminator::Return(value));
    b.finish(module);
}

/// The entry `old` over the function `fid`, whose parameters `positions` are those of `old`
/// and whose other ones take their default values.
fn adapter(
    ctx: &Context,
    module: &mut Module,
    unit: UnitId,
    fid: usize,
    old: &FunctionEntry,
    positions: &[usize],
) {
    // The same types on both sides, which may mention type parameters.
    let same = old.identity == identity(ctx, fid, positions);
    let Start {
        mut b,
        this,
        values,
        tuple,
    } = start(ctx, unit, fid, old);
    b.gives_defaults = true;
    let this = match (this, extended(ctx, fid)) {
        (Some(v), Some(on)) if !same => {
            let v = b.checked_argument(v, on);
            let repr = b.repr(on);
            Some(b.coerce(v, repr))
        }
        (this, _) => this,
    };
    let now = parameters(ctx, fid);
    let mut evaluated = Vec::with_capacity(values.len());
    for (value, &i) in values.into_iter().zip(positions) {
        let p = &now[i];
        let name = p.external_name.filter(|_| p.kind == ParameterKind::Named);
        let value = if same {
            value
        } else {
            b.checked_argument(value, p.ty)
        };
        evaluated.push((name, value));
    }
    let mut args = b.match_args(fid, &evaluated);
    match tuple {
        Some((types, true)) => args.push(types),
        t => b.armed_tuple = t.map(|(types, _)| types),
    }
    let value = b.call_direct(fid, this, args);
    if !b.is_terminated() {
        let value = if old.result == Type::Void {
            None
        } else if same {
            Some(b.coerce(value, old.result))
        } else {
            let value = b.coerce(value, Type::Ref);
            if !old.recipe.is_empty() {
                let ty = b.recipe_rti(&Recipe {
                    text: old.recipe.clone(),
                    variables: false,
                });
                b.cast_rti_in(value.clone(), ty, CastContext::Implicit);
            }
            Some(b.coerce(value, old.result))
        };
        b.terminate(Terminator::Return(value));
    }
    b.finish(module);
}

impl FnBuilder<'_, '_> {
    /// The call of `fid` with the arguments `args` passes only the parameters `passed`, and
    /// the others have default values: the next [`Self::call_direct`] leaves them out.
    pub(super) fn leave_out(&mut self, fid: usize, mut passed: Vec<usize>, args: &[Operand]) {
        self.left_out = None;
        if !self.ctx.open_text
            || self.gives_defaults
            || passed.len() == args.len()
            || !has_entry(self.ctx, fid)
            || unit_of(self.ctx, fid).is_none()
        {
            return;
        }
        let all = parameters(self.ctx, fid);
        passed.sort_by_key(|&i| {
            let named = all[i].external_name;
            let named = named.filter(|_| all[i].kind == ParameterKind::Named);
            (named.map(|n| self.ctx.symbol_name(n)), i)
        });
        self.left_out = Some(LeftOut {
            fid,
            args: args.to_vec(),
            passed,
        });
    }

    /// `left_out` is the call of `fid` with `args`. A member with a copy for each class that
    /// applies its mixin has no entry of this kind.
    pub(super) fn is_call_of(&self, left_out: &LeftOut, fid: usize, args: &[Operand]) -> bool {
        left_out.fid == fid
            && args.starts_with(&left_out.args)
            && self.application_of.is_none_or(|(f, _)| f != fid)
    }

    /// `value`, which code of an earlier generation passes, for a parameter of type `ty`.
    fn checked_argument(&mut self, value: Operand, ty: TypeId) -> Operand {
        let value = self.coerce(value, Type::Ref);
        if !super::typed_entry::is_top(self.ctx, ty) {
            let recipe = self.type_recipe(ty);
            let rti = self.recipe_rti(&recipe);
            self.cast_rti_in(value.clone(), rti, CastContext::Implicit);
        }
        value
    }
}

/// The number of a symbol, for the code that says which function it calls next.
pub(super) fn symbol_number(symbol: &str) -> Operand {
    Operand::Constant(Constant::Int(super::closures::hash_name(symbol)))
}
