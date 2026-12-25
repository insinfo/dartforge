//! The Kernel-shaped tree of one member body.
//!
//! It has the constructs of Kernel (`pkg/kernel/lib/src/ast/{expressions,
//! statements,variables,functions}.dart`), after the lowerings the CFE does for
//! `dart2js` (`kernel/dart2js_target.dart`): what the source leaves implicit is
//! a node here. In particular:
//!
//! * `a?.b`, `??`, cascades and compound assignments are [`Expr::Let`] over a
//!   synthetic variable and [`Expr::Conditional`] on [`Expr::EqualsNull`];
//! * an implicit downcast is [`Expr::As`] with [`AsFlags::TYPE_ERROR`]; the
//!   check of a read whose type is covariant in a class parameter has
//!   [`AsFlags::COVARIANCE`] as well; a static-only change of type (promotion of
//!   a field, representation of an extension type) has [`AsFlags::UNCHECKED`];
//! * an object with a `call` method used as a function is
//!   [`Expr::InstanceTearOff`] of `call`, and calling it is an
//!   [`Expr::InstanceInvocation`] of `call`;
//! * a member of an extension or extension type is static: the receiver is the
//!   first positional argument, the type arguments of the extension come before
//!   those of the member;
//! * an integer literal in a `double` context is [`Constant::Double`];
//! * patterns, collection elements (`if`, `for`, spreads) and `for` over them
//!   are statements inside [`Expr::Block`];
//! * `continue` is [`Stmt::Break`] of a [`Stmt::Labeled`] around the body of the
//!   loop; `continue` to a `case` is [`Stmt::ContinueSwitch`].
//!
//! `late` is **not** lowered (`LateLowering.none`, `dart2js_target.dart:113`):
//! the variables and the fields keep the flag, and whoever builds the graph
//! writes the sentinel.
//!
//! Memory: one body is a handful of `Vec`s indexed by `u32`; no node owns heap
//! data. A child list is a [`List`] into a pool of the body. Types are the
//! hash-consed [`TypeId`]s of the program's `TypeTable`, which is read-only here:
//! the lowering takes every type from the tables of the common inference.

use dartforge_elements::model::{ClassId, FunctionElementId, LibraryId, UnitId, VariableId};
use dartforge_frontend::ast;
use dartforge_frontend::text::DartStr;
use dartforge_intern::SymbolId;
use dartforge_types::table::TypeId;
use std::marker::PhantomData;

macro_rules! id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub u32);
        impl $name {
            pub fn index(self) -> usize {
                self.0 as usize
            }
        }
    };
}

id!(/// Index into [`Body::exprs`].
    ExprId);
id!(/// Index into [`Body::stmts`].
    StmtId);
id!(/// Index into [`Body::vars`].
    VarId);
id!(/// Index into [`Body::functions`]; 0 is the member itself.
    FuncId);
id!(/// Index into [`Body::args`].
    ArgsId);
id!(/// Index into [`Body::constants`].
    ConstId);
id!(/// Index into [`Body::switches`].
    SwitchId);
id!(/// Index into [`Body::tries`].
    TryId);
id!(/// A [`Stmt::Labeled`], by the order of creation; the target of a break.
    LabelId);

/// A run of `T` in the pool of the body for `T` ([`Body::list`]).
pub struct List<T> {
    pub start: u32,
    pub len: u32,
    item: PhantomData<fn() -> T>,
}

impl<T> List<T> {
    pub const EMPTY: List<T> = List {
        start: 0,
        len: 0,
        item: PhantomData,
    };
    pub fn is_empty(self) -> bool {
        self.len == 0
    }
    pub fn len(self) -> usize {
        self.len as usize
    }
}
impl<T> Clone for List<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for List<T> {}
impl<T> std::fmt::Debug for List<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}; {}]", self.start, self.len)
    }
}

/// A member with a body of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Owner {
    /// Top-level function, method, accessor, operator, factory or generative
    /// constructor. A constructor has [`Body::initializers`]; the initializers
    /// of the fields it does not write are the bodies of the fields.
    Function(FunctionElementId),
    /// The initializer of a top-level variable, static or instance field: the
    /// body is [`Body::value`].
    Field(VariableId),
}

/// A member read, written or called: a field is the variable itself, never its
/// implicit accessor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Member {
    Field(VariableId),
    Function(FunctionElementId),
}

/// The body of one member.
#[derive(Debug)]
pub struct Body {
    pub owner: Owner,
    /// The unit of the offsets and of the `ast` nodes the body mentions.
    pub unit: UnitId,
    /// The class whose `this` the body has (`None`: no `this`).
    pub this_class: Option<ClassId>,
    /// The member (index 0) and every closure inside it.
    pub functions: Vec<Function>,
    /// Initializers of a generative constructor, in execution order.
    pub initializers: Vec<Initializer>,
    /// The value of an [`Owner::Field`].
    pub value: Option<ExprId>,
    pub exprs: Vec<Expr>,
    /// The static type of each expression (`Expression.getStaticType`): that of
    /// the promoted variable, of the instantiated member.
    pub types: Vec<TypeId>,
    /// The source offset of each expression.
    pub offsets: Vec<u32>,
    pub stmts: Vec<Stmt>,
    pub vars: Vec<Var>,
    pub args: Vec<Args>,
    pub constants: Vec<Constant>,
    pub switches: Vec<Switch>,
    pub tries: Vec<Try>,
    pub labels: u32,
    pub pools: Pools,
}

