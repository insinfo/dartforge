//! Local variables: lexical scope and `alloca` in the representation of the type (R6),
//! and the variables captured by closures (P1).
//!
//! Before, a local was an `alloca i64` created where the declaration appeared (in
//! the middle of a loop, the `alloca` grew the stack on every iteration) and a single map
//! by name: a block that shadowed `current` overwrote the outer `current`
//! forever, and the variable of a `for (var i = 0; …; i++)` did not even have an
//! `alloca` — the `i++` replaced the SSA value in the map, and the loop condition,
//! lowered before, kept reading the `0` of the entry.
//!
//! A variable captured by a closure and **assigned** at some point
//! (`capture.rs` decides, before lowering the function) lives in a heap `Cell`: the
//! `alloca` keeps the handle of the cell, and whoever reads or writes goes through it — the
//! closure sees the write made after the capture, and its write is seen
//! from outside. Captured and never assigned, it is copied into the environment of the
//! closure at creation. Inside the closure, the outer variable is a position of the
//! environment (`Environment`), with the handle of the cell or the copy.

use super::fn_builder::FnBuilder;
use crate::hir::*;
use dartforge_elements::model::{ClassId, UnitId};
use dartforge_frontend::ast::ExprId;
use dartforge_intern::SymbolId;
use std::collections::HashMap;
use std::rc::Rc;

/// Semantic identity preserved when removing/restoring switch cases.
/// Zero is the invocation; the other IDs are not reusable depths.
#[derive(Debug, Clone)]
pub(super) struct LocalScope {
    pub id: u32,
    locals: HashMap<SymbolId, Local>,
    /// The names of `locals`, in the order they were bound.
    order: Vec<SymbolId>,
    /// `Finalizable` variables that no name reaches any more and that are still in
    /// scope: two parameters called `_`, the `this.x` in the body of a constructor.
    unnamed: Vec<Local>,
    /// The local constants visible where the scope was opened: those that come
    /// back when it closes.
    outer_consts: LocalConsts,
}

impl LocalScope {
    pub(super) fn new(id: u32) -> Self {
        Self {
            id,
            locals: HashMap::new(),
            order: Vec::new(),
            unnamed: Vec::new(),
            outer_consts: LocalConsts::default(),
        }
    }

    fn bind(&mut self, sym: SymbolId, local: Local) {
        match self.locals.insert(sym, local) {
            None => self.order.push(sym),
            Some(old) => self.keep_unnamed(old),
        }
    }

    fn unbind(&mut self, sym: SymbolId) {
        if let Some(local) = self.locals.remove(&sym) {
            self.order.retain(|&name| name != sym);
            self.keep_unnamed(local);
        }
    }

    fn keep_unnamed(&mut self, local: Local) {
        if local.outlives_its_uses() {
            self.unnamed.push(local);
        }
    }

    /// The variables that live to the end of this scope, in a fixed order.
    fn finalizables(&self) -> impl Iterator<Item = &Local> {
        let named = self.order.iter().map(move |name| &self.locals[name]);
        self.unnamed
            .iter()
            .chain(named)
            .filter(|l| l.outlives_its_uses())
    }
}

/// The local `const`s visible at a point, from the innermost to the outermost
/// one. Each declaration keeps the list as it was before it, which is where its
/// initializer is evaluated: another constant of the same name declared later or
/// in an inner block does not change it.
#[derive(Debug, Clone, Default)]
pub struct LocalConsts(Option<Rc<LocalConst>>);

/// A declaration in [`LocalConsts`].
#[derive(Debug)]
pub struct LocalConst {
    name: SymbolId,
    /// The canonical key (`None` when only the execution knows the value) and the
    /// initializer; `None` for a variable, which hides the constant declared
    /// outside.
    value: Option<(Option<String>, ExprId)>,
    /// The constants visible in the initializer.
    pub outer: LocalConsts,
}

impl LocalConst {
    pub fn key(&self) -> Option<&str> {
        self.value.as_ref().expect("visible constant").0.as_deref()
    }

    pub fn initializer(&self) -> ExprId {
        self.value.as_ref().expect("visible constant").1
    }
}

impl LocalConsts {
    /// The constant that `name` denotes here.
    pub fn get(&self, name: SymbolId) -> Option<&LocalConst> {
        let mut at = self;
        while let Some(c) = &at.0 {
            if c.name == name {
                return c.value.is_some().then_some(&**c);
            }
            at = &c.outer;
        }
        None
    }

    fn push(&mut self, name: SymbolId, value: Option<(Option<String>, ExprId)>) {
        let outer = std::mem::take(self);
        self.0 = Some(Rc::new(LocalConst { name, value, outer }));
    }
}

/// A scope taken out of the function while the other cases of a `switch` are
/// lowered, with the constants visible inside it.
#[derive(Clone)]
pub(super) struct ClosedScope {
    scope: LocalScope,
    consts: LocalConsts,
}

impl std::ops::Deref for ClosedScope {
    type Target = LocalScope;
    fn deref(&self) -> &Self::Target {
        &self.scope
    }
}

impl std::ops::Deref for LocalScope {
    type Target = HashMap<SymbolId, Local>;
    fn deref(&self) -> &Self::Target {
        &self.locals
    }
}

/// Where a visible local lives.
#[derive(Debug, Clone)]
pub enum Mode {
    /// An `alloca` in the representation of the local.
    Memory(Operand),
    /// An already computed immutable value (the parameter of a closure lowered
    /// inline by the frozen code of `sdk_por_nome.rs`).
    Value(Operand),
    /// A `Ref` `alloca` with the handle of the cell that keeps the value.
    Cell(Operand),
    /// Position `index` of the environment of the current closure (`env`); with
    /// `cell`, what is there is the handle of the cell.
    Environment {
        env: Operand,
        index: usize,
        cell: bool,
    },
}

