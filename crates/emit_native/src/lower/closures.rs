//! Closures (P1): function expressions, local functions, tear-offs and the call
//! of a function value.
//!
//! **Uniform convention** (that of `dartdevc`/the VM for dynamic calls: a
//! vector of arguments and an *arguments descriptor*): every function value is
//! called through an **entry** `i64 @<body>$ent(i64 closure, ptr args, ptr
//! desc)`. `args` has the arguments (`Ref`), the positional ones first and the
//! named ones after, in the order of the descriptor; `desc` is
//! `[n_positional, n_named, hash(name)…]` with the names sorted. The
//! entry checks the arity against the signature of the function
//! (`dartforge_args_match`, which returns 0 when it does not match — then it throws
//! `NoSuchMethodError`, like the VM), fills in the defaults of the missing optional
//! ones and calls the **body** with the parameters in declaration order.
//!
//! The body of a closure is `i64 @<symbol>(i64 env, i64 p0, …)`, with all
//! the parameters and the return `Ref` (the uniform convention; the body is inferred
//! by `crates/types`, and [`FnBuilder::resolve_by_name`] covers a name without a
//! stored resolution). The environment keeps `this`, when the body uses it
//! ([`capture::Free::receiver`]), and the free variables — the cell handle of those that
//! live in one (`capture.rs`), or a copy of the value.
//!
//! The closure is `AllocClosure { code, env }`; the code is the address of the
//! uniform entry (`ptrtoint`, in the emitter), valid between the SDK module and
//! the program's. The tear-off of a top-level or
//! static function is canonical (`TearOff`: always the same handle, `identical(f, f)`);
//! that of an instance method is a new closure with the receiver in the environment, and
//! its entry calls the member with the dispatch of the receiver.

use super::capture::{self, Root};
use super::fn_builder::FnBuilder;
use super::locals::Mode;
use super::members::Evaluated;
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_elements::model::UnitId;
use dartforge_frontend::ast::{
    self, AsyncModifier, ExprId, FunctionBody, FunctionId, ParameterKind,
};
use dartforge_intern::SymbolId;
use dartforge_types::table::TypeId;

/// Stable hash of the name of a named argument (64-bit FNV-1a over the
/// UTF-8): the same in any module, which the descriptor needs so that a
/// separately compiled library can call another.
pub fn hash_name(name: &str) -> i64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in name.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h as i64
}

/// Where the default value of a missing optional parameter comes from.
#[derive(Clone, Copy)]
pub enum DefaultValue {
    /// No default: null.
    Absent,
    /// The expression written in the declaration of the closure.
    Expr(UnitId, ExprId),
    /// The default of parameter `i` of the function `fid` (including that of `super.x`).
    OfFunction(usize, usize),
}

/// A parameter as the uniform entry sees it.
#[derive(Clone)]
pub struct EntryParam {
    pub name: Option<String>,
    pub kind: ParameterKind,
    pub required: bool,
    pub pattern: DefaultValue,
}