/// The storage of the child lists of a body.
#[derive(Debug, Default)]
pub struct Pools {
    pub exprs: Vec<ExprId>,
    pub stmts: Vec<StmtId>,
    pub vars: Vec<VarId>,
    pub types: Vec<TypeId>,
    pub named: Vec<(SymbolId, ExprId)>,
    pub entries: Vec<(ExprId, ExprId)>,
    pub constants: Vec<ConstId>,
    pub cases: Vec<Case>,
    pub catches: Vec<Catch>,
}

/// What can be in a [`List`].
pub trait Pooled: Sized + Copy {
    fn pool(p: &Pools) -> &Vec<Self>;
    fn pool_mut(p: &mut Pools) -> &mut Vec<Self>;
}
macro_rules! pooled {
    ($($t:ty => $f:ident),* $(,)?) => {$(
        impl Pooled for $t {
            fn pool(p: &Pools) -> &Vec<Self> { &p.$f }
            fn pool_mut(p: &mut Pools) -> &mut Vec<Self> { &mut p.$f }
        }
    )*};
}
pooled! {
    ExprId => exprs, StmtId => stmts, VarId => vars, TypeId => types,
    (SymbolId, ExprId) => named, (ExprId, ExprId) => entries, ConstId => constants,
    Case => cases, Catch => catches,
}

/// `FunctionNode`: the member itself or a closure.
#[derive(Debug, Clone, Copy)]
pub struct Function {
    pub parent: Option<FuncId>,
    /// A closure or local function; `None` is the member itself.
    pub source: Option<ast::FunctionId>,
    pub modifier: ast::AsyncModifier,
    /// Positional parameters, the required ones first.
    pub positional: List<VarId>,
    pub required: u32,
    /// Named parameters in declaration order.
    pub named: List<VarId>,
    /// The type parameters are those of the element, or of the static type of
    /// the closure ([`Body::types`] of the [`Expr::Function`]).
    pub generic: bool,
    /// The declared return type.
    pub return_type: TypeId,
    /// `Future<T>`, `Stream<T>`, `Iterable<T>`: the `T` of the values the body
    /// returns or yields (`emittedValueType`); the return type otherwise.
    pub emitted_type: TypeId,
    /// `None`: abstract, external or a redirecting constructor.
    pub body: Option<StmtId>,
    /// The body reads `this`, also in a closure inside it.
    pub uses_this: bool,
}

/// `Variable`: local, parameter, catch variable or the synthetic one of a `let`.
#[derive(Debug, Clone, Copy)]
pub struct Var {
    /// `None` when synthetic.
    pub name: Option<SymbolId>,
    pub ty: TypeId,
    pub kind: VarKind,
    pub flags: VarFlags,
    /// The function that declares it.
    pub function: FuncId,
    /// The default value of an optional parameter: a constant.
    pub default: Option<ExprId>,
    pub offset: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarKind {
    Local,
    Positional,
    Named,
    /// Exception or stack trace of a [`Catch`].
    Catch,
    /// The name of a local function; written only by [`Stmt::Function`].
    LocalFunction,
    Synthetic,
}

/// Flags of a [`Var`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VarFlags(pub u16);

impl VarFlags {
    pub const FINAL: VarFlags = VarFlags(1);
    pub const LATE: VarFlags = VarFlags(1 << 1);
    /// `required` named parameter.
    pub const REQUIRED: VarFlags = VarFlags(1 << 2);
    /// The parameter is checked on entry (`isCovariantByDeclaration`).
    pub const COVARIANT: VarFlags = VarFlags(1 << 3);
    /// The parameter is checked on entry because its type mentions a parameter
    /// of the class (`isCovariantByClass`).
    pub const COVARIANT_BY_CLASS: VarFlags = VarFlags(1 << 4);
    /// Read or written by a closure inside the function that declares it.
    pub const CAPTURED: VarFlags = VarFlags(1 << 5);
    /// Written after the declaration (a parameter: written at all).
    pub const ASSIGNED: VarFlags = VarFlags(1 << 6);
    /// Declared in a loop of the function that declares it: a captured one is a
    /// new variable per iteration.
    pub const IN_LOOP: VarFlags = VarFlags(1 << 7);
    /// Read or written inside a `try`, `catch` or `finally`: with
    /// [`Self::ASSIGNED`] it stays a JavaScript variable (`localIsUsedInTryOrSync`).
    pub const IN_TRY: VarFlags = VarFlags(1 << 8);