/// A visible local.
#[derive(Debug, Clone)]
pub struct Local {
    pub mode: Mode,
    pub ty: Type,
    /// Dart type before erasing the representation, for lexical obligations
    /// like Finalizable. None indicates information not supplied yet; it does not
    /// prove the absence of the obligation. Captures preserve the original TypeId.
    pub static_type: Option<dartforge_types::TypeId>,
    /// Classification of the lexical obligation, which the fences of
    /// [`FnBuilder::fence_scopes`] fulfil. None still requires proof.
    pub finalizable: Option<bool>,
    /// Scope of this binding, assigned when inserting it into the current body.
    /// Captures preserve the original type, but not the scope of another function.
    /// It is neither a proof of cleanup nor an owner occurrence.
    pub scope: u32,
    /// Offset of the name in the declaration (the key of `capture.rs`); `None` for
    /// those bound by value.
    pub offset: Option<usize>,
    /// Where its declaration starts, also for what a closure captured, which has no
    /// `offset`: a closure holds its captures in this order. The last place for a local
    /// of the compiler.
    pub declared: usize,
    /// The level of its scope ([`FnBuilder::level`]).
    pub level: u32,
    /// A mark separate from the value, since zero/null are legitimate assignments.
    pub late: Option<LateLocal>,
}

impl Local {
    /// The object of the variable lives to the end of its scope (`dart:ffi`,
    /// `Finalizable`). So does one whose type could not be classified; a variable
    /// without a static type belongs to the compiler.
    fn outlives_its_uses(&self) -> bool {
        self.ty == Type::Ref
            && self
                .finalizable
                .unwrap_or_else(|| self.static_type.is_some())
    }

    /// The variable lives in a heap cell.
    pub(super) fn lives_in_cell(&self) -> bool {
        matches!(
            self.mode,
            Mode::Cell(_) | Mode::Environment { cell: true, .. }
        )
    }

    /// Whether both are the same variable, seen from the same function: two
    /// variables of one name are not, nor are two that hold the same value.
    pub(super) fn same_variable(&self, other: &Local) -> bool {
        self.offset == other.offset
            && match (&self.mode, &other.mode) {
                (Mode::Memory(a), Mode::Memory(b))
                | (Mode::Value(a), Mode::Value(b))
                | (Mode::Cell(a), Mode::Cell(b)) => a == b,
                (
                    Mode::Environment { env, index, .. },
                    Mode::Environment {
                        env: other_env,
                        index: other_index,
                        ..
                    },
                ) => env == other_env && index == other_index,
                _ => false,
            }
    }
}

#[derive(Debug, Clone)]
pub struct LateLocal {
    pub initialized: Operand,
    /// `true`: `initialized` is a heap `Cell` and uses index -1 in the
    /// side table; `false`: it is an `alloca i8` of this function.
    pub cell: bool,
    pub final_: bool,
    pub name: String,
    pub initializer: Option<LateInitializer>,
}

/// The initializer of a `late` local, which runs where the variable is first
/// read: its names are those of the declaration, not those visible there.
#[derive(Debug, Clone)]
pub struct LateInitializer {
    pub unit: UnitId,
    pub expression: ExprId,
    /// The locals its free names denote.
    pub names: Rc<Vec<(SymbolId, Local)>>,
    /// The locals that running it may write, itself or through what it reads and
    /// calls ([`FnBuilder::written_through`]), as the function of the declaration
    /// sees them: from inside a closure they are in cells.
    pub writes: Rc<Vec<Local>>,
    /// The local constants visible at the declaration.
    pub consts: LocalConsts,
    /// How many entries of `local_params` are visible at the declaration: those
    /// after them belong to functions inside its scope.
    pub type_params: usize,
    /// It reads the receiver ([`super::capture::Free::receiver`]).
    pub receiver: bool,
    /// One level further in than the declaration, wherever the first read is
    /// ([`FnBuilder::level`]).
    pub level: u32,
}

