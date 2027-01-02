//! Extension types (Dart 3.3): the erased ones, and the members with a body of
//! the JS interop ones.
//!
//! At run time a value of an extension type **is** the value of the
//! representation (the type disappears from the rti recipes, see `Ctx::ty_of`).
//! Members are resolved statically, like those of an extension, so the emitter
//! cannot look them up on the (erased) type of the receiver: the shared
//! inference (`BodyTypes`) says, at each access, that the member belongs to an
//! extension type (`Resolved::Member { class }`), and it is what decides the route.
//!
//! Each extension type becomes a support object `L.E = class E { … }` with static
//! functions only (the same role DDC gives to the library's `E|member`
//! functions):
//!
//! * static member `m` → `static m(…)`, and the lazy static fields
//!   (`dart.defineLazy`, on `L.E` or on `L`, `crate::static_slots`), exactly as in
//!   a class — the emitter's static access paths work unchanged;
//! * instance member → `static ["#m"](T…, M…, $this, …)` (methods and
//!   operators), `["get#g"]` and `["set#s"]`, with the type arguments of the
//!   extension type (`T…`) and of the method (`M…`) before the receiver;
//! * constructor `E.n` (the primary one included) → `static n(T…, …)`, which
//!   returns the representation value; the generative one keeps it in `$this`.
//!
//! A call to the primary constructor is the argument itself (no call), as in DDC.
//!
//! In an interop extension type (`Ctx::js_classes`: it has `external` members,
//! or implements an extension type of the program that has) only the `external`
//! members are JavaScript — properties, calls and `new` on the JS object,
//! emitted by the access paths of `@JS` classes. Every other member is plain Dart
//! and takes the route above. The emitter keeps the type of such a value
//! (`Ty::Iface` of the extension type), which those paths need.

use crate::body::{AsyncKind, FnEmitter, OwnParameters, static_member_name};
use crate::ctx::Ctx;
use crate::entry_checks::arrow_body;
use crate::expr::{ExtensionAccess, ExtensionSite, Guard};
use crate::js::{self, Js, P_ASSIGN, P_PRIMARY, Writer};
use crate::module::{ModState, finish_body, flush_stmts, function_text, indent};
use crate::ty::Ty;
use dartforge_elements::model::{
    ClassId, ClassKind, FunctionElementId, FunctionKind, FunctionRef, VariableId, VariableRef,
};
use dartforge_frontend::ast::{self, DeclKind, ExprId, MemberKind};
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::table::{Type, TypeId};
use rustc_hash::FxHashMap as HashMap;

/// `c` is an erased extension type (not JS interop).
pub fn is_erased_extension_type(ctx: &Ctx, c: ClassId) -> bool {
    ctx.program.class(c).kind == ClassKind::ExtensionType
        && !ctx.interop_ext_types.contains(&c)
        && !ctx.is_js_class(c)
}

/// Constructor `name` (`""` is the unnamed one) of the extension type `c` is
/// emitted by [`FnEmitter::ext_type_construct`]: every constructor of an erased
/// type and of an SDK one (`JSObject()`, `JSArray.withLength(n)`), and those of
/// an interop one that are not `external` (which are `new` on the JS class).
pub fn has_support_constructor(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    let class = ctx.program.class(c);
    if class.kind != ClassKind::ExtensionType || !has_constructor(ctx, c, name) {
        return false;
    }
    if !ctx.is_js_class(c) {
        return true;
    }
    let key = if name.is_empty() {
        ctx.empty_sym
    } else {
        ctx.sym(name)
    };
    key.and_then(|k| class.constructors.get(&k))
        .is_none_or(|&f| !ctx.program.function(f).external)
}

/// Type the emitter gives a value of the extension type `c<args>`: the type
/// itself when it is an interop one (its `external` members are looked up on
/// it), otherwise the representation.
fn value_ty(ctx: &Ctx, c: ClassId, args: Vec<Ty>) -> Ty {
    if ctx.is_js_class(c) {
        Ty::Iface {
            class: c,
            args,
            nullable: false,
        }
    } else {
        ctx.erase_ext(c, &args).unwrap_or(Ty::Dynamic)
    }
}

/// Key, in the support object, of an instance member of an extension type.
fn instance_key(kind: FunctionKind, name: &str) -> String {
    match kind {
        FunctionKind::Getter => format!("get#{name}"),
        FunctionKind::Setter => format!("set#{name}"),
        _ => format!("#{name}"),
    }
}

/// JS name (in the support object) of constructor `name` (`""` is the unnamed one).
fn constructor_js_name(name: &str) -> String {
    if name.is_empty() {
        "new".to_string()
    } else {
        static_member_name(name)
    }
}

/// `c` has constructor `name` (`""` is the unnamed one), the primary one included.
pub fn has_constructor(ctx: &Ctx, c: ClassId, name: &str) -> bool {
    if primary_constructor_name(ctx, c).as_deref() == Some(name) {
        return true;
    }
    let key = if name.is_empty() {
        ctx.empty_sym
    } else {
        ctx.sym(name)
    };
    key.is_some_and(|k| ctx.program.class(c).constructors.contains_key(&k))
}