    pub fn has(self, f: VarFlags) -> bool {
        self.0 & f.0 == f.0
    }
    pub fn set(&mut self, f: VarFlags) {
        self.0 |= f.0;
    }
}

/// `Arguments`.
///
/// Evaluation order: the receiver, `positional`, then `named`. Dart evaluates in
/// source order and accepts a named argument before a positional one
/// (`f(a: x(), y())`), which these two lists cannot express: the arguments of
/// a call are only built by [`Body::add_call_args`], which moves what would run
/// out of order to [`Expr::Let`]s around the call.
#[derive(Debug, Clone, Copy)]
pub struct Args {
    /// Reified type arguments of the call, written or inferred. In a constructor
    /// or factory, those of the class.
    pub types: List<TypeId>,
    pub positional: List<ExprId>,
    /// In the order of the source.
    pub named: List<(SymbolId, ExprId)>,
}

/// The result of [`Body::add_call_args`]. The call is built with `receiver` and
/// `args` and then wrapped with [`Body::wrap_lets`].
#[derive(Debug, Clone)]
pub struct CallArgs {
    pub receiver: Option<ExprId>,
    pub args: ArgsId,
    /// In evaluation order.
    pub lets: Vec<(VarId, ExprId)>,
}

/// `InstanceAccessKind`, without the ones that only errors have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// The static type of the receiver is a non-nullable interface.
    Instance,
    /// A member of `Object`, on a receiver that may be null, a function, a
    /// record or `dynamic`.
    Object,
}

/// `DynamicAccessKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DynamicKind {
    Dynamic,
    /// The receiver has type `Never`: the access is not reached.
    Never,
}

/// `FunctionAccessKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionKind {
    /// Static type `Function`: the arguments are checked at run time.
    Function,
    /// A function type.
    FunctionType,
}

/// The flags of `AsExpression` (`expressions.dart:4194`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AsFlags(pub u8);

impl AsFlags {
    /// Implicit: a failure is a `TypeError` of the assignment. `-O3` and `-O4`
    /// (`--omit-implicit-checks`) trust it.
    pub const TYPE_ERROR: AsFlags = AsFlags(1);
    pub const COVARIANCE: AsFlags = AsFlags(1 << 1);
    /// From `dynamic`.
    pub const DYNAMIC: AsFlags = AsFlags(1 << 2);
    /// Only the static type changes: never checked.
    pub const UNCHECKED: AsFlags = AsFlags(1 << 3);

    pub fn has(self, f: AsFlags) -> bool {
        self.0 & f.0 == f.0
    }
}

/// An expression. The names are those of Kernel.
#[derive(Debug, Clone, Copy)]
pub enum Expr {
    This,
    Constant(ConstId),
    VariableGet(VarId),
    VariableSet {
        var: VarId,
        value: ExprId,
    },

    // --- Properties ---------------------------------------------------------
    DynamicGet {
        receiver: ExprId,
        name: SymbolId,
        kind: DynamicKind,
    },
    /// Field or getter.
    InstanceGet {
        receiver: ExprId,
        target: Member,
        kind: Access,
    },
    InstanceTearOff {
        receiver: ExprId,
        target: FunctionElementId,
        kind: Access,
    },
    /// `.call` of a function.
    FunctionTearOff {
        receiver: ExprId,
    },
    DynamicSet {
        receiver: ExprId,
        name: SymbolId,
        value: ExprId,
        kind: DynamicKind,
    },
    /// Field or setter. The value is that of `value`.
    InstanceSet {
        receiver: ExprId,
        target: Member,
        value: ExprId,
    },
    /// Field or getter of a superclass, on `this`.
    SuperGet {
        target: Member,
    },
    SuperTearOff {
        target: FunctionElementId,
    },
    SuperSet {
        target: Member,
        value: ExprId,
    },
    /// Top-level variable, static field or getter. Reading a variable with an
    /// initializer that is not a constant may run it.
    StaticGet {
        target: Member,
    },
    StaticTearOff {
        target: FunctionElementId,
    },
    StaticSet {
        target: Member,
        value: ExprId,
    },
    /// `C.new` and `C.named` of a generative constructor or factory.
    ConstructorTearOff {
        target: FunctionElementId,
    },
    RecordIndexGet {
        receiver: ExprId,
        /// 0 for `$1`.
        index: u32,
    },
    RecordNameGet {
        receiver: ExprId,
        name: SymbolId,
    },

