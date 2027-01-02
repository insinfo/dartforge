//! Erased extension types (Dart 3.3).
//!
//! At run time a value of an extension type **is** the value of the
//! representation (`erasure.rs` erases the types; no extension type has a
//! class in the heap). The members are resolved statically, like those of an
//! extension, and so the lowering cannot look them up in the (erased) type of the
//! receiver: inference says, at each access, that the member belongs to an extension
//! type (`Resolved::Member { class }`), and it is inference that decides the route.
//!
//! * instance member (method, getter, setter, operator) → the function
//!   `df.<library>.<E>.<m>(this, …)` with `this` in the representation, like the
//!   member of an extension (`extensions.rs`); the type arguments of `E`
//!   go in the tuple, before those of the member, taken from the static (not
//!   erased) type of the receiver;
//! * the representation (`e.v`) → the receiver itself;
//! * primary constructor → the value of the argument;
//! * another constructor (generative or factory) → a function that returns the
//!   representation, called like a factory (the creation tuple at the end);
//! * statics → like those of a class.

use super::closures::{DefaultValue, EntryParam};
use super::fn_builder::FnBuilder;
use super::rti::Recipe;
use crate::context::Context;
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{ClassId, Element, FunctionRef, LibraryId, TypedefId};
use dartforge_frontend::ast::{self, DeclKind, ExprId, ExprKind, ParameterKind};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::table::{Type as T, TypeId};

/// The extension type that declares `fid`, when it is a written instance
/// member (method, getter, setter, operator, or an accessor of an `external`
/// field of an interop type; not the accessor of the representation nor a
/// constructor).
pub fn instance_owner(ctx: &Context, fid: usize) -> Option<ClassId> {
    let f = &ctx.program.functions[fid];
    let c = f.class?;
    let external_field = f
        .variable
        .is_some_and(|v| ctx.program.variables[v.0 as usize].external);
    (ctx.is_extension_type(c)
        && !f.static_
        && (external_field
            || (f.variable.is_none() && matches!(f.node, FunctionRef::Function { .. }))))
    .then_some(c)
}