/// Name of the primary constructor (the representation) of `c`: `""` for the unnamed one.
pub(crate) fn primary_constructor_name(ctx: &Ctx, c: ClassId) -> Option<String> {
    let decl = ctx.program.class(c).decl?;
    match &ctx.program.unit(decl.unit).ast.decl(decl.decl).kind {
        DeclKind::ExtensionType(ed) => {
            let key = ed.constructor_key(ctx.interner);
            Some(key.map_or("", |k| ctx.name(k)).to_string())
        }
        _ => None,
    }
}

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// The instance member of an extension type that the shared inference
    /// resolved for `e` (read, call, write or operator): the type that declares
    /// it and the member. Statics are left out (the support object has them the
    /// way a class has them), and so are the `external` members of an interop
    /// type, which are JavaScript, except `[]` and `[]=`:
    /// [`Self::ext_type_operator_on`] writes the property access.
    pub fn ext_type_member(&self, e: ExprId) -> Option<(ClassId, MemberRef)> {
        self.resolved_ext_type_member(self.common_resolution(e)?)
    }

    pub(crate) fn resolved_ext_type_member(
        &self,
        resolved: &Resolved,
    ) -> Option<(ClassId, MemberRef)> {
        let Resolved::Member {
            class,
            member,
            via_super: false,
        } = resolved
        else {
            return None;
        };
        if !is_erased_extension_type(self.ctx, *class)
            && (self.ctx.program.class(*class).kind != ClassKind::ExtensionType
                || !self.ctx.is_js_class(*class)
                || self.is_external_access(*class, *member))
        {
            return None;
        }
        let is_static = match member {
            MemberRef::Function(f) => self.ctx.program.function(*f).static_,
            MemberRef::Variable(v) => self.ctx.program.variable(*v).static_,
        };
        (!is_static).then_some((*class, *member))
    }

    /// The access to `member` of the interop extension type `owner` is
    /// JavaScript. An `external` setter whose getter has a body is not: a
    /// compound write resolves to the setter and reads the getter first.
    fn is_external_access(&self, owner: ClassId, member: MemberRef) -> bool {
        match member {
            MemberRef::Variable(v) => self.ctx.is_js_var(v),
            MemberRef::Function(f) => {
                let fe = self.ctx.program.function(f);
                self.ctx.is_js_member(f)
                    && fe.kind != FunctionKind::Operator
                    && (fe.kind != FunctionKind::Setter
                        || self
                            .ext_type_getter(owner, self.name(fe.name).trim_end_matches("_="))
                            .is_none_or(|g| self.ctx.is_js_member(g)))
            }
        }
    }

    /// The static type (shared inference) of `e` when it is an extension type,
    /// as an instance of its declaration, without erasing it.
    pub(crate) fn ext_type_of_expr(&self, e: ExprId) -> Option<Ty> {
        let t = self
            .ctx
            .bodies
            .units
            .get(self.unit.0 as usize)?
            .get_type(e)?;
        self.nominal_extension_type(t)
    }

    /// The extension type read from the target of the compound assignment,
    /// `++` or `--` `e`, the receiver of its operator.
    pub(crate) fn compound_receiver_type(&self, e: ExprId) -> Option<Ty> {
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize)?;
        self.nominal_extension_type(*unit.compound_receivers.get(&e)?)
    }

    pub(crate) fn nominal_extension_type(&self, mut t: TypeId) -> Option<Ty> {
        // A type parameter has the members of its bound.
        let (decl, args) = loop {
            match self.ctx.table.get(t) {
                Type::ExtensionType { decl, args, .. } => break (decl, args),
                Type::TypeParameter { param, .. } => t = self.ctx.table.param(*param).bound,
                Type::Intersection { bound, .. } => t = *bound,
                _ => return None,
            }
        };
        Some(Ty::Iface {
            class: *decl,
            args: args
                .iter()
                .map(|a| self.ctx.ty_of(*a).subst_prop(&self.shared_params))
                .collect(),
            nullable: false,
        })
    }

    /// `ty` (an extension type's instance) and the extension types it
    /// implements, breadth first, with their type arguments. The hierarchy of
    /// [`Ctx`] has the latter already erased to their representations.
    pub(crate) fn ext_type_and_supers(&self, ty: Ty) -> Vec<(ClassId, Vec<Ty>)> {
        let mut found: Vec<(ClassId, Vec<Ty>)> = Vec::new();
        let mut queue = std::collections::VecDeque::from([ty]);
        while let Some(ty) = queue.pop_front() {
            let Ty::Iface { class, args, .. } = ty else {
                continue;
            };
            if found.iter().any(|(c, _)| *c == class) {
                continue;
            }
            let subst: HashMap<u32, Ty> = self.ctx.class_params[class.0 as usize]
                .iter()
                .map(|p| p.id)
                .zip(args.iter().cloned())
                .collect();
            for &i in self.ctx.outline.classes[class.0 as usize].interfaces.iter() {
                if let Type::ExtensionType { decl, args, .. } = self.ctx.table.get(i) {
                    queue.push_back(Ty::Iface {
                        class: *decl,
                        args: args
                            .iter()
                            .map(|a| self.ctx.ty_of(*a).subst_prop(&subst))
                            .collect(),
                        nullable: false,
                    });
                }
            }
            found.push((class, args));
        }
        found
    }

    /// The `call` method (or getter) `value(...)` runs when the static type of `value` is
    /// an extension type: erasure leaves the value with the representation
    /// type, which does not have it.
    pub fn ext_type_implicit_call(&self, value: ExprId) -> Option<(ClassId, MemberRef)> {
        let (class, f) = self.ext_type_call_member(self.ext_type_of_expr(value)?)?;
        (!self.ctx.is_js_member(f)).then_some((class, MemberRef::Function(f)))
    }

    /// The tear-off of the `call` of `value`, whose static type is an extension
    /// type, for a context that expects a function. `None` when no extension
    /// type declares it: the `call` is that of a class it implements.
    pub(crate) fn ext_type_call_tearoff(&mut self, js: &Js, value: ExprId) -> Option<(Js, Ty)> {
        let ty = self.ext_type_of_expr(value)?;
        self.ext_type_call_of(js, ty)
    }

    /// [`Self::ext_type_call_tearoff`] of the value `js` of static type `t`.
    pub(crate) fn ext_type_call_of_type(&mut self, js: &Js, t: TypeId) -> Option<(Js, Ty)> {
        let ty = self.nominal_extension_type(t)?;
        self.ext_type_call_of(js, ty)
    }

    /// The tear-off of the `call` of `js`, of the extension type `ty`.
    fn ext_type_call_of(&mut self, js: &Js, ty: Ty) -> Option<(Js, Ty)> {
        let (class, f) = self.ext_type_call_member(ty.clone())?;
        Some(self.ext_type_read_on(js, Some(ty), class, MemberRef::Function(f)))
    }

    /// The `call` that the extension type `ty`, or one it implements, declares.
    fn ext_type_call_member(&self, ty: Ty) -> Option<(ClassId, FunctionElementId)> {
        let call = self.ctx.sym("call")?;
        let (class, f) = self
            .ext_type_and_supers(ty)
            .into_iter()
            .find_map(|(c, _)| {
                let members = &self.ctx.program.class(c).instance_members;
                members.get(&call).map(|f| (c, *f))
            })?;
        matches!(
            self.ctx.program.function(f).kind,
            FunctionKind::Function | FunctionKind::Getter
        )
        .then_some((class, f))
    }

    /// The extension whose `call` the invocation `node` of `value` runs, when the
    /// type that the emitter has for `value` does not say it: that of `Ext(x)(…)`,
    /// or the one that the common resolution found for an extension type
    /// without a `call`, which [`Ty`] erases.
    pub fn implicit_call_extension(
        &self,
        node: ExprId,
        value: ExprId,
    ) -> Option<dartforge_elements::model::ExtensionId> {
        if let Some((extension, _)) = self.explicit_extension(value) {
            return Some(extension);
        }
        match self.common_resolution(node)? {
            Resolved::ExtensionMember { extension, member }
                if Some(self.ctx.program.function(*member).name) == self.ctx.sym("call") =>
            {
                Some(*extension)
            }
            _ => None,
        }
    }

    /// The call `node` has [`UnitBodyTypes::called_values`].
    pub(crate) fn goes_through_getters(&self, node: ExprId) -> bool {
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize);
        unit.is_some_and(|u| u.called_values.contains_key(&node))
    }

    /// The call `value(…)` through [`UnitBodyTypes::called_values`]: reads the `call` of
    /// each value and calls the last one. What the last getter of a class gives, and what
    /// comes after it, is read after the arguments, as in dart2js and in the DDC
    /// (`_finishFieldGetterInvocation`, 3.14.5 `inference_visitor_base.dart:3285`).
    pub(crate) fn emit_call_through_getters(
        &mut self,
        node: ExprId,
        target: ExprId,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> Option<(Js, Ty, Vec<Guard>)> {
        let ctx = self.ctx;
        let unit = ctx.bodies.units.get(self.unit.0 as usize)?;
        let called = unit.called_values.get(&node)?;
        let program = ctx.program;
        let outer = self.before_read.take();
        let (mut value, _, guards) = if called.after_arguments == Some(0) {
            self.emit_called_value(target, arguments)
        } else {
            self.emit_target(target)
        };
        let mut result = None;
        for (i, v) in called.values.iter().enumerate() {
            let ty = ctx.ty_of(v.ty).subst_prop(&self.shared_params);
            if called.after_arguments == Some(i + 1) {
                value = self.hold_object(value, (i == 0).then_some(target), arguments);
            }
            let (js, ty) = match &v.call {
                Some(Resolved::ExtensionMember { extension, .. }) => {
                    let site = ExtensionSite::Called(node, i);
                    self.forced_ext = Some(ExtensionAccess(*extension, site));
                    if v.is_method(program) {
                        self.emit_method_call(&value, &ty, "call", arguments, expected, false, None)
                    } else {
                        let read = self.try_extension_get(&value, &ty, "call");
                        value = read.expect("getter of the extension").0;
                        continue;
                    }
                }
                Some(call @ Resolved::Member { class, member, .. })
                    if call.is_extension_member(program) =>
                {
                    let receiver = self.nominal_extension_type(v.ty);
                    if !v.is_method(program) {
                        value = self.ext_type_read_on(&value, receiver, *class, *member).0;
                        continue;
                    }
                    match self.resolved_ext_type_member(call) {
                        Some((owner, member)) => self.ext_type_call_on(
                            &value, receiver, owner, member, None, arguments, expected,
                        ),
                        // An `external` method is the one of the JavaScript object.
                        None => self.emit_fn_value_call(&value, &ty, arguments, expected),
                    }
                }
                Some(_) => {
                    let object = if matches!(ty, Ty::Param { .. }) {
                        ctx.resolve_param_bound(&ty)
                    } else {
                        ty
                    };
                    let nominal = self.nominal_extension_type(v.ty);
                    if !v.is_method(program) {
                        let (read, seen) = self.emit_member_get(&value, &object, "call", None);
                        value = self
                            .seen_value_check(read, None, nominal, &object, "call", &seen, true);
                        continue;
                    }
                    let (js, seen) = self.emit_fn_value_call(&value, &object, arguments, expected);
                    let js = self.seen_value_check(
                        js,
                        Some(node),
                        nominal,
                        &object,
                        "call",
                        &seen,
                        false,
                    );
                    (js, seen)
                }
                None => self.emit_fn_value_call(&value, &ty, arguments, expected),
            };
            result = Some((js, ty));
        }
        let (js, ty) = result.expect("the last value is called");
        Some((self.after_arguments(js, outer), ty, guards))
    }

    /// Type arguments of `owner` as seen on the receiver: from the static type
    /// (shared inference) of `recv`, or the parameters themselves when the
    /// receiver is the implicit `this` of a member. Returns the recipes and the
    /// substitution of `owner`'s parameters.
    fn receiver_type_args(
        &self,
        recv: Option<ExprId>,
        owner: ClassId,
    ) -> (Vec<String>, HashMap<u32, Ty>) {
        let receiver = self.extension_receiver_type(recv);
        self.owner_type_args(receiver, owner)
    }

    /// The member `name` of each class that the extension type `receiver`, or one it
    /// implements, shows: the same object, with the type arguments of the
    /// `implements` and not those of the representation.
    pub(crate) fn shown_members(&self, receiver: Ty, name: &str) -> Vec<crate::ctx::Member> {
        let mut members = Vec::new();
        for (c, args) in self.ext_type_and_supers(receiver) {
            let params = &self.ctx.class_params[c.0 as usize];
            let subst: HashMap<u32, Ty> = params.iter().map(|p| p.id).zip(args).collect();
            for &i in self.ctx.outline.classes[c.0 as usize].interfaces.iter() {
                if matches!(self.ctx.table.get(i), Type::Interface { .. }) {
                    let shown = self.ctx.ty_of(i).subst_prop(&subst);
                    members.extend(self.ctx.lookup_member(&shown, name, false, self.lib));
                }
            }
        }
        members
    }

    pub(crate) fn extension_receiver_type(&self, recv: Option<ExprId>) -> Option<Ty> {
        match recv {
            Some(r) => self.ext_type_of_expr(r),
            None => self
                .extension_type
                .map(|c| self.ctx.this_ty(c))
                .or_else(|| {
                    self.current_extension.and_then(|x| {
                        self.nominal_extension_type(self.ctx.outline.extensions[x.0 as usize].on)
                    })
                }),
        }
    }

    fn owner_type_args(
        &self,
        receiver: Option<Ty>,
        owner: ClassId,
    ) -> (Vec<String>, HashMap<u32, Ty>) {
        let params = &self.ctx.class_params[owner.0 as usize];
        if params.is_empty() {
            return (Vec::new(), HashMap::default());
        }
        let args = self.owner_args(receiver, owner);
        let subst: HashMap<u32, Ty> = params
            .iter()
            .zip(args.iter())
            .map(|(p, a)| (p.id, a.clone()))
            .collect();
        (args.iter().map(|a| self.rti(a)).collect(), subst)
    }

    pub(crate) fn owner_args(&self, receiver: Option<Ty>, owner: ClassId) -> Vec<Ty> {
        receiver
            .and_then(|t| {
                self.ext_type_and_supers(t)
                    .into_iter()
                    .find(|(c, _)| *c == owner)
            })
            .map(|(_, args)| args)
            .unwrap_or_else(|| vec![Ty::Dynamic; self.ctx.class_params[owner.0 as usize].len()])
    }

    /// (Erased) type of the representation of `c` with the given substitution.
    fn representation(&self, c: ClassId, subst: &HashMap<u32, Ty>) -> Ty {
        let params: Vec<Ty> = self.ctx.class_params[c.0 as usize]
            .iter()
            .map(|p| subst.get(&p.id).cloned().unwrap_or(Ty::Dynamic))
            .collect();
        self.ctx.erase_ext(c, &params).unwrap_or(Ty::Dynamic)
    }

    /// `recv.member` (getter, representation or method tear-off).
    pub fn ext_type_read(
        &mut self,
        recv: &Js,
        recv_e: Option<ExprId>,
        owner: ClassId,
        member: MemberRef,
    ) -> (Js, Ty) {
        self.ext_type_read_on(recv, self.extension_receiver_type(recv_e), owner, member)
    }

    pub(crate) fn ext_type_read_on(
        &mut self,
        recv: &Js,
        receiver: Option<Ty>,
        owner: ClassId,
        member: MemberRef,
    ) -> (Js, Ty) {
        let (targs, subst) = self.owner_type_args(receiver, owner);
        let fid = match member {
            MemberRef::Variable(v) if self.ctx.is_js_var(v) => {
                let name = self.name(self.ctx.program.variable(v).name).to_string();
                return self.external_ext_type_read(recv, owner, &subst, &name);
            }
            MemberRef::Variable(_) => {
                let ty = self.representation(owner, &subst);
                // A value of any other extension type already is a `ty` here.
                let value = match self.ctx.interop_ext_types.contains(&owner) {
                    true => self.trusted(recv, &ty),
                    false => recv.clone(),
                };
                return (value, ty);
            }
            MemberRef::Function(f) => f,
        };
        let mut f = self.ctx.program.function(fid);
        let mut fid = fid;
        // In a compound write (`x.s += 1`) the shared resolution of the target is
        // the setter; the read goes through the getter with the same name.
        if f.kind == FunctionKind::Setter {
            let name = self.name(f.name).trim_end_matches("_=").to_string();
            match self.ext_type_getter(owner, &name) {
                Some(g) => {
                    fid = g;
                    f = self.ctx.program.function(g);
                }
                None => return (Js::prim("null"), Ty::Dynamic),
            }
        }
        let name = self.name(f.name).to_string();
        if self.ctx.is_js_member(fid) {
            return self.external_ext_type_read(recv, owner, &subst, &name);
        }
        match f.kind {
            FunctionKind::Getter => {
                let ret = self
                    .ctx
                    .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type)
                    .subst_prop(&subst);
                let mut args = targs;
                args.push(recv.code.clone());
                (
                    Js::prim(format!(
                        "{}({})",
                        self.ext_type_function(owner, &instance_key(f.kind, &name)),
                        args.join(", ")
                    )),
                    ret,
                )
            }
            _ => self.extension_tearoff(
                recv,
                &self.ext_type_function(owner, &instance_key(f.kind, &name)),
                targs,
                fid,
                &subst,
            ),
        }
    }

    /// The `external` getter, or field, `name` of the interop extension type
    /// `owner`, read by a compound write through a setter with a body.
    fn external_ext_type_read(
        &mut self,
        recv: &Js,
        owner: ClassId,
        subst: &HashMap<u32, Ty>,
        name: &str,
    ) -> (Js, Ty) {
        let args = self.ctx.class_params[owner.0 as usize]
            .iter()
            .map(|p| subst.get(&p.id).cloned().unwrap_or(Ty::Dynamic))
            .collect();
        let ty = value_ty(self.ctx, owner, args);
        self.emit_member_get(recv, &ty, name, None)
    }

    /// The function of the instance member `key` ([`instance_key`]) of `owner`:
    /// a property of the support object or, for a type of the SDK that DDC
    /// compiled (the development profile), its top-level function
    /// (`js_interop['JSSymbol|get#key']`).
    fn ext_type_function(&self, owner: ClassId, key: &str) -> String {
        if let Some(f) = self.ddc_ext_type_function(owner, key.trim_start_matches('#')) {
            return f;
        }
        format!("{}[{}]", self.class_ref(owner), js::string_literal(key))
    }

    /// The top-level function DDC compiled for the member `key` of `c`, when `c`
    /// is an extension type of the SDK and the SDK module is DDC's.
    pub fn ddc_ext_type_function(&self, c: ClassId, key: &str) -> Option<String> {
        let lib = self.ctx.lib_of_class(c);
        (self.ctx.sdk.is_none()
            && self.ctx.libs[lib.0 as usize].is_sdk
            && self.ctx.program.class(c).kind == ClassKind::ExtensionType)
            .then(|| {
                let name = format!("{}|{key}", self.ctx.class_name(c));
                format!("{}[{}]", self.lib_var(lib), js::string_literal(&name))
            })
    }

    /// Tear-off of an extension type instance method: a closure that fixes the
    /// receiver (evaluated once) and forwards the arguments to the support function.
    pub(crate) fn extension_tearoff(
        &mut self,
        recv: &Js,
        function: &str,
        mut targs: Vec<String>,
        fid: FunctionElementId,
        subst: &HashMap<u32, Ty>,
    ) -> (Js, Ty) {
        let ty = self.ctx.fn_ty(fid).subst_prop(subst);
        let own: Vec<(u32, String)> = match &ty {
            Ty::Fn { type_params, .. } => (type_params.iter().enumerate())
                .map(|(i, p)| (p.id, format!("t$m{i}")))
                .collect(),
            _ => Vec::new(),
        };
        let scope = self.fn_type_params.len();
        self.fn_type_params.extend(own.iter().cloned());
        let checks = self.tear_off_checks(&ty, &own, &|i| format!("t$args[{i}]"));
        self.fn_type_params.truncate(scope);
        let js = match &ty {
            Ty::Fn { type_params, .. } if !type_params.is_empty() || !checks.is_empty() => {
                // Capture the receiver outside the generic method's argument list.
                let params: Vec<_> = (0..type_params.len()).map(|i| format!("t$m{i}")).collect();
                targs.extend(params.iter().cloned());
                targs.push("t$recv".into());
                targs.push("...t$args".into());
                let call = format!("{function}({})", targs.join(", "));
                let mut all = params;
                all.push("...t$args".into());
                format!(
                    "(t$recv => ({}) => {})({})",
                    all.join(", "),
                    arrow_body(&checks, &call),
                    recv.at(P_ASSIGN)
                )
            }
            _ => {
                targs.push(recv.at(P_ASSIGN).into_owned());
                format!("{function}.bind(null, {})", targs.join(", "))
            }
        };
        (self.tearoff_static(&js, &ty), ty)
    }

    /// `recv.member(args)`: method or operator through the support function; a
    /// getter or a representation calls the value read, which has the type of `callee`,
    /// the expression `recv.member`, where the program promoted it.
    pub fn ext_type_call(
        &mut self,
        recv: &Js,
        recv_e: Option<ExprId>,
        owner: ClassId,
        member: MemberRef,
        callee: Option<ExprId>,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Js, Ty) {
        let receiver = self.extension_receiver_type(recv_e);
        self.ext_type_call_on(recv, receiver, owner, member, callee, arguments, expected)
    }

    /// [`Self::ext_type_call`] of `recv`, whose static type is the extension type
    /// `receiver`.
    fn ext_type_call_on(
        &mut self,
        recv: &Js,
        receiver: Option<Ty>,
        owner: ClassId,
        member: MemberRef,
        callee: Option<ExprId>,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Js, Ty) {
        let fid = match member {
            MemberRef::Function(f)
                if !matches!(self.ctx.program.function(f).kind, FunctionKind::Getter) =>
            {
                f
            }
            _ => {
                let (g, gty) = self.ext_type_read_on(recv, receiver, owner, member);
                let gty = match callee {
                    Some(e) => self.called_ty(e, gty),
                    None => gty,
                };
                return self.emit_fn_value_call(&g, &gty, arguments, expected);
            }
        };
        let (targs, subst) = self.owner_type_args(receiver, owner);
        let f = self.ctx.program.function(fid);
        let key = instance_key(f.kind, self.name(f.name));
        let fty = self.ctx.fn_ty(fid).subst_prop(&subst);
        let (args, ret, mtargs) = self.emit_args_for(&fty, arguments, expected);
        let mut all = targs;
        all.extend(mtargs);
        all.push(recv.code.clone());
        all.extend(args);
        (
            Js::prim(format!(
                "{}({})",
                self.ext_type_function(owner, &key),
                all.join(", ")
            )),
            ret,
        )
    }

    /// Instance operator (`a + b`, `-a`, `a[i]`) with already emitted operands.
    pub fn ext_type_operator(
        &mut self,
        recv: &Js,
        recv_e: Option<ExprId>,
        owner: ClassId,
        fid: FunctionElementId,
        operands: &[Js],
    ) -> (Js, Ty) {
        self.ext_type_operator_on(
            recv,
            self.extension_receiver_type(recv_e),
            owner,
            fid,
            operands,
        )
    }

    pub(crate) fn ext_type_operator_on(
        &mut self,
        recv: &Js,
        receiver: Option<Ty>,
        owner: ClassId,
        fid: FunctionElementId,
        operands: &[Js],
    ) -> (Js, Ty) {
        let (targs, subst) = self.owner_type_args(receiver, owner);
        let f = self.ctx.program.function(fid);
        let ret = match self.ctx.fn_ty(fid).subst_prop(&subst) {
            Ty::Fn { ret, .. } => *ret,
            _ => Ty::Dynamic,
        };
        if self.ctx.is_js_member(fid) {
            match (self.name(f.name), operands) {
                ("[]", [idx]) => {
                    return self.js_index_get(recv, idx, &crate::ctx::MemberKind::Method(fid), ret);
                }
                ("[]=", [idx, value]) => return (Self::js_index_set(recv, idx, value), ret),
                _ => {}
            }
        }
        let key = instance_key(f.kind, self.name(f.name));
        let mut all = targs;
        all.push(recv.code.clone());
        all.extend(operands.iter().map(|o| o.code.clone()));
        (
            Js::prim(format!(
                "{}({})",
                self.ext_type_function(owner, &key),
                all.join(", ")
            )),
            ret,
        )
    }

    /// Type of parameter `i` of an extension type member (context of an
    /// operator's operand), with the receiver's type arguments.
    pub fn ext_type_param(
        &self,
        recv_e: Option<ExprId>,
        owner: ClassId,
        fid: FunctionElementId,
        i: usize,
    ) -> Option<Ty> {
        let (_, subst) = self.receiver_type_args(recv_e, owner);
        match self.ctx.fn_ty(fid).subst_prop(&subst) {
            Ty::Fn { pos, opt, .. } => pos.iter().chain(opt.iter()).nth(i).cloned(),
            _ => None,
        }
    }

    /// `recv.name = v` through an extension type setter. The value of the
    /// expression is `v` (the setter's support function does not return it), kept
    /// in a temporary after the receiver is evaluated.
    pub fn ext_type_write(
        &mut self,
        recv: &Js,
        recv_e: Option<ExprId>,
        owner: ClassId,
        fid: FunctionElementId,
        v: &Js,
        vty: &Ty,
    ) -> (Js, Ty) {
        let (targs, _) = self.receiver_type_args(recv_e, owner);
        let f = self.ctx.program.function(fid);
        let key = instance_key(
            FunctionKind::Setter,
            self.name(f.name).trim_end_matches("_="),
        );
        if self.ctx.is_js_member(fid) {
            // The `external` setter of a getter with a body.
            let name = self.name(f.name).trim_end_matches("_=").to_string();
            let name = self
                .ctx
                .js_interop_member_name(&crate::ctx::MemberKind::Setter(fid), &name);
            return (
                Js::new(
                    format!(
                        "{}{} = {}",
                        recv.at(P_PRIMARY),
                        js::path_access(&name),
                        v.at(P_ASSIGN)
                    ),
                    P_ASSIGN,
                ),
                vty.clone(),
            );
        }
        let t = self.temp();
        let mut all = targs;
        all.push(recv.code.clone());
        all.push(format!("{t} = {}", v.at(P_ASSIGN)));
        (
            Js::new(
                format!(
                    "({}({}), {t})",
                    self.ext_type_function(owner, &key),
                    all.join(", ")
                ),
                P_PRIMARY,
            ),
            vty.clone(),
        )
    }

    /// The instance getter `name` of `owner`.
    pub fn ext_type_getter(&self, owner: ClassId, name: &str) -> Option<FunctionElementId> {
        let f = *self
            .ctx
            .program
            .class(owner)
            .instance_members
            .get(&self.ctx.sym(name)?)?;
        (self.ctx.program.function(f).kind == FunctionKind::Getter).then_some(f)
    }

    /// The instance operator `op` (`[]`, `[]=`) of `owner`.
    pub fn ext_type_operator_fn(&self, owner: ClassId, op: &str) -> Option<FunctionElementId> {
        self.ctx
            .program
            .class(owner)
            .instance_members
            .get(&self.ctx.sym(op)?)
            .copied()
    }

    /// The instance setter `name` of `owner` (or of an extension type it
    /// implements), for a write whose shared resolution points to the getter with
    /// the same name.
    pub fn ext_type_setter(&self, owner: ClassId, name: &str) -> Option<FunctionElementId> {
        let sym = self.ctx.sym(&format!("{name}_="))?;
        let f = *self.ctx.program.class(owner).instance_members.get(&sym)?;
        (self.ctx.program.function(f).kind == FunctionKind::Setter).then_some(f)
    }

    /// Construction `E.name(args)` (or `E(args)`) of an erased extension type.
    /// The primary constructor is the value of the argument; the others are the
    /// support function, with the type arguments (explicit or inferred from the
    /// arguments) in front.
    pub fn ext_type_construct(
        &mut self,
        c: ClassId,
        class_args: Vec<Ty>,
        explicit_args: bool,
        ctor_name: &str,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Js, Ty) {
        let params = self.ctx.class_params[c.0 as usize].clone();
        // `E<int>(x)` as a call has its type arguments, written or inferred, in
        // the instantiation the common inference recorded.
        let common = if explicit_args || params.is_empty() {
            None
        } else {
            self.common_instantiation(arguments, params.len())
        };
        let explicit_args = explicit_args || common.is_some();
        let class_args = common.unwrap_or(class_args);
        let explicit: HashMap<u32, Ty> = if explicit_args {
            params
                .iter()
                .zip(class_args.iter())
                .map(|(p, a)| (p.id, a.clone()))
                .collect()
        } else {
            HashMap::default()
        };
        if primary_constructor_name(self.ctx, c).as_deref() == Some(ctor_name) {
            // The argument's context is the representation only when it does not
            // depend on type arguments still to be inferred.
            let rep = if explicit_args || params.is_empty() {
                Some(self.representation(c, &explicit))
            } else {
                None
            };
            let Some(a) = arguments.args.first() else {
                return (Js::prim("null"), Ty::Dynamic);
            };
            let (js, ty) = self.emit_expr(a.value, rep.as_ref());
            let ty = if self.ctx.is_js_class(c) {
                let args = match &rep {
                    Some(_) => params
                        .iter()
                        .map(|p| explicit.get(&p.id).cloned().unwrap_or(Ty::Dynamic))
                        .collect(),
                    None => self.ctx.default_arguments(&params, |_| false),
                };
                value_ty(self.ctx, c, args)
            } else {
                rep.unwrap_or(ty)
            };
            return (js, ty);
        }
        let key = if ctor_name.is_empty() {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(ctor_name)
        };
        let Some(fid) = key.and_then(|k| self.ctx.program.class(c).constructors.get(&k).copied())
        else {
            return (Js::prim("null"), Ty::Dynamic);
        };
        let ctor_fn = match self.ctx.fn_ty(fid) {
            Ty::Fn {
                ret,
                pos,
                opt,
                named,
                nullable,
                ..
            } => Ty::Fn {
                type_params: vec![],
                ret,
                pos,
                opt,
                named,
                nullable,
            },
            t => t,
        };
        let free: Vec<u32> = params.iter().map(|p| p.id).collect();
        let mut subst = explicit;
        let arg_js = if explicit_args || params.is_empty() {
            self.emit_args_infer(
                &ctor_fn.subst(&subst),
                arguments,
                &[],
                &mut HashMap::default(),
                expected,
            )
            .0
        } else {
            let (a, _) = self.emit_args_infer(&ctor_fn, arguments, &free, &mut subst, None);
            self.constrain_by_bounds(&params, &free, &mut subst);
            a
        };
        let mut all: Vec<String> = Vec::new();
        let defaults = self.ctx.default_arguments(&params, |_| false);
        for (p, default) in params.iter().zip(defaults) {
            let t = subst.get(&p.id).cloned().unwrap_or(default);
            subst.insert(p.id, t.clone());
            all.push(self.rti(&t));
        }
        let args: Vec<Ty> = params
            .iter()
            .map(|p| subst.get(&p.id).cloned().unwrap_or(Ty::Dynamic))
            .collect();
        let ty = if self.ctx.interop_ext_types.contains(&c) {
            Ty::Iface {
                class: c,
                args,
                nullable: false,
            }
        } else {
            value_ty(self.ctx, c, args)
        };
        let (callee, external) = self.ext_type_constructor_ref(c, ctor_name, Some(fid));
        if external {
            all.clear();
        }
        all.extend(arg_js);
        (Js::prim(format!("{callee}({})", all.join(", "))), ty)
    }

    /// What constructor `name` of the extension type `c` is called through: the
    /// function of the support object; for a type of `dart:js_interop` in the
    /// development profile, the top-level function DDC compiled
    /// (`js_interop['JSObject|constructor#']`); and for an `external` one of
    /// those (`JSArray.withLength`), `new` on the JS class. `bool`: it is
    /// `external`, so it takes no type arguments.
    fn ext_type_constructor_ref(
        &mut self,
        c: ClassId,
        name: &str,
        fid: Option<FunctionElementId>,
    ) -> (String, bool) {
        let lib = self.ctx.lib_of_class(c);
        let is_sdk = self.ctx.libs[lib.0 as usize].is_sdk;
        if is_sdk && fid.is_some_and(|f| self.ctx.program.function(f).external) {
            let class = self
                .ctx
                .js_annotation_name(c)
                .unwrap_or_else(|| self.ctx.class_name(c).to_string());
            return (format!("new dart.global{}", js::prop_access(&class)), true);
        }
        if let Some(f) = self.ddc_ext_type_function(c, &format!("constructor#{name}")) {
            return (f, false);
        }
        (
            format!("{}.{}", self.class_ref(c), constructor_js_name(name)),
            false,
        )
    }

    /// Redirect with an extension type at either end. Its constructor takes the
    /// type arguments individually, while a class uses one interface RTI.
    pub(crate) fn extension_redirect_body(
        &mut self,
        redir: &ast::RedirectTarget,
    ) -> Option<String> {
        let ctx = self.ctx;
        let unit = self.unit;
        let (tc, name) = dartforge_types::redirection::aliased_class_and_constructor(
            ctx.program,
            ctx.outline,
            ctx.table,
            unit,
            redir,
        )?;
        if self.extension_type.is_none() && ctx.program.class(tc).kind != ClassKind::ExtensionType {
            return None;
        }

        let name = name.map(|n| ctx.name(n.sym)).unwrap_or("");
        let name = if name == "new" { "" } else { name };
        let key = if name.is_empty() {
            ctx.empty_sym
        } else {
            ctx.sym(name)
        };
        let fid = key.and_then(|k| ctx.program.class(tc).constructors.get(&k).copied());
        let resolved = ctx.bodies.units[unit.0 as usize]
            .redirect_types
            .get(&redir.ty);
        let args: Vec<_> = match resolved.map(|t| ctx.table.get(*t)) {
            Some(Type::Interface { args, .. } | Type::ExtensionType { args, .. }) => {
                args.iter().map(|a| ctx.ty_of(*a)).collect()
            }
            _ => match &self.ast().ty(redir.ty).kind {
                ast::TypeKind::Named { args, .. } if !args.is_empty() => {
                    args.iter().map(|a| self.resolve_type(*a)).collect()
                }
                _ => ctx.this_ty_default(tc).args().to_vec(),
            },
        };
        let mut forwarded = Vec::new();
        let callee = if has_support_constructor(ctx, tc, name) {
            let (callee, external) = self.ext_type_constructor_ref(tc, name, fid);
            if !external {
                forwarded.extend(args.iter().map(|t| self.rti(t)));
            }
            callee
        } else if ctx.is_js_class(tc) && fid.is_some_and(|f| ctx.program.function(f).external) {
            format!(
                "{}[{}]",
                self.class_ref(tc),
                js::string_literal(&format!("_#{}#tearOff", constructor_js_name(name)))
            )
        } else {
            if ctx.requires_rti(tc) {
                forwarded.push(self.rti(&Ty::Iface {
                    class: tc,
                    args,
                    nullable: false,
                }));
            }
            let new = if fid.is_some_and(|f| ctx.program.function(f).factory) {
                ""
            } else {
                "new "
            };
            format!(
                "{new}{}{}",
                self.class_ref(tc),
                js::prop_access(&constructor_js_name(name))
            )
        };
        forwarded.push("...t$args".into());
        let check = self.redirect_check(redir);
        Some(format!("{check}return {callee}({});", forwarded.join(", ")))
    }

    /// The signature before substituting the type arguments of the extension type.
    pub(crate) fn ext_ctor_signature(&self, c: ClassId, name: &str) -> Option<Ty> {
        if primary_constructor_name(self.ctx, c).as_deref() == Some(name) {
            let rep = self.ctx.var_ty(self.ctx.program.class(c).representation?);
            return Some(Ty::Fn {
                type_params: vec![],
                ret: Box::new(rep.clone()),
                pos: vec![rep],
                opt: vec![],
                named: vec![],
                nullable: false,
            });
        }
        let key = if name.is_empty() {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(name)
        }?;
        let fid = *self.ctx.program.class(c).constructors.get(&key)?;
        Some(self.ctx.fn_ty(fid))
    }

    /// Tear-off of a primary, generative or factory extension type constructor.
    pub fn ext_type_ctor_tearoff(
        &mut self,
        c: ClassId,
        targs: Vec<Ty>,
        name: &str,
    ) -> Option<(Js, Ty)> {
        let name = if name == "new" { "" } else { name };
        let sig = self.ext_ctor_signature(c, name)?;
        if !self.ctx.class_params[c.0 as usize].is_empty() {
            let (generic, ty) = self.generic_ctor_tearoff(c, sig, name, true);
            if targs.is_empty() {
                return Some((generic, ty));
            }
            let rtis: Vec<_> = targs.iter().map(|t| self.rti(t)).collect();
            let constant = !targs.iter().any(Ty::mentions_params);
            let code = self.instantiation(&generic, &rtis, constant);
            let ty = ty.instantiate_function(&targs);
            return Some((Js::prim(code), ty));
        }
        let (callee, external) = self.support_ctor_ref(c, name);
        let ty = match sig {
            Ty::Fn {
                pos,
                opt,
                named,
                nullable,
                ..
            } => Ty::Fn {
                type_params: vec![],
                ret: Box::new(value_ty(self.ctx, c, Vec::new())),
                pos,
                opt,
                named,
                nullable,
            },
            other => other,
        };
        let function = if external {
            format!("((...a) => {callee}(...a))")
        } else {
            let checks = self.tear_off_checks(&ty, &[], &|i| format!("args[{i}]"));
            if !checks.is_empty() {
                let body = arrow_body(&checks, &format!("{callee}(...args)"));
                let code = format!("dart.fn((...args) => {body}, {})", self.rti(&ty));
                let class = self.ctx.class_name(c).to_string();
                let library = self.ctx.lib_of_class(c);
                return Some((self.constant_tear_off(library, &class, name, &code), ty));
            }
            callee
        };
        Some((self.tearoff_static(&function, &ty), ty))
    }

    pub(crate) fn support_ctor_ref(&mut self, c: ClassId, name: &str) -> (String, bool) {
        let key = if name.is_empty() {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(name)
        };
        let fid = key.and_then(|k| self.ctx.program.class(c).constructors.get(&k).copied());
        self.ext_type_constructor_ref(c, name, fid)
    }
}