    // --- Invocations --------------------------------------------------------
    DynamicInvocation {
        receiver: ExprId,
        name: SymbolId,
        args: ArgsId,
        kind: DynamicKind,
    },
    /// Method or operator (except `==`) of the static type of the receiver.
    InstanceInvocation {
        receiver: ExprId,
        target: FunctionElementId,
        args: ArgsId,
        kind: Access,
    },
    /// `r.x(args)` with `x` a field or getter: the arguments are evaluated
    /// before the read of `x` (`_finishFieldGetterInvocation`,
    /// `inference_visitor_base.dart:3285`). The lowering of this crate writes
    /// that order with [`Expr::Let`]s and an [`Expr::FunctionInvocation`].
    InstanceGetterInvocation {
        receiver: ExprId,
        target: Member,
        args: ArgsId,
        kind: FunctionKind,
    },
    /// `f(args)` with `f` a value.
    FunctionInvocation {
        function: ExprId,
        args: ArgsId,
        kind: FunctionKind,
    },
    /// Call of a local function by its name.
    LocalFunctionInvocation {
        var: VarId,
        args: ArgsId,
    },
    /// `e == null`; `!=` is a [`Expr::Not`] around it.
    EqualsNull(ExprId),
    /// `left == right`: neither side is the literal `null`. The operator is
    /// only called with both sides non-null. `target` is the operator of the
    /// static type of `left`.
    EqualsCall {
        left: ExprId,
        right: ExprId,
        target: FunctionElementId,
    },
    SuperInvocation {
        target: FunctionElementId,
        args: ArgsId,
    },
    /// Top-level function, static method, factory, extension member.
    StaticInvocation {
        target: FunctionElementId,
        args: ArgsId,
    },
    /// Generative constructor.
    ConstructorInvocation {
        target: FunctionElementId,
        args: ArgsId,
    },
    /// The type arguments of a generic function value.
    Instantiation {
        function: ExprId,
        types: List<TypeId>,
    },

    // --- Operations ---------------------------------------------------------
    Not(ExprId),
    Logical {
        and: bool,
        left: ExprId,
        right: ExprId,
    },
    Conditional {
        condition: ExprId,
        then: ExprId,
        otherwise: ExprId,
    },
    StringConcatenation(List<ExprId>),
    Is {
        value: ExprId,
        ty: TypeId,
    },
    As {
        value: ExprId,
        ty: TypeId,
        flags: AsFlags,
    },
    /// `e!`.
    NullCheck(ExprId),
    /// The value is reachable only through this effect: `throw e`.
    Throw(ExprId),
    /// The exception of the enclosing [`Catch`], with its stack trace.
    Rethrow,
    Await(ExprId),
    /// `T` as a value, with type parameters in scope (a closed one is a
    /// [`Constant::Type`]).
    TypeLiteral(TypeId),

    // --- Literals -----------------------------------------------------------
    ListLiteral {
        element: TypeId,
        items: List<ExprId>,
    },
    SetLiteral {
        element: TypeId,
        items: List<ExprId>,
    },
    MapLiteral {
        key: TypeId,
        value: TypeId,
        entries: List<(ExprId, ExprId)>,
    },
    /// In source order; the shape is the static type.
    RecordLiteral {
        positional: List<ExprId>,
        named: List<(SymbolId, ExprId)>,
    },
    Function(FuncId),

    // --- Scopes -------------------------------------------------------------
    Let {
        var: VarId,
        value: ExprId,
        body: ExprId,
    },
    /// `BlockExpression`: the statements and then the value, in one scope.
    Block {
        stmts: List<StmtId>,
        value: ExprId,
    },
    LoadLibrary(LibraryId),
    CheckLibraryIsLoaded(LibraryId),
}

/// A statement.
#[derive(Debug, Clone, Copy)]
pub enum Stmt {
    Expression(ExprId),
    Block(List<StmtId>),
    Empty,
    /// Only with `--enable-asserts`; otherwise the lowering leaves it out.
    Assert {
        condition: ExprId,
        message: Option<ExprId>,
    },
    Labeled {
        label: LabelId,
        body: StmtId,
    },
    Break(LabelId),
    While {
        condition: ExprId,
        body: StmtId,
    },
    DoWhile {
        body: StmtId,
        condition: ExprId,
    },
    /// The initializers are the [`Stmt::Variable`]s of `vars`, in order. A
    /// captured variable is copied to a new one before the updates.
    For {
        vars: List<StmtId>,
        condition: Option<ExprId>,
        updates: List<ExprId>,
        body: StmtId,
    },
    /// The variable is new in each iteration.
    ForIn {
        var: VarId,
        iterable: ExprId,
        body: StmtId,
        is_async: bool,
    },
    /// The cases compare constants with `==` (`SwitchStatement`).
    Switch(SwitchId),
    /// `continue` to the case at `index` of the enclosing switch.
    ContinueSwitch {
        switch: SwitchId,
        index: u32,
    },
    If {
        condition: ExprId,
        then: StmtId,
        otherwise: Option<StmtId>,
    },
    Return(Option<ExprId>),
    Try(TryId),
    Yield {
        value: ExprId,
        star: bool,
    },
    /// Declares the variable. Without a value it is null, or not initialized
    /// when `late`; the value of a `late` one runs at the first read.
    Variable {
        var: VarId,
        value: Option<ExprId>,
    },
    Function {
        var: VarId,
        function: FuncId,
    },
}

/// `SwitchStatement`.
#[derive(Debug, Clone, Copy)]
pub struct Switch {
    pub value: ExprId,
    pub cases: List<Case>,
    /// Every value of the static type has a case (`isExplicitlyExhaustive`).
    pub exhaustive: bool,
}