/// Adds to `captures` the locals that the initializers of the `late` ones read:
/// whoever may run an initializer needs them, but does not see their names.
pub(super) fn add_late_dependencies(captures: &mut Vec<(SymbolId, Local)>) {
    let mut k = 0;
    while k < captures.len() {
        let init = captures[k].1.late.as_ref();
        if let Some(names) = init
            .and_then(|l| l.initializer.as_ref())
            .map(|i| i.names.clone())
        {
            for (s, l) in names.iter() {
                if !captures.iter().any(|(_, c)| c.same_variable(l)) {
                    captures.push((*s, l.clone()));
                }
            }
        }
        k += 1;
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    pub fn open_scope(&mut self) {
        let id = self.next_scope;
        self.next_scope = id.checked_add(1).expect("limit of lexical scopes");
        debug_assert!(self.scopes.iter().all(|e| e.id != id));
        let mut scope = LocalScope::new(id);
        scope.outer_consts = self.local_consts.clone();
        self.scopes.push(scope);
    }

    pub fn close_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.fence_scopes(self.scopes.len() - 1);
            self.take_scope();
        }
    }

    /// Closes the current scope and hands it over ([`Self::restore_scope`]).
    pub(super) fn take_scope(&mut self) -> ClosedScope {
        let scope = self.scopes.pop().expect("open scope");
        let consts = std::mem::replace(&mut self.local_consts, scope.outer_consts.clone());
        ClosedScope { scope, consts }
    }

    /// Opens again a scope that [`Self::take_scope`] closed.
    pub(super) fn restore_scope(&mut self, closed: ClosedScope) {
        self.local_consts = closed.consts;
        self.scopes.push(closed.scope);
    }

    /// Records the local `const name = initializer`, already declared as a
    /// variable; without a key, its value is only known at execution.
    pub(super) fn declare_local_const(
        &mut self,
        name: SymbolId,
        initializer: ExprId,
        key: Option<String>,
    ) {
        self.local_consts.push(name, Some((key, initializer)));
    }

    /// `run` with the local constants `consts` in place of the visible ones.
    pub(super) fn with_local_consts<R>(
        &mut self,
        consts: LocalConsts,
        run: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let saved = std::mem::replace(&mut self.local_consts, consts);
        let r = run(self);
        self.local_consts = saved;
        r
    }

    /// `run` with none of the variables and constants of this body in scope.
    pub(super) fn outside_the_body<R>(&mut self, run: impl FnOnce(&mut Self) -> R) -> R {
        let scopes = std::mem::take(&mut self.scopes);
        let consts = std::mem::take(&mut self.local_consts);
        self.open_scope();
        let scope = self.scopes.last_mut().expect("scope of the expression");
        // A `throw` in the expression also leaves the scopes it cannot name.
        scope.unnamed = scopes
            .iter()
            .flat_map(LocalScope::finalizables)
            .cloned()
            .collect();
        let r = run(self);
        self.scopes = scopes;
        self.local_consts = consts;
        r
    }

    /// `run` for an expression that `class`, or a library, writes and this body evaluates: a
    /// default value, the initializer of a field, an element of a constant. It sees no name of
    /// this body, and its type variables are those of `class`, which `this` keeps.
    pub(super) fn in_another_declaration<R>(
        &mut self,
        class: Option<ClassId>,
        run: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let saved = (
            std::mem::replace(&mut self.enclosing_class, class),
            std::mem::take(&mut self.function_type_params),
            std::mem::take(&mut self.local_params),
            std::mem::replace(&mut self.class_by_tuple, false),
            self.this_extension.take(),
            self.this_ext_type.take(),
            std::mem::replace(&mut self.member_class, class),
            self.type_tuple.take(),
        );
        let r = self.outside_the_body(run);
        (
            self.enclosing_class,
            self.function_type_params,
            self.local_params,
            self.class_by_tuple,
            self.this_extension,
            self.this_ext_type,
            self.member_class,
            self.type_tuple,
        ) = saved;
        r
    }

    /// A builder that only evaluates constants, in the unit `unit` and with the
    /// local constants `consts`.
    pub(super) fn constant_reader(&self, unit: UnitId, consts: LocalConsts) -> FnBuilder<'a, 'c> {
        let mut other = FnBuilder::new(self.ctx, unit, String::new(), String::new(), Type::Ref);
        other.local_consts = consts;
        other
    }

    /// An `alloca` at the start of the entry block: runs once per
    /// activation and dominates every use (Clang rejected an `alloca` created
    /// in a branch and used after the join).
    pub fn entry_alloca(&mut self, ty: Type) -> Operand {
        let vid = ValueId(self.next_value);
        self.next_value += 1;
        self.value_types.insert(vid, Type::Ptr);
        let b0 = self
            .func
            .blocks
            .iter()
            .position(|b| b.id == BlockId(0))
            .expect("entry block");
        self.func.blocks[b0]
            .instructions
            .insert(self.n_allocas, (vid, Instruction::Alloca(ty), Type::Ptr));
        self.n_allocas += 1;
        Operand::Val(vid)
    }

    fn local_repr(ty: Type) -> Type {
        if matches!(ty, Type::Void | Type::I8 | Type::Ptr) {
            Type::Ref
        } else {
            ty
        }
    }

    fn insert_local(&mut self, sym: SymbolId, mut local: Local) {
        let scope = self.scopes.last_mut().expect("function scope");
        local.scope = scope.id;
        scope.bind(sym, local);
    }

    /// A new variable hides a local constant of the same name declared outside.
    fn hide_local_const(&mut self, sym: SymbolId) {
        if self.local_consts.get(sym).is_some() {
            self.local_consts.push(sym, None);
        }
    }

    /// Declares a local (without an offset: never a cell) in the current scope,
    /// kept in representation `ty`.
    pub fn declare_local(&mut self, sym: SymbolId, ty: Type) -> Operand {
        self.hide_local_const(sym);
        let ty = Self::local_repr(ty);
        let ptr = self.entry_alloca(ty);
        self.insert_local(
            sym,
            Local {
                mode: Mode::Memory(ptr.clone()),
                ty,
                static_type: None,
                finalizable: None,
                scope: 0,
                offset: None,
                declared: usize::MAX,
                level: self.level,
                late: None,
            },
        );
        ptr
    }

    /// Declares and initializes: the value is coerced to the representation of the local.
    pub fn declare_local_with_value(&mut self, sym: SymbolId, ty: Type, value: Operand) {
        let ptr = self.declare_local(sym, ty);
        let ty = self.lookup_local(sym).map_or(ty, |l| l.ty);
        let v = self.coerce(value, ty);
        self.emit(Instruction::Store { ptr, val: v }, Type::Void);
    }

    /// Declares the user variable whose name starts at `offset` and
    /// initializes it with `value`. If `capture.rs` marked it (captured and
    /// assigned), it lives in a new cell — each execution of the declaration
    /// creates a new variable (that of a loop body, one per iteration).
    pub fn declare_variable(&mut self, sym: SymbolId, offset: usize, ty: Type, value: Operand) {
        self.hide_local_const(sym);
        let static_type = self.ctx.semantic_local_type(self.unit_id, offset);
        let finalizable = static_type.and_then(|t| self.ctx.classify_finalizable(t));
        // Another declaration of the same name in the same scope: the program is
        // invalid (one of an outer scope may be shadowed; the same
        // declaration lowered again, in a `finally`, does not count).
        // With wildcards (Dart 3.7), `_` may repeat: it binds no name.
        let library = self.ctx.program.unit(self.unit_id).library;
        let wildcard = self.ctx.symbol_name(sym) == "_"
            && self
                .ctx
                .program
                .library(library)
                .features
                .has(dartforge_frontend::Feature::WildcardVariables);
        let repeated = !wildcard
            && self
                .scopes
                .last()
                .and_then(|e| e.get(&sym))
                .is_some_and(|l| l.offset.is_some_and(|o| o != offset));
        if repeated {
            let name = self.ctx.symbol_name(sym).to_string();
            let end = offset + name.len();
            self.language_error(
                &format!("'{name}' is already declared in this scope."),
                dartforge_diagnostics::Span { start: offset, end },
            );
        }
        let ty = Self::local_repr(ty);
        // Captured only by direct functions and assigned: goes by the address of the
        // `alloca` (`direct_functions.rs`); that of a `Ref` lives in the slot of the
        // roots frame (`llvm/mod.rs`, `frame_allocas`), where the
        // collector sees what the direct function writes.
        let cell = self.cells.contains(&offset);
        if !cell {
            let ptr = self.entry_alloca(ty);
            let v = self.coerce(value, ty);
            self.emit(
                Instruction::Store {
                    ptr: ptr.clone(),
                    val: v,
                },
                Type::Void,
            );
            self.insert_local(
                sym,
                Local {
                    mode: Mode::Memory(ptr),
                    ty,
                    static_type,
                    finalizable,
                    scope: 0,
                    offset: Some(offset),
                    declared: offset,
                    level: self.level,
                    late: None,
                },
            );
            return;
        }
        // The cell keeps a word, in the representation of the local (the same
        // in which `CellGet`/`CellSet` read and write it); a SIMD vector goes in the
        // box.
        let ty = if ty.is_vector() { Type::Ref } else { ty };
        let ptr = self.entry_alloca(Type::Ref);
        let v = self.coerce(value, ty);
        let cell = self.emit(Instruction::AllocCell { value: v }, Type::Ref);
        self.emit(
            Instruction::Store {
                ptr: ptr.clone(),
                val: cell,
            },
            Type::Void,
        );
        self.insert_local(
            sym,
            Local {
                mode: Mode::Cell(ptr),
                ty,
                static_type,
                finalizable,
                scope: 0,
                offset: Some(offset),
                declared: offset,
                level: self.level,
                late: None,
            },
        );
    }

    /// Enables the `late` semantics. The state of a captured local follows the
    /// handle of its `Cell`, shared between the function and closures.
    pub fn configure_late_local(
        &mut self,
        sym: SymbolId,
        final_: bool,
        init: Option<ExprId>,
    ) -> bool {
        let Some(local) = self.lookup_local(sym) else {
            return false;
        };
        let (state, cell) = match &local.mode {
            Mode::Memory(_) => {
                let state = self.entry_alloca(Type::I8);
                self.emit(
                    Instruction::Store {
                        ptr: state.clone(),
                        val: Operand::Constant(Constant::Int(0)),
                    },
                    Type::Void,
                );
                (state, false)
            }
            Mode::Cell(_) => (self.local_cell(&local).expect("late cell"), true),
            _ => return false,
        };
        let name = self.ctx.symbol_name(sym).to_string();
        let initializer = init.map(|expression| self.late_initializer(sym, expression));
        if let Some(local) = self.scopes.last_mut().and_then(|e| e.locals.get_mut(&sym)) {
            local.late = Some(LateLocal {
                initialized: state,
                cell,
                final_,
                name,
                initializer,
            });
        }
        true
    }

    /// The initializer of the `late` local `sym`, just declared, with the locals
    /// and the constants its names denote at this point.
    fn late_initializer(&self, sym: SymbolId, expression: ExprId) -> LateInitializer {
        let ast = &self.ctx.program.unit(self.unit_id).ast;
        let free = super::capture::expression_free_set(
            self.ctx,
            self.unit_id,
            ast,
            expression,
            self.class_type_params(),
        );
        let mut writes = self.written_through(free.read.iter().filter(|&&s| s != sym));
        writes.extend(
            (free.stored.iter().filter(|&&s| s != sym)).filter_map(|&s| self.lookup_local(s)),
        );
        let names = free
            .names
            .into_iter()
            .filter(|&s| s != sym)
            .filter_map(|s| self.lookup_local(s).map(|l| (s, l)))
            .collect();
        LateInitializer {
            unit: self.unit_id,
            expression,
            names: Rc::new(names),
            writes: Rc::new(writes),
            consts: self.local_consts.clone(),
            type_params: self.local_params.len(),
            receiver: free.receiver,
            level: self.level + 1,
        }
    }

    /// The locals that reading or calling `names` may write: the captures that a
    /// direct local function writes by address (`direct_functions.rs`) and what the
    /// initializer of a `late` local writes, which runs at the first read.
    pub(super) fn written_through<'s>(
        &self,
        names: impl Iterator<Item = &'s SymbolId>,
    ) -> Vec<Local> {
        let mut writes = Vec::new();
        for local in names.filter_map(|&s| self.lookup_local(s)) {
            if let Some(d) = self.local_direct(&local) {
                let written = d.captures.into_iter().filter(|c| c.written);
                writes.extend(written.map(|c| c.local));
            }
            if let Some(init) = local.late.and_then(|l| l.initializer) {
                writes.extend(init.writes.iter().cloned());
            }
        }
        writes
    }

    /// Runs the initializer of a `late` local, at its first read, in the scope
    /// of the declaration.
    fn lower_late_initializer(
        &mut self,
        init: &LateInitializer,
        ty: Option<dartforge_types::TypeId>,
    ) -> Operand {
        let level = std::mem::replace(&mut self.level, init.level);
        let value = self.outside_the_body(|b| b.lower_late_initializer_alone(init, ty));
        self.level = level;
        value
    }

    /// [`Self::lower_late_initializer`], with no other local visible.
    fn lower_late_initializer_alone(
        &mut self,
        init: &LateInitializer,
        ty: Option<dartforge_types::TypeId>,
    ) -> Operand {
        self.local_consts = init.consts.clone();
        let scope = self.scopes.last_mut().expect("scope of the initializer");
        for (s, l) in init.names.iter() {
            scope.bind(*s, l.clone());
        }
        // The type parameters of the functions between the declaration and the read
        // lose their names here; their places in the tuple stay.
        let params = self.local_params.clone();
        if let Some(nameless) = self.ctx.interner.lookup("") {
            for (name, _, _) in self.local_params.iter_mut().skip(init.type_params) {
                *name = nameless;
            }
        }
        let value = match ty {
            Some(t) => self.lower_initializer_of(init.unit, init.expression, t),
            None => self.lower_initializer_expression(init.unit, init.expression),
        };
        self.local_params = params;
        value
    }

    fn read_late_state(&mut self, late: &LateLocal) -> Operand {
        if late.cell {
            self.emit(
                Instruction::CallRuntime {
                    name: "dartforge_late_field_initialized".to_string(),
                    args: vec![
                        (late.initialized.clone(), Type::Ref),
                        (Operand::Constant(Constant::Int(-1)), Type::I64),
                    ],
                    ret_ty: Type::I8,
                },
                Type::I8,
            )
        } else {
            self.emit(
                Instruction::Load {
                    ptr: late.initialized.clone(),
                    ty: Type::I8,
                },
                Type::I8,
            )
        }
    }

    fn define_late_state(&mut self, late: &LateLocal, state: i64) {
        if late.cell {
            assert_eq!(
                state, 1,
                "a captured late local only records its initialization"
            );
            self.emit(
                Instruction::CallRuntime {
                    name: "dartforge_late_field_mark_initialized".to_string(),
                    args: vec![
                        (late.initialized.clone(), Type::Ref),
                        (Operand::Constant(Constant::Int(-1)), Type::I64),
                    ],
                    ret_ty: Type::Void,
                },
                Type::Void,
            );
        } else {
            self.emit(
                Instruction::Store {
                    ptr: late.initialized.clone(),
                    val: Operand::Constant(Constant::Int(state)),
                },
                Type::Void,
            );
        }
    }

    /// The locals of the creator of the current closure, as positions of the
    /// environment `env`: one for each of `captures`, in order, where `places`
    /// gives the position and the representation. A `late` local takes along what
    /// its initializer reads, which is also in `captures`.
    pub(super) fn locals_in_env(
        &mut self,
        env: &Operand,
        captures: &[(SymbolId, Local)],
        places: &[(usize, Type)],
    ) -> Vec<Local> {
        let mut done: Vec<Option<Local>> = vec![None; captures.len()];
        for i in 0..captures.len() {
            self.local_in_env(env, captures, places, i, &mut done);
        }
        done.into_iter().flatten().collect()
    }

    fn local_in_env(
        &mut self,
        env: &Operand,
        captures: &[(SymbolId, Local)],
        places: &[(usize, Type)],
        i: usize,
        done: &mut Vec<Option<Local>>,
    ) -> Local {
        if let Some(l) = &done[i] {
            return l.clone();
        }
        let origin = &captures[i].1;
        let (index, ty) = places[i];
        let mut local = self.env_local(env.clone(), index, origin.lives_in_cell(), ty, origin);
        if let Some(init) = local.late.as_mut().and_then(|l| l.initializer.as_mut()) {
            // The locals of an initializer are declared before the variable:
            // the recursion ends.
            let names = init
                .names
                .iter()
                .filter_map(|(s, l)| {
                    let at = captures.iter().position(|(_, c)| c.same_variable(l))?;
                    Some((*s, self.local_in_env(env, captures, places, at, done)))
                })
                .collect();
            init.names = Rc::new(names);
        }
        done[i] = Some(local.clone());
        local
    }

    /// Binds a name to a position of the environment of the current closure.
    #[cfg(test)]
    pub fn bind_env(
        &mut self,
        sym: SymbolId,
        env: Operand,
        index: usize,
        cell: bool,
        ty: Type,
        origin: &Local,
    ) {
        let local = self.env_local(env, index, cell, ty, origin);
        self.insert_local(sym, local);
    }

    /// The local `origin` of the creator at a position of the environment of the
    /// current closure. The names of a `late` initializer are still the creator's
    /// ([`Self::locals_in_env`]).
    fn env_local(
        &mut self,
        env: Operand,
        index: usize,
        cell: bool,
        ty: Type,
        origin: &Local,
    ) -> Local {
        let late = origin.late.as_ref().filter(|l| l.cell && cell).map(|l| {
            let state = self.emit(
                Instruction::EnvGet {
                    env: env.clone(),
                    index,
                },
                Type::Ref,
            );
            LateLocal {
                initialized: state,
                cell: true,
                final_: l.final_,
                name: l.name.clone(),
                // The closure may be the first to read it: it runs the
                // initializer (its free variables are captured too).
                initializer: l.initializer.clone(),
            }
        });
        Local {
            mode: Mode::Environment { env, index, cell },
            ty,
            static_type: origin.static_type,
            finalizable: origin.finalizable,
            scope: 0,
            offset: None,
            declared: origin.declared,
            level: origin.level,
            late,
        }
    }

    /// Binds a name to an already built local (the captures of a direct
    /// function, `direct_functions.rs`).
    pub(super) fn bind_local_as(&mut self, sym: SymbolId, local: Local) {
        self.insert_local(sym, local);
    }

    /// Binds a name to an already computed value (an inline closure parameter).
    pub fn bind_local(&mut self, sym: SymbolId, value: Operand) {
        self.hide_local_const(sym);
        let ty = self.operand_type(&value);
        self.insert_local(
            sym,
            Local {
                mode: Mode::Value(value),
                ty,
                static_type: None,
                finalizable: None,
                scope: 0,
                offset: None,
                declared: usize::MAX,
                level: self.level,
                late: None,
            },
        );
    }

    /// Completes the type of an already bound local using the semantic origin.
    /// None keeps the obligation undetermined; does not infer from the HIR type.
    ///
    /// # Panics
    /// If the caller did not bind the local in the visible scope before this update.
    pub(super) fn assign_semantic_type(
        &mut self,
        sym: SymbolId,
        ty: Option<dartforge_types::TypeId>,
    ) {
        let finalizable = ty.and_then(|t| self.ctx.classify_finalizable(t));
        let local = self
            .scopes
            .iter_mut()
            .rev()
            .find_map(|e| e.locals.get_mut(&sym))
            .expect("semantic local must be bound");
        local.static_type = ty;
        local.finalizable = finalizable;
    }

    /// The visible local with this name, from the innermost scope outwards.
    pub fn lookup_local(&self, sym: SymbolId) -> Option<Local> {
        self.scopes.iter().rev().find_map(|e| e.get(&sym).cloned())
    }

    /// The handle of the cell of a local that lives in one (declared here or
    /// coming from the environment); `None` if the local is not a cell.
    pub fn local_cell(&mut self, local: &Local) -> Option<Operand> {
        match &local.mode {
            Mode::Cell(ptr) => Some(self.emit(
                Instruction::Load {
                    ptr: ptr.clone(),
                    ty: Type::Ref,
                },
                Type::Ref,
            )),
            Mode::Environment {
                env,
                index,
                cell: true,
            } => Some(self.emit(
                Instruction::EnvGet {
                    env: env.clone(),
                    index: *index,
                },
                Type::Ref,
            )),
            _ => None,
        }
    }

    /// Reads an already found local, in its representation.
    pub fn read_local(&mut self, local: &Local) -> Operand {
        if let Some(late) = &local.late {
            // The initializer being lowered (a read of the variable inside its
            // own initializer, also from a closure, is the recursive read):
            // keyed by the initializer's position.
            let guard = late.initializer.as_ref().map(|i| {
                let ast = &self.ctx.program.unit(i.unit).ast;
                ((i.unit.0 as usize) << 40) | ast.expr(i.expression).span.start
            });
            if let Some(init) = &late.initializer
                && !guard.is_some_and(|g| self.late_initializers_in_lowering.contains(&g))
            {
                // As the VM: the initializer runs on every read before a value
                // exists, also a reentrant one; whoever finishes first stores,
                // and a `late final` that finds a value when its initializer
                // returns throws ("has been assigned during initialization").
                let state = self.read_late_state(late);
                let empty = self.emit(
                    Instruction::ICmp(ICmpOp::Eq, state, Operand::Constant(Constant::Int(0))),
                    Type::I1,
                );
                let b_init = self.new_block();
                let b_verify = self.new_block();
                self.terminate(Terminator::CondBranch {
                    cond: empty,
                    then_block: b_init,
                    else_block: b_verify,
                });
                self.set_block(b_init);
                if let Some(g) = guard {
                    self.late_initializers_in_lowering.insert(g);
                }
                let value = self.lower_late_initializer(init, local.static_type);
                if let Some(g) = guard {
                    self.late_initializers_in_lowering.remove(&g);
                }
                let value = self.coerce(value, local.ty);
                if late.final_ && !self.is_terminated() {
                    let now = self.read_late_state(late);
                    let twice = self.emit(
                        Instruction::ICmp(ICmpOp::Ne, now, Operand::Constant(Constant::Int(0))),
                        Type::I1,
                    );
                    let b_twice = self.new_block();
                    let b_store = self.new_block();
                    self.terminate(Terminator::CondBranch {
                        cond: twice,
                        then_block: b_twice,
                        else_block: b_store,
                    });
                    self.set_block(b_twice);
                    self.throw_late_error(&late.name, 5);
                    self.set_block(b_store);
                }
                if let Some(c) = self.local_cell(local) {
                    self.emit(Instruction::CellSet { cell: c, value }, Type::Void);
                } else {
                    let Mode::Memory(ptr) = &local.mode else {
                        unreachable!("late local without storage")
                    };
                    self.emit(
                        Instruction::Store {
                            ptr: ptr.clone(),
                            val: value,
                        },
                        Type::Void,
                    );
                }
                self.define_late_state(late, 1);
                self.terminate(Terminator::Branch(b_verify));
                self.set_block(b_verify);
            }
            let state = self.read_late_state(late);
            let ready = self.emit(
                Instruction::ICmp(ICmpOp::Eq, state, Operand::Constant(Constant::Int(1))),
                Type::I1,
            );
            let b_error = self.new_block();
            let b_read = self.new_block();
            self.terminate(Terminator::CondBranch {
                cond: ready,
                then_block: b_read,
                else_block: b_error,
            });
            self.set_block(b_error);
            self.throw_late_error(&late.name, 2);
            self.set_block(b_read);
        }
        if let Some(c) = self.local_cell(local) {
            return self.emit(Instruction::CellGet { cell: c }, local.ty);
        }
        match &local.mode {
            Mode::Memory(ptr) => self.emit(
                Instruction::Load {
                    ptr: ptr.clone(),
                    ty: local.ty,
                },
                local.ty,
            ),
            Mode::Value(v) => v.clone(),
            Mode::Environment { env, index, .. } => self.emit(
                Instruction::EnvGet {
                    env: env.clone(),
                    index: *index,
                },
                local.ty,
            ),
            Mode::Cell(_) => unreachable!("cell handled above"),
        }
    }

    /// Reads a local (or parameter) by name, in its representation.
    pub fn read_local_by_name(&mut self, sym: SymbolId) -> Option<Operand> {
        let local = self.lookup_local(sym)?;
        Some(self.read_local(&local))
    }

    /// Writes into a visible local; returns the value already in its representation.
    /// A local copied into the environment is never written (`capture.rs` puts
    /// every captured variable that is assigned into a cell).
    pub fn store_local(&mut self, sym: SymbolId, value: Operand) -> Option<Operand> {
        let local = self.lookup_local(sym)?;
        let v = self.coerce(value, local.ty);
        if let Some(late) = &local.late {
            let state = self.read_late_state(late);
            let starting = self.emit(
                Instruction::ICmp(
                    ICmpOp::Eq,
                    state.clone(),
                    Operand::Constant(Constant::Int(2)),
                ),
                Type::I1,
            );
            let b_add = self.new_block();
            let b_next = self.new_block();
            self.terminate(Terminator::CondBranch {
                cond: starting,
                then_block: b_add,
                else_block: b_next,
            });
            self.set_block(b_add);
            self.throw_late_error(&late.name, 5);
            self.set_block(b_next);
            if late.final_ {
                let already_initialized = self.emit(
                    Instruction::ICmp(ICmpOp::Ne, state, Operand::Constant(Constant::Int(0))),
                    Type::I1,
                );
                let b_error = self.new_block();
                let b_store = self.new_block();
                self.terminate(Terminator::CondBranch {
                    cond: already_initialized,
                    then_block: b_error,
                    else_block: b_store,
                });
                self.set_block(b_error);
                self.throw_late_error(&late.name, 3);
                self.set_block(b_store);
            }
            self.define_late_state(late, 1);
        }
        if local.outlives_its_uses() && !local.lives_in_cell() {
            // The old object lives up to the assignment. A cell holds it until then.
            let old = self.read_storage(&local);
            self.fence_value(old);
        }
        self.write_local(sym, local, v)
    }

    /// Gives its value to the variable of a pattern, in an alternative of `||` other
    /// than the one that declared it: nothing was written before on this path.
    pub(super) fn initialize_local(&mut self, sym: SymbolId, value: Operand) {
        let local = self
            .lookup_local(sym)
            .expect("the variable of another alternative");
        let v = self.coerce(value, local.ty);
        self.write_local(sym, local, v);
    }

    /// Writes `v`, already in the representation of `local`, into its storage.
    fn write_local(&mut self, sym: SymbolId, local: Local, v: Operand) -> Option<Operand> {
        if let Some(c) = self.local_cell(&local) {
            self.emit(
                Instruction::CellSet {
                    cell: c,
                    value: v.clone(),
                },
                Type::Void,
            );
            return Some(v);
        }
        match local.mode {
            Mode::Memory(ptr) => {
                self.emit(
                    Instruction::Store {
                        ptr,
                        val: v.clone(),
                    },
                    Type::Void,
                );
            }
            Mode::Value(_) => {
                // An immutable value rebound in the scope where it lives.
                for e in self.scopes.iter_mut().rev() {
                    if let Some(l) = e.locals.get_mut(&sym) {
                        l.mode = Mode::Value(v.clone());
                        break;
                    }
                }
            }
            Mode::Environment { .. } | Mode::Cell(_) => return None,
        }
        Some(v)
    }

    /// A new iteration of a classic `for` (the specification, "for loop":
    /// each iteration has its own variable, initialized with the value of the previous one).
    /// It only matters for a variable that lives in a cell — a closure of the
    /// previous iteration keeps the old cell.
    pub fn renew_cell(&mut self, sym: SymbolId) {
        let Some(local) = self.lookup_local(sym) else {
            return;
        };
        let Mode::Cell(ptr) = &local.mode else {
            return;
        };
        let old = self.emit(
            Instruction::Load {
                ptr: ptr.clone(),
                ty: Type::Ref,
            },
            Type::Ref,
        );
        let value = self.emit(Instruction::CellGet { cell: old }, local.ty);
        let new_one = self.emit(Instruction::AllocCell { value }, Type::Ref);
        self.emit(
            Instruction::Store {
                ptr: ptr.clone(),
                val: new_one,
            },
            Type::Void,
        );
    }

    /// A parameter that binds no name (`_`) and, if its type is `Finalizable`, lives to
    /// the end of the function.
    pub(super) fn hold_unnamed(
        &mut self,
        static_type: Option<dartforge_types::TypeId>,
        ty: Type,
        value: Operand,
    ) {
        let finalizable = static_type.and_then(|t| self.ctx.classify_finalizable(t));
        let scope = self.scopes.last_mut().expect("function scope");
        scope.keep_unnamed(Local {
            mode: Mode::Value(value),
            ty,
            static_type,
            finalizable,
            scope: scope.id,
            offset: None,
            declared: usize::MAX,
            level: self.level,
            late: None,
        });
    }

    /// The parameters of this function that [`Self::hold_unnamed`] kept.
    pub(super) fn unnamed_locals(&self) -> Vec<Local> {
        self.scopes
            .iter()
            .flat_map(|scope| &scope.unnamed)
            .cloned()
            .collect()
    }

    /// Removes a name from every scope (the `this.x` in the body of the constructor).
    pub fn remove_local(&mut self, sym: SymbolId) {
        for e in &mut self.scopes {
            e.unbind(sym);
        }
    }

    /// The value in the storage of `local`: a `late` variable neither runs its
    /// initializer nor throws, and gives null if it has no value.
    fn read_storage(&mut self, local: &Local) -> Operand {
        self.read_local(&Local {
            late: None,
            ..local.clone()
        })
    }

    /// The object `value` lives up to here: a use without code.
    pub(super) fn fence_value(&mut self, value: Operand) {
        self.emit(
            Instruction::CallRuntime {
                name: crate::optimize::arc::KEEP_ALIVE.to_string(),
                args: vec![(value, Type::Ref)],
                ret_ty: Type::Void,
            },
            Type::Void,
        );
    }

    /// The `Finalizable` variables of the scopes from `first` on live up to here, as
    /// with the `reachabilityFence` of the VM's compiler
    /// (`pkg/vm/lib/modular/transformations/ffi/finalizable.dart`): on every way out of
    /// a scope, after the value that leaves with it was evaluated. An exception that
    /// comes out of a call needs none: the variables are alive at the call, because its
    /// normal exit reaches a fence. For that a loop also fences before it goes round:
    /// `while (true)` has no way out. A suspended function needs none either: its
    /// frame holds the variables.
    pub(super) fn fence_scopes(&mut self, first: usize) {
        if self.is_terminated() {
            return;
        }
        let found: Vec<Local> = self.scopes[first..]
            .iter()
            .flat_map(LocalScope::finalizables)
            .cloned()
            .collect();
        for local in &found {
            // The environment or the cell holds the object. The cell is null on a path
            // that did not run the declaration (`continue` to a labelled
            // `case var x:`), and so is the value.
            let holder = match &local.mode {
                Mode::Environment { env, .. } => env.clone(),
                _ => match self.local_cell(local) {
                    Some(cell) => cell,
                    None => self.read_storage(local),
                },
            };
            self.fence_value(holder);
        }
    }

    /// Everything in scope and the receiver live up to here: a way out of the function,
    /// or a jump.
    pub(super) fn fence_all(&mut self) {
        if self.is_terminated() {
            return;
        }
        self.fence_scopes(0);
        if self.finalizable_this == Some(true)
            && let Some(this) = self.this_param.clone()
            && self.operand_type(&this) == Type::Ref
        {
            self.fence_value(this);
        }
    }

    /// Stored representation of a local declared at `offset` (R6): the
    /// declared type, or the one inferred from the initializer. Without information, `Ref`
    /// — the box is always correct, only slower.
    pub fn local_repr_of(&self, offset: usize) -> Type {
        let ty = self.ctx.local_type(self.unit_id, offset);
        // Unboxed SIMD (`simd.rs`), except for a captured local (the cell
        // keeps 64 bits: the box).
        if let Some(k) = self.simd_type(ty)
            && !self.cells.contains(&offset)
        {
            return k;
        }
        ty.map_or(Type::Ref, |t| self.repr(t))
    }
}