/// Emits the support object of an erased extension type (see the top of the
/// module).
pub(crate) fn emit_extension_type(ctx: &Ctx, m: &ModState, c: ClassId, w: &mut Writer) {
    let class = ctx.program.class(c);
    let Some(decl) = class.decl else { return };
    let unit = decl.unit;
    let DeclKind::ExtensionType(ed) = &ctx.program.unit(unit).ast.decl(decl.decl).kind else {
        return;
    };
    let lvar = ctx.libs[class.library.0 as usize].js_var.clone();
    let cname = ctx.class_name(c).to_string();
    let cref = format!("{lvar}.{cname}");
    let ast = &ctx.program.unit(unit).ast;
    let mut cw = Writer {
        indent: 1,
        ..Default::default()
    };
    let live = |f: FunctionElementId| ctx.fn_state(f) != crate::filter::State::Dead;
    let pruned = |f: FunctionElementId| ctx.fn_state(f) == crate::filter::State::Stub;
    let mut static_fields = Vec::new();
    // The primary constructor: identity.
    {
        let primary = ed
            .constructor
            .map(|n| ctx.name(n.sym).to_string())
            .unwrap_or_default();
        // A type parameter may have any name, and two parameters cannot share one.
        let (e, mut ps, _) = member_emitter(ctx, m, c, unit);
        let value = e.free_name("v".into());
        ps.push(value.clone());
        cw.line(&format!(
            "static {}({}) {{ return {value}; }}",
            js::prop_key(&constructor_js_name(&primary)),
            ps.join(", ")
        ));
    }
    for &mid in &ed.members {
        let mem = ast.member(mid);
        match &mem.kind {
            MemberKind::Method(afid) => {
                let af = ast.function(*afid);
                if af.external {
                    continue;
                }
                let Some(fname) = af.name else { continue };
                let mut name = ctx.name(fname.sym).to_string();
                if af.kind == ast::FunctionKind::Operator
                    && name == "-"
                    && af.parameters.as_ref().is_some_and(|p| p.is_empty())
                {
                    name = "unary-".to_string();
                }
                let key = if af.kind == ast::FunctionKind::Setter {
                    format!("{name}_=")
                } else {
                    name.clone()
                };
                let map = if af.static_ {
                    &class.static_members
                } else {
                    &class.instance_members
                };
                let Some(feid) = ctx.sym(&key).and_then(|s| map.get(&s).copied()) else {
                    continue;
                };
                if !live(feid) {
                    continue;
                }
                let f = ctx.program.function(feid);
                if f.abstract_ {
                    continue;
                }
                let head = if af.static_ {
                    let sk = js::prop_key(&static_member_name(&name));
                    match af.kind {
                        ast::FunctionKind::Getter => format!("static get {sk}"),
                        ast::FunctionKind::Setter => format!("static set {sk}"),
                        _ => format!("static {sk}"),
                    }
                } else {
                    format!(
                        "static [{}]",
                        js::string_literal(&instance_key(f.kind, &name))
                    )
                };
                if pruned(feid) {
                    let r = js::string_literal(&ctx.pruned_label(class.library, Some(c), &name));
                    let text = match af.kind {
                        ast::FunctionKind::Getter if af.static_ => {
                            format!("{head}() {{ return dart_podado({r}); }}")
                        }
                        ast::FunctionKind::Setter if af.static_ => {
                            format!("{head}(v) {{ dart_podado({r}); }}")
                        }
                        _ => format!("{head}(...a) {{ return dart_podado({r}); }}"),
                    };
                    cw.line(&text);
                    continue;
                }
                let text = if af.static_ {
                    function_text(ctx, m, feid, Some(&head), Some(c), true, None).0
                } else {
                    member_text(ctx, m, c, feid, &head)
                };
                for line in text.lines() {
                    cw.line(line);
                }
            }
            MemberKind::Constructor(ctor) => {
                if ctor.external {
                    // `dart2js` refuses these tear-offs, so those of the
                    // SDK's types would only be bytes.
                    if ctx.is_js_class(c) && ctx.sdk_interop_lib != Some(class.library) {
                        cw.line(&external_constructor_tearoff(ctx, c, ctor));
                    }
                    continue;
                }
                let key = ast::constructor_key(ctor.name, ctx.interner);
                let Some(fid) = key.and_then(|s| class.constructors.get(&s).copied()) else {
                    continue;
                };
                if !live(fid) {
                    continue;
                }
                let text = constructor_text(ctx, m, c, unit, ctor, fid);
                for line in text.lines() {
                    cw.line(line);
                }
            }
            MemberKind::Field(_) => {}
        }
    }
    for &vid in &class.fields {
        let v = ctx.program.variable(vid);
        if v.static_ && !v.external && ctx.var_state(vid) != crate::filter::State::Dead {
            static_fields.push(vid);
        }
    }
    crate::emit_line!(w, "{cref} = class {cname} {{");
    w.push_raw(&cw.out);
    w.line("};");
    emit_static_fields(ctx, m, c, &cref, &static_fields, w);
}

