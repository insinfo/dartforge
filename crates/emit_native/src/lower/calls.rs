//! Calls: top-level, local and static user functions, constructors
//! (`C(…)`, `C.name(…)`) and instance methods through the resolved element.
//! An SDK member without a useful element goes through the dynamic class of the receiver
//! (`FnBuilder::method_by_selector`; the SDK always comes from source).

use super::fn_builder::FnBuilder;
use crate::hir::*;
use dartforge_frontend::ast::{self, ExprId, ExprKind};
use dartforge_types::resolved::ExtensionSite;
use dartforge_types::resolved::{MemberRef, Resolved};

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// `f(…)`, `o.m(…)`, `o?.m(…)`, `C(…)`, `C.m(…)`.
    ///
    /// RTI: the type argument tuple of a generic call
    /// (`armed_tuple`) holds only for the call of this expression; the outer one
    /// comes back at the end (a call in the arguments arms its own).
    pub(super) fn lower_call(
        &mut self,
        ast: &ast::Ast,
        expr_id: ExprId,
        expr: &ast::Expr,
        target: &ExprId,
        arguments: &ast::Arguments,
    ) -> Operand {
        let saved = self.armed_tuple.take();
        // The type of the called value, for the typed closure call; saved and
        // restored like the tuple (calls nested in the arguments). In `value(…)` with a
        // getter `call` it is the one of what the getter gives: an extension type over a
        // function has here the type of that function.
        let given = self.ctx.bodies.units[self.unit_id.0 as usize]
            .called_types
            .get(&expr_id)
            .map(|&t| self.ctx.erase(t));
        let called = given.or_else(|| self.ctx.get_type(self.unit_id, *target));
        let saved_type = std::mem::replace(&mut self.callee_type, called);
        let saved_call = self.current_call.replace(expr_id);
        let shape_proved = given.is_none() && self.call_shape_proved(ast, *target, arguments);
        let saved_shape = std::mem::replace(&mut self.callee_shape_proved, shape_proved);
        let r = self.lower_call_internal(ast, expr_id, expr, target, arguments);
        self.armed_tuple = saved;
        self.callee_type = saved_type;
        self.current_call = saved_call;
        self.callee_shape_proved = saved_shape;
        r
    }

    fn lower_call_internal(
        &mut self,
        ast: &ast::Ast,
        expr_id: ExprId,
        expr: &ast::Expr,
        target: &ExprId,
        arguments: &ast::Arguments,
    ) -> Operand {
        // `E(…)`, `E.name(…)` of an extension type (`extension_types.rs`).
        if let Some((c, name)) = self.creation_te(ast, *target) {
            return self.build_te(ast, expr_id, c, name, &arguments.args, expr.span);
        }
        // `Native.addressOf<T>(f)`: the VM front end rewrites it into the
        // address of the symbol; the argument is the element, not a value.
        if let Some(Resolved::Member {
            member: MemberRef::Function(f),
            ..
        }) = self.ctx.get_resolved(self.unit_id, *target).cloned()
        {
            let fe = &self.ctx.program.functions[f.0 as usize];
            if self.ctx.symbol_name(fe.name) == "addressOf"
                && fe.class.is_some_and(|c| {
                    self.ctx
                        .symbol_name(self.ctx.program.classes[c.0 as usize].name)
                        == "Native"
                })
                && self.ctx.program.library(fe.library).uri == "dart:ffi"
                && let Some(a) = arguments.args.first()
            {
                return self.native_address(ast, a.value, expr.span);
            }
        }

        if let Some(r) = self.call_through_getters(ast, expr_id, *target, arguments, expr.span) {
            return r;
        }

        // `value(args)` resolved to the `call` of an extension
        // (`calloc<Int32>(4)`, the `AllocatorAlloc.call`): the value is the receiver.
        if let Some(Resolved::ExtensionMember { member, .. }) =
            self.ctx.get_resolved(self.unit_id, expr_id).cloned()
            && self
                .ctx
                .symbol_name(self.ctx.program.functions[member.0 as usize].name)
                == "call"
        {
            if let Some((recv, evaluated)) = self.value_after_arguments(ast, *target, arguments) {
                let receiver = self.ctx.get_type_raw(self.unit_id, *target);
                let call = Some((expr_id, arguments));
                let fid = member.0 as usize;
                self.extension_access = Some(ExtensionSite::Expression(expr_id));
                let r = self.call_extension(recv, fid, &evaluated, receiver, call, expr.span);
                self.extension_access = None;
                return r;
            }
            let recv = self.lower_target(ast, *target);
            return self
                .call_extension_member(ast, recv, member, expr_id, *target, expr_id, arguments);
        }

        // `value(args)` with `value` of an extension type that has a `call`:
        // that member, not the representation's (which may have none).
        if let Some((member, receiver)) = self.implicit_call_te(ast, *target) {
            let call = (expr_id, arguments);
            if let Some((recv, evaluated)) = self.value_after_arguments(ast, *target, arguments) {
                return self.call_evaluated_te(recv, member, receiver, &evaluated, call, expr.span);
            }
            let recv = self.lower_target(ast, *target);
            return self.call_member_te(ast, recv, member, receiver, expr_id, arguments, expr.span);
        }

        if let ExprKind::Identifier(id) = &ast.expr(*target).kind {
            let resolved = self.ctx.get_resolved(self.unit_id, *target).cloned();
            // A local or parameter that keeps a function value (local function,
            // closure, tear-off): called through the uniform convention (P1).
            if matches!(
                resolved,
                None | Some(Resolved::Local(_)) | Some(Resolved::Parameter { .. })
            ) && let Some(local) = self.lookup_local(id.sym)
            {
                // Direct local function (`direct_functions.rs`): a static `call`.
                if let Some(d) = self.local_direct(&local) {
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    return self.call_direct_fn(&d, &evaluated);
                }
                let f = self.read_local(&local);
                self.check_promoted_read(*target, &f);
                let evaluated = self.evaluate_args(ast, &arguments.args);
                return self.call_function_value(f, &evaluated);
            }
            // No resolution (closure body): through the lexical scope.
            let resolved = match resolved {
                None => self.resolve_by_name(id.sym),
                r => r,
            };
            // `E(x)`: explicit extension application (override,
            // §13.3). It only appears as the receiver of a member of `E`, which
            // inference already resolved; the value is `x` itself.
            if let Some(Resolved::Element(dartforge_elements::model::Element::Extension(_))) =
                resolved
            {
                let Some(a) = arguments.args.first() else {
                    return self.unsupported("extension application without a receiver", expr.span);
                };
                return self.lower_extension_receiver(ast, a.value);
            }
            // Extension type member with the implicit `this`.
            if let Some(m) = self.resolved_member_te(resolved.as_ref()) {
                let this = self
                    .this_param
                    .clone()
                    .unwrap_or(Operand::Constant(Constant::Null));
                let receiver = self.implicit_receiver();
                return self.call_member_te(ast, this, m, receiver, expr_id, arguments, expr.span);
            }
            // Top-level function, implicit member (`m()` = `this.m()`) or
            // static: through the resolved element of the target.
            if let Some(Resolved::ExtensionMember { member, .. }) = resolved {
                let f = &self.ctx.program.functions[member.0 as usize];
                let static_ = f.static_;
                let method = f.kind == dartforge_elements::model::FunctionKind::Function
                    && f.variable.is_none();
                // A static getter or field of the extension: its value is read
                // before the arguments, then called.
                if static_ && !method {
                    let v = self.read_static_member(MemberRef::Function(member), expr.span);
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    return self.call_function_value(v, &evaluated);
                }
                let this = self
                    .this_param
                    .clone()
                    .unwrap_or(Operand::Constant(Constant::Null));
                let receiver = self.implicit_receiver();
                // An instance getter, as in `this.g(…)` ([`Self::call_extension_member`]).
                if !method {
                    self.extension_access = Some(ExtensionSite::Expression(*target));
                    let v = self.read_extension(this, member.0 as usize, receiver, expr.span);
                    self.extension_access = None;
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    return self.call_function_value(v, &evaluated);
                }
                let evaluated = self.evaluate_args(ast, &arguments.args);
                self.extension_access = Some(ExtensionSite::Expression(*target));
                return self.call_extension(
                    this,
                    member.0 as usize,
                    &evaluated,
                    receiver,
                    Some((expr_id, arguments)),
                    expr.span,
                );
            }
            if let Some(Resolved::Dynamic) = resolved
                && let Some(this) = self.this_param.clone()
            {
                return self.call_member_of_this(ast, this, id.sym, arguments);
            }
            // An SDK method called without a receiver (in the body of an extension
            // on an SDK type): through the selector, with `this`.
            if let Some(Resolved::Member {
                member: MemberRef::Function(f),
                ..
            }) = resolved
                && !crate::lower::user_function(self.ctx, f.0 as usize)
                && let Some(this) = self.this_param.clone()
            {
                let name = self.ctx.symbol_name(id.sym).to_string();
                return self.method_by_selector(ast, &name, this, arguments);
            }
            match resolved {
                Some(Resolved::Element(dartforge_elements::model::Element::Function(f)))
                    if crate::lower::user_function(self.ctx, f.0 as usize)
                        && self.ctx.program.functions[f.0 as usize].variable.is_none() =>
                {
                    let fid = f.0 as usize;
                    if self.ctx.program.functions[fid].kind
                        == dartforge_elements::model::FunctionKind::Getter
                    {
                        let v = self.call_direct(fid, None, Vec::new());
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        return self.call_function_value(v, &evaluated);
                    }
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    let args = self.match_args(fid, &evaluated);
                    self.arm_tuple(fid, expr_id, arguments);
                    return self.call_direct(fid, None, args);
                }
                Some(Resolved::Element(dartforge_elements::model::Element::Function(f)))
                    if crate::lower::user_function(self.ctx, f.0 as usize) =>
                {
                    // A top-level variable of function type.
                    let vid = self.ctx.program.functions[f.0 as usize]
                        .variable
                        .expect("acessor");
                    let v = self.read_global(vid, expr.span);
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    return self.call_function_value(v, &evaluated);
                }
                Some(Resolved::Element(dartforge_elements::model::Element::Variable(vid)))
                    if self
                        .ctx
                        .compiled_library(self.ctx.program.variables[vid.0 as usize].library) =>
                {
                    let v = self.read_global(vid, expr.span);
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    return self.call_function_value(v, &evaluated);
                }
                Some(Resolved::Member {
                    member: MemberRef::Function(f),
                    ..
                }) if crate::lower::user_function(self.ctx, f.0 as usize)
                    && self.ctx.program.functions[f.0 as usize].variable.is_none()
                    && self.ctx.program.functions[f.0 as usize].kind
                        != dartforge_elements::model::FunctionKind::Getter =>
                {
                    let fid = f.0 as usize;
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    if self.ctx.program.functions[fid].static_ {
                        let args = self.match_args(fid, &evaluated);
                        self.arm_tuple(fid, expr_id, arguments);
                        return self.call_direct(fid, None, args);
                    }
                    let Some(this) = self.this_param.clone() else {
                        return self
                            .unsupported("instance method outside an instance member", expr.span);
                    };
                    self.arm_tuple(fid, expr_id, arguments);
                    self.bounds_hold = !self.this_of_extension();
                    let r = self.call_member(this, fid, &evaluated, expr.span);
                    self.bounds_hold = false;
                    return r;
                }
                Some(Resolved::Element(dartforge_elements::model::Element::Class(c)))
                    if self.ctx.get_resolved(self.unit_id, expr_id).is_none() =>
                {
                    // `C(…)` without resolution (operand of `throw`, body of a
                    // closure): the unnamed constructor of the class.
                    let empty = self.ctx.interner.lookup("");
                    let ctor = empty.and_then(|v| self.constructor_of(c, v));
                    if let Some(f) = ctor {
                        self.creation_type = self.ctx.get_type_raw(self.unit_id, expr_id);
                        return self.instantiate(ast, f, &arguments.args, expr.span);
                    }
                }
                Some(Resolved::Member { member, class, .. })
                    if self
                        .ctx
                        .compiled_library(self.ctx.program.classes[class.0 as usize].library) =>
                {
                    // A field or getter of function type: reads and calls the
                    // value. An instance member (`this` implicit) is read after
                    // the arguments, as in the VM; a static one before them.
                    let instance = match member {
                        MemberRef::Variable(v) => !self.ctx.program.variables[v.0 as usize].static_,
                        MemberRef::Function(f) => !self.ctx.program.functions[f.0 as usize].static_,
                    };
                    if instance {
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        let v = self.read_implicit_member(member, expr.span);
                        self.check_contravariant_value(ast, *target, &v);
                        return self.call_function_value(v, &evaluated);
                    }
                    let v = self.read_implicit_member(member, expr.span);
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    return self.call_function_value(v, &evaluated);
                }
                _ => {}
            }
        }
        // Instantiation without `new`: `C(…)`, `C.name(…)`, `.name(…)`.
        if let Some(Resolved::Constructor(fid)) =
            self.ctx.get_resolved(self.unit_id, expr_id).cloned()
        {
            self.creation_type = self.ctx.get_type_raw(self.unit_id, expr_id);
            let saved = self.in_const_context;
            if super::constants::const_shorthand(ast, *target)
                && self.ctx.environment_factory(fid).is_some()
            {
                self.in_const_context = true;
            }
            let value = self.instantiate(ast, fid, &arguments.args, expr.span);
            self.in_const_context = saved;
            return value;
        }
        // `A()`/`A.name()` of a named mixin application (`class A = B with
        // C;`), as `new A(…)`: without a declared constructor, that of the
        // superclass it forwards to (`constructor_of`).
        if let Some(fid) = self.mixin_application_creation(ast, *target, expr_id) {
            self.creation_type = self.ctx.get_type_raw(self.unit_id, expr_id);
            return self.instantiate(ast, fid, &arguments.args, expr.span);
        }

        // `.id(…)` (3.10) with `id` static in the declaration of the context:
        // the call `D.id(…)`. Of a constructor it was created above.
        if let ExprKind::DotShorthand { name, .. } = &ast.expr(*target).kind
            && let Some(resolved @ Resolved::Member { class, .. }) =
                self.ctx.get_resolved(self.unit_id, *target).cloned()
        {
            return self.static_class_call(
                ast,
                expr_id,
                Some(class),
                name.sym,
                Some(resolved),
                arguments,
            );
        }

        // Method calls on an object / collection
        if let ExprKind::Property {
            target: inner_target,
            name: method_name,
            null_aware,
        } = &ast.expr(*target).kind
        {
            let m_name = self.ctx.symbol_name(method_name.sym);
            let resolved_target = self.ctx.get_resolved(self.unit_id, *target).cloned();

            // `p.loadLibrary()` of an `import … deferred as p`: the compiled
            // program already has the library; the `Future` completes without a
            // value and marks the prefix loaded (`lower/deferred.rs`).
            if m_name == "loadLibrary"
                && arguments.args.is_empty()
                && self.deferred_prefix(ast, *inner_target)
            {
                return self.lower_load_library(ast, *inner_target, expr.span);
            }

            // `prefix.f(…)`: the element imported with a prefix.
            if let Some(el) = self.prefixed_element(ast, *inner_target, method_name.sym) {
                use dartforge_elements::model::Element;
                match el {
                    Element::Function(f)
                        if crate::lower::user_function(self.ctx, f.0 as usize)
                            && self.ctx.program.functions[f.0 as usize].variable.is_none()
                            && self.ctx.program.functions[f.0 as usize].kind
                                != dartforge_elements::model::FunctionKind::Getter =>
                    {
                        let fid = f.0 as usize;
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        let args = self.match_args(fid, &evaluated);
                        // The type arguments, written or inferred
                        // (`prefixed.mk()` with `PGInt p = …`), as unprefixed.
                        self.arm_tuple(fid, expr_id, arguments);
                        return self.call_direct(fid, None, args);
                    }
                    Element::Class(c)
                        if self
                            .ctx
                            .compiled_library(self.ctx.program.classes[c.0 as usize].library) =>
                    {
                        let empty = self.ctx.interner.lookup("");
                        if let Some(f) = empty.and_then(|v| self.constructor_of(c, v)) {
                            self.creation_type = self.ctx.get_type_raw(self.unit_id, expr_id);
                            return self.instantiate(ast, f, &arguments.args, expr.span);
                        }
                    }
                    // `p.E(x)`: explicit application of an extension imported
                    // with a prefix (§13.3), like `E(x)` above: the value is `x`.
                    Element::Extension(_) => {
                        let Some(a) = arguments.args.first() else {
                            return self.unsupported(
                                "extension application without a receiver",
                                expr.span,
                            );
                        };
                        return self.lower_extension_receiver(ast, a.value);
                    }
                    other => {
                        let v = self.read_element(other, expr.span);
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        return self.call_function_value(v, &evaluated);
                    }
                }
            }

            // `E.m(…)`: a static extension member (a method, or a getter/field
            // of function type that gets called).
            if matches!(
                self.ctx.get_resolved(self.unit_id, *inner_target),
                Some(Resolved::Element(
                    dartforge_elements::model::Element::Extension(_)
                ))
            ) {
                match resolved_target {
                    Some(Resolved::ExtensionMember { member, .. })
                        if crate::lower::user_function(self.ctx, member.0 as usize)
                            && self.ctx.program.functions[member.0 as usize].kind
                                == dartforge_elements::model::FunctionKind::Function =>
                    {
                        let fid = member.0 as usize;
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        let args = self.match_args(fid, &evaluated);
                        self.arm_tuple(fid, expr_id, arguments);
                        return self.call_direct(fid, None, args);
                    }
                    Some(Resolved::ExtensionMember { member, .. }) => {
                        let v = self.read_static_member(MemberRef::Function(member), expr.span);
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        return self.call_function_value(v, &evaluated);
                    }
                    Some(Resolved::Element(el)) => {
                        let v = self.read_element(el, expr.span);
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        return self.call_function_value(v, &evaluated);
                    }
                    _ => {
                        return self.unsupported(
                            &format!("static extension member `{m_name}`"),
                            expr.span,
                        );
                    }
                }
            }

            // `A<T>.name(…)` of a named mixin application (`class A = B
            // with M;`): the forwarded constructor of the superclass, with the
            // `A<T>` object.
            if let ExprKind::TypeArguments {
                target: t,
                type_args,
            } = &ast.expr(*inner_target).kind
                && !matches!(
                    self.ctx.get_resolved(self.unit_id, expr_id),
                    Some(Resolved::Constructor(_))
                )
                && let Some(Resolved::Element(dartforge_elements::model::Element::Class(c))) =
                    self.resolution_or_name(ast, *t)
                && self.ctx.program.classes[c.0 as usize].kind
                    == dartforge_elements::model::ClassKind::MixinApplication
                && self
                    .ctx
                    .compiled_library(self.ctx.program.classes[c.0 as usize].library)
                && let Some(f) = self.constructor_of(c, self.constructor_key(method_name.sym))
            {
                let concrete = self.concrete_class.take();
                let evaluated = self.evaluate_args(ast, &arguments.args);
                self.concrete_class = concrete;
                let args = self.type_argument_recipes(type_args);
                let object = self.recipe_rti(&super::rti::Recipe {
                    text: format!("C{}<{}>", self.ctx.id_rti(c), args.text),
                    variables: args.variables,
                });
                let tuple = self.recipe_rti(&super::rti::Recipe {
                    text: format!("L<{}>", args.text),
                    variables: args.variables,
                });
                return self.instantiate_evaluated_with_rti(
                    f,
                    &evaluated,
                    expr.span,
                    Some(object),
                    Some(tuple),
                );
            }

            // `C.m(…)`: a static user method.
            // `C.m(…)` (and `Alias.m(…)`, with `typedef Alias = C`).
            // `.new.m(…)` calls a member of the function torn off (3.10).
            let target_is_class =
                !matches!(ast.expr(*inner_target).kind, ExprKind::DotShorthand { .. })
                    && matches!(
                        self.ctx.get_resolved(self.unit_id, *inner_target),
                        Some(Resolved::Element(
                            dartforge_elements::model::Element::Class(_)
                                | dartforge_elements::model::Element::Typedef(_)
                        ))
                    );
            if target_is_class {
                let class = match self.ctx.get_resolved(self.unit_id, *inner_target) {
                    Some(Resolved::Element(dartforge_elements::model::Element::Class(c))) => {
                        Some(*c)
                    }
                    _ => None,
                };
                return self.static_class_call(
                    ast,
                    expr_id,
                    class,
                    method_name.sym,
                    resolved_target,
                    arguments,
                );
            }
            // `C.name(…)` without resolution (closure body, operand of
            // `throw`): a named constructor or a static method by name.
            if let ExprKind::Identifier(cn) = &ast.expr(*inner_target).kind
                && self.ctx.get_resolved(self.unit_id, *inner_target).is_none()
                && self.lookup_local(cn.sym).is_none()
                && let Some(Resolved::Element(dartforge_elements::model::Element::Class(c))) =
                    self.resolve_by_name(cn.sym)
                && self
                    .ctx
                    .compiled_library(self.ctx.program.classes[c.0 as usize].library)
            {
                let cls = &self.ctx.program.classes[c.0 as usize];
                if let Some(f) = self.constructor_of(c, method_name.sym) {
                    self.creation_type = self.ctx.get_type_raw(self.unit_id, expr_id);
                    return self.instantiate(ast, f, &arguments.args, expr.span);
                }
                if let Some(&f) = cls.static_members.get(&method_name.sym) {
                    let fid = f.0 as usize;
                    if self.ctx.program.functions[fid].kind
                        == dartforge_elements::model::FunctionKind::Getter
                    {
                        let callee = self.call_direct(fid, None, Vec::new());
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        return self.call_function_value(callee, &evaluated);
                    }
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    let args = self.match_args(fid, &evaluated);
                    return self.call_direct(fid, None, args);
                }
            }

            // `super.m(…)`: a direct call to the superclass member (P4).
            if matches!(ast.expr(*inner_target).kind, ExprKind::Super) {
                // A getter or field of the superclass is read before the
                // arguments are evaluated, as in the VM.
                use super::inheritance::SuperMember;
                let is_value = |s: &Self, m: SuperMember| match m {
                    SuperMember::Function(f) | SuperMember::Application(f, _) => {
                        s.ctx.program.functions[f].kind
                            == dartforge_elements::model::FunctionKind::Getter
                    }
                    SuperMember::Field(_) | SuperMember::FieldOfApplication(..) => true,
                    SuperMember::Forwarded(_, made) => {
                        super::sdk_source::accessor(s.ctx, made.function.0 as usize)
                    }
                    _ => false,
                };
                let value_member = match self.super_member(method_name.sym, false) {
                    SuperMember::OfMixin => self
                        .mixin_super_targets(method_name.sym, false)
                        .into_iter()
                        .any(|(_, t)| is_value(self, t.member)),
                    m => is_value(self, m),
                };
                if value_member {
                    let v = self.read_super(method_name.sym, expr.span);
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    return self.call_function_value(v, &evaluated);
                }
                let evaluated = self.evaluate_args(ast, &arguments.args);
                let site = Some((expr_id, arguments));
                return self.call_super_method(method_name.sym, &evaluated, site, expr.span);
            }

            let recv_op = self.lower_target(ast, *inner_target);
            if *null_aware {
                self.branch_if_null(&recv_op);
            }

            // Extension member (P4): a direct call with the receiver.
            if let Some(Resolved::ExtensionMember { member, .. }) = resolved_target
                && crate::lower::user_function(self.ctx, member.0 as usize)
            {
                return self.call_extension_member(
                    ast,
                    recv_op,
                    member,
                    *target,
                    *inner_target,
                    expr_id,
                    arguments,
                );
            }

            // Extension type member: static, through the non-erased type
            // of the receiver.
            if let Some(m) = self.resolved_member_te(resolved_target.as_ref()) {
                let receiver = self.ctx.get_type_raw(self.unit_id, *inner_target);
                return self
                    .call_member_te(ast, recv_op, m, receiver, expr_id, arguments, expr.span);
            }
            // User class method: through the resolved element, with
            // dispatch on the dynamic class (R7).
            if let Some((_, member)) =
                self.user_member(*target, *inner_target, method_name.sym, false)
            {
                {
                    let field = match member {
                        MemberRef::Variable(v) => Some(v),
                        MemberRef::Function(f) => self.ctx.program.functions[f.0 as usize].variable,
                    };
                    let getter = matches!(member, MemberRef::Function(f)
                        if self.ctx.program.functions[f.0 as usize].kind
                            == dartforge_elements::model::FunctionKind::Getter);
                    if let Some(vid) = field {
                        // A field of function type: reads and calls the value (P1).
                        if crate::lower::is_global(self.ctx, vid) {
                            let v = self.read_global(vid, expr.span);
                            let evaluated = self.evaluate_args(ast, &arguments.args);
                            return self.call_function_value(v, &evaluated);
                        }
                        // On an explicit receiver the VM evaluates the
                        // arguments first, then reads the member to call it.
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        let v = self.read_field_with_late(recv_op, vid, expr.span);
                        self.check_contravariant_value(ast, *target, &v);
                        return self.call_function_value(v, &evaluated);
                    }
                    let MemberRef::Function(f) = member else {
                        unreachable!("field handled above")
                    };
                    if getter {
                        // An extension getter is read first, as a static one.
                        if self.ctx.program.functions[f.0 as usize].extension.is_some() {
                            let v = self.call_member(recv_op, f.0 as usize, &[], expr.span);
                            let evaluated = self.evaluate_args(ast, &arguments.args);
                            return self.call_function_value(v, &evaluated);
                        }
                        let evaluated = self.evaluate_args(ast, &arguments.args);
                        let v = self.call_member(recv_op, f.0 as usize, &[], expr.span);
                        self.check_contravariant_value(ast, *target, &v);
                        return self.call_function_value(v, &evaluated);
                    }
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    self.arm_tuple(f.0 as usize, expr_id, arguments);
                    self.bounds_hold = matches!(ast.expr(*inner_target).kind, ExprKind::This)
                        && !self.this_of_extension();
                    let r = self.call_member(recv_op, f.0 as usize, &evaluated, expr.span);
                    self.bounds_hold = false;
                    return r;
                }
            }

            // A positional field of function type of a receiver statically
            // a record: `r.$1(args)` reads the field (a `_Record` has no
            // shape) and calls its value, as the getter followed by the call.
            let positional = dartforge_frontend::ast::record_position(m_name).is_some();
            let record_receiver = self
                .ctx
                .get_type_raw(self.unit_id, *inner_target)
                .is_some_and(|t| {
                    matches!(
                        self.ctx.table.get(t),
                        dartforge_types::table::Type::Record { .. }
                    )
                });
            if positional && record_receiver {
                let name = m_name.to_string();
                let r2 = recv_op.clone();
                let target_expr = *inner_target;
                let mut rest = |s: &mut Self| {
                    s.property_without_member(r2.clone(), target_expr, &name, expr_id, expr.span)
                };
                if let Some(v) = self.read_record_field(recv_op.clone(), m_name, &mut rest) {
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    return self.call_function_value(v, &evaluated);
                }
            }
            // A record field of function type, named or positional, of a
            // receiver that is not statically a record: `r.f(args)`.
            if positional || !self.shapes_with_field(m_name).is_empty() {
                let evaluated = self.evaluate_args(ast, &arguments.args);
                let receiver = recv_op.clone();
                return self.call_record_field(recv_op, m_name, &evaluated, &mut |s: &mut Self| {
                    s.call_without_member(
                        inner_target,
                        m_name,
                        receiver.clone(),
                        arguments,
                        &evaluated,
                    )
                });
            }
            let evaluated = self.evaluate_args(ast, &arguments.args);
            return self.call_without_member(inner_target, m_name, recv_op, arguments, &evaluated);
        }

        // `super(…)` in a member: the superclass's `call` (`super.call(…)`).
        if matches!(ast.expr(*target).kind, ExprKind::Super)
            && let Some(call) = self.ctx.interner.lookup("call")
        {
            let evaluated = self.evaluate_args(ast, &arguments.args);
            let site = Some((expr_id, arguments));
            return self.call_super_method(call, &evaluated, site, expr.span);
        }
        // Any other expression as the target (`f()()`, m['k']!(x),
        // (closure)(x)): its value is called (P1).
        if !matches!(
            ast.expr(*target).kind,
            ExprKind::Identifier(_) | ExprKind::DotShorthand { .. }
        ) {
            let f = self.lower_target(ast, *target);
            let evaluated = self.evaluate_args(ast, &arguments.args);
            return self.call_function_value(f, &evaluated);
        }
        self.unsupported_call(ast, target, expr)
    }

    /// The call `expr_id` of the static member or constructor `name` of `class`
    /// (`C.name(…)`, `.name(…)`). `class` is `None` when the target is an alias of
    /// the class; `resolved_target` is what inference resolved `C.name` to.
    fn static_class_call(
        &mut self,
        ast: &ast::Ast,
        expr_id: ExprId,
        class: Option<dartforge_elements::model::ClassId>,
        name: dartforge_intern::SymbolId,
        resolved_target: Option<Resolved>,
        arguments: &ast::Arguments,
    ) -> Operand {
        let expr = ast.expr(expr_id);
        // `C.name(…)` that is a named constructor (the resolution stayed on the
        // target, not on the call).
        if let Some(c) = class
            && !matches!(resolved_target, Some(Resolved::Member { .. }))
            && let Some(f) = self.constructor_of(c, name)
        {
            self.creation_type = self.ctx.get_type_raw(self.unit_id, expr_id);
            return self.instantiate(ast, f, &arguments.args, expr.span);
        }
        // No resolution of the member (inference did not resolve the
        // access): the static of the class by name.
        let resolved_target = resolved_target.or_else(|| {
            let Some(c) = class else {
                return None;
            };
            let f = *self.ctx.program.classes[c.0 as usize]
                .static_members
                .get(&name)?;
            Some(Resolved::Member {
                class: c,
                member: MemberRef::Function(f),
                via_super: false,
            })
        });
        if let Some(Resolved::Member { member, .. }) = &resolved_target {
            let value_member = match *member {
                MemberRef::Variable(v) => {
                    super::is_global(self.ctx, v)
                        && self
                            .ctx
                            .compiled_library(self.ctx.program.variables[v.0 as usize].library)
                }
                MemberRef::Function(f) => {
                    let function = &self.ctx.program.functions[f.0 as usize];
                    crate::lower::user_function(self.ctx, f.0 as usize)
                        && (function
                            .variable
                            .is_some_and(|v| super::is_global(self.ctx, v))
                            || function.static_
                                && function.kind == dartforge_elements::model::FunctionKind::Getter)
                }
            };
            if value_member {
                // Capture the field/getter value before evaluating any
                // argument, which may replace it or invoke another getter.
                let callee = self.read_implicit_member(*member, expr.span);
                let evaluated = self.evaluate_args(ast, &arguments.args);
                return self.call_function_value(callee, &evaluated);
            }
        }
        if let Some(Resolved::Member {
            member: MemberRef::Function(f),
            ..
        }) = resolved_target
        {
            let fid = f.0 as usize;
            if crate::lower::user_function(self.ctx, fid) && self.ctx.program.functions[fid].static_
            {
                if self.ctx.program.functions[fid].kind
                    == dartforge_elements::model::FunctionKind::Getter
                {
                    // `C.g(args)` reads `g` first and calls the returned
                    // function. The arguments do not belong to the getter.
                    let callee = self.call_direct(fid, None, Vec::new());
                    let evaluated = self.evaluate_args(ast, &arguments.args);
                    return self.call_function_value(callee, &evaluated);
                }
                let evaluated = self.evaluate_args(ast, &arguments.args);
                let args = self.match_args(fid, &evaluated);
                self.arm_tuple(fid, expr_id, arguments);
                return self.call_direct(fid, None, args);
            }
        }
        // `Error.throwWithStackTrace`, `ArgumentError.checkNotNull`…
        // of the runtime error classes (`runtime_errors.rs`),
        // through the static member of the class with that name.
        if let Some(c) = class
            && let Some(&f) = self.ctx.program.classes[c.0 as usize]
                .static_members
                .get(&name)
        {
            let evaluated = self.evaluate_args(ast, &arguments.args);
            if let Some(op) = self.runtime_error_static(f.0 as usize, &evaluated, expr.span) {
                return op;
            }
        }
        self.unsupported(
            &format!("static call `{}`", self.ctx.symbol_name(name)),
            expr.span,
        )
    }

    /// The constructor that `A(…)`/`A.name(…)`/`p.A(…)` creates when `A` is a
    /// named mixin application: the call's static type is the application,
    /// and the target names the class (`A`, `p.A`, an alias of it) or its
    /// constructor (`A.name`, `A<T>.name`, `p.A.name`, `A.new`).
    fn mixin_application_creation(
        &mut self,
        ast: &ast::Ast,
        target: ExprId,
        expr_id: ExprId,
    ) -> Option<dartforge_elements::model::FunctionElementId> {
        let (c, name) = self.called_application(ast, target, expr_id)?;
        self.constructor_of(c, name)
    }

    /// The named mixin application that the call `expr_id` of `target` creates
    /// and the name of the constructor.
    fn called_application(
        &self,
        ast: &ast::Ast,
        target: ExprId,
        expr_id: ExprId,
    ) -> Option<(
        dartforge_elements::model::ClassId,
        dartforge_intern::SymbolId,
    )> {
        use dartforge_elements::model::ClassKind;
        let t = self.ctx.get_type_raw(self.unit_id, expr_id)?;
        let dartforge_types::table::Type::Interface { class: c, .. } = self.ctx.table.get(t) else {
            return None;
        };
        let c = *c;
        if self.ctx.program.classes[c.0 as usize].kind != ClassKind::MixinApplication {
            return None;
        }
        let names_class = |e: ExprId| self.class_named_by(ast, e) == Some(c);
        let name = if let Some((d, name)) = self.shorthand_constructor(ast, target) {
            if d != c {
                return None;
            }
            name
        } else if names_class(target) {
            self.ctx.interner.lookup("")?
        } else {
            match &ast.expr(target).kind {
                ExprKind::Property {
                    target: inner,
                    name,
                    ..
                } if names_class(*inner) => self.constructor_key(name.sym),
                _ => return None,
            }
        };
        Some((c, name))
    }

    /// The constructor that the creation `e` of a named mixin application, with
    /// `const` or `new` written or without them, forwards to.
    pub(super) fn forwarded_creation(
        &self,
        ast: &ast::Ast,
        e: ExprId,
    ) -> Option<dartforge_elements::model::FunctionElementId> {
        let (c, name) = match &ast.expr(e).kind {
            ExprKind::Call { target, .. } => self.called_application(ast, *target, e)?,
            ExprKind::InstanceCreation {
                ty, constructor, ..
            } => {
                let t = self.ctx.get_type_raw(self.unit_id, e)?;
                let dartforge_types::table::Type::Interface { class, .. } = self.ctx.table.get(t)
                else {
                    return None;
                };
                (*class, self.written_constructor_name(*ty, *constructor)?)
            }
            _ => return None,
        };
        let (f, application) = self.forwarded_constructor(c, name)?;
        application.map(|_| f)
    }

    /// The class that `C`, `p.C`, `C<T…>` or an alias of a class names in the
    /// scope of the unit.
    fn class_named_by(
        &self,
        ast: &ast::Ast,
        e: ExprId,
    ) -> Option<dartforge_elements::model::ClassId> {
        use dartforge_elements::model::Element;
        let binding = match &ast.expr(e).kind {
            ExprKind::TypeArguments { target, .. } => return self.class_named_by(ast, *target),
            ExprKind::Identifier(n) => self.ctx.program.lookup_in_unit(self.unit_id, n.sym),
            ExprKind::Property { target, name, .. } => match &ast.expr(*target).kind {
                ExprKind::Identifier(p) => {
                    self.ctx
                        .program
                        .lookup_prefixed_in_unit(self.unit_id, p.sym, name.sym)
                }
                _ => None,
            },
            _ => None,
        };
        match binding?.getter? {
            Element::Class(c) => Some(c),
            Element::Typedef(td) => {
                let data = self.ctx.outline.typedefs.get(td.0 as usize)?;
                match self.ctx.table.get(data.target_type) {
                    dartforge_types::table::Type::Interface { class, .. } => Some(*class),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// `new A(…)`/`new A.name(…)` of the named mixin application `c`: the
    /// constructor it forwards.
    pub(super) fn new_mixin_application(
        &mut self,
        c: dartforge_elements::model::ClassId,
        ty: ast::TypeId,
        constructor: Option<ast::Name>,
    ) -> Option<dartforge_elements::model::FunctionElementId> {
        let name = self.written_constructor_name(ty, constructor)?;
        self.constructor_of(c, name)
    }

    /// The name of the constructor in `new A(…)`/`new A.name(…)`, with `ty` and
    /// `constructor` as the parser gives them.
    fn written_constructor_name(
        &self,
        ty: ast::TypeId,
        constructor: Option<ast::Name>,
    ) -> Option<dartforge_intern::SymbolId> {
        match (self.ctx.program).written_constructor(self.unit_id, ty, constructor) {
            Some(n) => Some(self.constructor_key(n.sym)),
            None => self.ctx.interner.lookup(""),
        }
    }

    /// The expression has a function type (or Function), or is a tear-off.
    fn is_function_value(&self, e: ExprId) -> bool {
        let Some(t) = self.ctx.get_type(self.unit_id, e) else {
            return false;
        };
        let t = self.bound_of(t);
        match self.ctx.table.get(t) {
            dartforge_types::table::Type::Function { .. } => true,
            dartforge_types::table::Type::Interface { class, .. } => {
                self.ctx
                    .symbol_name(self.ctx.program.classes[class.0 as usize].name)
                    == "Function"
            }
            _ => t == self.ctx.core.dynamic_,
        }
    }

    /// Diagnostic of a call that no path lowered.
    pub(super) fn unsupported_call(
        &mut self,
        ast: &ast::Ast,
        target: &ExprId,
        expr: &ast::Expr,
    ) -> Operand {
        let what = match &ast.expr(*target).kind {
            ExprKind::Property { name, .. }
            | ExprKind::Identifier(name)
            | ExprKind::DotShorthand { name, .. } => {
                format!("call `{}`", self.ctx.symbol_name(name.sym))
            }
            _ => "call of a function value".to_string(),
        };
        self.unsupported(&what, expr.span)
    }

    /// The value of `target(…)` that the `call` of an extension or of an extension
    /// type receives, and the arguments, when they are evaluated before it: the
    /// value is an instance member of a class (`a.g(x)`, `g(x)`), read on the
    /// receiver of before the arguments, as when it is a function. `None`, with
    /// nothing lowered, for any other value, which is there first.
    fn value_after_arguments(
        &mut self,
        ast: &ast::Ast,
        target: ExprId,
        arguments: &ast::Arguments,
    ) -> Option<(Operand, Vec<super::members::Evaluated>)> {
        let receiver = match &ast.expr(target).kind {
            ExprKind::Property {
                target, null_aware, ..
            } if !matches!(ast.expr(*target).kind, ExprKind::Super) => Some((*target, *null_aware)),
            ExprKind::Identifier(_) => None,
            _ => return None,
        };
        let Some(&Resolved::Member {
            class,
            member,
            via_super: false,
        }) = self.ctx.get_resolved(self.unit_id, target)
        else {
            return None;
        };
        let static_ = match member {
            MemberRef::Variable(v) => self.ctx.program.variables[v.0 as usize].static_,
            MemberRef::Function(f) => self.ctx.program.functions[f.0 as usize].static_,
        };
        if arguments.args.is_empty() || static_ || self.ctx.is_extension_type(class) {
            return None;
        }
        let ready = receiver.map(|(receiver, null_aware)| {
            let value = self.lower_target(ast, receiver);
            if null_aware {
                self.branch_if_null(&value);
            }
            (receiver, value)
        });
        let evaluated = self.evaluate_args(ast, &arguments.args);
        let outer = std::mem::replace(&mut self.receiver_ready, ready);
        let value = self.lower_target(ast, target);
        self.receiver_ready = outer;
        Some((value, evaluated))
    }

    /// The call `value(…)` through `UnitBodyTypes::called_values`: reads the `call` of
    /// each value and calls the last one. What the last getter of a class gives, and what
    /// comes after it, is read after the arguments.
    fn call_through_getters(
        &mut self,
        ast: &ast::Ast,
        expr_id: ExprId,
        target: ExprId,
        arguments: &ast::Arguments,
        span: dartforge_diagnostics::Span,
    ) -> Option<Operand> {
        let ctx = self.ctx;
        let called = (ctx.bodies.units[self.unit_id.0 as usize].called_values).get(&expr_id)?;
        let after = called.after_arguments;
        let ready = match after {
            Some(0) => self.value_after_arguments(ast, target, arguments),
            _ => None,
        };
        let (mut value, mut evaluated) = match ready {
            Some((value, evaluated)) => (value, Some(evaluated)),
            None => (self.lower_target(ast, target), None),
        };
        // The type and the proof are those of `value`, which is not what is called.
        self.callee_type = None;
        self.callee_shape_proved = false;
        for (i, v) in called.values.iter().enumerate() {
            let method = v.is_method(ctx.program);
            if evaluated.is_none() && (method || v.call.is_none() || after == Some(i + 1)) {
                evaluated = Some(self.evaluate_args(ast, &arguments.args));
            }
            let args = evaluated.as_deref().unwrap_or_default();
            let call = Some((expr_id, arguments));
            match &v.call {
                Some(Resolved::ExtensionMember { member, .. }) => {
                    let f = member.0 as usize;
                    self.extension_access = Some(ExtensionSite::Called(expr_id, i));
                    let r = if method {
                        self.call_extension(value, f, args, Some(v.ty), call, span)
                    } else {
                        self.read_extension(value, f, Some(v.ty), span)
                    };
                    self.extension_access = None;
                    value = r;
                }
                Some(resolved @ Resolved::Member { member, .. }) => {
                    let receiver = Some(self.bound_of(v.ty));
                    match self.resolved_member_te(Some(resolved)) {
                        Some(MemberRef::Function(f)) if method => {
                            value = self.call_extension(
                                value,
                                f.0 as usize,
                                args,
                                receiver,
                                call,
                                span,
                            );
                        }
                        Some(m) => value = self.read_member_te(value, m, receiver, span),
                        None => {
                            value = if method {
                                self.call_function_value(value, args)
                            } else {
                                self.property_by_selector(value, "call", expr_id, span)
                            };
                            let arguments = method.then_some(arguments);
                            self.check_seen_value(receiver, *member, method, arguments, &value);
                        }
                    }
                }
                _ => value = self.call_function_value(value, args),
            }
        }
        Some(value)
    }

    /// The call `expr_id` of `member`, a member of an extension, with the
    /// arguments still to evaluate: `r.m(…)`, or `r(…)` for a `call`. `access` is
    /// the expression that inference resolved to the member, and `r` the receiver.
    #[allow(clippy::too_many_arguments)]
    fn call_extension_member(
        &mut self,
        ast: &ast::Ast,
        recv: Operand,
        member: dartforge_elements::model::FunctionElementId,
        access: ExprId,
        r: ExprId,
        expr_id: ExprId,
        arguments: &ast::Arguments,
    ) -> Operand {
        let receiver = self.ctx.get_type_raw(self.unit_id, r);
        let span = ast.expr(expr_id).span;
        let fid = member.0 as usize;
        // An extension getter is read before the arguments are evaluated (an
        // instance getter of a class is read after them).
        let f = &self.ctx.program.functions[fid];
        use dartforge_elements::model::FunctionKind;
        if matches!(
            f.kind,
            FunctionKind::Getter | FunctionKind::ImplicitAccessor
        ) && !f.static_
        {
            self.extension_access = Some(ExtensionSite::Expression(access));
            let v = self.read_extension(recv, fid, receiver, span);
            self.extension_access = None;
            let evaluated = self.evaluate_args(ast, &arguments.args);
            return self.call_function_value(v, &evaluated);
        }
        let evaluated = self.evaluate_args(ast, &arguments.args);
        self.extension_access = Some(ExtensionSite::Expression(access));
        let call = Some((expr_id, arguments));
        let r = self.call_extension(recv, fid, &evaluated, receiver, call, span);
        self.extension_access = None;
        r
    }

    /// The receiver `x` of `E(x)`: a `dynamic` one gets the implicit cast to the
    /// `on` type of the extension.
    fn lower_extension_receiver(&mut self, ast: &ast::Ast, x: ExprId) -> Operand {
        let v = self.lower_expr(ast, x);
        self.implicit_argument_cast(x, &v);
        v
    }

    /// An SDK method on a receiver that is not a user class (or without a
    /// useful element): the member through the dynamic class of the receiver, by
    /// selector. Written type arguments (`d.m<int>(…)`) go into the tuple of the
    /// call by selector (the generic method, or the `Invocation.typeArguments`
    /// of a `noSuchMethod`).
    pub(super) fn method_by_selector(
        &mut self,
        ast: &ast::Ast,
        m_name: &str,
        recv_op: Operand,
        arguments: &ast::Arguments,
    ) -> Operand {
        let ev = self.evaluate_args(ast, &arguments.args);
        self.method_by_selector_evaluated(m_name, recv_op, arguments, &ev)
    }

    /// [`Self::method_by_selector`] with the arguments already evaluated.
    fn method_by_selector_evaluated(
        &mut self,
        m_name: &str,
        recv_op: Operand,
        arguments: &ast::Arguments,
        ev: &[super::members::Evaluated],
    ) -> Operand {
        if !arguments.type_args.is_empty() {
            let args = self.type_argument_recipes(&arguments.type_args);
            let tuple = self.recipe_rti(&super::rti::Recipe {
                text: format!("L<{}>", args.text),
                variables: args.variables,
            });
            let lib = self.ctx.program.unit(self.unit_id).library;
            let s = super::sdk_source::selector_string(
                self.ctx,
                super::sdk_source::AccessKind::Call,
                m_name,
                lib,
            );
            return self.call_by_selector_with_tuple(recv_op, s, ev, tuple);
        }
        self.call_by_name(recv_op, super::sdk_source::AccessKind::Call, m_name, ev)
    }

    /// `target.m(args)` when `m` is not a static member of the type of the target: the
    /// member through the dynamic class (a receiver without a useful type), `f.call(…)`, or
    /// the SDK member through the selector.
    fn call_without_member(
        &mut self,
        inner_target: &ExprId,
        m_name: &str,
        recv_op: Operand,
        arguments: &ast::Arguments,
        evaluated: &[super::members::Evaluated],
    ) -> Operand {
        // `f.call(…)` on a function value.
        if m_name == "call" && self.is_function_value(*inner_target) {
            let ty = self.ctx.get_type(self.unit_id, *inner_target);
            if ty.map(|t| self.bound_of(t)) == Some(self.ctx.core.dynamic_) {
                return self.call_member_named_call(recv_op, arguments, evaluated);
            }
            return self.call_function_value(recv_op, evaluated);
        }
        self.method_by_selector_evaluated(m_name, recv_op, arguments, evaluated)
    }

    /// `name(args)` for `this.name(args)`, a member that only the object has
    /// (`Resolved::Dynamic`): in an extension on a function, a record or `dynamic`.
    fn call_member_of_this(
        &mut self,
        ast: &ast::Ast,
        this: Operand,
        name: dartforge_intern::SymbolId,
        arguments: &ast::Arguments,
    ) -> Operand {
        let name = self.ctx.symbol_name(name).to_string();
        let evaluated = self.evaluate_args(ast, &arguments.args);
        let dynamic = self.dynamic_this();
        let object = this.clone();
        let mut member = |s: &mut Self| {
            let object = object.clone();
            match name.as_str() {
                "call" if dynamic => s.call_member_named_call(object, arguments, &evaluated),
                "call" => s.call_function_value(object, &evaluated),
                _ => s.method_by_selector_evaluated(&name, object, arguments, &evaluated),
            }
        };
        let field = dartforge_frontend::ast::record_position(&name).is_some()
            || !self.shapes_with_field(&name).is_empty();
        if field {
            return self.call_record_field(this, &name, &evaluated, &mut member);
        }
        member(self)
    }

    /// `d.call(…)` with `d` dynamic: a closure is called; any other object is asked
    /// for its member `call`, which may be a field or a getter whose value is called.
    /// `d(…)` is not this: only a method `call` makes an object callable
    /// (`dartforge_closure_entry`).
    fn call_member_named_call(
        &mut self,
        recv_op: Operand,
        arguments: &ast::Arguments,
        evaluated: &[super::members::Evaluated],
    ) -> Operand {
        let recv = self.coerce(recv_op, Type::Ref);
        let class = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_value_class".to_string(),
                args: vec![(recv.clone(), Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let closure = Constant::Int(i64::from(dartforge_runtime::layout::cid::CLOSURE));
        let is_closure = self.emit(
            Instruction::ICmp(ICmpOp::Eq, class, Operand::Constant(closure)),
            Type::I1,
        );
        let (b_closure, b_object, join) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(Terminator::CondBranch {
            cond: is_closure,
            then_block: b_closure,
            else_block: b_object,
        });
        let mut incoming = Vec::new();
        for block in [b_closure, b_object] {
            self.set_block(block);
            let r = if block == b_closure {
                self.call_function_value(recv.clone(), evaluated)
            } else {
                self.method_by_selector_evaluated("call", recv.clone(), arguments, evaluated)
            };
            if !self.is_terminated() {
                let r = self.coerce(r, Type::Ref);
                incoming.push((self.current_block, r));
                self.terminate(Terminator::Branch(join));
            }
        }
        self.set_block(join);
        self.emit(
            Instruction::Phi {
                incoming,
                ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// `prefix.name` with `prefix` from an `import … as prefix`: the element.
    /// `target` is the prefix of an `import … deferred as`.
    fn deferred_prefix(&self, ast: &ast::Ast, target: ExprId) -> bool {
        let ExprKind::Identifier(p) = &ast.expr(target).kind else {
            return false;
        };
        if !matches!(
            self.ctx.get_resolved(self.unit_id, target),
            Some(Resolved::Prefix(_)) | None
        ) || self.lookup_local(p.sym).is_some()
        {
            return false;
        }
        let lib = self.ctx.program.unit(self.unit_id).library;
        self.ctx
            .program
            .library(lib)
            .imports
            .iter()
            .any(|i| i.deferred && i.prefix == Some(p.sym))
    }

    /// The name under which the class keeps the constructor written `C.name`:
    /// `C.new` is the unnamed one.
    pub(super) fn constructor_key(
        &self,
        name: dartforge_intern::SymbolId,
    ) -> dartforge_intern::SymbolId {
        if self.ctx.symbol_name(name) == "new" {
            return self.ctx.interner.lookup("").unwrap_or(name);
        }
        name
    }

    /// The class and the constructor key that `.id` names, when `id` is not a
    /// static member of the declaration of its context.
    pub(super) fn shorthand_constructor(
        &self,
        ast: &ast::Ast,
        e: ExprId,
    ) -> Option<(
        dartforge_elements::model::ClassId,
        dartforge_intern::SymbolId,
    )> {
        let ExprKind::DotShorthand { name, .. } = &ast.expr(e).kind else {
            return None;
        };
        match self.ctx.get_resolved(self.unit_id, e)? {
            Resolved::Element(dartforge_elements::model::Element::Class(c)) => {
                Some((*c, self.constructor_key(name.sym)))
            }
            _ => None,
        }
    }

    /// The class whose static members `target.x` reaches: the class
    /// literal `C` (or `p.C`), or an alias `typedef A = C<…>` (specification
    /// §15 "Type Aliases": `A.x` is the static member `x` of `C`; the type
    /// arguments of the alias do not count for static members).
    pub fn static_target_class(
        &self,
        target: ExprId,
    ) -> Option<dartforge_elements::model::ClassId> {
        use dartforge_elements::model::Element;
        // `.new` has the class of its constructor, but it is a function (3.10).
        let ast = &self.ctx.program.unit(self.unit_id).ast;
        if matches!(ast.expr(target).kind, ExprKind::DotShorthand { .. }) {
            return None;
        }
        match self.ctx.get_resolved(self.unit_id, target)? {
            Resolved::Element(Element::Class(c)) => Some(*c),
            Resolved::Element(Element::Typedef(td)) => {
                let data = self.ctx.outline.typedefs.get(td.0 as usize)?;
                match self.ctx.table.get(data.target_type) {
                    dartforge_types::table::Type::Interface { class, .. }
                    | dartforge_types::table::Type::ExtensionType { decl: class, .. } => {
                        Some(*class)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub fn prefixed_element(
        &self,
        ast: &ast::Ast,
        target: ExprId,
        name: dartforge_intern::SymbolId,
    ) -> Option<dartforge_elements::model::Element> {
        let ExprKind::Identifier(p) = &ast.expr(target).kind else {
            return None;
        };
        match self.ctx.get_resolved(self.unit_id, target) {
            Some(Resolved::Prefix(_)) | None => {}
            _ => return None,
        }
        if self.lookup_local(p.sym).is_some() {
            return None;
        }
        let lib = self.ctx.program.unit(self.unit_id).library;
        let b = self.ctx.program.lookup_prefixed(lib, p.sym, name)?;
        b.getter.or(b.setter)
    }
}

#[cfg(test)]
mod static_function_value_tests {
    use crate::hir::Instruction;

    #[test]
    fn static_fields_getters_and_generic_named_calls_lower_in_evaluation_order() {
        std::thread::Builder::new().stack_size(64 << 20).spawn(|| {
            let directory = tempfile::tempdir().unwrap();
            let entry = directory.path().join("main.dart");
            std::fs::write(&entry, include_str!("../../../../corpus/native/144_static_function_values.dart")).unwrap();
            let sdk = crate::sdk_module::load_native_sdk(crate::sdk_tests()).unwrap();
            let mut interner = dartforge_intern::Interner::new();
            let program = dartforge_elements::load::load(&entry, &sdk, None, &mut interner).unwrap();
            let mut table = dartforge_types::TypeTable::new();
            let core = dartforge_types::CoreTypes::init(&mut table, &program, &interner);
            let (mut outline, _) = dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
            let libraries: Vec<_> = program.libraries.iter().enumerate().filter(|(_, l)| !l.is_sdk).map(|(i, _)| dartforge_elements::model::LibraryId(i as u32)).collect();
            let (bodies, diagnostics) = dartforge_types::infer_library_bodies_with_locals(&program, &interner, &mut table, &core, &mut outline, &libraries);
            assert!(!diagnostics.iter().any(|d| d.severity == dartforge_diagnostics::Severity::Error), "{diagnostics:?}");
            let library = program.functions.iter().find(|f| interner.resolve(f.name) == "main").unwrap().library;
            let context = crate::context::Context::new(&program, &interner, &table, &core, &outline, &bodies).with_source_sdk().only_the_library(library);
            let module = crate::lower::lower_program(&context);
            assert!(module.errors.is_empty(), "{:?}", module.errors);
            let main = module.functions.iter().find(|f| f.name == "main").unwrap();
            let instructions: Vec<_> = main.blocks.iter().flat_map(|b| &b.instructions).collect();
            let positions: Vec<_> = instructions.iter().enumerate().filter_map(|(i, (_, instruction, _))| match instruction {
                Instruction::CallStatic { symbol, .. } if symbol.ends_with("..argument") => Some(i),
                _ => None,
            }).collect();
            assert_eq!(positions.len(), 3, "{main:?}");
            let accessor = module.functions.iter().find(|f| f.symbol.ends_with("ErrorWidget.builder")).unwrap();
            assert!(accessor.blocks.iter().flat_map(|b| &b.instructions).any(|(_, i, _)| matches!(i, Instruction::LoadGlobal { symbol, .. } if symbol.ends_with("ErrorWidget.builder"))));
            assert!(instructions[..positions[0]].iter().any(|(_, i, _)| matches!(i, Instruction::CallStatic { symbol, args, .. } if symbol == &accessor.symbol && args.is_empty())), "field must be captured before argument changes it: {main:?}");
            for (name, end) in [("getter", positions[1]), ("top", positions[2])] {
                let getter = module.functions.iter().find(|f| f.name == name).unwrap();
                assert!(instructions[..end].iter().any(|(_, i, _)| matches!(i, Instruction::CallStatic { symbol, args, .. } if symbol == &getter.symbol && args.is_empty())), "getter {name} must run before argument effects: {main:?}");
            }
        }).unwrap().join().unwrap();
    }
}