/// The name of the primary constructor of `c` (the empty symbol for the unnamed one).
pub fn primary_name(ctx: &Context, c: ClassId) -> Option<SymbolId> {
    let decl = ctx.program.class(c).decl?;
    match &ctx.program.unit(decl.unit).ast.decl(decl.decl).kind {
        DeclKind::ExtensionType(ed) => ed.constructor_key(ctx.interner),
        _ => None,
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// The receiver pattern of an instance member called with the
    /// receiver as the first parameter: the number of type parameters of the
    /// owner and the type the receiver's type is matched against (the `on` of an extension,
    /// `E<T…>` of an extension type).
    pub fn receiver_pattern(&self, fid: usize) -> Option<(usize, TypeId)> {
        let f = &self.ctx.program.functions[fid];
        if let Some(e) = f.extension.filter(|_| !f.static_) {
            let x = self.ctx.outline.extensions.get(e.0 as usize)?;
            return Some((x.type_params.len(), x.on));
        }
        let c = instance_owner(self.ctx, fid)?;
        let n = self
            .ctx
            .outline
            .classes
            .get(c.0 as usize)
            .map_or(0, |d| d.type_params.len());
        Some((n, *self.ctx.te.this.get(&c)?))
    }

    /// The representation of `this` in an instance member of an extension or of an
    /// extension type.
    pub fn static_this_repr(&self, fid: usize) -> Option<Type> {
        self.receiver_pattern(fid).map(|(_, t)| self.repr(t))
    }

    /// The static type of the implicit receiver (`this`) in a member of an extension
    /// or of an extension type.
    pub fn implicit_receiver(&self) -> Option<TypeId> {
        self.this_extension
            .map(|(_, on)| on)
            .or(self.this_ext_type.map(|(_, t)| t))
    }

    /// The `this` here is the one of an extension or of an extension type: an object
    /// seen through a static type, like any other receiver, whose type arguments may
    /// be narrower. Only the `this` of a class needs no check.
    pub(super) fn this_of_extension(&self) -> bool {
        self.implicit_receiver().is_some()
    }

    /// The extension type instance member that inference resolved
    /// for `e` (read, call, write or operator).
    pub fn member_te(&self, e: ExprId) -> Option<MemberRef> {
        let r = self.ctx.get_resolved(self.unit_id, e).cloned();
        self.resolved_member_te(r.as_ref())
    }

    /// [`Self::member_te`] of an already read resolution.
    pub fn resolved_member_te(&self, r: Option<&Resolved>) -> Option<MemberRef> {
        let Some(Resolved::Member {
            class,
            member,
            via_super: false,
        }) = r
        else {
            return None;
        };
        if !self.ctx.is_extension_type(*class) {
            return None;
        }
        let (static_ty, owner) = match member {
            MemberRef::Function(f) => {
                let f = &self.ctx.program.functions[f.0 as usize];
                (f.static_, f.class)
            }
            MemberRef::Variable(v) => {
                let v = &self.ctx.program.variables[v.0 as usize];
                (v.static_, v.class)
            }
        };
        // A member of a class the extension type implements (the combined
        // signature of `implements A, B`) is the representation's own: it is
        // dispatched on the object, not called as an extension type member.
        if owner.is_some_and(|c| !self.ctx.is_extension_type(c)) {
            return None;
        }
        (!static_ty).then_some(*member)
    }

    /// The member is the representation (the field, or its getter).
    pub fn is_representation(&self, m: MemberRef) -> bool {
        let v = match m {
            MemberRef::Variable(v) => v,
            MemberRef::Function(f) => match self.ctx.program.functions[f.0 as usize].variable {
                Some(v) => v,
                None => return false,
            },
        };
        let var = &self.ctx.program.variables[v.0 as usize];
        var.class
            .is_some_and(|c| self.ctx.program.classes[c.0 as usize].representation == Some(v))
    }

    /// The function of the extension type member resolved for `e` (the
    /// representation is left out: it is not called).
    pub fn function_te(&self, e: ExprId) -> Option<usize> {
        match self.member_te(e)? {
            MemberRef::Function(f) if !self.is_representation(MemberRef::Function(f)) => {
                Some(f.0 as usize)
            }
            _ => None,
        }
    }

    /// `recv.m`: the representation is the receiver itself; the getter is called; the
    /// method becomes a tear-off.
    pub fn read_member_te(
        &mut self,
        recv: Operand,
        m: MemberRef,
        receiver: Option<TypeId>,
        span: Span,
    ) -> Operand {
        if self.is_representation(m) {
            return recv;
        }
        match m {
            MemberRef::Function(f) => self.read_extension(recv, f.0 as usize, receiver, span),
            MemberRef::Variable(_) => self.unsupported("instance field of an extension type", span),
        }
    }

    /// The extension type that the expression names (`E`, `p.E`, an alias of it,
    /// `E<T>` — the creation's static type carries the arguments), if it is one.
    pub fn named_extension_type(&self, ast: &ast::Ast, e: ExprId) -> Option<ClassId> {
        let element = match &ast.expr(e).kind {
            ExprKind::TypeArguments { target, .. } => {
                return self.named_extension_type(ast, *target);
            }
            ExprKind::Identifier(n) => match self.ctx.get_resolved(self.unit_id, e).cloned() {
                Some(Resolved::Element(el)) => el,
                None if self.lookup_local(n.sym).is_none() => match self.resolve_by_name(n.sym)? {
                    Resolved::Element(el) => el,
                    _ => return None,
                },
                _ => return None,
            },
            ExprKind::Property {
                target,
                name,
                null_aware: false,
            } => self.prefixed_element(ast, *target, name.sym)?,
            _ => return None,
        };
        self.extension_type_of_element(element)
    }

    /// The extension type that `element` declares, or aliases.
    pub fn extension_type_of_element(&self, element: Element) -> Option<ClassId> {
        match element {
            Element::Class(c) => self.ctx.is_extension_type(c).then_some(c),
            Element::Typedef(t) => {
                let data = self.ctx.outline.typedefs.get(t.0 as usize)?;
                match self.ctx.table.get(data.target_type) {
                    dartforge_types::table::Type::ExtensionType { decl, .. } => Some(*decl),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The extension type creation that the call `target(…)` performs: `E(…)`,
    /// `E.name(…)` (also with a prefix); the type and the name of the constructor.
    pub fn creation_te(&self, ast: &ast::Ast, target: ExprId) -> Option<(ClassId, SymbolId)> {
        if let Some(c) = self.named_extension_type(ast, target) {
            return Some((c, self.ctx.interner.lookup("")?));
        }
        // `.name(…)` (3.10) with an extension type in the context.
        if let Some((c, name)) = self.shorthand_constructor(ast, target) {
            let is_constructor = primary_name(self.ctx, c) == Some(name)
                || self.ctx.program.classes[c.0 as usize]
                    .constructors
                    .contains_key(&name);
            return (self.ctx.is_extension_type(c) && is_constructor).then_some((c, name));
        }
        let ExprKind::Property {
            target,
            name,
            null_aware: false,
        } = &ast.expr(target).kind
        else {
            return None;
        };
        let c = self.named_extension_type(ast, *target)?;
        let name = self.constructor_key(name.sym);
        let is_constructor = primary_name(self.ctx, c) == Some(name)
            || self.ctx.program.classes[c.0 as usize]
                .constructors
                .contains_key(&name);
        is_constructor.then_some((c, name))
    }

    /// `E.name(args)` (`expr` is the creation, whose static type gives the
    /// type arguments): the primary one is the value of the argument; the others, the
    /// function of the constructor.
    pub fn build_te(
        &mut self,
        ast: &ast::Ast,
        expr: ExprId,
        c: ClassId,
        name_str: SymbolId,
        args: &[ast::Argument],
        span: Span,
    ) -> Operand {
        if primary_name(self.ctx, c) == Some(name_str) {
            let Some(a) = args.first() else {
                return self.unsupported("primary constructor without an argument", span);
            };
            // `const .new([1])`: the keyword makes the argument a constant too. In a
            // constant context it already is.
            let const_shorthand = matches!(
                &ast.expr(expr).kind,
                ExprKind::Call { target, .. } if super::constants::const_shorthand(ast, *target)
            );
            let v = if const_shorthand {
                self.lower_in_const_context(ast, a.value)
            } else {
                self.lower_expr(ast, a.value)
            };
            self.implicit_argument_cast(a.value, &v);
            if self.is_terminated() {
                return v;
            }
            return match self.ctx.get_type(self.unit_id, expr) {
                Some(t) => {
                    let r = self.repr(t);
                    self.coerce(v, r)
                }
                None => v,
            };
        }
        let Some(&f) = self.ctx.program.classes[c.0 as usize]
            .constructors
            .get(&name_str)
        else {
            return self.unsupported("extension type constructor not found", span);
        };
        self.creation_type = self.ctx.get_type_raw(self.unit_id, expr);
        self.instantiate(ast, f, args, span)
    }

    /// The tuple of the type arguments `args`, in the current environment.
    fn fixed_type_arguments(&mut self, args: &[TypeId]) -> Recipe {
        let recipes: Vec<Recipe> = (args.iter())
            .map(|&a| self.type_recipe(self.ctx.erase(a)))
            .collect();
        let texts: Vec<&str> = recipes.iter().map(|r| r.text.as_str()).collect();
        Recipe {
            text: format!("L<{}>", texts.join(",")),
            variables: recipes.iter().any(|r| r.variables),
        }
    }

    /// Tear-off of an extension type constructor (`E.new`, `E.name`): the
    /// primary one returns the argument; the others are those of an ordinary constructor.
    /// `alias`: the type alias that names `c`, without type arguments
    /// (`alias_tearoffs.rs`).
    pub fn constructor_tearoff_te(
        &mut self,
        expr: ExprId,
        c: ClassId,
        alias: Option<TypedefId>,
        name_str: SymbolId,
        span: Span,
    ) -> Operand {
        // `E<A…> Function<P…>(R)`: `A…` in terms of the `P…` a call passes in the
        // hidden slot, or — without `P…` — fixed, carried by the closure.
        let sig = self.ctx.get_type_raw(self.unit_id, expr);
        let (own, args) = match sig.map(|t| self.ctx.table.get(t)) {
            Some(T::Function {
                type_params, ret, ..
            }) => match self.ctx.table.get(*ret) {
                T::ExtensionType { args, .. } => (type_params.to_vec(), args.to_vec()),
                _ => (type_params.to_vec(), Vec::new()),
            },
            _ => (Vec::new(), Vec::new()),
        };
        let params = self.ctx.outline.classes[c.0 as usize].type_params.clone();
        let vars: Vec<String> = (0..params.len().max(own.len()))
            .map(|i| format!("M{i}"))
            .collect();
        let fixed = own.is_empty() && !args.is_empty();
        let alias = alias.filter(|&td| !own.is_empty() && !self.is_proper_rename(td));
        let class_args: Vec<String> = if fixed {
            vars.clone()
        } else {
            args.iter()
                .map(|&a| self.type_recipe_with(self.ctx.erase(a), &own, &vars).text)
                .collect()
        };
        if primary_name(self.ctx, c) != Some(name_str) {
            let Some(&f) = self.ctx.program.classes[c.0 as usize]
                .constructors
                .get(&name_str)
            else {
                return self.unsupported("extension type constructor not found", span);
            };
            let f = f.0 as usize;
            return if fixed {
                // It is called as a factory: only the tuple counts.
                let tuple = self.fixed_type_arguments(&args);
                self.instantiated_constructor_tearoff(f, None, &tuple, &tuple, sig, span)
            } else if let Some((sig, td)) = sig.zip(alias) {
                self.generic_constructor_tearoff(f, c, td, &own, &args, sig, span)
            } else {
                let t = self.constructor_tearoff(f, None, span);
                self.tearoff_generic_signature(&t, f, None, expr);
                t
            };
        }
        let class = &self.ctx.program.classes[c.0 as usize];
        let mut symbol_ent = format!(
            "df.{}.{}.$primary$tear",
            crate::context::escape_str(&self.ctx.library_name(class.library)),
            crate::context::escape_str(self.ctx.symbol_name(class.name))
        );
        // The compiler of the VM lowers the constructors to top-level functions.
        let name = match alias {
            Some(td) => {
                symbol_ent.push_str(&self.alias_suffix(td));
                self.alias_tearoff_name(td, name_str)
            }
            None => {
                let name = match self.ctx.symbol_name(name_str) {
                    "" => "new",
                    name => name,
                };
                let class = self.ctx.symbol_name(class.name);
                format!("{class}|constructor#_#{name}#tearOff")
            }
        };
        if fixed {
            symbol_ent.push('i');
        }
        self.tearoff_names.insert(symbol_ent.clone(), (name, true));
        if !self.done_entries.contains(&symbol_ent) {
            self.done_entries.insert(symbol_ent.clone());
            let rep = class
                .representation
                .map(|v| &self.ctx.program.variables[v.0 as usize]);
            let rep_name = rep.map(|v| self.ctx.symbol_name(v.name).to_string());
            let rep_type = class.representation.and_then(|v| {
                let data = &self.ctx.outline.variables[v.0 as usize];
                data.declared_type.or(data.inferred)
            });
            let mut e = FnBuilder::new(
                self.ctx,
                self.unit_id,
                symbol_ent.clone(),
                "new".to_string(),
                Type::Ref,
            );
            let closure = Operand::Val(e.add_param("closure".to_string(), Type::Ref));
            let values = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            if fixed {
                let env = e.closure_context(closure);
                e.type_tuple = Some(e.emit(Instruction::EnvGet { env, index: 0 }, Type::I64));
            }
            let infos = [EntryParam {
                name: rep_name.clone(),
                kind: ParameterKind::Required,
                required: true,
                pattern: DefaultValue::Absent,
            }];
            let count = if fixed { 0 } else { own.len() };
            if let Some(vals) = e.unpack_closure(&infos, values.clone(), desc.clone(), count) {
                if count > 0 {
                    let passed = e.slot_tuple(&values, &desc);
                    e.constructor_type_arguments(passed, &own);
                }
                if let Some(t) = rep_type {
                    let recipe = e.argument_recipe(t, &params, &class_args);
                    e.check_argument(recipe, rep_name.unwrap_or_default(), &vals[0]);
                }
                let v = e.coerce(vals[0].clone(), Type::Ref);
                e.terminate(Terminator::Return(Some(v)));
            }
            self.absorb(e);
        }
        // The signature is the static type of the tear-off (`E Function(R)`),
        // erased.
        let signature = sig.map(|sig| {
            let r = self.type_recipe(sig);
            self.recipe_rti(&r)
        });
        if !fixed {
            let t = self.emit(
                Instruction::TearOff {
                    code_symbol: symbol_ent,
                },
                Type::Ref,
            );
            if let Some(ty) = signature {
                self.define_rti(t.clone(), ty);
            }
            return t;
        }
        let tuple = self.fixed_type_arguments(&args);
        let constant = !tuple.variables;
        let tuple = self.recipe_rti(&tuple);
        let tuple = self.coerce(tuple, Type::I64);
        let env = self.emit(
            Instruction::AllocEnv {
                values: vec![tuple],
            },
            Type::Ref,
        );
        let t = self.emit(
            Instruction::AllocClosure {
                code_symbol: symbol_ent,
                env,
            },
            Type::Ref,
        );
        if let Some(ty) = signature {
            self.define_rti(t.clone(), ty);
        }
        if constant {
            self.canonical_tearoff(t)
        } else {
            t
        }
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// The body of a generative constructor of extension type `c`: the
    /// initializers give the representation (`this.v`, `v = e` or `this(…)`),
    /// which is `this` in the body and the returned value. The parameters are already
    /// declared; in a generic class, the tuple comes at the end, as in a factory.
    pub fn lower_constructor_te(
        &mut self,
        ast: &ast::Ast,
        c: ClassId,
        ctor: &ast::Constructor,
        span: Span,
    ) {
        self.enclosing_class = Some(c);
        self.member_class = Some(c);
        if self.generic_class(c) {
            let t = self.add_param_rti("$types".to_string());
            self.type_tuple = Some(Operand::Val(t));
            self.class_by_tuple = true;
        }
        let this_t = self.ctx.te.this.get(&c).copied();
        let rep = self.ctx.program.classes[c.0 as usize].representation;
        let rep_name = rep.map(|v| self.ctx.program.variables[v.0 as usize].name);
        let mut val_ref: Option<Operand> = None;
        for p in ctor.parameters.iter() {
            if p.this_
                && let Some(n) = p.name
                && Some(n.sym) == rep_name
            {
                val_ref = self.read_local_by_name(n.sym);
            }
        }
        for init in ctor.initializers.iter() {
            match init {
                ast::Initializer::Field { name, value, .. } if Some(name.sym) == rep_name => {
                    let v = self.lower_expr(ast, *value);
                    if let Some(rep) = rep {
                        self.implicit_downcast(
                            *value,
                            &v,
                            super::members::variable_type(self.ctx, rep),
                        );
                    }
                    val_ref = Some(v);
                }
                ast::Initializer::Field { span, .. } => {
                    self.unsupported("instance field of an extension type", *span);
                }
                ast::Initializer::Assert {
                    condition, message, ..
                } => self.lower_assert(ast, *condition, *message),
                ast::Initializer::Redirect {
                    constructor,
                    arguments,
                    span,
                } => {
                    let name_str = match constructor {
                        Some(n) => Some(self.constructor_key(n.sym)),
                        None => self.ctx.interner.lookup(""),
                    };
                    val_ref = Some(match name_str {
                        Some(n) if primary_name(self.ctx, c) == Some(n) => {
                            match arguments.args.first() {
                                Some(a) => {
                                    let v = self.lower_expr(ast, a.value);
                                    self.implicit_argument_cast(a.value, &v);
                                    v
                                }
                                None => self
                                    .unsupported("primary constructor without an argument", *span),
                            }
                        }
                        Some(n) => match self.ctx.program.classes[c.0 as usize]
                            .constructors
                            .get(&n)
                            .copied()
                        {
                            Some(f) => {
                                let evaluated = self.evaluate_args(ast, &arguments.args);
                                self.creation_type = this_t;
                                self.instantiate_evaluated(f, &evaluated, *span)
                            }
                            None => self.unsupported("redirected constructor not found", *span),
                        },
                        None => self.unsupported("redirected constructor not found", *span),
                    });
                }
                ast::Initializer::Super { span, .. } => {
                    self.unsupported("`super` in an extension type constructor", *span);
                }
            }
            if self.is_terminated() {
                return;
            }
        }
        let ret = self.func.return_ty;
        let v = match val_ref {
            Some(v) => self.coerce(v, ret),
            None => self.unsupported(
                "extension type constructor without the representation",
                span,
            ),
        };
        self.this_param = Some(v.clone());
        self.finalizable_this = self.ctx.classify_finalizable_class(c);
        self.this_ext_type = this_t.map(|t| (c, t));
        self.constructor_return = Some(v);
        match &ctor.body {
            ast::FunctionBody::Block(s) => self.lower_stmt(ast, *s),
            ast::FunctionBody::Expression(e) => {
                self.lower_expr(ast, *e);
            }
            _ => {}
        }
        if !self.is_terminated() {
            self.route_return(None);
        }
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// `recv.m(args)` (or `m(args)` with `this`) for the extension type member
    /// `m`: the method is called directly; the representation and the getter
    /// are read and the value called.
    #[allow(clippy::too_many_arguments)]
    pub fn call_member_te(
        &mut self,
        ast: &ast::Ast,
        recv: Operand,
        m: MemberRef,
        receiver: Option<TypeId>,
        expr: ExprId,
        arguments: &ast::Arguments,
        span: Span,
    ) -> Operand {
        if self.method_te(m).is_none() {
            let v = self.read_member_te(recv, m, receiver, span);
            let evaluated = self.evaluate_args(ast, &arguments.args);
            return self.call_function_value(v, &evaluated);
        }
        let evaluated = self.evaluate_args(ast, &arguments.args);
        self.call_evaluated_te(recv, m, receiver, &evaluated, (expr, arguments), span)
    }

    /// The function of `m` when it is a method: the value of any other member is
    /// read and then called.
    fn method_te(&self, m: MemberRef) -> Option<usize> {
        let MemberRef::Function(f) = m else {
            return None;
        };
        use dartforge_elements::model::FunctionKind;
        let getter = matches!(
            self.ctx.program.functions[f.0 as usize].kind,
            FunctionKind::Getter | FunctionKind::ImplicitAccessor
        );
        (!getter && !self.is_representation(m)).then_some(f.0 as usize)
    }

    /// [`Self::call_member_te`] with the arguments already evaluated; `call` is the
    /// expression of the call and its arguments in the source.
    pub(super) fn call_evaluated_te(
        &mut self,
        recv: Operand,
        m: MemberRef,
        receiver: Option<TypeId>,
        evaluated: &[super::members::Evaluated],
        call: (ExprId, &ast::Arguments),
        span: Span,
    ) -> Operand {
        match self.method_te(m) {
            Some(f) => self.call_extension(recv, f, evaluated, receiver, Some(call), span),
            None => {
                let v = self.read_member_te(recv, m, receiver, span);
                self.call_function_value(v, evaluated)
            }
        }
    }

    /// `t`, or the bound of the type variable `t`, promoted or not, down to a type
    /// that is not a variable. An extension type is kept.
    pub fn bound_of(&self, mut t: TypeId) -> TypeId {
        use dartforge_types::table::Type;
        loop {
            t = match self.ctx.table.get(t) {
                Type::Intersection { bound, .. } => *bound,
                Type::TypeParameter { param, .. } => self.ctx.table.param(*param).bound,
                _ => return t,
            };
        }
    }

    /// The `call` that `value(…)` runs when the static type of `value` is an
    /// extension type (or a type parameter bounded by one), and that type:
    /// erasure leaves the value with the type of the representation.
    pub fn implicit_call_te(
        &self,
        ast: &ast::Ast,
        value: ExprId,
    ) -> Option<(MemberRef, Option<TypeId>)> {
        let mut receiver = self.ctx.get_type_raw(self.unit_id, value);
        if matches!(ast.expr(value).kind, ExprKind::This) && self.this_ext_type.is_some() {
            receiver = self.implicit_receiver();
        }
        self.implicit_call_of_type_te(receiver?)
    }

    /// [`Self::implicit_call_te`] of a value of static type `t`.
    pub fn implicit_call_of_type_te(&self, t: TypeId) -> Option<(MemberRef, Option<TypeId>)> {
        let ty = self.bound_of(t);
        let dartforge_types::table::Type::ExtensionType { decl: class, .. } =
            self.ctx.table.get(ty)
        else {
            return None;
        };
        let class = *class;
        let call = self.ctx.interner.lookup("call")?;
        let member = self.member_te_in_class(class, call, self.library())?;
        Some((self.resolved_member_te(Some(&member))?, Some(ty)))
    }

    /// Member `sym` seen without a receiver in the body of a member of the current
    /// extension type: that of the type itself, otherwise that of an extension type
    /// it implements (breadth-first); `None` for the rest (the members of the
    /// representation it implements keep the ordinary resolution).
    pub fn member_te_by_name(&self, sym: SymbolId) -> Option<Resolved> {
        let (c0, _) = self.this_ext_type?;
        self.member_te_in_class(c0, sym, self.library())
    }

    /// Member `sym` of extension type `c0` (or of an extension type
    /// it implements), written in library `from`, as inference would resolve it.
    pub fn member_te_in_class(
        &self,
        c0: ClassId,
        sym: SymbolId,
        from: LibraryId,
    ) -> Option<Resolved> {
        let mut queue = std::collections::VecDeque::from([c0]);
        let mut seen_set = std::collections::HashSet::new();
        while let Some(c) = queue.pop_front() {
            if !seen_set.insert(c) {
                continue;
            }
            let class = &self.ctx.program.classes[c.0 as usize];
            let named = self.ctx.names_member_of(sym, from, class.library);
            if let Some(&f) = class
                .instance_members
                .get(&sym)
                .or_else(|| class.static_members.get(&sym))
                .filter(|_| named)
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
                .filter(|_| named)
            {
                return Some(Resolved::Member {
                    class: c,
                    member: MemberRef::Variable(v),
                    via_super: false,
                });
            }
            queue.extend(
                class
                    .interface_classes
                    .iter()
                    .copied()
                    .filter(|&i| self.ctx.is_extension_type(i)),
            );
        }
        None
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// The instance member `sym` of the owner of `fid` (the same extension; the
    /// same extension type or an extension type it implements):
    /// the getter/setter pair and the `[]=` of the `[]` in a compound write.
    pub fn accessor_of_same_owner(
        &self,
        fid: usize,
        sym: SymbolId,
    ) -> Option<dartforge_elements::model::FunctionElementId> {
        let f = &self.ctx.program.functions[fid];
        if let Some(e) = f.extension {
            return self.ctx.program.extensions[e.0 as usize]
                .instance_members
                .get(&sym)
                .copied();
        }
        let c0 = f.class.filter(|&c| self.ctx.is_extension_type(c))?;
        let mut queue = std::collections::VecDeque::from([c0]);
        let mut seen_set = std::collections::HashSet::new();
        while let Some(c) = queue.pop_front() {
            if !seen_set.insert(c) {
                continue;
            }
            let class = &self.ctx.program.classes[c.0 as usize];
            if let Some(g) = self.ctx.declared_for(c, sym, f.library) {
                return Some(g);
            }
            queue.extend(
                class
                    .interface_classes
                    .iter()
                    .copied()
                    .filter(|&i| self.ctx.is_extension_type(i)),
            );
        }
        None
    }
}

#[cfg(test)]
mod direct_call_tests;