/// `static ["_#name#tearOff"]` of an `external` constructor of an interop
/// extension type: `new` on the JS class, or the object literal of a
/// constructor with only named parameters.
fn external_constructor_tearoff(ctx: &Ctx, c: ClassId, ctor: &ast::Constructor) -> String {
    let name = constructor_js_name(ctor.name.map(|n| ctx.name(n.sym)).unwrap_or(""));
    let key = js::string_literal(&format!("_#{name}#tearOff"));
    if ctor.parameters.is_empty()
        || ctor
            .parameters
            .iter()
            .any(|p| p.kind != ast::ParameterKind::Named)
    {
        return format!(
            "static [{key}](...args) {{ return new {}(...args); }}",
            ctx.js_class_global(c)
        );
    }
    // Only the arguments given become properties.
    let copies: Vec<String> = ctor
        .parameters
        .iter()
        .filter_map(|p| p.name)
        .map(|n| {
            let n = ctx.name(n.sym);
            let k = ctx.named_key(n);
            format!(
                "if (opts && {}) o{} = opts{};",
                js::has_named("opts", &k),
                js::prop_access(n),
                js::prop_access(&k)
            )
        })
        .collect();
    format!(
        "static [{key}](opts) {{ let o = {{}}; {} return o; }}",
        copies.join(" ")
    )
}

