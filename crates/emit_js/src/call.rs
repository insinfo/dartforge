//! Calls, arguments, type-argument inference and closures.

use crate::body::{AsyncKind, FnEmitter};
use crate::ctx::MemberKind;
use crate::expr::{ExtensionAccess, ExtensionSite, Guard, IdentTarget};
use crate::filter::Callable;
use crate::js::{self, Js, P_ASSIGN, P_COMMA, P_PRIMARY};
use crate::ty::{ParameterTypes, Ty, TyParam};
use dartforge_elements::js_interop::{IS_JS_ANY, is_a_helper};
use dartforge_elements::model::{ClassId, ClassKind, Element, FunctionElementId, FunctionKind};
use dartforge_frontend::ast::{self, ExprId, ExprKind};
use dartforge_types::resolved::{MemberRef, Resolved};
use rustc_hash::FxHashMap as HashMap;

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// `f(args)`, `a.m(args)`, `C.named(args)`, `p.f(args)`…
    pub fn emit_call(
        &mut self,
        node: ExprId,
        target: ExprId,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Js, Ty, Vec<Guard>) {
        if let Some(r) = self.emit_call_through_getters(node, target, arguments, expected) {
            return r;
        }
        if let Some(extension) = self.implicit_call_extension(node, target) {
            let outer = self.before_read.take();
            let (value, ty, guards) = self.emit_called_value(target, arguments);
            self.forced_ext
                .get_or_insert(ExtensionAccess(extension, ExtensionSite::Expression(node)));
            let (js, ty) =
                self.emit_method_call(&value, &ty, "call", arguments, expected, false, None);
            return (self.after_arguments(js, outer), ty, guards);
        }
        if let Some((owner, member)) = self.ext_type_implicit_call(target) {
            let outer = self.before_read.take();
            let (value, _, guards) = self.emit_called_value(target, arguments);
            let (js, ty) = self.ext_type_call(
                &value,
                Some(target),
                owner,
                member,
                None,
                arguments,
                expected,
            );
            return (self.after_arguments(js, outer), ty, guards);
        }
        let t = self.expr(target);
        match &t.kind {
            // `.name(args)` / `.new(args)` / `const .name(args)` (3.10): the
            // call of `D.name` — a static method or a constructor, with the
            // type arguments inferred from the context of the call.
            ExprKind::DotShorthand { name, const_ } => {
                let n = self.name(name.sym).to_string();
                let span = t.span;
                let Some(d) = self.shorthand_class(target, expected) else {
                    return (Js::prim("null"), Ty::Dynamic, vec![]);
                };
                let saved = self.in_const;
                self.in_const |= *const_;
                let r = self.static_call_on_class(d, &n, arguments, expected);
                self.in_const = saved;
                match r {
                    Some((js, ty)) => (js, ty, vec![]),
                    None => {
                        let msg = format!(
                            "'{}' has no static member or constructor '{n}' for the dot shorthand",
                            self.ctx.class_name(d)
                        );
                        self.language_error(span, msg);
                        (Js::prim("null"), Ty::Dynamic, vec![])
                    }
                }
            }
            ExprKind::Property {
                target: recv,
                name,
                null_aware,
            } => {
                let receiver_expr = *recv;
                let n = self.name(name.sym).to_string();
                if let Some((owner, member)) = self.ext_type_member(target) {
                    let (rjs, _, mut guards) = self.emit_target(*recv);
                    let r = if *null_aware {
                        let tmp = self.temp();
                        guards.push(Guard {
                            temp: tmp.clone(),
                            init: rjs.code,
                        });
                        Js::prim(tmp)
                    } else {
                        rjs
                    };
                    let (js, ty) = self.ext_type_call(
                        &r,
                        Some(*recv),
                        owner,
                        member,
                        Some(target),
                        arguments,
                        expected,
                    );
                    let ty = if *null_aware {
                        ty.with_nullable(true)
                    } else {
                        ty
                    };
                    return (js, ty, guards);
                }
                if let Some(r) = self.try_static_call(*recv, &n, arguments, expected) {
                    return (r.0, r.1, vec![]);
                }
                if let ExprKind::Super = self.expr(*recv).kind {
                    let sup_ty = self.super_ty_for(&n, false, Some(target));
                    // A field stored on the instance (no accessors): its value
                    // is `this`'s, called (`super._f(x)`).
                    let (receiver, is_super) = if self.super_field_storage(&n) {
                        ("this".to_string(), false)
                    } else {
                        ("super".to_string(), true)
                    };
                    let (js, ty) = self.emit_method_call(
                        &Js::prim(receiver),
                        &sup_ty,
                        &n,
                        arguments,
                        expected,
                        is_super,
                        Some(target),
                    );
                    return (js, ty, vec![]);
                }
                let (rjs, rty, mut guards) = self.emit_target(*recv);
                let (recv, recv_ty) = if *null_aware {
                    let tmp = self.temp();
                    guards.push(Guard {
                        temp: tmp.clone(),
                        init: rjs.code,
                    });
                    (Js::prim(tmp), rty.non_null())
                } else {
                    (rjs, rty)
                };
                let (js, ty) = self.emit_method_call(
                    &recv,
                    &recv_ty,
                    &n,
                    arguments,
                    expected,
                    false,
                    Some(target),
                );
                let js = self.contravariant_read_check(
                    js,
                    Some(node),
                    Some(receiver_expr),
                    &recv_ty,
                    &n,
                    &ty,
                    false,
                );
                let ty = if *null_aware {
                    ty.with_nullable(true)
                } else {
                    ty
                };
                (js, ty, guards)
            }
            ExprKind::Identifier(id) => {
                let n = self.name(id.sym).to_string();
                if self.ctx.type_check.is_some() {
                    self.check_target(target, &self.resolve_ident(id.sym));
                }
                // Instance member of an extension type through the implicit `this`.
                if let Some((owner, member)) = self.ext_type_member(target) {
                    let (js, ty) = self.ext_type_call(
                        &Js::prim("$this"),
                        None,
                        owner,
                        member,
                        Some(target),
                        arguments,
                        expected,
                    );
                    return (js, ty, vec![]);
                }
                match self.ident_target(id.sym, target) {
                    IdentTarget::Local(js, ty) => {
                        // A `late` local is read as everywhere else: its
                        // initializer runs on the first read, and one without
                        // a value throws (`LateError`).
                        let late = self
                            .lookup_local(id.sym)
                            .is_some_and(|l| l.lazy_init.is_some() || l.late_check);
                        let callee = if late {
                            self.emit_expr(target, None).0
                        } else {
                            self.check_promoted_read(target, Js::prim(js))
                        };
                        if let Some(js) = self.known_function_call(target, &callee, &ty, arguments)
                        {
                            return (js, Ty::Dynamic, vec![]);
                        }
                        let ty = self.called_ty(target, ty);
                        let (r, rt) = self.emit_fn_value_call(&callee, &ty, arguments, expected);
                        (r, rt, vec![])
                    }
                    IdentTarget::ThisMember(_) => {
                        let this_ty = self
                            .class
                            .map(|c| self.ctx.this_ty(c))
                            .unwrap_or(Ty::Dynamic);
                        self.implicit_this_call = Some(target);
                        let (js, ty) = self.emit_method_call(
                            &Js::prim("this"),
                            &this_ty,
                            &n,
                            arguments,
                            expected,
                            false,
                            None,
                        );
                        (js, ty, vec![])
                    }
                    IdentTarget::Static(c, mk) => {
                        let (js, ty) = self.emit_static_call(c, &n, mk, arguments, expected);
                        (js, ty, vec![])
                    }
                    IdentTarget::Element(el) => {
                        let (js, ty) = self.emit_element_call(el, arguments, expected);
                        (js, ty, vec![])
                    }
                    IdentTarget::ExtThisMember(_) => {
                        let t = self.extension_this.clone().unwrap_or(Ty::Dynamic);
                        let (js, ty) = self.emit_method_call(
                            &Js::prim("$this"),
                            &t,
                            &n,
                            arguments,
                            expected,
                            false,
                            Some(target),
                        );
                        let js =
                            self.contravariant_read_check(js, Some(node), None, &t, &n, &ty, false);
                        (js, ty, vec![])
                    }
                    IdentTarget::ThisExt => {
                        let t = self
                            .class
                            .map(|c| self.ctx.this_ty(c))
                            .unwrap_or(Ty::Dynamic);
                        let (js, ty) = self.emit_method_call(
                            &Js::prim("this"),
                            &t,
                            &n,
                            arguments,
                            expected,
                            false,
                            Some(target),
                        );
                        (js, ty, vec![])
                    }
                    IdentTarget::ExtMember(ext, _) => {
                        // The extension's own member is lexical: it wins over
                        // a member of the `on` type with the same name.
                        let t = self.extension_this.clone().unwrap_or(Ty::Dynamic);
                        self.forced_ext = Some(ExtensionAccess(ext, ExtensionSite::Lexical));
                        let (js, ty) = self.emit_method_call(
                            &Js::prim("$this"),
                            &t,
                            &n,
                            arguments,
                            expected,
                            false,
                            None,
                        );
                        (js, ty, vec![])
                    }
                    IdentTarget::ExtStatic(ext, _) => {
                        let (js, ty) = self
                            .static_extension_call(ext, &n, arguments, expected)
                            .unwrap_or((Js::prim("null"), Ty::Dynamic));
                        (js, ty, vec![])
                    }
                    IdentTarget::ExtField(ext, v) => {
                        let ty = self.ctx.var_ty(v);
                        let f = Js::prim(self.extension_field_ref(ext, v));
                        let (r, rt) = self.emit_fn_value_call(&f, &ty, arguments, expected);
                        (r, rt, vec![])
                    }
                    IdentTarget::TypeParam(_) | IdentTarget::Prefix(_) | IdentTarget::Unknown => {
                        let (args, _, _) = self.emit_args_plain(arguments);
                        (
                            Js::prim(format!(
                                "dart.dcall({}, [{}])",
                                js::ident(&n),
                                args.join(", ")
                            )),
                            Ty::Dynamic,
                            vec![],
                        )
                    }
                }
            }
            // `super(x)`: the `call` of the superclass.
            ExprKind::Super => {
                let sup_ty = self.super_ty_for("call", false, None);
                let receiver = Js::prim("super");
                let (js, ty) = self
                    .emit_method_call(&receiver, &sup_ty, "call", arguments, expected, true, None);
                (js, ty, vec![])
            }
            // `a?[0](x)`, `a?.f(x)(y)`, `a?.f!(x)`: the call is a selector of
            // the chain, which skips it (and its arguments) when `a` is null.
            _ if crate::expr::null_shorted(self.ast(), target) => {
                let (fjs, fty, guards) = self.emit_target(target);
                let fty = self.called_ty(target, fty.non_null());
                let (r, rt) = self.emit_fn_value_call(&fjs, &fty, arguments, expected);
                (r, rt, guards)
            }
            _ => {
                let (mut fjs, fty) = self.emit_expr(target, None);
                // `(o.f)(x)` calls the value of the getter, not a method of `o`.
                // The parentheses alone do not separate the two in JavaScript.
                // In development only a member of JavaScript is separated: the
                // DDC writes the one of a Dart object as `o.f(x)`.
                let (mut inner, mut code) = (target, fjs.code.as_str());
                while let ExprKind::Parenthesized(i) = self.expr(inner).kind
                    && let Some(c) = code.strip_prefix('(').and_then(|c| c.strip_suffix(')'))
                {
                    (inner, code) = (i, c);
                }
                if matches!(self.expr(inner).kind, ExprKind::Property { .. })
                    && inner != target
                    && (!self.ctx.development() || self.reads_javascript(inner))
                {
                    let read = Js::prim(code.to_string());
                    fjs = self.without_receiver(read);
                }
                let fty = self.called_ty(target, fty);
                let (r, rt) = self.emit_fn_value_call(&fjs, &fty, arguments, expected);
                (r, rt, vec![])
            }
        }
    }

    /// Whether the read `e` is of an external member of JavaScript.
    fn reads_javascript(&self, e: ExprId) -> bool {
        let of_function = |f: FunctionElementId| {
            self.ctx.is_js_member(f)
                || (self.ctx.program.function(f).variable).is_some_and(|v| self.ctx.is_js_var(v))
        };
        match self.common_resolution(e) {
            Some(Resolved::Member { member, .. }) => match *member {
                MemberRef::Function(f) => of_function(f),
                MemberRef::Variable(v) => self.ctx.is_js_var(v),
            },
            Some(Resolved::ExtensionMember { member, .. }) => of_function(*member),
            Some(Resolved::Element(Element::Function(f))) => of_function(*f),
            Some(Resolved::Element(Element::Variable(v))) => self.ctx.is_js_var(*v),
            _ => false,
        }
    }

    /// The function that a member of JavaScript holds, to be called without the
    /// object it was read from, as in dart2js and in the DDC. The checks of the
    /// value, where there are any, already separate the two.
    pub(crate) fn without_receiver(&self, read: Js) -> Js {
        if !read.code.ends_with(')') && !crate::expr::is_simple(&read.code) {
            Js::prim(format!("(0, {})", read.code))
        } else {
            read
        }
    }

    /// Production: `f`, a function value about to be called. Read from a member
    /// of a Dart object, a list or a library it must not get that object as
    /// `this` where it may be a plain function of JavaScript, as in dart2js.
    pub(crate) fn called_value(&self, f: Js) -> Js {
        if self.ctx.javascript_functions
            && self.ctx.production()
            && f.prec == P_PRIMARY
            && js::is_member_reference(&f.code)
        {
            Js::prim(format!("(0, {})", f.code))
        } else {
            f
        }
    }

    /// `f(args)` of the local `target`, `f` in JavaScript, whose type is `Function` and
    /// whose last value has the function type `ty`. The call is a dynamic one: it checks
    /// how many arguments there are and their types, a generic function takes the bounds
    /// as type arguments, and the result is `dynamic`. It is written as a plain call
    /// where the arguments fit `ty` and every value of the local has that type.
    fn known_function_call(
        &mut self,
        target: ExprId,
        f: &Js,
        ty: &Ty,
        arguments: &ast::Arguments,
    ) -> Option<Js> {
        let Ty::Fn {
            type_params,
            pos,
            opt,
            named,
            nullable: false,
            ..
        } = ty
        else {
            return None;
        };
        let count = arguments.args.len();
        if !type_params.is_empty()
            || !arguments.type_args.is_empty()
            || !(pos.len()..=pos.len() + opt.len()).contains(&count)
            || named.iter().any(|(_, _, required)| *required)
            || !self.is_called_dynamically(target)
        {
            return None;
        }
        let mut parameters = (arguments.args.iter()).zip(pos.iter().chain(opt.iter()));
        let fits = parameters.all(|(a, p)| {
            a.name.is_none()
                && (self.common_type(a.value)).is_some_and(|t| self.ctx.proves_subtype(&t, p))
        });
        if !fits || !self.always_has_type(target, ty) {
            return None;
        }
        let (args, _, _) = self.emit_args_plain(arguments);
        Some(Js::prim(format!(
            "{}({})",
            f.at(P_PRIMARY),
            args.join(", ")
        )))
    }

    /// Every value of the local that `e` reads is a function of the type `ty`, the one
    /// of a value that it was given, or `null`, which `e` is not: a branch, a loop or a
    /// function may have given it another.
    fn always_has_type(&self, e: ExprId, ty: &Ty) -> bool {
        let ExprKind::Identifier(name) = &self.expr(e).kind else {
            return false;
        };
        if !(self.lookup_local(name.sym)).is_some_and(|l| l.starts_null) {
            return false;
        }
        let facts = self.ctx.unit_facts(self.unit);
        let Some(mut values) = facts.values_given(self.ast(), name.sym, self.expr(e).span.start)
        else {
            return false;
        };
        values.retain(|&v| !matches!(self.expr(v).kind, ExprKind::Null));
        let typed = |&v: &ExprId| self.value_type(v).as_ref() == Some(ty);
        values.len() == 1 || values.iter().all(typed)
    }

    /// The function type that a value of type `ty`, which is not null, has: `ty` or the
    /// bound of the type variable. The `call` of that value is the value itself.
    pub(crate) fn function_of(&self, ty: &Ty) -> Option<Ty> {
        let bound = self.ctx.resolve_param_bound(ty);
        matches!(bound, Ty::Fn { .. }).then(|| bound.non_null())
    }

    /// Call of a function value.
    pub fn emit_fn_value_call(
        &mut self,
        f: &Js,
        fty: &Ty,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Js, Ty) {
        self.emit_fn_value_call_on(f, fty, arguments, expected, false)
    }

    /// [`Self::emit_fn_value_call`]; with `on_object`, `f` is the member of a
    /// JavaScript object, which is called on that object.
    fn emit_fn_value_call_on(
        &mut self,
        f: &Js,
        fty: &Ty,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
        on_object: bool,
    ) -> (Js, Ty) {
        // A type variable is called as what its bound is, a function or an object.
        let bound = match fty {
            Ty::Param { .. } => self.ctx.resolve_param_bound(fty),
            _ => Ty::Dynamic,
        };
        let fty = match &bound {
            Ty::Fn {
                nullable: false, ..
            } => &bound,
            Ty::Iface {
                class,
                nullable: false,
                ..
            } if Some(*class) != self.ctx.function_
                && self
                    .ctx
                    .lookup_member(&bound, "call", false, self.lib)
                    .is_some_and(|m| matches!(m.kind, MemberKind::Method(_))) =>
            {
                &bound
            }
            _ => fty,
        };
        match fty {
            Ty::Fn {
                nullable: false, ..
            } => {
                let (args, ret, targs) = self.emit_args_for(fty, arguments, expected);
                let mut all = targs;
                all.extend(args);
                let args = all.join(", ");
                // The function is one of JavaScript, and so is what it returns.
                let from_page = on_object || f.code.starts_with("dart.global.");
                // A static or a top level of JavaScript is called without its
                // object. `o.f(await x)`: the function is the one of before the
                // `await`. In a state machine, `o.f(…)` is the call of a
                // method, which is read after it; `(0, o.f)(…)` is the call of
                // a value.
                let callee = if on_object {
                    // Before the two rules that take the object away: it may be
                    // a global (`dart.global.o.f`), and with an `await` this is
                    // the call of a method, which keeps it.
                    f.at(P_PRIMARY).into_owned()
                } else if f.code.starts_with("dart.global.") {
                    self.without_receiver(f.clone()).at(P_PRIMARY).into_owned()
                } else if self.ctx.production()
                    && args.contains("yield")
                    && !crate::expr::is_simple(&f.code)
                {
                    format!("(0, {})", f.at(P_ASSIGN))
                } else {
                    self.called_value(f.clone()).at(P_PRIMARY).into_owned()
                };
                let call = Js::prim(format!("{callee}({args})"));
                let call = match from_page {
                    true => self.from_page(call, &ret),
                    false => call,
                };
                (call, ret)
            }
            // Object with a `call` method (callable class): `o(args)` is
            // `o.call(args)`, dispatched on the receiver type like any other
            // method (the CFE inserts the `.call` and the DDC emits it directly);
            // only a value of type `Function`, `dynamic` or nullable stays in
            // `dart.dcall`.
            Ty::Iface {
                class,
                nullable: false,
                ..
            } if Some(*class) != self.ctx.function_
                && self
                    .ctx
                    .lookup_member(fty, "call", false, self.lib)
                    .is_some_and(|m| matches!(m.kind, MemberKind::Method(_))) =>
            {
                self.emit_method_call(f, fty, "call", arguments, expected, false, None)
            }
            _ => {
                let (args, named, _) = self.emit_args_plain(arguments);
                let named_js = named.map(|n| format!(", {n}")).unwrap_or_default();
                if !arguments.type_args.is_empty() {
                    let targs: Vec<String> = arguments
                        .type_args
                        .iter()
                        .map(|t| self.rti(&self.resolve_type(*t)))
                        .collect();
                    return (
                        Js::prim(format!(
                            "dart.dgcall({}, [{}], [{}]{named_js})",
                            f.code,
                            targs.join(", "),
                            args.join(", ")
                        )),
                        Ty::Dynamic,
                    );
                }
                (
                    Js::prim(format!(
                        "dart.dcall({}, [{}]{named_js})",
                        f.code,
                        args.join(", ")
                    )),
                    Ty::Dynamic,
                )
            }
        }
    }

    /// The value of `target(…)` that the `call` of an extension or of an extension
    /// type receives. An instance member of a class (`a.g(x)`, `g(x)`) is read after
    /// the arguments, with the receiver of before them, as when its value is a
    /// function; any other value is there first. In the first case
    /// [`Self::before_read`] starts here, the arguments join it where they are
    /// written ([`Self::hold_arguments`]) and [`Self::after_arguments`] ends it.
    pub(crate) fn emit_called_value(
        &mut self,
        target: ExprId,
        arguments: &ast::Arguments,
    ) -> (Js, Ty, Vec<Guard>) {
        let Some(call) = self.read_after_arguments(target, arguments) else {
            return self.emit_target(target);
        };
        // `a?.g` has the receiver in the temporary of its null check.
        self.held_access = match &self.expr(target).kind {
            ExprKind::Property {
                target: receiver,
                null_aware: false,
                ..
            } if !self.value_can_wait(*receiver, arguments) => Some((target, call)),
            _ => None,
        };
        let value = self.emit_target(target);
        self.held_access = None;
        self.before_read.get_or_insert((call, Vec::new()));
        value
    }

    /// The first argument, when `target` is an instance member of a class and one
    /// of `arguments` has to be evaluated before it is read.
    fn read_after_arguments(&self, target: ExprId, arguments: &ast::Arguments) -> Option<ExprId> {
        let first = self.evaluated_first(arguments)?;
        self.called_receiver(target)?;
        let Some(Resolved::Member {
            class,
            member,
            via_super: false,
        }) = self.common_resolution(target)
        else {
            return None;
        };
        let program = self.ctx.program;
        let static_ = match *member {
            MemberRef::Function(f) => program.function(f).static_,
            MemberRef::Variable(v) => program.variable(v).static_,
        };
        (!static_ && program.class(*class).kind != ClassKind::ExtensionType).then_some(first)
    }

    /// The first argument, when one of `arguments` has to be evaluated before what the
    /// call reads after them.
    fn evaluated_first(&self, arguments: &ast::Arguments) -> Option<ExprId> {
        let all_wait = (arguments.args.iter()).all(|a| self.value_can_wait(a.value, arguments));
        (arguments.args.first())
            .filter(|_| !all_wait)
            .map(|first| first.value)
    }

    /// `object`, which the call of `arguments` takes before them and reads after them: a
    /// temporary, unless it is the value of `written` and that one can wait. Starts
    /// [`Self::before_read`], as [`Self::emit_called_value`].
    pub(crate) fn hold_object(
        &mut self,
        object: Js,
        written: Option<ExprId>,
        arguments: &ast::Arguments,
    ) -> Js {
        let Some(call) = self.evaluated_first(arguments) else {
            return object;
        };
        if written.is_some_and(|e| self.value_can_wait(e, arguments)) {
            self.before_read = Some((call, Vec::new()));
            return object;
        }
        let t = self.temp();
        let held = format!("{t} = {}", object.at(P_ASSIGN));
        self.before_read = Some((call, vec![held]));
        Js::prim(t)
    }

    /// The value of `e`, a part of the call of `arguments`, may be taken after the
    /// other parts: none of them changes it, and nobody sees when it is taken.
    fn value_can_wait(&self, e: ExprId, arguments: &ast::Arguments) -> bool {
        match &self.expr(e).kind {
            ExprKind::Parenthesized(inner) => self.value_can_wait(*inner, arguments),
            ExprKind::Int(_)
            | ExprKind::Double(_)
            | ExprKind::Bool(_)
            | ExprKind::Null
            | ExprKind::This
            | ExprKind::CascadeTarget
            | ExprKind::FunctionExpression(_) => true,
            ExprKind::String(s) => {
                (s.parts.iter()).all(|part| matches!(part, ast::StringPart::Text(_)))
            }
            // Not a `late` variable, whose read may throw, nor one that the read
            // checks, nor a `dynamic` one, whose conversion to the type of the
            // parameter may.
            ExprKind::Identifier(name) => {
                matches!(
                    self.common_resolution(e),
                    Some(Resolved::Local(_) | Resolved::Parameter { .. })
                ) && (self.lookup_local(name.sym))
                    .is_some_and(|l| l.late.is_none() && l.lazy_init.is_none() && !l.late_check)
                    && self.common_type(e).is_some_and(|t| !t.is_dynamic())
                    && self.checked_read(e).is_none()
                    && !self.variable_may_change(e, name.sym, arguments)
            }
            _ => false,
        }
    }

    /// What [`Self::emit_called_value`] left for the call of `arguments`.
    fn take_before_read(&mut self, arguments: &ast::Arguments) -> Option<(ExprId, Vec<String>)> {
        let first = arguments.args.first()?.value;
        self.before_read.take_if(|(call, _)| *call == first)
    }

    /// Puts `args`, the texts of `arguments`, in temporaries that are assigned
    /// before the called value is read, and gives `before` back.
    fn hold_arguments<'t>(
        &mut self,
        before: Option<(ExprId, Vec<String>)>,
        args: impl Iterator<Item = &'t mut String>,
        arguments: &ast::Arguments,
    ) {
        let Some((call, mut seq)) = before else {
            return;
        };
        // The text of a positional argument also evaluates the named ones that are
        // written before it.
        let named_first = (arguments.args.iter())
            .skip_while(|a| a.name.is_none())
            .any(|a| a.name.is_none());
        let mut positional = arguments.args.iter().filter(|a| a.name.is_none());
        for text in args {
            let waits = match positional.next() {
                Some(a) => {
                    (!named_first && self.value_can_wait(a.value, arguments))
                        || self.keeps_value(a.value, text, arguments)
                }
                // The object of the named arguments.
                None => (arguments.args.iter())
                    .filter(|a| a.name.is_some())
                    .all(|a| self.value_can_wait(a.value, arguments)),
            };
            if !waits {
                let t = self.temp();
                seq.push(format!("{t} = {text}"));
                *text = t;
            }
        }
        self.before_read = Some((call, seq));
    }

    /// `js`, a call whose value is [`Self::emit_called_value`], after what runs
    /// before that value is read. `outer` is that of the call around it.
    pub(crate) fn after_arguments(&mut self, js: Js, outer: Option<(ExprId, Vec<String>)>) -> Js {
        let before = std::mem::replace(&mut self.before_read, outer);
        match before {
            Some((_, mut seq)) if !seq.is_empty() => {
                seq.push(js.into_at(P_ASSIGN));
                Js::new(seq.join(", "), P_COMMA).paren()
            }
            _ => js,
        }
    }

    /// Untyped arguments (dynamic call): (positional, named object, types).
    pub fn emit_args_plain(
        &mut self,
        arguments: &ast::Arguments,
    ) -> (Vec<String>, Option<String>, Vec<Ty>) {
        let before = self.take_before_read(arguments);
        let mut pos = Vec::new();
        let mut named = Vec::new();
        let mut tys = Vec::new();
        // Named arguments before a positional one keep the source order
        // through temporaries (as in `emit_args_infer`).
        let last_positional = arguments.args.iter().rposition(|a| a.name.is_none());
        let mut pending: Vec<String> = Vec::new();
        for (i, a) in arguments.args.iter().enumerate() {
            let (js, ty) = self.emit_expr(a.value, None);
            tys.push(ty);
            match a.name {
                Some(n) => {
                    let value = if last_positional.is_some_and(|l| i < l)
                        && !self.keeps_value(a.value, &js.code, arguments)
                    {
                        let t = self.temp();
                        pending.push(format!("{t} = {}", js.at(P_ASSIGN)));
                        t
                    } else {
                        js.into_at(P_ASSIGN)
                    };
                    named.push(format!(
                        "{}: {}",
                        js::prop_key(&self.ctx.named_key(self.name(n.sym))),
                        value
                    ))
                }
                None if pending.is_empty() => pos.push(js.into_at(P_ASSIGN)),
                None => {
                    pending.push(js.into_at(P_ASSIGN));
                    pos.push(format!("({})", pending.join(", ")));
                    pending.clear();
                }
            }
        }
        let mut named_obj = if named.is_empty() {
            None
        } else {
            Some(format!("{{{}}}", named.join(", ")))
        };
        self.hold_arguments(before, pos.iter_mut().chain(&mut named_obj), arguments);
        (pos, named_obj, tys)
    }

    /// `code`, the text of `e`, has the same value after the expressions that
    /// come later in the call of `arguments`: a literal, also the one that a
    /// constant became (`C.max`), `this`, or a variable that neither those
    /// expressions nor a function inside its own writes. An expression that
    /// became the name of a variable (`x!`, `x as T`,
    /// a constructor of an extension type) counts as one that is written.
    fn keeps_value(&self, e: ExprId, code: &str, arguments: &ast::Arguments) -> bool {
        let mut e = e;
        while let ExprKind::Parenthesized(inner) = &self.expr(e).kind {
            e = *inner;
        }
        let literal = code.starts_with(|c: char| c.is_ascii_digit())
            || matches!(code, "true" | "false" | "null");
        crate::expr::is_simple(code)
            && match &self.expr(e).kind {
                _ if literal => true,
                ExprKind::Identifier(name) => !self.variable_may_change(e, name.sym, arguments),
                ExprKind::This => true,
                _ => false,
            }
    }

    /// The variable `name`, read at `e`, a part of the call of `arguments`, is
    /// written by what comes later in the call or by a function.
    fn variable_may_change(
        &self,
        e: ExprId,
        name: dartforge_intern::SymbolId,
        arguments: &ast::Arguments,
    ) -> bool {
        let last = arguments.args.last().map_or(e, |a| a.value);
        let later = self.expr(e).span.start..self.expr(last).span.end;
        let own = self.declared_in_this_function(name);
        (self.ctx.unit_facts(self.unit)).may_change(self.ast(), name, later, own)
    }

    /// Emits arguments for a known function type; returns (JS args, substituted return type, rtis of the type arguments).
    pub fn emit_args_for(
        &mut self,
        fty: &Ty,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Vec<String>, Ty, Vec<String>) {
        let before = self.take_before_read(arguments);
        let (mut args, ret, targs) = self.emit_args_of_signature(fty, arguments, expected);
        self.hold_arguments(before, args.iter_mut(), arguments);
        (args, ret, targs)
    }

    fn emit_args_of_signature(
        &mut self,
        fty: &Ty,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Vec<String>, Ty, Vec<String>) {
        let Ty::Fn {
            type_params, ret, ..
        } = fty
        else {
            let (args, named, _) = self.emit_args_plain(arguments);
            let mut all = args;
            if let Some(n) = named {
                all.push(n);
            }
            return (all, Ty::Dynamic, vec![]);
        };
        let free: Vec<u32> = type_params.iter().map(|p| p.id).collect();
        let mut subst = HashMap::default();
        let inner = match fty {
            Ty::Fn {
                ret,
                pos,
                opt,
                named,
                nullable,
                ..
            } => Ty::Fn {
                type_params: vec![],
                ret: ret.clone(),
                pos: pos.clone(),
                opt: opt.clone(),
                named: named.clone(),
                nullable: *nullable,
            },
            t => t.clone(),
        };
        // The instantiation the common inference chose (explicit or
        // inferred, with the downward context and the closure stages of the
        // specification): the arguments are emitted against the instantiated
        // signature, and the reified type arguments are those.
        if !type_params.is_empty() {
            if let Some(inst) = self.common_instantiation(arguments, type_params.len()) {
                let map: HashMap<u32, Ty> =
                    free.iter().copied().zip(inst.iter().cloned()).collect();
                let (args, _) = self.emit_args_infer(
                    &inner.subst(&map),
                    arguments,
                    &[],
                    &mut HashMap::default(),
                    expected,
                );
                let targs = inst.iter().map(|t| self.rti(t)).collect();
                return (args, ret.subst(&map), targs);
            }
        }
        let (args, _) = self.emit_args_infer(&inner, arguments, &free, &mut subst, expected);
        if arguments.type_args.is_empty() {
            self.constrain_by_bounds(type_params, &free, &mut subst);
        }
        let mut targs = Vec::new();
        for p in type_params {
            let t = match subst.get(&p.id).cloned() {
                Some(t) => t,
                // Instantiate to bounds: the bound with the parameters solved
                // so far; one that still mentions this function's own
                // unsolved parameters is `dynamic` (the enclosing class's and
                // functions' parameters are in scope).
                None => {
                    let bound = p.bound.subst(&subst);
                    let mut params = Vec::new();
                    bound.collect_params(&mut params);
                    if params.iter().any(|id| free.contains(id))
                        || crate::own_sdk::is_top(self.ctx, &bound)
                    {
                        Ty::Dynamic
                    } else {
                        bound
                    }
                }
            };
            subst.insert(p.id, t.clone());
            targs.push(self.rti(&t));
        }
        (args, ret.subst(&subst), targs)
    }

    /// Inference using bounds (3.7, `inference-using-bounds`, in the library
    /// of the call): a parameter whose solution from the arguments does not
    /// satisfy the declared bound receives the constraints of
    /// `solution <: bound` (matched with the free parameters as unknowns), and
    /// the solution becomes the upper bound of the two. `f<X extends A<X>>(C())`,
    /// with `C <: B <: A<B>`, gives `X = B`; `Caixa<T extends Comparable<T>>(3)`
    /// gives `T = num`. It is the rule of `GenericInferrer::restringir_pelos_limites`
    /// in `types`.
    pub fn constrain_by_bounds(
        &self,
        params: &[TyParam],
        free: &[u32],
        subst: &mut HashMap<u32, Ty>,
    ) {
        let library = self.ctx.program.library(self.lib);
        if !library
            .features
            .has(dartforge_frontend::Feature::InferenceUsingBounds)
        {
            return;
        }
        for p in params {
            let Some(s) = subst.get(&p.id).cloned() else {
                continue;
            };
            if p.bound.is_dynamic()
                || s.is_dynamic()
                || self
                    .ctx
                    .object
                    .is_some_and(|o| *p.bound == Ty::iface(o).with_nullable(true))
            {
                continue;
            }
            if self.ctx.fits_with_check(&s, &p.bound.subst(subst)) {
                continue;
            }
            self.match_type(&p.bound, &s, free, subst);
        }
    }

    /// Core: emits arguments matched against the signature `fty` (without type
    /// parameters of its own), inferring the free parameters `free` into `subst`.
    pub fn emit_args_infer(
        &mut self,
        fty: &Ty,
        arguments: &ast::Arguments,
        free: &[u32],
        subst: &mut HashMap<u32, Ty>,
        expected_ret: Option<&Ty>,
    ) -> (Vec<String>, Vec<Ty>) {
        self.emit_args_with_keys(fty, arguments, free, subst, expected_ret, false)
    }

    pub(crate) fn emit_args_with_keys(
        &mut self,
        fty: &Ty,
        arguments: &ast::Arguments,
        free: &[u32],
        subst: &mut HashMap<u32, Ty>,
        expected_ret: Option<&Ty>,
        anonymous: bool,
    ) -> (Vec<String>, Vec<Ty>) {
        let (pos_p, opt_p, named_p, ret) = match fty {
            Ty::Fn {
                pos,
                opt,
                named,
                ret,
                ..
            } => (pos.clone(), opt.clone(), named.clone(), (**ret).clone()),
            _ => (vec![], vec![], vec![], Ty::Dynamic),
        };
        // Only the direct arguments of this call go through `assertInterop`.
        let interop = std::mem::replace(&mut self.interop_args, false);
        // Explicit type arguments.
        if !arguments.type_args.is_empty() {
            for (p, t) in free.iter().zip(arguments.type_args.iter()) {
                let ty = self.resolve_type(*t);
                subst.insert(*p, ty);
            }
        }
        let n = arguments.args.len();
        let mut out: Vec<Option<String>> = vec![None; n];
        let mut tys: Vec<Ty> = vec![Ty::Dynamic; n];
        let mut param_of: Vec<Option<Ty>> = vec![None; n];
        let mut pi = 0;
        for (i, a) in arguments.args.iter().enumerate() {
            match a.name {
                Some(nm) => {
                    let name = self.name(nm.sym);
                    param_of[i] = named_p
                        .iter()
                        .find(|(x, _, _)| x == name)
                        .map(|(_, t, _)| t.clone());
                }
                None => {
                    param_of[i] = if pi < pos_p.len() {
                        Some(pos_p[pi].clone())
                    } else {
                        opt_p.get(pi - pos_p.len()).cloned()
                    };
                    pi += 1;
                }
            }
        }
        let is_closure =
            |s: &Self, e: ExprId| matches!(s.expr(e).kind, ExprKind::FunctionExpression(_));
        // Phase 1: arguments that are not closures.
        for (i, a) in arguments.args.iter().enumerate() {
            if is_closure(self, a.value) {
                continue;
            }
            let is_literal = matches!(
                self.expr(a.value).kind,
                ExprKind::List { .. }
                    | ExprKind::SetOrMap { .. }
                    | ExprKind::Record { .. }
                    | ExprKind::Int(_)
                    | ExprKind::Double(_)
            );
            let expected = param_of[i].as_ref().map(|p| p.subst(subst)).and_then(|p| {
                if !mentions_any(&p, free) {
                    Some(p)
                } else if is_literal {
                    None
                } else {
                    // Still-free parameters become dynamic (only for function coercions).
                    let mut m = HashMap::default();
                    for f in free {
                        m.insert(*f, Ty::Dynamic);
                    }
                    Some(p.subst(&m))
                }
            });
            let (js, ty) = self.emit_expr(a.value, expected.as_ref());
            if let Some(p) = &param_of[i] {
                if !free.is_empty() {
                    self.match_type(p, &ty, free, subst);
                }
            }
            let js = if interop {
                self.assert_interop(js, &ty)
            } else {
                js
            };
            out[i] = Some(js.into_at(P_ASSIGN));
            tys[i] = ty;
        }
        // Phase 2: closures.
        for (i, a) in arguments.args.iter().enumerate() {
            if !is_closure(self, a.value) {
                continue;
            }
            let expected = param_of[i].as_ref().map(|p| {
                // Free parameters not bound yet become dynamic in the closure's parameter types.
                let mut m = subst.clone();
                for f in free {
                    m.entry(*f).or_insert(Ty::Dynamic);
                }
                let p2 = p.subst(subst);
                // Keep the return type with free parameters, to match it later.
                match (&p2, p.subst(&m)) {
                    (
                        Ty::Fn {
                            ret, type_params, ..
                        },
                        Ty::Fn {
                            pos,
                            opt,
                            named,
                            nullable,
                            ..
                        },
                    ) => Ty::Fn {
                        type_params: type_params.clone(),
                        ret: ret.clone(),
                        pos,
                        opt,
                        named,
                        nullable,
                    },
                    (_, other) => other,
                }
            });
            let (js, ty) = self.emit_expr(a.value, expected.as_ref());
            if let Some(p) = &param_of[i] {
                if !free.is_empty() {
                    self.match_type(p, &ty, free, subst);
                }
            }
            let js = if interop {
                self.assert_interop(js, &ty)
            } else {
                js
            };
            out[i] = Some(js.into_at(P_ASSIGN));
            tys[i] = ty;
        }
        // Expected return type (only for what is still missing).
        if let Some(e) = expected_ret {
            if !free.is_empty() {
                let mut tmp = subst.clone();
                self.match_type(&ret, e, free, &mut tmp);
                for f in free {
                    if !subst.contains_key(f) {
                        if let Some(t) = tmp.get(f) {
                            if !t.mentions_params() && !matches!(t, Ty::Dynamic) {
                                subst.insert(*f, t.clone());
                            }
                        }
                    }
                }
            }
        }
        // Build the list: positionals in order, named ones in the final object.
        // A named argument written before a positional one is evaluated into
        // a temporary ahead of that positional (`f(a(), n: b(), c())` keeps
        // the order a, b, c).
        let last_positional = arguments.args.iter().rposition(|a| a.name.is_none());
        let mut pos_js = Vec::new();
        let mut named_js = Vec::new();
        let mut pending: Vec<String> = Vec::new();
        for (i, a) in arguments.args.iter().enumerate() {
            let js = out[i].clone().unwrap_or_else(|| "null".into());
            match a.name {
                Some(nm) => {
                    let value = if last_positional.is_some_and(|l| i < l)
                        && !self.keeps_value(a.value, &js, arguments)
                    {
                        let t = self.temp();
                        pending.push(format!("{t} = {js}"));
                        t
                    } else {
                        js
                    };
                    let name = self.name(nm.sym);
                    let key = if anonymous {
                        js::legacy_literal_key(name)
                    } else {
                        js::prop_key(&self.ctx.named_key(name))
                    };
                    named_js.push(format!("{key}: {value}"))
                }
                None if pending.is_empty() => pos_js.push(js),
                None => {
                    pending.push(js);
                    pos_js.push(format!("({})", pending.join(", ")));
                    pending.clear();
                }
            }
        }
        if !named_js.is_empty() {
            // Fill omitted optional positionals between the given ones and the object? No: the
            // `opts` object is the parameter that follows the declared positionals.
            let declared_pos = pos_p.len() + opt_p.len();
            while pos_js.len() < declared_pos {
                pos_js.push("void 0".into());
            }
            pos_js.push(format!("{{{}}}", named_js.join(", ")));
        }
        self.interop_args = interop;
        (pos_js, tys)
    }

    /// Production: `s.startsWith(t)`, `endsWith`, `contains`, `indexOf` and
    /// `lastIndexOf` with a non-nullable `String` receiver and one positional
    /// non-nullable `String` argument call the JavaScript method of the same
    /// name. With a `String` pattern and no start index, the `JSString` body
    /// is that method (`startsWith` compares the prefix, `contains` and
    /// `indexOf` run `indexOf` from 0, `lastIndexOf` from the last index that
    /// fits), and its `RangeError` for a bad index cannot happen. The closed
    /// world records no selector for these calls (`dartforge_world`'s
    /// `string_search_receiver`, the same rule on the analyzer's static
    /// types). `DARTFORGE_JSPROD_STRING_SEARCH=0` keeps the calls.
    fn string_search_call(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        name: &str,
        arguments: &ast::Arguments,
    ) -> Option<(Js, Ty)> {
        if !matches!(
            name,
            "startsWith" | "endsWith" | "contains" | "indexOf" | "lastIndexOf"
        ) || !self.ctx.production()
            || !self.ctx.is_string(recv_ty)
            || !arguments.type_args.is_empty()
            || arguments.args.len() != 1
            || arguments.args[0].name.is_some()
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_STRING_SEARCH")
                .is_some_and(|v| v == "0")
        {
            return None;
        }
        let arg = arguments.args[0].value;
        if !self
            .common_type(arg)
            .is_some_and(|t| self.ctx.is_string(&t))
        {
            return None;
        }
        let (a, _) = self.emit_expr(arg, Some(&self.ctx.t_string()));
        let method = if name == "contains" { "includes" } else { name };
        let ty = if name.ends_with("With") || name == "contains" {
            self.ctx.t_bool()
        } else {
            self.ctx.t_int()
        };
        Some((
            Js::prim(format!("{}.{method}({})", recv.at(P_PRIMARY), a.code)),
            ty,
        ))
    }

    /// Gives `ty`, the type of the method that `super.m(arguments)` finds, the parameters
    /// that the common inference used, where they take more: the word `covariant` of a
    /// supertype makes a method over that one, which checks the values after all of them
    /// are evaluated. No argument is converted to the type of the implementation before.
    fn widen_super_parameters(&self, ty: &mut Ty, arguments: &ast::Arguments) {
        let Ty::Fn {
            type_params,
            pos,
            opt,
            named,
            ..
        } = ty
        else {
            return;
        };
        let mut given: HashMap<u32, Ty> = HashMap::default();
        if !type_params.is_empty() {
            let Some(types) = self.common_instantiation(arguments, type_params.len()) else {
                return;
            };
            given.extend(type_params.iter().map(|p| p.id).zip(types));
        }
        let mut positional = pos.iter_mut().chain(opt);
        for a in &arguments.args {
            let parameter = match a.name {
                Some(n) => {
                    let name = self.name(n.sym);
                    (named.iter_mut().find(|(x, _, _)| x == name)).map(|(_, t, _)| t)
                }
                None => positional.next(),
            };
            if let Some(t) = parameter
                && let Some(wider) = self.common_operand_type(a.value)
                && !self.ctx.proves_subtype(&wider, &t.subst(&given))
            {
                *t = wider;
            }
        }
    }

    /// `s.codeUnitAt(i)` on a non-nullable `String` when the body trusts index
    /// bounds (`-O4`, `dart2js:index-bounds:trust`): the JavaScript
    /// `charCodeAt`, without the range check (`NaN` out of range, as `dart2js
    /// -O4` gives). The `int` argument is a non-nullable `int` by the static
    /// type.
    fn trusted_code_unit_at(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        name: &str,
        arguments: &ast::Arguments,
    ) -> Option<(Js, Ty)> {
        if name != "codeUnitAt"
            || self.checks.index_bounds
            || !self.ctx.production()
            || !self.ctx.is_string(recv_ty)
            || !arguments.type_args.is_empty()
            || arguments.args.len() != 1
            || arguments.args[0].name.is_some()
        {
            return None;
        }
        let (a, _) = self.emit_expr(arguments.args[0].value, Some(&self.ctx.t_int()));
        Some((
            Js::prim(format!("{}.charCodeAt({})", recv.at(P_PRIMARY), a.code)),
            self.ctx.t_int(),
        ))
    }

    /// Production: `n.toDouble()` on a non-nullable number and `i.toInt()` on
    /// a non-nullable `int` are `n` itself (`JSNumber.toDouble` and
    /// `JSInt.toInt` return `this`: one JavaScript number type), without the
    /// extension method call on a number. `DARTFORGE_JSPROD_NUMBER_IDENTITY=0`
    /// keeps the call.
    fn number_identity_call(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        name: &str,
        arguments: &ast::Arguments,
    ) -> Option<(Js, Ty)> {
        let ty = match name {
            "toDouble" if self.ctx.is_num_like(recv_ty) => self.ctx.t_double(),
            "toInt" if self.ctx.is_int(recv_ty) => self.ctx.t_int(),
            _ => return None,
        };
        if !self.ctx.production()
            || recv_ty.is_nullable()
            || !arguments.args.is_empty()
            || !arguments.type_args.is_empty()
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_NUMBER_IDENTITY")
                .is_some_and(|v| v == "0")
        {
            return None;
        }
        Some((recv.clone(), ty))
    }

    /// The receiver of the member that `node`, the target of a call, names through
    /// another object than `super`: `Some(None)` is the implicit `this`.
    fn called_receiver(&self, node: ExprId) -> Option<Option<ExprId>> {
        match &self.expr(node).kind {
            ExprKind::Property { target, .. } => {
                (!matches!(self.expr(*target).kind, ExprKind::Super)).then_some(Some(*target))
            }
            ExprKind::Identifier(_) => Some(None),
            _ => None,
        }
    }

    /// Call of the instance method `recv.name(args)`.
    ///
    /// `node` is the `recv.name` access in the source, when there is one: the
    /// member is the one the common resolution recorded for it
    /// ([`Self::access_member`]).
    pub fn emit_method_call(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        name: &str,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
        is_super: bool,
        node: Option<ExprId>,
    ) -> (Js, Ty) {
        // Only the getter call this one emits reads the flag.
        let implicit_this = std::mem::take(&mut self.implicit_this_call);
        let recv_nn = recv_ty.non_null();
        // Object members with helpers.
        // A nullable receiver may be `null`: the helpers handle it.
        let user = (!recv_ty.is_nullable() && self.has_object_member(&recv_nn, name)) || is_super;
        match name {
            "toString" if !user && arguments.args.is_empty() => {
                // Production: a non-nullable `String`, number or `bool`
                // converts as an interpolation does (`interpolation_part`).
                if self.ctx.production()
                    && arguments.type_args.is_empty()
                    && (self.ctx.is_string(recv_ty)
                        || (self.ctx.str_num_patch()
                            && (self.ctx.is_num_like(recv_ty) || self.ctx.is_bool(recv_ty))))
                {
                    let (code, _) = self.interpolation_part(recv.clone(), recv_ty, true);
                    return (Js::new(code, P_ASSIGN), self.ctx.t_string());
                }
                return (
                    Js::prim(format!("dart.toString({})", recv.code)),
                    self.ctx.t_string(),
                );
            }
            "noSuchMethod"
                if !user
                    && arguments.type_args.is_empty()
                    && arguments.args.len() == 1
                    && arguments.args[0].name.is_none() =>
            {
                // Native receivers (including null) use the original invocation
                // in their error, while malformed calls need normal dispatch.
                let invocation = self.ctx.invocation_.map(Ty::iface);
                let (a, _) = self.emit_expr(arguments.args[0].value, invocation.as_ref());
                return (
                    Js::prim(format!("dart.noSuchMethod({}, {})", recv.code, a.code)),
                    Ty::Dynamic,
                );
            }
            _ => {}
        }
        if !is_super {
            self.choose_extension(node, name);
        }
        if self.forced_ext.is_some() {
            if let Some(r) = self.try_extension_call(recv, &recv_nn, name, arguments, expected) {
                return r;
            }
            self.forced_ext = None;
        }
        if !is_super && let Some(r) = self.trusted_code_unit_at(recv, recv_ty, name, arguments) {
            return r;
        }
        if !is_super && let Some(r) = self.string_search_call(recv, recv_ty, name, arguments) {
            return r;
        }
        if !is_super && let Some(r) = self.number_identity_call(recv, recv_ty, name, arguments) {
            return r;
        }
        if recv_ty.is_dynamic() {
            return self.emit_dsend(recv, name, arguments);
        }
        // Function type: `.call`.
        if name == "call"
            && let Some(function) = self.function_of(&recv_nn)
        {
            return self.emit_fn_value_call(recv, &function, arguments, expected);
        }
        match self.access_member(node, &recv_nn, name, false) {
            Some(m) => {
                let mut mty = self.ctx.member_ty(&m);
                if is_super {
                    self.widen_super_parameters(&mut mty, arguments);
                }
                // A native method, by its name in JavaScript (`Ctx::host_member`).
                let host = (!is_super && matches!(m.kind, MemberKind::Method(_)))
                    .then(|| self.ctx.host_member(&recv_nn, name, false, self.lib))
                    .flatten();
                let access = match &host {
                    Some((_, js)) => js::prop_access(js),
                    None => self.member_access(&recv_nn, name, false),
                };
                match m.kind {
                    MemberKind::Method(_) if self.ctx.is_js_member_kind(&m.kind) => {
                        // Interop: no type arguments, `assertInterop` on functions,
                        // `jsInteropNullCheck` on a non-nullable return.
                        let saved = self.interop_args;
                        self.interop_args = true;
                        let (args, ret, _) = self.emit_args_for(&mty, arguments, expected);
                        self.interop_args = saved;
                        (
                            self.js_null_check(
                                Js::prim(format!(
                                    "{}{access}({})",
                                    recv.at(P_PRIMARY),
                                    args.join(", ")
                                )),
                                &m.kind,
                                &ret,
                            ),
                            ret,
                        )
                    }
                    MemberKind::Method(_) => {
                        let fresh = if !is_super && name == "add" {
                            self.fresh_append_fact(node, recv_ty, arguments)
                        } else {
                            None
                        };
                        // `list.add(v)` on a proven array (`crate::proven_array`):
                        // `void list.push(v)` (`add` returns nothing; `push`
                        // returns the length), the argument checked as for the
                        // call. With parameter checks on, the element type must
                        // be the array's: through a receiver with wider type
                        // arguments the call keeps `JSArray.add`, which checks
                        // the element (JS311).
                        let push = fresh.is_none()
                            && !is_super
                            && name == "add"
                            && arguments.args.len() == 1
                            && arguments.args[0].name.is_none()
                            && arguments.type_args.is_empty()
                            && node.is_some_and(|n| match self.expr(n).kind {
                                ExprKind::Property { target, .. } => {
                                    if self.checks.parameters {
                                        self.proven_array_exact(target)
                                    } else {
                                        self.proven_array(target).is_some()
                                    }
                                }
                                _ => false,
                            });
                        let (args, ret, targs) = self.emit_args_for(&mty, arguments, expected);
                        if push && args.len() == 1 && targs.is_empty() {
                            return (
                                Js::prim(format!(
                                    "(void {}.push({}))",
                                    recv.at(P_PRIMARY),
                                    args[0]
                                )),
                                ret,
                            );
                        }
                        if let Some(fact) = fresh.filter(|_| args.len() == 1 && targs.is_empty()) {
                            let helper = crate::fresh_list_append::helper_name(self.ctx);
                            let list = self.temp();
                            if fact.closed_window {
                                let callee = self.temp();
                                return (
                                    Js::prim(format!(
                                        "({list} = {}, {callee} = {list}{access}, {helper}.appendClosed({}, {list}, {callee}, {}))",
                                        recv.at(P_PRIMARY),
                                        fact.token,
                                        args[0]
                                    )),
                                    ret,
                                );
                            }
                            let before = self.temp();
                            let callee = self.temp();
                            return (
                                Js::prim(format!(
                                    "({list} = {}, {before} = {helper}.ready({}, {list}), {callee} = {list}{access}, {helper}.append({}, {list}, {callee}, {before}, {}))",
                                    recv.at(P_PRIMARY),
                                    fact.token,
                                    fact.token,
                                    args[0]
                                )),
                                ret,
                            );
                        }
                        let mut all = targs;
                        all.extend(args);
                        if is_super {
                            return (Js::prim(self.super_call(&access, &all)), ret);
                        }
                        if all.is_empty()
                            && let Some(js) = self.empty_call(recv, recv_ty, &m)
                        {
                            return (js, ret);
                        }
                        let arguments = all.join(", ");
                        if let Some((f, _)) = host {
                            let call = format!("{}{access}({arguments})", recv.at(P_PRIMARY));
                            let value = crate::own_sdk::native_value(self.ctx, f, call);
                            return (Js::prim(value), ret);
                        }
                        let recv = self.native_callee(recv, &recv_nn, name, &access);
                        (
                            Js::prim(format!("{}{access}({arguments})", recv.at(P_PRIMARY))),
                            ret,
                        )
                    }
                    _ => {
                        // Getter/field returning a function. On an instance
                        // (`a.m(arg)`, `m(arg)` with implicit `this`, also the
                        // one of an extension) the VM evaluates the arguments
                        // before reading the member;
                        // `super`, statics and top-level getters read it first.
                        let explicit = !is_super
                            && (implicit_this.is_some()
                                || node.is_some_and(|n| match &self.expr(n).kind {
                                    ExprKind::Property { target, .. } => {
                                        !matches!(self.expr(*target).kind, ExprKind::Super)
                                    }
                                    // Only a member of the extended type comes here
                                    // with its name alone: a static getter, one of a
                                    // library and one of the extension do not.
                                    kind => matches!(kind, ExprKind::Identifier(_)),
                                }));
                        // A promoted private field (`if (_a is B) _a(x)`): the
                        // type the common inference gave the read.
                        let read = implicit_this.or(node);
                        let mut promoted = false;
                        let mty = match read.and_then(|n| self.common_type(n)) {
                            Some(t)
                                if !t.is_dynamic()
                                    && t != mty
                                    && self.ctx.fits_with_check(&t, &mty) =>
                            {
                                promoted = true;
                                t
                            }
                            _ => mty,
                        };
                        // `T get f` is called as what its promotion or its bound is.
                        let member = mty;
                        let bound;
                        let mty = if matches!(member, Ty::Param { .. }) {
                            let seen = match read {
                                Some(n) => self.receiver_ty(n, member.clone()),
                                None => member.clone(),
                            };
                            promoted |= seen != member;
                            bound = self.ctx.resolve_param_bound(&seen);
                            &bound
                        } else {
                            &member
                        };
                        let dynamic_call = mty.is_dynamic()
                            || matches!(mty, Ty::Iface { class, .. } if Some(*class) == self.ctx.function_);
                        let typed_call = matches!(
                            mty,
                            Ty::Fn {
                                nullable: false,
                                ..
                            }
                        );
                        // A getter that a JavaScript object has is called on it
                        // (`o.m(x)`), so the function sees `o` as `this`, as in
                        // dart2js and the DDC. Type arguments do not exist there.
                        let on_receiver = explicit
                            && dynamic_call
                            && self.ctx.is_js_member_kind(&m.kind)
                            && arguments.args.iter().all(|a| a.name.is_none());
                        if on_receiver && arguments.args.is_empty() {
                            let call = format!("{}{access}()", recv.at(P_PRIMARY));
                            return (Js::prim(call), Ty::Dynamic);
                        }
                        // An object of a class with a `call` method: the text
                        // that reads the method, and its type.
                        let callable = match mty {
                            Ty::Iface {
                                class,
                                nullable: false,
                                ..
                            } if Some(*class) != self.ctx.function_ => self
                                .ctx
                                .lookup_member(mty, "call", false, self.lib)
                                .filter(|m| {
                                    matches!(m.kind, MemberKind::Method(_))
                                        && !self.ctx.is_js_member_kind(&m.kind)
                                })
                                .map(|m| {
                                    let access = self.member_access(mty, "call", false);
                                    (access, self.ctx.member_ty(&m))
                                }),
                            _ => None,
                        };
                        // In development a function of JavaScript that a member
                        // of type `Function` or `dynamic` holds is called on the
                        // object that has the member, as in the DDC. Only the
                        // `this` changes: the DDC's `dart.dsend` would also give
                        // a call that the value refuses to the `noSuchMethod` of
                        // that object, which the VM and dart2js do not (UP194).
                        // A promoted field is read before it is called there.
                        let gives_holder = explicit
                            && dynamic_call
                            && !promoted
                            && !on_receiver
                            && self.ctx.development()
                            && arguments.type_args.is_empty();
                        if explicit
                            && (gives_holder || !arguments.args.is_empty())
                            && (typed_call || dynamic_call || callable.is_some())
                        {
                            let signature = match &callable {
                                Some((_, call)) => Some(call),
                                None => typed_call.then_some(mty),
                            };
                            let (targs, args, named, ret) = if let Some(signature) = signature {
                                let (args, ret, targs) =
                                    self.emit_args_for(signature, arguments, expected);
                                (targs, args, None, ret)
                            } else {
                                let written: &[_] = if on_receiver {
                                    &[]
                                } else {
                                    &arguments.type_args
                                };
                                let targs = written
                                    .iter()
                                    .map(|t| self.rti(&self.resolve_type(*t)))
                                    .collect();
                                let (args, named, _) = self.emit_args_plain(arguments);
                                (targs, args, named, Ty::Dynamic)
                            };
                            // A variable that a later argument or the getter may
                            // change is read before them.
                            let mut positional = arguments.args.iter().filter(|a| a.name.is_none());
                            let keeps: Vec<bool> = (args.iter())
                                .map(|a| match positional.next() {
                                    Some(written) => self.keeps_value(written.value, a, arguments),
                                    None => crate::expr::is_simple(a),
                                })
                                .collect();
                            let receiver_keeps = match node.map(|n| &self.expr(n).kind) {
                                Some(ExprKind::Property { target, .. }) => {
                                    self.keeps_value(*target, &recv.code, arguments)
                                }
                                _ => crate::expr::is_simple(&recv.code),
                            };
                            let reorder = keeps.contains(&false)
                                || named.as_ref().is_some_and(|a| !crate::expr::is_simple(a));
                            {
                                let mut seq = Vec::new();
                                // The holder is read again after the getter, which
                                // may change the variable too.
                                let receiver = if receiver_keeps || !(reorder || gives_holder) {
                                    recv.code.clone()
                                } else {
                                    let r = self.temp();
                                    seq.push(format!("{r} = {}", recv.at(P_ASSIGN)));
                                    r
                                };
                                let mut late = |seq: &mut Vec<String>, a: String, keeps| {
                                    if !reorder || keeps {
                                        a
                                    } else {
                                        let t = self.temp();
                                        seq.push(format!("{t} = {a}"));
                                        t
                                    }
                                };
                                let args: Vec<String> = (args.into_iter().zip(keeps))
                                    .map(|(a, keeps)| late(&mut seq, a, keeps))
                                    .collect();
                                let named = named.map(|n| late(&mut seq, n, false));
                                let mut getter = Js::prim(format!("{receiver}{access}"));
                                if let Some(r) = node.and_then(|n| self.called_receiver(n)) {
                                    getter = self.contravariant_read_check(
                                        getter, node, r, recv_ty, name, &member, true,
                                    );
                                }
                                let call = if signature.is_some() || on_receiver {
                                    let mut all = targs;
                                    all.extend(args);
                                    let access = callable.as_ref().map_or("", |(a, _)| a);
                                    if access.is_empty() && !self.ctx.is_js_member_kind(&m.kind) {
                                        getter = self.called_value(getter);
                                    }
                                    format!("{}{access}({})", getter.at(P_PRIMARY), all.join(", "))
                                } else {
                                    let mut named =
                                        named.map(|n| format!(", {n}")).unwrap_or_default();
                                    if gives_holder {
                                        if named.is_empty() {
                                            named.push_str(", null");
                                        }
                                        named.push_str(&format!(", {receiver}"));
                                    }
                                    let args = args.join(", ");
                                    if targs.is_empty() {
                                        format!("dart.dcall({}, [{args}]{named})", getter.code)
                                    } else {
                                        format!(
                                            "dart.dgcall({}, [{}], [{args}]{named})",
                                            getter.code,
                                            targs.join(", ")
                                        )
                                    }
                                };
                                if seq.is_empty() {
                                    return (Js::prim(call), ret);
                                }
                                seq.push(call);
                                return (Js::new(seq.join(", "), P_COMMA).paren(), ret);
                            }
                        }
                        let mut getter = Js::prim(if is_super {
                            self.super_read(&access)
                        } else {
                            format!("{}{access}", recv.at(P_PRIMARY))
                        });
                        if !is_super && let Some(r) = node.and_then(|n| self.called_receiver(n)) {
                            getter = self.contravariant_read_check(
                                getter, node, r, recv_ty, name, &member, true,
                            );
                        }
                        let on_object = self.ctx.is_js_member_kind(&m.kind);
                        self.emit_fn_value_call_on(&getter, mty, arguments, expected, on_object)
                    }
                }
            }
            None => {
                // The `call` of an extension is only the one that the inference chose.
                if name != "call"
                    && let Some(r) =
                        self.try_extension_call(recv, &recv_nn, name, arguments, expected)
                {
                    return r;
                }
                if let Ty::Record { .. } = &recv_nn {
                    let (g, gty) = self.emit_member_get(recv, &recv_nn, name, None);
                    return self.emit_fn_value_call(&g, &gty, arguments, expected);
                }
                // `super.m()` whose member the static lookup does not find (a
                // method of a mixin's `on` types): the superclass's method by
                // name, not a dynamic send to `super`, which is not JavaScript.
                if is_super {
                    let (args, named, _) = self.emit_args_plain(arguments);
                    let mut all = args;
                    all.extend(named);
                    let access = if name.starts_with('_') {
                        let lib = self.ctx.program.unit(self.unit).library;
                        format!("[{}]", self.private_sym(lib, name))
                    } else {
                        format!(".{}", crate::body::js_member_name(name))
                    };
                    return (Js::prim(self.super_call(&access, &all)), Ty::Dynamic);
                }
                self.emit_dsend(recv, name, arguments)
            }
        }
    }

    /// `name`, a member of `Object`, is a property of the values of `t`: they are
    /// objects of a class of the program. Those of an interop type are JavaScript
    /// objects, which have `name` only where the class declares it `external`
    /// (`package:js`), and one without prototype (`Object.create(null)`) has
    /// nothing at all: the helpers know it (JS318).
    pub(crate) fn has_object_member(&self, t: &Ty, name: &str) -> bool {
        let Ty::Iface { class, .. } = t else {
            return false;
        };
        if self.ctx.libs[self.ctx.lib_of_class(*class).0 as usize].is_sdk
            || self.ctx.interop_ext_types.contains(class)
            || self.ctx.is_static_interop_class(*class)
        {
            return false;
        }
        !self.ctx.is_js_class(*class)
            || (self.ctx.lookup_member(t, name, false, self.lib))
                .is_some_and(|m| Some(m.class) != self.ctx.object)
    }

    pub fn emit_dsend(&mut self, recv: &Js, name: &str, arguments: &ast::Arguments) -> (Js, Ty) {
        // Production: `object.toJson()` (the dynamic call of `jsonEncode`'s
        // default `toEncodable`) when no class answers `toJson` is the plain
        // JavaScript call, as dart2js writes it: on a Dart object the missing
        // method throws the `TypeError` Dart code sees as a
        // `NoSuchMethodError`, and `dart.dsend` with the whole `noSuchMethod`
        // path (`InvocationImpl`, the symbols) is no longer needed for it
        // (`DARTFORGE_JSPROD_UNANSWERED_CALLS=0` keeps it). Only this name:
        // a name of a built-in prototype (`call`, `push`, `toString`…) or of
        // a native object would run that method on a function, an array or a
        // DOM node, where Dart's dynamic call fails; `toJson` is none (the
        // JavaScript protocol is `toJSON`).
        if self.ctx.production()
            && name == "toJson"
            && arguments.type_args.is_empty()
            && arguments.args.is_empty()
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_UNANSWERED_CALLS")
                .is_none_or(|v| v != "0")
            && self.ctx.unanswered_selector(name)
        {
            let (args, _, _) = self.emit_args_plain(arguments);
            return (
                Js::prim(format!(
                    "{}.{name}({})",
                    recv.at(P_PRIMARY),
                    args.join(", ")
                )),
                Ty::Dynamic,
            );
        }
        let (args, named, _) = self.emit_args_plain(arguments);
        let named_js = named.map(|n| format!(", {n}")).unwrap_or_default();
        let key = self.dynamic_member_key(name);
        // In production a JavaScript object takes the call only with a number
        // of positional arguments that the member takes, and without its type
        // arguments, as in dart2js (JS158); otherwise the runtime answers, with
        // `noSuchMethod` for that object.
        let production = self.ctx.production();
        if named_js.is_empty()
            && (arguments.type_args.is_empty() || production)
            && (!production || self.ctx.foreign_call_accepts(name, args.len()))
            && let Some(access) = self.ctx.dynamic_interop(name, false)
        {
            let r = self.temp();
            let a = self.temp();
            let other = if arguments.type_args.is_empty() {
                format!("dart.dsend({r}, {key}, {a})")
            } else {
                let targs: Vec<String> = arguments
                    .type_args
                    .iter()
                    .map(|t| self.rti(&self.resolve_type(*t)))
                    .collect();
                format!("dart.dgsend({r}, [{}], {key}, {a})", targs.join(", "))
            };
            return (
                Js::prim(format!(
                    "({r} = {}, {a} = [{}], dart.isJsInterop({r}) ? {r}{access}(...{a}) : {other})",
                    recv.at(P_ASSIGN),
                    args.join(", ")
                )),
                Ty::Dynamic,
            );
        }
        if !arguments.type_args.is_empty() {
            let targs: Vec<String> = arguments
                .type_args
                .iter()
                .map(|t| self.rti(&self.resolve_type(*t)))
                .collect();
            return (
                Js::prim(format!(
                    "dart.dgsend({}, [{}], {}, [{}]{named_js})",
                    recv.code,
                    targs.join(", "),
                    key,
                    args.join(", ")
                )),
                Ty::Dynamic,
            );
        }
        (
            Js::prim(format!(
                "dart.dsend({}, {}, [{}]{named_js})",
                recv.code,
                key,
                args.join(", ")
            )),
            Ty::Dynamic,
        )
    }

    fn try_extension_call(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        name: &str,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> Option<(Js, Ty)> {
        let found = self.find_extension_member(recv_ty, name, false);
        let access = self.forced_ext.take();
        let (ext, fid, subst) = found?;
        let f = self.ctx.program.function(fid);
        let e = self.ctx.program.extension(ext);
        if let Some(r) = self.lower_is_a(ext, name, recv, recv_ty, arguments) {
            return Some(r);
        }
        if let (Some(js_name), FunctionKind::Function) =
            (self.ctx.interop_extension_member(fid), f.kind)
        {
            // Interop: `recv.jsName(args)`, as for a member of an interop class.
            let fty = self.ctx.fn_ty(fid).subst_prop(&subst);
            let saved = self.interop_args;
            self.interop_args = true;
            let (args, ret, _) = self.emit_args_for(&fty, arguments, expected);
            self.interop_args = saved;
            let call = Js::prim(format!(
                "{}{}({})",
                recv.at(P_PRIMARY),
                js::path_access(&js_name),
                args.join(", ")
            ));
            return Some((
                self.js_null_check(call, &MemberKind::Method(fid), &ret),
                ret,
            ));
        }
        let ext_name = self.extension_js_name(ext);
        let lib_var = self.lib_var(e.library);
        match f.kind {
            FunctionKind::Function | FunctionKind::Operator => {
                let fty = self.ctx.fn_ty(fid).subst_prop(&subst);
                let (args, ret, method_args) = self.emit_args_for(&fty, arguments, expected);
                let mut all = self.ext_type_args(ext, &subst);
                all.extend(method_args);
                all.push(recv.code.clone());
                all.extend(args);
                Some((
                    Js::prim(format!(
                        "{lib_var}[{}]({})",
                        js::string_literal(&format!("{ext_name}|{name}")),
                        all.join(", ")
                    )),
                    ret,
                ))
            }
            FunctionKind::Getter | FunctionKind::ImplicitAccessor => {
                // The getter of the same extension, which may be a written one.
                self.forced_ext = access;
                let (mut g, gty) = self.try_extension_get(recv, recv_ty, name)?;
                if self.ctx.interop_extension_member(fid).is_some() {
                    g = self.without_receiver(g);
                }
                Some(self.emit_fn_value_call(&g, &gty, arguments, expected))
            }
            _ => None,
        }
    }

    /// `C.m(args)`, `C.named(args)`, `p.f(args)`, `p.C.m(args)`, `E.method(...)` (static extension member).
    fn try_static_call(
        &mut self,
        recv: ExprId,
        name: &str,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> Option<(Js, Ty)> {
        match self.type_name(recv) {
            Some(Element::Class(c)) => {
                return self.static_call_on_class(c, name, arguments, expected);
            }
            Some(Element::Extension(ext)) => {
                return self.static_extension_call(ext, name, arguments, expected);
            }
            Some(Element::Typedef(td)) => {
                let (class, args, explicit) = self.alias_creation(td)?;
                return self
                    .static_call_on_class_with(class, name, arguments, expected, args, explicit);
            }
            _ => {}
        }
        let t = self.expr(recv);
        match &t.kind {
            ExprKind::Identifier(id) => match self.ident_target(id.sym, recv) {
                IdentTarget::Prefix(p) => {
                    if name == "loadLibrary" {
                        return Some(self.load_library(p));
                    }
                    let sym = self.ctx.sym(name)?;
                    let b = self
                        .ctx
                        .program
                        .lookup_prefixed_in_unit(self.unit, p, sym)?;
                    let el = b.getter?;
                    Some(self.emit_element_call(el, arguments, expected))
                }
                _ => None,
            },
            ExprKind::TypeArguments {
                target: t2,
                type_args,
            } => {
                // `C<int>.named(args)`, `Alias<int>.named(args)`
                let element = self.type_name(*t2)?;
                let targs: Vec<Ty> = type_args.iter().map(|t| self.resolve_type(*t)).collect();
                let (class, args) = match element {
                    Element::Class(c) => (c, targs),
                    Element::Typedef(td) => {
                        if let Some((class, args, explicit)) = self.alias_extension_type(td, &targs)
                        {
                            return self.static_call_on_class_with(
                                class, name, arguments, expected, args, explicit,
                            );
                        }
                        let data = &self.ctx.outline.typedefs[td.0 as usize];
                        let map: HashMap<u32, Ty> =
                            data.type_params.iter().map(|p| p.0).zip(targs).collect();
                        let Ty::Iface { class, args, .. } =
                            self.ctx.ty_of(data.target_type).subst(&map)
                        else {
                            return None;
                        };
                        (class, args)
                    }
                    _ => return None,
                };
                let cname = if name == "new" { "" } else { name };
                let is_const = self.in_const;
                Some(
                    self.emit_constructor_call(
                        class, args, true, cname, arguments, expected, is_const,
                    ),
                )
            }
            _ => None,
        }
    }

    fn static_call_on_class(
        &mut self,
        c: ClassId,
        name: &str,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> Option<(Js, Ty)> {
        self.static_call_on_class_with(c, name, arguments, expected, vec![], false)
    }

    /// [`Self::static_call_on_class`] with the class arguments of a
    /// constructor named through a type alias ([`Self::alias_creation`]).
    fn static_call_on_class_with(
        &mut self,
        c: ClassId,
        name: &str,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
        class_args: Vec<Ty>,
        explicit_args: bool,
    ) -> Option<(Js, Ty)> {
        // The class's own statics, then its constructors (statics are not
        // inherited: `Bar.baz()` is `Bar`'s constructor even when a
        // superclass has a static `baz`), then a superclass's statics.
        if let Some(mk) = self.ctx.declared_static(c, name, false) {
            return Some(self.emit_static_call(c, name, mk, arguments, expected));
        }
        // An enum value called through `call` (`E.v1(42)`).
        if self.ctx.program.class(c).kind == dartforge_elements::model::ClassKind::Enum
            && self
                .ctx
                .program
                .class(c)
                .enum_constants
                .iter()
                .any(|&v| self.ctx.name(self.ctx.program.variable(v).name) == name)
            && let Some((value, ty)) = self.static_member_get(c, name)
        {
            return Some(self.emit_fn_value_call(&value, &ty, arguments, expected));
        }
        let cname = if name == "new" { "" } else { name };
        let own_constructor = (if cname.is_empty() {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(cname)
        })
        .is_some_and(|k| self.ctx.has_constructor(c, k));
        let mut cur = self.ctx.superclass_of(c).filter(|_| !own_constructor);
        while let Some(k) = cur {
            if let Some(mk) = self.ctx.declared_static(k, name, false) {
                return Some(self.emit_static_call(k, name, mk, arguments, expected));
            }
            cur = self.ctx.superclass_of(k);
        }
        // Named constructor.
        // SDK mode: the representation constructor of an interop extension
        // type (`JSNumber._(x)` in the `dart:js_interop` *patches*) is the
        // value itself, as with erased ones.
        if self.ctx.sdk.is_some()
            && self.ctx.program.class(c).kind == dartforge_elements::model::ClassKind::ExtensionType
            && crate::extension_type::primary_constructor_name(self.ctx, c).as_deref()
                == Some(cname)
        {
            return Some(self.ext_type_construct(c, vec![], false, cname, arguments, expected));
        }
        // The primary constructor is not an element: `ext_type_construct` recognizes it.
        if crate::extension_type::has_support_constructor(self.ctx, c, cname) {
            return Some(self.ext_type_construct(
                c,
                class_args,
                explicit_args,
                cname,
                arguments,
                expected,
            ));
        }
        if crate::extension_type::is_erased_extension_type(self.ctx, c) {
            return None;
        }
        let key = if cname.is_empty() {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(cname)
        };
        if key.is_some_and(|k| self.ctx.has_constructor(c, k)) {
            let is_const = self.in_const;
            return Some(self.emit_constructor_call(
                c,
                class_args,
                explicit_args,
                cname,
                arguments,
                expected,
                is_const,
            ));
        }
        None
    }

    fn static_extension_call(
        &mut self,
        ext: dartforge_elements::model::ExtensionId,
        name: &str,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> Option<(Js, Ty)> {
        let e = self.ctx.program.extension(ext);
        let sym = self.ctx.sym(name)?;
        let ext_name = self.extension_js_name(ext);
        let lib_var = self.lib_var(e.library);
        if let Some(&fid) = e.static_members.get(&sym) {
            if self.ctx.program.function(fid).kind == FunctionKind::Getter {
                // The value of a static getter, called.
                let g = Js::prim(format!(
                    "{lib_var}[{}]()",
                    js::string_literal(&format!("{ext_name}|get#{name}"))
                ));
                let gty = self
                    .ctx
                    .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type);
                return Some(self.emit_fn_value_call(&g, &gty, arguments, expected));
            }
            let fty = self.ctx.fn_ty(fid);
            let (args, ret, targs) = self.emit_args_for(&fty, arguments, expected);
            let mut all = targs;
            all.extend(args);
            return Some((
                Js::prim(format!(
                    "{lib_var}[{}]({})",
                    js::string_literal(&format!("{ext_name}|{name}")),
                    all.join(", ")
                )),
                ret,
            ));
        }
        let (value, ty) = self.extension_static_get(ext, name)?;
        Some(self.emit_fn_value_call(&value, &ty, arguments, expected))
    }

    /// The call of a trusted identity cast ([`crate::checks::trusted_identity`],
    /// `unsafeCast<T>(x)`): its argument, without the call nor the type
    /// argument, with the call's static type.
    fn trusted_identity_call(
        &mut self,
        fid: dartforge_elements::model::FunctionElementId,
        fty: &Ty,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> Option<(Js, Ty)> {
        if arguments.args.len() != 1
            || arguments.args[0].name.is_some()
            || !crate::checks::trusted_identity(self.ctx, fid)
        {
            return None;
        }
        let (args, ret, _) = self.emit_args_for(fty, arguments, expected);
        let arg = Js::prim(format!("({})", args.into_iter().next()?));
        let from = (self.common_type(arguments.args[0].value)).unwrap_or(Ty::Dynamic);
        Some((self.trusted_from(&arg, &from, &ret), ret))
    }

    pub fn emit_static_call(
        &mut self,
        c: ClassId,
        name: &str,
        mk: MemberKind,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Js, Ty) {
        // Constructor-shaped calls in constant initializers read the same
        // immutable declarations as explicit constant constructor syntax.
        if !self.in_const {
            if let Some(result) = self.environment_unsupported(c, name, arguments) {
                return result;
            }
        }
        if self.in_const && name == "fromEnvironment" {
            if let Some(r) = self.environment_constant(c, arguments) {
                return r;
            }
        }
        if let Some(js) = self.ctx.js_class_static_ref(c, mk, name) {
            let interop = self.ctx.is_js_class(c);
            return match mk {
                MemberKind::Method(fid) => {
                    let fty = self.ctx.fn_ty(fid);
                    let saved = self.interop_args;
                    self.interop_args = interop;
                    let (args, ret, _) = self.emit_args_for(&fty, arguments, expected);
                    self.interop_args = saved;
                    let call = Js::prim(format!("{js}({})", args.join(", ")));
                    let call = if interop {
                        self.js_null_check(call, &mk, &ret)
                    } else {
                        call
                    };
                    (call, ret)
                }
                MemberKind::Field(vid) => {
                    let ty = self.ctx.var_ty(vid);
                    self.emit_fn_value_call(&Js::prim(js), &ty, arguments, expected)
                }
                MemberKind::Getter(fid) => {
                    let ty = self
                        .ctx
                        .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type);
                    self.emit_fn_value_call(&Js::prim(js), &ty, arguments, expected)
                }
                MemberKind::Setter(_) => (Js::prim("null"), Ty::Dynamic),
            };
        }
        // Production: a patched per-arity version of the static
        // (`Ctx::arity_specialization`); the world makes the same choice.
        if let MemberKind::Method(fid) = mk
            && self.ctx.production()
            && arguments.type_args.is_empty()
            && arguments.args.iter().all(|a| a.name.is_none())
            && let Some(g) = self.ctx.arity_specialization(fid, arguments.args.len())
            && let Some((js, fty)) = self.element_ref(Element::Function(g))
        {
            let (args, ret, _) = self.emit_args_for(&fty, arguments, expected);
            return (Js::prim(format!("{js}({})", args.join(", "))), ret);
        }
        let js = self.static_member_ref(c, name, mk);
        match mk {
            MemberKind::Method(fid) => {
                let fty = self.ctx.fn_ty(fid);
                if let Some(r) = self.trusted_identity_call(fid, &fty, arguments, expected) {
                    return r;
                }
                let (args, ret, targs) = self.emit_args_for(&fty, arguments, expected);
                let mut all = targs;
                all.extend(args);
                (Js::prim(format!("{js}({})", all.join(", "))), ret)
            }
            MemberKind::Field(vid) => {
                let ty = self.ctx.var_ty(vid);
                self.emit_fn_value_call(&Js::prim(js), &ty, arguments, expected)
            }
            MemberKind::Getter(fid) => {
                let ty = self
                    .ctx
                    .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type);
                self.emit_fn_value_call(&Js::prim(js), &ty, arguments, expected)
            }
            MemberKind::Setter(_) => (Js::prim("null"), Ty::Dynamic),
        }
    }

    /// Production: `identical(x, literal)` (either side a `bool`, number,
    /// plain string or `null` literal), or `identical(x, y)` with either side
    /// statically non-nullable, is the comparison the runtime's
    /// `identical` makes, `a == null ? b == null : a === b`, which with a
    /// literal is `x === literal` (`x == null` for `null`), without the
    /// call (`_JsonStringifier.writeJsonValue` tests `identical(o, true)`).
    /// The arguments keep their order. `DARTFORGE_JSPROD_IDENTICAL_LITERALS=0`
    /// keeps the call.
    fn identical_to_literal(
        &mut self,
        fid: dartforge_elements::model::FunctionElementId,
        arguments: &ast::Arguments,
    ) -> Option<(Js, Ty)> {
        if !self.ctx.production()
            || arguments.args.len() != 2
            || !arguments.type_args.is_empty()
            || arguments.args.iter().any(|a| a.name.is_some())
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_IDENTICAL_LITERALS")
                .is_some_and(|v| v == "0")
        {
            return None;
        }
        let f = self.ctx.program.function(fid);
        if f.class.is_some()
            || self.name(f.name) != "identical"
            || self.ctx.program.library(f.library).uri != "dart:core"
        {
            return None;
        }
        let literal = |s: &Self, e: ExprId| -> Option<bool> {
            match &s.expr(e).kind {
                ExprKind::Null => Some(true),
                ExprKind::Bool(_) | ExprKind::Int(_) | ExprKind::Double(_) => Some(false),
                ExprKind::String(lit)
                    if lit
                        .parts
                        .iter()
                        .all(|p| matches!(p, dartforge_frontend::ast::StringPart::Text(_))) =>
                {
                    Some(false)
                }
                _ => None,
            }
        };
        let (a, b) = (arguments.args[0].value, arguments.args[1].value);
        // Either side statically non-nullable: neither `null` nor
        // `undefined` reaches the comparison on that side, so the runtime's
        // test is `a === b` (`DARTFORGE_JSPROD_IDENTICAL_NON_NULL=0` keeps
        // the call).
        let non_null = |s: &Self, e: ExprId| {
            s.common_type(e)
                .is_some_and(|t| !matches!(t, Ty::Never) && !s.ctx.is_potentially_nullable(&t))
        };
        let null_literal = match literal(self, b).or_else(|| literal(self, a)) {
            Some(n) => n,
            None if (non_null(self, a) || non_null(self, b))
                && dartforge_elements::env_switch!("DARTFORGE_JSPROD_IDENTICAL_NON_NULL")
                    .is_none_or(|v| v != "0") =>
            {
                false
            }
            None => return None,
        };
        let (ajs, _) = self.emit_expr(a, None);
        let (bjs, _) = self.emit_expr(b, None);
        let code = if null_literal {
            let other = if literal(self, b) == Some(true) {
                ajs
            } else {
                bjs
            };
            format!("{} == null", other.at(js::P_EQ + 1))
        } else {
            format!("{} === {}", ajs.at(js::P_EQ + 1), bjs.at(js::P_EQ + 1))
        };
        Some((Js::new(code, js::P_EQ), self.ctx.t_bool()))
    }

    pub fn emit_element_call(
        &mut self,
        el: Element,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Js, Ty) {
        match el {
            Element::Function(fid) => {
                // SDK mode: `JS(...)`, `JS_GET_FLAG(...)`, `TYPE_REF<T>()`…
                if self.ctx.sdk.is_some() {
                    if let Some(r) = crate::own_sdk::emit_intrinsic(self, fid, arguments, expected)
                    {
                        return r;
                    }
                }
                if let Some(export) = dartforge_types::js_export::resolve(
                    self.ctx.program,
                    self.ctx.interner,
                    self.ctx.table,
                    self.ctx.outline,
                    &self.ctx.bodies.units[self.unit.0 as usize],
                    fid,
                    arguments,
                    || self.ctx.js_annotations(),
                    !self.ctx.production(),
                ) {
                    return self.emit_js_export(fid, arguments, export);
                }
                let f = self.ctx.program.function(fid);
                if f.kind == FunctionKind::Getter {
                    let (g, gty) = self
                        .element_ref(el)
                        .map(|(j, _)| {
                            (
                                Js::prim(j),
                                self.ctx
                                    .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type),
                            )
                        })
                        .expect("getter");
                    return self.emit_fn_value_call(&g, &gty, arguments, expected);
                }
                // Production: `print(x)` converts `x` here, as an
                // interpolation would, and calls the patched `_printLine`
                // (`Ctx::print_line_specialization`); the world makes the
                // same choice.
                if self.ctx.production()
                    && arguments.type_args.is_empty()
                    && arguments.args.iter().all(|a| a.name.is_none())
                    && let Some(g) = self
                        .ctx
                        .print_line_specialization(fid, arguments.args.len())
                    && let Some((js, _)) = self.element_ref(Element::Function(g))
                {
                    let param = match self.element_ref(el) {
                        Some((_, Ty::Fn { pos, .. })) => pos.first().cloned(),
                        _ => None,
                    };
                    let (v, vty) = self.emit_expr(arguments.args[0].value, param.as_ref());
                    let (line, _) = self.interpolation_part(v, &vty, true);
                    return (Js::prim(format!("{js}({line})")), Ty::Void);
                }
                if let Some(r) = self.identical_to_literal(fid, arguments) {
                    return r;
                }
                // Production: a small `prefer-inline` function written in
                // place, and the identity guard (`crate::call_inline`).
                if let Some(r) = self.inline_top_level_call(fid, arguments) {
                    return r;
                }
                if let Some(r) = self.identity_guarded_call(fid, arguments) {
                    return r;
                }
                let (js, fty) = self.element_ref(el).expect("function");
                if self.ctx.is_js_member(fid) {
                    let saved = self.interop_args;
                    self.interop_args = true;
                    let (args, ret, _) = self.emit_args_for(&fty, arguments, expected);
                    self.interop_args = saved;
                    return (
                        self.js_null_check(
                            Js::prim(format!("{js}({})", args.join(", "))),
                            &MemberKind::Method(fid),
                            &ret,
                        ),
                        ret,
                    );
                }
                if let Some(r) = self.trusted_identity_call(fid, &fty, arguments, expected) {
                    return r;
                }
                let (args, ret, targs) = self.emit_args_for(&fty, arguments, expected);
                // SDK mode: `@NoReifyGeneric` does not pass the type arguments.
                let mut all = if crate::own_sdk::no_reify_generic_fn(self.ctx, fid) {
                    Vec::new()
                } else {
                    targs
                };
                all.extend(args);
                (Js::prim(format!("{js}({})", all.join(", "))), ret)
            }
            Element::Variable(_) => {
                let (js, ty) = self.element_ref(el).expect("variable");
                self.emit_fn_value_call(&Js::prim(js), &ty, arguments, expected)
            }
            Element::Class(c) => {
                // Extension type: `E(x)` is the represented value (an
                // `external` `X(...)` is the JS constructor).
                if crate::extension_type::has_support_constructor(self.ctx, c, "") {
                    return self.ext_type_construct(c, vec![], false, "", arguments, expected);
                }
                let is_const = self.in_const;
                self.emit_constructor_call(c, vec![], false, "", arguments, expected, is_const)
            }
            Element::Extension(ext) => {
                // `Ext(x)` — a value for explicit access to the extension's members.
                let _ = ext;
                if let Some(a) = arguments.args.first() {
                    return self.emit_extension_receiver(a.value);
                }
                (Js::prim("null"), Ty::Dynamic)
            }
            Element::Typedef(td) => {
                let written: Vec<Ty> = (arguments.type_args.iter())
                    .map(|t| self.resolve_type(*t))
                    .collect();
                let target = self
                    .alias_extension_type(td, &written)
                    .or_else(|| self.alias_creation(td));
                if let Some((class, args, explicit)) = target {
                    let is_const = self.in_const;
                    return self.emit_constructor_call(
                        class, args, explicit, "", arguments, expected, is_const,
                    );
                }
                (Js::prim("null"), Ty::Dynamic)
            }
            Element::Prefix(..) => (Js::prim("null"), Ty::Dynamic),
        }
    }

    /// The extension type that the alias `td` denotes with the type arguments
    /// `written` (none: raw), and its own arguments; `bool`: they are fixed. A
    /// constructor is looked up in it, while the type of the value
    /// ([`Ctx::ty_of`]) is the representation.
    pub fn alias_extension_type(
        &self,
        td: dartforge_elements::model::TypedefId,
        written: &[Ty],
    ) -> Option<(ClassId, Vec<Ty>, bool)> {
        let data = &self.ctx.outline.typedefs[td.0 as usize];
        let dartforge_types::table::Type::ExtensionType { decl, args, .. } =
            self.ctx.table.get(data.target_type)
        else {
            return None;
        };
        if args.is_empty() || written.len() != data.type_params.len() {
            return Some((*decl, Vec::new(), false));
        }
        let map: HashMap<u32, Ty> = (data.type_params.iter().map(|p| p.0))
            .zip(written.iter().cloned())
            .collect();
        let args = args.iter().map(|a| self.ctx.ty_of(*a).subst(&map));
        Some((*decl, args.collect(), true))
    }

    /// The class and type arguments of a creation through the type alias `td`
    /// without written type arguments (`A(..)`, `A.name(..)`). Those of a
    /// generic alias are inferred: the common inference records them as the
    /// class's arguments. `bool`: the arguments are fixed.
    pub fn alias_creation(
        &self,
        td: dartforge_elements::model::TypedefId,
    ) -> Option<(ClassId, Vec<Ty>, bool)> {
        if let Some(extension_type) = self.alias_extension_type(td, &[]) {
            return Some(extension_type);
        }
        let data = &self.ctx.outline.typedefs[td.0 as usize];
        // An alias to a type variable (`typedef TB<T extends C> = T;`, used
        // raw or through another alias) denotes its bound's class.
        let target = match self.ctx.ty_of(data.target_type) {
            p @ Ty::Param { .. } => self.ctx.resolve_param_bound(&p),
            t => t,
        };
        let Ty::Iface { class, args, .. } = target else {
            return None;
        };
        if !data.type_params.is_empty() {
            return Some((class, Vec::new(), false));
        }
        let explicit = !args.is_empty();
        Some((class, args, explicit))
    }

    // -----------------------------------------------------------------------
    // Closures
    // -----------------------------------------------------------------------

    /// Emits a function expression (closure or local function). Returns
    /// `dart.fn(...)`/`dart.gFn(...)` and the type.
    ///
    /// `common` is the type the common inference gave the function: the
    /// unannotated parameters and the unannotated return type come from it
    /// (the return type inferred from the body, `Null` for a body without
    /// `return`, `Never` for a body that only throws, the downward context),
    /// and the `TypeTable` type parameters it binds are translated into the
    /// emitter's ones while the body is emitted.
    ///
    /// Without `reified` the function does not carry its type: the caller knows
    /// that the program only calls it.
    pub fn emit_function_expr(
        &mut self,
        fid: ast::FunctionId,
        expected: Option<&Ty>,
        common: Option<dartforge_types::table::TypeId>,
        reified: bool,
    ) -> (Js, Ty) {
        let f = self.ast().function(fid);
        // Own type parameters.
        let mut tps: Vec<TyParam> = Vec::new();
        let mut scope_params = Vec::new();
        for tp in f.type_params.iter() {
            let p = self
                .ctx
                .fresh_param(self.name(tp.name.sym), self.ctx.t_object_q());
            let jsn = self.type_param_js_name(&p.name);
            scope_params.push((p.id, jsn));
            tps.push(p);
        }
        let saved_tps = self.fn_type_params.clone();
        let mut new_tps = scope_params.clone();
        new_tps.extend(saved_tps.iter().cloned());
        self.fn_type_params = new_tps;
        let saved_common_params = self.shared_params.clone();
        if let Some(dartforge_types::table::Type::Function {
            type_params: from_table,
            ..
        }) = common.map(|id| self.ctx.table.get(id))
        {
            if from_table.len() == tps.len() {
                for (t, p) in from_table.iter().zip(tps.iter()) {
                    self.ctx.copy_of_param(p.id, t.0);
                    self.shared_params.insert(
                        t.0,
                        Ty::Param {
                            id: p.id,
                            name: p.name.clone(),
                            nullable: false,
                        },
                    );
                }
            }
        }
        for (tp, p) in f.type_params.iter().zip(tps.iter_mut()) {
            if let Some(b) = tp.bound {
                let bt = self.resolve_type(b);
                self.ctx.set_bound(p.id, bt.clone());
                *p.bound = bt;
            }
        }
        // A signature says something about this function only with as many type
        // parameters (the rule of the inference), for which it takes the own ones.
        let own: Vec<Ty> = (tps.iter())
            .map(|p| Ty::Param {
                id: p.id,
                name: p.name.clone(),
                nullable: false,
            })
            .collect();
        let of_own = |t: Ty| match &t {
            Ty::Fn { type_params, .. } if type_params.len() == own.len() => {
                Some(t.instantiate_function(&own))
            }
            _ => None,
        };
        let common_fn = (common.and_then(|id| self.common_ty_in_scope(id)))
            .filter(|t| !t.is_nullable())
            .and_then(of_own);
        let expected_fn = match (&common_fn, expected) {
            (Some(c), _) => Some(c.clone()),
            (None, Some(t)) => of_own(t.clone()),
            _ => None,
        };
        let common_ret = match (&common_fn, f.return_type) {
            (Some(Ty::Fn { ret, .. }), None) => Some((**ret).clone()),
            _ => None,
        };
        let declared_ret = f.return_type.map(|r| self.resolve_type(r));
        let kind = match f.modifier {
            ast::AsyncModifier::None => AsyncKind::None,
            ast::AsyncModifier::Async => AsyncKind::Async,
            ast::AsyncModifier::AsyncStar => AsyncKind::AsyncStar,
            ast::AsyncModifier::SyncStar => AsyncKind::SyncStar,
        };
        let expected_ret = match &expected_fn {
            Some(Ty::Fn { ret, .. }) => Some((**ret).clone()),
            _ => None,
        };
        let ret_for_body = declared_ret
            .clone()
            .or(common_ret.clone())
            .or(expected_ret.clone())
            .unwrap_or(Ty::Dynamic);
        let saved = self.enter_fn(kind, ret_for_body.clone(), self.is_static);
        self.is_closure_body = true;
        let params: &[ast::Parameter] = f.parameters.as_deref().unwrap_or(&[]);
        let (param_js, mut prologue, names) =
            self.declare_params_with_names(params, expected_fn.as_ref());
        // One that the program only calls never reaches JavaScript.
        if reified {
            prologue.push_str(&self.entry_checks(Callable::Closure(self.unit, fid), params));
        }
        let own = self.own_parameters(f, &names);
        // Types of the parameters already declared: read them from the scope.
        let (pos, opt, named) = self.declared_param_tys(params);
        self.emit_body(&f.body);
        let (body, returns) = self.exit_fn(saved);
        self.is_closure_body = false;
        // In a generator, `returns` are the produced elements (`yield`).
        let is_generator = matches!(kind, AsyncKind::SyncStar | AsyncKind::AsyncStar);
        let (returns, mut yields) = if is_generator {
            (Vec::new(), returns)
        } else {
            (returns, Vec::new())
        };
        // Return type: declared, otherwise inferred from the body (or from the context).
        let inferred = if returns.is_empty() {
            if matches!(f.body, ast::FunctionBody::Expression(_)) {
                None
            } else {
                Some(Ty::Void)
            }
        } else {
            let mut it = returns.into_iter();
            let first = it.next().unwrap();
            Some(it.fold(first, |a, b| self.ctx.lub(&a, &b)))
        };
        let inner_ret = match (&declared_ret, inferred) {
            (Some(d), _) => d.clone(),
            (None, Some(i)) => {
                let i = match kind {
                    AsyncKind::Async => match i {
                        Ty::FutureOr { arg, .. } => (*arg).clone(),
                        t => t,
                    },
                    _ => i,
                };
                match (&expected_ret, kind) {
                    (Some(e), AsyncKind::None)
                        if !e.is_dynamic()
                            && !e.mentions_params()
                            && self.ctx.fits_with_check(&i, e)
                            && !matches!(i, Ty::Never) =>
                    {
                        if matches!(e, Ty::Void) {
                            Ty::Void
                        } else {
                            i
                        }
                    }
                    // Not a subtype of the context's return type: that type
                    // (`() { return o; }` with a `dynamic o` in a
                    // `List<Object> Function()` context).
                    (Some(e), AsyncKind::None)
                        if !e.is_dynamic() && !e.mentions_params() && !matches!(i, Ty::Never) =>
                    {
                        e.clone()
                    }
                    _ => i,
                }
            }
            (None, None) => expected_ret.clone().unwrap_or(Ty::Dynamic),
        };
        // The common return type applies when it has the shape the body kind
        // requires (`Future`/`Stream`/`Iterable` for `async`/`async*`/`sync*`).
        let common_ret = common_ret.filter(|r| match kind {
            AsyncKind::None => true,
            AsyncKind::Async => r.is_class(self.ctx.future_),
            AsyncKind::AsyncStar => r.is_class(self.ctx.stream_),
            AsyncKind::SyncStar => r.is_class(self.ctx.iterable_),
        });
        let ret_ty = match kind {
            _ if common_ret.is_some() => common_ret.unwrap_or(Ty::Dynamic),
            AsyncKind::None => inner_ret,
            // A written return type is the function's (`dynamic f() async`
            // is a `dynamic Function()`).
            AsyncKind::Async if declared_ret.is_some() => inner_ret,
            AsyncKind::Async => self.ctx.t_future(self.flatten_future(&inner_ret)),
            AsyncKind::AsyncStar | AsyncKind::SyncStar if declared_ret.is_some() => inner_ret,
            AsyncKind::AsyncStar | AsyncKind::SyncStar => self.inferred_generator_return(
                kind,
                std::mem::take(&mut yields),
                expected_ret.as_ref(),
            ),
        };
        let fn_ty = Ty::Fn {
            type_params: tps.clone(),
            ret: Box::new(ret_ty.clone()),
            pos,
            opt,
            named,
            nullable: false,
        };
        let mut all_params: Vec<String> = scope_params.iter().map(|(_, n)| n.clone()).collect();
        if !param_js.is_empty() {
            all_params.push(param_js);
        }
        let head = format!("({}) => {{", all_params.join(", "));
        let text = self.wrap_async_head(kind, &head, &prologue, &own, &body, &ret_ty);
        self.fn_type_params = saved_tps;
        let enclosing = std::mem::replace(&mut self.shared_params, saved_common_params);
        // SDK mode: `@ReifyFunctionTypes(false)` (the runtime) — a raw JS function.
        if !reified || crate::own_sdk::no_reify(self.ctx, self.lib) {
            return (Js::prim(format!("({text})")), fn_ty);
        }
        let rti = self.rti(&fn_ty);
        if tps.is_empty() {
            (Js::prim(format!("dart.fn({text}, {rti})")), fn_ty)
        } else {
            // Instantiate to bounds; enclosing parameters are in scope where
            // the closure is created, its own unsolved ones are `dynamic`.
            let own: Vec<u32> = tps.iter().map(|p| p.id).collect();
            let defaults: Vec<String> = (self.ctx.default_arguments(&tps, |id| !own.contains(&id)))
                .iter()
                .map(|d| self.rti(&d.subst(&enclosing)))
                .collect();
            (
                Js::prim(format!(
                    "dart.gFn({text}, {rti}, dart.constList(dart_rti._Universe.eval(dart_rti._theUniverse(), \"@\", true), [{}]))",
                    defaults.join(", ")
                )),
                fn_ty,
            )
        }
    }

    /// Inferred return type of a generator function literal with no declared
    /// type (the CFE's `closure_context.dart`, `inferReturnType` of the
    /// `sync*`/`async*` contexts): the element is the upper bound of the
    /// produced types (`Null` without any `yield`), wrapped in `Iterable`/
    /// `Stream`. With a context return type `R` whose element is `E`, the CFE
    /// compares the **wrapped** type with `E` and, if it is not a subtype, uses
    /// `R`: that is why `Iterable<num> Function() f = () sync* { yield 1; }` has
    /// type `() => Iterable<num>`, but with `Iterable<Object>` it is
    /// `() => Iterable<int>` (measured on the 3.6.2 and 3.13.4 VMs).
    fn inferred_generator_return(
        &self,
        kind: AsyncKind,
        yields: Vec<Ty>,
        context: Option<&Ty>,
    ) -> Ty {
        let mut it = yields.into_iter();
        let element = match it.next() {
            Some(first) => it.fold(first, |a, b| self.ctx.lub(&a, &b)),
            None => Ty::Null,
        };
        let (inferred, target) = if kind == AsyncKind::AsyncStar {
            (self.ctx.t_stream(element), self.ctx.stream_)
        } else {
            (self.ctx.t_iterable(element), self.ctx.iterable_)
        };
        let Some(r) = context.filter(|r| !r.is_dynamic()) else {
            return inferred;
        };
        let e = target
            .and_then(|c| self.ctx.as_super(&r.non_null(), c))
            .and_then(|s| s.args().first().cloned());
        match e {
            Some(e) if !self.ctx.fits_with_check(&inferred, &e) => r.clone(),
            _ => inferred,
        }
    }

    /// `flatten(t)`: through the bounds and the superinterfaces, with the `?`.
    pub fn flatten_future(&self, t: &Ty) -> Ty {
        let of = self.ctx.resolve_param_bound(t);
        let arg = match &of {
            Ty::FutureOr { arg, .. } => Some((**arg).clone()),
            Ty::Iface { .. } => self
                .ctx
                .future_
                .and_then(|f| self.ctx.as_super(&of, f))
                .and_then(|f| f.args().first().cloned()),
            _ => None,
        };
        match arg {
            Some(arg) if of.is_nullable() => arg.with_nullable(true),
            Some(arg) => arg,
            None => t.clone(),
        }
    }

    /// Types of the parameters already declared in the current scope (after `declare_params`).
    pub fn declared_param_tys(&self, params: &[ast::Parameter]) -> ParameterTypes {
        let mut pos = Vec::new();
        let mut opt = Vec::new();
        let mut named = Vec::new();
        for p in params {
            let Some(n) = p.name else { continue };
            let t = self
                .param_local(n)
                .map(|l| l.ty.clone())
                .unwrap_or(Ty::Dynamic);
            match p.kind {
                ast::ParameterKind::Required => pos.push(t),
                ast::ParameterKind::Optional => opt.push(t),
                ast::ParameterKind::Named => named.push((
                    self.name(p.external_name().unwrap_or(n).sym).to_string(),
                    t,
                    p.required,
                )),
            }
        }
        named.sort_by(|a, b| a.0.cmp(&b.0));
        (pos, opt, named)
    }
}