/// `SwitchCase`: a case never falls into the next one; one that completes
/// leaves the switch.
#[derive(Debug, Clone, Copy)]
pub struct Case {
    /// The constants; empty with `is_default` for a lone `default:`.
    pub values: List<ExprId>,
    pub is_default: bool,
    pub body: StmtId,
}

/// `TryCatch` and `TryFinally` in one node: `finally` is outside the catches.
#[derive(Debug, Clone, Copy)]
pub struct Try {
    pub body: StmtId,
    pub catches: List<Catch>,
    pub finally: Option<StmtId>,
}

/// `Catch`.
#[derive(Debug, Clone, Copy)]
pub struct Catch {
    /// `dynamic` when not written: everything that is thrown.
    pub guard: TypeId,
    pub exception: Option<VarId>,
    pub stack_trace: Option<VarId>,
    pub body: StmtId,
}

/// `Initializer` of a generative constructor.
#[derive(Debug, Clone, Copy)]
pub enum Initializer {
    /// Also `this.x` of a parameter (the value reads the parameter), before
    /// all the others. The fields with an initializer of their own have it
    /// already, unless the constructor redirects.
    Field {
        field: VariableId,
        value: ExprId,
    },
    /// Runs the constructor of the superclass `class`, written or not. The
    /// fields of the mixins of [`Body::this_class`] are initialized before it,
    /// the last mixin first, and so are those of `class` and of the ones up to
    /// the class of `target` when they are mixin applications.
    Super {
        class: ClassId,
        /// `None`: an abstract `class` without constructors, which the elements
        /// give none. It initializes its fields and runs the unnamed
        /// constructor of its own superclass.
        target: Option<FunctionElementId>,
        args: ArgsId,
    },
    Redirecting {
        target: FunctionElementId,
        args: ArgsId,
    },
    Local {
        var: VarId,
        value: ExprId,
    },
    /// As [`Stmt::Assert`].
    Assert {
        condition: ExprId,
        message: Option<ExprId>,
    },
}

/// A constant (`constants.dart`), as far as an optimization or the inference
/// reads it. Every constant keeps the expression it came from: the emitter
/// writes the canonical object from it.
#[derive(Debug, Clone)]
pub struct Constant {
    pub value: ConstValue,
    /// `None` for the ones the lowering made (`null`, `true`).
    pub source: Option<(UnitId, ast::ExprId)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConstValue {
    Null,
    Bool(bool),
    /// An `int`: exact in a JavaScript number.
    Int(i64),
    /// A `double`; an integral one is also an `int` on the web.
    Double(f64),
    String(DartStr),
    Symbol,
    Type(TypeId),
    List {
        element: TypeId,
        items: List<ConstId>,
    },
    Set {
        element: TypeId,
        items: List<ConstId>,
    },
    /// Keys and values alternate.
    Map {
        key: TypeId,
        value: TypeId,
        entries: List<ConstId>,
    },
    Record,
    /// An object of a class of the program, enum values included.
    Instance {
        class: ClassId,
    },
    /// Static function, constructor or instantiation.
    TearOff {
        target: FunctionElementId,
    },
    /// Known to be a constant, not evaluated.
    Opaque,
}

impl PartialEq for List<ConstId> {
    fn eq(&self, o: &Self) -> bool {
        self.start == o.start && self.len == o.len
    }
}

impl Body {
    pub fn new(owner: Owner, unit: UnitId, this_class: Option<ClassId>) -> Body {
        Body {
            owner,
            unit,
            this_class,
            functions: Vec::new(),
            initializers: Vec::new(),
            value: None,
            exprs: Vec::new(),
            types: Vec::new(),
            offsets: Vec::new(),
            stmts: Vec::new(),
            vars: Vec::new(),
            args: Vec::new(),
            constants: Vec::new(),
            switches: Vec::new(),
            tries: Vec::new(),
            labels: 0,
            pools: Pools::default(),
        }
    }
    pub fn expr(&self, e: ExprId) -> Expr {
        self.exprs[e.index()]
    }
    pub fn ty(&self, e: ExprId) -> TypeId {
        self.types[e.index()]
    }
    pub fn stmt(&self, s: StmtId) -> Stmt {
        self.stmts[s.index()]
    }
    pub fn var(&self, v: VarId) -> &Var {
        &self.vars[v.index()]
    }
    pub fn arguments(&self, a: ArgsId) -> &Args {
        &self.args[a.index()]
    }
    pub fn constant(&self, c: ConstId) -> &Constant {
        &self.constants[c.index()]
    }
    pub fn function(&self, f: FuncId) -> &Function {
        &self.functions[f.index()]
    }
    pub fn list<T: Pooled>(&self, l: List<T>) -> &[T] {
        &T::pool(&self.pools)[l.start as usize..(l.start + l.len) as usize]
    }
    pub fn add_expr(&mut self, e: Expr, ty: TypeId, offset: u32) -> ExprId {
        self.exprs.push(e);
        self.types.push(ty);
        self.offsets.push(offset);
        ExprId(self.exprs.len() as u32 - 1)
    }
    pub fn add_stmt(&mut self, s: Stmt) -> StmtId {
        self.stmts.push(s);
        StmtId(self.stmts.len() as u32 - 1)
    }
    pub fn add_var(&mut self, v: Var) -> VarId {
        self.vars.push(v);
        VarId(self.vars.len() as u32 - 1)
    }
    pub fn add_args(&mut self, a: Args) -> ArgsId {
        self.args.push(a);
        ArgsId(self.args.len() as u32 - 1)
    }
    /// The arguments of a call, given in source order.
    ///
    /// As the CFE (`computeHoistingEndIndexForNamedArgumentsAnywhere`,
    /// `internal_ast.dart:504`): the longest suffix with every positional
    /// argument before every named one stays in place, since the lists keep its
    /// order; each argument before it goes to a variable. The receiver is
    /// evaluated before all of them, so it goes too. `this`, constants and
    /// closures stay: evaluating them has no effect and depends on none.
    ///
    /// `receiver` is whatever the call evaluates before the arguments. `r.x(args)`
    /// with `x` a field or getter reads `x` after them: the lowering moves the
    /// receiver and every argument to variables first ([`Self::hoist`]).
    pub fn add_call_args(
        &mut self,
        function: FuncId,
        receiver: Option<ExprId>,
        types: &[TypeId],
        source: &[(Option<SymbolId>, ExprId)],
    ) -> CallArgs {
        let end = hoisting_end(source);
        let mut lets = Vec::new();
        let receiver = match receiver {
            Some(r) if end > 0 => Some(self.hoist(function, r, &mut lets)),
            r => r,
        };
        let mut positional = Vec::with_capacity(source.len());
        let mut named = Vec::new();
        for (i, &(name, value)) in source.iter().enumerate() {
            let value = if i < end {
                self.hoist(function, value, &mut lets)
            } else {
                value
            };
            match name {
                Some(n) => named.push((n, value)),
                None => positional.push(value),
            }
        }
        let args = Args {
            types: self.add_list(types),
            positional: self.add_list(&positional),
            named: self.add_list(&named),
        };
        CallArgs {
            receiver,
            args: self.add_args(args),
            lets,
        }
    }