/// The static fields of an extension type (erased or interop) on its support
/// object `cref`, or on the library object ([`crate::static_slots`]): lazy, like
/// those of a class.
pub(crate) fn emit_static_fields(
    ctx: &Ctx,
    m: &ModState,
    c: ClassId,
    cref: &str,
    static_fields: &[VariableId],
    w: &mut Writer,
) {
    let class = ctx.program.class(c);
    let lvar = &ctx.libs[class.library.0 as usize].js_var;
    let mut lazy: Vec<String> = Vec::new();
    let mut lazy_of_library: Vec<String> = Vec::new();
    for &vid in static_fields {
        let v = ctx.program.variable(vid);
        let name = static_member_name(ctx.name(v.name));
        let slot = ctx.static_slot(crate::ctx::MemberKind::Field(vid));
        let object: &str = if slot.is_some() { lvar } else { cref };
        let key = slot.unwrap_or(&name);
        let lazy = match slot {
            Some(_) => &mut lazy_of_library,
            None => &mut lazy,
        };
        if ctx.var_state(vid) == crate::filter::State::Stub {
            let r = js::string_literal(&ctx.pruned_label(class.library, Some(c), &name));
            lazy.push(format!(
                "get {}() {{ return dart_podado({r}); }}",
                js::prop_key(key)
            ));
            continue;
        }
        let VariableRef::Field {
            unit: fu,
            member,
            index,
        } = v.node
        else {
            continue;
        };
        let mem = ctx.program.unit(fu).ast.member(member);
        let MemberKind::Field(list) = &mem.kind else {
            continue;
        };
        let var = &list.variables[index];
        if v.late && var.initializer.is_none() {
            w.push_raw(&crate::module::late_static(
                ctx, m, vid, None, cref, &name, &name,
            ));
            continue;
        }
        let ty = ctx.var_ty(vid);
        let mut e = FnEmitter::new(ctx, m, fu, Some(c), true);
        e.in_const = v.const_;
        e.evaluated_once = true;
        let init = match var.initializer {
            Some(i) => {
                let (js, _) = e.emit_expr(i, Some(&ty));
                let pre = if e.temps.is_empty() {
                    String::new()
                } else {
                    format!("let {};\n", e.temps.join(", "))
                };
                format!("{pre}{}return {};", e.w.out, js.code)
            }
            None => "return null;".to_string(),
        };
        if crate::module::static_setter_beside(ctx, c, vid) {
            let getter = crate::module::getter_beside_setter(cref, &name, &init);
            w.line(&getter);
            continue;
        }
        if let Some(lit) = crate::module::eager_literal(ctx, &init, key) {
            w.line(&format!("{object}{} = {lit};", js::prop_access(key)));
            continue;
        }
        let mut entry = format!("get {}() {{\n{}\n}}", js::prop_key(key), indent(&init));
        if !v.final_ && !v.const_ {
            entry.push_str(&format!(",\nset {}(value) {{}}", js::prop_key(key)));
        }
        lazy.push(entry);
    }
    crate::module::define_lazy(w, cref, &lazy);
    crate::module::define_lazy(w, lvar, &lazy_of_library);
}