fn mentions_any(t: &Ty, free: &[u32]) -> bool {
    let mut v = Vec::new();
    t.collect_params(&mut v);
    v.iter().any(|x| free.contains(x))
}

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// `x.isA<T>()` from `dart:js_interop` (`JSAnyUtilityExtension`): the
    /// CFE's interop transformer replaces it with the JS type check
    /// (`_js_interop_checks/.../shared_interop_transformer.dart`
    /// `_createIsACheck`); for an interop extension type that is not a JS
    /// primitive (package:web's `HTMLElement`), an `instanceof` by the JS name
    /// of the type — in DDC 3.6.2, `x != null &&
    /// js_interop['JSAnyUtilityExtension|instanceOfString'](x, "HTMLElement")`
    /// (`x == null || …` with `T?`). The primitives (`JSString`…) go through
    /// `typeof`; the other `dart:js_interop` types through the `@JS('…')`
    /// name of their declaration (`JSObject` is `Object`, `JSArray` is
    /// `Array`), `JSAny` is only the null check and `JSTypedArray` the
    /// prototype of `Int8Array`, as DDC 3.6.2 emits them.
    ///
    /// Dart 3.14 declares it for any object (`NullableObjectUtilExtension`):
    /// some types have a function of the library ([`is_a_helper`]), and a
    /// receiver whose static type is not a JavaScript one is first checked to
    /// be a JavaScript value.
    pub(crate) fn lower_is_a(
        &mut self,
        ext: dartforge_elements::model::ExtensionId,
        name: &str,
        recv: &Js,
        recv_ty: &Ty,
        arguments: &ast::Arguments,
    ) -> Option<(Js, Ty)> {
        let e = self.ctx.program.extension(ext);
        if name != "isA"
            || self.ctx.program.library(e.library).uri != "dart:js_interop"
            || !arguments.args.is_empty()
        {
            return None;
        }
        let of_any_object = match e.name.map(|n| self.ctx.name(n)) {
            Some("JSAnyUtilityExtension") => false,
            Some("NullableObjectUtilExtension") => true,
            _ => return None,
        };
        // Read the instantiated type before the emitter erases extension types.
        let unit = &self.ctx.bodies.units[self.unit.0 as usize];
        let (ty, c, nullable) = unit.is_a_type(self.ctx.table, arguments)?;
        let class = self.ctx.program.class(c);
        let dart_name = self.ctx.name(class.name).to_string();
        let from_js_interop = self.ctx.program.library(class.library).uri == "dart:js_interop";
        if of_any_object
            && from_js_interop
            && let Some(helper) = is_a_helper(&dart_name, nullable)
        {
            self.m.use_sdk("js_interop");
            let mut args = Vec::new();
            if dart_name == "JSExportedDartFunction" {
                let Ty::Iface { args: of, .. } = self.nominal_extension_type(ty)? else {
                    return None;
                };
                args.push(self.rti(of.first()?));
            }
            args.push(recv.at(P_ASSIGN).into_owned());
            return Some((
                Js::prim(format!("js_interop.{helper}({})", args.join(", "))),
                self.ctx.t_bool(),
            ));
        }
        // `JSAny`: only the null check (`true` with `JSAny?`).
        if from_js_interop && dart_name == "JSAny" {
            let body = if nullable { "true" } else { "v != null" };
            return Some((
                Js::prim(format!("((v) => {body})({})", recv.code)),
                self.ctx.t_bool(),
            ));
        }
        let check = |v: &str| -> Option<String> {
            if from_js_interop {
                let type_name = match dart_name.as_str() {
                    "JSNumber" => "number",
                    "JSBoolean" => "boolean",
                    "JSString" => "string",
                    "JSBigInt" => "bigint",
                    "JSSymbol" => "symbol",
                    // DDC 3.6.2: the prototype of the typed array constructors.
                    "JSTypedArray" => {
                        return Some(format!(
                            "{v} instanceof Object.getPrototypeOf(dart.global.Int8Array)"
                        ));
                    }
                    // The `@JS('…')` name of the other `dart:js_interop` types.
                    _ => {
                        let js_name = match dart_name.as_str() {
                            "JSObject" | "JSBoxedDartObject" => "Object",
                            "JSFunction" | "JSExportedDartFunction" => "Function",
                            "JSArray" => "Array",
                            "JSPromise" => "Promise",
                            "JSArrayBuffer"
                            | "JSDataView"
                            | "JSInt8Array"
                            | "JSUint8Array"
                            | "JSUint8ClampedArray"
                            | "JSInt16Array"
                            | "JSUint16Array"
                            | "JSInt32Array"
                            | "JSUint32Array"
                            | "JSFloat32Array"
                            | "JSFloat64Array" => &dart_name[2..],
                            _ => return None,
                        };
                        return Some(format!(
                            "js_interop['JSAnyUtilityExtension|instanceOfString']({v}, \"{js_name}\")"
                        ));
                    }
                };
                return Some(format!("typeof {v} === \"{type_name}\""));
            }
            // An unannotated extension type uses its own constructor name,
            // even when its representation has a different JS name.
            if class.kind != dartforge_elements::model::ClassKind::ExtensionType
                && !self.ctx.is_js_class(c)
            {
                return None;
            }
            let type_name = self
                .ctx
                .js_classes
                .get(&c)
                .and_then(|j| j.name.clone())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| dart_name.clone());
            let js_name = match self.ctx.js_libs.get(&class.library).cloned().flatten() {
                Some(l) if !l.is_empty() => format!("{l}.{type_name}"),
                _ => type_name,
            };
            Some(format!(
                "js_interop['JSAnyUtilityExtension|instanceOfString']({v}, {})",
                js::string_literal(&js_name)
            ))
        };
        let mut test = check("v")?;
        self.m.use_sdk("js_interop");
        let is_js = matches!(recv_ty, Ty::Iface { class, .. } if self.ctx.interop_ext_types.contains(class));
        if of_any_object && !is_js {
            test = format!("js_interop.{IS_JS_ANY}(v) && {test}");
        }
        let body = if nullable {
            format!("v == null || {test}")
        } else {
            format!("v != null && {test}")
        };
        Some((
            Js::prim(format!("((v) => {body})({})", recv.code)),
            self.ctx.t_bool(),
        ))
    }
}
