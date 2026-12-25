//! From the syntax tree and the tables of the common inference to
//! [`kernel`](crate::kernel), one member at a time.
//!
//! It makes explicit what the CFE makes explicit for `dart2js`. The types and
//! the targets are the ones the inference recorded: nothing is resolved again,
//! and the type table is read-only. What is not covered, or not recorded, is a
//! [`Refusal`]: the member keeps the direct emitter. A guess here would be a
//! miscompilation, so a missing table entry is never given a default.

use crate::kernel::{
    Access, AsFlags, Body, Case, Catch, ConstValue, Constant, DynamicKind, Expr, ExprId, FuncId,
    Function, FunctionKind, LabelId, List, Member, Owner, Stmt, StmtId, Switch, Try, TryId, Var,
    VarFlags, VarId, VarKind,
};
use dartforge_elements::model::{
    ClassId, ClassKind, Element, FunctionElementId, FunctionKind as ElementKind, FunctionRef,
    Program, UnitId, VariableId,
};
use dartforge_frontend::ast::{
    self, AssignOp, BinaryOp, CollectionElement, CreationKeyword, ExprKind, ForInTarget, ForInit,
    StmtKind, StringPart, UnaryOp,
};
use dartforge_intern::{Interner, SymbolId};
use dartforge_types::constant::{integer_literal, real_literal};
use dartforge_types::resolve::OutlineTypes;
use dartforge_types::resolved::{BodyTypes, MemberRef, Resolved, UnitBodyTypes};
use dartforge_types::table::{CoreTypes, Type, TypeId, TypeParamId, TypeTable};

mod collections;
mod lookup;
mod members;
mod place;
mod reading;
mod statements;

use lookup::ElementType;
pub use members::lower_field;
use place::{Operand, Operator, Use, operator_text};

/// Why a member keeps the direct emitter: a construct or a missing fact. The
/// text is the key of the counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Refusal(pub &'static str);

type Lowered<T> = Result<T, Refusal>;

fn refuse<T>(reason: &'static str) -> Lowered<T> {
    Err(Refusal(reason))
}

/// What the compilation knows besides the program.
pub trait Facts {
    /// The value of a condition that the world already folded. The two must
    /// agree: the world does not keep what only the dead branch uses.
    fn condition(&self, unit: UnitId, e: ast::ExprId) -> Option<bool>;
    fn asserts(&self) -> bool;
    /// Some class has `c` as a mixin: its `super` is another one in each.
    fn mixed_in(&self, c: ClassId) -> bool;
    /// The body is read, not written: it may have what no part of the pipeline
    /// writes (`async`, the members of an extension type).
    fn only_read(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy)]
pub struct Input<'a> {
    pub program: &'a Program,
    pub interner: &'a Interner,
    pub table: &'a TypeTable,
    pub core: &'a CoreTypes,
    pub outline: &'a OutlineTypes,
    pub bodies: &'a BodyTypes,
    pub facts: &'a dyn Facts,
}

/// The body of a top-level function, method, accessor, operator or constructor.
pub fn lower_function(input: Input<'_>, f: FunctionElementId) -> Lowered<Body> {
    let element = input.program.function(f);
    let (unit, function) = match element.node {
        FunctionRef::Function { unit, function } => (unit, function),
        FunctionRef::Constructor { unit, member } => {
            return members::constructor(input, f, unit, member);
        }
        FunctionRef::None if element.kind == ElementKind::SyntheticConstructor => {
            return members::synthetic_constructor(input, f);
        }
        FunctionRef::None => return refuse("no body"),
    };
    if element.extension.is_some() {
        return refuse("extension member");
    }
    if let Some(c) = element.class
        && input.program.class(c).kind == ClassKind::ExtensionType
    {
        return refuse("extension type member");
    }
    let source = input.program.unit(unit).ast.function(function);
    if source.modifier != ast::AsyncModifier::None && !input.facts.only_read() {
        return refuse("async or generator");
    }
    let data = &input.outline.functions[f.0 as usize];
    let this_class = element.class.filter(|_| !element.static_);
    let mut l = Lower::new(
        input,
        Owner::Function(f),
        unit,
        this_class,
        data.return_type,
    )?;
    l.body.functions[0].generic = !data.type_params.is_empty();
    if source.modifier != ast::AsyncModifier::None {
        l.body.functions[0].modifier = source.modifier;
        l.body.functions[0].emitted_type = l.emitted(data.return_type);
        l.return_type = input.core.dynamic_;
    }
    l.parameters(
        source.parameters.as_deref().unwrap_or(&[]),
        f,
        element.class,
    )?;
    let body = l.function_body(&source.body)?;
    Ok(l.finish(body))
}

/// What a `break` or `continue` leaves.
struct Target {
    names: Vec<SymbolId>,
    /// A `break` without a name leaves it: a loop or a `switch`.
    breakable: bool,
    /// The label around the statement, and whether something leaves it.
    leave: (LabelId, bool),
    /// The label around the body of a loop.
    next: Option<(LabelId, bool)>,
}

struct Lower<'a> {
    input: Input<'a>,
    ast: &'a ast::Ast,
    types: &'a UnitBodyTypes,
    unit: UnitId,
    body: Body,
    /// The function whose body is being lowered.
    function: FuncId,
    scopes: Vec<Vec<(SymbolId, VarId)>>,
    /// The receivers of the `?.` of the selector chain being lowered.
    guards: Vec<(VarId, ExprId)>,
    cascades: Vec<VarId>,
    targets: Vec<Target>,
    /// How many loops of [`Self::function`] are open.
    loops: u32,
    /// The same for `try` statements, the ones around the function included.
    tries: u32,
    /// How many `catch` clauses of [`Self::function`] are open.
    catches: u32,
    return_type: TypeId,
    uses_this: bool,
}

impl<'a> Lower<'a> {
    // --- Types --------------------------------------------------------------

    fn type_of(&self, e: ast::ExprId) -> Lowered<TypeId> {
        self.types
            .get_type(e)
            .ok_or(Refusal("expression without type"))
    }

