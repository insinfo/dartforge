//! Extension members (P4): the receiver becomes the first parameter.
//!
//! The specification (§13 "Extensions") resolves `r.m(…)` statically to the
//! member of the applicable extension; the call is direct, without dispatch, with `r`
//! as `this`. Here the instance member of an extension is a function
//! `df.<library>.ext:<E>.<m>(this, …)` with `this` in the representation of the
//! `on` type (an `int` goes as `i64`).

use super::fn_builder::FnBuilder;
use super::members::Evaluated;
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{ExtensionId, FunctionKind};
use dartforge_frontend::ast::{self, ParameterKind};
use dartforge_types::table::TypeId;

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// Representation of the receiver (`this`) of an extension.
    pub fn extension_receiver_repr(&self, e: ExtensionId) -> Type {
        let on = self.ctx.outline.extensions[e.0 as usize].on;
        self.repr(on)
    }

    /// `r.m(args)` resolved to member `fid` of an extension. `receiver`
    /// is the static type of `r` and `call` the expression with the arguments
    /// (the two arm the tuple of a generic extension or member).
    pub fn call_extension(
        &mut self,
        recv: Operand,
        fid: usize,
        evaluated: &[Evaluated],
        receiver: Option<TypeId>,
        call: Option<(ast::ExprId, &ast::Arguments)>,
        span: Span,
    ) -> Operand {
        // `f.toJS` / `f.toJSCaptureThis` of `dart:js_interop`: by the static type
        // of `f` (`lower/js_members.rs`).
        if let Some(capture_this) = super::js_members::function_to_js(self.ctx, fid) {
            return self.lower_function_to_js(recv, receiver, capture_this, span);
        }
        // `v.isA<T>()` of `dart:js_interop`: by the type argument.
        if super::js_members::is_a(self.ctx, fid) {
            return self.lower_is_a(recv, call, span);
        }
        // The tuple of this call does not leak into the outer one (an extension
        // getter may be an argument of an already armed generic call).
        let saved = self.armed_tuple.take();
        let is_call = call.is_some();
        self.arm_tuple_with_receiver(fid, receiver, call);
        let r = self.call_armed_extension(recv, fid, evaluated, is_call, span);
        self.armed_tuple = saved;
        r
    }

    /// `is_call`: the expression is a call (`x.g()`); for a getter, the value
    /// it returns is called with the arguments (even with none).
    fn call_armed_extension(
        &mut self,
        recv: Operand,
        fid: usize,
        evaluated: &[Evaluated],
        is_call: bool,
        span: Span,
    ) -> Operand {
        let f = &self.ctx.program.functions[fid];
        // An `external` field of an interop type (`external int x;`) has
        // accessors without a body: the interop lowering is their body.
        let interop = super::js_members::interop_member(self.ctx, fid).is_some();
        if !super::user_function(self.ctx, fid)
            || !(super::members::has_body(self.ctx, fid) || interop)
        {
            return self.unsupported("SDK extension member", span);
        }
        if f.static_ {
            let args = self.match_args(fid, evaluated);
            return self.call_direct(fid, None, args);
        }
        // The receiver in the representation of the `on` (extension) or of the
        // representation (extension type, `extension_types.rs`).
        let Some(r) = self.static_this_repr(fid) else {
            return self.unsupported("extension member without an extension", span);
        };
        let recv = self.coerce(recv, r);
        if f.kind == FunctionKind::Getter && (is_call || !evaluated.is_empty()) {
            let v = self.call_direct(fid, Some(recv), Vec::new());
            return self.call_function_value(v, evaluated);
        }
        let args = self.match_args(fid, evaluated);
        self.call_direct(fid, Some(recv), args)
    }

    /// The extension instance operator that inference resolved for the
    /// expression (`p + 1`, `p[i]`), if it is one.
    pub fn extension_operator(&self, expr: ast::ExprId) -> Option<usize> {
        // That of an extension type is also called this way.
        if let Some(f) = self.function_te(expr) {
            return Some(f);
        }
        match self.ctx.get_resolved(self.unit_id, expr) {
            Some(dartforge_types::resolved::Resolved::ExtensionMember { member, .. })
                if !self.ctx.program.functions[member.0 as usize].static_
                    && super::user_function(self.ctx, member.0 as usize) =>
            {
                Some(member.0 as usize)
            }
            _ => None,
        }
    }

    /// Whether the access `e` (`r.x`, `r[i]`, `r + o`, `-r`), or the member that
    /// the call `e` invokes, is that of an extension type or of an extension of
    /// the program. Its receiver has the erased type of the representation, but
    /// the shortcuts for the members of a list, a number or an enum do not hold.
    pub(super) fn accesses_extension(&self, ast: &ast::Ast, e: ast::ExprId) -> bool {
        let access = match &ast.expr(e).kind {
            ast::ExprKind::Call { target, .. } => *target,
            _ => e,
        };
        self.member_te(access).is_some()
            || matches!(
                self.ctx.get_resolved(self.unit_id, access),
                Some(dartforge_types::resolved::Resolved::ExtensionMember { member, .. })
                    if self.extension_of_program(*member)
            )
    }

    /// Whether `member` belongs to an extension that is not the SDK's
    /// (`EnumName.name` has a form of its own, `enum_access`).
    pub(super) fn extension_of_program(
        &self,
        member: dartforge_elements::model::FunctionElementId,
    ) -> bool {
        let library = self.ctx.program.function(member).library;
        !self.ctx.program.library(library).is_sdk
    }

    /// `r.x` resolved to an extension getter (or method tear-off).
    pub fn read_extension(
        &mut self,
        recv: Operand,
        fid: usize,
        receiver: Option<TypeId>,
        span: Span,
    ) -> Operand {
        let f = &self.ctx.program.functions[fid];
        // A STATIC method of the extension cited without qualification in its
        // body (`codeUnits.any(_maiuscula)`) is a static tear-off, like
        // `Ext._maiuscula`; static getters and fields are read.
        if f.static_ && f.kind == FunctionKind::Function && f.variable.is_none() {
            let el = dartforge_elements::model::Element::Function(
                dartforge_elements::model::FunctionElementId(fid as u32),
            );
            return self.read_element(el, span);
        }
        // The getter of an `external` field of an interop type is read too.
        if f.kind == FunctionKind::Getter || f.kind == FunctionKind::ImplicitAccessor || f.static_ {
            return self.call_extension(recv, fid, &[], receiver, None, span);
        }
        self.extension_tearoff(recv, fid, receiver, span)
    }

    /// Tear-off of an extension instance method (`21.double_of`,
    /// `completer.completeErrorIfPending`): a closure with the receiver in the
    /// environment, whose entry calls the member like `call_extension`. The
    /// type arguments of a generic extension come from the static type of the
    /// receiver, so the environment carries their tuple too.
    fn extension_tearoff(
        &mut self,
        recv: Operand,
        fid: usize,
        receiver: Option<TypeId>,
        span: Span,
    ) -> Operand {
        if let Some(error) = self.interop_tearoff(fid, span) {
            return error;
        }
        let generic = self.generic_extension(fid);
        let symbol_ent = format!("{}$tearx", super::symbol_of(self.ctx, fid));
        if !self.done_entries.contains(&symbol_ent) {
            self.done_entries.insert(symbol_ent.clone());
            let name = self
                .ctx
                .symbol_name(self.ctx.program.functions[fid].name)
                .to_string();
            let mut e = FnBuilder::new(self.ctx, self.unit_id, symbol_ent.clone(), name, Type::Ref);
            e.entry_text = Some(self.tearoff_text(fid, None, false, false));
            let clo = Operand::Val(e.add_param("closure".to_string(), Type::Ref));
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            let env = e.closure_context(clo);
            let receiver_op = e.emit(
                Instruction::EnvGet {
                    env: env.clone(),
                    index: 0,
                },
                Type::Ref,
            );
            let owner = generic.then(|| e.emit(Instruction::EnvGet { env, index: 1 }, Type::I64));
            e.extension_tearoff_body(fid, receiver_op, owner, args, desc, receiver, span);
            self.absorb(e);
        }
        // The type arguments of the owner, taken from the static type of the
        // receiver: the entry and the signature read them.
        let tuple = if generic {
            let saved = self.armed_tuple.take();
            self.arm_tuple_with_receiver(fid, receiver, None);
            let tuple = std::mem::replace(&mut self.armed_tuple, saved);
            Some(tuple.unwrap_or(Operand::Constant(Constant::Int(0))))
        } else {
            None
        };
        let recv = self.coerce(recv, Type::Ref);
        let mut values = vec![recv.clone()];
        if let Some(t) = &tuple {
            values.push(self.coerce(t.clone(), Type::I64));
        }
        let env = self.emit(Instruction::AllocEnv { values }, Type::Ref);
        let c = self.emit(
            Instruction::AllocClosure {
                code_symbol: symbol_ent,
                env,
            },
            Type::Ref,
        );
        self.define_tearoff_rti_with_tuple(c.clone(), fid, Some(recv), tuple);
        c
    }

    /// The uniform entry of [`Self::extension_tearoff`]: `owner` is the tuple
    /// with the type arguments of the generic extension.
    #[allow(clippy::too_many_arguments)]
    fn extension_tearoff_body(
        &mut self,
        fid: usize,
        recv: Operand,
        owner: Option<Operand>,
        args: Operand,
        desc: Operand,
        receiver: Option<TypeId>,
        span: Span,
    ) {
        let infos = self.function_params(fid);
        let count = self.type_parameter_count(fid);
        let Some(vals) = self.unpack_closure(&infos, args.clone(), desc.clone(), count) else {
            return;
        };
        let evaluated: Vec<Evaluated> = self.ctx.outline.functions[fid]
            .parameters
            .iter()
            .zip(vals.iter().cloned())
            .map(|(p, v)| (p.name.filter(|_| p.kind == ParameterKind::Named), v))
            .collect();
        // The members the interop lowering replaces take no tuple.
        let r = if super::js_members::function_to_js(self.ctx, fid).is_some()
            || super::js_members::is_a(self.ctx, fid)
        {
            self.call_extension(recv, fid, &evaluated, receiver, None, span)
        } else {
            let own = (count > 0).then(|| self.slot_tuple(&args, &desc));
            let tuple = match &own {
                Some(own) => Some(self.extension_tuple(fid, owner, own.clone())),
                None => owner,
            };
            self.check_extension_arguments(fid, &vals, own, tuple.clone());
            self.armed_tuple = tuple;
            self.call_armed_extension(recv, fid, &evaluated, false, span)
        };
        let r = if matches!(self.operand_type(&r), Type::Void) {
            Operand::Constant(Constant::Null)
        } else {
            self.coerce(r, Type::Ref)
        };
        self.terminate(Terminator::Return(Some(r)));
    }

    /// The tuple of the generic extension member `fid`: the type arguments of
    /// the extension (the first ones of `owner`) followed by the member's own,
    /// those the call passed (`own`) or, without any, the instantiation to
    /// bounds, which may use the extension's (`R extends S`).
    fn extension_tuple(&mut self, fid: usize, owner: Option<Operand>, own: Operand) -> Operand {
        let n_owner = self.receiver_pattern(fid).map_or(0, |(n, _)| n);
        let owner = owner.unwrap_or(Operand::Constant(Constant::Int(0)));
        let params = self.ctx.outline.functions[fid].type_params.to_vec();
        let mut bounds = Operand::Constant(Constant::Int(0));
        self.with_member_type_context(fid, None, Some(owner.clone()), |b| {
            let recipes = b.bounds_instantiation(&params);
            let text: Vec<&str> = recipes.iter().map(|r| r.text.as_str()).collect();
            let recipe = super::rti::Recipe {
                text: format!("L<{}>", text.join(",")),
                variables: recipes.iter().any(|r| r.variables),
            };
            bounds = b.recipe_rti(&recipe);
        });
        self.emit(
            Instruction::CallRuntime {
                name: "dartforge_rti_tuple_join".to_string(),
                args: vec![
                    (owner, Type::I64),
                    (Operand::Constant(Constant::Int(n_owner as i64)), Type::I64),
                    (own, Type::I64),
                    (bounds, Type::I64),
                ],
                ret_ty: Type::I64,
            },
            Type::I64,
        )
    }

    /// A dynamic call of the tear-off checks the type arguments it passes (`own`)
    /// against their bounds and each argument against the type of its parameter,
    /// like the VM's dynamic entry; `tuple` is that of [`Self::extension_tuple`].
    fn check_extension_arguments(
        &mut self,
        fid: usize,
        vals: &[Operand],
        own: Option<Operand>,
        tuple: Option<Operand>,
    ) {
        let data = &self.ctx.outline.functions[fid];
        let params = data.type_params.to_vec();
        let checks: Vec<(TypeId, String, Operand)> = data
            .parameters
            .iter()
            .zip(vals)
            .filter(|(p, _)| !super::typed_entry::is_top(self.ctx, p.ty))
            .map(|(p, v)| {
                let name = p.name.map(|n| self.ctx.symbol_name(n).to_string());
                (p.ty, name.unwrap_or_default(), v.clone())
            })
            .collect();
        self.with_member_type_context(fid, None, tuple, |b| {
            if let Some(own) = own {
                b.check_passed_type_argument_bounds(own, &params);
            }
            for (ty, name, v) in checks {
                let rti = b.type_rti(ty);
                b.cast_rti_in(v, rti, super::rti::CastContext::Parameter(name));
            }
        });
    }

    /// The member belongs to an extension (or extension type) with type
    /// parameters.
    fn generic_extension(&self, fid: usize) -> bool {
        self.receiver_pattern(fid).is_some_and(|(n, _)| n > 0)
    }
}
