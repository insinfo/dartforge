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
            self.extension_access = None;
            return self.lower_function_to_js(recv, receiver, capture_this, span);
        }
        // `v.isA<T>()` of `dart:js_interop`: by the type argument.
        if super::js_members::is_a(self.ctx, fid) {
            self.extension_access = None;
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
        // An `external` variable (`external int x;`) has accessors without a body: what
        // it is for interop or for `dart:ffi` is their body, or the error of a member
        // without one.
        let external = f.variable.map(|v| self.ctx.program.variable(v).external);
        if !super::user_function(self.ctx, fid)
            || !(super::members::has_body(self.ctx, fid) || external == Some(true))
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
        // The setter of a variable is no call.
        let value_called = match f.kind {
            FunctionKind::Getter => is_call || !evaluated.is_empty(),
            FunctionKind::ImplicitAccessor => is_call,
            _ => false,
        };
        if value_called {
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
    /// Nor for the target of a compound write whose other accessor is one.
    pub(super) fn accesses_extension(&self, ast: &ast::Ast, e: ast::ExprId) -> bool {
        let access = match &ast.expr(e).kind {
            ast::ExprKind::Call { target, .. } => *target,
            _ => e,
        };
        self.member_te(access).is_some()
            || self.other_accessor(access).is_some()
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
            self.extension_access = None;
            return self.read_element(el, span);
        }
        // The getter of an `external` field of an interop type is read too.
        if f.kind == FunctionKind::Getter || f.kind == FunctionKind::ImplicitAccessor || f.static_ {
            return self.call_extension(recv, fid, &[], receiver, None, span);
        }
        self.extension_tearoff(recv, fid, receiver, span)
    }

    /// Capture the receiver and the owner's instantiation at the tear-off site.
    fn extension_tearoff(
        &mut self,
        recv: Operand,
        fid: usize,
        receiver: Option<TypeId>,
        span: Span,
    ) -> Operand {
        if let Some(error) = self.interop_tearoff(fid, span) {
            self.extension_access = None;
            return error;
        }
        let target = super::symbol_of(self.ctx, fid);
        let symbol_ent = format!("{target}$tearx");
        if self.ctx.sends_messages {
            // The front end of the VM writes it as a closure over the receiver.
            let name = crate::hir::function_name(&target, "") + ".<anonymous closure>";
            let library = self.ctx.program.functions[fid].library;
            self.add_closure_place(&symbol_ent, library, name, vec!["#this".to_string()]);
        }
        let owner_arity = self.receiver_pattern(fid).map_or(0, |(n, _)| n);
        let tuple = if owner_arity > 0 {
            let saved = (
                self.armed_tuple.take(),
                self.call_types.take(),
                self.call_site.take(),
            );
            self.arm_tuple_with_receiver(fid, receiver, None);
            let tuple = self.armed_tuple.take();
            (self.armed_tuple, self.call_types, self.call_site) = saved;
            tuple
        } else {
            self.extension_access = None;
            None
        };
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
            let receiver_op = e.emit(
                Instruction::EnvGet {
                    env: env.clone(),
                    index: 0,
                },
                Type::Ref,
            );
            let owner = tuple
                .as_ref()
                .map(|_| e.emit(Instruction::EnvGet { env, index: 1 }, Type::I64));
            let method_params = &self.ctx.outline.functions[fid].type_params;
            let count = method_params.len();
            if let Some(vals) = e.unpack_closure(&infos, args.clone(), desc.clone(), count) {
                let passed = (!method_params.is_empty()).then(|| e.slot_tuple(&args, &desc));
                let joined = match (owner, &passed) {
                    (Some(owner), Some(own)) => {
                        let defaults =
                            e.with_member_type_context(fid, None, Some(owner.clone()), |e| {
                                let bounds = e.bounds_instantiation(method_params);
                                let parts: Vec<_> =
                                    bounds.iter().map(|b| b.text.as_str()).collect();
                                e.recipe_rti(&super::rti::Recipe {
                                    text: format!("L<{}>", parts.join(",")),
                                    variables: bounds.iter().any(|b| b.variables),
                                })
                            });
                        Some(e.emit(
                            Instruction::CallRuntime {
                                name: "dartforge_rti_tuple_join".into(),
                                args: vec![
                                    (owner, Type::I64),
                                    (
                                        Operand::Constant(Constant::Int(owner_arity as i64)),
                                        Type::I64,
                                    ),
                                    (own.clone(), Type::I64),
                                    (defaults, Type::I64),
                                ],
                                ret_ty: Type::I64,
                            },
                            Type::I64,
                        ))
                    }
                    (None, Some(own)) => Some(e.tuple_or_bounds(fid, own.clone())),
                    (owner, None) => owner,
                };
                e.with_member_type_context(fid, None, joined.clone(), |e| {
                    if let Some(own) = passed {
                        e.check_passed_type_argument_bounds(own, method_params, method_params);
                    }
                    for (p, v) in e.ctx.outline.functions[fid].parameters.iter().zip(&vals) {
                        let name = p.name.map(|n| e.ctx.symbol_name(n)).unwrap_or_default();
                        e.check_argument(e.type_recipe(p.ty), name.to_string(), v);
                    }
                });
                e.armed_tuple = joined;
                let evaluated: Vec<Evaluated> = self.ctx.outline.functions[fid]
                    .parameters
                    .iter()
                    .zip(vals)
                    .map(|(p, v)| {
                        (
                            if p.kind == ParameterKind::Named {
                                p.name
                            } else {
                                None
                            },
                            v,
                        )
                    })
                    .collect();
                let r = e.call_armed_extension(receiver_op, fid, &evaluated, false, span);
                let r = if matches!(e.operand_type(&r), Type::Void) {
                    Operand::Constant(Constant::Null)
                } else {
                    e.coerce(r, Type::Ref)
                };
                e.terminate(Terminator::Return(Some(r)));
            }
            self.absorb(e);
        }
        let recv = self.coerce(recv, Type::Ref);
        // Always two fields: the runtime takes a context of one field for the
        // receiver of an instance tear-off, equal to another of the same
        // receiver (`tearoff_receiver`); each extension tear-off is a new
        // closure, equal only to itself.
        let owner_types = tuple.clone().unwrap_or(Operand::Constant(Constant::Int(0)));
        let values = vec![recv.clone(), owner_types];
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
}