#[cfg(test)]
mod semantic_finalizable_tests {
    use super::*;
    use dartforge_intern::Interner;
    use dartforge_types::table::{CoreTypes, TypeTable};

    #[test]
    fn parameters_and_this_preserve_sdk_semantic_identity() {
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(|| {
                let dir = tempfile::tempdir().unwrap();
                let entry = dir.path().join("main.dart");
                std::fs::write(
                    &entry,
                    r#"
import 'dart:ffi' as ffi;
final class Recurso implements ffi.Finalizable {
  void usar(Recurso? recurso) {}
}
class Finalizable {}
extension type Envelope(Recurso recurso) implements Recurso {}
void testar(Envelope envelope, Recurso? recurso, Finalizable homonimo,
    dynamic outro, Never nunca) {}
int escalares<T>(int numero, double fracao, bool ligado, T valor) => numero;
void main() {}
"#,
                )
                .unwrap();
                let sdk = crate::sdk_module::load_native_sdk(crate::sdk_tests()).unwrap();
                let mut interner = Interner::new();
                let (program, diags) =
                    dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut interner);
                assert!(diags.is_empty(), "{diags:?}");
                let mut table = TypeTable::new();
                let core = CoreTypes::init(&mut table, &program, &interner);
                let (mut outline, diags_outline) =
                    dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
                let (bodies, diags_body) = dartforge_types::infer_program_bodies(
                    &program,
                    &interner,
                    &mut table,
                    &core,
                    &mut outline,
                );
                for d in diags_outline.iter().chain(diags_body.iter()) {
                    assert!(
                        !dartforge_types::codes::is_compile_error(&d.message),
                        "{d:?}"
                    );
                }
                let te = crate::erasure::compute(&program, &outline, &mut table);
                let mut ctx = crate::context::Context::new(
                    &program, &interner, &table, &core, &outline, &bodies,
                );
                ctx.te = te;
                let lib = program.entry.unwrap();
                let unit = program.library(lib).units[0];
                for name in ["testar", "usar"] {
                    let fid = program
                        .functions
                        .iter()
                        .position(|f| f.library == lib && interner.resolve(f.name) == name)
                        .unwrap();
                    let mut b = FnBuilder::new(&ctx, unit, name.into(), name.into(), Type::Void);
                    b.declare_parameters(fid, name == "usar");
                    if name == "usar" {
                        assert_eq!(b.finalizable_this, Some(true));
                    }
                    for p in &outline.functions[fid].parameters {
                        let sym = p.name.unwrap();
                        let name = interner.resolve(sym);
                        let local = b.lookup_local(sym).unwrap();
                        assert_eq!(local.scope, 0, "parameter {name}");
                        assert_eq!(local.static_type, Some(p.ty), "{name}");
                        assert_eq!(
                            local.finalizable,
                            Some(matches!(name, "envelope" | "recurso")),
                            "{name}"
                        );
                        if name == "envelope" {
                            assert_ne!(
                                ctx.erase(p.ty),
                                p.ty,
                                "extension type must be preserved before erasure"
                            );
                        }
                    }
                    // The same depth does not identify the same scope.
                    // Switch cases restore the full original record.
                    let parameter = outline.functions[fid].parameters[0].name.unwrap();
                    assert_eq!(b.scopes[0].id, 0);
                    let external = b.lookup_local(parameter).unwrap();
                    b.open_scope();
                    let first_one = b.scopes.last().unwrap().id;
                    b.bind_local(parameter, Operand::Constant(Constant::Null));
                    assert_eq!(b.lookup_local(parameter).unwrap().scope, first_one);
                    let saved = b.scopes.pop().unwrap();
                    assert_eq!(
                        b.lookup_local(parameter).unwrap().static_type,
                        external.static_type
                    );
                    b.open_scope();
                    let second = b.scopes.last().unwrap().id;
                    assert_ne!(first_one, second);
                    b.close_scope();
                    b.scopes.push(saved.clone());
                    assert_eq!(b.scopes.last().unwrap().id, first_one);
                    assert_eq!(b.lookup_local(parameter).unwrap().scope, first_one);
                    assert_eq!(b.lookup_local(parameter).unwrap().static_type, None);
                    b.close_scope();
                    b.open_scope();
                    let third = b.scopes.last().unwrap().id;
                    assert!(third > second);
                    // Copying the description of a capture does not carry the
                    // lexical identity of the body that declared it.
                    let mut capture = external.clone();
                    capture.scope = first_one;
                    b.bind_local_as(parameter, capture);
                    assert_eq!(b.lookup_local(parameter).unwrap().scope, third);
                    assert_eq!(
                        b.lookup_local(parameter).unwrap().static_type,
                        external.static_type
                    );
                    b.bind_env(
                        parameter,
                        Operand::Constant(Constant::Null),
                        0,
                        false,
                        external.ty,
                        &external,
                    );
                    let env = b.lookup_local(parameter).unwrap();
                    assert_eq!(env.scope, third);
                    assert_eq!(env.static_type, external.static_type);
                    assert_eq!(env.finalizable, external.finalizable);
                    b.close_scope();
                    assert_eq!(b.lookup_local(parameter).unwrap().scope, 0);
                    b.close_scope();
                    assert_eq!(b.scopes.len(), 1);
                }
                let fid = program
                    .functions
                    .iter()
                    .position(|f| ctx.symbol_name(f.name) == "escalares")
                    .unwrap();
                let mut tracing =
                    FnBuilder::new(&ctx, unit, "tracing".into(), "tracing".into(), Type::I64);
                tracing.declare_parameters(fid, false);
                assert!(tracing.dart_scalar_parameters.is_empty());
                tracing.add_param_rti("$types".into());
                assert!(tracing.dart_rti_parameters.is_empty());
                drop(tracing);
                ctx.arc_memory = true;
                let mut b = FnBuilder::new(
                    &ctx,
                    unit,
                    "escalares".into(),
                    "escalares".into(),
                    Type::I64,
                );
                b.declare_parameters(fid, false);
                let native = b.add_param_rti("$types".into());
                assert!(b.dart_rti_parameters["escalares"].contains(&native));
                let scalars = &b.dart_scalar_parameters["escalares"];
                for (v, _, ty) in &b.func.params {
                    assert_eq!(scalars.contains(v), *v != native && *ty != Type::Ref);
                }
                assert_eq!(scalars.len(), 3);
                b.terminate(Terminator::Return(Some(Operand::Val(b.func.params[0].0))));
                let mut module = Module::new();
                b.finish(&mut module);
                assert_eq!(module.dart_scalar_parameters["escalares"].len(), 3);
                assert!(!module.dart_scalar_parameters["escalares"].contains(&native));
                assert!(module.dart_rti_parameters["escalares"].contains(&native));
                crate::optimize::optimize(&mut module);
                assert_eq!(module.dart_scalar_parameters["escalares"].len(), 3);
                for id in &module.dart_scalar_parameters["escalares"] {
                    assert!(module.functions[0].params.iter().any(|(v, _, _)| v == id));
                }
                module.arc_memory = true;
                let mut plans = std::collections::HashMap::from([(
                    "escalares".into(),
                    crate::optimize::arc::DartFunctionPlan::default(),
                )]);
                assert_eq!(
                    crate::optimize::arc::produce_lowering_scalar_parameters(&module, &mut plans)
                        .unwrap(),
                    3
                );
                assert!(!plans["escalares"].classes.contains_key(&native));
                assert_eq!(
                    crate::optimize::arc::produce_lowering_scalar_parameters(&module, &mut plans)
                        .unwrap(),
                    0
                );
                assert!(
                    crate::optimize::arc::insert_arc_dart_functions(
                        &mut module.functions,
                        &mut plans
                    )
                    .is_err()
                );
                assert_eq!(
                    crate::optimize::arc::produce_lowering_rti_parameters(&module, &mut plans)
                        .unwrap(),
                    1
                );
                assert_eq!(
                    crate::optimize::arc::produce_lowering_rti_parameters(&module, &mut plans)
                        .unwrap(),
                    0
                );
                assert_eq!(
                    crate::optimize::arc::insert_arc_dart_functions(
                        &mut module.functions,
                        &mut plans
                    )
                    .unwrap(),
                    (0, 0)
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