/// Emitter for a member (instance member or constructor) of `c`: the type
/// parameters of `c` in scope as function parameters, and the statics of `c`
/// reachable without qualification. Returns the parameters' JS names and the
/// parameters as types (the arguments of the type of `this`).
fn member_emitter<'m, 'a>(
    ctx: &'m Ctx<'a>,
    m: &'m ModState,
    c: ClassId,
    unit: dartforge_elements::model::UnitId,
) -> (FnEmitter<'m, 'a>, Vec<String>, Vec<Ty>) {
    let mut e = FnEmitter::new(ctx, m, unit, None, true);
    e.extension_type = Some(c);
    let mut tps = Vec::new();
    let mut params = Vec::new();
    for p in ctx.class_params[c.0 as usize].iter() {
        let jsn = e.type_param_js_name(&p.name);
        e.fn_type_params.push((p.id, jsn.clone()));
        tps.push(jsn);
        params.push(Ty::Param {
            id: p.id,
            name: p.name.clone(),
            nullable: false,
        });
    }
    (e, tps, params)
}

fn async_kind_of(m: ast::AsyncModifier) -> AsyncKind {
    match m {
        ast::AsyncModifier::None => AsyncKind::None,
        ast::AsyncModifier::Async => AsyncKind::Async,
        ast::AsyncModifier::AsyncStar => AsyncKind::AsyncStar,
        ast::AsyncModifier::SyncStar => AsyncKind::SyncStar,
    }
}