/// `symbol` is the code of a closure without a name (`…$clo<k>…`) or of a local function
/// that is called directly (`…$d<8 digits>`, `direct_functions.rs`). A `$` of a name of
/// the program is never one of these: it is written as `$24` ([`crate::context::escape_str`]).
pub(super) fn part_of_a_function(symbol: &str) -> bool {
    let direct = symbol
        .rsplit_once("$d")
        .is_some_and(|(_, hash)| hash.len() == 8 && hash.bytes().all(|b| b.is_ascii_hexdigit()));
    direct || symbol.contains("$clo")
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// Whether the last value of the context of a closure is a number as it is, which could be
    /// one of the words for the copy of a message ([`dartforge_runtime::layout::scopes_word`]).
    /// `receiver`: the position of the receiver among `captures`.
    fn ends_with_a_number(
        &self,
        captures: &[(SymbolId, super::locals::Local)],
        receiver: Option<usize>,
    ) -> bool {
        self.type_tuple.is_none()
            && receiver != Some(captures.len())
            && captures.last().is_some_and(|(_, l)| {
                matches!(l.ty, Type::I64 | Type::F64)
                    && !matches!(l.mode, Mode::Cell(_) | Mode::Environment { cell: true, .. })
            })
    }

    /// The scopes around the functions nested in `root` ([`Self::scopes_word`]), if they are not
    /// known from the function around it.
    pub(super) fn note_scopes(&mut self, unit: UnitId, ast: &ast::Ast, root: &Root) {
        if !self.ctx.sends_messages {
            return;
        }
        for (function, levels) in capture::scopes_around(self.ctx, unit, ast, root, self.level) {
            let key = (unit, function);
            if !self.scopes_around.contains_key(&key) {
                std::rc::Rc::make_mut(&mut self.scopes_around).insert(key, levels);
            }
        }
    }

    /// The word that tells the copy of a message in which turn each variable of the context of
    /// the closure `fid` is found ([`dartforge_runtime::layout::scopes_word`]). `receiver`: the
    /// position of the receiver among `captures`.
    fn scopes_word(
        &self,
        fid: FunctionId,
        captures: &[(SymbolId, super::locals::Local)],
        receiver: Option<usize>,
    ) -> Option<i64> {
        if !self.ctx.sends_messages {
            return None;
        }
        let mut levels: Vec<u32> = captures.iter().map(|(_, l)| l.level).collect();
        if let Some(at) = receiver {
            levels.insert(at, 0);
        }
        if levels.is_empty() && self.type_tuple.is_some() {
            return Some(dartforge_runtime::layout::NO_VARIABLE);
        }
        let around = self.scopes_around.get(&(self.unit_id, fid));
        let between = |outer: u32, inner: u32| {
            around.map_or(0, |all| {
                all.iter().filter(|&&l| outer < l && l < inner).count()
            })
        };
        let mut inner = None;
        let turns: Vec<usize> = (levels.into_iter())
            .map(|level| match inner.replace(level) {
                Some(last) if last == level => 0,
                Some(last) => 1 + between(level, last),
                None => between(level, u32::MAX),
            })
            .collect();
        dartforge_runtime::layout::scopes_word(&turns).or_else(|| {
            (self.ends_with_a_number(captures, receiver))
                .then_some(dartforge_runtime::layout::ONE_TURN)
        })
    }

    /// Pre-pass of the cells (before declaring the parameters).
    /// With the direct local functions (`direct_functions.rs`), except in an
    /// `async`/generator body (`without_directs`).
    pub fn prepare_captures(&mut self, ast: &ast::Ast, root: Root) {
        // The outer `late`s visible here (captures already bound): a function
        // that reads them cannot be direct (the initialization mark does not go
        // through the parameter).
        let outside_lates: std::collections::HashSet<SymbolId> = self
            .scopes
            .iter()
            .flat_map(|e| e.iter())
            .filter(|(_, l)| l.late.is_some())
            .map(|(s, _)| *s)
            .collect();
        // One walk over the outermost function finds those of all.
        if self.scopes_around.is_empty() {
            self.note_scopes(self.unit_id, ast, &root);
        }
        let c = capture::analyze_with(
            self.ctx,
            self.unit_id,
            ast,
            root,
            !self.without_directs,
            &outside_lates,
        );
        self.cells = c.cells;
        self.assigned = c.assigned;
        self.allowed_directs = c.directs;
    }

    /// Name of the body of a closure inside this function: `$clo<k>` for the
    /// anonymous ones (k counts only the anonymous ones, in text order) and `$<name>` for
    /// the local functions (with `$<k>` if the name repeats).
    fn closure_name(&mut self, name: Option<SymbolId>) -> String {
        match name {
            None => {
                let k = self.n_closures;
                self.n_closures += 1;
                format!("{}$clo{k}", self.func.symbol)
            }
            Some(s) => {
                let base = format!(
                    "{}${}",
                    self.func.symbol,
                    crate::hir::local_name_part(self.ctx.symbol_name(s))
                );
                let mut name = base.clone();
                let mut k = 1;
                while !self.local_names.insert(name.clone()) {
                    name = format!("{base}${k}");
                    k += 1;
                }
                name
            }
        }
    }

    /// The parameters of a function expression, for the uniform entry.
    fn closure_params(&self, f: &ast::Function) -> Vec<EntryParam> {
        let unit = self.unit_id;
        f.parameters
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(|p| EntryParam {
                name: p.name.map(|n| self.ctx.symbol_name(n.sym).to_string()),
                kind: p.kind,
                required: p.kind == ParameterKind::Required || p.required,
                pattern: p
                    .default_value
                    .map_or(DefaultValue::Absent, |e| DefaultValue::Expr(unit, e)),
            })
            .collect()
    }

    /// The typed ABI of a function type: the representations of the positional ones
    /// and of the return (`void` comes back as `Ref`, the null), and their code. Only
    /// for types without type, optional or named parameters, up to 12
    /// positional ones.
    pub(super) fn type_abi(&self, t: TypeId) -> Option<(Vec<Type>, Type, i64)> {
        let dartforge_types::table::Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            nullable: false,
        } = self.ctx.table.get(t)
        else {
            return None;
        };
        if !type_params.is_empty()
            || !optional.is_empty()
            || !named.is_empty()
            || positional.len() > 12
        {
            return None;
        }
        let repr = |t: TypeId| match self.ctx.to_hir_type(t) {
            r @ (Type::I64 | Type::F64 | Type::I1) => r,
            _ => Type::Ref,
        };
        let params: Vec<Type> = positional.iter().map(|&p| repr(p)).collect();
        let ret = repr(*ret);
        let digit = |t: Type| match t {
            Type::I64 => 2,
            Type::F64 => 3,
            Type::I1 => 4,
            _ => 1,
        };
        let mut abi: i64 = 1;
        for &t in params.iter().chain(std::iter::once(&ret)) {
            abi = abi * 5 + digit(t);
        }
        Some((params, ret, abi))
    }

    /// The typed ABI of a synchronous closure with only required positional ones,
    /// by its static type (that of the context, already inferred).
    fn closure_abi(
        &self,
        f: &ast::Function,
        typ: Option<TypeId>,
    ) -> Option<(Vec<Type>, Type, i64)> {
        let params = f.parameters.as_deref().unwrap_or(&[]);
        if f.modifier != AsyncModifier::None
            || !f.type_params.is_empty()
            || params.iter().any(|p| p.kind != ParameterKind::Required)
        {
            return None;
        }
        let abi = self.type_abi(typ?)?;
        (abi.0.len() == params.len()).then_some(abi)
    }

    /// What the code of the local function `fid`, of type `typ`, takes for granted about
    /// the values that reach it: the types of the captures (and those that tests around
    /// the function gave to them and to properties), of `this` in an extension, of the
    /// parameters and of the result. It enters the name of the code, because a closure
    /// that lives through a reload holds values of the old types, and an old caller
    /// passes them. Empty in a program that cannot be reloaded.
    ///
    /// Two types of the same representation are not the same here: the code reads the
    /// fields of a class without looking at the class of the object.
    pub(super) fn types_taken_for_granted<'l>(
        &self,
        fid: FunctionId,
        typ: Option<TypeId>,
        captures: impl Iterator<Item = (SymbolId, &'l super::locals::Local)>,
    ) -> String {
        if !self.ctx.reloadable {
            return String::new();
        }
        // Every type parameter in scope, used in a type here or not: the code may test
        // a value of any type against one and then use it as its bound.
        let of_class = (self.enclosing_class)
            .and_then(|c| self.ctx.outline.classes.get(c.0 as usize))
            .map(|class| &class.type_params[..])
            .unwrap_or_default();
        let of_closures = self.local_params.iter().map(|&(_, p, _)| p);
        let mut parameters: Option<Vec<_>> = Some(
            (of_class.iter().chain(&self.function_type_params).copied())
                .chain(of_closures)
                .collect(),
        );
        let mut text_of = |t: TypeId| {
            self.type_text(t, &mut parameters)
                .expect("with a list of parameters, every type has a text")
        };
        let mut text = String::new();
        let mut names = std::collections::HashSet::new();
        for (sym, local) in captures {
            names.insert(sym);
            let late = match &local.late {
                Some(late) if late.final_ => "late final ",
                Some(_) => "late ",
                None => "",
            };
            let ty = local.static_type.map(&mut text_of).unwrap_or_default();
            text.push_str(&format!("{late}{}:{ty};", self.ctx.symbol_name(sym)));
        }
        let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
        if let Some(known) = unit.entry_promotions.get(&fid) {
            let locals = known.locals.iter().filter(|(sym, _)| names.contains(sym));
            let mut promoted: Vec<String> = (locals.chain(&known.properties))
                .map(|&(sym, t)| format!("{} is {};", self.ctx.symbol_name(sym), text_of(t)))
                .collect();
            promoted.sort();
            text.extend(promoted);
        }
        if let Some(this) = self.implicit_receiver() {
            text.push_str(&format!("this:{};", text_of(this)));
        }
        if let Some(typ) = typ {
            text.push_str(&format!("{};", text_of(typ)));
        }
        // The type arguments come by position. A bound may name other parameters, which
        // join the list.
        let mut bounds = Vec::new();
        while let Some(&p) = parameters.as_ref().and_then(|list| list.get(bounds.len())) {
            let (name, bound) = match self.ctx.table.get_param(p) {
                Some(data) => (
                    self.ctx.symbol_name(data.name),
                    self.type_text(data.bound, &mut parameters),
                ),
                None => ("", None),
            };
            let place = self.place_of_type_parameter(p);
            bounds.push(format!("{place} {name}:{};", bound.unwrap_or_default()));
        }
        bounds.sort();
        text.extend(bounds);
        text
    }

    /// A variable of the static type `t` can hold null.
    fn may_hold_null(&self, t: Option<TypeId>) -> bool {
        use dartforge_types::table::Type as T;
        !t.is_some_and(|t| {
            matches!(
                self.ctx.table.get(self.ctx.erase(t)),
                T::Interface {
                    nullable: false,
                    ..
                } | T::Function {
                    nullable: false,
                    ..
                } | T::Record {
                    nullable: false,
                    ..
                }
            )
        })
    }

    /// `(params) => e`, `(params) { … }` or the value of a local function.
    /// `ty`: the static type of the closure expression (the context one), from
    /// which the value type of an `async`/generator body comes.
    pub fn lower_closure(
        &mut self,
        ast: &ast::Ast,
        fid: FunctionId,
        span: Span,
        typ: Option<TypeId>,
    ) -> Operand {
        let name = self.closure_name(ast.function(fid).name.map(|n| n.sym));
        // `None`: the body reads the receiver where `capture.rs` saw no use, and the second
        // time the closure holds it. The name of the code says what the closure holds, so
        // what it does not hold has to be known before.
        (self.lower_closure_named(ast, fid, span, typ, &name))
            .or_else(|| self.lower_closure_named(ast, fid, span, typ, &name))
            .expect("a closure that holds the receiver")
    }

    fn lower_closure_named(
        &mut self,
        ast: &ast::Ast,
        fid: FunctionId,
        span: Span,
        typ: Option<TypeId>,
        name: &str,
    ) -> Option<Operand> {
        let f = ast.function(fid);
        let class_params = self.class_type_params();
        let free = capture::free_set(self.ctx, self.unit_id, ast, fid, class_params);
        // Free variables that are locals visible here.
        let mut captures: Vec<(SymbolId, super::locals::Local)> = (free.names.into_iter())
            .filter_map(|s| self.lookup_local(s).map(|l| (s, l)))
            .collect();
        // A captured `late` local with an initializer: the closure may run the
        // initializer, so it also captures what the initializer reads, which has no name in
        // the body.
        let named = captures.len();
        super::locals::add_late_dependencies(&mut captures);
        // The scopes from the inside out, and the variables of each in the order of their
        // declarations, not of their uses: a program sees it in the copy of a message, in the
        // order of the `hashCode` calls and in what a refusal names.
        let mut captures: Vec<_> = captures.into_iter().enumerate().collect();
        captures.sort_by_key(|(_, (_, l))| (std::cmp::Reverse(l.level), l.declared));
        let (found, captures): (Vec<usize>, Vec<_>) = captures.into_iter().unzip();
        let with_this = self.this_param.is_some()
            && (free.receiver
                || self.receiver_readers.contains(&fid)
                || typ.is_some_and(|t| {
                    super::typed_entry::mentions_params(self.ctx, t, class_params)
                })
                || captures.iter().any(|(_, l)| {
                    let init = l.late.as_ref().and_then(|l| l.initializer.as_ref());
                    init.is_some_and(|i| i.receiver)
                }));
        let absent = self.this_param.is_some() && !with_this;
        let base = usize::from(with_this);
        // The receiver is the first variable of the outermost scope.
        let this_at = captures.iter().take_while(|(_, l)| l.level > 0).count();
        let place = |i: usize| i + usize::from(with_this && i >= this_at);

        // The name carries the fingerprint of what the body expects from the environment
        // (the captures, in order, with the mode and the type; the `this`; the type
        // tuple) and of the parameters: on a JIT reload, a live closure only
        // starts running the new body of the same name if it reads its
        // environment the same way. A new closure inserted before, or captures
        // that change, give another name, and the live closures stay in the body in
        // which they were created.
        let mut shape = format!(
            "{with_this}|{}|{}|",
            self.type_tuple.is_some(),
            f.type_params.len()
        );
        if with_this && this_at > 0 {
            shape.push_str(&format!("this at {this_at};"));
        }
        // Generic closure (local `T f<T>()`, `<T>(x) => …`): its type
        // arguments come in the hidden slot of the call and join, in the tuple of the
        // body, after those of its creator (`M<n_outside + i>`).
        let n_outside = self.tuple_size();
        let own_ids: Vec<dartforge_types::table::TypeParamId> =
            match typ.map(|t| self.ctx.table.get(t)) {
                Some(dartforge_types::table::Type::Function { type_params, .. })
                    if type_params.len() == f.type_params.len() =>
                {
                    type_params.to_vec()
                }
                _ => Vec::new(),
            };
        let own_set: Vec<(SymbolId, dartforge_types::table::TypeParamId, usize)> = f
            .type_params
            .iter()
            .enumerate()
            .map(|(i, tp)| {
                let id = own_ids
                    .get(i)
                    .copied()
                    .unwrap_or(dartforge_types::table::TypeParamId(u32::MAX));
                (tp.name.sym, id, n_outside + i)
            })
            .collect();
        let generic = !own_set.is_empty();
        // Direct environment: with a single value in the environment — `this` without
        // captures, or a `Ref` capture (or the handle of its cell) without
        // `this` —, the closure keeps the value itself in place of the environment, and
        // the body receives it as the `env` parameter: without the environment object
        // (one allocation and one indirection less). Excluded: an `async`/generator body
        // (the frame keeps the environment), generic, type tuple, `late`. The copy of a
        // message knows this form by the class of the value (`held_by_closure`, runtime), and a
        // closure over null by a program that sends messages is not of it: that is how one
        // without variables looks, which a message does not copy (`shared_in_the_vm`). Nor is
        // one whose context has a word.
        let scopes = self.scopes_word(fid, &captures, with_this.then_some(this_at));
        let direct = f.modifier == AsyncModifier::None
            && scopes.is_none()
            && !generic
            && self.type_tuple.is_none()
            && match (with_this, &captures[..]) {
                (true, []) => true,
                (false, [(_, l)]) => {
                    l.late.is_none()
                        && (matches!(l.mode, Mode::Cell(_) | Mode::Environment { cell: true, .. })
                            || l.ty == Type::Ref
                                && !(self.ctx.sends_messages && self.may_hold_null(l.static_type)))
                }
                _ => false,
            };
        if direct {
            shape.push_str("direto;");
        }
        for (sym, l) in &captures {
            let cell = matches!(l.mode, Mode::Cell(_) | Mode::Environment { cell: true, .. });
            shape.push_str(&format!(
                "{}:{cell}:{:?};",
                self.ctx.symbol_name(*sym),
                l.ty
            ));
        }
        for p in f.parameters.as_deref().unwrap_or(&[]) {
            let name = p.name.map_or("", |n| self.ctx.symbol_name(n.sym));
            shape.push_str(&format!("{name}:{:?}:{};", p.kind, p.required));
        }
        // The typed ABI of the body: parameters and return in the representations of the
        // closure type; it enters the fingerprint, and a live closure
        // stays in the body of the ABI in which it was born.
        let abi = self.closure_abi(f, typ);
        if let Some((ps, r, code)) = &abi {
            shape.push_str(&format!("abi:{code}:{ps:?}:{r:?};"));
        }
        shape.push_str(&self.types_taken_for_granted(
            fid,
            typ,
            captures.iter().map(|(sym, local)| (*sym, local)),
        ));
        let (reprs, ret_repr) = match &abi {
            Some((ps, r, _)) => (Some(ps.clone()), *r),
            None => (None, Type::Ref),
        };
        let symbol = format!("{name}$e{:08x}", (hash_name(&shape) as u64) as u32);
        let readable = f.name.map_or_else(
            || "<closure>".to_string(),
            |n| self.ctx.symbol_name(n.sym).to_string(),
        );

        // --- corpo ---------------------------------------------------------
        let mut b = FnBuilder::new(
            self.ctx,
            self.unit_id,
            symbol.clone(),
            readable.clone(),
            ret_repr,
        );
        b.mixin_application = self.mixin_application;
        b.level = self.level + 1;
        b.scopes_around = self.scopes_around.clone();
        // The local `const`s in scope (a default value may name one): their
        // initializers, which are constant, evaluated again.
        b.local_consts = self.local_consts.clone();
        b.in_try_or_local_function = true;
        if f.modifier == AsyncModifier::None {
            b.return_context = typ.and_then(|t| match self.ctx.table.get(t) {
                dartforge_types::table::Type::Function { ret, .. } => Some(*ret),
                _ => None,
            });
        }
        // The symbolic stack trace (§13.14): the token of the closure, the entry through
        // which the runtime finds it, the link to the awaiter and the inherited hidden one.
        if self.ctx.stack_trace {
            b.stack_trace.token = self
                .ctx
                .line_and_column(self.unit_id, f.name.map_or(f.span.start, |n| n.span.start));
            b.stack_trace.marks |= self.stack_trace.marks & crate::hir::stack_trace_marks::HIDDEN;
            b.stack_trace.closure_entry = Some(format!("{symbol}$ent"));
            b.stack_trace.chain_link = captures
                .iter()
                .enumerate()
                .find(|(_, (_, l))| l.offset.is_some_and(|o| self.wait_link_at(ast, o)))
                .map(|(i, (_, l))| crate::hir::WaitLink {
                    index: if direct { 0 } else { place(i) },
                    direct,
                    cell: matches!(l.mode, Mode::Cell(_) | Mode::Environment { cell: true, .. }),
                });
        }
        let env_b = Operand::Val(b.add_param("env".to_string(), Type::Ref));
        if direct && with_this {
            b.this_param = Some(env_b.clone());
            b.finalizable_this = self.finalizable_this;
            b.enclosing_class = self.enclosing_class;
        } else if direct {
            let (sym, l) = &captures[0];
            let cell = matches!(l.mode, Mode::Cell(_) | Mode::Environment { cell: true, .. });
            let mode = if cell {
                let ptr = b.entry_alloca(Type::Ref);
                b.emit(
                    Instruction::Store {
                        ptr: ptr.clone(),
                        val: env_b.clone(),
                    },
                    Type::Void,
                );
                Mode::Cell(ptr)
            } else {
                Mode::Value(env_b.clone())
            };
            b.bind_local_as(
                *sym,
                super::locals::Local {
                    mode,
                    ty: l.ty,
                    static_type: l.static_type,
                    finalizable: l.finalizable,
                    scope: 0,
                    offset: None,
                    declared: l.declared,
                    level: l.level,
                    late: None,
                },
            );
        } else if with_this {
            let t = b.emit(
                Instruction::EnvGet {
                    env: env_b.clone(),
                    index: this_at,
                },
                Type::Ref,
            );
            b.this_param = Some(t);
            b.finalizable_this = self.finalizable_this;
            b.enclosing_class = self.enclosing_class;
        }
        b.receiver_readers.clone_from(&self.receiver_readers);
        if absent {
            b.without_receiver();
            b.enclosing_class = self.enclosing_class;
        }
        // The position and the representation of each capture in the environment,
        // for the body that reads it and for the creation, below, that writes it. A
        // SIMD vector goes boxed (the position has 64 bits).
        let places: Vec<(usize, Type)> = captures
            .iter()
            .enumerate()
            .map(|(i, (_, l))| (place(i), if l.ty.is_vector() { Type::Ref } else { l.ty }))
            .collect();
        if !direct {
            let bound = b.locals_in_env(&env_b, &captures, &places);
            for (((sym, _), local), found) in captures.iter().zip(bound).zip(found) {
                if found < named {
                    b.bind_local_as(*sym, local);
                }
            }
        }
        // RTI: the closure sees the type variables of its creator (`T` of the
        // enclosing generic function: the tuple goes at the end of the environment).
        b.function_type_params = self.function_type_params.clone();
        b.local_params = self.local_params.clone();
        b.local_params.extend(own_set.iter().copied());
        b.this_extension = self.this_extension;
        b.this_ext_type = self.this_ext_type;
        b.member_class = self.member_class;
        b.class_by_tuple = self.class_by_tuple;
        if self.class_by_tuple {
            // In a factory there is no `this`, but `T` is the class's.
            b.enclosing_class = self.enclosing_class;
        }
        if self.type_tuple.is_some() && !generic {
            let t = b.emit(
                Instruction::EnvGet {
                    env: env_b.clone(),
                    index: base + captures.len(),
                },
                Type::I64,
            );
            b.type_tuple = Some(t);
        }
        let params = f.parameters.as_deref().unwrap_or(&[]);
        b.prepare_captures(
            ast,
            Root {
                parameters: params,
                body: Some(&f.body),
                initializers: &[],
            },
        );
        b.open_scope();
        for (i, p) in params.iter().enumerate() {
            let name = p.name.map_or_else(
                || "arg".to_string(),
                |n| self.ctx.symbol_name(n.sym).to_string(),
            );
            let ty = reprs.as_ref().map_or(Type::Ref, |r| r[i]);
            let vid = b.add_param_dart(name, ty);
            if let Some(n) = p.name {
                b.declare_variable(n.sym, n.span.start, ty, Operand::Val(vid));
            }
        }
        // The joined tuple (the outer one and the call's) reaches the body of the
        // generic closure as the last parameter.
        if generic {
            let t = b.add_param_rti("$types".to_string());
            b.type_tuple = Some(Operand::Val(t));
        }
        if f.modifier != AsyncModifier::None {
            // P6: an `async`, `sync*` or `async*` closure — the body becomes a state
            // machine. The value/element type comes from the static type of the
            // closure; without one, `dynamic`.
            let ret_val = typ.and_then(|t| match self.ctx.table.get(t) {
                dartforge_types::table::Type::Function { ret, .. } => Some(*ret),
                _ => None,
            });
            b.lower_async_body(
                ast,
                params,
                &f.body,
                span,
                ret_val,
                super::async_sm::body_type(f.modifier),
            );
        } else {
            match &f.body {
                FunctionBody::Block(s) => b.lower_stmt(ast, *s),
                FunctionBody::Expression(e) => {
                    let r = b.lower_expr(ast, *e);
                    b.return_downcast(*e, &r);
                    if !b.is_terminated() {
                        let r = b.coerce(r, ret_repr);
                        b.terminate(Terminator::Return(Some(r)));
                    }
                }
                _ => {}
            }
        }
        // The body of the closure is a Dart body: the Ref return is Owned, like
        // that of a function (`lower_function`).
        if self.ctx.arc_memory && b.func.return_ty == Type::Ref {
            b.dart_ref_returns.insert(symbol.clone());
        }
        b.record_local_inline_policy(ast, fid);

        // --- entrada uniforme ----------------------------------------------
        let infos = self.closure_params(f);
        let symbol_ent = format!("{symbol}$ent");
        let mut e = FnBuilder::new(
            self.ctx,
            self.unit_id,
            symbol_ent.clone(),
            readable,
            Type::Ref,
        );
        e.local_consts = self.local_consts.clone();
        let clo = Operand::Val(e.add_param("closure".to_string(), Type::Ref));
        let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
        let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
        e.declare_arc_uniform_return();
        let env_e = e.closure_context(clo);
        // The type arguments that the generic closure uses when the call
        // passes none (a dynamic call): the written bounds, like
        // instantiation to bounds; `dynamic` without a bound or when the bound
        // depends on type variables.
        // A bound that mentions the closure's own earlier parameters takes
        // their defaults (`T2 extends Map<Q1, T1>`), one that mentions the
        // enclosing functions' parameters (`M<i>`) is read in the outer tuple
        // at the entry, and one that mentions the class's (`P<i>`) is read
        // from the instantiation of the captured `this` (in the environment).
        // Without a receiver (no `this` where the closure was created), a
        // bound over the class's parameters stays `dynamic`.
        let pattern = generic.then(|| {
            let ids: Vec<dartforge_types::table::TypeParamId> = own_set
                .iter()
                .map(|(_, id, _)| *id)
                .filter(|id| id.0 != u32::MAX)
                .collect();
            let mut defaults = self.bounds_instantiation(&ids).into_iter();
            let mut text = String::from("L<");
            let mut variables = false;
            for (i, (_, id, _)) in own_set.iter().enumerate() {
                if i > 0 {
                    text.push(',');
                }
                let limit = (id.0 != u32::MAX)
                    .then(|| defaults.next())
                    .flatten()
                    .filter(|r| with_this || absent || !r.reads('P'));
                if let Some(r) = &limit {
                    variables |= r.variables;
                }
                text.push_str(limit.as_ref().map_or("D", |r| r.text.as_str()));
            }
            text.push('>');
            super::rti::Recipe { text, variables }
        });
        if let Some(vals) = e.unpack_closure(&infos, args.clone(), desc.clone(), own_set.len()) {
            // The receiver of the creator, which the class's type variables
            // of the defaults (`P<i>`) read; the checks below reuse it (a
            // generic closure never has a direct environment).
            if absent {
                e.without_receiver();
                e.enclosing_class = self.enclosing_class;
            }
            if with_this && generic {
                e.this_param = Some(e.emit(
                    Instruction::EnvGet {
                        env: env_e.clone(),
                        index: this_at,
                    },
                    Type::Ref,
                ));
                e.enclosing_class = self.enclosing_class;
            }
            // The tuple of a generic closure: the outer one joined with the
            // call's (the slot after the arguments).
            let mut passed = None;
            let joined = pattern.as_ref().map(|pattern| {
                let own = e.slot_tuple(&args, &desc);
                passed = Some(own.clone());
                let from_outside = if self.type_tuple.is_some() {
                    e.emit(
                        Instruction::EnvGet {
                            env: env_e.clone(),
                            index: base + captures.len(),
                        },
                        Type::I64,
                    )
                } else {
                    Operand::Constant(Constant::Int(0))
                };
                // The outer type variables of the defaults (`M<i>`, `i` <
                // `n_outside`) are read in the outer tuple.
                let saved = e.type_tuple.replace(from_outside.clone());
                let pattern = e.recipe_rti(pattern);
                e.type_tuple = saved;
                e.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_rti_tuple_join".to_string(),
                        args: vec![
                            (from_outside, Type::I64),
                            (
                                Operand::Constant(Constant::Int(n_outside as i64)),
                                Type::I64,
                            ),
                            (own, Type::I64),
                            (pattern, Type::I64),
                        ],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                )
            });
            // A dynamic call checks each argument against its parameter's type,
            // like the VM's dynamic entry of a closure (the typed calls go
            // through the typed body); the types see the closure's type
            // variables, as in the body.
            let checks: Vec<(usize, TypeId, String)> = typ
                .and_then(|t| match self.ctx.table.get(t) {
                    dartforge_types::table::Type::Function {
                        positional,
                        optional,
                        named,
                        ..
                    } => Some((positional.clone(), optional.clone(), named.clone())),
                    _ => None,
                })
                .map(|(positional, optional, named)| {
                    let mut ordered = positional.iter().chain(optional.iter());
                    f.parameters
                        .as_deref()
                        .unwrap_or(&[])
                        .iter()
                        .enumerate()
                        .filter_map(|(i, p)| {
                            let ty = if p.kind == ParameterKind::Named {
                                let n = p.name?.sym;
                                named.iter().find(|(s, _, _)| *s == n).map(|(_, t, _)| *t)
                            } else {
                                ordered.next().copied()
                            }?;
                            let name = p
                                .name
                                .map(|n| self.ctx.symbol_name(n.sym).to_string())
                                .unwrap_or_default();
                            Some((i, ty, name))
                        })
                        .filter(|(_, ty, _)| !super::typed_entry::is_top(self.ctx, *ty))
                        .collect()
                })
                .unwrap_or_default();
            if !checks.is_empty() || joined.is_some() {
                if with_this && e.this_param.is_none() {
                    e.this_param = Some(if direct {
                        env_e.clone()
                    } else {
                        e.emit(
                            Instruction::EnvGet {
                                env: env_e.clone(),
                                index: this_at,
                            },
                            Type::Ref,
                        )
                    });
                    e.enclosing_class = self.enclosing_class;
                }
                e.function_type_params = self.function_type_params.clone();
                e.local_params = self.local_params.clone();
                e.local_params.extend(own_set.iter().copied());
                e.this_extension = self.this_extension;
                e.this_ext_type = self.this_ext_type;
                e.member_class = self.member_class;
                e.class_by_tuple = self.class_by_tuple;
                if self.class_by_tuple {
                    e.enclosing_class = self.enclosing_class;
                }
                e.type_tuple = match &joined {
                    Some(t) => Some(t.clone()),
                    None if self.type_tuple.is_some() => Some(e.emit(
                        Instruction::EnvGet {
                            env: env_e.clone(),
                            index: base + captures.len(),
                        },
                        Type::I64,
                    )),
                    None => None,
                };
                // The type arguments of the call against the closure's bounds.
                if let Some(passed) = passed.clone() {
                    let own: Vec<dartforge_types::table::TypeParamId> = own_set
                        .iter()
                        .map(|(_, id, _)| *id)
                        .filter(|id| id.0 != u32::MAX)
                        .collect();
                    e.check_passed_type_argument_bounds(passed, &own, &own);
                }
                for (i, ty, name) in &checks {
                    if let Some(v) = vals.get(*i) {
                        let rti = e.type_rti(*ty);
                        e.cast_rti_in(
                            v.clone(),
                            rti,
                            super::rti::CastContext::Parameter(name.clone()),
                        );
                    }
                }
            }
            let mut all = vec![env_e.clone()];
            // The typed body receives each argument in its representation.
            for (i, v) in vals.into_iter().enumerate() {
                let ty = reprs.as_ref().map_or(Type::Ref, |r| r[i]);
                let v = e.coerce(v, ty);
                all.push(v);
            }
            all.extend(joined);
            if !e.is_terminated() {
                let r = e.emit_call_with_check(
                    Instruction::CallStatic {
                        symbol: symbol.clone(),
                        args: all,
                        ret_ty: ret_repr,
                    },
                    ret_repr,
                );
                let r = e.coerce(r, Type::Ref);
                if !e.is_terminated() {
                    e.terminate(Terminator::Return(Some(r)));
                }
            }
        }
        self.receiver_readers.extend(b.receiver_readers.drain());
        if b.reads_absent_receiver() || e.reads_absent_receiver() {
            self.receiver_readers.insert(fid);
            return None;
        }
        self.absorb(b);
        self.absorb(e);
        if self.ctx.sends_messages {
            self.note_closure_place(
                &symbol,
                &symbol_ent,
                &captures,
                with_this.then_some(this_at),
            );
        }

        // --- creation --------------------------------------------------------
        let mut values = Vec::with_capacity(base + captures.len() + 2);
        // The `this` of an extension member may be a number or a `bool` without a
        // box; in the environment it is a `Ref`, as every body reads it.
        let this = (self.this_param.clone())
            .filter(|_| with_this)
            .map(|t| self.coerce(t, Type::Ref));
        for ((_, l), (_, ty)) in captures.iter().zip(&places) {
            let v = match self.local_cell(l) {
                Some(c) => c,
                None => {
                    let v = self.read_local(l);
                    self.coerce(v, *ty)
                }
            };
            values.push(v);
        }
        if let Some(this) = this {
            values.insert(this_at, this);
        }
        if let Some(t) = self.type_tuple.clone() {
            // The tuple goes raw into the context (`I64`), as the `EnvGet` of the body reads it.
            let t = self.coerce(t, Type::I64);
            values.push(t);
        }
        // Last, where no body reads: for the copy of a message only.
        values.extend(scopes.map(|word| Operand::Constant(Constant::Int(word))));
        let env = if direct {
            let v = values.pop().expect("the value of the direct environment");
            self.coerce(v, Type::Ref)
        } else {
            self.emit(Instruction::AllocEnv { values }, Type::Ref)
        };
        Some(match abi {
            Some((_, _, code)) => self.emit(
                Instruction::AllocClosureTyped {
                    code_symbol: symbol_ent,
                    env,
                    typed: symbol,
                    abi: code,
                    direct,
                },
                Type::Ref,
            ),
            // Without a typed ABI, the typed body is not called (`abi` 0 matches
            // no typed call): the entry in its place.
            None if direct => self.emit(
                Instruction::AllocClosureTyped {
                    code_symbol: symbol_ent.clone(),
                    env,
                    typed: symbol_ent,
                    abi: 0,
                    direct,
                },
                Type::Ref,
            ),
            None => self.emit(
                Instruction::AllocClosure {
                    code_symbol: symbol_ent,
                    env,
                },
                Type::Ref,
            ),
        })
    }

    /// The parameter declared at `offset` has `@pragma('vm:awaiter-link')`:
    /// the closure that captures it leads to the frame of the awaiter
    /// (`StackTraceUtils`, `TryGetAwaiterLink`).
    fn wait_link_at(&self, ast: &ast::Ast, offset: usize) -> bool {
        ast.functions.iter().any(|f| {
            f.parameters.iter().flatten().any(|p| {
                p.name.is_some_and(|n| n.span.start == offset)
                    && p.metadata.iter().any(|a| {
                        crate::source::pragma_with_string(
                            self.ctx.interner,
                            ast,
                            a,
                            "vm:awaiter-link",
                        )
                    })
            })
        })
    }

    /// Applies metadata on a local declaration to its body, preserving separately
    /// declared nested functions and the generated uniform entry.
    pub fn record_local_inline_policy(&mut self, ast: &ast::Ast, fid: FunctionId) {
        let metadata = ast.local_metadata.iter().find_map(|(stmt, metadata)| {
            matches!(ast.stmts[stmt.0 as usize].kind, ast::StmtKind::Function(id) if id == fid)
                .then_some(metadata)
        });
        let Some(metadata) = metadata else { return };
        let has = |name| {
            metadata
                .iter()
                .any(|an| crate::source::pragma_with_string(self.ctx.interner, ast, an, name))
        };
        let policy = if has("vm:never-inline") {
            Some(crate::hir::InlinePolicy::Never)
        } else if has("vm:prefer-inline") {
            Some(crate::hir::InlinePolicy::Prefer)
        } else {
            None
        };
        if let Some(policy) = policy {
            self.inline_policies
                .insert(self.func.symbol.clone(), policy);
            let prefix = format!("{}$async$q", self.func.symbol);
            for f in &self.extra_functions {
                if f.symbol.strip_prefix(&prefix).is_some_and(|suffix| {
                    suffix.len() == 8 && suffix.bytes().all(|b| b.is_ascii_hexdigit())
                }) {
                    self.inline_policies.insert(f.symbol.clone(), policy);
                }
            }
        }
    }

    /// Hands to the module (through the `extra_functions` of this function) a function
    /// built separately, with its diagnostics.
    pub fn absorb(&mut self, mut b: FnBuilder<'a, 'c>) {
        b.fence_all(); // a body that ends without `return`
        b.close_stack_trace();
        self.inline_policies.extend(b.inline_policies);
        self.tearoff_names.extend(b.tearoff_names);
        self.closure_places.extend(b.closure_places);
        self.instantiation_entries.extend(b.instantiation_entries);
        self.errors.extend(b.errors);
        self.extra_globals.extend(b.extra_globals);
        self.dart_scalar_parameters.extend(b.dart_scalar_parameters);
        self.dart_rti_parameters.extend(b.dart_rti_parameters);
        self.dart_vector_parameters.extend(b.dart_vector_parameters);
        self.arc_uniform_returns.extend(b.arc_uniform_returns);
        self.dart_ref_returns.extend(b.dart_ref_returns);
        self.arc_rti_caches.extend(b.arc_rti_caches);
        self.dart_scalar_globals.extend(b.dart_scalar_globals);
        self.arc_shared_functions.extend(b.arc_shared_functions);
        self.arc_direct_local_functions
            .extend(b.arc_direct_local_functions);
        self.async_frame_layouts.extend(b.async_frame_layouts);
        self.extra_functions.push(b.func);
        self.extra_functions.extend(b.extra_functions);
    }

    /// Local `R f(params) { … }`: the name is a variable that keeps the closure
    /// (in a cell when the function calls itself or is captured and bound
    /// later — `capture.rs` marks the name as assigned).
    pub fn declare_local_function(&mut self, ast: &ast::Ast, fid: FunctionId, span: Span) {
        let f = ast.function(fid);
        let Some(name) = f.name else {
            return;
        };
        self.declare_variable(
            name.sym,
            name.span.start,
            Type::Ref,
            Operand::Constant(Constant::Null),
        );
        let typ = self.literal_function_type(ast, fid, None);
        let clo = self.lower_closure(ast, fid, span, typ);
        self.define_closure_rti(clo.clone(), ast, fid, None);
        self.store_local(name.sym, clo);
    }

    /// Unpacks the arguments of the uniform convention into the parameters
    /// `params` (in declaration order), all `Ref`. A wrong arity throws
    /// `NoSuchMethodError` and returns `None` (the block has already returned).
    pub fn unpack(
        &mut self,
        params: &[EntryParam],
        args: Operand,
        desc: Operand,
    ) -> Option<Vec<Operand>> {
        let n_req = params
            .iter()
            .filter(|p| p.kind == ParameterKind::Required)
            .count();
        let n_pos = params
            .iter()
            .filter(|p| p.kind != ParameterKind::Named)
            .count();
        let named: Vec<&EntryParam> = params
            .iter()
            .filter(|p| p.kind == ParameterKind::Named)
            .collect();
        let mut sig = vec![n_req as i64, n_pos as i64, named.len() as i64];
        for p in &named {
            sig.push(hash_name(p.name.as_deref().unwrap_or("")));
        }
        for p in &named {
            sig.push(i64::from(p.required));
        }
        // The typed entry (`typed_entry.rs`): the arity and the names come
        // guaranteed by the static caller.
        if !self.guaranteed_arity {
            let ok = if named.is_empty() {
                // Without named ones in the signature, the check of
                // `dartforge_args_match` is: no named one passed and
                // `n_req <= positionals <= n_pos` — inline, without the call.
                let int = |x: usize| Operand::Constant(Constant::Int(x as i64));
                let npos = self.emit(
                    Instruction::LoadIndexed {
                        base: desc.clone(),
                        index: int(0),
                    },
                    Type::I64,
                );
                let n_named = self.emit(
                    Instruction::LoadIndexed {
                        base: desc.clone(),
                        index: int(1),
                    },
                    Type::I64,
                );
                if n_req == n_pos {
                    let x = self.emit(Instruction::Xor(npos, int(n_req)), Type::I64);
                    let y = self.emit(Instruction::Or(x, n_named), Type::I64);
                    self.emit(Instruction::ICmp(ICmpOp::Eq, y, int(0)), Type::I1)
                } else {
                    let lo = self.emit(
                        Instruction::ICmp(ICmpOp::Sge, npos.clone(), int(n_req)),
                        Type::I1,
                    );
                    let hi = self.emit(Instruction::ICmp(ICmpOp::Sle, npos, int(n_pos)), Type::I1);
                    let z = self.emit(Instruction::ICmp(ICmpOp::Eq, n_named, int(0)), Type::I1);
                    let a = self.emit(Instruction::And(lo, hi), Type::I64);
                    let a = self.emit(Instruction::And(a, z), Type::I64);
                    self.emit(Instruction::ICmp(ICmpOp::Ne, a, int(0)), Type::I1)
                }
            } else {
                let sig = self.emit(Instruction::ConstArray(sig), Type::Ptr);
                let ok = self.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_args_match".to_string(),
                        args: vec![(desc.clone(), Type::Ptr), (sig, Type::Ptr)],
                        ret_ty: Type::I8,
                    },
                    Type::I8,
                );
                self.emit(
                    Instruction::ICmp(ICmpOp::Ne, ok, Operand::Constant(Constant::Int(0))),
                    Type::I1,
                )
            };
            let b_ok = self.new_block();
            let b_error = self.new_block();
            self.terminate(Terminator::CondBranch {
                cond: ok,
                then_block: b_ok,
                else_block: b_error,
            });
            self.set_block(b_error);
            self.refuse_arguments(&args, &desc);
            self.set_block(b_ok);
        }

        let npos = self.emit(
            Instruction::LoadIndexed {
                base: desc.clone(),
                index: Operand::Constant(Constant::Int(0)),
            },
            Type::I64,
        );
        let mut exit = Vec::with_capacity(params.len());
        let mut i_pos = 0i64;
        for p in params {
            if p.kind == ParameterKind::Required {
                let v = self.emit(
                    Instruction::LoadIndexed {
                        base: args.clone(),
                        index: Operand::Constant(Constant::Int(i_pos)),
                    },
                    Type::Ref,
                );
                exit.push(v);
                i_pos += 1;
                continue;
            }
            let (present, index) = if p.kind == ParameterKind::Optional {
                let c = self.emit(
                    Instruction::ICmp(
                        ICmpOp::Sgt,
                        npos.clone(),
                        Operand::Constant(Constant::Int(i_pos)),
                    ),
                    Type::I1,
                );
                let idx = Operand::Constant(Constant::Int(i_pos));
                i_pos += 1;
                (c, idx)
            } else {
                let h = hash_name(p.name.as_deref().unwrap_or(""));
                // Inline (`@df.arg_index`) except under ARC, whose ownership
                // passes know the runtime function.
                let name = if self.ctx.arc_memory {
                    "dartforge_arg_index"
                } else {
                    "df.arg_index"
                };
                let j = self.emit(
                    Instruction::CallRuntime {
                        name: name.to_string(),
                        args: vec![
                            (desc.clone(), Type::Ptr),
                            (Operand::Constant(Constant::Int(h)), Type::I64),
                        ],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                );
                let c = self.emit(
                    Instruction::ICmp(ICmpOp::Sge, j.clone(), Operand::Constant(Constant::Int(0))),
                    Type::I1,
                );
                let idx = self.emit(Instruction::Add(npos.clone(), j), Type::I64);
                (c, idx)
            };
            let b_yes = self.new_block();
            let b_no = self.new_block();
            let b_end = self.new_block();
            self.terminate(Terminator::CondBranch {
                cond: present,
                then_block: b_yes,
                else_block: b_no,
            });
            self.set_block(b_yes);
            let v_yes = self.emit(
                Instruction::LoadIndexed {
                    base: args.clone(),
                    index,
                },
                Type::Ref,
            );
            let yes_end = self.current_block;
            self.terminate(Terminator::Branch(b_end));
            self.set_block(b_no);
            let v_no = match p.pattern {
                DefaultValue::Absent => Operand::Constant(Constant::Null),
                DefaultValue::Expr(unit, e) => self.lower_expr_of(unit, e),
                DefaultValue::OfFunction(fid, i) => self
                    .default_value(fid, i)
                    .unwrap_or(Operand::Constant(Constant::Null)),
            };
            let v_no = self.coerce(v_no, Type::Ref);
            let mut entries = vec![(yes_end, v_yes)];
            if !self.is_terminated() {
                entries.push((self.current_block, v_no));
                self.terminate(Terminator::Branch(b_end));
            }
            self.set_block(b_end);
            let v = self.emit(
                Instruction::Phi {
                    incoming: entries,
                    ty: Type::Ref,
                },
                Type::Ref,
            );
            exit.push(v);
        }
        Some(exit)
    }

    /// Calls a function value (closure, tear-off) with already evaluated
    /// arguments, through the uniform convention. Returns `Ref`.
    pub fn call_function_value(&mut self, callee: Operand, evaluated: &[Evaluated]) -> Operand {
        // The static type of the called value (`lower_call`): with a typed
        // ABI, the call tries the typed body of the closure first.
        let typ = self.callee_type.take();
        let call = self.current_call.take();
        let shape_proved = std::mem::take(&mut self.callee_shape_proved);
        if !self.checked_value_calls && !shape_proved {
            self.note_value_call(typ);
        }
        let callee = self.coerce(callee, Type::Ref);
        if let Some((reprs, ret, abi)) = typ.and_then(|t| self.type_abi(t))
            && reprs.len() == evaluated.len()
            && evaluated.iter().all(|(n, _)| n.is_none())
        {
            return self.call_typed_closure(callee, evaluated, &reprs, ret, abi);
        }
        let tuple = self.value_call_tuple(call);
        self.call_uniform_closure(callee, evaluated, tuple)
    }

    /// The type argument tuple that the call `call` of a function value passes in the
    /// hidden slot: the written ones (`f<int>(…)`), or those that inference gave it. It
    /// records them for every call of a generic function (`calls::invoke`), also where
    /// the type of the value is a type variable or that of an object whose `call` is a
    /// getter. `0` (none) for the others: a generic closure called as `dynamic` or as a
    /// `Function` uses the bounds.
    fn value_call_tuple(&mut self, call: Option<ExprId>) -> Operand {
        let zero = Operand::Constant(Constant::Int(0));
        let Some(expr) = call else { return zero };
        let unit_ast = &self.ctx.program.unit(self.unit_id).ast;
        let ast::ExprKind::Call { arguments, .. } = &unit_ast.expr(expr).kind else {
            return zero;
        };
        if !arguments.type_args.is_empty() {
            let args = arguments.type_args.to_vec();
            let mut r = self.type_argument_recipes(&args);
            r.text = format!("L<{}>", r.text);
            return self.recipe_rti(&r);
        }
        let Some(inferred) = self.ctx.bodies.units[self.unit_id.0 as usize]
            .instantiation(arguments.span.start)
            .filter(|t| !t.is_empty())
        else {
            return zero;
        };
        let mut r = super::rti::Recipe {
            text: "L<".to_string(),
            variables: false,
        };
        for (i, &t) in inferred.to_vec().iter().enumerate() {
            if i > 0 {
                r.text.push(',');
            }
            let x = self.type_recipe(t);
            r.text.push_str(&x.text);
            r.variables |= x.variables;
        }
        r.text.push('>');
        self.recipe_rti(&r)
    }

    /// `v` under one definition after the arguments of a call. A suspended body reads
    /// from its frame again at each use what was live at an `await`
    /// (`async_sm::save_live`), and the real ARC must see that the body and the
    /// context come from the same closure (`optimize::arc::typed_set`). After a
    /// terminator nothing branches to a new block, and `v` stays as it is.
    fn same_value_in_suspended_body(&mut self, v: Operand) -> Operand {
        if !self.ctx.arc_memory || self.async_state.is_none() || self.is_terminated() {
            return v;
        }
        let from = self.current_block;
        let to = self.new_block();
        self.terminate(Terminator::Branch(to));
        self.set_block(to);
        self.emit(
            Instruction::Phi {
                incoming: vec![(from, v)],
                ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// The call through the typed body when the closure has the ABI `abi`, checked
    /// at runtime (another closure, a callable class or a subtype
    /// with another representation go through the uniform entry): without a vector of
    /// arguments, a descriptor, an arity check or boxes.
    fn call_typed_closure(
        &mut self,
        callee: Operand,
        evaluated: &[Evaluated],
        reprs: &[Type],
        ret: Type,
        abi: i64,
    ) -> Operand {
        // Returns `Ref`, like the uniform call. The fields of `_Closure`
        // (code, context, typed body, ABI) are read from the block inline,
        // after checking the class (`@df.class` inline): only a `_Closure`
        // block has the four fields; whatever is not a closure goes through the
        // uniform entry.
        debug_assert_ne!(abi, 0);
        let callee = self.same_value_in_suspended_body(callee);
        let fast = self.new_block();
        let slow = self.new_block();
        let join = self.new_block();
        let check_abi = self.new_block();
        let class = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_value_class".to_string(),
                args: vec![(callee.clone(), Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let is_closure = self.emit(
            Instruction::ICmp(
                ICmpOp::Eq,
                class,
                Operand::Constant(Constant::Int(i64::from(
                    dartforge_runtime::layout::cid::CLOSURE,
                ))),
            ),
            Type::I1,
        );
        self.terminate(Terminator::CondBranch {
            cond: is_closure,
            then_block: check_abi,
            else_block: slow,
        });

        self.set_block(check_abi);
        let closure_abi = self.object_word(callee.clone(), super::boxes::CLOSURE_ABI, Type::I64);
        let has = self.emit(
            Instruction::ICmp(
                ICmpOp::Eq,
                closure_abi,
                Operand::Constant(Constant::Int(abi)),
            ),
            Type::I1,
        );
        self.terminate(Terminator::CondBranch {
            cond: has,
            then_block: fast,
            else_block: slow,
        });

        self.set_block(fast);
        let target = self.object_word(callee.clone(), super::boxes::CLOSURE_TYPED, Type::I64);
        // The context is a reference (a root while alive).
        let env = self.closure_context(callee.clone());
        let mut args = vec![(env, Type::Ref)];
        for ((_, v), &t) in evaluated.iter().zip(reprs) {
            let v = self.coerce(v.clone(), t);
            args.push((v, t));
        }
        let r = self.emit_call_with_check(Instruction::TypedCall { target, args, ret }, ret);
        // The contract of `call_function_value` is `Ref` (the caller joins it with
        // other paths); the optimizer undoes the box when the user wants
        // the scalar (`Unbox(Box(x))`).
        let r = self.coerce(r, Type::Ref);
        let fast_end = self.current_block;
        let fast_arrives = !self.is_terminated();
        if fast_arrives {
            self.terminate(Terminator::Branch(join));
        }

        self.set_block(slow);
        let s = self.call_uniform_closure(callee, evaluated, Operand::Constant(Constant::Int(0)));
        let slow_end = self.current_block;
        let slow_arrives = !self.is_terminated();
        if slow_arrives {
            self.terminate(Terminator::Branch(join));
        }
        self.set_block(join);
        match (fast_arrives, slow_arrives) {
            (true, true) => self.emit(
                Instruction::Phi {
                    incoming: vec![(fast_end, r), (slow_end, s)],
                    ty: Type::Ref,
                },
                Type::Ref,
            ),
            (true, false) => r,
            (false, true) => s,
            (false, false) => {
                self.terminate(Terminator::Unreachable);
                Operand::Constant(Constant::Null)
            }
        }
    }

    /// The call through the uniform convention (the `$ent` entry of the closure).
    fn call_uniform_closure(
        &mut self,
        callee: Operand,
        evaluated: &[Evaluated],
        tuple_types: Operand,
    ) -> Operand {
        let mut args = Vec::with_capacity(evaluated.len());
        for (n, v) in evaluated {
            if n.is_none() {
                let v = self.coerce(v.clone(), Type::Ref);
                args.push(v);
            }
        }
        let mut named: Vec<(String, Operand)> = evaluated
            .iter()
            .filter_map(|(n, v)| n.map(|n| (self.ctx.symbol_name(n).to_string(), v.clone())))
            .collect();
        named.sort_by(|a, b| a.0.cmp(&b.0));
        let mut names = Vec::with_capacity(named.len());
        for (n, v) in named {
            let v = self.coerce(v, Type::Ref);
            args.push(v);
            names.push(n);
        }
        self.emit_call_with_check(
            Instruction::CallClosure {
                closure: callee,
                args,
                names,
                ret_ty: Type::Ref,
                tuple_types,
            },
            Type::Ref,
        )
    }

    /// The type argument tuple that the call through the uniform convention
    /// passes in the slot after the arguments (`0`: none).
    pub(super) fn slot_tuple(&mut self, args: &Operand, desc: &Operand) -> Operand {
        let npos = self.emit(
            Instruction::LoadIndexed {
                base: desc.clone(),
                index: Operand::Constant(Constant::Int(0)),
            },
            Type::I64,
        );
        let n_named = self.emit(
            Instruction::LoadIndexed {
                base: desc.clone(),
                index: Operand::Constant(Constant::Int(1)),
            },
            Type::I64,
        );
        let index = self.emit(Instruction::Add(npos, n_named), Type::I64);
        self.emit(
            Instruction::LoadIndexed {
                base: args.clone(),
                index,
            },
            Type::I64,
        )
    }

    /// [`Self::unpack`] in the entry of a function value with `n` type
    /// parameters: a call that passes another number of type arguments
    /// (`(f as dynamic)<int>(…)` of an `f` without any) throws the
    /// `NoSuchMethodError`, as in the VM. Passing none is always allowed.
    pub(super) fn unpack_closure(
        &mut self,
        params: &[EntryParam],
        args: Operand,
        desc: Operand,
        n: usize,
    ) -> Option<Vec<Operand>> {
        self.check_type_argument_count(&args, &desc, n);
        self.unpack(params, args, desc)
    }

    /// Ends the current block, in the entry of a function value, with the
    /// `NoSuchMethodError` of a call that does not have the shape of the function.
    fn refuse_call(&mut self) {
        let call = Instruction::CallRuntime {
            name: "dartforge_nsm_call".to_string(),
            args: Vec::new(),
            ret_ty: Type::Void,
        };
        if self.ctx.arc_memory {
            // The reentry/pending contract needs an explicit error exit
            // to validate the cleanup of the owners of the entry.
            self.emit_call_with_check(call, Type::Void);
        } else {
            self.emit(call, Type::Void);
        }
        self.terminate(Terminator::Return(Some(Operand::Constant(Constant::Null))));
    }

    /// Ends the current block, in a uniform entry, for a call whose arguments or type
    /// arguments the function cannot take.
    pub(super) fn refuse_arguments(&mut self, args: &Operand, desc: &Operand) {
        let Some((recv, name, code)) = self.nsm_on_mismatch.clone() else {
            return self.refuse_call();
        };
        // The uniform entry of a method: the receiver's `noSuchMethod` with the
        // `Invocation`, whose result is the call's.
        let name = self.emit(Instruction::Const(Constant::String(name)), Type::Ref);
        let recv = self.coerce(recv, Type::Ref);
        let r = self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_nsm_mismatch".to_string(),
                args: vec![
                    (recv, Type::Ref),
                    (name, Type::Ref),
                    (Operand::Constant(Constant::Int(code)), Type::I64),
                    (args.clone(), Type::Ptr),
                    (desc.clone(), Type::Ptr),
                ],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        );
        if !self.is_terminated() {
            self.terminate(Terminator::Return(Some(r)));
        }
    }

    /// The check of [`Self::unpack_closure`] alone, for an entry that forwards
    /// the vector as it came.
    pub(super) fn check_type_argument_count(&mut self, args: &Operand, desc: &Operand, n: usize) {
        let own = self.slot_tuple(args, desc);
        let none = self.emit(
            Instruction::ICmp(ICmpOp::Eq, own.clone(), Operand::Constant(Constant::Int(0))),
            Type::I1,
        );
        let b_ok = self.new_block();
        let b_error = self.new_block();
        let b_passed = if n == 0 { b_error } else { self.new_block() };
        self.terminate(Terminator::CondBranch {
            cond: none,
            then_block: b_ok,
            else_block: b_passed,
        });
        if n > 0 {
            self.set_block(b_passed);
            let same = self.type_argument_count_is(own, n);
            self.terminate(Terminator::CondBranch {
                cond: same,
                then_block: b_ok,
                else_block: b_error,
            });
        }
        self.set_block(b_error);
        self.refuse_arguments(args, desc);
        self.set_block(b_ok);
    }

    /// Whether the tuple `own` has `n` type arguments.
    pub(super) fn type_argument_count_is(&mut self, own: Operand, n: usize) -> Operand {
        let len = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_rti_tuple_len".to_string(),
                args: vec![(own, Type::I64)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        self.emit(
            Instruction::ICmp(ICmpOp::Eq, len, Operand::Constant(Constant::Int(n as i64))),
            Type::I1,
        )
    }

    /// How many type arguments a call to the function `fid` may pass.
    pub(super) fn type_parameter_count(&self, fid: usize) -> usize {
        (self.ctx.outline.functions.get(fid)).map_or(0, |f| f.type_params.len())
    }

    /// The parameters of a program function, for the uniform entry.
    pub(super) fn function_params(&self, fid: usize) -> Vec<EntryParam> {
        let Some(data) = self.ctx.outline.functions.get(fid) else {
            return Vec::new();
        };
        data.parameters
            .iter()
            .enumerate()
            .map(|(i, p)| EntryParam {
                // The one of the call: `x` for `{this._x}` (Dart 3.12).
                name: p.external_name.map(|n| self.ctx.symbol_name(n).to_string()),
                kind: p.kind,
                required: p.kind == ParameterKind::Required || p.required,
                pattern: DefaultValue::OfFunction(fid, i),
            })
            .collect()
    }

    /// Tear-off of a top-level or static function: canonical.
    pub fn function_tearoff(&mut self, fid: usize) -> Operand {
        let target = super::symbol_of(self.ctx, fid);
        let symbol_ent = format!("{target}$tear");
        self.note_tearoff(&symbol_ent, fid);
        if self.ctx.arc_memory {
            self.arc_shared_functions.insert(symbol_ent.clone());
        }
        if !self.done_entries.contains(&symbol_ent)
            && !self.entries_in_progress.contains(&symbol_ent)
        {
            self.done_entries.insert(symbol_ent.clone());
            let infos = self.function_params(fid);
            let unit = self.unit_id;
            let name = self
                .ctx
                .symbol_name(self.ctx.program.functions[fid].name)
                .to_string();
            // The typed body `$tt` (`env, p0…) -> r`, in the representations of the
            // function type): the canonical tear-off carries it (`llvm`,
            // `emit_tearoff`), and a call through a function type with the same
            // ABI skips the uniform entry, as with a closure.
            let typed = self.typed_tearoff_body(fid, &target, &name);
            let mut e = FnBuilder::new(self.ctx, unit, symbol_ent.clone(), name, Type::Ref);
            e.entries_in_progress = self.entries_in_progress.clone();
            e.entries_in_progress.push(symbol_ent.clone());
            let closure = Operand::Val(e.add_param("closure".to_string(), Type::Ref));
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            e.check_type_argument_count(&args, &desc, self.type_parameter_count(fid));
            if let Some(vals) = e.unpack(&infos, args.clone(), desc.clone())
                && let Some((symbol_tt, reprs, ret)) = &typed
            {
                // The checked entry calls the typed body (which keeps it alive in
                // the pruning; the inliner joins them).
                e.check_entry_arguments(fid, &vals);
                let mut call_args = vec![closure];
                for (v, &t) in vals.into_iter().zip(reprs) {
                    call_args.push(e.coerce(v, t));
                }
                let r = e.emit_call_with_check(
                    Instruction::CallStatic {
                        symbol: symbol_tt.clone(),
                        args: call_args,
                        ret_ty: *ret,
                    },
                    *ret,
                );
                let r = e.coerce(r, Type::Ref);
                e.terminate(Terminator::Return(Some(r)));
            } else if let Some(vals) = e.unpack(&infos, args.clone(), desc.clone()) {
                // The arguments of a dynamic call, checked as in the
                // VM (" of 'name'") before being converted.
                e.check_entry_arguments(fid, &vals);
                // Generic function: the type arguments come in the hidden slot
                // (the instantiation to bounds without them), checked against
                // the bounds and typing the parameters that mention them.
                if e.generic_function(fid) {
                    let own = e.slot_tuple(&args, &desc);
                    let t = e.tuple_or_bounds(fid, own.clone());
                    e.check_method_type_arguments(fid, &vals, None, t.clone(), Some(own), false);
                    e.armed_tuple = Some(t);
                }
                let reprs: Vec<Type> = self.ctx.outline.functions[fid]
                    .parameters
                    .iter()
                    .map(|p| e.repr(p.ty))
                    .collect();
                let vals: Vec<Operand> = vals
                    .into_iter()
                    .zip(reprs)
                    .map(|(v, r)| e.coerce(v, r))
                    .collect();
                let r = e.call_direct(fid, None, vals);
                let r = e.coerce(r, Type::Ref);
                e.terminate(Terminator::Return(Some(r)));
            }
            self.absorb(e);
        }
        let t = self.emit(
            Instruction::TearOff {
                code_symbol: symbol_ent,
            },
            Type::Ref,
        );
        // RTI: the signature of the function (`f is R Function(P)`).
        self.define_tearoff_rti(t.clone(), fid, None);
        t
    }

    /// The typed body of the tear-off of the top-level or static function `fid`
    /// (`<target>$tt`): the environment (unused) and the parameters in the
    /// representations of its function type, calling `fid` directly. `None` under
    /// ARC, for a generic function or a signature without a typed ABI
    /// ([`Self::type_abi`]: optional or named parameters).
    fn typed_tearoff_body(
        &mut self,
        fid: usize,
        target: &str,
        name: &str,
    ) -> Option<(String, Vec<Type>, Type)> {
        if self.ctx.arc_memory || self.generic_function(fid) {
            return None;
        }
        let signature = self.ctx.outline.functions.get(fid)?.signature;
        let (reprs, ret, _) = self.type_abi(signature)?;
        if reprs.len() != self.ctx.outline.functions[fid].parameters.len() {
            return None;
        }
        let symbol = format!("{target}$tt");
        if !self.done_entries.insert(symbol.clone()) {
            return Some((symbol, reprs, ret));
        }
        let mut b = FnBuilder::new(
            self.ctx,
            self.unit_id,
            symbol.clone(),
            name.to_string(),
            ret,
        );
        b.add_param("closure".to_string(), Type::Ref);
        let params: Vec<Operand> = reprs
            .iter()
            .enumerate()
            .map(|(i, &t)| Operand::Val(b.add_param(format!("p{i}"), t)))
            .collect();
        let own: Vec<Type> = self.ctx.outline.functions[fid]
            .parameters
            .iter()
            .map(|p| b.repr(p.ty))
            .collect();
        let vals: Vec<Operand> = params
            .into_iter()
            .zip(own)
            .map(|(v, t)| b.coerce(v, t))
            .collect();
        let r = b.call_direct(fid, None, vals);
        if !b.is_terminated() {
            let r = if ret == Type::Ref && r == Operand::Constant(Constant::Null) {
                r
            } else {
                b.coerce(r, ret)
            };
            b.terminate(Terminator::Return(Some(r)));
        }
        self.absorb(b);
        Some((symbol, reprs, ret))
    }

    /// Tear-off of an instance method: a new closure with the receiver in the
    /// environment; the entry calls the member with the dispatch through the receiver.
    /// `e<T…>` on a value of generic function type (a closure, a method or
    /// extension tear-off, a branch of `?:`): a closure whose context is the
    /// value and the type argument tuple, and whose entry puts the tuple in the
    /// slot after the call's arguments and forwards the call (one entry per
    /// library). Its runtime type is that of the value with the type arguments, or
    /// `typ`, the static one. `constant`: `e` is a constant, and so is its
    /// instantiation when the type arguments have no type variables. A `null`
    /// value stays `null`.
    pub fn instantiate_closure_value(
        &mut self,
        value: Operand,
        constant: bool,
        tuple: &super::rti::Recipe,
        typ: Option<TypeId>,
    ) -> Operand {
        let lib = self.ctx.program.unit(self.unit_id).library;
        let symbol = format!(
            "df.instantiation.{}",
            crate::context::escape_str(&self.ctx.library_name(lib))
        );
        if self.done_entries.insert(symbol.clone()) {
            let mut e = FnBuilder::new(
                self.ctx,
                self.unit_id,
                symbol.clone(),
                "instantiation".to_string(),
                Type::Ref,
            );
            let clo = Operand::Val(e.add_param("closure".to_string(), Type::Ref));
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            let env = e.closure_context(clo);
            let inner = e.emit(
                Instruction::EnvGet {
                    env: env.clone(),
                    index: 0,
                },
                Type::Ref,
            );
            let types = e.emit(Instruction::EnvGet { env, index: 1 }, Type::I64);
            e.check_type_argument_count(&args, &desc, 0);
            e.emit(
                Instruction::CallRuntime {
                    name: "dartforge_args_set_tuple".to_string(),
                    args: vec![
                        (args.clone(), Type::Ptr),
                        (desc.clone(), Type::Ptr),
                        (types, Type::I64),
                    ],
                    ret_ty: Type::Void,
                },
                Type::Void,
            );
            let r = e.emit_call_with_check(
                Instruction::CallClosureForward {
                    arc_owned: false,
                    closure: inner,
                    args,
                    desc,
                },
                Type::Ref,
            );
            if !e.is_terminated() {
                e.terminate(Terminator::Return(Some(r)));
            }
            e.instantiation_entries.insert(symbol.clone());
            self.absorb(e);
        }
        let constant = constant && !tuple.variables;
        let value = self.coerce(value, Type::Ref);
        if value == Operand::Constant(Constant::Null) {
            return value;
        }
        // `null` stays `null` (`int Function(int)? g = f;` with a nullable `f`,
        // `h?.f`): only a function is instantiated.
        let is_null = self.emit(
            Instruction::ICmp(
                ICmpOp::Eq,
                value.clone(),
                Operand::Constant(Constant::Int(0)),
            ),
            Type::I1,
        );
        let function = self.new_block();
        let join = self.new_block();
        let mut entries = vec![(self.current_block, Operand::Constant(Constant::Null))];
        self.terminate(Terminator::CondBranch {
            cond: is_null,
            then_block: join,
            else_block: function,
        });
        self.set_block(function);
        let instantiated = self.instantiate_function_value(value, constant, tuple, typ, symbol);
        if !self.is_terminated() {
            entries.push((self.current_block, instantiated));
            self.terminate(Terminator::Branch(join));
        }
        self.set_block(join);
        self.emit(
            Instruction::Phi {
                incoming: entries,
                ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// The closure of [`Self::instantiate_closure_value`], with the entry
    /// `symbol`, for a value that is not `null`.
    fn instantiate_function_value(
        &mut self,
        value: Operand,
        constant: bool,
        tuple: &super::rti::Recipe,
        typ: Option<TypeId>,
        symbol: String,
    ) -> Operand {
        let tuple = self.recipe_rti(tuple);
        let tuple = self.coerce(tuple, Type::I64);
        // The type arguments against the bounds of the value's own runtime
        // type, eagerly, as the VM (`C<Object> c = C<int>(); void
        // Function(String) f = c.foo;` with `foo<S extends T>`), and that type
        // with them.
        let typ = self.type_rti(typ.unwrap_or(self.ctx.core.dynamic_));
        let typ = self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_rti_instantiated_type".to_string(),
                args: vec![
                    (value.clone(), Type::Ref),
                    (tuple.clone(), Type::I64),
                    (typ, Type::I64),
                ],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        if self.is_terminated() {
            return Operand::Constant(Constant::Null);
        }
        let env = self.emit(
            Instruction::AllocEnv {
                values: vec![value, tuple],
            },
            Type::Ref,
        );
        let c = self.emit(
            Instruction::AllocClosure {
                code_symbol: symbol,
                env,
            },
            Type::Ref,
        );
        self.define_rti(c.clone(), typ);
        if constant {
            self.canonical_tearoff(c)
        } else {
            c
        }
    }

    /// Records the tear-off entry `symbol` of `fid` (`Module::tearoff_names`):
    /// the VM's name of the function (`C.` and `C.named` for a constructor)
    /// and whether it is static.
    pub(super) fn note_tearoff(&mut self, symbol: &str, fid: usize) {
        use dartforge_elements::model::FunctionKind;
        let f = &self.ctx.program.functions[fid];
        let constructor = f.factory
            || matches!(
                f.kind,
                FunctionKind::Constructor | FunctionKind::SyntheticConstructor
            );
        let name = self.ctx.symbol_name(f.name).to_string();
        let (name, is_static) = match f.class {
            Some(c) if constructor => (
                format!(
                    "{}.{name}",
                    self.ctx
                        .symbol_name(self.ctx.program.classes[c.0 as usize].name)
                ),
                true,
            ),
            Some(_) => (name, f.static_),
            None => (name, true),
        };
        self.tearoff_names
            .insert(symbol.to_string(), (name, is_static));
        if self.ctx.sends_messages && !is_static {
            let library = self.ctx.program.functions[fid].library;
            self.add_closure_place(symbol, library, String::new(), Vec::new());
        }
    }

    /// Records where the closures of the entry `symbol` come from
    /// (`Module::closure_places`).
    pub(super) fn add_closure_place(
        &mut self,
        symbol: &str,
        library: dartforge_elements::model::LibraryId,
        name: String,
        variables: Vec<String>,
    ) {
        let uri = &self.ctx.program.library(library).uri;
        let place = crate::hir::ClosurePlace {
            library: uri.replace(' ', "%20"),
            name,
            variables,
        };
        self.closure_places.insert(symbol.to_string(), place);
    }

    /// [`Self::add_closure_place`] of a closure of the program with the body `symbol`, which
    /// holds `captures` and, at a position among them, the receiver. Not of one that can only
    /// hold what every message carries.
    fn note_closure_place(
        &mut self,
        symbol: &str,
        entry: &str,
        captures: &[(SymbolId, super::locals::Local)],
        receiver: Option<usize>,
    ) {
        if receiver.is_none()
            && captures
                .iter()
                .all(|(_, l)| self.always_sent(l.static_type))
        {
            return;
        }
        let mut variables: Vec<String> = (captures.iter())
            .map(|(name, _)| self.ctx.symbol_name(*name).to_string())
            .collect();
        if let Some(at) = receiver {
            let parameter = self.this_extension.is_some() || self.this_ext_type.is_some();
            variables.insert(at, if parameter { "#this" } else { "this" }.to_string());
        }
        let library = self.ctx.program.unit(self.unit_id).library;
        let name = crate::hir::function_name(symbol, "");
        self.add_closure_place(entry, library, name, variables);
    }

    /// A value of the static type `t` is a number, a string or a `bool`, or null.
    fn always_sent(&self, t: Option<TypeId>) -> bool {
        use dartforge_types::table::Type as T;
        let core = self.ctx.core;
        t.is_some_and(|t| match self.ctx.table.get(self.ctx.erase(t)) {
            T::Interface { class, .. } => [
                core.int_class,
                core.double_class,
                core.num_class,
                core.bool_class,
                core.string_class,
            ]
            .contains(&Some(*class)),
            _ => false,
        })
    }

    /// The function `recv.m`, where `fid` is the `m` of the static type: that of the member
    /// that the class of the object has, which its `g:` entry makes. The VM tears off the
    /// same function whoever asks for it.
    pub fn method_tearoff(&mut self, recv: Operand, fid: usize, span: Span) -> Operand {
        if let Some(error) = self.interop_tearoff(fid, span) {
            return error;
        }
        if super::members::applications_of(self.ctx, fid) > 1 || self.tearoff_by_selector(fid) {
            let f = &self.ctx.program.functions[fid];
            let selector = super::sdk_source::selector_string(
                self.ctx,
                super::sdk_source::AccessKind::Read,
                self.ctx.symbol_name(f.name),
                f.library,
            );
            let recv = self.coerce(recv, Type::Ref);
            let c = self.call_by_selector(recv, selector, &[]);
            let signature = self.ctx.outline.functions[fid].signature;
            self.check_stranger_value(f.class, signature, &c);
            return c;
        }
        let implementation = self.single_implementation(fid).unwrap_or(fid);
        self.member_tearoff(recv, implementation, None)
    }

    /// The function bound to `recv` of the implementation `fid` itself (`super.m`, the
    /// `g:` entry of `m`), or of the member that the front end makes over it in a class
    /// whose interface makes more of it covariant (`made_over`), which its name has: on one
    /// object, each such member has more than the one of the superclass.
    pub(super) fn member_tearoff(
        &mut self,
        recv: Operand,
        fid: usize,
        made_over: Option<&super::typed_entry::MadeOver>,
    ) -> Operand {
        let recv = self.coerce(recv, Type::Ref);
        let mut symbol = self.target_symbol(fid);
        if let Some(m) = made_over {
            symbol.push_str(&format!("$cov{}", m.name()));
        }
        symbol.push_str("$tearm");
        let application_of = self.application_of;
        let c = self.bound_function(&recv, symbol, fid, &mut |e, receiver, args, desc| {
            e.application_of = application_of;
            e.made_over = made_over.cloned();
            let infos = e.function_params(fid);
            let types = e.type_parameter_count(fid);
            let vals = e.unpack_closure(&infos, args.clone(), desc.clone(), types)?;
            // The arguments checked as in the uniform entry (" of 'name'"), with the
            // receiver in place of `this`, before the direct call.
            let saved = (e.this_param.replace(receiver.clone()), e.enclosing_class);
            e.enclosing_class = e.ctx.program.functions[fid].class;
            e.check_entry_arguments(fid, &vals);
            (e.this_param, e.enclosing_class) = saved;
            // A generic method: the call's type arguments (the slot after the arguments; the
            // bounds without them) and the parameters, in the order of the entry.
            if e.generic_function(fid) {
                let own = e.slot_tuple(&args, &desc);
                let t = e.tuple_or_bounds_of(fid, own.clone(), &receiver);
                let object = Some(receiver.clone());
                e.check_method_type_arguments(fid, &vals, object, t.clone(), Some(own), false);
                e.armed_tuple = Some(t);
            }
            let evaluated: Vec<Evaluated> = (e.ctx.outline.functions[fid].parameters.iter())
                .zip(vals)
                .map(|(p, v)| {
                    let named = p.kind == ParameterKind::Named;
                    (p.external_name.filter(|_| named), v)
                })
                .collect();
            let args = e.match_args(fid, &evaluated);
            Some(e.call_direct(fid, Some(receiver), args))
        });
        let covariant = made_over.map(|m| m.parameters()).unwrap_or_default();
        self.define_method_tearoff_rti(c.clone(), fid, recv, &covariant);
        c
    }

    /// The `toString` of `recv` as a function, where no declaration has the text that
    /// `text` makes: that of an enum, of a `Type`, of a record with names and of a stack
    /// trace. `symbol` names the entry of the function.
    pub(super) fn text_tearoff(
        &mut self,
        recv: Operand,
        symbol: &str,
        text: &dyn Fn(&mut Self, Operand) -> Operand,
    ) -> Operand {
        let recv = self.coerce(recv, Type::Ref);
        let member = super::sdk_source::object_to_string(self.ctx);
        let fid = member.expect("`Object` has `toString`");
        let symbol = format!("{symbol}$tearm");
        let c = self.bound_function(&recv, symbol, fid, &mut |e, receiver, args, desc| {
            e.unpack_closure(&[], args, desc, 0)?;
            Some(text(e, receiver))
        });
        self.define_method_tearoff_rti(c.clone(), fid, recv, &[]);
        c
    }

    /// A closure over `recv` with the entry `symbol`, whose `body` gets the object, the
    /// arguments and their descriptor, and gives what the call returns (`None` where they
    /// do not match). It has the name of `fid`.
    pub(super) fn bound_function(
        &mut self,
        recv: &Operand,
        symbol: String,
        fid: usize,
        body: &mut dyn FnMut(&mut Self, Operand, Operand, Operand) -> Option<Operand>,
    ) -> Operand {
        self.note_tearoff(&symbol, fid);
        if self.ctx.arc_memory {
            self.arc_shared_functions.insert(symbol.clone());
        }
        if self.done_entries.insert(symbol.clone()) {
            let name = self.ctx.symbol_name(self.ctx.program.functions[fid].name);
            let (unit, name) = (self.unit_id, name.to_string());
            let mut e = FnBuilder::new(self.ctx, unit, symbol.clone(), name, Type::Ref);
            let closure = Operand::Val(e.add_param("closure".to_string(), Type::Ref));
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            let env = e.closure_context(closure);
            let receiver = e.emit(Instruction::EnvGet { env, index: 0 }, Type::Ref);
            if let Some(r) = body(&mut e, receiver, args, desc)
                && !e.is_terminated()
            {
                let r = if matches!(e.operand_type(&r), Type::Void) {
                    Operand::Constant(Constant::Null)
                } else {
                    e.coerce(r, Type::Ref)
                };
                e.terminate(Terminator::Return(Some(r)));
            }
            self.absorb(e);
        }
        let values = vec![recv.clone()];
        let env = self.emit(Instruction::AllocEnv { values }, Type::Ref);
        let code_symbol = symbol;
        self.emit(Instruction::AllocClosure { code_symbol, env }, Type::Ref)
    }

    /// The function `o.m` may not be that of `fid`: an abstract member, one overridden in
    /// the program, an open SDK member, or one over which a subclass has a member that
    /// checks more parameters. Every class has the selector table (source SDK).
    fn tearoff_by_selector(&self, fid: usize) -> bool {
        use super::sdk_source::{Implementation, closed_member, implementations};
        let f = &self.ctx.program.functions[fid];
        let Some(cid) = f.class else { return false };
        if f.static_ || self.single_implementation(fid).is_some() {
            return false;
        }
        let name = self.ctx.symbol_name(f.name).to_string();
        !closed_member(self.ctx, cid, &name)
            || implementations(self.ctx, cid, &name)[..] != [Implementation::Function(fid)]
            || (self.ctx.subtypes(cid).iter())
                .any(|&c| super::typed_entry::covariance_stub(self.ctx, c, fid))
    }

    /// What a name without a resolution (closure body) is through the lexical scope,
    /// after the locals: a member of the enclosing class (going up the
    /// superclasses of the program), otherwise the scope of the library. Returns the
    /// resolution that inference would have stored, for the usual paths.
    pub fn resolve_by_name(&self, sym: SymbolId) -> Option<dartforge_types::resolved::Resolved> {
        use dartforge_types::resolved::{MemberRef, Resolved};
        // A type variable hides the members and the declarations around it.
        if self.type_variable_recipe(sym).is_some() {
            return None;
        }
        // In the body of an extension, its members come before those of the
        // `on` type (the lexical scope of the extension encloses the body).
        if let Some((e, _)) = self.this_extension {
            let x = &self.ctx.program.extensions[e.0 as usize];
            if let Some(&f) = x
                .instance_members
                .get(&sym)
                .or_else(|| x.static_members.get(&sym))
            {
                return Some(Resolved::ExtensionMember {
                    extension: e,
                    member: f,
                });
            }
        }
        // In the body of an extension type, its members (and those of the extension
        // types it implements).
        if let Some(r) = self.member_te_by_name(sym) {
            return Some(r);
        }
        for c in self
            .enclosing_class
            .map(|c| crate::lower::members::linearization(self.ctx, c))
            .unwrap_or_default()
        {
            let class = &self.ctx.program.classes[c.0 as usize];
            if !self.ctx.compiled_library(class.library) {
                break;
            }
            // A private name of another library is not in this scope.
            if !self.ctx.names_member_of(sym, self.library(), class.library) {
                continue;
            }
            if let Some(&f) = class
                .instance_members
                .get(&sym)
                .or_else(|| class.static_members.get(&sym))
            {
                return Some(Resolved::Member {
                    class: c,
                    member: MemberRef::Function(f),
                    via_super: false,
                });
            }
            if let Some(&v) = class
                .fields
                .iter()
                .find(|&&v| self.ctx.program.variables[v.0 as usize].name == sym)
            {
                return Some(Resolved::Member {
                    class: c,
                    member: MemberRef::Variable(v),
                    via_super: false,
                });
            }
            // The constants of an `enum` are its static members, but the
            // model keeps them separately (`enum_constants`): `case forward:` in the
            // body of the enum itself is the constant pattern `Direction.forward`.
            if let Some(v) = enum_constant(self.ctx, c, sym) {
                return Some(Resolved::Member {
                    class: c,
                    member: MemberRef::Variable(v),
                    via_super: false,
                });
            }
        }
        // In a static member, the statics of the class that declares it.
        if self.enclosing_class.is_none()
            && let Some(c) = self.member_class
        {
            let class = &self.ctx.program.classes[c.0 as usize];
            if let Some(&f) = class.static_members.get(&sym) {
                return Some(Resolved::Member {
                    class: c,
                    member: MemberRef::Function(f),
                    via_super: false,
                });
            }
            if let Some(&v) = class.fields.iter().find(|&&v| {
                let var = &self.ctx.program.variables[v.0 as usize];
                var.static_ && var.name == sym
            }) {
                return Some(Resolved::Member {
                    class: c,
                    member: MemberRef::Variable(v),
                    via_super: false,
                });
            }
            if let Some(v) = enum_constant(self.ctx, c, sym) {
                return Some(Resolved::Member {
                    class: c,
                    member: MemberRef::Variable(v),
                    via_super: false,
                });
            }
        }
        let lib = self.ctx.program.unit(self.unit_id).library;
        let b = self.ctx.program.lookup(lib, sym)?;
        b.getter.or(b.setter).map(Resolved::Element)
    }

    /// Reads a name without a resolution that is not a local (see `resolve_by_name`).
    pub fn read_unresolved_name(&mut self, sym: SymbolId, span: Span) -> Option<Operand> {
        use dartforge_types::resolved::Resolved;
        match self.resolve_by_name(sym)? {
            r @ Resolved::Member { .. } if self.resolved_member_te(Some(&r)).is_some() => {
                let m = self.resolved_member_te(Some(&r))?;
                let this = self
                    .this_param
                    .clone()
                    .unwrap_or(Operand::Constant(Constant::Null));
                let receiver = self.implicit_receiver();
                Some(self.read_member_te(this, m, receiver, span))
            }
            Resolved::Member { member, .. } => Some(self.read_implicit_member(member, span)),
            Resolved::Element(el) => Some(self.read_element(el, span)),
            Resolved::ExtensionMember { member, .. } => {
                let this = self
                    .this_param
                    .clone()
                    .unwrap_or(Operand::Constant(Constant::Null));
                let receiver = self.implicit_receiver();
                Some(self.read_extension(this, member.0 as usize, receiver, span))
            }
            _ => None,
        }
    }

    /// `f<T…>`: the closure of a generic function with the type arguments
    /// fixed (`tuple`, in the environment). The entry builds the tuple and calls the
    /// function; the reified type is that of the instantiation (`typ`, static).
    /// `constant`: one object for all of them, when the type arguments have no
    /// type variables.
    pub fn instantiated_tearoff(
        &mut self,
        fid: usize,
        tuple: &super::rti::Recipe,
        typ: Option<TypeId>,
        constant: bool,
    ) -> Operand {
        let target = super::symbol_of(self.ctx, fid);
        let symbol_ent = format!("{target}$teari");
        self.note_tearoff(&symbol_ent, fid);
        if !self.done_entries.contains(&symbol_ent) {
            self.done_entries.insert(symbol_ent.clone());
            let infos = self.function_params(fid);
            let name = self
                .ctx
                .symbol_name(self.ctx.program.functions[fid].name)
                .to_string();
            let mut e = FnBuilder::new(self.ctx, self.unit_id, symbol_ent.clone(), name, Type::Ref);
            let clo = Operand::Val(e.add_param("closure".to_string(), Type::Ref));
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            let env = e.closure_context(clo);
            let t = e.emit(Instruction::EnvGet { env, index: 0 }, Type::I64);
            if let Some(vals) = e.unpack_closure(&infos, args, desc, 0) {
                // The arguments of a dynamic call, checked as in the
                // VM (" of 'name'") before being converted; those whose type
                // mentions the function's type parameters, with the fixed
                // type arguments.
                e.check_entry_arguments(fid, &vals);
                e.check_method_type_arguments(fid, &vals, None, t.clone(), None, false);
                let reprs: Vec<Type> = self.ctx.outline.functions[fid]
                    .parameters
                    .iter()
                    .map(|p| e.repr(p.ty))
                    .collect();
                let vals: Vec<Operand> = vals
                    .into_iter()
                    .zip(reprs)
                    .map(|(v, r)| e.coerce(v, r))
                    .collect();
                e.armed_tuple = Some(t);
                let r = e.call_direct(fid, None, vals);
                let r = if matches!(e.operand_type(&r), Type::Void) {
                    Operand::Constant(Constant::Null)
                } else {
                    e.coerce(r, Type::Ref)
                };
                e.terminate(Terminator::Return(Some(r)));
            }
            self.absorb(e);
        }
        // The tuple goes raw (`I64`), as the entry reads it (`EnvGet` in `I64`).
        let constant = constant && !tuple.variables;
        let tuple = self.recipe_rti(tuple);
        let tuple = self.coerce(tuple, Type::I64);
        let env = self.emit(
            Instruction::AllocEnv {
                values: vec![tuple],
            },
            Type::Ref,
        );
        let c = self.emit(
            Instruction::AllocClosure {
                code_symbol: symbol_ent,
                env,
            },
            Type::Ref,
        );
        self.define_instantiation_rti(c.clone(), fid, typ);
        if constant {
            self.canonical_tearoff(c)
        } else {
            c
        }
    }

    /// The constant that the instantiated tear-off `c` of a static function is: one
    /// per function and type arguments (`identical(f<int>, f<int>)`). Type arguments
    /// with type variables make no constant, and each evaluation a closure.
    pub(super) fn canonical_tearoff(&mut self, c: Operand) -> Operand {
        self.emit(
            Instruction::CallRuntime {
                name: "dartforge_canonical_tearoff".to_string(),
                args: vec![(c, Type::Ref)],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// `C<T…>.new`: like `constructor_tearoff`, with the type of the object
    /// (`object`, `C<T…>`) and the tuple of the class (`tuple`, for a factory)
    /// in the environment.
    pub fn instantiated_constructor_tearoff(
        &mut self,
        fid: usize,
        concrete: Option<dartforge_elements::model::ClassId>,
        object: &super::rti::Recipe,
        tuple: &super::rti::Recipe,
        typ: Option<TypeId>,
        span: Span,
    ) -> Operand {
        if let Some(error) = self.interop_tearoff(fid, span) {
            return error;
        }
        let target = self.constructor_tearoff_target(fid, concrete);
        let symbol_ent = format!("{target}$teari");
        self.note_constructor_tearoff(&symbol_ent, fid, concrete);
        if !self.done_entries.contains(&symbol_ent) {
            self.done_entries.insert(symbol_ent.clone());
            let infos = self.function_params(fid);
            let name = self
                .ctx
                .symbol_name(self.ctx.program.functions[fid].name)
                .to_string();
            let mut e = FnBuilder::new(self.ctx, self.unit_id, symbol_ent.clone(), name, Type::Ref);
            let clo = Operand::Val(e.add_param("closure".to_string(), Type::Ref));
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            let env = e.closure_context(clo);
            let obj = e.emit(
                Instruction::EnvGet {
                    env: env.clone(),
                    index: 0,
                },
                Type::I64,
            );
            let t = e.emit(Instruction::EnvGet { env, index: 1 }, Type::I64);
            if let Some(vals) = e.unpack_closure(&infos, args, desc, 0) {
                let class = concrete.or(self.ctx.program.functions[fid].class);
                let saved = e.type_tuple.replace(t.clone());
                let class_args = class_tuple_args(self.ctx, class);
                e.check_constructor_arguments(fid, concrete, &class_args, &vals);
                e.type_tuple = saved;
                let evaluated: Vec<Evaluated> = self.ctx.outline.functions[fid]
                    .parameters
                    .iter()
                    .zip(vals)
                    .map(|(p, v)| {
                        (
                            if p.kind == ParameterKind::Named {
                                p.external_name
                            } else {
                                None
                            },
                            v,
                        )
                    })
                    .collect();
                e.concrete_class = concrete;
                let r = e.instantiate_evaluated_with_rti(
                    dartforge_elements::model::FunctionElementId(fid as u32),
                    &evaluated,
                    span,
                    Some(obj),
                    Some(t),
                );
                let r = e.coerce(r, Type::Ref);
                e.terminate(Terminator::Return(Some(r)));
            }
            self.absorb(e);
        }
        // The type of the object and the tuple go raw (`I64`), as the entry reads them.
        let constant = !tuple.variables;
        let object = self.recipe_rti(object);
        let object = self.coerce(object, Type::I64);
        let tuple = self.recipe_rti(tuple);
        let tuple = self.coerce(tuple, Type::I64);
        let env = self.emit(
            Instruction::AllocEnv {
                values: vec![object, tuple],
            },
            Type::Ref,
        );
        let c = self.emit(
            Instruction::AllocClosure {
                code_symbol: symbol_ent,
                env,
            },
            Type::Ref,
        );
        self.define_instantiation_rti(c.clone(), fid, typ);
        if constant {
            self.canonical_tearoff(c)
        } else {
            c
        }
    }

    /// The reified type of an instantiated tear-off: the static type of the
    /// expression (the signature with the type arguments applied); without
    /// it, the declared signature.
    fn define_instantiation_rti(&mut self, clo: Operand, fid: usize, typ: Option<TypeId>) {
        match typ {
            Some(t) if matches!(self.ctx.table.get(t), dartforge_types::table::Type::Function { type_params, .. } if type_params.is_empty()) =>
            {
                let r = self.tearoff_type_recipe(t, fid);
                let r = self.recipe_rti(&r);
                self.define_rti(clo, r);
            }
            _ => self.define_tearoff_rti(clo, fid, None),
        }
    }

    /// The resolution of an expression, or (an identifier without a resolution, as
    /// in a closure body) that of the name through the lexical scope.
    pub fn resolution_or_name(
        &self,
        ast: &ast::Ast,
        e: ast::ExprId,
    ) -> Option<dartforge_types::resolved::Resolved> {
        if let Some(r) = self.ctx.get_resolved(self.unit_id, e).cloned() {
            return Some(r);
        }
        match &ast.expr(e).kind {
            ast::ExprKind::Identifier(n) if self.lookup_local(n.sym).is_none() => {
                self.resolve_by_name(n.sym)
            }
            _ => None,
        }
    }

    /// The generic function (top-level or static, of the program) that `target`
    /// names, for `target<T…>`.
    pub fn target_generic_function(&self, ast: &ast::Ast, target: ast::ExprId) -> Option<usize> {
        use dartforge_types::resolved::{MemberRef, Resolved};
        let fid = match self.resolution_or_name(ast, target)? {
            Resolved::Element(dartforge_elements::model::Element::Function(f)) => f.0 as usize,
            Resolved::Member {
                member: MemberRef::Function(f),
                ..
            } => f.0 as usize,
            // A static member of an extension (`E.staticMethod<int>`).
            Resolved::ExtensionMember { member, .. }
                if self.ctx.program.functions[member.0 as usize].static_ =>
            {
                member.0 as usize
            }
            _ => return None,
        };
        let f = &self.ctx.program.functions[fid];
        let free = f.class.is_none() || f.static_;
        (free
            && f.variable.is_none()
            && f.kind == dartforge_elements::model::FunctionKind::Function
            && self.generic_function(fid))
        .then_some(fid)
    }

    /// The recipes of the written type arguments (`<int, T>`), joined by
    /// commas (`dynamic` for what does not resolve).
    pub fn type_argument_recipes(&self, args: &[ast::TypeId]) -> super::rti::Recipe {
        let mut r = super::rti::Recipe {
            text: String::new(),
            variables: false,
        };
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                r.text.push(',');
            }
            match self.written_recipe(*a) {
                Some(x) => {
                    r.text.push_str(&x.text);
                    r.variables |= x.variables;
                }
                None => r.text.push('D'),
            }
        }
        r
    }

    /// Constructor tear-off (`C.new`, `C.name`): canonical, and the entry
    /// builds the object with the received arguments.
    /// Generic tear-off of the constructor `fid` of the class `c` through the alias
    /// `alias`, a function of the alias's own, whose static type
    /// is `C<A…> Function<P…>(…)` (`ty`, the `P`s in `params`, the `A`s in
    /// `args`): the call passes the `P`s in the hidden slot, and the object is born
    /// `C<A…>` with `P` replaced by them (`typedef F<T> = C<int, T>`
    /// gives `C<int, T>`).
    #[allow(clippy::too_many_arguments)]
    pub fn generic_constructor_tearoff(
        &mut self,
        fid: usize,
        c: dartforge_elements::model::ClassId,
        alias: dartforge_elements::model::TypedefId,
        params: &[dartforge_types::table::TypeParamId],
        args: &[TypeId],
        typ: TypeId,
        span: Span,
    ) -> Operand {
        if let Some(error) = self.interop_tearoff(fid, span) {
            return error;
        }
        // `c` is a mixin application when the constructor is not its own.
        let concrete = (self.ctx.program.functions[fid].class != Some(c)).then_some(c);
        let vars: Vec<String> = (0..params.len()).map(|i| format!("M{i}")).collect();
        let strings: Vec<String> = args
            .iter()
            .map(|a| self.type_recipe_with(*a, params, &vars).text)
            .collect();
        let string_object = match strings.as_slice() {
            [] => format!("C{}", self.ctx.id_rti(c)),
            _ => format!("C{}<{}>", self.ctx.id_rti(c), strings.join(",")),
        };
        let tuple_text = format!("L<{}>", strings.join(","));
        let target = self.constructor_tearoff_target(fid, concrete);
        let symbol_ent = format!("{target}$tear{}", self.alias_suffix(alias));
        let name = self.alias_tearoff_name(alias, self.ctx.program.functions[fid].name);
        self.tearoff_names.insert(symbol_ent.clone(), (name, true));
        if !self.done_entries.contains(&symbol_ent) {
            self.done_entries.insert(symbol_ent.clone());
            let infos = self.function_params(fid);
            let name = self
                .ctx
                .symbol_name(self.ctx.program.functions[fid].name)
                .to_string();
            let mut e = FnBuilder::new(self.ctx, self.unit_id, symbol_ent.clone(), name, Type::Ref);
            e.add_param("closure".to_string(), Type::Ref);
            let a = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let d = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            if let Some(vals) = e.unpack_closure(&infos, a.clone(), d.clone(), params.len()) {
                let own = e.slot_tuple(&a, &d);
                e.constructor_type_arguments(own, params);
                e.check_constructor_arguments(fid, concrete, &strings, &vals);
                let evaluated: Vec<Evaluated> = self.ctx.outline.functions[fid]
                    .parameters
                    .iter()
                    .zip(vals)
                    .map(|(p, v)| {
                        (
                            if p.kind == ParameterKind::Named {
                                p.external_name
                            } else {
                                None
                            },
                            v,
                        )
                    })
                    .collect();
                let object = e.recipe_rti(&super::rti::Recipe {
                    text: string_object.clone(),
                    variables: true,
                });
                let tuple = e.recipe_rti(&super::rti::Recipe {
                    text: tuple_text.clone(),
                    variables: true,
                });
                e.concrete_class = concrete;
                let r = e.instantiate_evaluated_with_rti(
                    dartforge_elements::model::FunctionElementId(fid as u32),
                    &evaluated,
                    span,
                    Some(object),
                    Some(tuple),
                );
                let r = e.coerce(r, Type::Ref);
                e.terminate(Terminator::Return(Some(r)));
            }
            self.absorb(e);
        }
        let t = self.emit(
            Instruction::TearOff {
                code_symbol: symbol_ent,
            },
            Type::Ref,
        );
        // The signature is the static type (the generic function).
        let r = self.tearoff_type_recipe(typ, fid);
        let rti = self.recipe_rti(&r);
        self.define_rti(t.clone(), rti);
        t
    }

    /// Generic tear-off without instantiation (`final f = C.new;`): the signature
    /// is the static type, the generic function (`<Y0>(Y0) => C<Y0>` in the VM), not
    /// that of the constructor with the class parameters as `dynamic`.
    ///
    /// That of a constructor a mixin application forwards is always the static
    /// type: the constructor's own signature returns the superclass.
    pub fn tearoff_generic_signature(
        &mut self,
        t: &Operand,
        fid: usize,
        concrete: Option<dartforge_elements::model::ClassId>,
        e: ast::ExprId,
    ) {
        if let Some(typ) = self.ctx.get_type(self.unit_id, e)
            && matches!(self.ctx.table.get(typ), dartforge_types::table::Type::Function { type_params, .. } if concrete.is_some() || !type_params.is_empty())
        {
            let r = self.tearoff_type_recipe(typ, fid);
            let rti = self.recipe_rti(&r);
            self.define_rti(t.clone(), rti);
        }
    }

    /// The symbol a constructor tear-off derives its entry from: the
    /// constructor's, or — forwarded by the mixin application `concrete` — its
    /// path in `concrete` (`df.<library>.B.new`), which names no function.
    fn constructor_tearoff_target(
        &self,
        fid: usize,
        concrete: Option<dartforge_elements::model::ClassId>,
    ) -> String {
        match concrete {
            Some(c) => super::forwarded_constructor_symbol(self.ctx, fid, c),
            None => super::symbol_of(self.ctx, fid),
        }
    }

    /// [`Self::note_tearoff`] of a constructor, named by the class it creates.
    fn note_constructor_tearoff(
        &mut self,
        symbol: &str,
        fid: usize,
        concrete: Option<dartforge_elements::model::ClassId>,
    ) {
        self.note_tearoff(symbol, fid);
        if let Some(c) = concrete {
            let class = self
                .ctx
                .symbol_name(self.ctx.program.classes[c.0 as usize].name);
            let name = self.ctx.symbol_name(self.ctx.program.functions[fid].name);
            self.tearoff_names
                .insert(symbol.to_string(), (format!("{class}.{name}"), true));
        }
    }

    pub fn constructor_tearoff(
        &mut self,
        fid: usize,
        concrete: Option<dartforge_elements::model::ClassId>,
        span: Span,
    ) -> Operand {
        if let Some(error) = self.interop_tearoff(fid, span) {
            return error;
        }
        let target = self.constructor_tearoff_target(fid, concrete);
        let symbol_ent = format!("{target}$tear");
        self.note_constructor_tearoff(&symbol_ent, fid, concrete);
        if self.ctx.arc_memory {
            self.arc_shared_functions.insert(symbol_ent.clone());
        }
        if !self.done_entries.contains(&symbol_ent) {
            self.done_entries.insert(symbol_ent.clone());
            let infos = self.function_params(fid);
            let name = self
                .ctx
                .symbol_name(self.ctx.program.functions[fid].name)
                .to_string();
            let mut e = FnBuilder::new(self.ctx, self.unit_id, symbol_ent.clone(), name, Type::Ref);
            e.add_param("closure".to_string(), Type::Ref);
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            // Constructor of a generic class: the tear-off is a generic
            // function in the class parameters (`C<T> Function<T>()`),
            // and the type arguments of the call come in the hidden slot.
            let class = concrete.or(self.ctx.program.functions[fid].class);
            let vars = class_tuple_args(self.ctx, class);
            if let Some(vals) = e.unpack_closure(&infos, args.clone(), desc.clone(), vars.len()) {
                let tuple = class.filter(|_| !vars.is_empty()).map(|c| {
                    let own = e.slot_tuple(&args, &desc);
                    let params = &self.ctx.outline.classes[c.0 as usize].type_params;
                    e.constructor_type_arguments(own, params)
                });
                e.check_constructor_arguments(fid, concrete, &vars, &vals);
                let evaluated: Vec<Evaluated> = self.ctx.outline.functions[fid]
                    .parameters
                    .iter()
                    .zip(vals)
                    .map(|(p, v)| {
                        (
                            if p.kind == ParameterKind::Named {
                                p.external_name
                            } else {
                                None
                            },
                            v,
                        )
                    })
                    .collect();
                e.concrete_class = concrete;
                let r = match class.zip(tuple) {
                    Some((c, tuple)) => {
                        let object = e.recipe_rti(&super::rti::Recipe {
                            text: format!("C{}<{}>", self.ctx.id_rti(c), vars.join(",")),
                            variables: true,
                        });
                        e.instantiate_evaluated_with_rti(
                            dartforge_elements::model::FunctionElementId(fid as u32),
                            &evaluated,
                            span,
                            Some(object),
                            Some(tuple),
                        )
                    }
                    None => e.instantiate_evaluated(
                        dartforge_elements::model::FunctionElementId(fid as u32),
                        &evaluated,
                        span,
                    ),
                };
                let r = e.coerce(r, Type::Ref);
                e.terminate(Terminator::Return(Some(r)));
            }
            self.absorb(e);
        }
        let t = self.emit(
            Instruction::TearOff {
                code_symbol: symbol_ent,
            },
            Type::Ref,
        );
        // The constructor is also a reified function. Without the signature, the
        // `current as E` of ListIterator rejects a tear-off kept in a
        // `List<C Function()>` when E starts being propagated by the SDK.
        self.define_tearoff_rti(t.clone(), fid, None);
        t
    }
}

/// The type parameters of `class` read from the current tuple, in order.
fn class_tuple_args(
    ctx: &crate::context::Context,
    class: Option<dartforge_elements::model::ClassId>,
) -> Vec<String> {
    let n = class
        .and_then(|c| ctx.outline.classes.get(c.0 as usize))
        .map_or(0, |d| d.type_params.len());
    (0..n).map(|i| format!("M{i}")).collect()
}

/// The constant `sym` of the `enum` `c`, if `c` is an enum and declares it.
fn enum_constant(
    ctx: &crate::context::Context,
    c: dartforge_elements::model::ClassId,
    sym: SymbolId,
) -> Option<dartforge_elements::model::VariableId> {
    ctx.program.classes[c.0 as usize]
        .enum_constants
        .iter()
        .copied()
        .find(|v| ctx.program.variables[v.0 as usize].name == sym)
}