    /// Whether [`Self::add_call_args`] moves something out of these arguments.
    pub fn needs_lets(source: &[(Option<SymbolId>, ExprId)]) -> bool {
        hoisting_end(source) > 0
    }

    /// `let v1 = e1 in let v2 = e2 in body`.
    pub fn wrap_lets(&mut self, lets: &[(VarId, ExprId)], body: ExprId) -> ExprId {
        let (ty, offset) = (self.ty(body), self.offsets[body.index()]);
        lets.iter().rev().fold(body, |body, &(var, value)| {
            self.add_expr(Expr::Let { var, value, body }, ty, offset)
        })
    }

    /// Reading `e` again gives the same value, whatever runs in between.
    pub fn is_stable(&self, e: ExprId) -> bool {
        match self.expr(e) {
            Expr::This | Expr::Constant(_) => true,
            Expr::VariableGet(v) => {
                let v = self.var(v);
                v.kind == VarKind::Synthetic && v.flags.has(VarFlags::FINAL)
            }
            _ => false,
        }
    }

    /// Moves `e` to a variable, in `lets`, and gives the read of it. What has no
    /// effect and depends on none stays (`_hoist`).
    pub fn hoist(
        &mut self,
        function: FuncId,
        e: ExprId,
        lets: &mut Vec<(VarId, ExprId)>,
    ) -> ExprId {
        if self.is_stable(e) || matches!(self.expr(e), Expr::Function(_)) {
            return e;
        }
        let (ty, offset) = (self.ty(e), self.offsets[e.index()]);
        let var = self.add_var(Var {
            name: None,
            ty,
            kind: VarKind::Synthetic,
            flags: VarFlags::FINAL,
            function,
            default: None,
            offset,
        });
        lets.push((var, e));
        self.add_expr(Expr::VariableGet(var), ty, offset)
    }

    pub fn add_list<T: Pooled>(&mut self, items: &[T]) -> List<T> {
        if items.is_empty() {
            return List::EMPTY;
        }
        let pool = T::pool_mut(&mut self.pools);
        let start = pool.len() as u32;
        pool.extend_from_slice(items);
        List {
            start,
            len: items.len() as u32,
            item: PhantomData,
        }
    }
    pub fn add_constant(&mut self, c: Constant) -> ConstId {
        self.constants.push(c);
        ConstId(self.constants.len() as u32 - 1)
    }
    pub fn add_switch(&mut self, s: Switch) -> SwitchId {
        self.switches.push(s);
        SwitchId(self.switches.len() as u32 - 1)
    }
    pub fn add_try(&mut self, t: Try) -> TryId {
        self.tries.push(t);
        TryId(self.tries.len() as u32 - 1)
    }
    pub fn add_label(&mut self) -> LabelId {
        self.labels += 1;
        LabelId(self.labels - 1)
    }