/// `static ["#m"](T…, M…, $this, params) { body }` of an instance member.
fn member_text(ctx: &Ctx, m: &ModState, c: ClassId, fid: FunctionElementId, head: &str) -> String {
    let f = ctx.program.function(fid);
    let FunctionRef::Function { unit, function } = f.node else {
        return String::new();
    };
    let af = ctx.program.unit(unit).ast.function(function);
    let (mut e, mut ps, params) = member_emitter(ctx, m, c, unit);
    let this_ty = value_ty(ctx, c, params);
    let data = &ctx.outline.functions[fid.0 as usize];
    for &pid in data.type_params.iter() {
        let p = ctx.ty_param_of(pid);
        let jsn = e.type_param_js_name(&p.name);
        e.fn_type_params.insert(0, (p.id, jsn.clone()));
        ps.push(jsn);
    }
    let kind = async_kind_of(af.modifier);
    let ret_ty = ctx.ty_of(data.return_type);
    e.async_kind = kind;
    e.ret_ty = ret_ty.clone();
    ps.push("$this".into());
    e.extension_this = Some(this_ty.clone());
    if let Some(sym) = ctx.sym("this") {
        e.declare_js(sym, "$this".into(), this_ty);
    }
    let sig = ctx.fn_ty(fid);
    let params: &[ast::Parameter] = af.parameters.as_deref().unwrap_or(&[]);
    let (pjs, prologue, names) = e.declare_params_with_names(params, Some(&sig));
    let own = e.own_parameters(af, &names);
    if !pjs.is_empty() {
        ps.push(pjs);
    }
    e.emit_body(&af.body);
    let body = finish_body(&mut e);
    let head = format!("{head}({}) {{", ps.join(", "));
    e.wrap_async_head(kind, &head, &prologue, &own, &body, &ret_ty)
}