    fn get(&self, t: TypeId) -> &'a Type {
        self.input.table.get(self.input.table.canonical(t))
    }

    fn is_dynamic(&self, t: TypeId) -> bool {
        matches!(self.get(t), Type::Dynamic)
    }

    fn is_top(&self, t: TypeId) -> bool {
        matches!(self.get(t), Type::Dynamic | Type::Void)
            || self.input.table.canonical(t) == self.input.core.object_nullable
    }

    /// Whether `null` may be a value of `t`.
    fn accepts_null(&self, t: TypeId) -> bool {
        match self.get(t) {
            Type::Dynamic | Type::Void | Type::Null => true,
            Type::TypeParameter { param, nullable } => {
                *nullable || self.accepts_null(self.input.table.param(*param).bound)
            }
            Type::Intersection { bound, .. } => self.accepts_null(*bound),
            Type::FutureOr { arg, nullable } => *nullable || self.accepts_null(*arg),
            other => other.is_declared_nullable(),
        }
    }

    /// `t` without `?` when the table has it; `t`, which says less, otherwise.
    fn non_null(&self, t: TypeId) -> TypeId {
        let mut ty = self.get(t).clone();
        match &mut ty {
            Type::Interface { nullable, .. }
            | Type::Function { nullable, .. }
            | Type::Record { nullable, .. }
            | Type::TypeParameter { nullable, .. }
            | Type::FutureOr { nullable, .. }
            | Type::ExtensionType { nullable, .. } => *nullable = false,
            _ => return t,
        }
        self.input.table.intern_lookup(ty).unwrap_or(t)
    }

    /// `IncludesTypeParametersNonCovariantly`: a parameter of the class occurs in
    /// `t` other than covariantly.
    fn occurs_non_covariantly(&self, t: TypeId, of: &[TypeParamId], covariant: bool) -> bool {
        let rec = |t: TypeId, c: bool| self.occurs_non_covariantly(t, of, c);
        match self.get(t) {
            Type::TypeParameter { param, .. } => !covariant && of.contains(param),
            Type::Intersection { param, bound } => {
                !covariant && of.contains(param) || rec(*bound, covariant)
            }
            Type::Interface { args, .. } | Type::ExtensionType { args, .. } => {
                args.iter().any(|&a| rec(a, covariant))
            }
            Type::FutureOr { arg, .. } => rec(*arg, covariant),
            Type::Record {
                positional, named, ..
            } => {
                positional.iter().any(|&a| rec(a, covariant))
                    || named.iter().any(|&(_, a)| rec(a, covariant))
            }
            Type::Function {
                type_params,
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                // The bound of a type parameter is invariant.
                type_params.iter().any(|&p| {
                    let bound = self.input.table.param(p).bound;
                    rec(bound, true) || rec(bound, false)
                }) || rec(*ret, covariant)
                    || positional.iter().any(|&a| rec(a, !covariant))
                    || optional.iter().any(|&a| rec(a, !covariant))
                    || named.iter().any(|&(_, a, _)| rec(a, !covariant))
            }
            Type::Dynamic | Type::Void | Type::Never | Type::Null => false,
        }
    }

    // --- Members ------------------------------------------------------------

    fn resolved(&self, e: ast::ExprId) -> Option<&'a Resolved> {
        self.types.get_resolved(e)
    }

    fn member(&self, m: MemberRef) -> Member {
        match m {
            MemberRef::Variable(v) => Member::Field(v),
            MemberRef::Function(f) => self.function_member(f),
        }
    }

    fn function_member(&self, f: FunctionElementId) -> Member {
        let element = self.input.program.function(f);
        match (element.kind, element.variable) {
            (ElementKind::ImplicitAccessor, Some(v)) => Member::Field(v),
            _ => Member::Function(f),
        }
    }

    fn is_static(&self, m: Member) -> bool {
        match m {
            Member::Field(v) => {
                let v = self.input.program.variable(v);
                v.static_ || (v.class.is_none() && v.extension.is_none())
            }
            Member::Function(f) => {
                let f = self.input.program.function(f);
                f.static_ || (f.class.is_none() && f.extension.is_none())
            }
        }
    }

    fn class_of(&self, m: Member) -> Option<ClassId> {
        match m {
            Member::Field(v) => self.input.program.variable(v).class,
            Member::Function(f) => self.input.program.function(f).class,
        }
    }

    fn kind_of(&self, f: FunctionElementId) -> ElementKind {
        self.input.program.function(f).kind
    }

    fn variable_type(&self, v: VariableId) -> Lowered<TypeId> {
        let data = &self.input.outline.variables[v.0 as usize];
        data.declared_type
            .or(data.inferred)
            .ok_or(Refusal("field without type"))
    }

    /// The type of the value a member gives, in terms of its class.
    fn result_type(&self, m: Member) -> Lowered<TypeId> {
        match m {
            Member::Field(v) => self.variable_type(v),
            Member::Function(f) => Ok(self.input.outline.functions[f.0 as usize].return_type),
        }
    }

    /// The members this lowering does not model.
    fn supported_class(&self, c: ClassId) -> Lowered<()> {
        match self.input.program.class(c).kind {
            ClassKind::ExtensionType if !self.input.facts.only_read() => {
                refuse("extension type member")
            }
            _ => Ok(()),
        }
    }

    /// `emittedValueType`: of `Future<T>`, `Stream<T>`, `Iterable<T>`.
    fn emitted(&self, t: TypeId) -> TypeId {
        match self.get(t) {
            Type::Interface { args, .. } => match args[..] {
                [a] => a,
                _ => self.input.core.dynamic_,
            },
            Type::FutureOr { arg, .. } => *arg,
            _ => self.input.core.dynamic_,
        }
    }

    fn supported(&self, m: Member) -> Lowered<()> {
        if let Some(c) = self.class_of(m) {
            self.supported_class(c)?;
        }
        let program = self.input.program;
        let (extension, static_) = match m {
            Member::Field(v) => (program.variable(v).extension, program.variable(v).static_),
            Member::Function(f) => (program.function(f).extension, program.function(f).static_),
        };
        if extension.is_some() && !static_ {
            return refuse("extension member");
        }
        Ok(())
    }

    /// Whether the class of this body has one superclass.
    fn super_allowed(&self) -> Lowered<()> {
        let class = self
            .body
            .this_class
            .ok_or(Refusal("super outside a class"))?;
        if self.input.program.class(class).kind == ClassKind::Mixin
            || self.input.facts.mixed_in(class)
        {
            return refuse("super in a mixin");
        }
        Ok(())
    }

    fn is_super(&self, e: ast::ExprId) -> bool {
        matches!(self.ast.expr(e).kind, ExprKind::Super)
    }

    /// The check of a value whose type is covariant in the class
    /// (`returnedTypeParametersOccurNonCovariantly`); `this` needs none.
    fn covariance_check(&mut self, value: ExprId, m: Member, on_this: bool) -> Lowered<ExprId> {
        let Some(c) = self.class_of(m) else {
            return Ok(value);
        };
        let params = &self.input.outline.classes[c.0 as usize].type_params;
        if on_this || params.is_empty() {
            return Ok(value);
        }
        if !self.occurs_non_covariantly(self.result_type(m)?, params, true) {
            return Ok(value);
        }
        let (ty, offset) = (self.body.ty(value), self.body.offsets[value.index()]);
        let flags = AsFlags(AsFlags::TYPE_ERROR.0 | AsFlags::COVARIANCE.0);
        Ok(self
            .body
            .add_expr(Expr::As { value, ty, flags }, ty, offset))
    }

    // --- Building -----------------------------------------------------------

    fn at(&self, e: ast::ExprId) -> u32 {
        self.ast.expr(e).span.start as u32
    }

    fn constant(&mut self, value: ConstValue, source: Option<ast::ExprId>, ty: TypeId) -> ExprId {
        let offset = source.map_or(0, |e| self.at(e));
        let unit = self.unit;
        let c = self.body.add_constant(Constant {
            value,
            source: source.map(|e| (unit, e)),
        });
        self.body.add_expr(Expr::Constant(c), ty, offset)
    }

    fn null(&mut self) -> ExprId {
        self.constant(ConstValue::Null, None, self.input.core.null)
    }

    fn this(&mut self, ty: TypeId, offset: u32) -> Lowered<ExprId> {
        if self.body.this_class.is_none() {
            return refuse("this outside a class");
        }
        self.uses_this = true;
        Ok(self.body.add_expr(Expr::This, ty, offset))
    }

    /// `this` that the source does not write.
    fn implicit_this(&mut self, offset: u32) -> Lowered<ExprId> {
        let class = self
            .body
            .this_class
            .ok_or(Refusal("this outside a class"))?;
        let params = &self.input.outline.classes[class.0 as usize].type_params;
        let args = params
            .iter()
            .map(|&param| {
                self.input.table.intern_lookup(Type::TypeParameter {
                    param,
                    nullable: false,
                })
            })
            .collect::<Option<Box<[TypeId]>>>()
            .ok_or(Refusal("type of this"))?;
        let ty = self
            .input
            .table
            .intern_lookup(Type::Interface {
                class,
                args,
                nullable: false,
            })
            .ok_or(Refusal("type of this"))?;
        self.this(ty, offset)
    }

    fn synthetic(&mut self, value: ExprId) -> VarId {
        let (ty, offset) = (self.body.ty(value), self.body.offsets[value.index()]);
        self.body.add_var(Var {
            name: None,
            ty,
            kind: VarKind::Synthetic,
            flags: VarFlags::FINAL,
            function: self.function,
            default: None,
            offset,
        })
    }

    fn read(&mut self, var: VarId, ty: TypeId, offset: u32) -> ExprId {
        self.body.add_expr(Expr::VariableGet(var), ty, offset)
    }

    /// The implicit conversion of `value` to `to`: only a `dynamic` one needs a
    /// check, since the program has no type errors.
    fn coerce(&mut self, value: ExprId, to: TypeId) -> ExprId {
        if !self.is_dynamic(self.body.ty(value)) || self.is_top(to) {
            return value;
        }
        let flags = AsFlags(AsFlags::TYPE_ERROR.0 | AsFlags::DYNAMIC.0);
        let offset = self.body.offsets[value.index()];
        self.body.add_expr(
            Expr::As {
                value,
                ty: to,
                flags,
            },
            to,
            offset,
        )
    }

    fn coerced(&mut self, e: ast::ExprId, to: TypeId) -> Lowered<ExprId> {
        let value = self.expr(e)?;
        Ok(self.coerce(value, to))
    }

    fn condition(&mut self, e: ast::ExprId) -> Lowered<ExprId> {
        self.coerced(e, self.input.core.bool_)
    }

    // --- Variables ----------------------------------------------------------

    /// The variable `name` denotes here, which is about to be read or written.
    fn lookup(&mut self, name: SymbolId) -> Lowered<VarId> {
        let var = self
            .scopes
            .iter()
            .rev()
            .flat_map(|s| s.iter().rev())
            .find(|(n, _)| *n == name)
            .map(|&(_, v)| v)
            .ok_or(Refusal("local not in scope"))?;
        let v = &mut self.body.vars[var.index()];
        if v.function != self.function {
            v.flags.set(VarFlags::CAPTURED);
        }
        if self.tries > 0 {
            v.flags.set(VarFlags::IN_TRY);
        }
        Ok(var)
    }

    fn declare(&mut self, name: ast::Name, ty: TypeId, kind: VarKind, flags: VarFlags) -> VarId {
        let mut flags = flags;
        if self.loops > 0 {
            flags.set(VarFlags::IN_LOOP);
        }
        let var = self.body.add_var(Var {
            name: Some(name.sym),
            ty,
            kind,
            flags,
            function: self.function,
            default: None,
            offset: name.span.start as u32,
        });
        // `_` may bind nothing, by the version of the language: a read of it is
        // refused instead of asking.
        if self.input.interner.resolve(name.sym) != "_" {
            self.scopes
                .last_mut()
                .expect("a member has a scope")
                .push((name.sym, var));
        }
        var
    }

    fn scoped<T>(&mut self, f: impl FnOnce(&mut Self) -> Lowered<T>) -> Lowered<T> {
        self.scopes.push(Vec::new());
        let r = f(self);
        self.scopes.pop();
        r
    }

    fn parameters(
        &mut self,
        source: &'a [ast::Parameter],
        f: FunctionElementId,
        class: Option<ClassId>,
    ) -> Lowered<()> {
        let data = &self.input.outline.functions[f.0 as usize].parameters;
        if data.len() != source.len() {
            return refuse("parameters without types");
        }
        let class_params: &[TypeParamId] = class.map_or(&[], |c| {
            &self.input.outline.classes[c.0 as usize].type_params
        });
        let (mut positional, mut named, mut required) = (Vec::new(), Vec::new(), 0);
        for (p, d) in source.iter().zip(data.iter()) {
            let Some(name) = p.name.filter(|n| Some(n.sym) == d.name) else {
                return refuse("parameters without types");
            };
            let mut flags = parameter_flags(p);
            // More parameters than the CFE marks: a check too many, not one
            // missing.
            if dartforge_types::ops::mentions_parameters(d.ty, class_params, self.input.table) {
                flags.set(VarFlags::COVARIANT_BY_CLASS);
            }
            let kind = if p.kind == ast::ParameterKind::Named {
                VarKind::Named
            } else {
                VarKind::Positional
            };
            let var = self.declare(name, d.ty, kind, flags);
            match p.kind {
                ast::ParameterKind::Required => {
                    required += 1;
                    positional.push(var);
                }
                ast::ParameterKind::Optional => positional.push(var),
                ast::ParameterKind::Named => {
                    // The name of the call may differ (`{this._x}` of 3.12).
                    if d.external_name.is_some_and(|n| n != name.sym) {
                        return refuse("private named parameter");
                    }
                    named.push(var);
                }
            }
            if let Some(e) = p.default_value {
                let value = self.constant_context(e, d.ty)?;
                self.body.vars[var.index()].default = Some(value);
            }
        }
        self.set_parameters(&positional, required, &named);
        Ok(())
    }

    fn set_parameters(&mut self, positional: &[VarId], required: u32, named: &[VarId]) {
        let positional = self.body.add_list(positional);
        let named = self.body.add_list(named);
        let function = &mut self.body.functions[self.function.index()];
        (function.positional, function.named) = (positional, named);
        function.required = required;
    }

    /// The parameters of a closure: their types are those of its locals.
    fn closure_parameters(&mut self, source: &'a [ast::Parameter]) -> Lowered<()> {
        let (mut positional, mut named, mut required) = (Vec::new(), Vec::new(), 0);
        for p in source {
            let name = p.name.ok_or(Refusal("parameters without types"))?;
            let ty = self
                .types
                .local_type(name.span.start)
                .ok_or(Refusal("parameters without types"))?;
            let kind = if p.kind == ast::ParameterKind::Named {
                VarKind::Named
            } else {
                VarKind::Positional
            };
            let var = self.declare(name, ty, kind, parameter_flags(p));
            match p.kind {
                ast::ParameterKind::Named => named.push(var),
                ast::ParameterKind::Optional => positional.push(var),
                ast::ParameterKind::Required => {
                    required += 1;
                    positional.push(var);
                }
            }
            if let Some(e) = p.default_value {
                let value = self.constant_context(e, ty)?;
                self.body.vars[var.index()].default = Some(value);
            }
        }
        self.set_parameters(&positional, required, &named);
        Ok(())
    }

    fn function_body(&mut self, source: &'a ast::FunctionBody) -> Lowered<StmtId> {
        match source {
            ast::FunctionBody::Block(s) => self.stmt(*s),
            ast::FunctionBody::Expression(e) => {
                let value = self.coerced(*e, self.return_type)?;
                Ok(self.body.add_stmt(Stmt::Return(Some(value))))
            }
            ast::FunctionBody::Empty => refuse("no body"),
            ast::FunctionBody::Native(_) => refuse("native body"),
        }
    }

    // --- Expressions --------------------------------------------------------

    /// A whole expression: the `?.` inside its selector chain end here.
    fn expr(&mut self, e: ast::ExprId) -> Lowered<ExprId> {
        if self.types.implicit_calls.contains(&e) {
            return refuse("implicit call tear-off");
        }
        if let Some(b) = self.input.facts.condition(self.unit, e) {
            return Ok(self.constant(ConstValue::Bool(b), Some(e), self.input.core.bool_));
        }
        let outer = std::mem::take(&mut self.guards);
        let value = self.chain(e);
        let guards = std::mem::replace(&mut self.guards, outer);
        let mut value = value?;
        let ty = self.type_of(e)?;
        if let Some(types) = self.types.tearoff_instantiation(e) {
            if !guards.is_empty() {
                return refuse("instantiated tear-off");
            }
            let types = self.body.add_list(types);
            let function = value;
            let offset = self.at(e);
            value = self
                .body
                .add_expr(Expr::Instantiation { function, types }, ty, offset);
        }
        Ok(self.close(&guards, value, ty, e))
    }

    /// `let g = receiver in g == null ? null : value`, for each guard.
    fn close(
        &mut self,
        guards: &[(VarId, ExprId)],
        value: ExprId,
        ty: TypeId,
        e: ast::ExprId,
    ) -> ExprId {
        let offset = self.at(e);
        guards.iter().rev().fold(value, |value, &(var, receiver)| {
            let read = self.read(var, self.body.ty(receiver), offset);
            let condition =
                self.body
                    .add_expr(Expr::EqualsNull(read), self.input.core.bool_, offset);
            let then = self.null();
            let body = self.body.add_expr(
                Expr::Conditional {
                    condition,
                    then,
                    otherwise: value,
                },
                ty,
                offset,
            );
            self.body.add_expr(
                Expr::Let {
                    var,
                    value: receiver,
                    body,
                },
                ty,
                offset,
            )
        })
    }

    /// The receiver of a selector: it is in the same chain.
    fn receiver(&mut self, e: ast::ExprId, null_aware: bool) -> Lowered<ExprId> {
        if self.types.implicit_calls.contains(&e) {
            return refuse("implicit call tear-off");
        }
        // The operand of `e!` has a context, `T?`, that may instantiate it.
        if self.types.tearoff_instantiation(e).is_some() {
            return refuse("instantiated receiver");
        }
        let value = self.chain(e)?;
        if !null_aware {
            return Ok(value);
        }
        let var = self.synthetic(value);
        self.guards.push((var, value));
        let ty = self.non_null(self.body.ty(value));
        Ok(self.read(var, ty, self.at(e)))
    }

    fn chain(&mut self, e: ast::ExprId) -> Lowered<ExprId> {
        let offset = self.at(e);
        let core = self.input.core;
        match &self.ast.expr(e).kind {
            ExprKind::Int(span) => {
                let ty = self.type_of(e)?;
                let text = &self.input.program.unit(self.unit).source[span.start..span.end];
                let value = integer_literal(text).ok_or(Refusal("integer literal"))?;
                // A hexadecimal above 2^63 wraps around, and a JavaScript number
                // does not hold every integer.
                if !(0..=1 << 53).contains(&value) {
                    return refuse("integer literal");
                }
                let value = if self.input.table.canonical(ty) == core.double {
                    ConstValue::Double(value as f64)
                } else {
                    ConstValue::Int(value)
                };
                Ok(self.constant(value, Some(e), ty))
            }
            ExprKind::Double(span) => {
                let text = &self.input.program.unit(self.unit).source[span.start..span.end];
                let value = real_literal(text).ok_or(Refusal("double literal"))?;
                Ok(self.constant(ConstValue::Double(value), Some(e), core.double))
            }
            ExprKind::Bool(b) => Ok(self.constant(ConstValue::Bool(*b), Some(e), core.bool_)),
            ExprKind::Null => Ok(self.constant(ConstValue::Null, Some(e), core.null)),
            ExprKind::String(lit) => self.string(e, lit),
            ExprKind::Symbol(_) => Ok(self.constant(ConstValue::Symbol, Some(e), core.symbol)),
            ExprKind::Identifier(name) => self.identifier(e, *name),
            ExprKind::This => {
                let ty = self.type_of(e)?;
                self.this(ty, offset)
            }
            ExprKind::Parenthesized(inner) => self.expr(*inner),
            ExprKind::Property {
                target, null_aware, ..
            } => self.property(e, *target, *null_aware),
            ExprKind::Index {
                target,
                index,
                null_aware,
            } => self.index(e, *target, *index, *null_aware),
            ExprKind::Call { target, arguments } => self.call(e, *target, arguments),
            ExprKind::InstanceCreation {
                keyword: Some(CreationKeyword::Const),
                ..
            } if !self.input.facts.only_read() => self.opaque(e),
            ExprKind::InstanceCreation { arguments, .. } => match self.resolved(e) {
                Some(Resolved::Constructor(f)) => self.construct(e, *f, arguments),
                _ => refuse("constructor not recorded"),
            },
            ExprKind::Unary { op, operand } => self.unary(e, *op, *operand),
            ExprKind::Binary { op, left, right } => self.binary(e, *op, *left, *right),
            ExprKind::Conditional {
                condition,
                then,
                else_,
            } => {
                let ty = self.type_of(e)?;
                // The dead branch may use what the world does not keep.
                if let Some(b) = self.input.facts.condition(self.unit, *condition) {
                    return self.coerced(if b { *then } else { *else_ }, ty);
                }
                let condition = self.condition(*condition)?;
                let then = self.coerced(*then, ty)?;
                let otherwise = self.coerced(*else_, ty)?;
                Ok(self.body.add_expr(
                    Expr::Conditional {
                        condition,
                        then,
                        otherwise,
                    },
                    ty,
                    offset,
                ))
            }
            ExprKind::Is { value, ty, negated } => {
                let ty = self.annotation(*ty)?;
                let value = self.expr(*value)?;
                let test = self
                    .body
                    .add_expr(Expr::Is { value, ty }, core.bool_, offset);
                Ok(if *negated {
                    self.body.add_expr(Expr::Not(test), core.bool_, offset)
                } else {
                    test
                })
            }
            ExprKind::As { value, ty } => {
                let ty = self.annotation(*ty)?;
                let value = self.expr(*value)?;
                let flags = AsFlags::default();
                Ok(self
                    .body
                    .add_expr(Expr::As { value, ty, flags }, ty, offset))
            }
            ExprKind::Assign {
                op: AssignOp::Assign,
                target,
                value,
            } => self.assign(e, *target, *value, Use::New),
            ExprKind::Assign {
                op: AssignOp::Compound(op),
                target,
                value,
            } => self.compound(e, *op, *target, Operand::Value(*value), Use::New),
            ExprKind::Cascade {
                target,
                sections,
                null_aware,
            } => self.cascade(e, *target, sections, *null_aware),
            ExprKind::CascadeTarget => {
                let var = *self.cascades.last().ok_or(Refusal("cascade target"))?;
                let ty = self.body.var(var).ty;
                Ok(self.read(var, ty, offset))
            }
            ExprKind::Throw(value) => {
                let value = self.expr(*value)?;
                Ok(self.body.add_expr(Expr::Throw(value), core.never, offset))
            }
            ExprKind::List { const_: true, .. }
            | ExprKind::SetOrMap { const_: true, .. }
            | ExprKind::Record { const_: true, .. }
                if !self.input.facts.only_read() =>
            {
                self.opaque(e)
            }
            ExprKind::List { elements, .. } => {
                let ty = self.type_of(e)?;
                let Type::Interface { args, .. } = self.get(ty) else {
                    return refuse("list literal type");
                };
                let &[element] = &args[..] else {
                    return refuse("list literal type");
                };
                self.collection(elements, ty, element, true, offset)
            }
            ExprKind::SetOrMap { elements, .. } => self.set_or_map(e, elements),
            ExprKind::Record {
                positional, named, ..
            } if self.input.facts.only_read() => {
                let ty = self.type_of(e)?;
                let positional =
                    (positional.iter().map(|&x| self.expr(x))).collect::<Lowered<Vec<_>>>()?;
                let named = (named.iter().map(|&(n, x)| Ok((n.sym, self.expr(x)?))))
                    .collect::<Lowered<Vec<_>>>()?;
                let positional = self.body.add_list(&positional);
                let named = self.body.add_list(&named);
                let literal = Expr::RecordLiteral { positional, named };
                Ok(self.body.add_expr(literal, ty, offset))
            }
            ExprKind::Record { .. } => refuse("record"),
            ExprKind::FunctionExpression(f) => {
                let ty = self.type_of(e)?;
                let f = self.closure(*f, ty)?;
                Ok(self.body.add_expr(Expr::Function(f), ty, offset))
            }
            ExprKind::TypeArguments { target, type_args } if self.input.facts.only_read() => {
                self.type_arguments_of(e, *target, type_args)
            }
            ExprKind::PatternAssign { pattern, value } if self.input.facts.only_read() => {
                self.pattern_assignment(e, *pattern, *value)
            }
            ExprKind::Switch { value, cases } if self.input.facts.only_read() => {
                self.switch_expression(e, *value, cases)
            }
            ExprKind::TypeArguments { .. } => refuse("explicit instantiation"),
            ExprKind::PatternAssign { .. } => refuse("pattern"),
            ExprKind::Switch { .. } => refuse("switch expression"),
            ExprKind::Await(x) if self.input.facts.only_read() => {
                let value = self.expr(*x)?;
                let ty = self.type_of(e)?;
                Ok(self.body.add_expr(Expr::Await(value), ty, offset))
            }
            ExprKind::Await(_) => refuse("await"),
            // Only the clause of the same function: a closure has none.
            ExprKind::Rethrow if self.catches == 0 => refuse("rethrow outside a catch"),
            ExprKind::Rethrow => Ok(self.body.add_expr(Expr::Rethrow, core.never, offset)),
            ExprKind::Super => refuse("super operator"),
            ExprKind::DotShorthand { .. } => refuse("dot shorthand"),
        }
    }

    /// An expression in a constant context, which only the emitter evaluates.
    fn constant_context(&mut self, e: ast::ExprId, ty: TypeId) -> Lowered<ExprId> {
        if self.input.facts.only_read() {
            return self.coerced(e, ty);
        }
        Ok(self.constant(ConstValue::Opaque, Some(e), ty))
    }

    /// A constant that only the emitter evaluates.
    fn opaque(&mut self, e: ast::ExprId) -> Lowered<ExprId> {
        let ty = self.type_of(e)?;
        Ok(self.constant(ConstValue::Opaque, Some(e), ty))
    }

    fn annotation(&self, t: ast::TypeId) -> Lowered<TypeId> {
        self.types
            .annotation_types
            .get(&t)
            .copied()
            .ok_or(Refusal("annotation without type"))
    }

    fn string(&mut self, e: ast::ExprId, lit: &'a ast::StringLit) -> Lowered<ExprId> {
        let ty = self.input.core.string;
        if let Some(value) = lit.constant_value() {
            return Ok(self.constant(ConstValue::String(value), Some(e), ty));
        }
        let mut parts = Vec::with_capacity(lit.parts.len());
        for p in lit.parts.iter() {
            if matches!(p, StringPart::Text(t) if t.is_empty()) {
                continue;
            }
            parts.push(match p {
                StringPart::Text(t) => self.constant(ConstValue::String(t.clone()), None, ty),
                StringPart::Interpolation(x) => self.expr(*x)?,
            });
        }
        let parts = self.body.add_list(&parts);
        Ok(self
            .body
            .add_expr(Expr::StringConcatenation(parts), ty, self.at(e)))
    }

    fn identifier(&mut self, e: ast::ExprId, name: ast::Name) -> Lowered<ExprId> {
        let offset = self.at(e);
        match self.resolved(e) {
            Some(Resolved::Local(_) | Resolved::Parameter { .. }) => {
                let var = self.lookup(name.sym)?;
                let ty = self.type_of(e)?;
                Ok(self.read(var, ty, offset))
            }
            Some(Resolved::Element(el)) => self.element(e, *el),
            Some(Resolved::Member {
                member,
                via_super: false,
                ..
            }) => {
                let m = self.member(*member);
                self.supported(m)?;
                if self.is_static(m) {
                    return self.static_get(e, m);
                }
                let this = self.implicit_this(offset)?;
                self.instance_get(e, this, m, true)
            }
            Some(Resolved::Member { .. }) => refuse("super member"),
            Some(Resolved::TypeParameter(_)) => self.type_literal(e),
            Some(Resolved::ExtensionMember { member, .. }) => self.extension_get(e, *member, None),
            Some(
                Resolved::Prefix(_)
                | Resolved::Dynamic
                | Resolved::Constructor(_)
                | Resolved::ForwardedConstructor { .. },
            )
            | None => refuse("identifier not recorded"),
        }
    }

    fn element(&mut self, e: ast::ExprId, el: Element) -> Lowered<ExprId> {
        match el {
            Element::Variable(v) => self.static_get(e, Member::Field(v)),
            Element::Function(f) => {
                let m = self.function_member(f);
                self.static_get(e, m)
            }
            Element::Class(_) | Element::Typedef(_) => self.type_literal(e),
            Element::Extension(_) | Element::Prefix(..) => refuse("identifier not recorded"),
        }
    }

    fn type_literal(&mut self, e: ast::ExprId) -> Lowered<ExprId> {
        if !self.input.facts.only_read() {
            return refuse("type literal");
        }
        let ty = self.type_of(e)?;
        Ok(self.unknown(ty))
    }

    fn static_get(&mut self, e: ast::ExprId, target: Member) -> Lowered<ExprId> {
        self.supported(target)?;
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        match target {
            Member::Field(v)
                if self.input.program.variable(v).const_ && !self.input.facts.only_read() =>
            {
                Ok(self.constant(ConstValue::Opaque, Some(e), ty))
            }
            Member::Function(f) if self.kind_of(f) == ElementKind::Function => Ok(self
                .body
                .add_expr(Expr::StaticTearOff { target: f }, ty, offset)),
            Member::Function(f) if self.kind_of(f) != ElementKind::Getter => {
                refuse("static read target")
            }
            _ => Ok(self.body.add_expr(Expr::StaticGet { target }, ty, offset)),
        }
    }

    /// Only a member of `Object` has a receiver that may be null: the static
    /// type of any other receiver is not nullable, whatever its node says.
    fn access(&self, receiver: ExprId, target: Member) -> Access {
        if self.class_of(target) == self.input.core.object_class
            && self.accepts_null(self.body.ty(receiver))
        {
            Access::Object
        } else {
            Access::Instance
        }
    }

    fn instance_get(
        &mut self,
        e: ast::ExprId,
        receiver: ExprId,
        target: Member,
        on_this: bool,
    ) -> Lowered<ExprId> {
        let (ty, offset, kind) = (self.type_of(e)?, self.at(e), self.access(receiver, target));
        let value = match target {
            Member::Function(f) => match self.kind_of(f) {
                ElementKind::Function | ElementKind::Operator => {
                    return Ok(self.body.add_expr(
                        Expr::InstanceTearOff {
                            receiver,
                            target: f,
                            kind,
                        },
                        ty,
                        offset,
                    ));
                }
                ElementKind::Getter => Expr::InstanceGet {
                    receiver,
                    target,
                    kind,
                },
                _ => return refuse("instance read target"),
            },
            Member::Field(_) => Expr::InstanceGet {
                receiver,
                target,
                kind,
            },
        };
        let value = self.body.add_expr(value, ty, offset);
        self.covariance_check(value, target, on_this)
    }

    fn is_this(&self, e: ast::ExprId) -> bool {
        match &self.ast.expr(e).kind {
            ExprKind::This => true,
            ExprKind::Parenthesized(x) => self.is_this(*x),
            _ => false,
        }
    }

    fn property(
        &mut self,
        e: ast::ExprId,
        target: ast::ExprId,
        null_aware: bool,
    ) -> Lowered<ExprId> {
        let ExprKind::Property { name, .. } = &self.ast.expr(e).kind else {
            return refuse("property");
        };
        match self.resolved(e) {
            Some(Resolved::Element(el)) => self.element(e, *el),
            Some(Resolved::Member {
                member,
                via_super: false,
                ..
            }) => {
                let m = self.member(*member);
                self.supported(m)?;
                if self.is_static(m) {
                    return self.static_get(e, m);
                }
                if self.is_super(target) {
                    return self.super_get(e, m);
                }
                let receiver = self.receiver(target, null_aware)?;
                self.instance_get(e, receiver, m, self.is_this(target))
            }
            Some(Resolved::Dynamic) => {
                let receiver = self.receiver(target, null_aware)?;
                let (ty, offset) = (self.type_of(e)?, self.at(e));
                if self.is_call_of_function(receiver, *name) {
                    let get = Expr::FunctionTearOff { receiver };
                    return Ok(self.body.add_expr(get, ty, offset));
                }
                Ok(self.body.add_expr(
                    Expr::DynamicGet {
                        receiver,
                        name: name.sym,
                        kind: DynamicKind::Dynamic,
                    },
                    ty,
                    offset,
                ))
            }
            Some(Resolved::Member { member, .. }) => self.super_get(e, self.member(*member)),
            Some(Resolved::ExtensionMember { member, .. }) => {
                self.extension_get(e, *member, Some((target, *name, null_aware)))
            }
            Some(
                &(Resolved::Constructor(target)
                | Resolved::ForwardedConstructor {
                    constructor: target,
                    ..
                }),
            ) if self.input.facts.only_read() => {
                let (ty, offset) = (self.type_of(e)?, self.at(e));
                let tear = Expr::ConstructorTearOff { target };
                Ok(self.body.add_expr(tear, ty, offset))
            }
            Some(Resolved::Constructor(_) | Resolved::ForwardedConstructor { .. }) => {
                refuse("constructor tear-off")
            }
            _ => refuse("property not recorded"),
        }
    }

    fn super_get(&mut self, e: ast::ExprId, m: Member) -> Lowered<ExprId> {
        self.supported(m)?;
        self.super_allowed()?;
        self.uses_this = true;
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let get = match m {
            Member::Function(f) if self.kind_of(f) == ElementKind::Function => {
                Expr::SuperTearOff { target: f }
            }
            Member::Function(f) if self.kind_of(f) != ElementKind::Getter => {
                return refuse("instance read target");
            }
            target => Expr::SuperGet { target },
        };
        Ok(self.body.add_expr(get, ty, offset))
    }

    fn extension_get(
        &mut self,
        e: ast::ExprId,
        f: FunctionElementId,
        selector: Option<(ast::ExprId, ast::Name, bool)>,
    ) -> Lowered<ExprId> {
        if self.input.program.function(f).static_ {
            return self.static_get(e, self.function_member(f));
        }
        if self.kind_of(f) != ElementKind::Getter {
            return refuse("extension tear-off");
        }
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let receiver = self.selected(selector, offset)?;
        self.call_extension(f, e, receiver, &[], &[], ty, offset)
    }

    // --- Calls --------------------------------------------------------------

    /// An instance member of an extension: a function whose first argument is
    /// the receiver. `node` has the type arguments of the extension.
    #[allow(clippy::too_many_arguments)]
    fn call_extension(
        &mut self,
        f: FunctionElementId,
        node: ast::ExprId,
        receiver: ExprId,
        types: &[TypeId],
        source: &[(Option<SymbolId>, ExprId)],
        ty: TypeId,
        offset: u32,
    ) -> Lowered<ExprId> {
        let extension = self
            .input
            .program
            .function(f)
            .extension
            .ok_or(Refusal("extension not recorded"))?;
        let count = self.input.outline.extensions[extension.0 as usize]
            .type_params
            .len();
        let mut all = match self.types.extension_arguments.get(&node) {
            Some(a) if a.len() == count => a.to_vec(),
            _ if count == 0 => Vec::new(),
            _ => return refuse("extension type arguments not recorded"),
        };
        all.extend_from_slice(types);
        let mut args = vec![(None, receiver)];
        args.extend_from_slice(source);
        let c = self.body.add_call_args(self.function, None, &all, &args);
        let call = Expr::StaticInvocation {
            target: f,
            args: c.args,
        };
        let call = self.body.add_expr(call, ty, offset);
        Ok(self.body.wrap_lets(&c.lets, call))
    }

    fn arguments(
        &mut self,
        args: &'a ast::Arguments,
        typed: bool,
    ) -> Lowered<Vec<(Option<SymbolId>, ExprId)>> {
        let mut out = Vec::with_capacity(args.args.len());
        for a in args.args.iter() {
            let value = self.expr(a.value)?;
            let value = match self.types.parameter_types.get(&a.value) {
                Some(&to) => self.coerce(value, to),
                // Without the type of the parameter a `dynamic` argument would
                // lose its check.
                None if typed && self.is_dynamic(self.body.ty(value)) => {
                    return refuse("argument without parameter type");
                }
                None => value,
            };
            out.push((a.name.map(|n| n.sym), value));
        }
        Ok(out)
    }

    fn call(
        &mut self,
        e: ast::ExprId,
        target: ast::ExprId,
        args: &'a ast::Arguments,
    ) -> Lowered<ExprId> {
        if let Some(Resolved::Constructor(f)) = self.resolved(e) {
            return self.construct(e, *f, args);
        }
        // The receiver, `None` for the implicit `this`.
        let selector = match &self.ast.expr(target).kind {
            ExprKind::Identifier(_) => None,
            ExprKind::Property {
                target: receiver,
                null_aware,
                name,
            } => Some((*receiver, *null_aware, *name)),
            _ => return self.call_value(e, target, args),
        };
        match self.resolved(target) {
            Some(Resolved::Constructor(f)) => self.construct(e, *f, args),
            Some(Resolved::Element(Element::Function(f)))
                if self.kind_of(*f) == ElementKind::Function =>
            {
                self.call_static(e, *f, args)
            }
            Some(Resolved::Element(Element::Class(_) | Element::Typedef(_))) => {
                refuse("constructor not recorded")
            }
            // `Ext(r).m()`: the receiver of the member.
            Some(Resolved::Element(Element::Extension(_))) => match &args.args[..] {
                [a] if a.name.is_none() => self.expr(a.value),
                _ => refuse("call not recorded"),
            },
            Some(Resolved::Element(_) | Resolved::Local(_) | Resolved::Parameter { .. }) => {
                self.call_value(e, target, args)
            }
            Some(Resolved::Member {
                member,
                via_super: false,
                ..
            }) => {
                let m = self.member(*member);
                self.supported(m)?;
                let method = match m {
                    Member::Function(f) if self.kind_of(f) == ElementKind::Function => Some(f),
                    _ => None,
                };
                if self.is_static(m) {
                    return match method {
                        Some(f) => self.call_static(e, f, args),
                        None => self.call_value(e, target, args),
                    };
                }
                let offset = self.at(e);
                let (receiver, on_this) = match selector {
                    None => (self.implicit_this(offset)?, true),
                    Some((r, _, _)) if self.is_super(r) => {
                        return match method {
                            Some(f) => self.call_super(e, f, args),
                            None => {
                                let function = self.super_get(target, m)?;
                                self.invoke_value(e, function, args)
                            }
                        };
                    }
                    Some((r, null_aware, _)) => (self.receiver(r, null_aware)?, self.is_this(r)),
                };
                match method {
                    Some(f) => {
                        let source = self.arguments(args, true)?;
                        self.call_method(e, receiver, f, args, &source, on_this)
                    }
                    None => self.call_getter(e, target, receiver, m, args, on_this),
                }
            }
            Some(Resolved::Dynamic) => {
                let Some((r, null_aware, name)) = selector else {
                    return refuse("call not recorded");
                };
                let receiver = self.receiver(r, null_aware)?;
                if self.is_call_of_function(receiver, name) {
                    return self.invoke_value(e, receiver, args);
                }
                let source = self.arguments(args, false)?;
                self.call_dynamic(e, receiver, name.sym, args, &source)
            }
            Some(Resolved::Member { member, .. }) => match self.member(*member) {
                Member::Function(f) if self.kind_of(f) == ElementKind::Function => {
                    self.call_super(e, f, args)
                }
                m => {
                    let function = self.super_get(target, m)?;
                    self.invoke_value(e, function, args)
                }
            },
            Some(Resolved::ExtensionMember { member, .. }) => {
                let f = *member;
                if self.kind_of(f) != ElementKind::Function {
                    return self.call_value(e, target, args);
                }
                if self.input.program.function(f).static_ {
                    return self.call_static(e, f, args);
                }
                let offset = self.at(e);
                let types = self.exact_type_arguments(args, self.type_parameter_count(f))?;
                let receiver = self.selected(
                    selector.map(|(r, null_aware, n)| (r, n, null_aware)),
                    offset,
                )?;
                let source = self.arguments(args, true)?;
                let ty = self.type_of(e)?;
                self.call_extension(f, target, receiver, types, &source, ty, offset)
            }
            Some(
                Resolved::TypeParameter(_)
                | Resolved::Prefix(_)
                | Resolved::ForwardedConstructor { .. },
            )
            | None => refuse("call not recorded"),
        }
    }

    /// `f.call` of a function: the inference records no member.
    fn is_call_of_function(&self, receiver: ExprId, name: ast::Name) -> bool {
        let ty = self.body.ty(receiver);
        self.input.interner.resolve(name.sym) == "call"
            && (matches!(
                self.get(ty),
                Type::Function {
                    nullable: false,
                    ..
                }
            ) || self.is_untyped_function(ty))
    }

    fn call_dynamic(
        &mut self,
        e: ast::ExprId,
        receiver: ExprId,
        name: SymbolId,
        args: &'a ast::Arguments,
        source: &[(Option<SymbolId>, ExprId)],
    ) -> Lowered<ExprId> {
        let types = self.type_arguments(args);
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let c = self
            .body
            .add_call_args(self.function, Some(receiver), types, source);
        let call = Expr::DynamicInvocation {
            receiver: c.receiver.expect("given above"),
            name,
            args: c.args,
            kind: DynamicKind::Dynamic,
        };
        let call = self.body.add_expr(call, ty, offset);
        Ok(self.body.wrap_lets(&c.lets, call))
    }

    /// The reified type arguments the inference chose, or none.
    fn type_arguments(&self, args: &ast::Arguments) -> &'a [TypeId] {
        self.types.instantiation(args.span.start).unwrap_or(&[])
    }

    /// The same, for a target with `count` type parameters.
    fn exact_type_arguments(&self, args: &ast::Arguments, count: usize) -> Lowered<&'a [TypeId]> {
        let types = self.type_arguments(args);
        if types.len() != count {
            return refuse("type arguments not recorded");
        }
        Ok(types)
    }

    fn type_parameter_count(&self, f: FunctionElementId) -> usize {
        self.input.outline.functions[f.0 as usize].type_params.len()
    }

    fn call_static(
        &mut self,
        e: ast::ExprId,
        f: FunctionElementId,
        args: &'a ast::Arguments,
    ) -> Lowered<ExprId> {
        self.supported(Member::Function(f))?;
        let types = self.exact_type_arguments(args, self.type_parameter_count(f))?;
        let source = self.arguments(args, true)?;
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let c = self.body.add_call_args(self.function, None, types, &source);
        let call = Expr::StaticInvocation {
            target: f,
            args: c.args,
        };
        let call = self.body.add_expr(call, ty, offset);
        Ok(self.body.wrap_lets(&c.lets, call))
    }

    fn call_super(
        &mut self,
        e: ast::ExprId,
        f: FunctionElementId,
        args: &'a ast::Arguments,
    ) -> Lowered<ExprId> {
        self.supported(Member::Function(f))?;
        self.super_allowed()?;
        self.uses_this = true;
        let types = self.exact_type_arguments(args, self.type_parameter_count(f))?;
        let source = self.arguments(args, true)?;
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let c = self.body.add_call_args(self.function, None, types, &source);
        let call = Expr::SuperInvocation {
            target: f,
            args: c.args,
        };
        let call = self.body.add_expr(call, ty, offset);
        Ok(self.body.wrap_lets(&c.lets, call))
    }

    fn construct(
        &mut self,
        e: ast::ExprId,
        f: FunctionElementId,
        args: &'a ast::Arguments,
    ) -> Lowered<ExprId> {
        self.supported(Member::Function(f))?;
        let (written, f) = (f, self.effective_target(f)?);
        let redirected = written != f;
        let element = self.input.program.function(f);
        let class = element.class.ok_or(Refusal("constructor not recorded"))?;
        let count = self.input.outline.classes[class.0 as usize]
            .type_params
            .len();
        let types = if self.input.facts.only_read() {
            self.type_arguments(args)
        } else {
            self.exact_type_arguments(args, count)?
        };
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        // `class C = S with M;` has the constructors of `S`, and makes a `C`.
        if !element.factory
            && !redirected
            && !self.input.facts.only_read()
            && !matches!(self.get(ty), Type::Interface { class: made, .. } if *made == class)
        {
            return refuse("constructor of a mixin application");
        }
        let source = self.arguments(args, true)?;
        let c = self.body.add_call_args(self.function, None, types, &source);
        let call = if element.factory {
            Expr::StaticInvocation {
                target: f,
                args: c.args,
            }
        } else {
            Expr::ConstructorInvocation {
                target: f,
                args: c.args,
            }
        };
        let call = self.body.add_expr(call, ty, offset);
        Ok(self.body.wrap_lets(&c.lets, call))
    }

    fn call_method(
        &mut self,
        e: ast::ExprId,
        receiver: ExprId,
        f: FunctionElementId,
        args: &'a ast::Arguments,
        source: &[(Option<SymbolId>, ExprId)],
        on_this: bool,
    ) -> Lowered<ExprId> {
        let types = self.exact_type_arguments(args, self.type_parameter_count(f))?;
        let kind = self.access(receiver, Member::Function(f));
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let c = self
            .body
            .add_call_args(self.function, Some(receiver), types, source);
        let call = Expr::InstanceInvocation {
            receiver: c.receiver.expect("given above"),
            target: f,
            args: c.args,
            kind,
        };
        let call = self.body.add_expr(call, ty, offset);
        let call = self.covariance_check(call, Member::Function(f), on_this)?;
        Ok(self.body.wrap_lets(&c.lets, call))
    }

    /// `r.x(args)` with `x` a field or getter: `x` is read after the arguments.
    fn call_getter(
        &mut self,
        e: ast::ExprId,
        target: ast::ExprId,
        receiver: ExprId,
        getter: Member,
        args: &'a ast::Arguments,
        on_this: bool,
    ) -> Lowered<ExprId> {
        let from = self.type_of(target)?;
        let mut source = self.arguments(args, self.has_signature(from))?;
        let mut receiver = receiver;
        let mut lets = Vec::new();
        if !source.is_empty() {
            let function = self.function;
            receiver = self.body.hoist(function, receiver, &mut lets);
            for (_, value) in &mut source {
                *value = self.body.hoist(function, *value, &mut lets);
            }
        }
        let function = self.instance_get(target, receiver, getter, on_this)?;
        let call = self.invoke_with(e, function, args, &source)?;
        Ok(self.body.wrap_lets(&lets, call))
    }

    /// `Function`: the arguments are checked at run time.
    fn is_untyped_function(&self, t: TypeId) -> bool {
        matches!(self.get(t), Type::Interface { class, .. }
            if Some(*class) == self.input.core.function_class)
    }

    fn call_value(
        &mut self,
        e: ast::ExprId,
        target: ast::ExprId,
        args: &'a ast::Arguments,
    ) -> Lowered<ExprId> {
        if let ExprKind::Identifier(name) = &self.ast.expr(target).kind
            && let Some(Resolved::Local(_)) = self.resolved(target)
        {
            let var = self.lookup(name.sym)?;
            if self.body.var(var).kind == VarKind::LocalFunction {
                return self.call_local(e, var, args);
            }
        }
        let function = self.receiver(target, false)?;
        self.invoke_value(e, function, args)
    }

    fn call_local(
        &mut self,
        e: ast::ExprId,
        var: VarId,
        args: &'a ast::Arguments,
    ) -> Lowered<ExprId> {
        let Type::Function { type_params, .. } = self.get(self.body.var(var).ty) else {
            return refuse("local function without type");
        };
        let types = self.exact_type_arguments(args, type_params.len())?;
        let source = self.arguments(args, true)?;
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let c = self.body.add_call_args(self.function, None, types, &source);
        let call = Expr::LocalFunctionInvocation { var, args: c.args };
        let call = self.body.add_expr(call, ty, offset);
        Ok(self.body.wrap_lets(&c.lets, call))
    }

    /// Whether the arguments of a call of a `t` have static types to meet.
    fn has_signature(&self, t: TypeId) -> bool {
        !self.is_untyped_function(t) && !self.is_dynamic(t)
    }

    /// Calls `function`, evaluated before the arguments.
    fn invoke_value(
        &mut self,
        e: ast::ExprId,
        function: ExprId,
        args: &'a ast::Arguments,
    ) -> Lowered<ExprId> {
        let typed = self.has_signature(self.body.ty(function));
        let source = self.arguments(args, typed)?;
        self.invoke_with(e, function, args, &source)
    }

    fn invoke_with(
        &mut self,
        e: ast::ExprId,
        function: ExprId,
        args: &'a ast::Arguments,
        source: &[(Option<SymbolId>, ExprId)],
    ) -> Lowered<ExprId> {
        let from = self.body.ty(function);
        let (kind, types) = match self.get(from) {
            Type::Function {
                type_params,
                nullable: false,
                ..
            } => (
                FunctionKind::FunctionType,
                self.exact_type_arguments(args, type_params.len())?,
            ),
            Type::Interface {
                nullable: false, ..
            } if self.is_untyped_function(from) => {
                (FunctionKind::Function, self.type_arguments(args))
            }
            Type::Interface {
                nullable: false, ..
            } => {
                let f = self.find_function(from, self.symbol("call")?)?;
                self.supported(Member::Function(f))?;
                return self.call_method(e, function, f, args, source, false);
            }
            Type::Dynamic => {
                let call = self.symbol("call")?;
                return self.call_dynamic(e, function, call, args, source);
            }
            // The callee may take any argument.
            _ if self.input.facts.only_read() => {
                (FunctionKind::Function, self.type_arguments(args))
            }
            _ => return refuse("call of a value that is not a function type"),
        };
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let c = self
            .body
            .add_call_args(self.function, Some(function), types, source);
        let call = Expr::FunctionInvocation {
            function: c.receiver.expect("given above"),
            args: c.args,
            kind,
        };
        let call = self.body.add_expr(call, ty, offset);
        Ok(self.body.wrap_lets(&c.lets, call))
    }

    // --- Operators ----------------------------------------------------------

    fn invoke(
        &mut self,
        receiver: ExprId,
        target: FunctionElementId,
        args: &[ExprId],
        ty: TypeId,
        offset: u32,
    ) -> Lowered<ExprId> {
        let kind = self.access(receiver, Member::Function(target));
        let source: Vec<_> = args.iter().map(|&a| (None, a)).collect();
        let c = self
            .body
            .add_call_args(self.function, Some(receiver), &[], &source);
        let call = Expr::InstanceInvocation {
            receiver,
            target,
            args: c.args,
            kind,
        };
        let on_this = matches!(self.body.expr(receiver), Expr::This);
        let call = self.body.add_expr(call, ty, offset);
        self.covariance_check(call, Member::Function(target), on_this)
    }

    fn unary(&mut self, e: ast::ExprId, op: UnaryOp, operand: ast::ExprId) -> Lowered<ExprId> {
        let offset = self.at(e);
        match op {
            UnaryOp::Not => {
                let value = self.condition(operand)?;
                Ok(self
                    .body
                    .add_expr(Expr::Not(value), self.input.core.bool_, offset))
            }
            UnaryOp::NullAssert => {
                let value = self.receiver(operand, false)?;
                // Inside a chain the recorded type may be the nullable one of
                // the whole.
                let ty = self.non_null(self.body.ty(value));
                Ok(self.body.add_expr(Expr::NullCheck(value), ty, offset))
            }
            // The CFE folds the sign with the numbers of JavaScript: `-0` is
            // `-0.0`, also where an `int` is expected.
            UnaryOp::Neg if matches!(self.ast.expr(operand).kind, ExprKind::Int(_)) => {
                let value = self.expr(operand)?;
                let Expr::Constant(c) = self.body.expr(value) else {
                    return refuse("integer literal");
                };
                let ty = self.type_of(e)?;
                let value = match self.body.constant(c).value {
                    ConstValue::Int(0) => ConstValue::Double(-0.0),
                    ConstValue::Int(v) => ConstValue::Int(-v),
                    ConstValue::Double(v) => ConstValue::Double(-v),
                    _ => return refuse("integer literal"),
                };
                Ok(self.constant(value, Some(e), ty))
            }
            UnaryOp::Neg | UnaryOp::BitNot => {
                let text = if op == UnaryOp::Neg { "unary-" } else { "~" };
                let receiver = self.whole_receiver(operand)?;
                let operator = self.operator(e, self.body.ty(receiver), text)?;
                let ty = self.type_of(e)?;
                self.apply(operator, receiver, &[], ty, offset)
            }
            UnaryOp::PrefixInc => self.compound(e, BinaryOp::Add, operand, Operand::One, Use::New),
            UnaryOp::PrefixDec => self.compound(e, BinaryOp::Sub, operand, Operand::One, Use::New),
            UnaryOp::PostfixInc => self.compound(e, BinaryOp::Add, operand, Operand::One, Use::Old),
            UnaryOp::PostfixDec => self.compound(e, BinaryOp::Sub, operand, Operand::One, Use::Old),
        }
    }

    /// The left operand of an operator, which is not a selector chain.
    fn whole_receiver(&mut self, e: ast::ExprId) -> Lowered<ExprId> {
        if self.is_super(e) {
            let offset = self.at(e);
            return self.implicit_this(offset);
        }
        self.expr(e)
    }

    fn is_null_literal(&self, e: ast::ExprId) -> bool {
        match &self.ast.expr(e).kind {
            ExprKind::Null => true,
            ExprKind::Parenthesized(x) => self.is_null_literal(*x),
            _ => false,
        }
    }

    fn binary(
        &mut self,
        e: ast::ExprId,
        op: BinaryOp,
        left: ast::ExprId,
        right: ast::ExprId,
    ) -> Lowered<ExprId> {
        let offset = self.at(e);
        let bool_ = self.input.core.bool_;
        match op {
            BinaryOp::And | BinaryOp::Or => {
                let left = self.condition(left)?;
                let right = self.condition(right)?;
                let and = op == BinaryOp::And;
                Ok(self
                    .body
                    .add_expr(Expr::Logical { and, left, right }, bool_, offset))
            }
            BinaryOp::IfNull => {
                let ty = self.type_of(e)?;
                let value = self.expr(left)?;
                let var = self.synthetic(value);
                let from = self.body.ty(value);
                let read = self.read(var, from, offset);
                let condition = self.body.add_expr(Expr::EqualsNull(read), bool_, offset);
                let then = self.coerced(right, ty)?;
                let kept = self.read(var, self.non_null(from), offset);
                let otherwise = self.coerce(kept, ty);
                let body = self.body.add_expr(
                    Expr::Conditional {
                        condition,
                        then,
                        otherwise,
                    },
                    ty,
                    offset,
                );
                Ok(self
                    .body
                    .add_expr(Expr::Let { var, value, body }, ty, offset))
            }
            BinaryOp::Eq | BinaryOp::NotEq => {
                let test = if self.is_null_literal(right) {
                    let value = self.expr(left)?;
                    Expr::EqualsNull(value)
                } else if self.is_null_literal(left) {
                    let value = self.expr(right)?;
                    Expr::EqualsNull(value)
                } else {
                    let left = self.whole_receiver(left)?;
                    let from = self.body.ty(left);
                    let operator = match self.resolved(e) {
                        // Of `Object`, on a type variable, `dynamic` or a function.
                        None | Some(Resolved::Dynamic) => {
                            Operator::Member(self.find_function(from, self.symbol("==")?)?)
                        }
                        Some(_) => self.operator(e, from, "==")?,
                    };
                    // `covariant` in `==` narrows the operand.
                    let right = self.operand(right, operator)?;
                    match operator {
                        Operator::Member(target) => Expr::EqualsCall {
                            left,
                            right,
                            target,
                        },
                        // `super == null` is false without a call.
                        _ => return refuse("super operator"),
                    }
                };
                let test = self.body.add_expr(test, bool_, offset);
                Ok(if op == BinaryOp::NotEq {
                    self.body.add_expr(Expr::Not(test), bool_, offset)
                } else {
                    test
                })
            }
            BinaryOp::NotBinary => refuse("invalid operator"),
            _ => {
                let text = operator_text(op).ok_or(Refusal("invalid operator"))?;
                let receiver = self.whole_receiver(left)?;
                let operator = self.operator(e, self.body.ty(receiver), text)?;
                let right = self.operand(right, operator)?;
                let ty = self.type_of(e)?;
                self.apply(operator, receiver, &[right], ty, offset)
            }
        }
    }

    fn cascade(
        &mut self,
        e: ast::ExprId,
        target: ast::ExprId,
        sections: &'a [ast::ExprId],
        null_aware: bool,
    ) -> Lowered<ExprId> {
        let offset = self.at(e);
        let value = self.expr(target)?;
        let var = self.synthetic(value);
        let ty = self.body.ty(value);
        // The sections see the target without `null`.
        let inner = if null_aware { self.non_null(ty) } else { ty };
        self.body.vars[var.index()].ty = inner;
        self.cascades.push(var);
        let mut stmts = Vec::with_capacity(sections.len());
        for &s in sections {
            let section = self.effect(s)?;
            stmts.push(self.body.add_stmt(Stmt::Expression(section)));
        }
        self.cascades.pop();
        self.body.vars[var.index()].ty = ty;
        let stmts = self.body.add_list(&stmts);
        let result = self.read(var, inner, offset);
        let block = Expr::Block {
            stmts,
            value: result,
        };
        let body = self.body.add_expr(block, inner, offset);
        if null_aware {
            return Ok(self.close(&[(var, value)], body, ty, e));
        }
        Ok(self
            .body
            .add_expr(Expr::Let { var, value, body }, ty, offset))
    }
}

fn parameter_flags(p: &ast::Parameter) -> VarFlags {
    let mut flags = VarFlags::default();
    if p.final_ {
        flags.set(VarFlags::FINAL);
    }
    if p.required {
        flags.set(VarFlags::REQUIRED);
    }
    if p.covariant {
        flags.set(VarFlags::COVARIANT);
    }
    flags
}