    /// Calls `f` with each expression and statement directly in `s`.
    pub fn for_each_in(
        &self,
        s: StmtId,
        expr: &mut dyn FnMut(ExprId),
        stmt: &mut dyn FnMut(StmtId),
    ) {
        match self.stmt(s) {
            Stmt::Empty | Stmt::Break(_) | Stmt::ContinueSwitch { .. } | Stmt::Function { .. } => {}
            Stmt::Expression(e) => expr(e),
            Stmt::Block(l) => self.list(l).iter().for_each(|&s| stmt(s)),
            Stmt::Assert { condition, message } => {
                expr(condition);
                message.into_iter().for_each(expr);
            }
            Stmt::Labeled { body, .. } => stmt(body),
            Stmt::While { condition, body } => {
                expr(condition);
                stmt(body);
            }
            Stmt::DoWhile { body, condition } => {
                stmt(body);
                expr(condition);
            }
            Stmt::For {
                vars,
                condition,
                updates,
                body,
            } => {
                self.list(vars).iter().for_each(|&s| stmt(s));
                condition.into_iter().for_each(&mut *expr);
                stmt(body);
                self.list(updates).iter().for_each(|&e| expr(e));
            }
            Stmt::ForIn { iterable, body, .. } => {
                expr(iterable);
                stmt(body);
            }
            Stmt::Switch(id) => {
                let s = self.switches[id.index()];
                expr(s.value);
                for c in self.list(s.cases) {
                    self.list(c.values).iter().for_each(|&e| expr(e));
                    stmt(c.body);
                }
            }
            Stmt::If {
                condition,
                then,
                otherwise,
            } => {
                expr(condition);
                stmt(then);
                otherwise.into_iter().for_each(stmt);
            }
            Stmt::Return(e) => e.into_iter().for_each(expr),
            Stmt::Try(id) => {
                let t = self.tries[id.index()];
                stmt(t.body);
                self.list(t.catches).iter().for_each(|c| stmt(c.body));
                t.finally.into_iter().for_each(stmt);
            }
            Stmt::Yield { value, .. } => expr(value),
            Stmt::Variable { value, .. } => value.into_iter().for_each(expr),
        }
    }