/// `static n(T…, params) { … }` of a constructor. The generative one computes the
/// representation into `$this` (initializing formal, initializer list or
/// `this(…)` redirection) and runs the body, which sees `this`; the factory is a
/// plain function that returns the value.
pub(crate) fn constructor_text(
    ctx: &Ctx,
    m: &ModState,
    c: ClassId,
    unit: dartforge_elements::model::UnitId,
    ctor: &ast::Constructor,
    fid: FunctionElementId,
) -> String {
    let (mut e, mut ps, params) = member_emitter(ctx, m, c, unit);
    let rep = ctx.erase_ext(c, &params).unwrap_or(Ty::Dynamic);
    let this_ty = value_ty(ctx, c, params);
    let name = constructor_js_name(ctor.name.map(|n| ctx.name(n.sym)).unwrap_or(""));
    if let Some(redir) = &ctor.redirect {
        let body = e.extension_redirect_body(redir).unwrap_or_default();
        ps.push("...t$args".into());
        return format!(
            "static {}({}) {{ {body} }}",
            js::prop_key(&name),
            ps.join(", ")
        );
    }
    let sig = ctx.fn_ty(fid);
    let (pjs, prologue) = e.declare_params(&ctor.parameters, Some(&sig));
    if !pjs.is_empty() {
        ps.push(pjs);
    }
    let head = format!("static {}({}) {{", js::prop_key(&name), ps.join(", "));
    if ctor.factory {
        e.ret_ty = this_ty.clone();
        e.emit_body(&ctor.body);
        let body = finish_body(&mut e);
        let own = OwnParameters::default();
        return e.wrap_async_head(AsyncKind::None, &head, &prologue, &own, &body, &this_ty);
    }
    // Generative. In an interop type (`package:web`), `this` is the extension
    // type itself: its `external` members, read and written through the
    // implicit `this` in the body, are property accesses on `$this`.
    e.extension_this = Some(this_ty.clone());
    if let Some(sym) = ctx.sym("this") {
        e.declare_js(sym, "$this".into(), this_ty);
    }
    let mut body = Writer::default();
    body.line("let $this;");
    let rep_name = ctx
        .program
        .class(c)
        .representation
        .map(|v| ctx.program.variable(v).name);
    for p in ctor.parameters.iter() {
        if p.this_ && p.name.map(|n| n.sym) == rep_name {
            if let Some(l) = p.name.and_then(|n| e.param_local(n)) {
                crate::emit_line!(body, "$this = {};", l.js);
            }
        }
    }
    for init in ctor.initializers.iter() {
        match init {
            ast::Initializer::Field { value, .. } => {
                let (js, _) = e.emit_expr(*value, Some(&rep));
                flush_stmts(&mut e, &mut body);
                crate::emit_line!(body, "$this = {};", js.code);
            }
            ast::Initializer::Redirect {
                constructor,
                arguments,
                ..
            } => {
                let n = ast::constructor_key(*constructor, ctx.interner);
                let n = n.map_or("", |k| ctx.name(k));
                let args: Vec<Ty> = ctx.class_params[c.0 as usize]
                    .iter()
                    .map(|p| Ty::Param {
                        id: p.id,
                        name: p.name.clone(),
                        nullable: false,
                    })
                    .collect();
                let (js, _) = e.ext_type_construct(c, args, true, n, arguments, None);
                flush_stmts(&mut e, &mut body);
                crate::emit_line!(body, "$this = {};", js.code);
            }
            ast::Initializer::Assert { .. } if e.ctx.filter.is_some_and(|f| !f.keep_asserts()) => {}
            ast::Initializer::Assert {
                condition, message, ..
            } => {
                let cjs = e.emit_cond(*condition).0.code;
                let msg = message
                    .map(|mm| e.emit_expr(mm, None).0.code)
                    .unwrap_or("null".into());
                flush_stmts(&mut e, &mut body);
                crate::emit_line!(
                    body,
                    "if (!({cjs})) dart.assertFailed({msg}, null, 0, 0, \"\");"
                );
            }
            ast::Initializer::Super { .. } => {}
        }
    }
    // The body may contain `return;`: it runs in an arrow function, which sees `$this`.
    let has_body = match &ctor.body {
        ast::FunctionBody::Block(b) => !is_empty_block(ctx, unit, *b),
        ast::FunctionBody::Expression(_) => true,
        _ => false,
    };
    if has_body {
        e.emit_body(&ctor.body);
        let text = std::mem::take(&mut e.w.out);
        crate::emit_line!(body, "(() => {{");
        body.push_raw(&indent(&text));
        body.push_raw("\n");
        body.line("})();");
    }
    body.line("return $this;");
    let temps = if e.temps.is_empty() {
        String::new()
    } else {
        format!("let {};\n", e.temps.join(", "))
    };
    format!(
        "{head}\n{}{}{}}}",
        indent(&prologue),
        indent(&temps),
        indent(&body.out)
    )
}

/// The block body has no statements.
fn is_empty_block(ctx: &Ctx, unit: dartforge_elements::model::UnitId, b: ast::StmtId) -> bool {
    matches!(&ctx.program.unit(unit).ast.stmt(b).kind, ast::StmtKind::Block(s) if s.is_empty())
}