    /// Calls `f` with each direct child of `e`, in evaluation order. The
    /// statements of a [`Expr::Block`] and the body of a [`Expr::Function`] are
    /// not expressions: the caller walks them.
    pub fn for_each_child(&self, e: ExprId, f: &mut dyn FnMut(ExprId)) {
        let args = |a: ArgsId, f: &mut dyn FnMut(ExprId)| {
            let a = self.arguments(a);
            self.list(a.positional).iter().for_each(|&x| f(x));
            self.list(a.named).iter().for_each(|&(_, x)| f(x));
        };
        match self.expr(e) {
            Expr::This
            | Expr::Constant(_)
            | Expr::VariableGet(_)
            | Expr::SuperGet { .. }
            | Expr::SuperTearOff { .. }
            | Expr::StaticGet { .. }
            | Expr::StaticTearOff { .. }
            | Expr::ConstructorTearOff { .. }
            | Expr::Rethrow
            | Expr::TypeLiteral(_)
            | Expr::Function(_)
            | Expr::LoadLibrary(_)
            | Expr::CheckLibraryIsLoaded(_) => {}
            Expr::VariableSet { value, .. }
            | Expr::SuperSet { value, .. }
            | Expr::StaticSet { value, .. }
            | Expr::Is { value, .. }
            | Expr::As { value, .. }
            | Expr::Block { value, .. } => f(value),
            Expr::DynamicGet { receiver, .. }
            | Expr::InstanceGet { receiver, .. }
            | Expr::InstanceTearOff { receiver, .. }
            | Expr::FunctionTearOff { receiver }
            | Expr::RecordIndexGet { receiver, .. }
            | Expr::RecordNameGet { receiver, .. } => f(receiver),
            Expr::DynamicSet {
                receiver, value, ..
            }
            | Expr::InstanceSet {
                receiver, value, ..
            } => {
                f(receiver);
                f(value);
            }
            Expr::DynamicInvocation {
                receiver, args: a, ..
            }
            | Expr::InstanceInvocation {
                receiver, args: a, ..
            }
            | Expr::InstanceGetterInvocation {
                receiver, args: a, ..
            }
            | Expr::FunctionInvocation {
                function: receiver,
                args: a,
                ..
            } => {
                f(receiver);
                args(a, f);
            }
            Expr::LocalFunctionInvocation { args: a, .. }
            | Expr::SuperInvocation { args: a, .. }
            | Expr::StaticInvocation { args: a, .. }
            | Expr::ConstructorInvocation { args: a, .. } => args(a, f),
            Expr::EqualsNull(x)
            | Expr::Not(x)
            | Expr::NullCheck(x)
            | Expr::Throw(x)
            | Expr::Await(x)
            | Expr::Instantiation { function: x, .. } => f(x),
            Expr::EqualsCall { left, right, .. } | Expr::Logical { left, right, .. } => {
                f(left);
                f(right);
            }
            Expr::Conditional {
                condition,
                then,
                otherwise,
            } => {
                f(condition);
                f(then);
                f(otherwise);
            }
            Expr::StringConcatenation(l) => self.list(l).iter().for_each(|&x| f(x)),
            Expr::ListLiteral { items, .. } | Expr::SetLiteral { items, .. } => {
                self.list(items).iter().for_each(|&x| f(x))
            }
            Expr::MapLiteral { entries, .. } => {
                for &(k, v) in self.list(entries) {
                    f(k);
                    f(v);
                }
            }
            Expr::RecordLiteral { positional, named } => {
                self.list(positional).iter().for_each(|&x| f(x));
                self.list(named).iter().for_each(|&(_, x)| f(x));
            }
            Expr::Let { value, body, .. } => {
                f(value);
                f(body);
            }
        }
    }
}

/// The number of leading arguments that [`Args`] would evaluate out of order.
fn hoisting_end(source: &[(Option<SymbolId>, ExprId)]) -> usize {
    let Some(last) = source.iter().rposition(|(name, _)| name.is_none()) else {
        return 0;
    };
    // The suffix that stays is the last run of positional arguments and the
    // named ones after it, provided that a named one comes before the run.
    source[..last]
        .iter()
        .rposition(|(name, _)| name.is_some())
        .map_or(0, |named| named + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: TypeId = TypeId(0);
    const MEMBER: FuncId = FuncId(0);

    fn test_body() -> Body {
        Body::new(Owner::Function(FunctionElementId(0)), UnitId(0), None)
    }

    /// An expression that the test recognizes by its offset, and with an effect.
    fn effect(b: &mut Body, offset: u32) -> ExprId {
        b.add_expr(Expr::Rethrow, T, offset)
    }

    /// The offsets of the effects of `e`, in the order `for_each_child` gives.
    fn order(b: &Body, e: ExprId, out: &mut Vec<u32>) {
        b.for_each_child(e, &mut |c| order(b, c, out));
        if matches!(b.expr(e), Expr::Rethrow) {
            out.push(b.offsets[e.index()]);
        }
    }

    /// Lowers `receiver.m(shape)`; `n` in the shape is a named argument.
    fn call(shape: &str) -> (Vec<u32>, usize) {
        let mut b = test_body();
        let mut names = dartforge_intern::Interner::default();
        let r = effect(&mut b, 0);
        let source: Vec<_> = shape
            .bytes()
            .enumerate()
            .map(|(i, k)| {
                let e = effect(&mut b, i as u32 + 1);
                ((k == b'n').then_some(names.intern(&i.to_string())), e)
            })
            .collect();
        let c = b.add_call_args(MEMBER, Some(r), &[], &source);
        assert_eq!(Body::needs_lets(&source), !c.lets.is_empty(), "{shape}");
        let invocation = b.add_expr(
            Expr::InstanceInvocation {
                receiver: c.receiver.unwrap(),
                target: FunctionElementId(0),
                args: c.args,
                kind: Access::Instance,
            },
            T,
            0,
        );
        let e = b.wrap_lets(&c.lets, invocation);
        let mut out = Vec::new();
        order(&b, e, &mut out);
        (out, c.lets.len())
    }

    /// Every mix of up to 6 arguments runs in source order, receiver first.
    #[test]
    fn arguments_run_in_source_order() {
        for n in 0..=6u32 {
            for bits in 0..1u32 << n {
                let shape: String = (0..n)
                    .map(|i| if bits >> i & 1 == 1 { 'n' } else { 'p' })
                    .collect();
                let (out, _) = call(&shape);
                assert_eq!(out, (0..=n).collect::<Vec<_>>(), "{shape}");
            }
        }
    }

    /// Only what would run out of order gets a variable (the receiver counts).
    #[test]
    fn hoists_only_the_needed_prefix() {
        for (shape, lets) in [
            ("", 0),
            ("pp", 0),
            ("ppnn", 0),
            ("np", 2),
            ("pnpn", 3),
            ("npnp", 4),
        ] {
            assert_eq!(call(shape).1, lets, "{shape}");
        }
    }

    /// `this` and constants have no effect and depend on none.
    #[test]
    fn does_not_hoist_this() {
        let mut b = test_body();
        let mut names = dartforge_intern::Interner::default();
        let this = b.add_expr(Expr::This, T, 0);
        let (x, y) = (effect(&mut b, 1), effect(&mut b, 2));
        let c = b.add_call_args(
            MEMBER,
            Some(this),
            &[],
            &[(Some(names.intern("a")), x), (None, y)],
        );
        assert_eq!(c.receiver, Some(this));
        assert_eq!(c.lets.len(), 1);
    }

    /// The nodes stay small: the bodies of a whole program are in memory at once
    /// during the global inference.
    #[test]
    fn node_sizes() {
        assert!(
            std::mem::size_of::<Expr>() <= 24,
            "{}",
            std::mem::size_of::<Expr>()
        );
        assert!(
            std::mem::size_of::<Stmt>() <= 28,
            "{}",
            std::mem::size_of::<Stmt>()
        );
    }
}
