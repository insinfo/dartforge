//! Expression emission.

use crate::body::{AsyncKind, FnEmitter, js_member_name, static_member_name};
use crate::ctx::{Member, MemberKind};
use crate::deferred::DEFERRED_CHECK;
use crate::js::{
    self, Js, P_ADD, P_AND, P_ASSIGN, P_BITAND, P_BITOR, P_BITXOR, P_COMMA, P_COND, P_EQ, P_MUL,
    P_OR, P_PRIMARY, P_REL, P_SHIFT, P_UNARY, P_YIELD,
};
use crate::ty::Ty;
use dartforge_elements::model::{
    ClassId, ClassKind, Element, ExtensionId, FunctionKind, LibraryId, VariableId,
};
use dartforge_frontend::ast::{
    self, AssignOp, BinaryOp, CollectionElement, ExprId, ExprKind, UnaryOp,
};
use dartforge_types::evaluated::{Evaluated, Place};
use dartforge_types::resolved::{MemberRef, Resolved, WrittenFunction};
use rustc_hash::FxHashMap as HashMap;

type ScoredExtensionMatch = (
    dartforge_elements::model::ExtensionId,
    dartforge_elements::model::FunctionElementId,
    HashMap<u32, Ty>,
    u32,
);
type AssignmentWriter<'m, 'a> = Box<dyn Fn(&mut FnEmitter<'m, 'a>, &Js) -> Js>;

pub(crate) use dartforge_types::resolved::ExtensionSite;

#[derive(Clone, Copy)]
pub(crate) struct ExtensionAccess(pub ExtensionId, pub ExtensionSite);

/// What a map spread passes to the `add` of its literal ahead of
/// `entries\u{0}map` (`emit_collection_element`): the literal adds the map
/// whole.
const MAP_SPREAD: char = '\u{1}';

impl Place for FnEmitter<'_, '_> {
    fn resolved(&self, e: ExprId) -> Option<&Resolved> {
        self.common_resolution(e)
    }

    fn names_constant_local(&self, name: dartforge_intern::SymbolId) -> bool {
        self.lookup_local(name).is_some_and(|l| l.constant)
    }

    fn closed_types(&self, types: &[ast::TypeId]) -> bool {
        (types.iter()).all(|&t| !self.resolve_type(t).mentions_params())
    }

    /// The dev compiler reads from its variable a constant that is an object or a text
    /// of 32 units or more (`shouldInlineConstant`, `dev_compiler/lib/src/kernel/constants.dart`).
    fn inlines(&self, e: ExprId) -> bool {
        use dartforge_types::const_eval::value::InstanceState;
        self.ctx.production()
            || (self.ctx.compilation_constant(self.unit, e)).is_some_and(|v| match &v.state {
                InstanceState::Bool(_) | InstanceState::Int(_) | InstanceState::Double(_) => true,
                InstanceState::Null { invalid } => !invalid,
                InstanceState::Str(_) => v.as_text().is_some_and(|text| text.len() < 32),
                _ => false,
            })
    }
}

/// The index of a compound assignment, evaluated once
/// ([`FnEmitter::emit_compound_index`]).
struct CompoundIndex {
    /// The variable that has the value.
    value: String,
    /// The one that has what `[]` takes.
    read: String,
    /// The function that `[]=` takes instead of the value, when it is converted with
    /// the write.
    function: Option<WrittenFunction>,
    /// The variable that has that function, converted before the read.
    written: Option<String>,
    /// The type that `[]=` still casts the index to.
    cast: Option<Ty>,
}

/// Null-shorting guard: `temp` receives `init`; if it is null, the chain evaluates to `null`.
#[derive(Clone, Debug)]
pub struct Guard {
    pub temp: String,
    pub init: String,
}

/// Resolved target of a simple identifier.
pub enum IdentTarget {
    Local(String, Ty),
    /// Instance member through the implicit `this`.
    ThisMember(Member),
    /// Static member of the enclosing class (or of a superclass).
    Static(ClassId, MemberKind),
    Element(Element),
    Prefix(dartforge_intern::SymbolId),
    TypeParam(Ty),
    /// Member of the implicit `$this` receiver of an extension.
    ExtThisMember(Member),
    /// Extension member applicable to `this`.
    ThisExt,
    /// Instance member of the extension itself (called with `$this`).
    ExtMember(
        dartforge_elements::model::ExtensionId,
        dartforge_elements::model::FunctionElementId,
    ),
    ExtStatic(
        dartforge_elements::model::ExtensionId,
        dartforge_elements::model::FunctionElementId,
    ),
    /// Static field of the extension itself.
    ExtField(dartforge_elements::model::ExtensionId, VariableId),
    Unknown,
}

impl<'m, 'a> FnEmitter<'m, 'a> {
    /// Resolves a simple identifier.
    pub fn resolve_ident(&self, sym: dartforge_intern::SymbolId) -> IdentTarget {
        if let Some(l) = self.lookup_local(sym) {
            return IdentTarget::Local(l.js.clone(), l.ty.clone());
        }
        let n = self.name(sym);
        if let Some(t) = self.type_param_by_name(n) {
            return IdentTarget::TypeParam(t);
        }
        if let Some(ext) = self.current_extension {
            let e = self.ctx.program.extension(ext);
            let setter = self.ctx.sym(&format!("{n}_="));
            let member = |m: &std::collections::HashMap<dartforge_intern::SymbolId, _>| {
                m.get(&sym)
                    .or_else(|| setter.and_then(|k| m.get(&k)))
                    .copied()
            };
            if self.extension_this.is_some()
                && let Some(fid) = member(&e.instance_members)
            {
                return IdentTarget::ExtMember(ext, fid);
            }
            if let Some(fid) = member(&e.static_members) {
                return IdentTarget::ExtStatic(ext, fid);
            }
            if let Some(v) = self.ctx.extension_field(ext, sym) {
                return IdentTarget::ExtField(ext, v);
            }
        }
        if let Some(t) = self.extension_this.clone() {
            if let Some(m) = self.ctx.lookup_member(&t, n, false, self.lib) {
                return IdentTarget::ExtThisMember(m);
            }
            if let Ty::Record { pos, named, .. } = &t {
                let is_field = dartforge_frontend::ast::record_position(n)
                    .is_some_and(|i| i <= pos.len())
                    || named.iter().any(|(k, _)| k == n);
                if is_field {
                    return IdentTarget::ExtThisMember(Member {
                        class: self.ctx.object.unwrap_or(ClassId(0)),
                        kind: MemberKind::Field(dartforge_elements::model::VariableId(0)),
                        subst: HashMap::default(),
                    });
                }
            }
            if self.find_extension_member(&t, n, false).is_some() {
                return IdentTarget::ExtThisMember(Member {
                    class: self.ctx.object.unwrap_or(ClassId(0)),
                    kind: MemberKind::Field(dartforge_elements::model::VariableId(0)),
                    subst: HashMap::default(),
                });
            }
        }
        // Statics of the extension type whose member is being emitted (instance
        // ones arrive through the common resolution, `crate::extension_type`).
        if let Some(c) = self.extension_type {
            if let Some(mk) = self
                .ctx
                .declared_static(c, n, false)
                .or_else(|| self.ctx.declared_static(c, n, true))
            {
                return IdentTarget::Static(c, mk);
            }
        }
        if let Some(c) = self.class {
            if !self.is_static {
                if let Some(m) = self
                    .ctx
                    .lookup_member(&self.ctx.this_ty(c), n, false, self.lib)
                {
                    return IdentTarget::ThisMember(m);
                }
            }
            // Statics of the class and its superclasses.
            let mut cur = Some(c);
            while let Some(k) = cur {
                if let Some(mk) = self.ctx.declared_static(k, n, false) {
                    return IdentTarget::Static(k, mk);
                }
                cur = self.ctx.superclass_of(k);
            }
            let class = self.ctx.program.class(c);
            if class.kind == ClassKind::Enum {
                if let Some(&vid) = class
                    .enum_constants
                    .iter()
                    .find(|v| self.ctx.program.variable(**v).name == sym)
                {
                    return IdentTarget::Static(c, MemberKind::Field(vid));
                }
            }
            if !self.is_static && self.ctx.program.lookup_in_unit(self.unit, sym).is_none() {
                if self
                    .find_extension_member(&self.ctx.this_ty(c), n, false)
                    .is_some()
                {
                    return IdentTarget::ThisExt;
                }
            }
        }
        if let Some(b) = self.ctx.program.lookup_in_unit(self.unit, sym) {
            if let Some(Element::Prefix(_, p)) = b.getter {
                return IdentTarget::Prefix(p);
            }
            if let Some(e) = b.getter {
                return IdentTarget::Element(e);
            }
            if let Some(e) = b.setter {
                return IdentTarget::Element(e);
            }
        }
        if self
            .ctx
            .program
            .prefixes_in_unit(self.unit)
            .contains_key(&sym)
        {
            return IdentTarget::Prefix(sym);
        }
        IdentTarget::Unknown
    }

    /// Target of the identifier `e` (named `sym`), read, called, written or
    /// used as a receiver, from the resolution of the common inference
    /// (`BodyTypes`, the same one the native backend consumes), which follows
    /// Dart's lexical scope: top-level element, local and parameter, type
    /// parameter, prefix, class member through the implicit `this` (instance
    /// or static, inherited or not, enum constant), member of the extension
    /// itself and of another extension applicable to `this`, static field of
    /// an extension. The emitter's own lookup ([`Self::resolve_ident`]) only
    /// decides what the common resolution did not record (a synthetic node,
    /// an extension's `this`, which the parser yields as an identifier) or
    /// what the emitter cannot access through the common identity (an
    /// extension receiver without a class, a dynamic member).
    /// Step 2 of the single source of inference (docs/INFERENCIA-JS-ALINHAMENTO.md).
    pub fn ident_target(&self, sym: dartforge_intern::SymbolId, e: ExprId) -> IdentTarget {
        let common = self
            .common_resolution(e)
            .and_then(|r| self.target_from_resolution(sym, r));
        self.count_target_origin(e, common.is_some());
        match common {
            Some(target) => target,
            None if self.names_a_core_type(sym, e) => IdentTarget::Unknown,
            None => self.resolve_ident(sym),
        }
    }

    /// Whether `e` is the type literal `dynamic` or `Never`, which inference leaves
    /// without a resolution: no member with that name is in its scope.
    fn names_a_core_type(&self, sym: dartforge_intern::SymbolId, e: ExprId) -> bool {
        matches!(self.name(sym), "dynamic" | "Never")
            && self.common_resolution(e).is_none()
            && (self.common_type(e).and_then(|t| t.class()))
                .is_some_and(|c| Some(c) == self.ctx.type_)
    }

    /// Instance member of the access `e` with an explicit receiver (`a.b`,
    /// `a.m(…)`, `a.b = v`), whose receiver has type `recv_ty`: the
    /// declaration the common resolution recorded for the node (the most
    /// specific one through the receiver's interface, `Resolved::Member`),
    /// with the emitter's member kind and the owner's substitution through the
    /// receiver's supertype. Without a translatable common record (a
    /// synthetic node, a `dynamic` receiver, a member of an extension or of an
    /// extension type, `super`), the emitter's own lookup
    /// ([`crate::ctx::Ctx::lookup_member`]) decides.
    pub fn access_member(
        &self,
        e: Option<ExprId>,
        recv_ty: &Ty,
        name: &str,
        setter: bool,
    ) -> Option<Member> {
        let common = e.and_then(|e| self.member_from_resolution(e, recv_ty, name, setter));
        let own = || self.lookup_member_here(recv_ty, name, setter);
        if let Some(e) = e {
            self.check_member(e, name, common.as_ref(), own().as_ref());
        }
        common.or_else(own)
    }

    /// [`crate::ctx::Ctx::lookup_member`] seen from the current library.
    pub fn lookup_member_here(&self, recv_ty: &Ty, name: &str, setter: bool) -> Option<Member> {
        self.ctx.lookup_member(recv_ty, name, setter, self.lib)
    }

    fn member_from_resolution(
        &self,
        e: ExprId,
        recv_ty: &Ty,
        name: &str,
        setter: bool,
    ) -> Option<Member> {
        let Resolved::Member {
            class: owner,
            member,
            via_super: false,
        } = self.common_resolution(e)?
        else {
            return None;
        };
        let p = self.ctx.program;
        let is_static = match *member {
            MemberRef::Variable(v) => p.variable(v).static_,
            MemberRef::Function(f) => p.function(f).static_,
        };
        if is_static {
            return None;
        }
        let kind = self.declares(*owner, *member, name, setter)?;
        let params = &self.ctx.class_params[owner.0 as usize];
        let mut subst = HashMap::default();
        if !params.is_empty() {
            let sup = self.ctx.as_super(&recv_ty.non_null(), *owner)?;
            for (q, a) in params.iter().zip(sup.args().iter()) {
                subst.insert(q.id, a.clone());
            }
            for q in params.iter().skip(sup.args().len()) {
                subst.insert(q.id, Ty::Dynamic);
            }
        }
        Some(Member {
            class: *owner,
            kind,
            subst,
        })
    }

    /// The kind of `member` as the accessor `name` of `owner`, if it is that one: the
    /// target node of a compound write keeps a single resolution (the setter's), and
    /// reading it does not use that.
    fn declares(
        &self,
        owner: ClassId,
        member: MemberRef,
        name: &str,
        setter: bool,
    ) -> Option<MemberKind> {
        let kind = self.ctx.declared_member(owner, name, setter)?;
        let same = match (kind, member) {
            (
                MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f),
                MemberRef::Function(g),
            ) => f == g,
            (MemberKind::Field(v), MemberRef::Function(g)) => {
                self.ctx.program.function(g).variable == Some(v)
            }
            (MemberKind::Field(v), MemberRef::Variable(w)) => v == w,
            _ => false,
        };
        same.then_some(kind)
    }

    /// Translates the common resolution `r` of the identifier `sym` into the
    /// emitter's target; `None` when there is no translation (the emitter's
    /// own lookup decides).
    pub(crate) fn target_from_resolution(
        &self,
        sym: dartforge_intern::SymbolId,
        r: &Resolved,
    ) -> Option<IdentTarget> {
        let p = self.ctx.program;
        let n = self.name(sym);
        match r {
            // The identity is the declaration the common resolution found; the
            // JS name and the declared type come from the emitter's scope,
            // which declared the local with the same lexical scope.
            Resolved::Local(_) | Resolved::Parameter { .. } => {
                let l = self.lookup_local(sym)?;
                Some(IdentTarget::Local(l.js.clone(), l.ty.clone()))
            }
            Resolved::TypeParameter(tp) => {
                let t = self.common_type_param_ty(*tp)?;
                Some(IdentTarget::TypeParam(t))
            }
            Resolved::Prefix(_) => Some(IdentTarget::Prefix(sym)),
            Resolved::Element(el) => match *el {
                Element::Prefix(..) => None,
                // Static field of the extension itself, read in its body: the
                // emitter accesses it through the extension.
                Element::Variable(v) if p.variable(v).extension.is_some() => {
                    let x = p.variable(v).extension?;
                    (self.current_extension == Some(x)).then_some(IdentTarget::ExtField(x, v))
                }
                Element::Variable(v) if p.variable(v).class.is_some() => None,
                Element::Function(f)
                    if p.function(f).class.is_some() || p.function(f).extension.is_some() =>
                {
                    None
                }
                el => Some(IdentTarget::Element(el)),
            },
            Resolved::Member {
                class: owner,
                member,
                via_super: false,
            } => {
                let (is_static, enum_constant) = match *member {
                    MemberRef::Variable(v) => {
                        let var = p.variable(v);
                        let of_enum = var
                            .class
                            .is_some_and(|c| p.class(c).enum_constants.contains(&v));
                        (var.static_ || of_enum, of_enum.then_some(v))
                    }
                    MemberRef::Function(f) => {
                        let fe = p.function(f);
                        let is_static =
                            fe.static_ || fe.variable.is_some_and(|v| p.variable(v).static_);
                        (is_static, None)
                    }
                };
                if is_static {
                    if let Some(v) = enum_constant {
                        return Some(IdentTarget::Static(*owner, MemberKind::Field(v)));
                    }
                    let mk = self
                        .ctx
                        .declared_static(*owner, n, false)
                        .or_else(|| self.ctx.declared_static(*owner, n, true))?;
                    return Some(IdentTarget::Static(*owner, mk));
                }
                if let Some(t) = &self.extension_this {
                    // Implicit `this` of an extension: the receiver is `$this`,
                    // and the access goes through the `on` type (the class that
                    // declares the member in the emitter's lookup may be the
                    // implementation, not the interface the common resolution
                    // records).
                    let m = self
                        .ctx
                        .lookup_member(t, n, false, self.lib)
                        .or_else(|| self.ctx.lookup_member(t, n, true, self.lib))?;
                    return Some(IdentTarget::ExtThisMember(m));
                }
                if self.is_static {
                    return None;
                }
                let c = self.class?;
                let kind = self
                    .ctx
                    .declared_member(*owner, n, false)
                    .or_else(|| self.ctx.declared_member(*owner, n, true))?;
                let sup = self.ctx.as_super(&self.ctx.this_ty(c), *owner)?;
                let subst = self.ctx.class_params[owner.0 as usize]
                    .iter()
                    .map(|q| q.id)
                    .zip(sup.args().iter().cloned())
                    .collect();
                Some(IdentTarget::ThisMember(Member {
                    class: *owner,
                    kind,
                    subst,
                }))
            }
            Resolved::ExtensionMember { extension, member } => {
                // The extension's own member (a setter is keyed `name_=`).
                if self.current_extension == Some(*extension) {
                    let fe = p.function(*member);
                    let is_static =
                        fe.static_ || fe.variable.is_some_and(|v| p.variable(v).static_);
                    return Some(if is_static {
                        IdentTarget::ExtStatic(*extension, *member)
                    } else {
                        IdentTarget::ExtMember(*extension, *member)
                    });
                }
                // Another extension applicable to the `$this` of an
                // extension: the emitter dispatches on `$this` (getter or
                // setter) and finds the same extension.
                if self.extension_this.is_some() {
                    return Some(self.member_of_extension_this());
                }
                // Another extension applicable to the class's `this`: the
                // emitter dispatches on the `this` receiver and finds the same
                // extension.
                (self.class.is_some() && !self.is_static).then_some(IdentTarget::ThisExt)
            }
            // A member that only the object has, as `$this.name`: the `call` of a
            // function, the field of a record or what goes through `dynamic`.
            Resolved::Dynamic if self.extension_this.is_some() => {
                Some(self.member_of_extension_this())
            }
            Resolved::Member {
                via_super: true, ..
            }
            | Resolved::Dynamic
            | Resolved::Constructor(_)
            | Resolved::ForwardedConstructor { .. } => None,
        }
    }

    /// A member of the `$this` of an extension without a declaration in a class: the
    /// emission of the access finds it, by its name.
    fn member_of_extension_this(&self) -> IdentTarget {
        IdentTarget::ExtThisMember(Member {
            class: self.ctx.object.unwrap_or(ClassId(0)),
            kind: MemberKind::Field(dartforge_elements::model::VariableId(0)),
            subst: HashMap::default(),
        })
    }

    /// `Ty` of a `TypeTable` type parameter in scope in this emission (of the
    /// class, of an enclosing function, or of a local generic function,
    /// translated by [`FnEmitter::shared_params`]).
    fn common_type_param_ty(&self, tp: dartforge_types::table::TypeParamId) -> Option<Ty> {
        if let Some(t) = self.shared_params.get(&tp.0) {
            return Some(t.clone());
        }
        let in_fn = self.fn_type_params.iter().any(|(id, _)| *id == tp.0);
        let in_class = self.class.is_some_and(|c| {
            self.ctx.class_params[c.0 as usize]
                .iter()
                .any(|q| q.id == tp.0)
        });
        if !(in_fn || in_class) {
            return None;
        }
        let name = self.name(self.ctx.table.param(tp).name).to_string();
        Some(Ty::Param {
            id: tp.0,
            name,
            nullable: false,
        })
    }

    /// The target the common inference recorded for `e`, if it recorded one.
    pub fn common_resolution(&self, e: ExprId) -> Option<&'a Resolved> {
        if e.0 == u32::MAX {
            return None;
        }
        self.ctx
            .bodies
            .units
            .get(self.unit.0 as usize)?
            .get_resolved(e)
    }

    /// Static type the common inference recorded for `e`, as a `Ty`, if it can
    /// be reified here (see [`Self::common_ty_in_scope`]).
    /// The `writeType` the common inference recorded for the assignment `e`.
    pub fn common_write_type(&self, e: ExprId) -> Option<Ty> {
        let id = *self
            .ctx
            .bodies
            .units
            .get(self.unit.0 as usize)?
            .write_types
            .get(&e)?;
        self.common_ty_in_scope(id)
    }

    /// The type the common inference converts `operand` to: that of the
    /// parameter of the operator, when the operand is `dynamic`.
    pub(crate) fn common_operand_type(&self, operand: ExprId) -> Option<Ty> {
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize)?;
        self.common_ty_in_scope(*unit.parameter_types.get(&operand)?)
    }

    /// Emits the element, key or value `e` of a literal whose type argument is
    /// `ty`. The type recorded for `e` is the one that the context of a pattern
    /// gives in part, and then `ty` is `dynamic`.
    fn emit_literal_item(&mut self, e: ExprId, ty: Option<&Ty>) -> Js {
        let recorded = self.common_operand_type(e);
        self.emit_expr(e, recorded.as_ref().or(ty)).0
    }

    /// The function that the common inference converts `value` to before it is
    /// written, and its type: the element of the `for`-`in` over `node`, or the
    /// result of the operator of the compound assignment, `++` or `--` `node`.
    fn written_function(&mut self, node: ExprId, value: &Js) -> Option<(Js, Ty)> {
        let ctx = self.ctx;
        let unit = ctx.bodies.units.get(self.unit.0 as usize)?;
        let conversion = unit.written_functions.get(&node)?;
        Some(self.convert_to_function(conversion, value))
    }

    /// The function that `conversion` makes of `value`, and its type.
    fn convert_to_function(&mut self, conversion: &WrittenFunction, value: &Js) -> (Js, Ty) {
        use dartforge_types::table::Type;
        let ctx = self.ctx;
        let from = match ctx.table.get(conversion.from) {
            Type::Intersection { bound, .. } => *bound,
            _ => conversion.from,
        };
        let to = (ctx.ty_of(conversion.to)).subst_prop(&self.shared_params);
        let mut ty = ctx.ty_of(from).subst_prop(&self.shared_params);
        let types: Option<Vec<Ty>> = conversion
            .type_args
            .iter()
            .map(|&t| self.common_ty_in_scope(t))
            .collect();
        let call = conversion.call;
        let mut value = value.clone();
        if call && let Some(tear_off) = self.ext_type_call_of_type(&value, from) {
            (value, ty) = tear_off;
        }
        let (js, _) = self.coerce_inferred(value, ty, &to, true, types.as_deref(), None);
        (js, to)
    }

    /// Converts `value`, of type `ty`, what the operator of the compound
    /// assignment, `++` or `--` `node` gives, to the type written, when it is
    /// `dynamic` or becomes a function.
    fn converted_operator_result(&mut self, node: ExprId, value: Js, ty: Ty) -> (Js, Ty) {
        match self.written_function(node, &value) {
            Some(function) => function,
            None => (self.coerce_operator_result(node, value), ty),
        }
    }

    /// Converts `value`, what the operator of the compound assignment, `++` or
    /// `--` `node` gives, to the type written, when it is `dynamic`.
    fn coerce_operator_result(&self, node: ExprId, value: Js) -> Js {
        // `++` and `--` have a write type only when the operator gives
        // `dynamic`.
        if matches!(self.expr(node).kind, ExprKind::Assign { .. })
            && !self.common_type(node).is_some_and(|t| t.is_dynamic())
        {
            return value;
        }
        match self.common_write_type(node) {
            Some(t) if !crate::own_sdk::is_top(self.ctx, &t) => self.implicit_cast(&value, &t),
            _ => value,
        }
    }

    /// Converts `value`, the `dynamic` value of the declaration or assignment
    /// by the pattern `p`, to the type the pattern asks for. The value is still
    /// `dynamic` for the pattern, as in the CFE. The conversion is implicit
    /// (`isTypeError`): `-O3` and `-O4` drop it, and leave the tests and the
    /// casts of the parts.
    pub fn coerce_to_pattern(&self, p: dartforge_frontend::ast::PatternId, value: Js) -> Js {
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize);
        let Some(&id) = unit.and_then(|u| u.pattern_coercions.get(&p)) else {
            return value;
        };
        match self.common_ty_in_scope(id) {
            Some(t) if !crate::own_sdk::is_top(self.ctx, &t) => self.implicit_cast(&value, &t),
            _ => value,
        }
    }

    /// The declared type of the variable that the assignment pattern `p`
    /// writes, whatever type the variable is promoted to at that point.
    pub fn common_pattern_type(&self, p: dartforge_frontend::ast::PatternId) -> Option<Ty> {
        let id = *self
            .ctx
            .bodies
            .units
            .get(self.unit.0 as usize)?
            .pattern_types
            .get(&p)?;
        self.common_ty_in_scope(id)
    }

    /// Type `e`, of type `ty`, has as a receiver: that of a type variable
    /// promoted to an intersection (`i` in `if (i is Hook) i.run()`, with `i` of
    /// type `D`) is the promoted type, whose members are the ones accessed. The
    /// emitter types the read as the variable itself, whose bound (`Object?`)
    /// has none of them.
    pub(crate) fn receiver_ty(&self, e: ExprId, ty: Ty) -> Ty {
        if !matches!(ty, Ty::Param { .. }) {
            return ty;
        }
        match self.promoted_bound(e) {
            Some(bound) if !bound.is_dynamic() => bound,
            _ => ty,
        }
    }

    /// The type that the value `e`, of type `ty`, has as the callee of a call: that of
    /// the common inference where it is one that can be called. A local keeps here its
    /// declared type after `o as C; o(0)`, and a type variable its own after a
    /// promotion; the call would be a dynamic one, whose result has no type to check.
    /// The type that a local has here may be another one, a function, an object or a
    /// subclass: the nullable of before a loop that tests it, or that of the value that
    /// another branch gave it.
    pub(crate) fn called_ty(&self, e: ExprId, ty: Ty) -> Ty {
        let common = self.value_type(e);
        let can_be_called = match &common {
            Some(Ty::Fn { nullable, .. }) => !nullable && !self.is_implicit_call(e),
            Some(called @ Ty::Iface { nullable, .. }) => {
                called.is_class(self.ctx.function_)
                    || !nullable
                        && (self.ctx)
                            .lookup_member(called, "call", false, self.lib)
                            .is_some()
            }
            _ => false,
        };
        if let Some(called) = common.filter(|_| can_be_called) {
            return called;
        }
        if matches!(ty, Ty::Fn { .. }) {
            return ty;
        }
        let called = self.receiver_ty(e, self.refine_by_common(e, ty.clone()));
        match &called {
            Ty::Fn {
                nullable: false, ..
            } => called,
            Ty::Iface {
                class,
                nullable: false,
                ..
            } if Some(*class) != self.ctx.function_ => called,
            _ => ty,
        }
    }

    /// A call of `e`, which the common inference types as `Function`, is a dynamic one.
    pub(crate) fn is_called_dynamically(&self, e: ExprId) -> bool {
        (self.value_type(e)).is_some_and(|t| t.is_class(self.ctx.function_))
    }

    /// `e` is a callable object whose `call` the common inference tore off.
    fn is_implicit_call(&self, e: ExprId) -> bool {
        (self.ctx.bodies.units.get(self.unit.0 as usize))
            .is_some_and(|unit| unit.implicit_calls.contains(&e))
    }

    /// The type of `e`, of type `ty`, for its conversion to `expected`: where a
    /// function is expected, a type variable promoted to a class with a `call`
    /// has that `call` ([`Self::receiver_ty`]).
    fn converted_ty(&self, e: ExprId, ty: Ty, expected: &Ty) -> Ty {
        let function = match expected {
            Ty::Fn { .. } => true,
            Ty::Iface { class, .. } => Some(*class) == self.ctx.function_,
            _ => false,
        };
        if function {
            self.receiver_ty(e, ty)
        } else {
            ty
        }
    }

    /// `S` when the common inference typed `e` as the intersection `X & S`
    /// (a promoted type variable) and `S` can be reified here.
    fn promoted_bound(&self, e: ExprId) -> Option<Ty> {
        let id = self
            .ctx
            .bodies
            .units
            .get(self.unit.0 as usize)?
            .get_type(e)?;
        match self.ctx.table.get(id) {
            dartforge_types::table::Type::Intersection { bound, .. } => {
                self.common_ty_in_scope(*bound)
            }
            _ => None,
        }
    }

    /// [`crate::ctx::Ctx::proves_subtype`] of the value of `e`, whose type is
    /// `ty`: a promoted type variable also has the type it is promoted to.
    pub(crate) fn proves_value(&self, e: ExprId, ty: &Ty, to: &Ty) -> bool {
        self.ctx.proves_subtype(ty, to)
            || matches!(ty, Ty::Param { .. })
                && (self.promoted_bound(e)).is_some_and(|bound| self.ctx.proves_subtype(&bound, to))
    }

    /// The value of `e`, whose type is `ty`, may be `null`: `x!` checks it. In
    /// `x!` with `x` of type `T` the type alone does not tell (JS317).
    fn may_be_null(&self, e: ExprId, ty: &Ty) -> bool {
        self.ctx
            .is_potentially_nullable(&self.receiver_ty(e, ty.clone()))
    }

    pub fn common_type(&self, e: ExprId) -> Option<Ty> {
        if e.0 == u32::MAX {
            return None;
        }
        let id = self
            .ctx
            .bodies
            .units
            .get(self.unit.0 as usize)?
            .get_type(e)?;
        self.common_ty_in_scope(id)
    }

    /// The type of the value of `e` in the common inference, which for a generic
    /// function that the context instantiates is the generic one:
    /// [`Self::common_type`] is that of the instantiation, which
    /// [`Self::coerce_to`] still has to make.
    pub(crate) fn value_type(&self, e: ExprId) -> Option<Ty> {
        let common = self.common_type(e)?;
        if matches!(&common, Ty::Fn { type_params, .. } if type_params.is_empty())
            && let Some(&generic) = self.ctx.bodies.units[self.unit.0 as usize]
                .instantiated_functions
                .get(&e)
        {
            // The `?` of a null-aware chain is only in the type of the whole.
            return (self.common_ty_in_scope(generic))
                .map(|generic| generic.with_nullable(common.is_nullable()));
        }
        Some(common)
    }

    /// Type arguments the common inference chose for the generic call whose
    /// argument list is `arguments`, if all of them can be reified here.
    /// `n` is the number of type parameters the emitter expects; another
    /// arity is not used.
    pub fn common_instantiation(&self, arguments: &ast::Arguments, n: usize) -> Option<Vec<Ty>> {
        self.common_instantiation_at(arguments.span.start, n)
    }

    /// [`Self::common_instantiation`] of the arguments that start at `offset`.
    pub fn common_instantiation_at(&self, offset: usize, n: usize) -> Option<Vec<Ty>> {
        let inst = (|| {
            let ids = self
                .ctx
                .bodies
                .units
                .get(self.unit.0 as usize)?
                .instantiation(offset)?;
            let tys: Option<Vec<Ty>> = ids.iter().map(|&t| self.common_ty_in_scope(t)).collect();
            tys.filter(|t| t.len() == n)
        })();
        self.count_instantiation_origin(offset, inst.is_some());
        inst
    }

    /// The type arguments that the common inference gave to the implicit
    /// instantiation of the generic function that is the value of `e`, or that
    /// is the `call` that `e` refers to implicitly. They do not follow from
    /// the context alone: in `P<num> Function(int) f = P.new;` the lower bound
    /// `int` of the parameter wins over the upper bound `num` of the result.
    fn common_implicit_instantiation(&self, e: ExprId) -> Option<Vec<Ty>> {
        let types = self.recorded_instantiation(e)?;
        types.iter().map(|&t| self.common_ty_in_scope(t)).collect()
    }

    /// The common inference instantiated `e` implicitly, whether or not the type
    /// arguments are in scope here.
    fn is_instantiated(&self, e: ExprId) -> bool {
        self.recorded_instantiation(e).is_some()
    }

    fn recorded_instantiation(&self, e: ExprId) -> Option<&[dartforge_types::table::TypeId]> {
        if e.0 == u32::MAX {
            return None;
        }
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize)?;
        unit.tearoff_instantiation(e)
            .or_else(|| unit.implicit_call_instantiations.get(&e).map(|a| &**a))
    }

    /// Converts a type from the common inference into a `Ty` when every free
    /// type parameter in it is in scope in this emission (of the enclosing
    /// class or of an enclosing function), that is, when the rti recipe can
    /// find it in the environment. Parameters of local generic functions (the
    /// emitter gives them its own ids, [`crate::ctx::Ctx::fresh_param`]) are
    /// translated by the [`FnEmitter::shared_params`] map; anything left out of
    /// scope (the unknown `_`, a parameter of another function) makes the
    /// conversion fail, and the caller keeps its own deduction.
    pub fn common_ty_in_scope(&self, id: dartforge_types::table::TypeId) -> Option<Ty> {
        // The context's entry point: registered bounds, erased extension
        // types and full arity, like the outline types.
        let t = self.ctx.ty_of(id).subst_prop(&self.shared_params);
        let mut free = Vec::new();
        t.collect_params(&mut free);
        let of_class = |id: u32| {
            self.class.is_some_and(|c| {
                self.ctx.class_params[c.0 as usize]
                    .iter()
                    .any(|p| p.id == id)
            })
        };
        let in_scope = free
            .iter()
            .all(|&id| self.fn_type_params.iter().any(|(p, _)| *p == id) || of_class(id));
        in_scope.then_some(t)
    }

    /// The type of `e` that emission follows: the one deduced by the emitter,
    /// replaced by the common inference's when that is a **refinement** of it
    /// (a proper subtype that is not `dynamic`): `15.clamp(0, 10)` is `int`
    /// and not `num`, `await null` is `Null`, `soma5(10)` with `call` is `int`,
    /// a promoted read has the promoted type. It never widens the emitter's
    /// type nor replaces it with an unrelated one; a node the common inference
    /// did not visit has `dynamic` and stays as it is. The target of a
    /// compound assignment and of `++`/`--` has no common type of its own
    /// ([`crate::ctx::Ctx::is_write_target`]).
    fn refine_by_common(&self, e: ExprId, ty: Ty) -> Ty {
        if e.0 == u32::MAX || self.ctx.is_write_target(self.unit, e) {
            return ty;
        }
        match self.value_type(e) {
            // The emitter has a generic function where the inference recorded an
            // instantiated one and no instantiation here: `coerce_to` makes it.
            Some(Ty::Fn { type_params, .. })
                if type_params.is_empty()
                    && matches!(&ty, Ty::Fn { type_params, .. } if !type_params.is_empty()) =>
            {
                ty
            }
            Some(c) if !c.is_dynamic() && c != ty && self.ctx.fits_with_check(&c, &ty) => c,
            _ => ty,
        }
    }

    /// Constant boolean value of `x` proven by the world (`Liveness::const_bool`),
    /// only in the forms the world also folds (the same as in
    /// `dartforge_world::impact::constant_condition`).
    pub fn constant(&self, x: ExprId) -> Option<bool> {
        let f = self.ctx.filter.filter(|f| f.folds_conditions())?;
        match &self.expr(x).kind {
            ExprKind::Bool(value) => Some(*value),
            ExprKind::Identifier(_)
            | ExprKind::Property { .. }
            | ExprKind::Unary { .. }
            | ExprKind::Binary { .. }
            | ExprKind::Is { .. }
            | ExprKind::Call { .. }
            | ExprKind::Parenthesized(_) => f.const_bool(self.unit, x),
            _ => None,
        }
    }

    /// Emits an expression; `expected` is the context type (downward inference).
    pub fn emit_expr(&mut self, e: ExprId, expected: Option<&Ty>) -> (Js, Ty) {
        if self
            .ctx
            .filter
            .is_some_and(|filter| filter.elided_const_initializer(self.unit, e))
        {
            // Keep the local binding's static type while omitting an initializer
            // whose only reads were already replaced by weak-reference literals.
            return (
                Js::prim("null"),
                self.common_type(e)
                    .or_else(|| expected.cloned())
                    .unwrap_or(Ty::Dynamic),
            );
        }

        if let Some(b) = self.constant(e) {
            return (
                Js::prim(if b { "true" } else { "false" }.to_string()),
                // Folding the value does not narrow its static type: an
                // Object receiver can select an extension instead of bool's
                // instance operators.
                self.common_type(e).unwrap_or_else(|| self.ctx.t_bool()),
            );
        }
        let expr = self.expr(e);
        let registration = self.register_shorthand_context(e, expected);
        let (js, ty) = match &expr.kind {
            ExprKind::Property { .. }
            | ExprKind::Index { .. }
            | ExprKind::Call { .. }
            | ExprKind::Unary {
                op: UnaryOp::NullAssert,
                ..
            } => {
                let (js, ty, guards) = self.emit_selector(e, expected);
                // A null-shorting guard makes the whole chain `null` when
                // its receiver is: the chain's value is nullable whatever the
                // last selector gives (`(a?.b.c)!` checks).
                let ty = if guards.is_empty() {
                    ty
                } else {
                    ty.with_nullable(true)
                };
                (self.wrap_guards(js, guards), ty)
            }
            _ => self.emit_expr_inner(e, expected),
        };
        let js = match self.deferred_check(e) {
            Some(check) => Js::new(
                format!("({check}, {})", js.at(crate::js::P_ASSIGN)),
                P_PRIMARY,
            ),
            None => js,
        };
        let ty = self.refine_by_common(e, ty);
        if self.ctx.type_check.is_some() {
            self.check_type(e, &ty);
        }
        if let Some((root, previous)) = registration {
            match previous {
                Some(a) => {
                    self.shorthand_contexts.insert(root, a);
                }
                None => {
                    self.shorthand_contexts.remove(&root);
                }
            }
        }
        match expected {
            Some(exp) => {
                let (js, ty) = self.implicit_call_of_bound(e, js, ty, exp);
                let whole = !self.uncoerced.remove(&e);
                let inferred = self.common_implicit_instantiation(e);
                // `FutureOr<int Function(int)> f = callable;` tears off too.
                let mut exp = exp;
                let function;
                let (mut js, mut ty) = (js, ty);
                let mut node = Some(e);
                if self.is_implicit_call(e) {
                    let future_or = matches!(exp, Ty::FutureOr { .. });
                    while let Ty::FutureOr { arg, .. } = exp {
                        exp = arg;
                    }
                    // A `FutureOr` instantiates nothing: the `return` of the
                    // `async` body does, on its whole value
                    // ([`Self::convert_async_value`]).
                    if future_or
                        && inferred.is_none()
                        && let Some(class) = self.ctx.function_
                    {
                        function = Ty::Iface {
                            class,
                            args: Vec::new(),
                            nullable: true,
                        };
                        exp = &function;
                    }
                    if whole && let Some(call) = self.ext_type_call_tearoff(&js, e) {
                        (js, ty) = call;
                        node = None;
                    }
                } else if matches!(ty, Ty::Fn { .. }) && self.ext_type_of_expr(e).is_some() {
                    // A function represents the object: it is not what the
                    // context expects, and stays as it is.
                    return (js, ty);
                }
                if let Some(types) = &inferred
                    && whole
                    && !matches!(exp, Ty::FutureOr { .. })
                    && self.instantiates_unseen(e, &ty)
                {
                    return self.instantiated_unseen(e, js, &ty, types);
                }
                let ty = if whole {
                    self.converted_ty(e, ty, exp)
                } else {
                    ty
                };
                // `o = id;`, with `o` declared `Object` and promoted to a function
                // type: the inference instantiated `id` for the promoted type.
                let mut instantiated = None;
                if inferred.is_some()
                    && !self.is_implicit_call(e)
                    && !matches!(exp, Ty::Fn { .. } | Ty::FutureOr { .. })
                {
                    instantiated = self.common_type(e);
                }
                let exp = instantiated.as_ref().unwrap_or(exp);
                self.coerce_inferred(js, ty, exp, whole, inferred.as_deref(), node)
            }
            None => (js, ty),
        }
    }

    /// The type `ty` of `e`, which the common inference instantiates, does not show a
    /// generic function: `Function` joins two that write their parameters apart, and the
    /// operand of `e!` may be a promoted field. The name of a function says what it is.
    fn instantiates_unseen(&self, e: ExprId, ty: &Ty) -> bool {
        !self.is_implicit_call(e)
            && !matches!(ty, Ty::Fn { type_params, .. } if !type_params.is_empty())
            && !matches!(
                &self.expr(e).kind,
                ExprKind::Identifier(_) | ExprKind::Property { .. }
            )
    }

    /// The instantiation with `types` of the value `js` of `e`
    /// ([`Self::instantiates_unseen`]).
    fn instantiated_unseen(&mut self, e: ExprId, js: Js, ty: &Ty, types: &[Ty]) -> (Js, Ty) {
        let target = self.common_type(e).unwrap_or(Ty::Dynamic);
        let constant = self.in_const && !types.iter().any(Ty::mentions_params);
        let rtis: Vec<String> = types.iter().map(|t| self.rti(t)).collect();
        let nullable = ty.is_nullable() || target.is_nullable();
        (self.instantiated(js, nullable, &rtis, constant), target)
    }

    /// The common inference instantiated a tear-off that gives the value of `e`.
    fn instantiates_inside(&self, e: ExprId) -> bool {
        match &self.expr(e).kind {
            ExprKind::Parenthesized(x)
            | ExprKind::Cascade { target: x, .. }
            | ExprKind::Unary {
                op: UnaryOp::NullAssert,
                operand: x,
            } => self.instantiates_inside(*x),
            ExprKind::Conditional { then, else_, .. }
            | ExprKind::Binary {
                op: BinaryOp::IfNull,
                left: then,
                right: else_,
            } => self.instantiates_inside(*then) || self.instantiates_inside(*else_),
            ExprKind::Switch { cases, .. } => {
                cases.iter().any(|c| self.instantiates_inside(c.body))
            }
            ExprKind::Identifier(_) | ExprKind::Property { .. } => {
                !self.is_implicit_call(e) && self.is_instantiated(e)
            }
            _ => false,
        }
    }

    /// The value `js` of `e`, of type `ty`, emitted without its context: a tear-off takes
    /// the instantiation that the common inference recorded.
    fn instantiated_tear_off(&mut self, e: ExprId, js: Js, ty: Ty) -> (Js, Ty) {
        if self.is_implicit_call(e) {
            return (js, ty);
        }
        let (Some(types), Some(target)) =
            (self.common_implicit_instantiation(e), self.common_type(e))
        else {
            return (js, ty);
        };
        self.coerce_inferred(js, ty, &target, false, Some(&types), Some(e))
    }

    /// The tear-off of `call` that the common inference put around `e`, where the type
    /// of the value or of the context does not tell it to [`Self::coerce_to`]: a type
    /// variable bounded by a callable class (`Function g = x`, with `T extends C`), and
    /// a `FutureOr` of a function type.
    fn implicit_call_of_bound(&mut self, e: ExprId, js: Js, ty: Ty, expected: &Ty) -> (Js, Ty) {
        if !matches!(ty, Ty::Param { .. }) && !matches!(expected, Ty::FutureOr { .. }) {
            return (js, ty);
        }
        if !self
            .ctx
            .bodies
            .units
            .get(self.unit.0 as usize)
            .is_some_and(|unit| unit.implicit_calls.contains(&e))
        {
            return (js, ty);
        }
        let ty = self.receiver_ty(e, ty);
        match self.ctx.lookup_member(&ty, "call", false, self.lib) {
            Some(m) if matches!(m.kind, MemberKind::Method(_)) => {
                let method = self.ctx.member_ty(&m);
                let key = self.member_key_string(&ty, "call");
                (Js::prim(format!("dart.bind({}, {key})", js.code)), method)
            }
            _ => (js, ty),
        }
    }

    /// Dot shorthand (3.10): if `e` is a node of a selector chain (`.x`,
    /// `(…)`, `[…]`, `<T>`, `!`) whose root is `.id`, the chain's context
    /// (`expected`) becomes the root's *shorthand context*, unless an outer
    /// node (or `==`, or a pattern) already registered a known context.
    /// Returns what to restore at the end of the emission of `e`.
    fn register_shorthand_context(
        &mut self,
        e: ExprId,
        expected: Option<&Ty>,
    ) -> Option<(ExprId, Option<Option<Ty>>)> {
        if !self.shorthands {
            return None;
        }
        if !matches!(
            self.expr(e).kind,
            ExprKind::Property { .. }
                | ExprKind::Index { .. }
                | ExprKind::Call { .. }
                | ExprKind::TypeArguments { .. }
                | ExprKind::Unary {
                    op: UnaryOp::NullAssert,
                    ..
                }
        ) {
            return None;
        }
        let root = self.ast().shorthand_root(e)?;
        let previous = self.shorthand_contexts.get(&root).cloned();
        if matches!(previous, Some(Some(_))) || (previous.is_some() && expected.is_none()) {
            return None;
        }
        self.shorthand_contexts.insert(root, expected.cloned());
        Some((root, previous))
    }

    /// Registers `ctx` as the shorthand context at the root of `e` (if there
    /// is one) while `f` emits; `==` and patterns provide the context this way
    /// (spec 3.10, "Special case for `==`").
    pub fn with_shorthand_context<R>(
        &mut self,
        e: ExprId,
        ctx: &Ty,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let root = if self.shorthands {
            self.ast().shorthand_root(e)
        } else {
            None
        };
        let Some(root) = root else { return f(self) };
        let previous = self.shorthand_contexts.insert(root, Some(ctx.clone()));
        let r = f(self);
        match previous {
            Some(a) => {
                self.shorthand_contexts.insert(root, a);
            }
            None => {
                self.shorthand_contexts.remove(&root);
            }
        }
        r
    }

    /// The declaration that a shorthand's context denotes (spec 3.10): `C`,
    /// `C<…>` and `C?` denote `C`; `FutureOr<S>` denotes what `S` denotes;
    /// function types, records, type parameters and `dynamic` denote
    /// nothing.
    pub fn context_declaration(&self, t: &Ty) -> Option<ClassId> {
        match t {
            Ty::Iface { class, args, .. } if Some(*class) == self.ctx.future_or => {
                args.first().and_then(|a| self.context_declaration(a))
            }
            Ty::Iface { class, .. } => Some(*class),
            Ty::FutureOr { arg, .. } => self.context_declaration(arg),
            _ => None,
        }
    }

    /// `D` of a dot shorthand: the one that the common inference recorded, which
    /// can be an extension type, erased in the emitter's types; where it does not
    /// reach, from the context registered for the shorthand, otherwise from the
    /// `expected` type of its own position. Without a declaration, records the
    /// language error (outside speculative emission).
    pub(crate) fn shorthand_class(&mut self, e: ExprId, expected: Option<&Ty>) -> Option<ClassId> {
        let types = self.ctx.bodies.units.get(self.unit.0 as usize);
        if let Some(Resolved::Element(Element::Class(d))) = types.and_then(|u| u.get_resolved(e)) {
            return Some(*d);
        }
        let ctx = match self.shorthand_contexts.get(&e) {
            Some(Some(t)) => Some(t.clone()),
            _ => expected.cloned(),
        };
        let d = ctx.as_ref().and_then(|t| self.context_declaration(t));
        if d.is_none() {
            let ExprKind::DotShorthand { name, .. } = &self.expr(e).kind else {
                return None;
            };
            let msg = format!(
                "no context type to resolve the dot shorthand '.{}'",
                self.name(name.sym)
            );
            self.language_error(self.expr(e).span, msg);
        }
        d
    }

    /// Records a language error during emission (ignored when the emission
    /// only serves to find out a type).
    pub fn language_error(&self, span: dartforge_diagnostics::Span, msg: String) {
        if self.speculating > 0 {
            return;
        }
        let file = self
            .ctx
            .program
            .unit(self.unit)
            .path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        self.ctx
            .errors
            .borrow_mut()
            .push(dartforge_diagnostics::Diagnostic::new(
                format!(
                    "{}{file}:{}: {msg}",
                    dartforge_types::codes::LANGUAGE_ERROR,
                    span.start
                ),
                span,
            ));
    }

    /// `.id` / `.new` without a call: `D.id` (getter, field, enum constant,
    /// method or constructor tear-off).
    fn emit_dot_shorthand(&mut self, e: ExprId, expected: Option<&Ty>) -> (Js, Ty) {
        let ExprKind::DotShorthand { name, .. } = &self.expr(e).kind else {
            unreachable!()
        };
        let name = self.name(name.sym).to_string();
        let span = self.expr(e).span;
        let Some(d) = self.shorthand_class(e, expected) else {
            return (Js::prim("null"), Ty::Dynamic);
        };
        match self.static_member_get(d, &name) {
            Some(r) => r,
            None => {
                let msg = format!(
                    "'{}' has no static member or constructor '{name}' for the dot shorthand",
                    self.ctx.class_name(d)
                );
                self.language_error(span, msg);
                (Js::prim("null"), Ty::Dynamic)
            }
        }
    }

    /// The value `js`, of type `ty`, of the `return e;` (or `=> e`) of an
    /// `async` body whose return context is `context`, `Future<T>` or
    /// `FutureOr<T>`: a generic function that the common inference instantiated
    /// and a callable object whose `call` it tore off are converted to `T`.
    /// `e` itself is emitted in the context `FutureOr<T>`, which converts
    /// neither. Any other body and any other value stay as they are.
    pub fn convert_async_value(&mut self, e: ExprId, js: Js, ty: Ty, context: &Ty) -> (Js, Ty) {
        if !matches!(self.async_kind, AsyncKind::Async) {
            return (js, ty);
        }
        let Some(unit) = self.ctx.bodies.units.get(self.unit.0 as usize) else {
            return (js, ty);
        };
        // The conversion is that of the expression inside the parentheses.
        let mut inner = e;
        while let ExprKind::Parenthesized(i) = &self.expr(inner).kind {
            inner = *i;
        }
        let instantiated = unit.tearoff_instantiation(inner).is_some();
        if !instantiated && !unit.implicit_calls.contains(&inner) {
            return (js, ty);
        }
        // The type of an instantiated function is that of the instantiation;
        // that of a callable object, the object's.
        let target = if instantiated {
            self.common_type(e)
        } else {
            None
        };
        // The emitter types `b ? top : other` by the upper bound of its two
        // types, `Function` when the two write their parameters apart, or by
        // the common type, which is that of the instantiation: `coerce_inferred`
        // would take the value for a function already instantiated.
        let generic = matches!(&ty, Ty::Fn { type_params, .. } if !type_params.is_empty());
        if instantiated
            && !generic
            && let (Some(target), Some(types)) =
                (&target, self.common_implicit_instantiation(inner))
        {
            let rtis: Vec<String> = types.iter().map(|t| self.rti(t)).collect();
            let nullable = ty.is_nullable() || target.is_nullable();
            return (
                self.instantiated(js, nullable, &rtis, false),
                target.clone(),
            );
        }
        let target = target.or_else(|| match context {
            Ty::FutureOr { arg, .. } => Some((**arg).clone()),
            Ty::Iface { args, .. } => args.first().cloned(),
            _ => None,
        });
        let Some(target) = target else {
            return (js, ty);
        };
        let inferred = self.common_implicit_instantiation(inner);
        let ty = self.converted_ty(e, ty, &target);
        self.coerce_inferred(js, ty, &target, true, inferred.as_deref(), Some(inner))
    }

    /// Implicit coercions: instantiation of a generic tearoff and `.call` of a callable class.
    pub fn coerce_to(&mut self, js: Js, ty: Ty, expected: &Ty) -> (Js, Ty) {
        self.coerce_with(js, ty, expected, true)
    }

    /// [`Self::coerce_to`]; without `whole`, only the generic instantiation of a
    /// tear-off, which the common inference recorded: any other conversion applies to
    /// the enclosing expression.
    fn coerce_with(&mut self, js: Js, ty: Ty, expected: &Ty, whole: bool) -> (Js, Ty) {
        self.coerce_inferred(js, ty, expected, whole, None, None)
    }

    /// [`Self::coerce_with`]; `inferred` are the type arguments that the common
    /// inference gave to the generic instantiation, if it recorded one, and
    /// `node` is the expression whose value is `js`, if it is that of one.
    fn coerce_inferred(
        &mut self,
        js: Js,
        ty: Ty,
        expected: &Ty,
        whole: bool,
        inferred: Option<&[Ty]>,
        node: Option<ExprId>,
    ) -> (Js, Ty) {
        // Type arguments that cannot be written here are found again in the context.
        let instantiates = inferred.is_some() || node.is_some_and(|e| self.is_instantiated(e));
        if !whole && !(instantiates && matches!(ty, Ty::Fn { .. })) {
            return (js, ty);
        }
        if ty.is_dynamic() && !self.in_const {
            let needs_cast = match expected {
                Ty::Iface {
                    class, nullable, ..
                } => !(Some(*class) == self.ctx.object && *nullable),
                Ty::Fn { .. }
                | Ty::Record { .. }
                | Ty::FutureOr { .. }
                | Ty::Param { .. }
                | Ty::Never
                | Ty::Null => true,
                _ => false,
            };
            // `null as dynamic`: only a type that may refuse `null` checks it.
            let may_fail = js.code != "null"
                || matches!(expected, Ty::Param { .. })
                || !self.ctx.proves_subtype(&Ty::Null, expected);
            if needs_cast && may_fail {
                if self.checks.downcasts {
                    return (self.as_cast(&js, expected), expected.clone());
                }
                return (self.trusted(&js, expected), ty);
            }
            return (js, ty);
        }
        // The `call` of a type variable is that of its bound.
        let bound = matches!(ty, Ty::Param { .. }).then(|| self.ctx.resolve_param_bound(&ty));
        let object = bound.as_ref().unwrap_or(&ty);
        // `Function`/`Function?` context: a callable class is torn off too.
        if matches!(expected, Ty::Iface { class, .. } if Some(*class) == self.ctx.function_)
            && let Ty::Iface {
                class,
                nullable: false,
                ..
            } = object
            && Some(*class) != self.ctx.function_
            && let Some(m) = self.ctx.lookup_member(object, "call", false, self.lib)
            && matches!(m.kind, MemberKind::Method(_))
        {
            let mty = self.ctx.member_ty(&m);
            let key = self.member_key_string(object, "call");
            return (Js::prim(format!("dart.bind({}, {key})", js.code)), mty);
        }
        let Ty::Fn {
            type_params: etps, ..
        } = expected
        else {
            return (js, ty);
        };
        if let Ty::Iface {
            class,
            nullable: false,
            ..
        } = object
            && Some(*class) != self.ctx.function_
            && let Some(m) = self.ctx.lookup_member(object, "call", false, self.lib)
            && matches!(m.kind, MemberKind::Method(_))
        {
            let mty = self.ctx.member_ty(&m);
            let key = self.member_key_string(object, "call");
            let bound = Js::prim(format!("dart.bind({}, {key})", js.code));
            // A generic `call` tear-off still needs contextual instantiation.
            return self.coerce_inferred(bound, mty, expected, true, inferred, None);
        }
        if !etps.is_empty() {
            return (js, ty);
        }
        match &ty {
            Ty::Fn { type_params, .. } if !type_params.is_empty() => {
                // Instantiate with the arguments inferred from the expected type.
                let free: Vec<u32> = type_params.iter().map(|p| p.id).collect();
                let inner = match &ty {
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
                let mut subst = HashMap::default();
                if let Some(types) = inferred.filter(|t| t.len() == free.len()) {
                    subst.extend(free.iter().copied().zip(types.iter().cloned()));
                } else {
                    self.match_never.set(true);
                    self.match_type(&inner, expected, &free, &mut subst);
                    self.match_never.set(false);
                }
                let mut rtis = Vec::new();
                let mut constant = true;
                for p in type_params {
                    // Unconstrained: instantiate to the bound (with the
                    // parameters solved so far; `dynamic` if it still
                    // mentions this function's own parameters).
                    let t = subst.get(&p.id).cloned().unwrap_or_else(|| {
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
                    });
                    constant &= !t.mentions_params();
                    subst.insert(p.id, t.clone());
                    rtis.push(self.rti(&t));
                }
                let js = self.without_parentheses(js);
                let (check, js) = match self.deferred_tear_off(&js) {
                    Some((check, function)) => (Some(check), function),
                    None => (None, js),
                };
                let behind = |check: Option<String>, js: Js| match check {
                    Some(check) => Js::prim(format!("({check}, {})", js.at(P_ASSIGN))),
                    None => js,
                };
                if let Some((td, name)) = self.alias_tearoffs.get(&js.code).cloned() {
                    let targs: Vec<Ty> = type_params
                        .iter()
                        .map(|p| subst.get(&p.id).cloned().unwrap_or(Ty::Dynamic))
                        .collect();
                    if let Some((js, ty)) = self.alias_ctor_tearoff(td, &name, targs) {
                        return (behind(check, js), ty);
                    }
                }
                let constant = constant && self.constant_function(&js, node);
                let js = self.instantiated(js, ty.is_nullable(), &rtis, constant);
                (behind(check, js), inner.subst(&subst))
            }
            _ => (js, ty),
        }
    }

    /// Member name as a JS expression (string, `dartx` symbol or private symbol) for `dart.bind`.
    pub fn member_key_string(&self, recv_ty: &Ty, name: &str) -> String {
        if name.starts_with('_') {
            let lib = self
                .lookup_member_here(recv_ty, name, false)
                .map(|m| self.ctx.lib_of_class(m.class))
                .unwrap_or(self.lib);
            self.private_sym(lib, name)
        } else if self.ctx.is_ext_member(recv_ty, name, false) {
            self.dartx(&js_member_name(name))
        } else {
            js::string_literal(&js_member_name(name))
        }
    }

    /// `-x`, `~x` through an applicable (or the explicit) extension:
    /// `Ext|unary-`/`Ext|~`.
    fn unary_extension_call(&mut self, v: &Js, vty: &Ty, op: &str) -> Option<(Js, Ty)> {
        let found = self.find_extension_member(vty, op, false);
        self.forced_ext = None;
        let (ext, fid, subst) = found?;
        let e = self.ctx.program.extension(ext);
        let lib_var = self.lib_var(e.library);
        let ext_name = self.extension_js_name(ext);
        let ret = match self.ctx.fn_ty(fid).subst_prop(&subst) {
            Ty::Fn { ret, .. } => (*ret).clone(),
            _ => Ty::Dynamic,
        };
        let mut args = self.ext_type_args(ext, &subst);
        args.push(v.code.clone());
        Some((
            Js::prim(format!(
                "{lib_var}[{}]({})",
                js::string_literal(&format!("{ext_name}|{op}")),
                args.join(", ")
            )),
            ret,
        ))
    }

    /// `l op r` through an applicable (or the explicit) extension: `Ext|+`.
    pub(crate) fn binary_extension_call(
        &mut self,
        l: &Js,
        lt: &Ty,
        op: &str,
        r: &Js,
    ) -> Option<(Js, Ty)> {
        let found = self.find_extension_member(lt, op, false);
        self.forced_ext = None;
        let (ext, fid, subst) = found?;
        let e = self.ctx.program.extension(ext);
        let lib_var = self.lib_var(e.library);
        let ext_name = self.extension_js_name(ext);
        let ret = match self.ctx.fn_ty(fid).subst_prop(&subst) {
            Ty::Fn { ret, .. } => (*ret).clone(),
            _ => Ty::Dynamic,
        };
        let mut args = self.ext_type_args(ext, &subst);
        args.push(l.code.clone());
        args.push(r.code.clone());
        Some((
            Js::prim(format!(
                "{lib_var}[{}]({})",
                js::string_literal(&format!("{ext_name}|{op}")),
                args.join(", ")
            )),
            ret,
        ))
    }

    /// Keep an explicit override or select the extension resolved for this access.
    /// A property setter uses its element key (`name_=`).
    pub(crate) fn choose_extension(&mut self, node: Option<ExprId>, name: &str) {
        if self.forced_ext.is_some() {
            return;
        }
        let has = |e: &dartforge_elements::model::ExtensionId| {
            let members = &self.ctx.program.extension(*e).instance_members;
            self.ctx.sym(name).is_some_and(|s| members.contains_key(&s))
        };
        self.forced_ext = node
            .and_then(|n| self.operator_extension(n))
            .filter(|access| has(&access.0));
    }

    fn compound_member(&self, target: ExprId) -> Option<&Resolved> {
        self.ctx.bodies.units[self.unit.0 as usize]
            .compound_extension_members
            .get(&target)
            .map(|(r, _)| r)
    }

    /// The extension type's accessor that `compound_member` is, and `Some(None)`
    /// when it is a member of an ordinary class. An `external` one counts when the
    /// accessor of the target has a body: it may be of another extension type.
    /// `None` when none is recorded, or when both are JavaScript.
    fn other_ext_type_accessor(&self, target: ExprId) -> Option<Option<(ClassId, MemberRef)>> {
        let other = self.compound_member(target)?;
        if let Some(own) = self.resolved_ext_type_member(other) {
            return Some(Some(own));
        }
        if !other.is_extension_member(self.ctx.program) {
            return Some(None);
        }
        let Resolved::Member { class, member, .. } = other else {
            return None;
        };
        self.ext_type_member(target)?;
        Some(Some((*class, *member)))
    }

    /// An extension type declares one of the two accessors of the compound
    /// target `target`, at least.
    fn compound_on_ext_type(&self, target: ExprId) -> bool {
        self.ext_type_member(target).is_some()
            || self.other_ext_type_accessor(target).flatten().is_some()
    }

    fn compound_extension(&self, target: ExprId) -> Option<ExtensionAccess> {
        match self.compound_member(target)? {
            Resolved::ExtensionMember { extension, .. } => {
                Some(ExtensionAccess(*extension, ExtensionSite::Compound(target)))
            }
            _ => None,
        }
    }

    fn extends_extension_type(&self, ext: ExtensionId) -> bool {
        let on = self.ctx.outline.extensions[ext.0 as usize].on;
        matches!(
            self.ctx.table.get(on),
            dartforge_types::table::Type::ExtensionType { .. }
        )
    }

    /// The extension whose operator the common resolution found at `node`: of
    /// `Ext(a) + b`, whose receiver may have an operator of its own, or one
    /// on a nullable type, such as `int?`.
    fn operator_extension(&self, node: ExprId) -> Option<ExtensionAccess> {
        match self.common_resolution(node) {
            Some(Resolved::ExtensionMember { extension, .. }) => {
                Some(ExtensionAccess(*extension, ExtensionSite::Expression(node)))
            }
            _ => None,
        }
    }

    /// The instantiation of the generic function `f` with the type arguments
    /// `rtis`; that of `null`, which a `nullable` one may be, is `null`. In a constant
    /// expression the one of a `nullable` function is a constant too; outside, the CFE
    /// tests a variable, which is none, whatever it holds.
    fn instantiated(&mut self, f: Js, nullable: bool, rtis: &[String], constant: bool) -> Js {
        if nullable {
            let t = self.temp();
            let code = format!(
                "{t} = {}, {t} == null ? null : {}",
                f.at(P_ASSIGN),
                self.instantiation(&Js::prim(t.clone()), rtis, constant && self.in_const)
            );
            return Js::new(code, P_COMMA).paren();
        }
        let f = Js::prim(f.at(P_ASSIGN));
        Js::prim(self.instantiation(&f, rtis, constant))
    }

    /// The instantiation of the generic function `f` with the type arguments
    /// `rtis`: `dart.gbind`, equal to every other one with the same function
    /// and equal arguments. A `constant` one is also the same object everywhere
    /// ([`crate::module::INSTANTIATION_HELPER`]), as the CFE makes it. The
    /// development profile, which has no constant slots, keeps the constant in
    /// the cache of the library instead of looking it up through its type
    /// arguments on each evaluation.
    ///
    /// The key of both is the text, so a `const` local goes into it as its value:
    /// two functions may have locals of one name and other values. A text that
    /// still has a local has no key, and the table of the function finds the
    /// constant.
    pub(crate) fn instantiation(&mut self, f: &Js, rtis: &[String], constant: bool) -> String {
        if !constant {
            return format!("dart.gbind({}, {})", f.code, rtis.join(", "));
        }
        let function = self
            .closed_constant(&f.code)
            .unwrap_or_else(|| f.code.clone());
        if function != f.code {
            crate::const_slots::note_copy(self.m, &function);
        }
        self.m.note_instantiation(self.lib);
        let types = rtis.join(", ");
        let code = format!(
            "{}(dart.gbind({function}, {types}))",
            crate::module::INSTANTIATION_NAME
        );
        if crate::const_slots::enabled(self.ctx) {
            return self.const_slot(code);
        }
        if !crate::const_slots::is_closed(self.ctx, self.m, &function) {
            return code;
        }
        self.m.note_const_record(self.lib);
        let lv = self.lib_var(self.lib);
        format!("{lv}.$C({}, () => {code})", js::string_literal(&code))
    }

    /// The text of the constant that `code` gives, if it means the same anywhere
    /// in the module: that of the value, where `code` is a `const` local.
    pub(crate) fn closed_constant(&self, code: &str) -> Option<String> {
        let mut locals = self.scopes.iter().rev().flat_map(|s| s.values());
        if let Some(l) = locals.find(|l| l.js == code) {
            return l.value.clone();
        }
        crate::const_slots::is_closed(self.ctx, self.m, code).then(|| code.to_string())
    }

    /// Whether `f`, a generic function that is the value of `node` if there is
    /// one, is a constant: inside a constant expression, everything is; outside,
    /// what the CFE makes one before it instantiates it: the tear-off of a
    /// static or top-level function or of a constructor, and the read of a
    /// constant variable. A `final` variable is not, whatever it holds: two
    /// instantiations of it are equal and not identical. Nothing behind a
    /// deferred prefix is, but see [`Self::deferred_tear_off`].
    fn constant_function(&self, f: &Js, node: Option<ExprId>) -> bool {
        self.in_const
            || self.is_constant_tear_off(&f.code)
            || node.is_some_and(|e| self.reads_constant(e))
    }

    /// Whether `code` is the tear-off of a constructor or of a function that a
    /// library, a class or an extension declares.
    fn is_constant_tear_off(&self, code: &str) -> bool {
        use crate::module::TEAR_OFF_NAME;
        code.starts_with(TEAR_OFF_NAME)
            || code.starts_with("(K") && code.contains(TEAR_OFF_NAME)
            || (code.strip_prefix("dart.gFn("))
                .is_some_and(|arguments| self.is_declaration_path(arguments))
    }

    /// Whether the first argument in `arguments` only names a declaration of a
    /// library: `L$a.f`, `L$a.C.f` and, of an extension, `L$a["E|f"]`.
    fn is_declaration_path(&self, arguments: &str) -> bool {
        let owner = arguments.find(['.', '[']).unwrap_or(arguments.len());
        if !(self.ctx.libs.iter()).any(|l| l.js_var == arguments[..owner]) {
            return false;
        }
        let mut quote = None;
        let mut chars = arguments[owner..].chars();
        while let Some(c) = chars.next() {
            match (quote, c) {
                (Some(_), '\\') => _ = chars.next(),
                (Some(q), _) if c == q => quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'') => quote = Some(c),
                (None, ',') => return true,
                (None, '.' | '[' | ']' | '_' | '$') => {}
                (None, _) if c.is_alphanumeric() => {}
                (None, _) => return false,
            }
        }
        false
    }

    /// `f` without the parentheses that the source has around a tear-off, which
    /// mean nothing: `(f)<int>` is the constant `f<int>`. Those of `(check,
    /// tear-off)` stay.
    fn without_parentheses(&self, f: Js) -> Js {
        let mut code = f.code.as_str();
        while code.starts_with('(')
            && crate::const_slots::matching_paren(code.as_bytes(), 0) == Some(code.len() - 1)
        {
            code = &code[1..code.len() - 1];
            if self.is_constant_tear_off(code)
                || self.alias_tearoffs.contains_key(code)
                || self.deferred_tear_off(&Js::prim(code)).is_some()
            {
                return Js::prim(code);
            }
        }
        f
    }

    /// The two parts of `(check, tear-off)`, the text of a generic function read
    /// through a deferred prefix. The CFE puts the instantiation that a context
    /// asks for inside the check, so it is a constant; the explicit one
    /// (`p.f<int>`) and that of a constant variable stay outside, and each of
    /// them makes a new object.
    fn deferred_tear_off(&self, f: &Js) -> Option<(String, Js)> {
        let inner = f.code.strip_prefix('(')?.strip_suffix(')')?;
        let arguments = inner.strip_prefix(DEFERRED_CHECK)?;
        let close = crate::const_slots::matching_paren(arguments.as_bytes(), 0)?;
        let (check, rest) = inner.split_at(DEFERRED_CHECK.len() + close + 1);
        let function = rest.strip_prefix(", ")?;
        self.is_constant_tear_off(function)
            .then(|| (check.to_string(), Js::prim(function)))
    }

    /// Whether `e` is the read of a `const` variable, not behind a deferred prefix.
    fn reads_constant(&self, e: ExprId) -> bool {
        if self.deferred_access(e).is_some() {
            return false;
        }
        let variable = |member: &MemberRef| match member {
            MemberRef::Variable(v) => Some(*v),
            MemberRef::Function(f) => self.ctx.program.function(*f).variable,
        };
        let read = match (&self.expr(e).kind, self.common_resolution(e)) {
            (ExprKind::Parenthesized(inner), _) => return self.reads_constant(*inner),
            (ExprKind::Identifier(name), Some(Resolved::Local(_))) => {
                return self.lookup_local(name.sym).is_some_and(|l| l.constant);
            }
            (_, Some(Resolved::Element(Element::Variable(v)))) => Some(*v),
            (_, Some(Resolved::Element(Element::Function(f)))) => {
                self.ctx.program.function(*f).variable
            }
            (_, Some(Resolved::Member { member, .. })) => variable(member),
            _ => None,
        };
        read.is_some_and(|v| self.ctx.program.variable(v).const_)
    }

    /// The constant tear-off of the constructor `name` of the class or type
    /// alias `declared` of `library`, or of an external function of JavaScript
    /// ([`Self::js_static_tearoff`]), made by `closure`: one object for the
    /// whole program ([`crate::module::TEAR_OFF_HELPER`]). Production writes the
    /// key as a hash, since the text of the names says nothing there. The
    /// closure has no free name of the function around it.
    pub(crate) fn constant_tear_off(
        &mut self,
        library: LibraryId,
        declared: &str,
        name: &str,
        closure: &str,
    ) -> Js {
        let mut key = format!("{}|{declared}.{name}", self.ctx.lib_ident(library));
        if self.ctx.production() {
            key = format!("{:016x}", crate::const_slots::hash(&key));
        }
        self.m.note_tear_off(self.lib);
        let code = format!(
            "{}({}, () => {closure})",
            crate::module::TEAR_OFF_NAME,
            js::string_literal(&key)
        );
        if self.evaluated_once {
            return Js::prim(code);
        }
        Js::prim(crate::const_slots::wrap_closed(self.ctx, self.m, code))
    }

    /// The type that the read `e` checks its value against, and the type of the
    /// variable: another function may have written it after its promotion
    /// (`UnitBodyTypes::checked_reads`). None at the levels that trust the types.
    pub(crate) fn checked_read(&self, e: ExprId) -> Option<dartforge_types::resolved::CheckedRead> {
        let unit = (self.ctx.bodies.units.get(self.unit.0 as usize))
            .filter(|unit| self.checks.downcasts && !unit.checked_reads.is_empty())?;
        unit.checked_reads.get(&e).copied()
    }

    /// `js`, which `e` read, checked where [`Self::checked_read`] says so.
    pub(crate) fn check_promoted_read(&mut self, e: ExprId, js: Js) -> Js {
        let Some(read) = self.checked_read(e) else {
            return js;
        };
        let types = [read.declared, read.promoted].map(|t| self.common_ty_in_scope(t));
        let [Some(declared), Some(promoted)] = types else {
            return js;
        };
        match self.non_null_cast(&js, &declared, &promoted) {
            Some(checked) => checked,
            None => self.as_cast(&js, &promoted),
        }
    }

    /// Production: `v as T` where the static type of `v` is `S?` with `S` a
    /// subtype of `T` (the `_current as E` of every SDK iterator, `E?` to
    /// `E`), or any type that may be `null` when `T` is `Object`. A value that
    /// is not `null` already has the type (sound null safety), so only `null`
    /// goes to the check: `(t = v) != null ? t : T._as(t)`, as `dart2js` writes
    /// it. The check of `null` stays, since `T` may be nullable at run time.
    /// `DARTFORGE_JSPROD_NON_NULL_CASTS=0` keeps the full check.
    pub(crate) fn non_null_cast(&mut self, v: &Js, vty: &Ty, t: &Ty) -> Option<Js> {
        if !self.ctx.production()
            || vty.is_dynamic()
            || !self.ctx.is_potentially_nullable(vty)
            || matches!(vty, Ty::Null | Ty::Void)
            || t.is_nullable()
            // Every value but `null` is an `Object`.
            || !(t.is_class(self.ctx.object) || self.ctx.proves_subtype(&vty.non_null(), t))
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_NON_NULL_CASTS")
                .is_some_and(|x| x == "0")
        {
            return None;
        }
        let (init, name) = if js::is_js_ident(&v.code) {
            (String::new(), v.code.clone())
        } else {
            let tmp = self.temp();
            (format!("({tmp} = {})", v.at(P_ASSIGN)), tmp)
        };
        let first = if init.is_empty() { name.clone() } else { init };
        let check = self.as_cast(&Js::prim(name.clone()), t);
        Some(Js::prim(format!(
            "({first} != null ? {name} : {})",
            check.at(P_ASSIGN)
        )))
    }

    /// A constant expression's text in its production slot
    /// ([`crate::const_slots`]): evaluated and canonicalized once per site.
    pub(crate) fn const_slot(&self, code: String) -> String {
        if self.evaluated_once {
            return code;
        }
        crate::const_slots::wrap(self.ctx, self.m, code)
    }

    pub fn wrap_guards(&mut self, js: Js, guards: Vec<Guard>) -> Js {
        if guards.is_empty() {
            return js;
        }
        // Each guard is inside the previous one: without the parentheses, the
        // comma would end the conditional and the next guard would test the
        // value its temporary got in the last iteration of a loop.
        let mut js = js;
        for g in guards.iter().rev() {
            let code = format!(
                "{} = {}, {} == null ? null : {}",
                g.temp,
                g.init,
                g.temp,
                js.at(P_ASSIGN)
            );
            js = Js::new(code, P_COMMA);
        }
        js.paren()
    }

    fn emit_expr_inner(&mut self, e: ExprId, expected: Option<&Ty>) -> (Js, Ty) {
        let expr = self.expr(e);
        match &expr.kind {
            ExprKind::Int(span) => {
                let text = self.text(*span).replace('_', "");
                let v = parse_int(&text);
                let is_double_ctx = expected.is_some_and(|t| self.ctx.is_double(t));
                // An `int` literal that a JavaScript number cannot hold
                // exactly is a compile-time error on the web, as in DDC and
                // dart2js (the CFE's web target): `9223372036854775807`,
                // `0xffffffffffffffff`. In a `double` context it is a double.
                if !is_double_ctx
                    && !self.ctx.libs[self.ctx.program.unit(self.unit).library.0 as usize].is_sdk
                    && let Some(nearest) = inexact_in_javascript(&text)
                {
                    let raw = self.text(*span).to_string();
                    self.language_error(
                        *span,
                        format!(
                            "The integer literal {raw} can't be represented exactly in JavaScript. In JavaScript {nearest} is the nearest value that can be represented exactly."
                        ),
                    );
                }
                if is_double_ctx {
                    (Js::prim(format!("{v}.0")), self.ctx.t_double())
                } else {
                    (Js::prim(v), self.ctx.t_int())
                }
            }
            ExprKind::Double(span) => {
                let text = self.text(*span).replace('_', "");
                let v: f64 = text.parse().unwrap_or(0.0);
                let s = if v.fract() == 0.0 && v.abs() < 1e21 {
                    format!("{v:.1}")
                } else {
                    let t = text.trim_start_matches('0');
                    if t.starts_with('.') {
                        format!("0{t}")
                    } else {
                        t.to_string()
                    }
                };
                (Js::prim(s), self.ctx.t_double())
            }
            ExprKind::Bool(b) => (
                Js::prim(if *b { "true" } else { "false" }),
                self.ctx.t_bool(),
            ),
            ExprKind::Null => (Js::prim("null"), Ty::Null),
            ExprKind::String(lit) => match self.constant_interpolation(e, lit) {
                Some(text) => (Js::prim(text), self.ctx.t_string()),
                None => self.emit_string_lit(lit),
            },
            ExprKind::Symbol(names) => {
                let text: Vec<&str> = names.iter().map(|n| self.name(n.sym)).collect();
                let symbol = self
                    .m
                    .dart_symbol(self.ctx, Some(self.lib), &text.join("."));
                (
                    Js::prim(self.const_slot(symbol)),
                    self.ctx.symbol_.map(Ty::iface).unwrap_or(Ty::Dynamic),
                )
            }
            ExprKind::Identifier(name) => {
                let (js, ty) = self.emit_identifier(name.sym, e);
                (self.check_promoted_read(e, js), ty)
            }
            ExprKind::DotShorthand { .. } => self.emit_dot_shorthand(e, expected),
            ExprKind::This => self.emit_this(),
            ExprKind::Super => {
                let ty = self.super_ty();
                (Js::prim("super"), ty)
            }
            ExprKind::Parenthesized(inner) => {
                if self.uncoerced.contains(&e) {
                    self.uncoerced.insert(*inner);
                }
                let (js, ty) = self.emit_expr(*inner, expected);
                (js.paren(), ty)
            }
            ExprKind::List {
                const_,
                type_args,
                elements,
            } => {
                let common = if type_args.is_empty() {
                    self.common_type(e)
                } else {
                    None
                };
                self.emit_list_literal(*const_, type_args, elements, expected, common.as_ref(), e)
            }
            ExprKind::SetOrMap {
                const_,
                type_args,
                elements,
            } => {
                let common = if type_args.is_empty() {
                    self.common_type(e)
                } else {
                    None
                };
                self.emit_set_or_map(*const_, type_args, elements, expected, common.as_ref())
            }
            ExprKind::Record {
                positional,
                named,
                const_,
            } => {
                let saved = self.in_const;
                self.in_const = saved || *const_ || self.is_evaluated(e);
                let record = self.emit_record(e, positional, named, expected);
                self.in_const = saved;
                record
            }
            ExprKind::InstanceCreation {
                keyword,
                ty,
                constructor,
                arguments,
            } => self.emit_instance_creation(
                *keyword,
                *ty,
                constructor.as_ref(),
                arguments,
                expected,
            ),
            ExprKind::FunctionExpression(fid) => {
                // The pattern variables it captures, copied into its own
                // binding; inside it they are that binding, so the closures
                // within it copy nothing.
                let copies = self.closure_copies_of(e);
                let saved_copies = std::mem::take(&mut self.closure_copies);
                let saved_const = self.in_const;
                let saved_once = std::mem::replace(&mut self.evaluated_once, false);
                self.in_const = false;
                // The runtime type of a generator without a written return
                // type (the CFE's rule, which gives the `runtimeType`) takes
                // precedence over the static one, which follows the analyzer
                // (`tipos_de_execucao_de_funcoes`). That of a generic function that
                // its own context instantiates is the one before, which has the type
                // parameters that the body reads.
                let common = self
                    .ctx
                    .bodies
                    .units
                    .get(self.unit.0 as usize)
                    .and_then(|u| {
                        u.function_runtime_type(*fid)
                            .or_else(|| u.instantiated_functions.get(&e).copied())
                            .or_else(|| u.get_type(e))
                    });
                let r = self.emit_function_expr(*fid, expected, common, true);
                self.in_const = saved_const;
                self.evaluated_once = saved_once;
                self.closure_copies = saved_copies;
                if copies.is_empty() {
                    return r;
                }
                let params = copies.join(", ");
                let code = format!("(({params}) => {})({params})", r.0.at(P_ASSIGN));
                (Js::prim(code), r.1)
            }
            ExprKind::TypeArguments { target, type_args } => {
                let tys: Vec<Ty> = type_args.iter().map(|t| self.resolve_type(*t)).collect();
                // `C<int>`, `prefix.C<int>` and the same of an alias: the type.
                let written = match self.type_name(*target) {
                    Some(Element::Class(c)) => Some(self.ctx.denoted_type(c, tys.clone())),
                    // `G<int>` of `typedef G<T> = List<T>`: the aliased type.
                    Some(Element::Typedef(td)) => {
                        let data = &self.ctx.outline.typedefs[td.0 as usize];
                        let params = data.type_params.iter().map(|p| p.0);
                        let map: HashMap<u32, Ty> = params.zip(tys.iter().cloned()).collect();
                        Some(self.ctx.ty_of(data.target_type).subst_prop(&map))
                    }
                    _ => None,
                };
                if let Some(t) = written {
                    let rti = self.rti(&t);
                    if self.in_foreign_js {
                        return (Js::prim(rti), self.ctx.t_type());
                    }
                    return (
                        Js::prim(format!("dart_rti.createRuntimeType({rti})")),
                        self.ctx.t_type(),
                    );
                }
                let (fjs, fty) = self.emit_expr(*target, None);
                let fjs = self.without_parentheses(fjs);
                let rtis: Vec<String> = tys.iter().map(|t| self.rti(t)).collect();
                let constant = tys.iter().all(|t| !t.mentions_params())
                    && self.constant_function(&fjs, Some(*target));
                let ret_ty = fty.instantiate_function(&tys);
                (Js::prim(self.instantiation(&fjs, &rtis, constant)), ret_ty)
            }
            ExprKind::Unary {
                op: op @ (UnaryOp::Neg | UnaryOp::BitNot),
                operand,
            } if self.ext_type_member(e).is_some() => {
                let _ = op;
                let Some((owner, MemberRef::Function(f))) = self.ext_type_member(e) else {
                    unreachable!()
                };
                let (v, _) = self.emit_expr(*operand, None);
                self.ext_type_operator(&v, Some(*operand), owner, f, &[])
            }
            ExprKind::Unary { op, operand } => self.emit_unary(*op, *operand, e),
            ExprKind::Binary { op, left, right }
                if !matches!(
                    op,
                    BinaryOp::And
                        | BinaryOp::Or
                        | BinaryOp::IfNull
                        | BinaryOp::Eq
                        | BinaryOp::NotEq
                ) && self.ext_type_member(e).is_some() =>
            {
                // Operator declared in an extension type: the helper function.
                let Some((owner, MemberRef::Function(f))) = self.ext_type_member(e) else {
                    unreachable!()
                };
                let (l, _) = self.emit_expr(*left, None);
                let ctx_r = self.ext_type_param(Some(*left), owner, f, 0);
                let (r, _) = self.emit_expr(*right, ctx_r.as_ref());
                self.ext_type_operator(&l, Some(*left), owner, f, &[r])
            }
            ExprKind::Binary { op, left, right } => {
                self.emit_binary(*op, *left, *right, expected, e)
            }
            ExprKind::Conditional {
                condition,
                then,
                else_,
            } if self.constant(*condition).is_some() => {
                let branch = if self.constant(*condition) == Some(true) {
                    *then
                } else {
                    *else_
                };
                // The selected operand is still part of a conditional: implicit
                // `.call` conversion belongs to the whole expression, whose
                // static type also includes the discarded operand.
                self.uncoerced.insert(branch);
                let (js, ty) = self.emit_expr(branch, expected);
                // A generic function that the whole instantiates is still generic.
                let generic = matches!(&ty, Ty::Fn { type_params, .. } if !type_params.is_empty());
                let ty = match self.common_type(e) {
                    Some(t) if !generic || self.common_implicit_instantiation(e).is_none() => t,
                    _ => ty,
                };
                (js, ty)
            }
            ExprKind::Conditional {
                condition,
                then,
                else_,
            } => {
                self.pending_promotions.clear();
                self.negated_promotions.clear();
                let (c, _) = self.emit_cond(*condition);
                let promos = std::mem::take(&mut self.pending_promotions);
                let neg = std::mem::take(&mut self.negated_promotions);
                self.push_scope();
                for (sym, t) in &promos {
                    if let Some(loc) = self.lookup_local(*sym).cloned() {
                        self.declare_promoted(*sym, loc, t.clone());
                    }
                }
                self.uncoerced.insert(*then);
                let (a, at) = self.emit_expr(*then, expected);
                self.pop_scope();
                self.push_scope();
                for (sym, t) in &neg {
                    if let Some(loc) = self.lookup_local(*sym).cloned() {
                        self.declare_promoted(*sym, loc, t.clone());
                    }
                }
                self.uncoerced.insert(*else_);
                let (b, bt) = self.emit_expr(*else_, expected);
                self.pop_scope();
                let ty = self.ctx.lub(&at, &bt);
                (
                    Js::new(
                        format!("{} ? {} : {}", c.at(P_COND + 1), a.at(P_COND), b.at(P_COND)),
                        P_COND,
                    ),
                    ty,
                )
            }
            ExprKind::Is { value, ty, negated } => {
                let (v, vty) = self.emit_expr(*value, None);
                let t = self.resolve_type(*ty);
                let test = self.is_test(&v, &t);
                // Local variable promotion.
                if let ExprKind::Identifier(n) = &self.expr(*value).kind {
                    if self.lookup_local(n.sym).is_some()
                        && (self.ctx.proves_subtype(&t, &vty) || vty.is_dynamic())
                    {
                        if *negated {
                            self.negated_promotions.push((n.sym, t.clone()));
                        } else {
                            self.pending_promotions.push((n.sym, t.clone()));
                        }
                    }
                }
                // No object of the class exists in the closed world (`dart2js`
                // proves the same by type inference): the test is a constant,
                // and the compressor drops the branch it guards. The value is
                // still evaluated.
                if let Ty::Iface {
                    class,
                    nullable: false,
                    ..
                } = &t
                    && let Some(f) = self.ctx.filter.filter(|f| f.folds_conditions())
                    && f.never_instantiated(*class)
                    && !self.ctx.is_js_class(*class)
                    && !self.ctx.interop_ext_types.contains(class)
                {
                    let result = if *negated { "true" } else { "false" };
                    let quiet = crate::settled::reads_no_property(&v.code)
                        || (is_pure_operand(&v.code) && self.reads_plain_data(*value));
                    return if quiet {
                        (Js::prim(result), self.ctx.t_bool())
                    } else {
                        (
                            Js::prim(format!("({}, {result})", v.code)),
                            self.ctx.t_bool(),
                        )
                    };
                }
                if *negated {
                    (
                        Js::new(format!("!{}", test.at(P_UNARY)), P_UNARY),
                        self.ctx.t_bool(),
                    )
                } else {
                    (test, self.ctx.t_bool())
                }
            }
            ExprKind::As { value, ty } => {
                let t = self.resolve_type(*ty);
                // The type written is not the context of the operand (as in
                // the CFE, `visitAsExpression`): no implicit conversion comes
                // before the test, not the tear-off of `call`, not the
                // instantiation of a generic function (JS117).
                let (v, vty) = self.emit_expr(*value, None);
                if self.proves_value(*value, &vty, &t) && !vty.is_dynamic() {
                    return (v, t);
                }
                // `dart2js:as:trust`: the value is assumed to have the type.
                if !self.checks.explicit_casts {
                    return (self.trusted_from(&v, &vty, &t), t);
                }
                if let Some(cast) = self.non_null_cast(&v, &vty, &t) {
                    return (cast, t);
                }
                (self.as_cast(&v, &t), t)
            }
            ExprKind::Assign { op, target, value } => self.emit_assign(*op, *target, *value, e),
            ExprKind::PatternAssign { pattern, value } => {
                let context = self.common_operand_type(*value);
                let (mut vjs, vty) = self.emit_expr(*value, context.as_ref());
                if vty.is_dynamic() {
                    vjs = self.coerce_to_pattern(*pattern, vjs);
                }
                let t = self.temp();
                let mut binds = Vec::new();
                self.pattern_assign = true;
                let cond = self.pattern_cond(*pattern, &t, &vty, &mut binds);
                self.pattern_assign = false;
                let code = if cond == "true" {
                    format!("{t} = {}, {t}", vjs.code)
                } else {
                    self.m.use_sdk("core");
                    format!(
                        "{t} = {}, ({cond}) || dart.throw(new core.StateError.new(\"Pattern matching error\")), {t}",
                        vjs.code
                    )
                };
                (Js::new(code, P_COMMA).paren(), vty)
            }
            ExprKind::Cascade {
                target,
                sections,
                null_aware,
            } => {
                self.uncoerced.insert(*target);
                let (tjs, tty) = self.emit_expr(*target, expected);
                let t = self.temp();
                let recv_ty = self.receiver_ty(*target, tty.clone());
                self.cascade.push((t.clone(), recv_ty));
                let mut parts = Vec::new();
                for s in sections.iter() {
                    let saved = self.discarded_index_target;
                    if let ExprKind::Assign {
                        op: AssignOp::Compound(_),
                        target,
                        ..
                    } = &self.expr(*s).kind
                    {
                        self.discarded_index_target = Some(*target);
                    }
                    let (sjs, _) = self.emit_expr(*s, None);
                    self.discarded_index_target = saved;
                    parts.push(sjs.into_at(P_ASSIGN));
                }
                self.cascade.pop();
                let body = if parts.is_empty() {
                    t.clone()
                } else {
                    format!("{}, {t}", parts.join(", "))
                };
                let code = if *null_aware {
                    format!("{t} = {}, {t} == null ? null : ({body})", tjs.code)
                } else {
                    format!("{t} = {}, {body}", tjs.code)
                };
                (Js::new(code, P_COMMA).paren(), tty)
            }
            ExprKind::CascadeTarget => {
                let (t, ty) = self
                    .cascade
                    .last()
                    .cloned()
                    .unwrap_or(("null".into(), Ty::Dynamic));
                (Js::prim(t), ty)
            }
            ExprKind::Await(inner) => {
                let (v, vty) = self.emit_expr(*inner, None);
                // The type of the value and whether it must be tested before it is
                // awaited (the CFE's runtime check type: `await o` with `Object o =
                // Future<Object?>…` keeps the future).
                let awaited = self
                    .ctx
                    .bodies
                    .units
                    .get(self.unit.0 as usize)
                    .and_then(|u| u.awaits.get(&e).copied());
                let (ty, needs_check) = match awaited {
                    Some((t, tested)) => {
                        let in_scope = self.common_ty_in_scope(t);
                        // The type comes from the static type of the value, which only
                        // names the variables of the declarations around it.
                        debug_assert!(
                            in_scope.is_some() || !tested,
                            "the type of an `await` names a type variable out of scope"
                        );
                        (in_scope.unwrap_or_else(|| self.ctx.ty_of(t)), tested)
                    }
                    None => (self.flatten_future(&vty), false),
                };
                let v = match self.ctx.future_ {
                    Some(future) if needs_check => {
                        self.m.use_sdk("async");
                        let check = Ty::iface_args(future, vec![ty.clone()]);
                        Js::prim(format!(
                            "async.awaitWithTypeCheck({}, {})",
                            self.rti(&check),
                            v.code
                        ))
                    }
                    _ => v,
                };
                (
                    Js::new(format!("yield {}", v.at(P_YIELD)), P_YIELD).paren(),
                    ty,
                )
            }
            ExprKind::Throw(inner) => {
                let (v, _) = self.emit_expr(*inner, None);
                (Js::prim(format!("dart.throw({})", v.code)), Ty::Never)
            }
            ExprKind::Rethrow => {
                let v = self
                    .rethrow_var
                    .last()
                    .cloned()
                    .unwrap_or_else(|| "null".into());
                (Js::prim(format!("dart.rethrow({v})")), Ty::Never)
            }
            ExprKind::Switch { value, cases } => self.emit_switch_expr(*value, cases, expected),
            ExprKind::Property { .. } | ExprKind::Index { .. } | ExprKind::Call { .. } => {
                let (js, ty, guards) = self.emit_selector(e, expected);
                (self.wrap_guards(js, guards), ty)
            }
        }
    }

    // -----------------------------------------------------------------------
    // Literals
    // -----------------------------------------------------------------------

    /// The text of an interpolated value `v` of static type `vty` (`"…$v…"`),
    /// to be joined with `+` after a string (`alone`: the whole line, which
    /// must itself be a string): a `String` as it is, a number or `bool`
    /// through `dart.strSafe`, anything else through `dart.str`. The
    /// production profile converts a non-nullable number with `dart.strNum`
    /// (`JSNumber.toString` without the extension call and its error path)
    /// and a non-nullable `bool` with the JavaScript `+`, which gives the
    /// same `true`/`false` as `JSBool.toString`
    /// (`DARTFORGE_JSPROD_STR_PRIMITIVES=0` keeps `dart.strSafe`).
    ///
    /// Also whether the text is a string for JavaScript: a `bool` is not until
    /// it is added to one. The first character of the text does not tell it:
    /// `"abc".startsWith(x)` is a `bool`.
    pub(crate) fn interpolation_part(&mut self, v: Js, vty: &Ty, alone: bool) -> (String, bool) {
        if self.ctx.is_string(vty) {
            let level = if alone { P_ASSIGN } else { P_ADD };
            return (v.into_at(level), true);
        }
        if self.ctx.production() && self.ctx.str_num_patch() {
            if self.ctx.is_num_like(vty) {
                return (format!("dart.strNum({})", v.into_at(P_ASSIGN)), true);
            }
            if self.ctx.is_bool(vty) {
                // `+` is left-associative and the caller starts every
                // concatenation with a string.
                return if alone {
                    (format!("\"\" + {}", v.into_at(P_ADD + 1)), true)
                } else {
                    (v.into_at(P_ADD + 1), false)
                };
            }
        }
        let text =
            if self.ctx.is_num_like(vty) && !vty.is_class(self.ctx.num_) || self.ctx.is_bool(vty) {
                format!("dart.strSafe({})", v.code)
            } else {
                format!("dart.str({})", v.code)
            };
        (text, true)
    }

    /// The literal of the string `e` of a constant expression that interpolates what may
    /// be a number: the CFE gives the text, and for `-0.0` and some of the numbers above
    /// 2^53 it is not that of JavaScript.
    fn constant_interpolation(&self, e: ExprId, lit: &ast::StringLit) -> Option<String> {
        use dartforge_types::const_eval::value::InstanceState;
        let may_be_a_number = |part: &ast::StringPart| match part {
            ast::StringPart::Text(_) => false,
            ast::StringPart::Interpolation(x) => !self
                .common_type(*x)
                .is_some_and(|t| self.ctx.is_string(&t) || self.ctx.is_bool(&t)),
        };
        if !self.in_const || !lit.parts.iter().any(may_be_a_number) {
            return None;
        }
        match self.ctx.compilation_constant(self.unit, e)?.state {
            InstanceState::Str(Some(text)) => Some(js::string_literal_units(text.iter().copied())),
            _ => None,
        }
    }

    fn emit_string_lit(&mut self, lit: &ast::StringLit) -> (Js, Ty) {
        let mut parts: Vec<String> = Vec::new();
        let mut pending: Vec<u16> = Vec::new();
        // Empty text pieces around an interpolation do not provide the string
        // operand needed by JavaScript's primitive concatenation.
        let alone = lit
            .parts
            .iter()
            .filter(|part| match part {
                ast::StringPart::Text(text) => text.utf16_len() != 0,
                ast::StringPart::Interpolation(_) => true,
            })
            .take(2)
            .count()
            == 1;
        let mut interpolated = false;
        // Whether the first part is a string for JavaScript.
        let mut starts_as_string = None;
        for part in lit.parts.iter() {
            match part {
                ast::StringPart::Text(t) => pending.extend(t.code_units()),
                ast::StringPart::Interpolation(e) => {
                    interpolated = true;
                    if !pending.is_empty() {
                        starts_as_string.get_or_insert(true);
                        parts.push(js::string_literal_units(pending.drain(..)));
                    }
                    let (v, vty) = self.emit_expr(*e, None);
                    // A lone interpolation (`"$b"`) is the whole string.
                    let (part, is_string) = self.interpolation_part(v, &vty, alone);
                    starts_as_string.get_or_insert(is_string);
                    parts.push(part);
                }
            }
        }
        if !pending.is_empty() || parts.is_empty() {
            parts.push(js::string_literal_units(pending.drain(..)));
        }
        if parts.len() == 1 {
            // A lone value can still be an assignment, conditional or coercing
            // addition. Member access must bind to its complete string value.
            let precedence = if interpolated { P_ASSIGN } else { P_PRIMARY };
            return (Js::new(parts.remove(0), precedence), self.ctx.t_string());
        }
        // Make sure the concatenation starts with a string.
        if starts_as_string == Some(false) {
            parts.insert(0, "\"\"".into());
        }
        (Js::new(parts.join(" + "), P_ADD), self.ctx.t_string())
    }

    /// Expected element type for a collection literal.
    fn expected_arg(
        &self,
        expected: Option<&Ty>,
        class: Option<ClassId>,
        idx: usize,
    ) -> Option<Ty> {
        let e = expected?;
        let c = class?;
        let sup = self.ctx.as_super(&e.non_null(), c)?;
        sup.args().get(idx).cloned()
    }

    /// List literal. `common` is the type the common inference gave the
    /// literal without written type arguments: the element type comes from it
    /// (with the context and the upper bound of the specification); without
    /// it, from the context and the elements by the emitter's own deduction.
    fn emit_list_literal(
        &mut self,
        const_: bool,
        type_args: &[ast::TypeId],
        elements: &[CollectionElement],
        expected: Option<&Ty>,
        common: Option<&Ty>,
        node: ExprId,
    ) -> (Js, Ty) {
        let const_ = const_ || self.in_const;
        let saved_const = self.in_const;
        if const_ {
            self.in_const = true;
        }
        let common = common
            .filter(|t| t.is_class(self.ctx.list_))
            .and_then(|t| t.args().first().cloned());
        let r = self.emit_list_literal_inner(const_, type_args, elements, expected, common, node);
        self.in_const = saved_const;
        r
    }

    fn emit_list_literal_inner(
        &mut self,
        const_: bool,
        type_args: &[ast::TypeId],
        elements: &[CollectionElement],
        expected: Option<&Ty>,
        common: Option<Ty>,
        node: ExprId,
    ) -> (Js, Ty) {
        let elem_ty = if let Some(t) = type_args.first() {
            self.resolve_type(*t)
        } else if let Some(t) = common {
            t
        } else if let Some(t) = self
            .expected_arg(expected, self.ctx.list_, 0)
            .or_else(|| self.expected_arg(expected, self.ctx.iterable_, 0))
        {
            t
        } else {
            self.infer_elements_ty(elements)
        };
        let list_ty = self.ctx.t_list(elem_ty.clone());
        let simple = elements
            .iter()
            .all(|e| matches!(e, CollectionElement::Expression(_)));
        if simple {
            let items: Vec<String> = elements
                .iter()
                .map(|e| match e {
                    CollectionElement::Expression(x) => {
                        self.emit_literal_item(*x, Some(&elem_ty)).into_at(P_ASSIGN)
                    }
                    _ => unreachable!(),
                })
                .collect();
            if const_ {
                let rti = self.rti(&elem_ty);
                return (
                    Js::prim(
                        self.const_slot(format!("dart.constList({rti}, [{}])", items.join(", "))),
                    ),
                    list_ty,
                );
            }
            if elem_ty.is_dynamic() || self.bare_list == Some(node) {
                return (Js::prim(format!("[{}]", items.join(", "))), list_ty);
            }
            let jsarr = self
                .ctx
                .js_array
                .map(|c| Ty::iface_args(c, vec![elem_ty.clone()]))
                .unwrap_or(list_ty.clone());
            let rti = self.rti(&jsarr);
            self.m.use_sdk("_interceptors");
            if let Some(fact) = self
                .fresh_list_append
                .get(&node)
                .cloned()
                .filter(|f| f.initializer == node && f.element == elem_ty && items.is_empty())
            {
                let helper = crate::fresh_list_append::helper_name(self.ctx);
                let owner = self.temp();
                let factory = self.temp();
                return (
                    Js::prim(format!(
                        "({owner} = _interceptors.JSArray, {factory} = {owner}.of, {} = {helper}.create({factory}, {owner}, {rti}, []), {}.list)",
                        fact.token, fact.token
                    )),
                    list_ty,
                );
            }
            return (
                Js::prim(format!(
                    "_interceptors.JSArray.of({rti}, [{}])",
                    items.join(", ")
                )),
                list_ty,
            );
        }
        // General form: an IIFE that builds the list.
        let t = self.temp();
        let saved_w = std::mem::take(&mut self.w);
        let jsarr = self
            .ctx
            .js_array
            .map(|c| Ty::iface_args(c, vec![elem_ty.clone()]))
            .unwrap_or(list_ty.clone());
        let rti = self.rti(&jsarr);
        self.m.use_sdk("_interceptors");
        if const_ {
            crate::emit_line!(self.w, "{t} = [];");
        } else {
            crate::emit_line!(self.w, "{t} = _interceptors.JSArray.of({rti}, []);");
        }
        let t2 = t.clone();
        for el in elements {
            self.emit_collection_element(el, &elem_ty, None, &|s: &mut Self, v: String| {
                crate::emit_line!(s.w, "{t2}.push({v});");
            });
        }
        if const_ {
            let er = self.rti(&elem_ty);
            crate::emit_line!(self.w, "return dart.constList({er}, {t});");
        } else {
            crate::emit_line!(self.w, "return {t};");
        }
        let body = std::mem::replace(&mut self.w, saved_w).out;
        (self.iife(&body), list_ty)
    }

    fn infer_elements_ty(&mut self, elements: &[CollectionElement]) -> Ty {
        // Without emitting: types the elements in a throwaway copy of the writer.
        let mut tys = Vec::new();
        let saved = std::mem::take(&mut self.w);
        let saved_temps = self.temps.len();
        let saved_counter = self.temp_counter;
        for el in elements {
            match el {
                CollectionElement::Expression(e) | CollectionElement::NullAwareExpression(e) => {
                    let t = self.type_of(*e);
                    tys.push(if matches!(el, CollectionElement::NullAwareExpression(_)) {
                        t.non_null()
                    } else {
                        t
                    });
                }
                CollectionElement::Spread { value, .. } => {
                    let t = self.type_of(*value);
                    if let Some(it) = self
                        .ctx
                        .iterable_
                        .and_then(|i| self.ctx.as_super(&t.non_null(), i))
                    {
                        tys.push(it.args().first().cloned().unwrap_or(Ty::Dynamic));
                    } else if !matches!(t, Ty::Null) {
                        tys.push(Ty::Dynamic);
                    }
                }
                CollectionElement::If { then, else_, .. } => {
                    tys.push(self.infer_elements_ty(std::slice::from_ref(then)));
                    if let Some(e) = else_ {
                        tys.push(self.infer_elements_ty(std::slice::from_ref(e)));
                    }
                }
                CollectionElement::For { body, .. } | CollectionElement::ForIn { body, .. } => {
                    self.push_scope();
                    if let CollectionElement::ForIn {
                        target: ast::ForInTarget::Declared { name, ty, .. },
                        iterable,
                        ..
                    } = el
                    {
                        let it = self.type_of(*iterable);
                        let et = ty.map(|t| self.resolve_type(t)).unwrap_or_else(|| {
                            self.ctx
                                .iterable_
                                .and_then(|i| self.ctx.as_super(&it, i))
                                .and_then(|t| t.args().first().cloned())
                                .unwrap_or(Ty::Dynamic)
                        });
                        self.declare(name.sym, et);
                    }
                    if let CollectionElement::For {
                        init: Some(ast::ForInit::Variables(list)),
                        ..
                    } = el
                    {
                        let declared = list.ty.map(|t| self.resolve_type(t));
                        for v in list.variables.iter() {
                            let t = match (declared.clone(), v.initializer) {
                                (Some(d), _) => d,
                                (None, Some(i)) => self.type_of(i),
                                _ => Ty::Dynamic,
                            };
                            self.declare(v.name.sym, t);
                        }
                    }
                    tys.push(self.infer_elements_ty(std::slice::from_ref(body)));
                    self.pop_scope();
                }
                CollectionElement::MapEntry { .. } => tys.push(Ty::Dynamic),
            }
        }
        self.w = saved;
        self.temps.truncate(saved_temps);
        self.temp_counter = saved_counter;
        let mut it = tys.into_iter();
        match it.next() {
            None => Ty::Dynamic,
            Some(first) => it.fold(first, |a, b| self.ctx.lub(&a, &b)),
        }
    }

    /// Static type of an expression without emitting it (discards the text).
    pub fn type_of(&mut self, e: ExprId) -> Ty {
        let saved = std::mem::take(&mut self.w);
        let saved_temps = self.temps.len();
        let saved_counter = self.temp_counter;
        let saved_ret = self.returns.len();
        self.speculating += 1;
        let (_, t) = self.emit_expr(e, None);
        self.speculating -= 1;
        self.w = saved;
        self.temps.truncate(saved_temps);
        self.temp_counter = saved_counter;
        self.returns.truncate(saved_ret);
        t
    }

    /// The code of a collection with control flow or of a `switch` expression: a
    /// function called there, which is part of the generator around it when it
    /// waits. A nested `async` closure may also have a `yield` in its text. In a
    /// `sync*`, `yield` is a statement: none of its own is in an expression. The
    /// initializer of a `late` local has none either, and is written inside
    /// functions that are not generators.
    pub fn iife(&self, body: &str) -> Js {
        match self.async_kind {
            AsyncKind::Async | AsyncKind::AsyncStar
                if !self.never_waits && body.contains("yield") =>
            {
                Js::new(
                    format!("yield* (function*() {{\n{body}}}).call(this)"),
                    P_YIELD,
                )
                .paren()
            }
            _ => Js::prim(format!("(() => {{\n{body}}})()")),
        }
    }

    fn emit_collection_element(
        &mut self,
        el: &CollectionElement,
        elem_ty: &Ty,
        value_ty: Option<&Ty>,
        add: &dyn Fn(&mut Self, String),
    ) {
        match el {
            CollectionElement::Expression(e) => {
                let v = self.emit_literal_item(*e, Some(elem_ty));
                add(self, v.code);
            }
            CollectionElement::NullAwareExpression(e) => {
                // Nullable context for the operand (spec 3.8): the `null` is
                // discarded here, it does not reach the literal.
                let v = self.emit_literal_item(*e, Some(&elem_ty.with_nullable(true)));
                let t = self.temp();
                crate::emit_line!(self.w, "{t} = {};", v.code);
                crate::open_block!(self.w, "if ({t} != null) {{");
                add(self, t);
                self.w.close("}");
            }
            CollectionElement::MapEntry {
                key,
                value,
                null_aware_key: false,
                null_aware_value: false,
            } => {
                let k = self.emit_literal_item(*key, Some(elem_ty));
                let v = self.emit_literal_item(*value, value_ty);
                add(self, format!("{}\u{0}{}", k.code, v.code));
            }
            CollectionElement::MapEntry {
                key,
                value,
                null_aware_key,
                null_aware_value,
            } => {
                // Null-aware entry (3.8): the key before the value; a null
                // null-aware key discards the entry WITHOUT evaluating the value.
                let kctx = if *null_aware_key {
                    elem_ty.with_nullable(true)
                } else {
                    elem_ty.clone()
                };
                let k = self.emit_literal_item(*key, Some(&kctx));
                let tk = self.temp();
                crate::emit_line!(self.w, "{tk} = {};", k.code);
                if *null_aware_key {
                    crate::open_block!(self.w, "if ({tk} != null) {{");
                }
                let vctx = value_ty.map(|t| {
                    if *null_aware_value {
                        t.with_nullable(true)
                    } else {
                        t.clone()
                    }
                });
                let v = self.emit_literal_item(*value, vctx.as_ref());
                let tv = self.temp();
                crate::emit_line!(self.w, "{tv} = {};", v.code);
                if *null_aware_value {
                    crate::open_block!(self.w, "if ({tv} != null) {{");
                }
                add(self, format!("{tk}\u{0}{tv}"));
                if *null_aware_value {
                    self.w.close("}");
                }
                if *null_aware_key {
                    self.w.close("}");
                }
            }
            CollectionElement::Spread { value, null_aware } => {
                let (v, vty) = self.emit_expr(*value, None);
                let t = self.temp();
                crate::emit_line!(self.w, "{t} = {};", v.code);
                if *null_aware {
                    crate::open_block!(self.w, "if ({t} != null) {{");
                }
                // A `dynamic` spread is cast to `Iterable`/`Map` and each
                // element to the literal's type, as the CFE does.
                let converted = vty.is_dynamic();
                let vty = if converted {
                    let class = if value_ty.is_some() {
                        self.ctx.map_
                    } else {
                        self.ctx.iterable_
                    };
                    match class {
                        Some(class) => {
                            let n = if value_ty.is_some() { 2 } else { 1 };
                            let target = Ty::iface_args(class, vec![Ty::Dynamic; n]);
                            let cast = self.implicit_cast(&Js::prim(t.clone()), &target);
                            if cast.code != t {
                                crate::emit_line!(self.w, "{t} = {};", cast.code);
                            }
                            if self.checks.downcasts { target } else { vty }
                        }
                        None => vty,
                    }
                } else {
                    vty
                };
                let element = |s: &Self, code: String, ty: &Ty| {
                    if converted {
                        s.implicit_cast(&Js::prim(code), ty).code
                    } else {
                        code
                    }
                };
                if value_ty.is_some() && !converted {
                    // A map whose entries need no conversion is added whole,
                    // as the CFE writes it (`addAll`): the map is read by its
                    // `forEach`, not key by key, so a key that finds nothing
                    // (a `NaN`, JS401) is copied too. The literal's own
                    // `add` writes it ([`MAP_SPREAD`]); a constant one goes
                    // through the entries given.
                    let entries = self.member_access(&vty.non_null(), "entries", false);
                    add(self, format!("{MAP_SPREAD}{entries}\u{0}{t}"));
                } else if let Some(vt) = value_ty {
                    // Map: iterate over the entries.
                    let entries = self.member_access(&vty.non_null(), "entries", false);
                    let x = self.temp();
                    crate::open_block!(self.w, "for ({x} of {t}{entries}) {{");
                    let key = element(self, format!("{x}.key"), elem_ty);
                    let value = element(self, format!("{x}.value"), vt);
                    add(self, format!("{key}\u{0}{value}"));
                    self.w.close("}");
                } else {
                    let x = self.temp();
                    crate::open_block!(self.w, "for ({x} of {t}) {{");
                    let item = element(self, x, elem_ty);
                    add(self, item);
                    self.w.close("}");
                }
                if *null_aware {
                    self.w.close("}");
                }
            }
            CollectionElement::If {
                condition,
                case_pattern,
                guard,
                then,
                else_,
            } => {
                if let Some(pat) = case_pattern {
                    let (vjs, vty) = self.emit_expr(*condition, None);
                    let t = self.temp();
                    crate::emit_line!(self.w, "{t} = {};", vjs.code);
                    // A block of its own: another `if (… case …)` of the
                    // same collection declares its variables again, and the
                    // names may repeat once this scope is gone.
                    self.w.open("{");
                    self.push_scope();
                    let mut binds = Vec::new();
                    let cond = self.pattern_cond(*pat, &t, &vty, &mut binds);
                    for (_, _, jsn) in &binds {
                        crate::emit_line!(self.w, "let {jsn} = null;");
                    }
                    let mut full = cond;
                    if let Some(g) = guard {
                        let (gjs, _) = self.emit_expr(*g, Some(&self.ctx.t_bool()));
                        full = format!("({full}) && {}", gjs.at(P_AND));
                    }
                    crate::open_block!(self.w, "if ({full}) {{");
                    self.emit_collection_element(then, elem_ty, value_ty, add);
                    self.w.close("}");
                    // The else branch does not see the pattern variables: a
                    // name there is the variable outside (as in the `if`
                    // statement, `StmtKind::If`).
                    let pattern_scope = self.scopes.pop();
                    if let Some(e) = else_ {
                        self.w.open("else {");
                        self.push_scope();
                        self.emit_collection_element(e, elem_ty, value_ty, add);
                        self.pop_scope();
                        self.w.close("}");
                    }
                    if let Some(scope) = pattern_scope {
                        self.scopes.push(scope);
                    }
                    self.pop_scope();
                    self.w.close("}");
                    return;
                }
                // A proven condition writes only the live branch, as the world
                // walks only it (`world::impact::walk_element`).
                if guard.is_none()
                    && let Some(live) = self.constant(*condition)
                {
                    if live {
                        self.emit_collection_element(then, elem_ty, value_ty, add);
                    } else if let Some(e) = else_ {
                        self.emit_collection_element(e, elem_ty, value_ty, add);
                    }
                    return;
                }
                let c = self.emit_cond(*condition).0.code;
                crate::open_block!(self.w, "if ({c}) {{");
                self.emit_collection_element(then, elem_ty, value_ty, add);
                self.w.close("}");
                if let Some(e) = else_ {
                    self.w.open("else {");
                    self.emit_collection_element(e, elem_ty, value_ty, add);
                    self.w.close("}");
                }
            }
            CollectionElement::For {
                init,
                condition,
                updates,
                body,
                ..
            } => {
                self.push_scope();
                if let Some(ast::ForInit::Variables(list)) = init
                    && list
                        .variables
                        .iter()
                        .any(|v| v.initializer.is_some_and(|e| self.contains_closure(e)))
                {
                    self.emit_for_capturing_init(None, list, *condition, updates, |s| {
                        s.emit_collection_element(body, elem_ty, value_ty, add);
                    });
                    self.pop_scope();
                    return;
                }
                let mut copied = false;
                let init_js = match init {
                    Some(ast::ForInit::Variables(list)) => self.emit_header_variables(list),
                    Some(ast::ForInit::Expression(e)) => self.emit_discarded(*e).code,
                    Some(ast::ForInit::Pattern { pattern, value, .. }) => {
                        self.w.open("{");
                        let binds = self.emit_pattern_variables(*pattern, *value);
                        let init = self.pattern_loop_variables(&binds);
                        copied = !init.is_empty();
                        init
                    }
                    None => String::new(),
                };
                let cond_js = match condition {
                    Some(c) => self.emit_cond(*c).0.code,
                    None => String::new(),
                };
                let upd: Vec<String> = updates
                    .iter()
                    .map(|u| self.emit_discarded(*u).code)
                    .collect();
                self.w.open(&format!(
                    "for ({init_js}; {cond_js}; {}) {{",
                    upd.join(", ")
                ));
                self.emit_collection_element(body, elem_ty, value_ty, add);
                self.w.close("}");
                if copied {
                    self.pop_scope();
                }
                if let Some(ast::ForInit::Pattern { .. }) = init {
                    self.w.close("}");
                }
                self.pop_scope();
            }
            CollectionElement::ForIn {
                target,
                iterable,
                body,
                await_,
            } => {
                let (ijs, ity) = self.emit_expr(*iterable, None);
                let (ijs, ity) = self.checked_iterable(*iterable, ijs, ity, *await_);
                let et = if *await_ {
                    self.ctx.stream_
                } else {
                    self.ctx.iterable_
                }
                .and_then(|i| self.ctx.as_super(&ity, i))
                .and_then(|t| t.args().first().cloned())
                .unwrap_or(Ty::Dynamic);
                self.push_scope();
                if *await_ {
                    // `await for` in an `async` body, like the statement: a
                    // `StreamIterator` advanced with `yield` (`await`).
                    self.m.use_sdk("async");
                    let it = self.temp();
                    let elem_rti = self.rti(&et);
                    let recipe =
                        self.ctx
                            .recipe_of("dart:async", "StreamIterator", "async|StreamIterator");
                    crate::emit_line!(
                        self.w,
                        "{it} = async.StreamIterator.new({elem_rti}[_eval](\"{recipe}<0>\"), {});",
                        ijs.code
                    );
                    self.w.open("try {");
                    crate::open_block!(self.w, "while ((yield {it}.moveNext())) {{");
                    let current = format!("{it}.current");
                    match target {
                        ast::ForInTarget::Declared { name, ty, .. } => {
                            let t = ty.map(|t| self.resolve_type(t)).unwrap_or(et.clone());
                            let value = self.checked_loop_value(*iterable, &current, &et, &t);
                            let jsn = self.declare(name.sym, t);
                            crate::emit_line!(self.w, "let {jsn} = {value};");
                        }
                        ast::ForInTarget::Pattern { pattern, .. } => {
                            let t = self.temp();
                            crate::emit_line!(self.w, "{t} = {current};");
                            self.emit_pattern_bind_stmt(*pattern, &t, &et);
                        }
                        ast::ForInTarget::Expression(e) => {
                            let (value, ty) =
                                self.checked_target_value(*iterable, *e, &current, &et);
                            let (ljs, _) = self.emit_assign_to(*e, &value, &ty);
                            crate::emit_line!(self.w, "{};", ljs.code);
                        }
                    }
                    self.emit_collection_element(body, elem_ty, value_ty, add);
                    self.w.close("}");
                    self.w.close("}");
                    self.w.open("finally {");
                    crate::emit_line!(self.w, "yield {it}.cancel();");
                    self.w.close("}");
                    self.pop_scope();
                    return;
                }
                let source = self.open_array_walk(*iterable, &ijs, &ity, false);
                match target {
                    ast::ForInTarget::Declared { name, ty, .. } if source.is_some() => {
                        let t = ty.map(|t| self.resolve_type(t)).unwrap_or(et.clone());
                        let value =
                            self.checked_loop_value(*iterable, source.as_ref().unwrap(), &et, &t);
                        let jsn = self.declare(name.sym, t);
                        crate::emit_line!(self.w, "let {jsn} = {value};");
                    }
                    ast::ForInTarget::Declared { name, ty, .. } => {
                        let t = ty.map(|t| self.resolve_type(t)).unwrap_or(et.clone());
                        let jsn = self.declare(name.sym, t.clone());
                        crate::open_block!(self.w, "for (let {jsn} of {}) {{", ijs.code);
                        let value = self.checked_loop_value(*iterable, &jsn, &et, &t);
                        if value != jsn {
                            crate::emit_line!(self.w, "{jsn} = {value};");
                        }
                    }
                    ast::ForInTarget::Pattern { pattern, .. } => {
                        let t = self.temp();
                        match &source {
                            Some(x) => crate::emit_line!(self.w, "{t} = {x};"),
                            None => crate::open_block!(self.w, "for ({t} of {}) {{", ijs.code),
                        }
                        self.emit_pattern_bind_stmt(*pattern, &t, &et);
                    }
                    ast::ForInTarget::Expression(e) => {
                        let x = source.unwrap_or_else(|| {
                            let t = self.temp();
                            crate::open_block!(self.w, "for ({t} of {}) {{", ijs.code);
                            t
                        });
                        let (value, ty) = self.checked_target_value(*iterable, *e, &x, &et);
                        let (ljs, _) = self.emit_assign_to(*e, &value, &ty);
                        crate::emit_line!(self.w, "{};", ljs.code);
                    }
                }
                self.emit_collection_element(body, elem_ty, value_ty, add);
                self.w.close("}");
                self.pop_scope();
            }
        }
    }

    /// Set or map literal; `common` as in [`Self::emit_list_literal`] (it
    /// also decides between set and map, for `{}` with a context).
    fn emit_set_or_map(
        &mut self,
        const_: bool,
        type_args: &[ast::TypeId],
        elements: &[CollectionElement],
        expected: Option<&Ty>,
        common: Option<&Ty>,
    ) -> (Js, Ty) {
        let const_ = const_ || self.in_const;
        let saved_const = self.in_const;
        if const_ {
            self.in_const = true;
        }
        let common = common
            .filter(|t| t.is_class(self.ctx.map_) || t.is_class(self.ctx.set_))
            .cloned();
        let r = self.emit_set_or_map_inner(const_, type_args, elements, expected, common);
        self.in_const = saved_const;
        r
    }

    fn emit_set_or_map_inner(
        &mut self,
        const_: bool,
        type_args: &[ast::TypeId],
        elements: &[CollectionElement],
        expected: Option<&Ty>,
        common: Option<Ty>,
    ) -> (Js, Ty) {
        let is_map = if type_args.len() == 2 {
            true
        } else if type_args.len() == 1 {
            false
        } else if let Some(c) = &common {
            c.is_class(self.ctx.map_)
        } else if elements.is_empty() {
            !expected.is_some_and(|t| {
                t.non_null().class() == self.ctx.set_
                    || self.ctx.set_.is_some_and(|s| {
                        self.ctx.as_super(&t.non_null(), s).is_some()
                            && t.non_null().class() != self.ctx.map_
                    })
            })
        } else {
            let mut any_map = false;
            let mut any_set = false;
            for e in elements {
                self.classify_element(e, &mut any_map, &mut any_set);
            }
            any_map && !any_set
        };
        if is_map {
            let (kt, vt) = if type_args.len() == 2 {
                (
                    self.resolve_type(type_args[0]),
                    self.resolve_type(type_args[1]),
                )
            } else if let Some([k, v]) = common.as_ref().map(|c| c.args()) {
                (k.clone(), v.clone())
            } else if let (Some(k), Some(v)) = (
                self.expected_arg(expected, self.ctx.map_, 0),
                self.expected_arg(expected, self.ctx.map_, 1),
            ) {
                (k, v)
            } else {
                self.infer_map_tys(elements)
            };
            let map_ty = self.ctx.t_map(kt.clone(), vt.clone());
            let simple = elements.iter().all(|e| {
                matches!(
                    e,
                    CollectionElement::MapEntry {
                        null_aware_key: false,
                        null_aware_value: false,
                        ..
                    }
                )
            });
            if simple {
                let mut items = Vec::new();
                for e in elements {
                    if let CollectionElement::MapEntry { key, value, .. } = e {
                        items.push(self.emit_literal_item(*key, Some(&kt)).into_at(P_ASSIGN));
                        items.push(self.emit_literal_item(*value, Some(&vt)).into_at(P_ASSIGN));
                    }
                }
                if const_ {
                    let kr = self.rti(&kt);
                    let vr = self.rti(&vt);
                    return (
                        Js::prim(self.const_slot(format!(
                            "dart.constMap({kr}, {vr}, [{}])",
                            items.join(", ")
                        ))),
                        map_ty,
                    );
                }
                let (cls, rti) = self.map_impl(&kt, &vt);
                if items.is_empty() {
                    return (Js::prim(format!("new {cls}.new({rti})")), map_ty);
                }
                return (
                    Js::prim(format!("new {cls}.from({rti}, [{}])", items.join(", "))),
                    map_ty,
                );
            }
            let (cls, rti) = self.map_impl(&kt, &vt);
            let t = self.temp();
            let saved_w = std::mem::take(&mut self.w);
            if const_ {
                crate::emit_line!(self.w, "{t} = [];");
            } else {
                crate::emit_line!(self.w, "{t} = new {cls}.new({rti});");
            }
            let set = self.member_access(&map_ty, "[]=", false);
            let add_all = self.member_access(&map_ty, "addAll", false);
            let t2 = t.clone();
            for el in elements {
                self.emit_collection_element(el, &kt, Some(&vt), &|s: &mut Self, v: String| {
                    if let Some(spread) = v.strip_prefix(MAP_SPREAD) {
                        let (entries, m) = spread.split_once('\u{0}').unwrap_or(("", spread));
                        if const_ {
                            let x = s.temp();
                            crate::open_block!(s.w, "for ({x} of {m}{entries}) {{");
                            crate::emit_line!(s.w, "{t2}.push({x}.key, {x}.value);");
                            s.w.close("}");
                        } else {
                            crate::emit_line!(s.w, "{t2}{add_all}({m});");
                        }
                        return;
                    }
                    let (k, val) = v.split_once('\u{0}').unwrap_or((&v, "null"));
                    if const_ {
                        crate::emit_line!(s.w, "{t2}.push({k}, {val});");
                    } else {
                        crate::emit_line!(s.w, "{t2}{set}({k}, {val});");
                    }
                });
            }
            if const_ {
                let kr = self.rti(&kt);
                let vr = self.rti(&vt);
                crate::emit_line!(self.w, "return dart.constMap({kr}, {vr}, {t});");
            } else {
                crate::emit_line!(self.w, "return {t};");
            }
            let body = std::mem::replace(&mut self.w, saved_w).out;
            return (self.iife(&body), map_ty);
        }
        // Set
        let et = if let Some(t) = type_args.first() {
            self.resolve_type(*t)
        } else if let Some([t]) = common.as_ref().map(|c| c.args()) {
            t.clone()
        } else if let Some(t) = self
            .expected_arg(expected, self.ctx.set_, 0)
            .or_else(|| self.expected_arg(expected, self.ctx.iterable_, 0))
        {
            t
        } else {
            self.infer_elements_ty(elements)
        };
        let set_ty = self.ctx.t_set(et.clone());
        self.m.use_sdk("collection");
        let lhs = self
            .ctx
            .linked_hash_set
            .map(|c| Ty::iface_args(c, vec![et.clone()]))
            .unwrap_or(set_ty.clone());
        let rti = self.rti(&lhs);
        let simple = elements
            .iter()
            .all(|e| matches!(e, CollectionElement::Expression(_)));
        if simple {
            let items: Vec<String> = elements
                .iter()
                .map(|e| match e {
                    CollectionElement::Expression(x) => {
                        self.emit_literal_item(*x, Some(&et)).into_at(P_ASSIGN)
                    }
                    _ => unreachable!(),
                })
                .collect();
            if const_ {
                let er = self.rti(&et);
                return (
                    Js::prim(
                        self.const_slot(format!("dart.constSet({er}, [{}])", items.join(", "))),
                    ),
                    set_ty,
                );
            }
            if items.is_empty() {
                return (
                    Js::prim(format!("collection.LinkedHashSet.new({rti})")),
                    set_ty,
                );
            }
            return (
                Js::prim(format!(
                    "collection.LinkedHashSet.from({rti}, [{}])",
                    items.join(", ")
                )),
                set_ty,
            );
        }
        let t = self.temp();
        let saved_w = std::mem::take(&mut self.w);
        if const_ {
            crate::emit_line!(self.w, "{t} = [];");
        } else {
            crate::emit_line!(self.w, "{t} = collection.LinkedHashSet.new({rti});");
        }
        let t2 = t.clone();
        for el in elements {
            self.emit_collection_element(el, &et, None, &|s: &mut Self, v: String| {
                if const_ {
                    crate::emit_line!(s.w, "{t2}.push({v});");
                } else {
                    crate::emit_line!(s.w, "{t2}.add({v});");
                }
            });
        }
        if const_ {
            let er = self.rti(&et);
            crate::emit_line!(self.w, "return dart.constSet({er}, {t});");
        } else {
            crate::emit_line!(self.w, "return {t};");
        }
        let body = std::mem::replace(&mut self.w, saved_w).out;
        (self.iife(&body), set_ty)
    }

    /// Marks whether the element indicates a map (an entry) or a set (an expression).
    fn classify_element(&mut self, e: &CollectionElement, any_map: &mut bool, any_set: &mut bool) {
        match e {
            CollectionElement::MapEntry { .. } => *any_map = true,
            CollectionElement::Expression(_) | CollectionElement::NullAwareExpression(_) => {
                *any_set = true
            }
            CollectionElement::Spread { value, .. } => {
                let t = self.type_of(*value);
                if self
                    .ctx
                    .map_
                    .is_some_and(|m| self.ctx.as_super(&t.non_null(), m).is_some())
                {
                    *any_map = true;
                } else if !t.is_dynamic() {
                    *any_set = true;
                }
            }
            CollectionElement::If { then, else_, .. } => {
                self.classify_element(then, any_map, any_set);
                if let Some(e) = else_ {
                    self.classify_element(e, any_map, any_set);
                }
            }
            CollectionElement::For { body, .. } | CollectionElement::ForIn { body, .. } => {
                self.classify_element(body, any_map, any_set);
            }
        }
    }

    fn infer_map_tys(&mut self, elements: &[CollectionElement]) -> (Ty, Ty) {
        let mut ks = Vec::new();
        let mut vs = Vec::new();
        for el in elements {
            match el {
                CollectionElement::MapEntry {
                    key,
                    value,
                    null_aware_key,
                    null_aware_value,
                } => {
                    // A null-aware part enters without the `null` (spec 3.8, NonNull).
                    let k = self.type_of(*key);
                    let v = self.type_of(*value);
                    ks.push(if *null_aware_key { k.non_null() } else { k });
                    vs.push(if *null_aware_value { v.non_null() } else { v });
                }
                CollectionElement::Spread { value, .. } => {
                    let t = self.type_of(*value);
                    if let Some(mt) = self
                        .ctx
                        .map_
                        .and_then(|m| self.ctx.as_super(&t.non_null(), m))
                    {
                        ks.push(mt.args().first().cloned().unwrap_or(Ty::Dynamic));
                        vs.push(mt.args().get(1).cloned().unwrap_or(Ty::Dynamic));
                    }
                }
                CollectionElement::If { then, else_, .. } => {
                    let (k, v) = self.infer_map_tys(std::slice::from_ref(then));
                    if !k.is_dynamic() {
                        ks.push(k);
                        vs.push(v);
                    }
                    if let Some(e) = else_ {
                        let (k, v) = self.infer_map_tys(std::slice::from_ref(e));
                        if !k.is_dynamic() {
                            ks.push(k);
                            vs.push(v);
                        }
                    }
                }
                CollectionElement::For { body, .. } | CollectionElement::ForIn { body, .. } => {
                    self.push_scope();
                    if let CollectionElement::ForIn {
                        target: ast::ForInTarget::Declared { name, ty, .. },
                        iterable,
                        ..
                    } = el
                    {
                        let it = self.type_of(*iterable);
                        let et = ty.map(|t| self.resolve_type(t)).unwrap_or_else(|| {
                            self.ctx
                                .iterable_
                                .and_then(|i| self.ctx.as_super(&it, i))
                                .and_then(|t| t.args().first().cloned())
                                .unwrap_or(Ty::Dynamic)
                        });
                        self.declare(name.sym, et);
                    }
                    if let CollectionElement::For {
                        init: Some(ast::ForInit::Variables(list)),
                        ..
                    } = el
                    {
                        let declared = list.ty.map(|t| self.resolve_type(t));
                        for v in list.variables.iter() {
                            let t = match (declared.clone(), v.initializer) {
                                (Some(d), _) => d,
                                (None, Some(i)) => self.type_of(i),
                                _ => Ty::Dynamic,
                            };
                            self.declare(v.name.sym, t);
                        }
                    }
                    let (k, v) = self.infer_map_tys(std::slice::from_ref(body));
                    self.pop_scope();
                    if !k.is_dynamic() {
                        ks.push(k);
                        vs.push(v);
                    }
                }
                _ => {}
            }
        }
        let fold = |s: &Self, v: Vec<Ty>| -> Ty {
            let mut it = v.into_iter();
            match it.next() {
                None => Ty::Dynamic,
                Some(f) => it.fold(f, |a, b| s.ctx.lub(&a, &b)),
            }
        };
        (fold(self, ks), fold(self, vs))
    }

    /// Map implementation class (`IdentityMap` for primitive keys) and its rti.
    pub(crate) fn map_impl(&mut self, kt: &Ty, vt: &Ty) -> (String, String) {
        self.m.use_sdk("_js_helper");
        let identity = self.ctx.is_js_primitive(kt);
        let name = if identity { "IdentityMap" } else { "LinkedMap" };
        let kr = self.recipe_plain(kt);
        let vr = self.recipe_plain(vt);
        let _ = (kr, vr);
        let cls = format!("_js_helper.{name}");
        // Rti: `_js_helper|IdentityMap<K,V>`.
        let lib = self
            .ctx
            .program
            .libraries
            .iter()
            .position(|l| l.uri == "dart:_js_helper");
        let rti = match lib.and_then(|i| {
            let sym = self.ctx.sym(name)?;
            match self.ctx.program.libraries[i].declared.get(&sym)?.getter {
                Some(Element::Class(c)) => Some(c),
                _ => None,
            }
        }) {
            Some(c) => self.rti(&Ty::iface_args(c, vec![kt.clone(), vt.clone()])),
            None => self.rti(&self.ctx.t_map(kt.clone(), vt.clone())),
        };
        (cls, rti)
    }

    pub fn recipe_plain(&self, t: &Ty) -> String {
        let _ = t;
        String::new()
    }

    /// The official compilers put a constant in the place of `e`, written without
    /// `const` ([`dartforge_types::evaluated`]).
    fn is_evaluated(&self, e: ExprId) -> bool {
        let evaluated = Evaluated {
            program: self.ctx.program,
            interner: self.ctx.interner,
            table: self.ctx.table,
            core: self.ctx.core,
            bodies: self.ctx.bodies,
            unit: self.unit,
            place: self,
        };
        evaluated.is_evaluated(e)
    }

    fn emit_record(
        &mut self,
        record: ExprId,
        positional: &[ExprId],
        named: &[(ast::Name, ExprId)],
        expected: Option<&Ty>,
    ) -> (Js, Ty) {
        // Field contexts: those of the record context or, when it does not
        // have the literal's shape (a pattern's schema), the field types the
        // common inference gave the literal, so that implicit `call`
        // tear-offs and downcasts happen per field like in the CFE.
        let same_shape = |t: &Ty| {
            matches!(t, Ty::Record { pos, named: n, .. }
                if pos.len() == positional.len() && n.len() == named.len())
        };
        let context = expected
            .filter(|t| same_shape(t))
            .cloned()
            .or_else(|| self.common_type(record).filter(|t| same_shape(t)));
        let (ctx_pos, ctx_named) = match context {
            Some(Ty::Record { pos, named, .. }) => (pos, named),
            _ => (Vec::new(), Vec::new()),
        };
        let mut pos_js = Vec::new();
        let mut pos_ty = Vec::new();
        for (i, e) in positional.iter().enumerate() {
            let (j, t) = self.emit_expr(*e, ctx_pos.get(i));
            pos_js.push(j.into_at(P_ASSIGN));
            pos_ty.push(t);
        }
        let mut named_items: Vec<(String, String, Ty)> = Vec::new();
        for (n, e) in named {
            let name = self.name(n.sym).to_string();
            let field = ctx_named.iter().find(|(m, _)| *m == name).map(|(_, t)| t);
            let (j, t) = self.emit_expr(*e, field);
            named_items.push((name, j.into_at(P_ASSIGN), t));
        }
        // Evaluation order preserved through temps when named fields are out of order.
        let mut sorted = named_items.clone();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        let in_order = named_items
            .iter()
            .map(|x| &x.0)
            .eq(sorted.iter().map(|x| &x.0));
        // Named fields before some positional one in the source? Then the evaluation order requires temps.
        let mut interleaved = false;
        let mut seen_named = false;
        for (n, e) in named
            .iter()
            .map(|(n, e)| (Some(n), *e))
            .chain(std::iter::empty())
        {
            let _ = (n, e);
        }
        {
            let mut named_spans: Vec<usize> = named
                .iter()
                .map(|(_, e)| self.expr(*e).span.start)
                .collect();
            let pos_spans: Vec<usize> = positional
                .iter()
                .map(|e| self.expr(*e).span.start)
                .collect();
            named_spans.sort();
            if let (Some(&first_named), Some(&last_pos)) = (named_spans.first(), pos_spans.last()) {
                if first_named < last_pos {
                    interleaved = true;
                }
            }
            let _ = &mut seen_named;
        }
        let mut prefix = String::new();
        // A constant has no effect, so the order of its fields is not
        // observable: no temps (in a default value they would also be read
        // before their declaration).
        let sorted_vals: Vec<String> =
            if (in_order && !interleaved) || named_items.is_empty() || self.in_const {
                sorted.iter().map(|x| x.1.clone()).collect()
            } else {
                // Evaluate everything in source order into temps.
                let mut temps: HashMap<String, String> = HashMap::default();
                let mut order: Vec<(usize, Option<String>, String)> = Vec::new();
                for (i, e) in positional.iter().enumerate() {
                    order.push((self.expr(*e).span.start, None, pos_js[i].clone()));
                }
                for ((n, e), (_, v, _)) in named.iter().zip(named_items.iter()) {
                    order.push((
                        self.expr(*e).span.start,
                        Some(self.name(n.sym).to_string()),
                        v.clone(),
                    ));
                }
                order.sort_by_key(|x| x.0);
                let mut new_pos: Vec<String> = Vec::new();
                for (_, name, v) in order {
                    let t = self.temp();
                    prefix.push_str(&format!("{t} = {v}, "));
                    match name {
                        Some(n) => {
                            temps.insert(n, t);
                        }
                        None => new_pos.push(t),
                    }
                }
                pos_js = new_pos;
                sorted.iter().map(|x| temps[&x.0].clone()).collect()
            };
        let names: Vec<String> = sorted.iter().map(|x| x.0.clone()).collect();
        let shape = format!("{};{}", pos_js.len() + names.len(), names.join(","));
        let named_js = if names.is_empty() {
            "void 0".to_string()
        } else {
            format!(
                "[{}]",
                names
                    .iter()
                    .map(|n| js::string_literal(n))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let mut values = pos_js.clone();
        values.extend(sorted_vals);
        let mut code = format!(
            "dart.recordLiteral({}, {}, {named_js}, [{}])",
            js::string_literal(&shape),
            pos_js.len(),
            values.join(", ")
        );
        // A constant record is canonical by value
        // ([`crate::module::RECORD_CONSTANT_HELPER`]), like the constant
        // objects and lists its fields hold; a cache keyed by the text of one
        // library separated equal constants written in different ways or in
        // other libraries (`docs/PENDENCIAS.md`, JS43).
        if self.in_const {
            self.m.note_record_constant(self.lib);
            let helper = crate::module::RECORD_CONSTANT_NAME;
            code = self.const_slot(format!("{helper}({code})"));
        }
        let ty = Ty::Record {
            pos: pos_ty,
            named: sorted.into_iter().map(|(n, _, t)| (n, t)).collect(),
            nullable: false,
        };
        if prefix.is_empty() {
            (Js::prim(code), ty)
        } else {
            (Js::new(format!("{prefix}{code}"), P_COMMA).paren(), ty)
        }
    }

    // -----------------------------------------------------------------------
    // Identifiers and member access
    // -----------------------------------------------------------------------

    /// `this` (the extension's receiver, `$this`, inside one).
    fn emit_this(&mut self) -> (Js, Ty) {
        if let Some(t) = &self.extension_this {
            return (Js::prim("$this"), t.clone());
        }
        let ty = self
            .class
            .map(|c| self.ctx.this_ty(c))
            .unwrap_or(Ty::Dynamic);
        (Js::prim("this"), ty)
    }

    fn emit_identifier(&mut self, sym: dartforge_intern::SymbolId, e: ExprId) -> (Js, Ty) {
        let n = self.name(sym).to_string();
        // `$this` in a simple interpolation arrives as an identifier.
        if n == "this" {
            return self.emit_this();
        }
        if self.ctx.type_check.is_some() {
            self.check_target(e, &self.resolve_ident(sym));
        }
        // Instance member of an extension type through the implicit `this`.
        if let Some((owner, member)) = self.ext_type_member(e) {
            return self.ext_type_read(&Js::prim("$this"), None, owner, member);
        }
        match self.ident_target(sym, e) {
            IdentTarget::Local(js, ty) => {
                // The type of the read is the common inference's: the declared
                // one with the promotions and demotions of the specification's
                // flow analysis (`int? v = 3; v` is `int`; patterns, `catch`
                // and `as` promote; an assignment in a loop undoes it). The
                // emitter's scope only keeps the declared type. Only for a node
                // the inference visited (the resolution is a local) and that is
                // not the target of a compound write (whose read type stays on
                // the assignment node), so as not to swap a type for `dynamic`.
                let ty = match self.common_resolution(e) {
                    Some(Resolved::Local(_) | Resolved::Parameter { .. })
                        if !self.ctx.is_write_target(self.unit, e) =>
                    {
                        self.value_type(e).unwrap_or(ty)
                    }
                    _ => ty,
                };
                if let Some(l) = self.lookup_local(sym).cloned()
                    && let Some(empty) = l.late
                {
                    if let Some(init) = &l.lazy_init
                        && l.late_final
                    {
                        // A `late final` local assigned while its initializer
                        // runs is an error (`LateError.localADI`).
                        self.m.use_sdk("_internal");
                        let t = self.temp();
                        let name = js::string_literal(self.ctx.late_name(&n));
                        return (
                            Js::new(
                                format!(
                                    "{js} === {empty} ? ({t} = {init}, {js} === {empty} ? {js} = {t} : dart.throw(new _internal.LateError.localADI({name}))) : {js}"
                                ),
                                P_COND,
                            )
                            .paren(),
                            ty,
                        );
                    }
                    if let Some(init) = &l.lazy_init {
                        return (
                            Js::new(format!("{js} === {empty} ? {js} = {init} : {js}",), P_COND)
                                .paren(),
                            ty,
                        );
                    }
                    if l.late_check {
                        self.m.use_sdk("_internal");
                        return (Js::new(format!("{js} === {empty} ? dart.throw(new _internal.LateError.localNI({})) : {js}", js::string_literal(self.ctx.late_name(&n))), P_COND).paren(), ty);
                    }
                }
                (Js::prim(js), ty)
            }
            IdentTarget::ThisMember(m) => self.emit_member_get(
                &Js::prim("this"),
                &self
                    .class
                    .map(|c| self.ctx.this_ty(c))
                    .unwrap_or(Ty::Dynamic),
                &n,
                Some(m),
            ),
            IdentTarget::Static(c, mk) => self.emit_static_get(c, &n, mk),
            IdentTarget::Element(el) => self.emit_element_get(el, &n),
            IdentTarget::TypeParam(t) if self.in_foreign_js => {
                (Js::prim(self.rti(&t)), self.ctx.t_type())
            }
            IdentTarget::TypeParam(t) => (
                Js::prim(format!("dart_rti.createRuntimeType({})", self.rti(&t))),
                self.ctx.t_type(),
            ),
            IdentTarget::ExtThisMember(_) => {
                let t = self.extension_this.clone().unwrap_or(Ty::Dynamic);
                self.choose_extension(Some(e), &n);
                let (js, ty) = self.emit_member_get(&Js::prim("$this"), &t, &n, None);
                let js = self.contravariant_read_check(js, Some(e), None, &t, &n, &ty, true);
                (js, ty)
            }
            IdentTarget::ThisExt => {
                let t = self
                    .class
                    .map(|c| self.ctx.this_ty(c))
                    .unwrap_or(Ty::Dynamic);
                self.choose_extension(Some(e), &n);
                self.emit_member_get(&Js::prim("this"), &t, &n, None)
            }
            IdentTarget::ExtField(ext, v) => (
                Js::prim(self.extension_field_ref(ext, v)),
                self.ctx.var_ty(v),
            ),
            IdentTarget::ExtStatic(ext, fid) => {
                let e = self.ctx.program.extension(ext);
                let ext_name = self.extension_js_name(ext);
                let lib_var = self.lib_var(e.library);
                let f = self.ctx.program.function(fid);
                if f.kind == FunctionKind::Getter {
                    let js = format!(
                        "{lib_var}[{}]",
                        js::string_literal(&format!("{ext_name}|get#{n}"))
                    );
                    return (
                        Js::prim(format!("{js}()")),
                        self.ctx
                            .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type),
                    );
                }
                let js = format!(
                    "{lib_var}[{}]",
                    js::string_literal(&format!("{ext_name}|{n}"))
                );
                let ty = self.ctx.fn_ty(fid);
                (self.tearoff_static(&js, &ty), ty)
            }
            IdentTarget::ExtMember(ext, _) => {
                let t = self.extension_this.clone().unwrap_or(Ty::Dynamic);
                self.forced_ext = Some(ExtensionAccess(ext, ExtensionSite::Lexical));
                match self.try_extension_get(&Js::prim("$this"), &t, &n) {
                    Some(r) => r,
                    None => (Js::prim("null"), Ty::Dynamic),
                }
            }
            IdentTarget::Prefix(_) => (Js::prim("null"), Ty::Dynamic),
            IdentTarget::Unknown => {
                // SDK mode: in an extension on an extension type (the
                // `JSArrayToList on JSArray<T>` *patch*), the representation
                // field read without `this` is the value itself: the extension
                // type is erased to its representation.
                if self.ctx.sdk.is_some() {
                    if let Some(Ty::Iface { class, .. }) = self.extension_this.clone() {
                        if let Some(rep) = self.ctx.program.class(class).representation {
                            if self.ctx.program.variable(rep).name == sym {
                                let ty = self.ctx.var_ty(rep);
                                return (self.trusted(&Js::prim("$this"), &ty), ty);
                            }
                        }
                    }
                }
                // Special type literals.
                if let Some(literal) = self.core_type_literal(&n) {
                    return literal;
                }
                // Nothing in the lexical scope, the imports or the outline has
                // the name: the program is invalid (the VM's `Undefined name`).
                let library = self.ctx.program.unit(self.unit).library;
                if e != ExprId(u32::MAX) && !self.ctx.libs[library.0 as usize].is_sdk {
                    self.language_error(self.expr(e).span, format!("Undefined name '{n}'."));
                }
                (Js::prim(js::ident(&n)), Ty::Dynamic)
            }
        }
    }

    /// The type literal `dynamic` or `Never`, `dart:core`'s names without an element.
    fn core_type_literal(&mut self, name: &str) -> Option<(Js, Ty)> {
        let t = match name {
            "dynamic" => Ty::Dynamic,
            "Never" => Ty::Never,
            _ => return None,
        };
        let js = Js::prim(format!("dart_rti.createRuntimeType({})", self.rti(&t)));
        Some((js, self.ctx.t_type()))
    }

    pub fn emit_element_get(&mut self, el: Element, n: &str) -> (Js, Ty) {
        match el {
            Element::Function(fid) => {
                // SDK mode: `staticInteropGlobalContext` is `dart.global`.
                if crate::own_sdk::intrinsic_of(self.ctx, fid)
                    == Some(crate::own_sdk::Intrinsic::GlobalContext)
                {
                    return (Js::prim("dart.global"), Ty::Dynamic);
                }
                let (js, ty) = self.element_ref(el).expect("function");
                // Tearoff of a top-level function.
                let f = self.ctx.program.function(fid);
                if self.ctx.is_js_member(fid) {
                    return match f.kind {
                        FunctionKind::Getter => {
                            let ret = self
                                .ctx
                                .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type);
                            (
                                self.js_null_check(Js::prim(js), &MemberKind::Getter(fid), &ret),
                                ret,
                            )
                        }
                        FunctionKind::Setter => (Js::prim(js), Ty::Dynamic),
                        _ => (self.js_static_tearoff(fid, &js), ty),
                    };
                }
                match f.kind {
                    FunctionKind::Getter => (
                        Js::prim(js),
                        self.ctx
                            .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type),
                    ),
                    FunctionKind::Setter => (Js::prim(js), Ty::Dynamic),
                    // SDK mode: inside `JS()` and for runtime functions, the
                    // *tearoff* is the raw function (`compiler.dart:7331-7338, 7366`).
                    _ if self.in_foreign_js
                        || crate::own_sdk::function_without_reify(self.ctx, fid) =>
                    {
                        (Js::prim(js), ty)
                    }
                    _ => (self.tearoff_static(&js, &ty), ty),
                }
            }
            Element::Variable(vid) => {
                // SDK mode: a primitive constant folded at the use site.
                if let Some(js) = crate::own_sdk::inline_constant(self, vid) {
                    return (js, self.ctx.var_ty(vid));
                }
                let (js, ty) = self.element_ref(el).expect("variable");
                if self.ctx.is_js_var(vid) {
                    return (
                        self.js_null_check(Js::prim(js), &MemberKind::Field(vid), &ty),
                        ty,
                    );
                }
                (Js::prim(js), ty)
            }
            Element::Class(c) => {
                // A generic class without arguments is instantiated to its
                // bounds (`C` is `C<num>` for `class C<T extends num>`).
                let params: Vec<(u32, Ty)> = self.ctx.class_params[c.0 as usize]
                    .iter()
                    .map(|p| (p.id, (*p.bound).clone()))
                    .collect();
                let args = self.ctx.bounds_instantiation(&params);
                let ty = self.ctx.denoted_type(c, args);
                let rti = self.rti(&ty);
                // SDK mode: a type literal inside `JS()` is the raw rti.
                if self.in_foreign_js {
                    return (Js::prim(rti), self.ctx.t_type());
                }
                (
                    Js::prim(format!("dart_rti.createRuntimeType({rti})")),
                    self.ctx.t_type(),
                )
            }
            // A type alias used as a value: the `Type` of the aliased type,
            // its parameters instantiated to bounds.
            Element::Typedef(td) => {
                let data = &self.ctx.outline.typedefs[td.0 as usize];
                let ids = data.type_params.iter().map(|p| p.0);
                let map: HashMap<u32, Ty> = ids.zip(self.ctx.typedef_defaults(td)).collect();
                let ty = self.ctx.ty_of(data.target_type).subst_prop(&map);
                let rti = self.rti(&ty);
                if self.in_foreign_js {
                    return (Js::prim(rti), self.ctx.t_type());
                }
                (
                    Js::prim(format!("dart_rti.createRuntimeType({rti})")),
                    self.ctx.t_type(),
                )
            }
            _ => (Js::prim(js::ident(n)), Ty::Dynamic),
        }
    }

    /// Tear-off of a method of a JavaScript object: the function itself in
    /// production, as in dart2js, which checks neither its arguments nor its
    /// result; the DDC's wrapper, which does, in development.
    fn js_method_tearoff(&self, read: String, kind: &MemberKind) -> Js {
        if self.ctx.production() {
            return Js::prim(read);
        }
        let check = self.ctx.js_null_checkable(kind);
        Js::prim(format!("dart.tearoffInterop({read}, {check})"))
    }

    /// Calling through the path preserves the JS receiver and the actual arity.
    /// The function is one object for the whole program, whatever library tears
    /// it off ([`Self::constant_tear_off`]), and two declarations of the same
    /// JavaScript function are two.
    fn js_static_tearoff(
        &mut self,
        fid: dartforge_elements::model::FunctionElementId,
        path: &str,
    ) -> Js {
        let check = self.ctx.js_null_checkable(&MemberKind::Method(fid));
        let f = self.ctx.program.function(fid);
        let production = self.ctx.production();
        if !production
            && f.class.is_none()
            && !self
                .ctx
                .js_libs
                .get(&f.library)
                .is_some_and(Option::is_some)
            && !self
                .ctx
                .fn_js
                .get(&fid)
                .and_then(Option::as_ref)
                .is_some_and(|n| n.contains('.'))
        {
            return Js::prim(format!("dart.tearoffInterop({path}, {check})"));
        }
        let mut closure = format!("(...args) => {path}(...args)");
        if !production {
            closure = format!("dart.tearoffInterop({closure}, {check})");
        }
        let owner = match (f.class, f.extension) {
            (Some(c), _) => Some(self.ctx.program.class(c).name),
            (None, Some(x)) => self.ctx.program.extension(x).name,
            (None, None) => None,
        };
        let owner = owner.map_or("", |n| self.ctx.interner.resolve(n));
        let declared = format!("{path} {owner}");
        let name = self.ctx.interner.resolve(f.name);
        self.constant_tear_off(f.library, &declared, name, &closure)
    }

    /// Tearoff of a static/top-level function: `dart.fn(f, rti)` or `dart.gFn`.
    pub fn tearoff_static(&mut self, js: &str, ty: &Ty) -> Js {
        match ty {
            Ty::Fn { type_params, .. } if !type_params.is_empty() => {
                let rti = self.rti(ty);
                let defaults: Vec<String> = (self.ctx.default_arguments(type_params, |_| false))
                    .iter()
                    .map(|d| self.rti(d))
                    .collect();
                Js::prim(format!(
                    "dart.gFn({js}, {rti}, dart.constList(dart_rti._Universe.eval(dart_rti._theUniverse(), \"@\", true), [{}]))",
                    defaults.join(", ")
                ))
            }
            Ty::Fn { .. } => {
                let rti = self.rti(ty);
                Js::prim(format!("dart.fn({js}, {rti})"))
            }
            _ => Js::prim(js.to_string()),
        }
    }

    pub fn emit_static_get(&mut self, c: ClassId, n: &str, mk: MemberKind) -> (Js, Ty) {
        if let Some(js) = self.ctx.js_class_static_ref(c, mk, n) {
            return match mk {
                MemberKind::Method(fid) if !self.ctx.production() && !self.ctx.is_js_class(c) => {
                    let ty = self.ctx.fn_ty(fid);
                    (self.tearoff_static(&js, &ty), ty)
                }
                MemberKind::Method(fid) => (self.js_static_tearoff(fid, &js), self.ctx.fn_ty(fid)),
                MemberKind::Getter(fid) => {
                    let ret = self
                        .ctx
                        .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type);
                    (self.js_null_check(Js::prim(js), &mk, &ret), ret)
                }
                MemberKind::Setter(_) => (Js::prim(js), Ty::Dynamic),
                MemberKind::Field(vid) => {
                    let ty = self.ctx.var_ty(vid);
                    (self.js_null_check(Js::prim(js), &mk, &ty), ty)
                }
            };
        }
        let js = self.static_member_ref(c, n, mk);
        match mk {
            // SDK mode: inside `JS()` and in the runtime, the *tearoff* is raw.
            MemberKind::Method(fid)
                if self.in_foreign_js || crate::own_sdk::function_without_reify(self.ctx, fid) =>
            {
                (Js::prim(js), self.ctx.fn_ty(fid))
            }
            MemberKind::Method(fid) => {
                let ty = self.ctx.fn_ty(fid);
                (self.tearoff_static(&js, &ty), ty)
            }
            MemberKind::Getter(fid) => (
                Js::prim(js),
                self.ctx
                    .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type),
            ),
            MemberKind::Setter(_) => (Js::prim(js), Ty::Dynamic),
            MemberKind::Field(vid) => match crate::own_sdk::inline_constant(self, vid) {
                Some(v) => (v, self.ctx.var_ty(vid)),
                // Production: a `static const` that the class itself holds
                // (`crate::static_slots`) is a lazy getter, which stays a
                // call after the first read. Its value is a canonical
                // constant, never `null`, and reading it has no other effect,
                // so the module keeps it in a constant slot
                // (`crate::const_slots`): `(K ??= C.value)`.
                None if self.ctx.production()
                    && self.ctx.program.variable(vid).static_
                    && self.ctx.program.variable(vid).const_
                    && self.ctx.program.class(c).kind != ClassKind::Enum
                    && self.ctx.static_slot(mk).is_none()
                    && !self.in_foreign_js =>
                {
                    (Js::prim(self.const_slot(js)), self.ctx.var_ty(vid))
                }
                None => (Js::prim(js), self.ctx.var_ty(vid)),
            },
        }
    }

    /// `recv.name` (getter, field, or method tearoff).
    /// Production: `i.isEven` and `i.isOdd` on a non-nullable `int` are the
    /// getters' bodies, `(i & 1) === 0` and `(i & 1) === 1` (`JSNumber`'s
    /// `&` is `(a & b) >>> 0`, the same 0 or 1). The closed world records no
    /// selector for them (`dartforge_world`'s `parity_getter`, the same rule
    /// on the analyzer's static type). `DARTFORGE_JSPROD_INT_PARITY=0` keeps
    /// the getters.
    fn parity_get(&self, recv: &Js, recv_ty: &Ty, name: &str) -> Option<(Js, Ty)> {
        let bit = match name {
            "isEven" => 0,
            "isOdd" => 1,
            _ => return None,
        };
        if !self.ctx.production()
            || !self.ctx.is_int(recv_ty)
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_INT_PARITY")
                .is_some_and(|v| v == "0")
        {
            return None;
        }
        // In parentheses: a condition goes out as text (`emit_cond`), and
        // `!` takes it as a primary (`!i.isEven` was `!(i & 1) === 0`).
        Some((
            Js::prim(format!("(({} & 1) === {bit})", recv.at(P_BITAND))),
            self.ctx.t_bool(),
        ))
    }

    /// The receiver's static class is one the world proves an indexable
    /// primitive (`JSArray`, `JSString`, a native typed array): what
    /// [`Self::native_length_get`] and the trusted index writes test.
    pub(crate) fn indexable_receiver(
        &self,
        recv_ty: &Ty,
    ) -> Option<dartforge_elements::model::ClassId> {
        let Ty::Iface {
            class,
            nullable: false,
            ..
        } = recv_ty
        else {
            return None;
        };
        (self.ctx.production()
            && self
                .ctx
                .filter
                .is_some_and(|f| f.indexable_primitive(*class)))
        .then_some(*class)
    }

    /// Production: `r.length`, `r.isEmpty` and `r.isNotEmpty` on a receiver
    /// the world proves an indexable primitive are the JavaScript `length`
    /// (what the getters of `JSArray`, `JSString` and the typed arrays
    /// return), without the call of the extension getter. No check is
    /// involved, so every level does it. `DARTFORGE_JSPROD_NATIVE_LENGTH=0`
    /// keeps the getters.
    fn native_length_get(&self, recv: &Js, recv_ty: &Ty, name: &str) -> Option<(Js, Ty)> {
        if !matches!(name, "length" | "isEmpty" | "isNotEmpty")
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_NATIVE_LENGTH")
                .is_some_and(|v| v == "0")
        {
            return None;
        }
        if self.indexable_receiver(recv_ty).is_none() && !self.host_list_receiver(recv_ty) {
            return None;
        }
        let length = format!("{}.length", recv.at(P_PRIMARY));
        Some(match name {
            "length" => (Js::prim(length), self.ctx.t_int()),
            // In parentheses: a condition goes out as text (`emit_cond`),
            // and `!` takes it as a primary.
            "isEmpty" => (Js::prim(format!("({length} === 0)")), self.ctx.t_bool()),
            _ => (Js::prim(format!("({length} !== 0)")), self.ctx.t_bool()),
        })
    }

    pub fn emit_member_get(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        name: &str,
        member: Option<Member>,
    ) -> (Js, Ty) {
        // SDK mode: `this._jsString` in an extension type is the value itself
        // (the type is erased to its representation).
        if self.ctx.sdk.is_some() {
            if let Ty::Iface { class, .. } = recv_ty.non_null() {
                if let Some(rep) = self.ctx.program.class(class).representation {
                    if self.ctx.name(self.ctx.program.variable(rep).name) == name {
                        // `JSUint8Array.toDart` only reads it, and gives a list.
                        let ty = self.ctx.var_ty(rep);
                        return (self.trusted(recv, &ty), ty);
                    }
                }
            }
        }
        if self.forced_ext.is_some() {
            if let Some(r) = self.try_extension_get(recv, recv_ty, name) {
                return r;
            }
            self.forced_ext = None;
        }
        if let Some(r) = self.parity_get(recv, recv_ty, name) {
            return r;
        }
        if let Some(r) = self.native_length_get(recv, recv_ty, name) {
            return r;
        }
        let member = member.or_else(|| self.ctx.lookup_member(recv_ty, name, false, self.lib));
        // Object members with helpers.
        let recv_nn = recv_ty.non_null();
        // A nullable receiver may be `null`: the helpers handle it.
        let helper = matches!(
            name,
            "hashCode" | "runtimeType" | "toString" | "noSuchMethod"
        ) && (recv_ty.is_nullable() || !self.has_object_member(&recv_nn, name));
        match name {
            "hashCode" if helper => {
                return (
                    Js::prim(format!("dart.hashCode({})", recv.code)),
                    self.ctx.t_int(),
                );
            }
            "runtimeType" if helper => {
                return (
                    Js::prim(format!("dart.runtimeType({})", recv.code)),
                    self.ctx.t_type(),
                );
            }
            "toString" | "noSuchMethod" if helper => {
                let ty = member
                    .as_ref()
                    .map(|m| self.ctx.member_ty(m))
                    .unwrap_or(Ty::Dynamic);
                return (Js::prim(format!("dart.{}Tearoff({})", name, recv.code)), ty);
            }
            _ => {}
        }
        if recv_ty.is_dynamic() && member.is_none() {
            return (self.dynamic_property(recv, name, None), Ty::Dynamic);
        }
        let Some(m) = member else {
            // Extension? The `call` of one is only what the inference chose.
            if name != "call"
                && let Some(r) = self.try_extension_get(recv, recv_ty, name)
            {
                return r;
            }
            if name == "call"
                && let Some(function) = self.function_of(&recv_nn)
            {
                return (recv.clone(), function.with_nullable(recv_ty.is_nullable()));
            }
            if let Ty::Record { pos, named, .. } = &recv_nn {
                if let Some(idx) = dartforge_frontend::ast::record_position(name) {
                    if idx <= pos.len() {
                        return (
                            Js::prim(format!("{}.${idx}", recv.at(P_PRIMARY))),
                            pos[idx - 1].clone(),
                        );
                    }
                }
                if let Some((_, t)) = named.iter().find(|(n, _)| n == name) {
                    return (
                        Js::prim(format!(
                            "{}{}",
                            recv.at(P_PRIMARY),
                            js::record_field_access(name)
                        )),
                        t.clone(),
                    );
                }
            }
            return (
                Js::prim(format!(
                    "dart.dload({}, {})",
                    recv.code,
                    self.dynamic_member_key(name)
                )),
                Ty::Dynamic,
            );
        };
        let ty = self.ctx.member_ty(&m);
        // A native getter, by its name in JavaScript.
        if matches!(m.kind, MemberKind::Getter(_))
            && recv.code != "super"
            && let Some((f, js)) = self.ctx.host_member(recv_ty, name, false, self.lib)
        {
            let read = format!("{}{}", recv.at(P_PRIMARY), js::prop_access(&js));
            return (
                Js::prim(crate::own_sdk::native_value(self.ctx, f, read)),
                ty,
            );
        }
        let access = self.member_access(recv_ty, name, false);
        let host = self.native_receiver(recv, recv_ty, name, false);
        let js = format!("{}{access}", host.at(P_PRIMARY));
        if self.ctx.is_js_member_kind(&m.kind) {
            // Interop: direct property; `tearoffInterop` for methods.
            return match m.kind {
                MemberKind::Method(_) => (self.js_method_tearoff(js, &m.kind), ty),
                _ => (self.js_null_check(Js::prim(js), &m.kind, &ty), ty),
            };
        }
        match m.kind {
            MemberKind::Method(_) => {
                // Instance method tearoff.
                let key = if name.starts_with('_') {
                    self.private_sym(self.ctx.lib_of_class(m.class), name)
                } else if self.ctx.is_ext_member(recv_ty, name, false) {
                    self.dartx(&js_member_name(name))
                } else {
                    js::string_literal(&js_member_name(name))
                };
                // Production: when every method with this name has the same
                // closed type, the tear-off takes it here instead of from the
                // class's signature table, and the name needs no signature entry.
                // `dart.tbind` is a patch of the SDK that is compiled with the
                // program: `dart_sdk.js` has none.
                if self.ctx.production()
                    && self.ctx.sdk.is_some()
                    && dartforge_elements::env_switch!("DARTFORGE_JSPROD_TYPED_BIND")
                        .is_none_or(|v| v != "0")
                    && dartforge_elements::env_switch!("DARTFORGE_JSPROD_SDK_PATCHES")
                        .is_none_or(|v| v != "0")
                    && !self.ctx.is_ext_member(recv_ty, name, false)
                    && let Some(sym) = self.ctx.sym(name)
                    && let Some(t) = self.ctx.single_method_type(sym)
                {
                    let rti = self.rti(&t);
                    return (
                        Js::prim(format!("dart.tbind({}, {key}, {rti})", recv.code)),
                        ty,
                    );
                }
                (Js::prim(format!("dart.bind({}, {key})", host.code)), ty)
            }
            _ => {
                if let Some(r) = self.inline_getter(recv, recv_ty, &m, &ty) {
                    return r;
                }
                if let Some(r) = self.this_field_read(recv, &m, &access) {
                    return (r, ty);
                }
                if let Some(r) = self.late_field_read(recv, recv_ty, &m, &js) {
                    return (r, ty);
                }
                (self.native_read(recv, recv_ty, name, &access), ty)
            }
        }
    }

    /// Applicable extension getter.
    pub fn try_extension_get(&mut self, recv: &Js, recv_ty: &Ty, name: &str) -> Option<(Js, Ty)> {
        let found = self.find_extension_member(recv_ty, name, false);
        self.forced_ext = None;
        let (ext, fid, subst) = found?;
        let f = self.ctx.program.function(fid);
        let e = self.ctx.program.extension(ext);
        // `toDart` of a `JSExportedDartFunction`: the interop transformer
        // replaces it with `dart:js_util`'s `_jsFunctionToDart`, which reads the
        // Dart function that both variants of `toJS` keep in the wrapper. In
        // the SDKs where the extension is generic (3.7 on), so is the helper,
        // with the extension's type argument.
        if name == "toDart"
            && self.ctx.program.library(e.library).uri == "dart:js_interop"
            && e.name
                .is_some_and(|n| self.ctx.name(n) == "JSExportedDartFunctionToFunction")
        {
            self.m.use_sdk("js_util");
            let ty = self.ctx.fn_ty(fid).subst_prop(&subst);
            let ret = match &ty {
                Ty::Fn { ret, .. } => (**ret).clone(),
                other => other.clone(),
            };
            let call = if e.type_params.is_empty() {
                format!("js_util._jsFunctionToDart({})", recv.at(P_ASSIGN))
            } else {
                let t = self.rti(&ret);
                format!("js_util._jsFunctionToDart({t}, {})", recv.at(P_ASSIGN))
            };
            return Some((Js::prim(call), ret));
        }
        // `Function.toJS`/`toJSCaptureThis` from `dart:js_interop`: the CFE's
        // interop transformer replaces them with `dart:js_util`'s
        // `_functionToJS{N}`, N = positional parameters of the static type
        // (`_js_interop_checks/.../js_util_optimizer.dart:1003-1041`; in the DDC
        // `toJSCaptureThis` always through `_functionToJSCaptureThisN`).
        if self.ctx.program.library(e.library).uri == "dart:js_interop"
            && e.name
                .is_some_and(|n| self.ctx.name(n) == "FunctionToJSExportedDartFunction")
            && matches!(name, "toJS" | "toJSCaptureThis")
        {
            if let Ty::Fn { pos, opt, .. } = recv_ty {
                let n = pos.len() + opt.len();
                let ret = match self.ctx.fn_ty(fid) {
                    Ty::Fn { ret, .. } => (*ret).clone(),
                    _ => Ty::Dynamic,
                };
                let call = self.wrap_js_function(&recv.code, n, name == "toJSCaptureThis");
                return Some((call, ret));
            }
        }
        if let Some(js_name) = self.ctx.interop_extension_member(fid) {
            let ty = self.ctx.fn_ty(fid).subst_prop(&subst);
            let read = format!("{}{}", recv.at(P_PRIMARY), js::path_access(&js_name));
            return match f.kind {
                FunctionKind::ImplicitAccessor => {
                    let field = MemberKind::Field(f.variable?);
                    Some((self.js_null_check(Js::prim(read), &field, &ty), ty))
                }
                FunctionKind::Getter => {
                    let ret = match &ty {
                        Ty::Fn { ret, .. } => (**ret).clone(),
                        _ => Ty::Dynamic,
                    };
                    Some((
                        self.js_null_check(Js::prim(read), &MemberKind::Getter(fid), &ret),
                        ret,
                    ))
                }
                FunctionKind::Function => {
                    Some((self.js_method_tearoff(read, &MemberKind::Method(fid)), ty))
                }
                _ => None,
            };
        }
        let ext_name = self.extension_js_name(ext);
        let lib_var = self.lib_var(e.library);
        let ty = self.ctx.fn_ty(fid).subst_prop(&subst);
        let mut args = self.ext_type_args(ext, &subst);
        match f.kind {
            FunctionKind::Getter => {
                args.push(recv.code.clone());
                let ret = match &ty {
                    Ty::Fn { ret, .. } => (**ret).clone(),
                    _ => Ty::Dynamic,
                };
                Some((
                    Js::prim(format!(
                        "{lib_var}[{}]({})",
                        js::string_literal(&format!("{ext_name}|get#{name}")),
                        args.join(", ")
                    )),
                    ret,
                ))
            }
            FunctionKind::Function | FunctionKind::Operator => Some(self.extension_tearoff(
                recv,
                &format!(
                    "{lib_var}[{}]",
                    js::string_literal(&format!("{ext_name}|{name}"))
                ),
                args,
                fid,
                &subst,
            )),
            _ => None,
        }
    }

    /// Rtis of the extension's type parameters (in order), from the substitution.
    pub fn ext_type_args(
        &mut self,
        ext: dartforge_elements::model::ExtensionId,
        subst: &HashMap<u32, Ty>,
    ) -> Vec<String> {
        self.ctx.outline.extensions[ext.0 as usize]
            .type_params
            .iter()
            .map(|p| self.rti(subst.get(&p.0).unwrap_or(&Ty::Dynamic)))
            .collect()
    }

    pub fn extension_js_name(&self, ext: dartforge_elements::model::ExtensionId) -> String {
        let e = self.ctx.program.extension(ext);
        match e.name {
            Some(n) => self.name(n).to_string(),
            None => {
                // Index among the library's unnamed extensions.
                let mut idx = 0;
                for (i, x) in self.ctx.program.extensions.iter().enumerate() {
                    if x.library == e.library && x.name.is_none() {
                        if i == ext.0 as usize {
                            break;
                        }
                        idx += 1;
                    }
                }
                format!("_extension#{idx}")
            }
        }
    }

    /// The static field `v` of the extension `ext`, on its library object.
    pub(crate) fn extension_field_ref(
        &self,
        ext: dartforge_elements::model::ExtensionId,
        v: VariableId,
    ) -> String {
        let variable = self.ctx.program.variable(v);
        let library = self.lib_var(variable.library);
        match self.ctx.extension_slot(v) {
            Some(slot) => format!("{library}.{slot}"),
            None => {
                let key = format!(
                    "{}|{}",
                    self.extension_js_name(ext),
                    self.name(variable.name)
                );
                format!("{library}[{}]", js::string_literal(&key))
            }
        }
    }

    /// `recv.name = v` through the setter `fid` of extension `ext`: the
    /// `Ext|set#name` function, or the direct write of an interop `external`
    /// setter (`Ctx::interop_extension_member`).
    pub fn extension_set(
        &mut self,
        ext: dartforge_elements::model::ExtensionId,
        fid: dartforge_elements::model::FunctionElementId,
        subst: &HashMap<u32, Ty>,
        recv: &Js,
        v: &Js,
        vty: &Ty,
    ) -> Js {
        if let Some(js_name) = self.ctx.interop_extension_member(fid) {
            let v = self.assert_interop(v.clone(), vty);
            return Js::new(
                format!(
                    "{}{} = {}",
                    recv.at(P_PRIMARY),
                    js::path_access(&js_name),
                    v.at(P_ASSIGN)
                ),
                P_ASSIGN,
            );
        }
        let e = self.ctx.program.extension(ext);
        let lib_var = self.lib_var(e.library);
        let ext_name = self.extension_js_name(ext);
        let name = self
            .name(self.ctx.program.function(fid).name)
            .trim_end_matches("_=")
            .to_string();
        let mut args = self.ext_type_args(ext, subst);
        args.push(recv.code.clone());
        let result = self.temp();
        args.push(format!("{result} = {}", v.at(P_ASSIGN)));
        // A Dart assignment returns its RHS, even when the setter returns void.
        Js::new(
            format!(
                "({lib_var}[{}]({}), {result})",
                js::string_literal(&format!("{ext_name}|set#{name}")),
                args.join(", ")
            ),
            P_PRIMARY,
        )
    }

    /// Looks up an extension member applicable to the receiver type.
    pub fn find_extension_member(
        &self,
        recv_ty: &Ty,
        name: &str,
        setter: bool,
    ) -> Option<(
        dartforge_elements::model::ExtensionId,
        dartforge_elements::model::FunctionElementId,
        HashMap<u32, Ty>,
    )> {
        let key = if setter {
            format!("{name}_=")
        } else {
            name.to_string()
        };
        let sym = self.ctx.sym(&key)?;
        if let Some(ExtensionAccess(forced, site)) = self.forced_ext {
            let e = self.ctx.program.extension(forced);
            let fid = *e.instance_members.get(&sym)?;
            let data = &self.ctx.outline.extensions[forced.0 as usize];
            let unit = &self.ctx.bodies.units[self.unit.0 as usize];
            let args = unit.extension_arguments_at(site);
            if let Some(args) = args.filter(|a| a.len() == data.type_params.len()) {
                let subst = data
                    .type_params
                    .iter()
                    .zip(args.iter())
                    .map(|(p, a)| (p.0, self.ctx.ty_of(*a).subst_prop(&self.shared_params)))
                    .collect();
                return Some((forced, fid, subst));
            }
            if matches!(site, ExtensionSite::Lexical) && self.current_extension == Some(forced) {
                let subst = data
                    .type_params
                    .iter()
                    .map(|p| {
                        let param = self.ctx.ty_param_of(*p);
                        (
                            p.0,
                            Ty::Param {
                                id: p.0,
                                name: param.name,
                                nullable: false,
                            },
                        )
                    })
                    .collect();
                return Some((forced, fid, subst));
            }
            let on = self.ctx.ty_of(data.on);
            let mut subst = HashMap::default();
            let params: Vec<u32> = data.type_params.iter().map(|p| p.0).collect();
            self.match_type(&on, recv_ty, &params, &mut subst);
            return Some((forced, fid, subst));
        }
        let resolved;
        let bound = if matches!(recv_ty, Ty::Param { .. }) {
            resolved = self.ctx.resolve_param_bound(recv_ty);
            // A type variable bounded by `dynamic` is a dynamic receiver: no
            // extension applies.
            if resolved.is_dynamic() {
                return None;
            }
            &resolved
        } else {
            recv_ty
        };
        // A record's own field wins over an extension's getter or method, also through
        // the bound of a type variable.
        if !setter
            && let Ty::Record { pos, named, .. } = bound
            && (dartforge_frontend::ast::record_position(name).is_some_and(|i| i <= pos.len())
                || named.iter().any(|(n, _)| n == name))
        {
            return None;
        }
        let recv_nn = recv_ty;
        let mut best: Option<ScoredExtensionMatch> = None;
        for ext in self.ctx.visible_extensions(self.lib) {
            let e = self.ctx.program.extension(ext);
            let Some(&fid) = e.instance_members.get(&sym) else {
                continue;
            };
            let data = &self.ctx.outline.extensions[ext.0 as usize];
            let on = self.ctx.ty_of(data.on);
            let mut subst = HashMap::default();
            // Bind the extension's parameters by matching against the receiver.
            let params: Vec<u32> = data.type_params.iter().map(|p| p.0).collect();
            let ok = self.match_type(&on, recv_nn, &params, &mut subst);
            if !ok {
                continue;
            }
            let on_s = on.subst(&subst);
            if !self.ctx.fits_with_check(recv_nn, &on_s) && !recv_nn.is_dynamic() {
                continue;
            }
            // The inferred arguments must satisfy the bounds
            // (`extension<T extends num> on List<T>` does not apply to a
            // `List<Object>`).
            let within_bounds = data.type_params.iter().all(|&pid| {
                let p = self.ctx.ty_param_of(pid);
                // (A generic function type is not compared: the emitter's
                // subtyping does not rename its type parameters.)
                subst.get(&p.id).is_none_or(|a| {
                    a.is_dynamic()
                        || matches!(a, Ty::Fn { type_params, .. } if !type_params.is_empty())
                        || self.ctx.fits_with_check(a, &p.bound.subst(&subst))
                })
            });
            if !within_bounds {
                continue;
            }
            // Specificity (`_isMoreSpecific`,
            // `extension_member_resolver.dart:382-418`): when exactly one of
            // the two is from a platform library, the other wins; then the
            // more specific `on`, instantiated for the receiver and, on a tie,
            // to the bounds; then the current library.
            let score = if e.library == self.lib { 1 } else { 0 };
            let sdk = |x: dartforge_elements::model::ExtensionId| {
                self.ctx.libs[self.ctx.program.extension(x).library.0 as usize].is_sdk
            };
            let better = match &best {
                None => true,
                // The receiver is not known to be of the extension type.
                Some((bext, _, _, _))
                    if self.extends_extension_type(ext) != self.extends_extension_type(*bext) =>
                {
                    !self.extends_extension_type(ext)
                }
                Some((bext, _, _, _)) if sdk(ext) != sdk(*bext) => !sdk(ext),
                Some((bext, _, bsubst, bscore)) => {
                    let top = self.ctx.t_object_q();
                    let bon = self
                        .ctx
                        .ty_of(self.ctx.outline.extensions[bext.0 as usize].on)
                        .subst(bsubst)
                        .with_tops(&top);
                    let on_s = on_s.with_tops(&top);
                    let order = |a: &Ty, b: &Ty| {
                        let (ab, ba) = (
                            self.ctx.fits_with_check(a, b),
                            self.ctx.fits_with_check(b, a),
                        );
                        ab.cmp(&ba)
                    };
                    order(&on_s, &bon)
                        .then_with(|| {
                            order(
                                &self.extended_at_bounds(ext),
                                &self.extended_at_bounds(*bext),
                            )
                        })
                        .then_with(|| score.cmp(bscore))
                        .is_gt()
                }
            };
            if better {
                best = Some((ext, fid, subst, score));
            }
        }
        best.map(|(a, b, c, _)| (a, b, c))
    }

    /// The type that `ext` extends, instantiated to the bounds of its type
    /// parameters, with `Object?` for `dynamic`.
    fn extended_at_bounds(&self, ext: dartforge_elements::model::ExtensionId) -> Ty {
        let data = &self.ctx.outline.extensions[ext.0 as usize];
        let top = self.ctx.t_object_q();
        let params: Vec<_> = data
            .type_params
            .iter()
            .map(|&p| self.ctx.ty_param_of(p))
            .collect();
        let mut subst: HashMap<u32, Ty> = params.iter().map(|p| (p.id, top.clone())).collect();
        // A bound may mention the other parameters.
        for _ in &params {
            subst = params
                .iter()
                .map(|p| (p.id, p.bound.subst(&subst).with_tops(&top)))
                .collect();
        }
        self.ctx.ty_of(data.on).subst(&subst).with_tops(&top)
    }

    /// Matches `pattern` (with free parameters `params`) against `actual`, filling `subst`.
    pub fn match_type(
        &self,
        pattern: &Ty,
        actual: &Ty,
        params: &[u32],
        subst: &mut HashMap<u32, Ty>,
    ) -> bool {
        match pattern {
            Ty::Param { id, .. } if params.contains(id) => {
                // `dynamic`/`void` against `T?` constrain `T` to `Object`.
                let object;
                let actual = if pattern.is_nullable() && matches!(actual, Ty::Dynamic | Ty::Void) {
                    object = self.ctx.t_object();
                    &object
                } else {
                    actual
                };
                if matches!(actual, Ty::Dynamic)
                    || matches!(actual, Ty::Never) && !self.match_never.get()
                {
                    return true;
                }
                if let Some(prev) = subst.get(id) {
                    let l = self.ctx.lub(prev, actual);
                    subst.insert(*id, l);
                } else {
                    subst.insert(*id, actual.non_null_if(pattern.is_nullable()));
                }
                true
            }
            Ty::Iface { class, args, .. } => {
                let actual_r = self.ctx.resolve_param_bound(actual);
                // Every function type is a subtype of `Function` (the
                // `dart:js_interop` extension `on Function` applies to `f.toJS`).
                if Some(*class) == self.ctx.function_
                    && matches!(actual_r.non_null(), Ty::Fn { .. })
                {
                    return true;
                }
                let Some(sup) = self.ctx.as_super(&actual_r.non_null(), *class) else {
                    return matches!(actual, Ty::Dynamic | Ty::Never | Ty::Null);
                };
                for (p, a) in args.iter().zip(sup.args().iter()) {
                    self.match_type(p, a, params, subst);
                }
                true
            }
            Ty::Fn {
                ret,
                pos,
                opt,
                named,
                ..
            } => {
                if let Ty::Fn {
                    ret: r2,
                    pos: p2,
                    opt: o2,
                    named: n2,
                    ..
                } = actual
                {
                    self.match_type(ret, r2, params, subst);
                    for (a, b) in pos.iter().chain(opt.iter()).zip(p2.iter().chain(o2.iter())) {
                        self.match_type(a, b, params, subst);
                    }
                    for (n, t, _) in named {
                        if let Some((_, t2, _)) = n2.iter().find(|(m, _, _)| m == n) {
                            self.match_type(t, t2, params, subst);
                        }
                    }
                }
                true
            }
            Ty::FutureOr { arg, .. } => {
                if let Ty::FutureOr { arg: a2, .. } = actual {
                    return self.match_type(arg, a2, params, subst);
                }
                if let Some(ft) = self
                    .ctx
                    .future_
                    .and_then(|f| self.ctx.as_super(&actual.non_null(), f))
                {
                    return self.match_type(
                        arg,
                        ft.args().first().unwrap_or(&Ty::Dynamic),
                        params,
                        subst,
                    );
                }
                self.match_type(arg, actual, params, subst)
            }
            Ty::Record { pos, named, .. } => {
                if let Ty::Record {
                    pos: p2, named: n2, ..
                } = actual
                {
                    for (a, b) in pos.iter().zip(p2.iter()) {
                        self.match_type(a, b, params, subst);
                    }
                    for (n, t) in named {
                        if let Some((_, t2)) = n2.iter().find(|(m, _)| m == n) {
                            self.match_type(t, t2, params, subst);
                        }
                    }
                }
                true
            }
            _ => true,
        }
    }

    // -----------------------------------------------------------------------
    // Selectors (with null-shorting)
    // -----------------------------------------------------------------------

    /// Emits a selector (`a.b`, `a[i]`, `f(x)`), returning the text without
    /// the `?.` guards, the type, and the accumulated guards.
    /// A link of a null-shorting chain: a property, index, call, or `!`.
    pub fn is_selector(&self, e: ExprId) -> bool {
        matches!(
            self.expr(e).kind,
            ExprKind::Property { .. }
                | ExprKind::Index { .. }
                | ExprKind::Call { .. }
                | ExprKind::Unary {
                    op: UnaryOp::NullAssert,
                    ..
                }
        )
    }

    pub fn emit_selector(&mut self, e: ExprId, expected: Option<&Ty>) -> (Js, Ty, Vec<Guard>) {
        let (js, ty, guards) = self.emit_selector_value(e, expected);
        (self.check_promoted_read(e, js), ty, guards)
    }

    fn emit_selector_value(&mut self, e: ExprId, expected: Option<&Ty>) -> (Js, Ty, Vec<Guard>) {
        let expr = self.expr(e);
        if let Some(ty) = self.typed_loop_raw.get(&e).cloned() {
            match &expr.kind {
                ExprKind::Property { target, .. } => {
                    let (recv, _) = self.emit_expr(*target, None);
                    return (Js::prim(format!("{}.length", recv.code)), ty, vec![]);
                }
                ExprKind::Index { target, index, .. } => {
                    let (recv, _) = self.emit_expr(*target, None);
                    let (idx, _) = self.emit_expr(*index, None);
                    return (Js::prim(format!("{}[{}]", recv.code, idx.code)), ty, vec![]);
                }
                _ => unreachable!("typed loop proof contains only selectors"),
            }
        }
        // `a?.b!`: the null check belongs to the null-shorting chain
        // (`a == null ? null : nullCheck(a.b)`).
        if let ExprKind::Unary {
            op: UnaryOp::NullAssert,
            operand,
        } = &expr.kind
        {
            let operand = *operand;
            // The context instantiates a tear-off inside the operand and converts nothing
            // else of it.
            let context = expected
                .filter(|_| self.instantiates_inside(operand))
                .map(|t| t.with_nullable(true));
            let (v, vty, guards) = if self.is_selector(operand) {
                // Another `!` passes the context on.
                let (v, vty, guards) = self.emit_selector(operand, context.as_ref());
                let (v, vty) = self.instantiated_tear_off(operand, v, vty);
                (v, vty, guards)
            } else {
                if context.is_some() {
                    self.uncoerced.insert(operand);
                }
                let (v, vty) = self.emit_expr(operand, context.as_ref());
                (v, vty, vec![])
            };
            if !self.may_be_null(operand, &vty) {
                return (v, vty, guards);
            }
            return (
                Js::prim(format!("dart.nullCheck({})", v.code)),
                vty.non_null(),
                guards,
            );
        }
        match &expr.kind {
            ExprKind::Property {
                target,
                name,
                null_aware,
            } => {
                let hold = self.held_access.take().filter(|(access, _)| *access == e);
                let n = self.name(name.sym).to_string();
                if let Some((owner, member)) = self.ext_type_member(e) {
                    let (tjs, _, mut guards) = self.emit_target(*target);
                    let recv = if *null_aware {
                        let t = self.temp();
                        guards.push(Guard {
                            temp: t.clone(),
                            init: tjs.code,
                        });
                        Js::prim(t)
                    } else {
                        tjs
                    };
                    let (js, ty) = self.ext_type_read(&recv, Some(*target), owner, member);
                    let ty = if *null_aware {
                        ty.with_nullable(true)
                    } else {
                        ty
                    };
                    return (js, ty, guards);
                }
                // Static cases: prefix, class, enum.
                if let Some(r) = self.try_static_property(*target, &n) {
                    return (r.0, r.1, vec![]);
                }
                if let ExprKind::Super = self.expr(*target).kind {
                    let sup_ty = self.super_ty_for(&n, false, Some(e));
                    let m = self.ctx.lookup_member(&sup_ty, &n, false, self.lib);
                    let ty = m
                        .as_ref()
                        .map(|m| self.ctx.member_ty(m))
                        .unwrap_or(Ty::Dynamic);
                    let access = self.member_access(&sup_ty, &n, false);
                    if self.super_field_storage(&n) {
                        return (Js::prim(format!("this{access}")), ty, vec![]);
                    }
                    // `super.m` of a method: the tear-off bound to `this` with
                    // the superclass's function.
                    if matches!(m.as_ref().map(|m| &m.kind), Some(MemberKind::Method(_))) {
                        return (
                            Js::prim(format!(
                                "dart.bind(this, {}, {}, null, {})",
                                access_key(&access),
                                self.super_read(&access),
                                self.super_read(".constructor")
                            )),
                            ty,
                            vec![],
                        );
                    }
                    return (Js::prim(self.super_read(&access)), ty, vec![]);
                }
                let (tjs, tty, mut guards) = self.emit_target(*target);
                let (recv, recv_ty) = if *null_aware {
                    let t = self.temp();
                    guards.push(Guard {
                        temp: t.clone(),
                        init: tjs.code,
                    });
                    (Js::prim(t), tty.non_null())
                } else if let Some((_, call)) = hold {
                    let t = self.temp();
                    let held = format!("{t} = {}", tjs.at(P_ASSIGN));
                    self.before_read = Some((call, vec![held]));
                    (Js::prim(t), tty)
                } else {
                    (tjs, tty)
                };
                self.choose_extension(Some(e), &n);
                // A proven array or a list of the browser (`crate::proven_array`): the
                // native length.
                if matches!(n.as_str(), "length" | "isEmpty" | "isNotEmpty")
                    && self.forced_ext.is_none()
                    && let Some((js, ty)) =
                        self.native_length_get(&recv, &self.array_view(*target, &recv_ty), &n)
                {
                    let ty = if *null_aware {
                        ty.with_nullable(true)
                    } else {
                        ty
                    };
                    return (js, ty, guards);
                }
                let member = self.access_member(Some(e), &recv_ty, &n, false);
                let (js, ty) = self.emit_member_get(&recv, &recv_ty, &n, member);
                let js = self.contravariant_read_check(
                    js,
                    Some(e),
                    Some(*target),
                    &recv_ty,
                    &n,
                    &ty,
                    true,
                );
                let ty = if *null_aware {
                    ty.with_nullable(true)
                } else {
                    ty
                };
                (js, ty, guards)
            }
            ExprKind::Index {
                target,
                index,
                null_aware,
            } => {
                let (tjs, tty, mut guards) = self.emit_target(*target);
                let tty = self.operator_target_ty(e, *target, tty, "[]");
                let (recv, recv_ty) = if *null_aware {
                    let t = self.temp();
                    guards.push(Guard {
                        temp: t.clone(),
                        init: tjs.code,
                    });
                    (Js::prim(t), tty.non_null())
                } else {
                    (tjs, tty)
                };
                if let Some((owner, MemberRef::Function(f))) = self.ext_type_member(e) {
                    let ctx_i = self.ext_type_param(Some(*target), owner, f, 0);
                    let (ijs, _) = self.emit_expr(*index, ctx_i.as_ref());
                    let (js, ty) = self.ext_type_operator(&recv, Some(*target), owner, f, &[ijs]);
                    let ty = if *null_aware {
                        ty.with_nullable(true)
                    } else {
                        ty
                    };
                    return (js, ty, guards);
                }
                self.choose_extension(Some(e), "[]");
                let ijs = self.emit_index_operand(*index, &recv_ty, "[]");
                // A proven array (`crate::proven_array`): the native element
                // read, with the same bounds rules.
                let recv_ty = if self.forced_ext.is_none() {
                    self.array_view(*target, &recv_ty)
                } else {
                    recv_ty
                };
                let (js, ty) = self.emit_index_read(&recv, &recv_ty, &ijs, e, *target);
                let ty = if *null_aware {
                    ty.with_nullable(true)
                } else {
                    ty
                };
                (js, ty, guards)
            }
            ExprKind::Call { target, arguments } => {
                if let Some((fid, live)) = self
                    .ctx
                    .filter
                    .and_then(|filter| filter.weak_reference(self.unit, e))
                {
                    if !live {
                        return (Js::prim("null"), Ty::Null, vec![]);
                    }
                    let function = self.ctx.program.function(fid);
                    let name = self.name(function.name).to_string();
                    let (js, ty) = if matches!(
                        function.kind,
                        FunctionKind::Constructor | FunctionKind::SyntheticConstructor
                    ) {
                        let class = function.class.expect("normalized constructor has a class");
                        let constructor_name = if name.is_empty() { "new" } else { &name };
                        let Some(value) = self.ctor_tearoff(class, vec![], constructor_name) else {
                            self.language_error(
                                self.expr(e).span,
                                "The weak constructor tear-off could not be emitted.".into(),
                            );
                            return (Js::prim("null"), Ty::Dynamic, vec![]);
                        };
                        value
                    } else if let Some(class) = function.class {
                        self.emit_static_get(class, &name, MemberKind::Method(fid))
                    } else if let Some(extension) = function.extension {
                        let ext = self.extension_js_name(extension);
                        let library = self.lib_var(function.library);
                        let reference = format!(
                            "{library}[{}]",
                            js::string_literal(&format!("{ext}|{name}"))
                        );
                        let ty = self.ctx.fn_ty(fid);
                        (self.tearoff_static(&reference, &ty), ty)
                    } else {
                        self.emit_element_get(Element::Function(fid), &name)
                    };
                    return (js, ty, vec![]);
                }
                let (js, ty, guards) = self.emit_call(e, *target, arguments, expected);
                let js = self.called_object_check(js, e, *target, &ty);
                (js, ty, guards)
            }
            _ => {
                let (js, ty) = self.emit_expr(e, expected);
                (js, ty, vec![])
            }
        }
    }

    /// The type of `super`: the superclass, or the first of the types after the `on` of
    /// a mixin (`Object` without either). The interfaces of a mixin give it nothing.
    pub fn super_ty(&self) -> Ty {
        self.class
            .and_then(|c| {
                match self.ctx.program.class(c).kind {
                    ClassKind::Mixin => self.on_types(c),
                    _ => self.ctx.direct_supers(&self.ctx.this_ty(c)),
                }
                .into_iter()
                .next()
            })
            .filter(|t| matches!(t, Ty::Iface { .. }))
            .or_else(|| self.ctx.object.map(Ty::iface))
            .unwrap_or(Ty::Dynamic)
    }

    /// The types after the `on` of the mixin `c`, as it sees them: the last of its
    /// direct supertypes.
    fn on_types(&self, c: ClassId) -> Vec<Ty> {
        let mut supers = self.ctx.direct_supers(&self.ctx.this_ty(c));
        supers.split_off(supers.len() - self.ctx.outline.classes[c.0 as usize].on.len())
    }

    /// Of the types after the `on` of the mixin `c`, the one whose member `name` fits all
    /// the others: a class that has them all implements that one (`combine` of the common
    /// inference). `B` in `on A, B` with `A.f(int x)` and `B.f(Object? x)`.
    fn on_type_for(&self, c: ClassId, name: &str, setter: bool) -> Option<Ty> {
        let mut found: Vec<(Ty, Ty)> = (self.on_types(c).into_iter())
            .filter_map(|t| {
                let m = self.ctx.lookup_member(&t, name, setter, self.lib)?;
                let member = self.ctx.member_ty(&m);
                Some((t, member))
            })
            .collect();
        let fits = |(_, a): &(Ty, Ty), (_, b): &(Ty, Ty)| match setter {
            true => self.ctx.proves_subtype(b, a),
            false => {
                let (a, b) = Ty::with_same_params(a, b);
                self.ctx.proves_subtype(&a, &b)
            }
        };
        let best = match found.as_slice() {
            [] => return None,
            [_] => 0,
            all => (all.iter())
                .position(|a| all.iter().all(|b| fits(a, b)))
                .unwrap_or(0),
        };
        Some(found.swap_remove(best).0)
    }

    /// The type of `super` for the member `name` of the access `e`: that of the class whose
    /// member the common resolution found, where the emitter's own lookup in the supertypes
    /// finds another one, such as the member of the superclass's superclass that a mixin of
    /// the superclass replaces.
    pub fn super_ty_for(&self, name: &str, setter: bool, e: Option<ExprId>) -> Ty {
        let found = self.super_ty_by_name(name, setter);
        let Some((c, owner)) = self
            .class
            .zip(e.and_then(|e| self.super_owner(e, name, setter)))
        else {
            return found;
        };
        match self.lookup_member_here(&found, name, setter) {
            Some(m) if m.class != owner => {
                (self.ctx.as_super(&self.ctx.this_ty(c), owner)).unwrap_or(found)
            }
            _ => found,
        }
    }

    /// The class of the member with a body, or the field, that `super.name` at `e` is for
    /// the common resolution.
    fn super_owner(&self, e: ExprId, name: &str, setter: bool) -> Option<ClassId> {
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize)?;
        // A compound target has the setter, and its getter apart.
        [self.common_resolution(e), unit.compound_getters.get(&e)]
            .into_iter()
            .flatten()
            .find_map(|r| match *r {
                Resolved::Member {
                    class,
                    member,
                    via_super: true,
                } => match self.declares(class, member, name, setter)? {
                    MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f)
                        if self.ctx.program.function(f).abstract_ =>
                    {
                        None
                    }
                    _ => Some(class),
                },
                _ => None,
            })
    }

    /// The type of `super` for the member `name`: the last mixin applied to the
    /// class that has it (`extends B with M`), since a mixin covers the
    /// superclass, or else the superclass. The key of the access comes from this
    /// type: a mixin outside a native interface has only the plain name.
    fn super_ty_by_name(&self, name: &str, setter: bool) -> Ty {
        let base = self.super_ty();
        let Some(c) = self.class else { return base };
        let this = self.ctx.this_ty(c);
        for mx in self.ctx.applied_mixins(c).into_iter().rev() {
            // A private name of another library is another member.
            let visible = !name.starts_with('_') || self.ctx.program.class(mx).library == self.lib;
            let concrete = match self.ctx.declared_member(mx, name, setter) {
                Some(MemberKind::Method(f) | MemberKind::Getter(f) | MemberKind::Setter(f)) => {
                    !self.ctx.program.function(f).abstract_
                }
                Some(MemberKind::Field(_)) => true,
                None => false,
            };
            if visible
                && concrete
                && let Some(t) = self.ctx.as_super(&this, mx)
            {
                return t;
            }
        }
        if self.ctx.program.class(c).kind == ClassKind::Mixin {
            return self.on_type_for(c, name, setter).unwrap_or(base);
        }
        if self
            .ctx
            .lookup_member(&base, name, setter, self.lib)
            .is_some()
        {
            return base;
        }
        // An abstract declaration of a mixin: `noSuchMethod` answers it.
        let mixins = self.ctx.mixins_of(c);
        let supers = self.ctx.direct_supers(&this);
        for t in supers.iter().rev() {
            if t.class().is_some_and(|k| mixins.contains(&k))
                && self.ctx.lookup_member(t, name, setter, self.lib).is_some()
            {
                return t.clone();
            }
        }
        base
    }

    /// The type that has the `operator` (`[]`, `[]=` or a unary one) applied to
    /// `target`, of type `ty`: on `super`, that of [`Self::super_ty_for`].
    fn operator_target_ty(&self, e: ExprId, target: ExprId, ty: Ty, operator: &str) -> Ty {
        if matches!(self.expr(target).kind, ExprKind::Super) {
            self.super_ty_for(operator, false, Some(e))
        } else {
            ty
        }
    }

    /// The member `super.name` is a field stored directly on the instance
    /// ([`crate::field_holders::super_field`]), without accessors on the prototype:
    /// a private field, or a public one nobody overrides in the production profile
    /// (`own_sdk::non_virtual_field`). Then `super.name` is `this.name`.
    pub fn super_field_storage(&self, name: &str) -> bool {
        let field = self.class.zip(self.ctx.sym(name));
        let Some((owner, vid)) =
            field.and_then(|(c, name)| crate::field_holders::super_field(self.ctx, c, name))
        else {
            return false;
        };
        // A plain property, `late` or not ([`crate::module::field_form`]).
        matches!(
            crate::module::field_form(self.ctx, owner, vid),
            crate::module::FieldForm::Plain | crate::module::FieldForm::PlainLate { .. }
        )
    }

    /// `recv[key](v)` instead of `recv.name = v` when the written member is a
    /// covariant private field stored without a setter of its own and the
    /// receiver is not `this`: the class's checked setter
    /// ([`crate::module::checked_setter_key`]) checks the value, as
    /// `dart2js -O2` does.
    pub fn checked_field_write(
        &self,
        recv_expr: Option<ExprId>,
        recv: &Js,
        recv_ty: &Ty,
        name: &str,
        v: &Js,
    ) -> Option<Js> {
        if self.own_receiver(recv_expr) || recv_ty.is_dynamic() {
            return None;
        }
        // A receiver whose runtime type is its static type: the value's
        // static type already fits the field.
        if let Some(r) = recv_expr
            && let ExprKind::Identifier(id) = &self.expr(r).kind
            && self.lookup_local(id.sym).is_some_and(|l| l.exact)
        {
            return None;
        }
        let key = self.checked_setter(recv_ty, name)?;
        Some(Js::prim(format!(
            "{}[{key}]({})",
            recv.at(P_PRIMARY),
            v.code
        )))
    }

    /// Whether the receiver node `recv` is the `this` (or `super`) of the
    /// class whose body is being written: its type arguments are the
    /// object's own, so a value of the member's static type has the member's
    /// type at run time. Decided on the syntax tree, never on the emitted
    /// text: an inlined getter that returns `this` (`Box<Object?> get self =>
    /// this;`, JS309) or a cast (`(this as Box<Object?>)`) also emits
    /// `this`, seen through wider type arguments. Inside an extension `this`
    /// is the extension's receiver (`$this`), seen through the `on` type
    /// (FE116). No receiver node (a receiver the emitter made) is not `this`.
    pub(crate) fn own_receiver(&self, recv: Option<ExprId>) -> bool {
        self.extension_this.is_none()
            && recv.is_some_and(|r| matches!(self.expr(r).kind, ExprKind::This | ExprKind::Super))
    }

    /// The key of the checked setter of the field `name` of `recv_ty`, when it has
    /// one ([`crate::module::checked_setter_key`]).
    pub(crate) fn checked_setter(&self, recv_ty: &Ty, name: &str) -> Option<String> {
        let m = self.ctx.lookup_member(recv_ty, name, true, self.lib)?;
        // The field itself, or its implicit setter.
        let vid = match m.kind {
            MemberKind::Field(vid) => vid,
            MemberKind::Setter(f) => self.ctx.program.function(f).variable?,
            _ => return None,
        };
        crate::module::checked_setter_key(self.ctx, self.m, m.class, vid)
    }

    /// `e` creates an object with a generative constructor (`C<T>(..)`,
    /// `new C<T>(..)`, not `const`, not a factory): its runtime type is its
    /// static type.
    pub fn generative_construction(&self, e: ExprId) -> bool {
        let target = match &self.expr(e).kind {
            ExprKind::Call { target, .. } => *target,
            ExprKind::InstanceCreation { keyword, .. }
                if !matches!(keyword, Some(ast::CreationKeyword::Const)) =>
            {
                e
            }
            _ => return false,
        };
        let Some(Resolved::Constructor(fid)) = self
            .common_resolution(e)
            .or_else(|| self.common_resolution(target))
        else {
            return false;
        };
        let f = self.ctx.program.function(*fid);
        // An extension type's constructor gives its representation object,
        // whose runtime type is not the extension type's.
        !f.factory
            && !f.external
            && f.class.is_some_and(|c| {
                self.ctx.program.class(c).kind
                    != dartforge_elements::model::ClassKind::ExtensionType
            })
    }

    /// The DDC's covariance check of a member read through a receiver other
    /// than the `this` of a class (a field, a getter, a method's tear-off, and
    /// without `read` the result of the method that `e` calls) whose declared type
    /// uses a type parameter of its class in a contravariant position: the value
    /// may not have the static type (`C<Object> c = C<String>(); c.f` with `void
    /// Function(T) f`), so it is cast to it. `recv_expr` is `None` for the implicit
    /// `this`. The `this` of an extension or of an extension type, written or not,
    /// is one more such receiver. `result` is the type through `recv_ty`, which for
    /// an extension type is the representation and not what the type shows.
    #[allow(clippy::too_many_arguments)]
    pub fn contravariant_read_check(
        &self,
        js: Js,
        e: Option<ExprId>,
        recv_expr: Option<ExprId>,
        recv_ty: &Ty,
        name: &str,
        result: &Ty,
        read: bool,
    ) -> Js {
        let recv_expr = match recv_expr.map(|r| &self.expr(r).kind) {
            Some(ExprKind::Super) => return js,
            None | Some(ExprKind::This) if self.extension_this.is_none() => return js,
            Some(ExprKind::This) => None,
            _ => recv_expr,
        };
        let nominal = self.extension_receiver_type(recv_expr);
        // What an extension type shows of its object (`Base<num>`), and not the type in the
        // representation (`Base<int>`), from which the emission goes on.
        if self.checks.downcasts
            && nominal.is_none()
            && let Some(object) = recv_expr
            && let Some((seen, shown)) = self.shown_by_static_type(object, recv_ty, name, e, read)
        {
            return self.seen_value_check(js, e, None, &seen, name, &shown, read);
        }
        self.seen_value_check(js, e, nominal, recv_ty, name, result, read)
    }

    /// The static type of the receiver `object`, where the emission has another one,
    /// `recv_ty`, for it, and the type of the member `name` through the static one.
    fn shown_by_static_type(
        &self,
        object: ExprId,
        recv_ty: &Ty,
        name: &str,
        e: Option<ExprId>,
        read: bool,
    ) -> Option<(Ty, Ty)> {
        // As in [`Self::seen_value_check`].
        if let Ty::Iface { class, .. } = recv_ty
            && self.ctx.libs[self.ctx.lib_of_class(*class).0 as usize].is_sdk
        {
            return None;
        }
        if self.ctx.is_write_target(self.unit, object) {
            return None;
        }
        let seen = self.common_type(object)?.non_null();
        if seen.args().is_empty() || seen == recv_ty.non_null() {
            return None;
        }
        let member = self.ctx.lookup_member(&seen, name, false, self.lib)?;
        if !self.contravariant_member(&member, read) {
            return None;
        }
        let shown = self.shown_result(&member, e, read)?;
        Some((seen, shown))
    }

    /// [`Self::contravariant_read_check`] of `js`, a value that the member `name` of
    /// an object gave, whatever gives the object: it is seen by the type `recv_ty`, or
    /// by the extension type `nominal`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn seen_value_check(
        &self,
        js: Js,
        e: Option<ExprId>,
        nominal: Option<Ty>,
        recv_ty: &Ty,
        name: &str,
        result: &Ty,
        read: bool,
    ) -> Js {
        if !self.checks.downcasts {
            return js;
        }
        // Most receivers are of a class of the SDK, which has no such member
        // ([`Self::contravariant_member`]).
        if nominal.is_none()
            && let Ty::Iface { class, .. } = recv_ty
            && self.ctx.libs[self.ctx.lib_of_class(*class).0 as usize].is_sdk
        {
            return js;
        }
        let shown = nominal.map_or_else(Vec::new, |t| self.shown_members(t, name));
        let (member, shown) = if shown.is_empty() {
            if crate::own_sdk::is_top(self.ctx, result) {
                return js;
            }
            let found = self.ctx.lookup_member(recv_ty, name, false, self.lib);
            (found.filter(|m| self.contravariant_member(m, read)), None)
        } else {
            let found = (shown.into_iter()).find(|m| self.contravariant_member(m, read));
            let ty = found.as_ref().and_then(|m| self.shown_result(m, e, read));
            (found, ty)
        };
        let result = shown.as_ref().unwrap_or(result);
        if member.is_none() || crate::own_sdk::is_top(self.ctx, result) {
            return js;
        }
        Js::prim(format!("{}[_as]({})", self.rti(result), js.code))
    }

    /// [`Self::contravariant_read_check`] of `js`, what the call `e` of an object,
    /// given by `target`, returns: it runs the method `call` of its class, whatever
    /// expression gives the object. That of an extension type itself, or of an
    /// extension, is a static function.
    fn called_object_check(&self, js: Js, e: ExprId, target: ExprId, result: &Ty) -> Js {
        let Some(object) = self.common_type(target) else {
            return js;
        };
        if !matches!(object, Ty::Iface { .. } | Ty::Param { .. })
            || self.ext_type_implicit_call(target).is_some()
            || self.implicit_call_extension(e, target).is_some()
            || self.goes_through_getters(e)
        {
            return js;
        }
        let object = self.receiver_ty(target, object);
        // `result` may come from the representation of an extension type.
        let member = self.ctx.lookup_member(&object, "call", false, self.lib);
        let shown = member.and_then(|m| self.shown_result(&m, Some(e), false));
        let result = shown.as_ref().unwrap_or(result);
        self.contravariant_read_check(js, Some(e), Some(target), &object, "call", result, false)
    }

    /// [`Self::contravariant_read_check`] of `js`, what the operator `name` of the
    /// expression `e` gives, with `left`, of type `ty`, as its receiver. The operator
    /// of an extension or of an extension type itself is a static function.
    fn operator_check(
        &self,
        js: Js,
        e: ExprId,
        left: ExprId,
        ty: &Ty,
        name: &str,
        result: &Ty,
    ) -> Js {
        if self.operator_extension(e).is_some() || self.ext_type_member(e).is_some() {
            return js;
        }
        self.contravariant_read_check(js, Some(e), Some(left), ty, name, result, false)
    }

    /// The same of the operator of the compound assignment, `++` or `--` `e`, whose
    /// receiver is the value read, of type `ty`.
    fn compound_operator_check(&self, js: Js, e: ExprId, ty: &Ty, name: &str, result: &Ty) -> Js {
        if self.operator_extension(e).is_some() || self.ext_type_member(e).is_some() {
            return js;
        }
        let nominal = self.compound_receiver_type(e);
        // The value read, of a class: what an extension type shows of its object
        // (`Counter<num>`), and not the type in the representation (`Counter<int>`).
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize);
        let read = (unit.filter(|_| nominal.is_none()))
            .and_then(|u| self.common_ty_in_scope(*u.compound_receivers.get(&e)?));
        if let Some(read @ Ty::Iface { .. }) = read
            && let Some(member) = self.ctx.lookup_member(&read, name, false, self.lib)
            && let Ty::Fn { ret, .. } = self.ctx.member_ty(&member)
        {
            return self.seen_value_check(js, None, None, &read, name, &ret, false);
        }
        self.seen_value_check(js, None, nominal, ty, name, result, false)
    }

    /// [`Self::emit_index_get`] of the index expression, or compound target, `e` over
    /// `target`, with the check of the value that the `[]` of a class gives.
    fn emit_index_read(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        idx: &Js,
        e: ExprId,
        target: ExprId,
    ) -> (Js, Ty) {
        let by_extension = self.forced_ext.is_some();
        let (js, ty) = self.emit_index_get(recv, recv_ty, idx, Some(e));
        if by_extension {
            return (js, ty);
        }
        let js = self.contravariant_read_check(js, None, Some(target), recv_ty, "[]", &ty, false);
        (js, ty)
    }

    /// The member `name` of `recv`, an object of type `recv_ty` given by the
    /// expression `object` or by the `this` of an extension (`None`), that a compound
    /// assignment reads.
    fn emit_compound_read(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        name: &str,
        object: Option<ExprId>,
    ) -> (Js, Ty) {
        let by_extension = self.forced_ext.is_some();
        let (js, ty) = self.emit_member_get(recv, recv_ty, name, None);
        if by_extension {
            return (js, ty);
        }
        let js = self.contravariant_read_check(js, None, object, recv_ty, name, &ty, true);
        (js, ty)
    }

    /// The type of `m`, or without `read` of what the method `m` returns, uses a type
    /// parameter of its class, of the program, in a contravariant position.
    pub(crate) fn contravariant_member(&self, m: &Member, read: bool) -> bool {
        if self.ctx.libs[self.ctx.lib_of_class(m.class).0 as usize].is_sdk {
            return false;
        }
        let declared = match m.kind {
            // The tear-off of a method has the method's whole type.
            MemberKind::Method(fid) if read => self.ctx.fn_ty(fid),
            // The call of a getter's or a field's value: the value was checked.
            MemberKind::Getter(_) | MemberKind::Field(_) if !read => return false,
            MemberKind::Method(fid) | MemberKind::Getter(fid) => match self.ctx.fn_ty(fid) {
                Ty::Fn { ret, .. } => *ret,
                t => t,
            },
            MemberKind::Field(vid) => self.ctx.var_ty(vid),
            MemberKind::Setter(_) => return false,
        };
        let ids: rustc_hash::FxHashSet<u32> = self.ctx.covariant_param_ids(m.class);
        crate::own_sdk::occurs_covariantly(&declared, &ids, false)
    }

    /// The static type of `e`, which reads the member `m` that an extension type
    /// shows or calls it, before the implicit instantiation of a generic function. The
    /// target of a compound assignment has no type of its own in the inference.
    fn shown_result(&self, m: &Member, e: Option<ExprId>, read: bool) -> Option<Ty> {
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize)?;
        if let Some(e) = e
            && !self.ctx.is_write_target(self.unit, e)
            && unit.tearoff_instantiation(e).is_none()
            && let Some(ty) = self.common_type(e)
        {
            return Some(ty);
        }
        match self.ctx.member_ty(m) {
            ty if read => Some(ty),
            Ty::Fn {
                type_params, ret, ..
            } if type_params.is_empty() => Some(*ret),
            Ty::Fn {
                type_params, ret, ..
            } => {
                let ExprKind::Call { arguments, .. } = &self.expr(e?).kind else {
                    return None;
                };
                let args = self.common_instantiation(arguments, type_params.len())?;
                let ids = type_params.iter().map(|p| p.id);
                Some(ret.subst(&ids.zip(args).collect()))
            }
            _ => None,
        }
    }

    /// The prototype of the superclass, in the body of a constructor: that is a
    /// function outside the class, without `super`. A mixin has no such body.
    fn super_prototype(&self) -> Option<String> {
        let c = self.class.filter(|_| self.explicit_super)?;
        Some(format!(
            "Object.getPrototypeOf({}.prototype)",
            self.class_ref(c)
        ))
    }

    /// `super{access}` read with `this` as the receiver.
    pub fn super_read(&self, access: &str) -> String {
        match self.super_prototype() {
            Some(prototype) => format!(
                "dart.global.Reflect.get({prototype}, {}, this)",
                access_key(access)
            ),
            None => self.m.super_uses.read(access),
        }
    }

    /// The call of the method `super{access}`.
    pub fn super_call(&self, access: &str, arguments: &[String]) -> String {
        match self.super_prototype() {
            Some(prototype) => {
                let arguments: String = arguments.iter().map(|a| format!(", {a}")).collect();
                format!("{prototype}{access}.call(this{arguments})")
            }
            None => self.m.super_uses.call(access, arguments),
        }
    }

    /// The call of an operator, the method `access` of `receiver`.
    fn operator_call(&self, receiver: &str, access: &str, arguments: &[String]) -> String {
        if receiver == "super" {
            self.super_call(access, arguments)
        } else {
            format!("{receiver}{access}({})", arguments.join(", "))
        }
    }

    /// `super{access} = {value}`, whose value is `value`.
    fn super_write(&mut self, access: &str, value: &Js) -> Js {
        let value = value.at(P_ASSIGN);
        let code = match self.super_prototype() {
            Some(prototype) => {
                let t = self.temp();
                format!(
                    "({t} = {value}, dart.global.Reflect.set({prototype}, {}, {t}, this), {t})",
                    access_key(access)
                )
            }
            None => self.m.super_uses.write(access, &value),
        };
        Js::new(code, P_ASSIGN)
    }

    /// The extension and the `x` of an explicit application `Ext(x)` or
    /// `prefix.Ext(x)` (the ngdart template writes
    /// `import18.FunctionToJSExportedDartFunction(h).toJS`).
    pub(crate) fn explicit_extension(
        &self,
        e: ExprId,
    ) -> Option<(dartforge_elements::model::ExtensionId, ExprId)> {
        let ExprKind::Call { target, arguments } = &self.expr(e).kind else {
            return None;
        };
        let ext = self.extension_name(*target)?;
        Some((ext, arguments.args.first()?.value))
    }

    /// The class, extension or alias that `e` names: `Name` or `prefix.Name`.
    pub(crate) fn type_name(&self, e: ExprId) -> Option<Element> {
        let element = match &self.expr(e).kind {
            ExprKind::Identifier(id) => match self.ident_target(id.sym, e) {
                IdentTarget::Element(element) => element,
                _ => return None,
            },
            ExprKind::Property {
                target: prefix,
                name,
                null_aware: false,
            } => {
                let ExprKind::Identifier(id) = &self.expr(*prefix).kind else {
                    return None;
                };
                let IdentTarget::Prefix(p) = self.ident_target(id.sym, *prefix) else {
                    return None;
                };
                let program = self.ctx.program;
                program
                    .lookup_prefixed_in_unit(self.unit, p, name.sym)?
                    .getter?
            }
            _ => return None,
        };
        match element {
            Element::Class(_) | Element::Extension(_) | Element::Typedef(_) => Some(element),
            Element::Variable(_) | Element::Function(_) | Element::Prefix(..) => None,
        }
    }

    fn extension_name(&self, e: ExprId) -> Option<dartforge_elements::model::ExtensionId> {
        match self.type_name(e) {
            Some(Element::Extension(ext)) => Some(ext),
            _ => None,
        }
    }

    /// The `x` of `Ext(x)`: a `dynamic` one is converted to the type the
    /// extension is on.
    pub(crate) fn emit_extension_receiver(&mut self, argument: ExprId) -> (Js, Ty) {
        let on = self.common_operand_type(argument);
        self.emit_expr(argument, on.as_ref())
    }

    /// Target of a selector: if it is a selector too, propagates the guards.
    pub fn emit_target(&mut self, target: ExprId) -> (Js, Ty, Vec<Guard>) {
        let t = self.expr(target);
        // `Ext(x).member`: explicit extension application.
        if let Some((ext, argument)) = self.explicit_extension(target) {
            let (js, ty) = self.emit_extension_receiver(argument);
            self.forced_ext = Some(ExtensionAccess(ext, ExtensionSite::Expression(target)));
            return (js, ty, vec![]);
        }
        match &t.kind {
            ExprKind::Property { .. }
            | ExprKind::Index { .. }
            | ExprKind::Call { .. }
            | ExprKind::Unary {
                op: UnaryOp::NullAssert,
                ..
            } => {
                // As in `emit_expr`: a promoted field read has the promoted type.
                let (js, ty, guards) = self.emit_selector(target, None);
                let ty = self.refine_by_common(target, ty);
                (js, self.receiver_ty(target, ty), guards)
            }
            _ => {
                let (js, ty) = self.emit_expr(target, None);
                (js, self.receiver_ty(target, ty), vec![])
            }
        }
    }

    /// The static member `name` of the extension `ext`, read or torn off.
    pub(crate) fn extension_static_get(
        &mut self,
        ext: dartforge_elements::model::ExtensionId,
        name: &str,
    ) -> Option<(Js, Ty)> {
        let e = self.ctx.program.extension(ext);
        let sym = self.ctx.sym(name)?;
        let ext_name = self.extension_js_name(ext);
        let lib_var = self.lib_var(e.library);
        if let Some(vid) = self.ctx.extension_field(ext, sym) {
            return Some((
                Js::prim(self.extension_field_ref(ext, vid)),
                self.ctx.var_ty(vid),
            ));
        }
        if let Some(&fid) = e.static_members.get(&sym) {
            let f = self.ctx.program.function(fid);
            let key = if f.kind == FunctionKind::Getter {
                format!("{ext_name}|get#{name}")
            } else {
                format!("{ext_name}|{name}")
            };
            let js = format!("{lib_var}[{}]", js::string_literal(&key));
            if f.kind == FunctionKind::Getter {
                return Some((
                    Js::prim(format!("{js}()")),
                    self.ctx
                        .ty_of(self.ctx.outline.functions[fid.0 as usize].return_type),
                ));
            }
            let ty = self.ctx.fn_ty(fid);
            return Some((self.tearoff_static(&js, &ty), ty));
        }
        None
    }

    /// `prefix.x`, `Class.static`, `Enum.value`, `prefix.Class.static`.
    pub fn try_static_property(&mut self, target: ExprId, name: &str) -> Option<(Js, Ty)> {
        match self.type_name(target) {
            Some(Element::Class(c)) => return self.static_member_get(c, name),
            Some(Element::Extension(ext)) => return self.extension_static_get(ext, name),
            // `Alias.x`: a static of the class the alias denotes, or the
            // tear-off of one of its constructors through the alias.
            Some(Element::Typedef(td)) => {
                let (c, _, _) = self.alias_creation(td)?;
                let key = if name == "new" {
                    self.ctx.empty_sym
                } else {
                    self.ctx.sym(name)
                };
                if key.is_some_and(|k| self.ctx.has_constructor(c, k))
                    || crate::extension_type::has_support_constructor(
                        self.ctx,
                        c,
                        if name == "new" { "" } else { name },
                    )
                {
                    return self.alias_ctor_tearoff(td, name, Vec::new());
                }
                return self.static_member_get(c, name);
            }
            _ => {}
        }
        let t = self.expr(target);
        match &t.kind {
            ExprKind::Identifier(id) => match self.ident_target(id.sym, target) {
                IdentTarget::Prefix(p) => {
                    if name == "loadLibrary" {
                        // The tear-off `p.loadLibrary`.
                        if !self.deferred_import(p) {
                            return None;
                        }
                        let (call, _) = self.load_library(p);
                        let ty = Ty::Fn {
                            type_params: vec![],
                            ret: Box::new(self.ctx.t_future(Ty::Void)),
                            pos: vec![],
                            opt: vec![],
                            named: vec![],
                            nullable: false,
                        };
                        let rti = self.rti(&ty);
                        return Some((
                            Js::prim(format!("dart.fn(() => {}, {rti})", call.code)),
                            ty,
                        ));
                    }
                    let sym = self.ctx.sym(name)?;
                    let Some(b) = self.ctx.program.lookup_prefixed_in_unit(self.unit, p, sym)
                    else {
                        return self.core_type_literal(name);
                    };
                    let el = b.getter.or(b.setter)?;
                    Some(self.emit_element_get(el, name))
                }
                IdentTarget::TypeParam(_) => None,
                _ => None,
            },
            ExprKind::TypeArguments {
                target: t2,
                type_args,
            } => {
                // `C<T>.new` / `C<T>.named`: tearoff of an instantiated constructor.
                let element = self.type_name(*t2)?;
                let targs: Vec<Ty> = type_args.iter().map(|t| self.resolve_type(*t)).collect();
                match element {
                    Element::Class(c) => self.ctor_tearoff(c, targs, name),
                    Element::Typedef(td) => self.alias_ctor_tearoff(td, name, targs),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Tearoff of the constructor `C<args>.name` as a closure.
    pub fn ctor_tearoff(&mut self, c: ClassId, targs: Vec<Ty>, name: &str) -> Option<(Js, Ty)> {
        if crate::extension_type::has_support_constructor(
            self.ctx,
            c,
            if name == "new" { "" } else { name },
        ) {
            return self.ext_type_ctor_tearoff(c, targs, name);
        }
        let class = self.ctx.program.class(c);
        let key = if name == "new" {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(name)
        };
        let key = key?;
        // A named mixin application (`class B = A with M;`) declares no
        // constructor: it forwards each of its superclass's.
        let (sig, factory, declared) = match class.constructors.get(&key) {
            Some(&fid) => (
                self.ctx.fn_ty(fid),
                self.ctx.program.function(fid).factory,
                true,
            ),
            None => (self.forwarded_constructor_ty(c, key)?, false, false),
        };
        let params = &self.ctx.class_params[c.0 as usize];
        let mut subst = HashMap::default();
        for (p, a) in params.iter().zip(targs.iter()) {
            subst.insert(p.id, a.clone());
        }
        let inst = Ty::Iface {
            class: c,
            args: targs.clone(),
            nullable: false,
        };
        let ty = match sig.clone().subst_prop(&subst) {
            Ty::Fn {
                pos,
                opt,
                named,
                nullable,
                ..
            } => Ty::Fn {
                type_params: vec![],
                ret: Box::new(inst),
                pos,
                opt,
                named,
                nullable,
            },
            t => t,
        };
        let cname = if name == "new" {
            "new".to_string()
        } else {
            static_member_name(name)
        };
        // A forwarded constructor of a class without type parameters has no
        // static tear-off: a closure that calls it, kept as a constant of the
        // program so that `B.new == B.new`.
        if !declared && self.ctx.class_params[c.0 as usize].is_empty() {
            let Ty::Fn {
                pos, opt, named, ..
            } = &ty
            else {
                return None;
            };
            let mut values: Vec<String> = (0..pos.len() + opt.len())
                .map(|i| format!("a{i}"))
                .collect();
            if !named.is_empty() {
                values.push("opts".into());
            }
            let params = values.join(", ");
            let checks = self.tear_off_checks(&ty, &[], &|i| values[i].clone());
            // A class with a generic superclass takes its own rti first.
            if self.ctx.requires_rti(c) {
                values.insert(0, self.rti(&Ty::iface(c)));
            }
            let call = format!("new {}.{cname}({})", self.class_ref(c), values.join(", "));
            let code = format!(
                "dart.fn(({params}) => {}, {})",
                crate::entry_checks::arrow_body(&checks, &call),
                self.rti(&ty)
            );
            let (library, class) = (self.ctx.lib_of_class(c), self.ctx.class_name(c).to_string());
            return Some((self.constant_tear_off(library, &class, &cname, &code), ty));
        }
        // The static tearoff exists when the class has no type parameters of
        // its own (it passes the class's `rti` to the constructor itself).
        if self.ctx.class_params[c.0 as usize].is_empty() {
            let rti = self.rti(&ty);
            return Some((
                Js::prim(format!(
                    "dart.fn({}[{}], {rti})",
                    self.class_ref(c),
                    js::string_literal(&format!("_#{cname}#tearOff"))
                )),
                ty,
            ));
        }
        // Without type arguments the tear-off is generic over the class's
        // parameters (`GGen.new` is a `GGen<T> Function<T>(int)`), and a
        // canonical constant; with them, its instantiation (`gbind`, equal
        // for equal types, canonical for constant ones).
        let (generic, generic_ty) = self.generic_ctor_tearoff(c, sig, name, factory);
        if targs.is_empty() {
            return Some((generic, generic_ty));
        }
        let rtis: Vec<String> = targs.iter().map(|t| self.rti(t)).collect();
        let constant = !targs.iter().any(|t| t.mentions_params());
        Some((Js::prim(self.instantiation(&generic, &rtis, constant)), ty))
    }

    /// The tear-off of the constructor `name` through the type alias `td`,
    /// with the alias's type arguments `targs` (none: raw). A non-generic
    /// alias instantiates the class; a proper rename (`typedef D<T> = C<T>`)
    /// is the class's own generic tear-off; any other generic alias is
    /// generic over its own parameters.
    fn alias_ctor_tearoff(
        &mut self,
        td: dartforge_elements::model::TypedefId,
        name: &str,
        targs: Vec<Ty>,
    ) -> Option<(Js, Ty)> {
        let data = self.ctx.outline.typedefs[td.0 as usize].clone();
        let (c, args) = match self.ctx.table.get(data.target_type) {
            // Its representation has none of its constructors.
            dartforge_types::table::Type::ExtensionType { decl, args, .. } => {
                (*decl, args.iter().map(|a| self.ctx.ty_of(*a)).collect())
            }
            _ => match self.ctx.ty_of(data.target_type) {
                Ty::Iface { class, args, .. } => (class, args),
                _ => return None,
            },
        };
        let alias_params: Vec<crate::ty::TyParam> = data
            .type_params
            .iter()
            .map(|p| self.ctx.ty_param_of(*p))
            .collect();
        if !targs.is_empty() || alias_params.is_empty() {
            let map: HashMap<u32, Ty> = alias_params
                .iter()
                .map(|p| p.id)
                .zip(targs.iter().cloned())
                .collect();
            let class_args: Vec<Ty> = args.iter().map(|a| a.subst(&map)).collect();
            return self.ctor_tearoff(c, class_args, name);
        }
        if data.proper_rename {
            return self.ctor_tearoff(c, Vec::new(), name);
        }
        let raw = if name == "new" { "" } else { name };
        let (sig, factory) = if crate::extension_type::has_support_constructor(self.ctx, c, raw) {
            (self.ext_ctor_signature(c, raw)?, true)
        } else {
            let key = if raw.is_empty() {
                self.ctx.empty_sym
            } else {
                self.ctx.sym(raw)
            }?;
            match self.ctx.program.class(c).constructors.get(&key) {
                Some(&fid) => (self.ctx.fn_ty(fid), self.ctx.program.function(fid).factory),
                None => (self.forwarded_constructor_ty(c, key)?, false),
            }
        };
        let (js, ty) =
            self.generic_ctor_tearoff_over(c, sig, raw, factory, &alias_params, &args, Some(td));
        self.alias_tearoffs
            .insert(js.code.clone(), (td, name.to_string()));
        Some((js, ty))
    }

    /// The generic tear-off of the constructor `fid` of the generic class
    /// `c`: `dart.gFn((T, a0) => new C.new(C<T>, a0), <T>(…) => C<T>)`,
    /// kept as a constant of the program so that `C.new == C.new`.
    pub(crate) fn generic_ctor_tearoff(
        &mut self,
        c: ClassId,
        sig: Ty,
        name: &str,
        factory: bool,
    ) -> (Js, Ty) {
        let params = self.ctx.class_params[c.0 as usize].clone();
        let args: Vec<Ty> = params
            .iter()
            .map(|p| Ty::Param {
                id: p.id,
                name: p.name.clone(),
                nullable: false,
            })
            .collect();
        self.generic_ctor_tearoff_over(c, sig, name, factory, &params, &args, None)
    }

    /// [`Self::generic_ctor_tearoff`] generic over `params` (those of the type
    /// alias `alias`, if there is one), creating `c<args>` with `args` written in terms of them
    /// (`typedef Bounded<T extends num> = C<T>`: `Bounded.new` is a
    /// `C<T> Function<T extends num>(T)`).
    fn generic_ctor_tearoff_over(
        &mut self,
        c: ClassId,
        sig: Ty,
        name: &str,
        factory: bool,
        params: &[crate::ty::TyParam],
        class_args: &[Ty],
        alias: Option<dartforge_elements::model::TypedefId>,
    ) -> (Js, Ty) {
        let class_params = self.ctx.class_params[c.0 as usize].clone();
        let fresh: Vec<crate::ty::TyParam> = params
            .iter()
            .map(|p| {
                let copy = self.ctx.fresh_param(&p.name, (*p.bound).clone());
                self.ctx.copy_of_param(copy.id, p.id);
                copy
            })
            .collect();
        let map: HashMap<u32, Ty> = params
            .iter()
            .zip(&fresh)
            .map(|(p, f)| {
                (
                    p.id,
                    Ty::Param {
                        id: f.id,
                        name: f.name.clone(),
                        nullable: false,
                    },
                )
            })
            .collect();
        let fresh: Vec<crate::ty::TyParam> = fresh
            .into_iter()
            .map(|f| crate::ty::TyParam {
                bound: Box::new(f.bound.subst(&map)),
                ..f
            })
            .collect();
        let inst_args: Vec<Ty> = class_args.iter().map(|a| a.subst(&map)).collect();
        let name = if name == "new" { "" } else { name };
        let support = crate::extension_type::has_support_constructor(self.ctx, c, name);
        let inst = Ty::Iface {
            class: c,
            args: inst_args.clone(),
            nullable: false,
        };
        // The constructor's signature in terms of the fresh parameters.
        let class_map: HashMap<u32, Ty> =
            class_params.iter().map(|p| p.id).zip(inst_args).collect();
        let (pos, opt, named, nullable) = match sig.subst(&class_map) {
            Ty::Fn {
                pos,
                opt,
                named,
                nullable,
                ..
            } => (pos, opt, named, nullable),
            _ => (vec![], vec![], vec![], false),
        };
        let ty = Ty::Fn {
            type_params: fresh.clone(),
            ret: Box::new(if support && !self.ctx.is_js_class(c) {
                self.ctx.erase_ext(c, inst.args()).unwrap_or(Ty::Dynamic)
            } else {
                inst.clone()
            }),
            pos: pos.clone(),
            opt: opt.clone(),
            named: named.clone(),
            nullable,
        };
        let type_js: Vec<String> = (0..fresh.len()).map(|i| format!("T${i}")).collect();
        let saved = self.fn_type_params.len();
        for (f, js) in fresh.iter().zip(&type_js) {
            self.fn_type_params.push((f.id, js.clone()));
        }
        // `inst` only mentions the parameters of this very function, never the
        // ones of the code around it. They stay open in a constant too: `rti`
        // would close them to `Never`, and `const q = P<int>.new` would create
        // a `P<Never>`.
        let (callee, mut args) = if support {
            let (callee, external) = self.support_ctor_ref(c, name);
            let args = if external {
                Vec::new()
            } else {
                inst.args().iter().map(|t| self.rti_unconst(t)).collect()
            };
            (callee, args)
        } else {
            let cname = if name.is_empty() {
                "new".to_owned()
            } else {
                static_member_name(name)
            };
            let new = if factory { "" } else { "new " };
            (
                format!("{new}{}.{cname}", self.class_ref(c)),
                vec![self.rti_unconst(&inst)],
            )
        };
        let mut value_js: Vec<String> = (0..pos.len() + opt.len())
            .map(|i| format!("a{i}"))
            .collect();
        if !named.is_empty() {
            value_js.push("opts".into());
        }
        let own = self.fn_type_params.split_off(saved);
        self.fn_type_params.extend(own.iter().cloned());
        let checks = self.tear_off_checks(&ty, &own, &|i| value_js[i].clone());
        self.fn_type_params.truncate(saved);
        args.extend(value_js.iter().cloned());
        let call = format!("{callee}({})", args.join(", "));
        let mut all_params = type_js;
        all_params.extend(value_js);
        let defaults: Vec<String> = (self.ctx.default_arguments(&fresh, |_| false))
            .iter()
            .map(|d| self.rti(d))
            .collect();
        let code = format!(
            "dart.gFn(({}) => {}, {}, dart.constList({}, [{}]))",
            all_params.join(", "),
            crate::entry_checks::arrow_body(&checks, &call),
            self.rti(&ty),
            self.rti(&Ty::Dynamic),
            defaults.join(", ")
        );
        let (library, declared) = match alias {
            Some(td) => {
                let typedef = self.ctx.program.typedef(td);
                (typedef.library, self.ctx.name(typedef.name).to_string())
            }
            None => (self.ctx.lib_of_class(c), self.ctx.class_name(c).to_string()),
        };
        (self.constant_tear_off(library, &declared, name, &code), ty)
    }

    pub fn static_member_get(&mut self, c: ClassId, name: &str) -> Option<(Js, Ty)> {
        // Static members are not inherited: a constructor of `c`, its own or
        // one that a named mixin application forwards, is read before a
        // static of the same name in a superclass (`C.x` is the tear-off of
        // `C.x`, not the static getter `S.x`).
        let own_constructor = if name == "new" {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(name)
        }
        .is_some_and(|sym| self.ctx.has_constructor(c, sym));
        let mut cur = Some(c);
        while let Some(k) = cur {
            if let Some(mk) = self.ctx.declared_static(k, name, false) {
                return Some(self.emit_static_get(k, name, mk));
            }
            if own_constructor {
                break;
            }
            cur = self.ctx.superclass_of(k);
        }
        // Enum constants.
        {
            let class = self.ctx.program.class(c);
            if class.kind == ClassKind::Enum {
                if let Some(sym) = self.ctx.sym(name) {
                    if let Some(&v) = class
                        .enum_constants
                        .iter()
                        .find(|v| self.ctx.program.variable(**v).name == sym)
                    {
                        let js = self.static_ref(c, name, MemberKind::Field(v));
                        return Some((Js::prim(js), Ty::iface(c)));
                    }
                }
            }
        }
        // Constructor as a tearoff: `C.new`/`C.named` (in an extension type,
        // the primary one too, which is not an element).
        if crate::extension_type::has_support_constructor(
            self.ctx,
            c,
            if name == "new" { "" } else { name },
        ) {
            return self.ext_type_ctor_tearoff(c, Vec::new(), name);
        }
        let class = self.ctx.program.class(c);
        let key = if name == "new" {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(name)
        };
        if let Some(sym) = key {
            // A named mixin application forwards its superclass's
            // constructors (`class B = A with M;`: `B.new`).
            if self.ctx.has_constructor(c, sym) {
                // Raw `C.new`: generic over the class's parameters (an
                // implicit instantiation, with a context, happens in
                // `coerce_to`).
                return self.ctor_tearoff(c, Vec::new(), name);
            }
            if let Some(&fid) = class.constructors.get(&sym) {
                let ty = self.ctx.fn_ty(fid);
                let (pos_n, ..) = match &ty {
                    Ty::Fn { pos, .. } => (pos.len(), ()),
                    _ => (0, ()),
                };
                let params: Vec<String> = (0..pos_n).map(|i| format!("a{i}")).collect();
                let f = self.ctx.program.function(fid);
                let cname = if name == "new" {
                    "new".to_string()
                } else {
                    static_member_name(name)
                };
                let call = if f.factory {
                    format!("{}.{cname}({})", self.class_ref(c), params.join(", "))
                } else {
                    format!("new {}.{cname}({})", self.class_ref(c), params.join(", "))
                };
                let rti = self.rti(&ty);
                return Some((
                    Js::prim(format!("dart.fn(({}) => {call}, {rti})", params.join(", "))),
                    ty,
                ));
            }
        }
        None
    }

    /// The `index` of `recv[index]`, converted to the type of the first
    /// parameter of the operator `name` (`[]` or `[]=`) like any argument. The
    /// explicit extension of the receiver is not that of the index.
    fn emit_index_operand(&mut self, index: ExprId, recv_ty: &Ty, name: &str) -> Js {
        let expected = self.index_context(index, recv_ty, name);
        let forced = self.forced_ext.take();
        let (js, _) = self.emit_expr(index, expected.as_ref());
        self.forced_ext = forced;
        js
    }

    /// The type that `index` is converted to: that of the signature chosen by the
    /// common inference, where it records one, or that of the operator `name` of
    /// `recv_ty`. The two differ for a member that an extension type implements,
    /// which the object may declare with a wider parameter.
    fn index_context(&self, index: ExprId, recv_ty: &Ty, name: &str) -> Option<Ty> {
        (self.common_operand_type(index)).or_else(|| self.index_operand_ty(recv_ty, name))
    }

    /// The type of the index that the operator `name` of `recv_ty` takes.
    fn index_operand_ty(&self, recv_ty: &Ty, name: &str) -> Option<Ty> {
        let member = match self.forced_ext {
            None if recv_ty.is_dynamic() => return None,
            None => self
                .ctx
                .lookup_member(&recv_ty.non_null(), name, false, self.lib),
            Some(_) => None,
        };
        match member.map(|m| self.ctx.member_ty(&m)) {
            Some(Ty::Fn { pos, .. }) => pos.into_iter().next(),
            Some(_) => None,
            None => self.extension_parameter_ty(recv_ty, name, false, 0),
        }
    }

    /// The type of the `dynamic` index that the `[]=` of an accessor of the object
    /// takes in `recv[index] op= v`: that of the signature chosen by the common
    /// inference, which records it when it is not `read`, the one of `[]`.
    fn index_write_ty(&self, index: ExprId, recv_ty: &Ty, read: Option<&Ty>) -> Option<Ty> {
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize)?;
        match unit.index_write_types.get(&index) {
            Some(&write) => self
                .common_ty_in_scope(write)
                .or_else(|| self.index_operand_ty(recv_ty, "[]=")),
            None => read.cloned(),
        }
    }

    /// The type that the write of `recv[index] op= v` converts the index to
    /// again: a `dynamic` index was only converted to what `[]` takes, `read`.
    /// `write` is what `[]=` takes. `first`: this conversion runs before the one of
    /// `[]`, and says which type refuses an index that fits neither. Where nothing is
    /// checked, only a type whose values still have to get their class counts.
    fn index_write_cast(
        &self,
        index: ExprId,
        read: Option<&Ty>,
        write: Option<Ty>,
        first: bool,
    ) -> Option<Ty> {
        if !self.common_type(index)?.is_dynamic() {
            return None;
        }
        let write =
            write.filter(|write| self.checks.downcasts || self.ctx.adoption(write).is_some());
        write.filter(|write| match read {
            Some(read) if first => read != write,
            Some(read) => !self.ctx.proves_subtype(read, write),
            None => true,
        })
    }

    /// The `index` of `recv[index] op= v`, evaluated once into a temporary, as `[]`
    /// takes it. `read` and `write` are the types that the two operators declare.
    /// `first`: nobody reads the value of the assignment, and the index of `[]=` is
    /// then converted before the one of `[]`, which is in the value written
    /// (`visitCompoundIndexSet`).
    fn emit_compound_index(
        &mut self,
        index: ExprId,
        read: Option<Ty>,
        write: Option<Ty>,
        first: bool,
    ) -> CompoundIndex {
        let ctx = self.ctx;
        let unit = ctx.bodies.units.get(self.unit.0 as usize);
        let functions = unit.and_then(|u| u.index_functions.get(&index));
        let for_read = functions.and_then(|f| f.read.as_ref());
        let cast = self.index_write_cast(index, read.as_ref(), write, first);
        let forced = self.forced_ext.take();
        let (js, cast) = match cast {
            Some(to) if first => {
                let (js, _) = self.emit_expr(index, None);
                let js = self.implicit_cast(&js, &to);
                match read {
                    Some(read) => (self.coerce_to(js, Ty::Dynamic, &read).0, None),
                    None => (js, None),
                }
            }
            cast => {
                // The value that is converted for `[]` may be written as it is.
                let context = read.filter(|_| for_read.is_none());
                (self.emit_expr(index, context.as_ref()).0, cast)
            }
        };
        self.forced_ext = forced;
        let value = self.temp();
        self.pending_prefix.push(format!("{value} = {}", js.code));
        // A conversion may throw: a generic `call` checks the bounds of its type
        // arguments.
        let for_write = functions.and_then(|f| f.write.as_ref());
        let written = for_write.filter(|_| first).map(|conversion| {
            let (js, _) = self.convert_to_function(conversion, &Js::prim(value.clone()));
            let function = self.temp();
            (self.pending_prefix).push(format!("{function} = {}", js.code));
            function
        });
        let read = match for_read {
            Some(conversion) => {
                let (js, _) = self.convert_to_function(conversion, &Js::prim(value.clone()));
                let function = self.temp();
                self.pending_prefix
                    .push(format!("{function} = {}", js.code));
                function
            }
            None => value.clone(),
        };
        CompoundIndex {
            value,
            read,
            function: for_write.filter(|_| !first).cloned(),
            written,
            cast,
        }
    }

    /// The write of `v` that `write` makes at `index`, converted to the function that
    /// `[]=` takes: here, because `??=` may not write, and after a value that is used,
    /// which is computed before the call (`discarded`: nobody uses it).
    fn write_at(
        &mut self,
        index: &CompoundIndex,
        discarded: bool,
        v: &Js,
        write: impl FnOnce(&mut Self, &str, &Js) -> Js,
    ) -> Js {
        let Some(conversion) = &index.function else {
            let at = index.written.as_ref().unwrap_or(&index.value);
            return write(self, at, v);
        };
        let (js, _) = self.convert_to_function(conversion, &Js::prim(index.value.clone()));
        let function = self.temp();
        let code = if discarded {
            let set = write(self, &function, v);
            format!("{function} = {}, {}", js.at(P_ASSIGN), set.at(P_ASSIGN))
        } else {
            let t = self.temp();
            let set = write(self, &function, &Js::prim(t.clone()));
            let (v, js, set) = (v.at(P_ASSIGN), js.at(P_ASSIGN), set.at(P_ASSIGN));
            format!("{t} = {v}, {function} = {js}, {set}, {t}")
        };
        Js::new(code, P_COMMA).paren()
    }

    pub(crate) fn js_index_get(
        &self,
        recv: &Js,
        idx: &Js,
        member: &MemberKind,
        ty: Ty,
    ) -> (Js, Ty) {
        // An object of JavaScript may have a getter there, where a list does not: in
        // production, whose indexed reads and writes look at the text, the comment says so.
        let getter = match self.ctx.production() {
            true => crate::settled::GETTER,
            false => "",
        };
        let read = Js::prim(format!("{}{getter}[{}]", recv.at(P_PRIMARY), idx.code));
        (self.js_null_check(read, member, &ty), ty)
    }

    pub(crate) fn js_index_set(recv: &Js, idx: &Js, value: &Js) -> Js {
        Js::new(
            format!(
                "{}[{}] = {}",
                recv.at(P_PRIMARY),
                idx.code,
                value.at(P_ASSIGN)
            ),
            P_ASSIGN,
        )
    }

    /// `recv[i]`; `node` is the index expression in the source, when there is
    /// one (the operator is the one the common resolution recorded for it,
    /// [`Self::access_member`]).
    pub fn emit_index_get(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        idx: &Js,
        node: Option<ExprId>,
    ) -> (Js, Ty) {
        if recv_ty.is_dynamic() && self.forced_ext.is_none() {
            return (
                Js::prim(format!("dart.dsend({}, '_get', [{}])", recv.code, idx.code)),
                Ty::Dynamic,
            );
        }
        // `Ext(x)[i]`: the explicit extension's operator.
        let class_member = if self.forced_ext.is_some() {
            None
        } else {
            self.access_member(node, recv_ty, "[]", false)
        };
        match class_member {
            Some(m) => {
                let ty = match self.ctx.member_ty(&m) {
                    Ty::Fn { ret, .. } => (*ret).clone(),
                    _ => Ty::Dynamic,
                };
                if self.ctx.is_js_member_kind(&m.kind) {
                    return self.js_index_get(recv, idx, &m.kind, ty);
                }
                // Trusted index bounds (`-O4`, `dart2js:index-bounds:trust`)
                // on a receiver the world proves an indexable primitive, or a list
                // of the browser: the JavaScript element, without the range check.
                let host_list = self.host_list_receiver(recv_ty);
                let direct = host_list || self.indexable_receiver(recv_ty).is_some();
                // The `[]` of the library gives a rectangle its class too.
                let adopt = host_list && self.ctx.adopts_result(&ty);
                let element = |x: String| {
                    Js::prim(if adopt {
                        format!("dart.adoptNative({x})")
                    } else {
                        x
                    })
                };
                // In range by the condition of the loop ([`Self::page_walk`]).
                let walked = host_list
                    && node.is_some_and(|n| match self.expr(n).kind {
                        ExprKind::Index { target, index, .. } => {
                            self.page_walks.iter().any(|&(list, i)| {
                                self.counter_name(target, list) && self.counter_name(index, i)
                            })
                        }
                        _ => false,
                    });
                if (!self.checks.index_bounds || walked) && direct {
                    let read = element(format!("{}[{}]", recv.at(P_PRIMARY), idx.code));
                    return (read, ty);
                }
                let access = self.member_access(recv_ty, "[]", false);
                // A class of the browser with `[]` that is no list (`DataTransferItemList`).
                let recv = &self.native_receiver(recv, recv_ty, "[]", false);
                // Checked bounds (`-O1` to `-O3`) on the same receivers, with a
                // receiver and an index without calls, or a list of the browser: the
                // JavaScript element, and the checked `[]` only when that is
                // `undefined` or `null` — out of range, where it throws the
                // `RangeError`, or a `null` element, which it returns again
                // (`DARTFORGE_JSPROD_CHECKED_READS=0` keeps the call). Both are
                // used twice, so what reads a property, maybe a getter, goes
                // through a temporary, and so does the call that often gives a
                // list of the browser.
                let pure = is_pure_operand(&recv.code) && is_pure_operand(&idx.code);
                if self.checks.index_bounds
                    && direct
                    && recv.code != "super"
                    && (pure || host_list)
                    && dartforge_elements::env_switch!("DARTFORGE_JSPROD_CHECKED_READS")
                        .is_none_or(|v| v != "0")
                {
                    let quiet = crate::settled::reads_no_property(&idx.code);
                    let fixed = crate::settled::reads_no_property(&recv.code)
                        && (quiet || self.settled(&recv.code));
                    // The receiver and the index as first read, and again.
                    let (r0, r) = if fixed {
                        let r = recv.at(P_PRIMARY).into_owned();
                        (r.clone(), r)
                    } else {
                        let t = self.temp();
                        (format!("({t} = {})", recv.at(P_ASSIGN)), t)
                    };
                    let (i0, i) = if quiet {
                        let i = idx.at(P_ASSIGN).into_owned();
                        (i.clone(), i)
                    } else {
                        let t = self.temp();
                        (format!("{t} = {}", idx.at(P_ASSIGN)), t)
                    };
                    // `-1` and `4294967295` may be names of elements of an `HTMLCollection`.
                    // No list is longer than what the mask keeps.
                    let index = |i: &str| i.parse().is_ok_and(|n: i32| n >= 0);
                    let first = if host_list && !index(&i) {
                        let group = |x: &str| {
                            if js::is_js_ident(x) {
                                x.to_string()
                            } else {
                                format!("({x})")
                            }
                        };
                        let kept = if fixed {
                            String::new()
                        } else {
                            format!("{r} = {}, ", recv.at(P_ASSIGN))
                        };
                        format!(
                            "({kept}({} & 2147483647) === {} ? {r}[{i}] : null)",
                            group(&i0),
                            group(&i)
                        )
                    } else {
                        format!("{r0}[{i0}]")
                    };
                    // The older form of `??` reads the element twice.
                    let read = if self.ctx.legacy_browsers() {
                        format!("({first} == null ? {r}{access}({i}) : {r}[{i}])")
                    } else {
                        format!("({first} ?? {r}{access}({i}))")
                    };
                    return (element(read), ty);
                }
                (
                    Js::prim(self.operator_call(
                        &recv.at(P_PRIMARY),
                        &access,
                        std::slice::from_ref(&idx.code),
                    )),
                    ty,
                )
            }
            None => {
                let found = self.find_extension_member(recv_ty, "[]", false);
                self.forced_ext = None;
                if let Some((ext, fid, subst)) = found {
                    let ty = match self.ctx.fn_ty(fid).subst_prop(&subst) {
                        Ty::Fn { ret, .. } => (*ret).clone(),
                        _ => Ty::Dynamic,
                    };
                    if self.ctx.is_js_member(fid) {
                        return self.js_index_get(recv, idx, &MemberKind::Method(fid), ty);
                    }
                    let e = self.ctx.program.extension(ext);
                    let lib_var = self.lib_var(e.library);
                    let ext_name = self.extension_js_name(ext);
                    let mut args = self.ext_type_args(ext, &subst);
                    args.push(recv.code.clone());
                    args.push(idx.code.clone());
                    return (
                        Js::prim(format!(
                            "{lib_var}[{}]({})",
                            js::string_literal(&format!("{ext_name}|[]")),
                            args.join(", ")
                        )),
                        ty,
                    );
                }
                (
                    Js::prim(format!("dart.dsend({}, '_get', [{}])", recv.code, idx.code)),
                    Ty::Dynamic,
                )
            }
        }
    }

    // -----------------------------------------------------------------------
    // Operators
    // -----------------------------------------------------------------------

    /// An expression whose value is discarded (an expression statement, a
    /// `for` update): `x++` and `x--` are emitted as `++x` and `--x`, without
    /// the temporary that keeps the old value.
    pub fn emit_discarded(&mut self, e: ExprId) -> Js {
        // The type checker (the analysis mode) sees the expression as written.
        if let (
            None,
            ExprKind::Unary {
                op: op @ (UnaryOp::PostfixInc | UnaryOp::PostfixDec),
                operand,
            },
        ) = (&self.ctx.type_check, &self.expr(e).kind)
        {
            let (op, operand) = (*op, *operand);
            let prefix = if op == UnaryOp::PostfixInc {
                UnaryOp::PrefixInc
            } else {
                UnaryOp::PrefixDec
            };
            let saved = self.discarded_index_target.replace(operand);
            let js = self.emit_unary(prefix, operand, e).0;
            self.discarded_index_target = saved;
            return js;
        }
        // `++a[i]` is not one of them: the CFE takes its value as used
        // (`handleUnaryPrefixAssignmentOperator` passes no `voidContext`).
        let saved = self.discarded_index_target;
        if let ExprKind::Assign { target, .. } = &self.expr(e).kind
            && matches!(self.expr(*target).kind, ExprKind::Index { .. })
        {
            self.discarded_index_target = Some(*target);
        }
        let js = self.emit_expr(e, None).0;
        self.discarded_index_target = saved;
        js
    }

    fn emit_unary(&mut self, op: UnaryOp, operand: ExprId, e: ExprId) -> (Js, Ty) {
        match op {
            UnaryOp::Not => {
                let (c, _) = self.emit_cond(operand);
                let p = std::mem::take(&mut self.pending_promotions);
                let n = std::mem::take(&mut self.negated_promotions);
                self.pending_promotions = n;
                self.negated_promotions = p;
                (
                    Js::new(format!("!({})", c.code), P_UNARY),
                    self.ctx.t_bool(),
                )
            }
            UnaryOp::Neg => {
                let (v, vty) = self.emit_expr(operand, None);
                let vty = self.receiver_ty(operand, vty);
                let vty = self.operator_target_ty(e, operand, vty, "unary-");
                self.forced_ext = self.operator_extension(e);
                if self.forced_ext.is_none() && self.ctx.is_num_like_nullable(&vty) {
                    let v = self.not_null(&v, &vty);
                    return (Js::new(negation(&v), P_UNARY), vty.non_null());
                }
                if vty.is_dynamic() && self.forced_ext.is_none() {
                    return (
                        Js::prim(format!("dart.dsend({}, '_negate', [])", v.code)),
                        Ty::Dynamic,
                    );
                }
                let class_member = if self.forced_ext.is_some() {
                    None
                } else {
                    self.access_member(Some(e), &vty, "unary-", false)
                };
                match class_member {
                    Some(m) => {
                        let ret = match self.ctx.member_ty(&m) {
                            Ty::Fn { ret, .. } => (*ret).clone(),
                            _ => Ty::Dynamic,
                        };
                        let access = self.member_access(&vty, "unary-", false);
                        let call = self.operator_call(&v.at(P_PRIMARY), &access, &[]);
                        let js = Js::prim(call);
                        (
                            self.operator_check(js, e, operand, &vty, "unary-", &ret),
                            ret,
                        )
                    }
                    None => self
                        .unary_extension_call(&v, &vty, "unary-")
                        .unwrap_or_else(|| {
                            (
                                Js::prim(format!("dart.dsend({}, '_negate', [])", v.code)),
                                Ty::Dynamic,
                            )
                        }),
                }
            }
            UnaryOp::BitNot => {
                let (v, vty) = self.emit_expr(operand, None);
                let vty = self.receiver_ty(operand, vty);
                let vty = self.operator_target_ty(e, operand, vty, "~");
                self.forced_ext = self.operator_extension(e);
                if self.forced_ext.is_none() && self.ctx.is_num_like_nullable(&vty) {
                    let v = self.not_null(&v, &vty);
                    return (
                        Js::new(format!("~{} >>> 0", v.at(P_UNARY)), P_SHIFT),
                        self.ctx.t_int(),
                    );
                }
                if vty.is_dynamic() {
                    return (
                        Js::prim(format!("dart.dsend({}, '~', [])", v.code)),
                        Ty::Dynamic,
                    );
                }
                let class_member = if self.forced_ext.is_some() {
                    None
                } else {
                    self.access_member(Some(e), &vty, "~", false)
                };
                match class_member {
                    Some(m) => {
                        let ret = match self.ctx.member_ty(&m) {
                            Ty::Fn { ret, .. } => (*ret).clone(),
                            _ => Ty::Dynamic,
                        };
                        let access = self.member_access(&vty, "~", false);
                        let call = self.operator_call(&v.at(P_PRIMARY), &access, &[]);
                        let js = Js::prim(call);
                        (self.operator_check(js, e, operand, &vty, "~", &ret), ret)
                    }
                    None => self.unary_extension_call(&v, &vty, "~").unwrap_or_else(|| {
                        (
                            Js::prim(format!("dart.dsend({}, '~', [])", v.code)),
                            Ty::Dynamic,
                        )
                    }),
                }
            }
            UnaryOp::NullAssert => {
                let (v, vty) = self.emit_expr(operand, None);
                if !self.may_be_null(operand, &vty) {
                    return (v, vty);
                }
                (
                    Js::prim(format!("dart.nullCheck({})", v.code)),
                    vty.non_null(),
                )
            }
            UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec => {
                let is_inc = matches!(op, UnaryOp::PrefixInc | UnaryOp::PostfixInc);
                let prefix = matches!(op, UnaryOp::PrefixInc | UnaryOp::PrefixDec);
                let bop = if is_inc { BinaryOp::Add } else { BinaryOp::Sub };
                let (js, ty) = self.emit_compound(operand, bop, None, Some(1), prefix, e);
                // `a?.x++` is `null` when `a` is (null-shorting).
                if null_shorted(self.ast(), operand) {
                    return (js, ty.with_nullable(true));
                }
                (js, ty)
            }
        }
    }

    pub fn not_null(&self, v: &Js, ty: &Ty) -> Js {
        if ty.is_nullable() && !ty.is_dynamic() {
            Js::prim(format!("dart.notNull({})", v.code))
        } else {
            v.clone()
        }
    }

    /// Binary operator applied to already emitted values, with types.
    /// `node` is the operator expression in the source, when there is one: the
    /// member is the one the common resolution recorded for it
    /// ([`Self::access_member`]).
    pub fn emit_binop_values(
        &mut self,
        op: BinaryOp,
        l: Js,
        lt: &Ty,
        r: Js,
        rt: &Ty,
        node: Option<ExprId>,
    ) -> (Js, Ty) {
        let ctx = self.ctx;
        // `a += b` and `a++` with an operator declared in an extension type
        // (`a + b` does not get here): `lt` is already the representation, whose
        // operator of the same name is another one.
        if let Some(n) = node
            && let Some((owner, MemberRef::Function(f))) = self.ext_type_member(n)
        {
            let receiver = self.compound_receiver_type(n);
            return self.ext_type_operator_on(&l, receiver, owner, f, &[r]);
        }
        if let Some(ext) = node.and_then(|n| self.operator_extension(n)) {
            self.forced_ext = Some(ext);
            if let Some(call) = self.binary_extension_call(&l, lt, binop_name(op), &r) {
                return call;
            }
        }
        if node.is_some()
            && node == self.sdk_number_comparison
            && op == BinaryOp::Gt
            && !self.is_closure_body
        {
            // JS remainder can produce BigInt under foreign borrowing. Preserve
            // its original symbol dispatch, including errors and custom behavior.
            let access = self.member_access(lt, ">", false);
            return (
                Js::new(
                    format!(
                        "typeof {} === 'number' ? {} > {} : {}{}({})",
                        l.code,
                        l.at(P_REL),
                        r.at(P_REL + 1),
                        l.at(P_PRIMARY),
                        access,
                        r.code
                    ),
                    P_COND,
                ),
                ctx.t_bool(),
            );
        }
        if op == BinaryOp::Rem
            && node.is_some_and(|id| self.counter_modulo.contains(&id))
            && ctx.is_int(lt)
            && ctx.is_int(rt)
        {
            return (
                Js::new(format!("{} % {}", l.at(P_MUL), r.at(P_MUL + 1)), P_MUL),
                ctx.t_int(),
            );
        }
        // Production: `x % y` with `x` never negative (`crate::nonnegative`)
        // and `y` an `int` that is not a literal
        // (`keys[(i * 7) % keys.length]`): the JavaScript
        // remainder has the sign of `x`, so `JSNumber.%`'s corrections never
        // apply (`y == 0` and the infinities give the same `NaN` or `x`), and
        // a non-nullable `int` needs no argument check
        // (`DARTFORGE_JSPROD_NONNEGATIVE_REMAINDER=0` keeps the call).
        if op == BinaryOp::Rem
            && ctx.production()
            && ctx.is_int(lt)
            && ctx.is_int(rt)
            // A literal divisor (`0`, `-5`, a positive one) keeps its own
            // forms: the SDK's `%` for zero and the negatives, the literal
            // modulo below for the positives.
            && !r
                .code
                .trim_start_matches(['(', '-', ' '])
                .trim_end_matches(')')
                .parse::<f64>()
                // A local named `inf` or `nan` is none.
                .is_ok_and(f64::is_finite)
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_NONNEGATIVE_REMAINDER").is_none_or(|v| v != "0")
            && crate::own_sdk::certified_number_modulo(ctx)
            && node
                .and_then(|n| match self.expr(n).kind {
                    ExprKind::Binary { left, .. } => Some(left),
                    _ => None,
                })
                .is_some_and(|x| self.nonnegative_operand(x))
        {
            return (
                Js::new(format!("{} % {}", l.at(P_MUL), r.at(P_MUL + 1)), P_MUL),
                ctx.t_int(),
            );
        }
        // Production: `i % k` with a non-nullable `int` on the left and a
        // positive `int` literal on the right is the Euclidean modulo
        // `(i % k + k) % k`: exact for integers (|i % k| < k), never `-0`,
        // and the same value `JSNumber.%` computes (its body certified as
        // the canonical one), without the call and its argument checks
        // (`DARTFORGE_JSPROD_LITERAL_MODULO=0` keeps it).
        // The world registers no `%` here either (`literal_modulo`).
        if op == BinaryOp::Rem
            && ctx.production()
            && ctx.is_int(lt)
            && !lt.is_nullable()
            && let Some(k) = literal_modulus(&r.code)
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LITERAL_MODULO")
                .is_none_or(|v| v != "0")
            && crate::own_sdk::certified_number_modulo(ctx)
        {
            // A dividend that is never negative (`crate::nonnegative`; never
            // `-0` either): the JavaScript remainder is already Dart's.
            let left = node.and_then(|n| match self.expr(n).kind {
                ExprKind::Binary { left, .. } => Some(left),
                _ => None,
            });
            if left.is_some_and(|x| self.nonnegative_operand(x)) {
                return (
                    Js::new(format!("{} % {k}", l.at(P_MUL)), P_MUL),
                    ctx.t_int(),
                );
            }
            return (
                Js::new(format!("({} % {k} + {k}) % {k}", l.at(P_MUL)), P_MUL),
                ctx.t_int(),
            );
        }
        // Production: a shift of a non-nullable `int` by a non-negative
        // decimal literal is the body of `JSNumber.<<`/`>>`/`>>>` with the
        // count known: the negative-count `ArgumentError` cannot happen and
        // the `> 31` branch is decided (`DARTFORGE_JSPROD_LITERAL_SHIFTS=0` keeps the
        // call). The world registers no shift operator here either.
        if matches!(op, BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr)
            && ctx.production()
            && ctx.is_int(lt)
            && !lt.is_nullable()
            && let Some(k) = literal_shift(&r.code)
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_LITERAL_SHIFTS")
                .is_none_or(|v| v != "0")
        {
            let simple = is_simple(&l.code) || literal_shift(&l.code).is_some();
            let (code, prec) = match op {
                BinaryOp::Shl | BinaryOp::UShr if k > 31 => {
                    // JavaScript only reads the low five bits of the count:
                    // `JSNumber` answers 0 itself.
                    if simple {
                        ("0".to_string(), P_PRIMARY)
                    } else {
                        (format!("({}, 0)", l.at(P_ASSIGN)), P_PRIMARY)
                    }
                }
                BinaryOp::Shl => (format!("{} << {k} >>> 0", l.at(P_SHIFT)), P_SHIFT),
                BinaryOp::UShr => (format!("{} >>> {k}", l.at(P_SHIFT)), P_SHIFT),
                // A receiver that is never negative (`crate::nonnegative`):
                // both branches of `JSNumber.>>` are `x >>> k`.
                _ if k <= 31 && node.is_some_and(|n| self.nonnegative_receiver(n)) => {
                    (format!("{} >>> {k}", l.at(P_SHIFT)), P_SHIFT)
                }
                _ if k <= 31 && ctx.runtime_declares("shrCount") => {
                    // The patched `dart.shrCount`: the receiver is needed
                    // twice, and a call is shorter than the conditional.
                    (format!("dart.shrCount({}, {k})", l.at(P_ASSIGN)), P_PRIMARY)
                }
                _ => {
                    // `this > 0 ? this >>> k : (this >> k) >>> 0`, the count
                    // clamped to 31 on the negative side.
                    let (prefix, x) = if simple {
                        (String::new(), l.at(P_UNARY).to_string())
                    } else {
                        let t = self.temp();
                        (format!("{t} = {}, ", l.at(P_ASSIGN)), t)
                    };
                    let positive = if k > 31 {
                        "0".to_string()
                    } else {
                        format!("{x} >>> {k}")
                    };
                    let negative = k.min(31);
                    (
                        format!("({prefix}{x} > 0 ? {positive} : {x} >> {negative} >>> 0)"),
                        P_PRIMARY,
                    )
                }
            };
            return (Js::new(code, prec), ctx.t_int());
        }
        let num_l = ctx.is_num_like_nullable(lt);
        let num_r = ctx.is_num_like_nullable(rt) || matches!(rt, Ty::Dynamic);
        if num_l
            && (num_r || ctx.is_num_like_nullable(rt))
            && !matches!(
                op,
                BinaryOp::Eq | BinaryOp::NotEq | BinaryOp::And | BinaryOp::Or | BinaryOp::IfNull
            )
        {
            let ln = self.not_null(&l, lt);
            let rn = self.not_null(&r, rt);
            let is_int = ctx.is_int(&lt.non_null()) && ctx.is_int(&rt.non_null());
            let is_double = ctx.is_double(&lt.non_null()) || ctx.is_double(&rt.non_null());
            let arith_ty = if is_int {
                ctx.t_int()
            } else if is_double {
                ctx.t_double()
            } else {
                ctx.t_num()
            };
            let dyn_r = matches!(rt, Ty::Dynamic);
            let rn = if dyn_r && self.checks.downcasts {
                // Numeric operators have a checked argument even when their
                // receiver is statically known. A null check alone permits JS
                // coercion of strings, booleans and arbitrary user objects.
                let argument_ty = if matches!(
                    op,
                    BinaryOp::Shl
                        | BinaryOp::Shr
                        | BinaryOp::UShr
                        | BinaryOp::BitAnd
                        | BinaryOp::BitOr
                        | BinaryOp::BitXor
                ) {
                    ctx.t_int()
                } else {
                    ctx.t_num()
                };
                self.as_cast(&r, &argument_ty)
            } else {
                // A trusted downcast (`-O3`): the operand is used as is.
                rn
            };
            return match op {
                BinaryOp::Add => (
                    Js::new(format!("{} + {}", ln.at(P_ADD), rn.at(P_ADD + 1)), P_ADD),
                    arith_ty,
                ),
                BinaryOp::Sub => (
                    Js::new(format!("{} - {}", ln.at(P_ADD), rn.at(P_ADD + 1)), P_ADD),
                    arith_ty,
                ),
                BinaryOp::Mul => (
                    Js::new(format!("{} * {}", ln.at(P_MUL), rn.at(P_MUL + 1)), P_MUL),
                    arith_ty,
                ),
                BinaryOp::Div => (
                    Js::new(format!("{} / {}", ln.at(P_MUL), rn.at(P_MUL + 1)), P_MUL),
                    ctx.t_double(),
                ),
                BinaryOp::TruncDiv => (
                    Js::prim(format!(
                        "{}[{}]({})",
                        ln.at(P_PRIMARY),
                        self.dartx("~/"),
                        rn.code
                    )),
                    ctx.t_int(),
                ),
                BinaryOp::Rem => (
                    Js::prim(format!(
                        "{}[{}]({})",
                        ln.at(P_PRIMARY),
                        self.dartx("%"),
                        rn.code
                    )),
                    arith_ty,
                ),
                BinaryOp::Shl => (
                    Js::prim(format!(
                        "{}[{}]({})",
                        ln.at(P_PRIMARY),
                        self.dartx("<<"),
                        rn.code
                    )),
                    ctx.t_int(),
                ),
                BinaryOp::Shr => (
                    Js::prim(format!(
                        "{}[{}]({})",
                        ln.at(P_PRIMARY),
                        self.dartx(">>"),
                        rn.code
                    )),
                    ctx.t_int(),
                ),
                BinaryOp::UShr => (
                    Js::prim(format!(
                        "{}[{}]({})",
                        ln.at(P_PRIMARY),
                        self.dartx(">>>"),
                        rn.code
                    )),
                    ctx.t_int(),
                ),
                // Production: with a literal mask from 0 to 2^31 - 1 the
                // JavaScript `&` is already non-negative, the `>>> 0` of
                // `JSNumber.&` changes nothing (`DARTFORGE_JSPROD_MASK=0`
                // keeps it).
                BinaryOp::BitAnd
                    if self.ctx.production()
                        && (literal_mask(&rn.code) || literal_mask(&ln.code))
                        && dartforge_elements::env_switch!("DARTFORGE_JSPROD_MASK")
                            .is_none_or(|v| v != "0") =>
                {
                    (
                        Js::new(
                            format!("{} & {}", ln.at(P_BITAND), rn.at(P_BITAND + 1)),
                            P_BITAND,
                        ),
                        ctx.t_int(),
                    )
                }
                BinaryOp::BitAnd => (
                    Js::new(
                        format!("({} & {}) >>> 0", ln.at(P_BITAND), rn.at(P_BITAND + 1)),
                        P_SHIFT,
                    ),
                    ctx.t_int(),
                ),
                BinaryOp::BitOr => (
                    Js::new(
                        format!("({} | {}) >>> 0", ln.at(P_BITOR), rn.at(P_BITOR + 1)),
                        P_SHIFT,
                    ),
                    ctx.t_int(),
                ),
                BinaryOp::BitXor => (
                    Js::new(
                        format!("({} ^ {}) >>> 0", ln.at(P_BITXOR), rn.at(P_BITXOR + 1)),
                        P_SHIFT,
                    ),
                    ctx.t_int(),
                ),
                BinaryOp::Lt => (
                    Js::new(format!("{} < {}", ln.at(P_REL), rn.at(P_REL + 1)), P_REL),
                    ctx.t_bool(),
                ),
                BinaryOp::Gt => (
                    Js::new(format!("{} > {}", ln.at(P_REL), rn.at(P_REL + 1)), P_REL),
                    ctx.t_bool(),
                ),
                BinaryOp::LtEq => (
                    Js::new(format!("{} <= {}", ln.at(P_REL), rn.at(P_REL + 1)), P_REL),
                    ctx.t_bool(),
                ),
                BinaryOp::GtEq => (
                    Js::new(format!("{} >= {}", ln.at(P_REL), rn.at(P_REL + 1)), P_REL),
                    ctx.t_bool(),
                ),
                _ => unreachable!(),
            };
        }
        if ctx.is_string(&lt.non_null()) && op == BinaryOp::Add && !lt.is_nullable() {
            let rn = if ctx.is_string(rt) {
                r
            } else {
                Js::prim(format!("dart.nullCheck({})", r.code))
            };
            return (
                Js::new(format!("{} + {}", l.at(P_ADD), rn.at(P_ADD + 1)), P_ADD),
                ctx.t_string(),
            );
        }
        if ctx.is_string(&lt.non_null()) && op == BinaryOp::Mul && !lt.is_nullable() {
            return (
                Js::prim(format!(
                    "{}[{}]({})",
                    l.at(P_PRIMARY),
                    self.dartx("*"),
                    r.code
                )),
                ctx.t_string(),
            );
        }
        match op {
            BinaryOp::Eq | BinaryOp::NotEq => {
                let neg = op == BinaryOp::NotEq;
                let js = self.emit_equals(&l, lt, &r, rt);
                if neg {
                    (
                        Js::new(format!("!{}", js.at(P_UNARY)), P_UNARY),
                        ctx.t_bool(),
                    )
                } else {
                    (js, ctx.t_bool())
                }
            }
            _ => {
                let name = binop_name(op);
                if lt.is_dynamic() {
                    return (
                        Js::prim(format!(
                            "dart.dsend({}, {}, [{}])",
                            l.code,
                            js::string_literal(&crate::body::js_member_name(name)),
                            r.code
                        )),
                        Ty::Dynamic,
                    );
                }
                match self.access_member(node, lt, name, false) {
                    Some(m) => {
                        let ret = match ctx.member_ty(&m) {
                            Ty::Fn { ret, .. } => (*ret).clone(),
                            _ => Ty::Dynamic,
                        };
                        let access = self.member_access(lt, name, false);
                        (
                            Js::prim(format!("{}{access}({})", l.at(P_PRIMARY), r.code)),
                            ret,
                        )
                    }
                    None => {
                        if let Some(call) = self.binary_extension_call(&l, lt, name, &r) {
                            return call;
                        }
                        (
                            Js::prim(format!(
                                "dart.dsend({}, {}, [{}])",
                                l.code,
                                js::string_literal(&crate::body::js_member_name(name)),
                                r.code
                            )),
                            Ty::Dynamic,
                        )
                    }
                }
            }
        }
    }

    /// Records the `x != null` / `x == null` promotion for the variable `sym`.
    pub fn note_null_promotion(&mut self, sym: dartforge_intern::SymbolId, ty: &Ty, negated: bool) {
        if ty.is_nullable() && !ty.is_dynamic() {
            let nn = ty.non_null();
            if negated {
                self.pending_promotions.push((sym, nn));
            } else {
                self.negated_promotions.push((sym, nn));
            }
        }
    }

    pub fn emit_equals(&mut self, l: &Js, lt: &Ty, r: &Js, rt: &Ty) -> Js {
        let ctx = self.ctx;
        if matches!(lt, Ty::Null) || matches!(rt, Ty::Null) || l.code == "null" || r.code == "null"
        {
            return Js::new(format!("{} == {}", l.at(P_EQ), r.at(P_EQ + 1)), P_EQ);
        }
        // Production: a non-nullable `String`, number or `bool` on the left
        // is the receiver, and its `==` is identity whatever the other side
        // is (`JSString`/`JSNumber`/`JSBool`). `DARTFORGE_JSPROD_PRIMITIVE_EQUALS=0`
        // keeps `dart.equals`.
        // A type variable may be `null` when its bound may
        // (`T extends num?`): `null` and `undefined` are not `===`.
        let (ln, rn) = (
            ctx.is_potentially_nullable(lt),
            ctx.is_potentially_nullable(rt),
        );
        if ctx.production()
            && !ln
            && ctx.is_js_primitive(lt)
            && !matches!(lt, Ty::Null)
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_PRIMITIVE_EQUALS")
                .is_none_or(|v| v != "0")
        {
            return Js::new(format!("{} === {}", l.at(P_EQ), r.at(P_EQ + 1)), P_EQ);
        }
        let prim = ctx.is_js_primitive(&lt.non_null())
            && (ctx.is_js_primitive(&rt.non_null()) || rt.is_dynamic());
        let is_enum = lt.class().is_some_and(|c| ctx.is_enum_class(c));
        if prim || is_enum {
            if !ln || !rn {
                return Js::new(format!("{} === {}", l.at(P_EQ), r.at(P_EQ + 1)), P_EQ);
            }
            // Both may be `null` (or `undefined`): JavaScript's `==`, only
            // when it converts nothing. Between two kinds of values it does:
            // `1 == '1'`, `0 == ''` and `1 == true` hold.
            if js_equality_kind(ctx, lt).is_some_and(|k| js_equality_kind(ctx, rt) == Some(k)) {
                return Js::new(format!("{} == {}", l.at(P_EQ), r.at(P_EQ + 1)), P_EQ);
            }
            // The `==` of a primitive and of an enum value is identity.
            if is_simple(&l.code) && is_simple(&r.code) {
                let (l, r) = (&l.code, &r.code);
                return Js::prim(format!("({l} === {r} || {l} == null && {r} == null)"));
            }
        }
        Js::prim(format!("dart.equals({}, {})", l.code, r.code))
    }

    fn emit_binary(
        &mut self,
        op: BinaryOp,
        left: ExprId,
        right: ExprId,
        expected: Option<&Ty>,
        e: ExprId,
    ) -> (Js, Ty) {
        match op {
            BinaryOp::And => {
                let (l, _) = self.emit_cond(left);
                let promos = std::mem::take(&mut self.pending_promotions);
                self.push_scope();
                for (sym, t) in &promos {
                    if let Some(loc) = self.lookup_local(*sym).cloned() {
                        self.declare_promoted(*sym, loc, t.clone());
                    }
                }
                let (r, _) = self.emit_cond(right);
                self.pop_scope();
                // `a && b` true: both promote. False: neither side is known
                // to be false, so nothing is promoted.
                let right_promos = std::mem::take(&mut self.pending_promotions);
                self.pending_promotions = promos;
                self.pending_promotions.extend(right_promos);
                self.negated_promotions.clear();
                return (
                    // `&&` is associative: `a && (b && c)` is `a && b && c`.
                    Js::new(format!("{} && {}", l.at(P_AND), r.at(P_AND)), P_AND),
                    self.ctx.t_bool(),
                );
            }
            BinaryOp::Or => {
                let (l, _) = self.emit_cond(left);
                self.pending_promotions.clear();
                let (r, _) = self.emit_cond(right);
                self.pending_promotions.clear();
                return (
                    Js::new(format!("{} || {}", l.at(P_OR), r.at(P_OR)), P_OR),
                    self.ctx.t_bool(),
                );
            }
            BinaryOp::IfNull => {
                // The context of the left operand is the nullable version of
                // the context (`K?`): a null `dynamic` must not go through the
                // `K` test before the `??`; the result's context applies to the
                // whole expression.
                let context = expected.map(|t| t.with_nullable(true));
                self.uncoerced.insert(left);
                let (l, lt) = self.emit_expr(left, context.as_ref());
                self.uncoerced.insert(right);
                let (r, rt) = self.emit_expr(right, expected.or(Some(&lt.non_null())));
                let ty = self.ctx.lub(&lt.non_null(), &rt);
                // A plain name is read twice instead of through a temporary.
                let simple = crate::expr::is_simple(&l.code);
                // A constant has no body to declare a temporary in (a default
                // value, a variable of the library), and its left operand is
                // written once all the same: written twice, each `??` of a
                // chain doubles the text (JS409).
                if self.in_const && !simple {
                    if self.ctx.legacy_browsers() {
                        let t = self.loop_temp();
                        let (l, r) = (l.at(P_ASSIGN), r.at(P_COND));
                        let code = format!("({t} => {t} == null ? {r} : {t})({l})");
                        return (Js::prim(code), ty);
                    }
                    let code = format!("{} ?? {}", l.at(P_BITOR), r.at(P_BITOR));
                    return (Js::new(code, P_COND).paren(), ty);
                }
                if simple {
                    return (
                        Js::new(
                            format!(
                                "{} == null ? {} : {}",
                                l.at(P_EQ),
                                r.at(P_COND),
                                l.at(P_COND)
                            ),
                            P_COND,
                        )
                        .paren(),
                        ty,
                    );
                }
                let t = self.temp();
                return (
                    Js::new(
                        format!("{t} = {}, {t} == null ? {} : {t}", l.code, r.at(P_COND)),
                        P_COMMA,
                    )
                    .paren(),
                    ty,
                );
            }
            _ => {}
        }
        // `super == x` / `super + x`: direct call of the superclass's operator.
        if let ExprKind::Super = self.expr(left).kind {
            let sup_ty = self.super_ty_for(
                if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) {
                    "=="
                } else {
                    binop_name(op)
                },
                false,
                Some(e),
            );
            let name = binop_name(op);
            let is_eq = matches!(op, BinaryOp::Eq | BinaryOp::NotEq);
            let mname = if is_eq { "==" } else { name };
            let to = self.common_operand_type(right);
            let (r, _) = self.emit_expr(right, to.as_ref());
            let access = self.member_access(&sup_ty, mname, false);
            let call = self.super_call(&access, std::slice::from_ref(&r.code));
            let ret = if is_eq {
                self.ctx.t_bool()
            } else {
                self.ctx
                    .lookup_member(&sup_ty, mname, false, self.lib)
                    .map(|m| match self.ctx.member_ty(&m) {
                        Ty::Fn { ret, .. } => (*ret).clone(),
                        _ => Ty::Dynamic,
                    })
                    .unwrap_or(Ty::Dynamic)
            };
            if op == BinaryOp::NotEq {
                return (Js::new(format!("!{call}"), P_UNARY), ret);
            }
            return (Js::prim(call), ret);
        }
        let (l, lt) = self.emit_expr(left, None);
        let lt = self.receiver_ty(left, lt);
        self.forced_ext = None;
        if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) {
            if let (ExprKind::Identifier(n), ExprKind::Null) =
                (&self.expr(left).kind, &self.expr(right).kind)
            {
                if self.lookup_local(n.sym).is_some() {
                    self.note_null_promotion(n.sym, &lt, op == BinaryOp::NotEq);
                }
            }
        }
        let r_expected: Option<Ty> = if self.operator_extension(e).is_some() {
            self.common_operand_type(right)
        } else if self.ctx.is_num_like_nullable(&lt) || matches!(op, BinaryOp::Eq | BinaryOp::NotEq)
        {
            None
        } else {
            self.access_member(Some(e), &lt.non_null(), binop_name(op), false)
                .and_then(|m| match self.ctx.member_ty(&m) {
                    Ty::Fn { pos, .. } => pos.first().cloned(),
                    _ => None,
                })
        };
        // `e == .x` (3.10): the shorthand on the right uses the static type of the left.
        let (r, rt) = if matches!(op, BinaryOp::Eq | BinaryOp::NotEq) {
            let left_ty = lt.clone();
            self.with_shorthand_context(right, &left_ty, |s| {
                s.emit_expr(right, r_expected.as_ref())
            })
        } else {
            self.emit_expr(right, r_expected.as_ref())
        };
        let (js, ty) = self.emit_binop_values(op, l, &lt, r, &rt, Some(e));
        let js = self.operator_check(js, e, left, &lt, binop_name(op), &ty);
        (js, ty)
    }

    // -----------------------------------------------------------------------
    // Assignments
    // -----------------------------------------------------------------------

    fn emit_assign(&mut self, op: AssignOp, target: ExprId, value: ExprId, e: ExprId) -> (Js, Ty) {
        let (js, ty) = self.emit_assign_value(op, target, value, e);
        // `a?.x = v` is `null` when `a` is (null-shorting).
        if null_shorted(self.ast(), target) {
            return (js, ty.with_nullable(true));
        }
        (js, ty)
    }

    fn emit_assign_value(
        &mut self,
        op: AssignOp,
        target: ExprId,
        value: ExprId,
        e: ExprId,
    ) -> (Js, Ty) {
        match op {
            AssignOp::Assign => {
                // The value of a local is converted to its declared type
                // (`writeType`), not to the promoted one the emitter's scope may
                // hold, which is the context that the inference gave it.
                let declared = matches!(
                    self.common_resolution(target),
                    Some(Resolved::Local(_) | Resolved::Parameter { .. })
                )
                .then(|| self.common_write_type(e))
                .flatten();
                let tty = declared
                    .or_else(|| self.target_ty(target))
                    .or_else(|| self.common_write_type(e));
                let (v, vty) = self.emit_expr(value, tty.as_ref());
                // Update the type of an unannotated local with a known value type (promotion by assignment).
                let (js, _) = self.emit_assign_to(target, &v, &vty);
                (js, vty)
            }
            AssignOp::Compound(BinaryOp::IfNull) => {
                self.emit_compound(target, BinaryOp::IfNull, Some(value), None, true, e)
            }
            AssignOp::Compound(bop) => self.emit_compound(target, bop, Some(value), None, true, e),
        }
    }

    /// Static type of the assignment target (without emitting).
    pub fn target_ty(&mut self, target: ExprId) -> Option<Ty> {
        if let Some((owner, MemberRef::Function(f))) = self.ext_type_member(target) {
            let fe = self.ctx.program.function(f);
            let name = self.name(fe.name).trim_end_matches("_=").to_string();
            return match &self.expr(target).kind {
                ExprKind::Index { target: recv, .. } => {
                    self.ext_type_param(Some(*recv), owner, f, 1)
                }
                kind => {
                    let recv = match kind {
                        ExprKind::Property { target: recv, .. } => Some(*recv),
                        _ => None,
                    };
                    let setter = if fe.kind == FunctionKind::Setter {
                        f
                    } else {
                        self.ext_type_setter(owner, &name)?
                    };
                    self.ext_type_param(recv, owner, setter, 0)
                }
            };
        }
        let t = self.expr(target);
        match &t.kind {
            ExprKind::Identifier(n) => match self.ident_target(n.sym, target) {
                IdentTarget::Local(_, ty) => Some(ty),
                IdentTarget::ThisMember(m) => {
                    let name = self.name(n.sym).to_string();
                    // The setter as `this` sees it: from a subclass that fixes
                    // the superclass's arguments (`IntBox extends Box<int>`),
                    // `_last` of `Box<T>` is an `int?`, not a `T?` whose `T`
                    // is not in scope here and would convert to its bound
                    // (JS330). The same for a mixin and for its `on` type.
                    let this_ty = self
                        .class
                        .map_or_else(|| self.ctx.this_ty(m.class), |c| self.ctx.this_ty(c));
                    let m2 = self
                        .ctx
                        .lookup_member(&this_ty, &name, true, self.lib)
                        .unwrap_or(m);
                    Some(self.ctx.member_ty(&m2))
                }
                IdentTarget::Static(_, mk) => match mk {
                    MemberKind::Field(v) => Some(self.ctx.var_ty(v)),
                    MemberKind::Setter(f) => self.ctx.outline.functions[f.0 as usize]
                        .parameters
                        .first()
                        .map(|p| self.ctx.ty_of(p.ty)),
                    _ => None,
                },
                IdentTarget::Element(Element::Variable(v)) => Some(self.ctx.var_ty(v)),
                IdentTarget::Element(Element::Function(f)) => self.setter_parameter_ty(f),
                _ => None,
            },
            ExprKind::Property {
                target: recv, name, ..
            } => {
                let n = self.name(name.sym).to_string();
                // `C.x = v`, `prefix.x = v`: a static or top-level setter or variable.
                if let ExprKind::Identifier(id) = &self.expr(*recv).kind {
                    match self.ident_target(id.sym, *recv) {
                        IdentTarget::Element(Element::Class(c)) => {
                            return match self.ctx.declared_static(c, &n, true) {
                                Some(MemberKind::Field(v)) => Some(self.ctx.var_ty(v)),
                                Some(MemberKind::Setter(f)) => self.setter_parameter_ty(f),
                                _ => None,
                            };
                        }
                        IdentTarget::Prefix(p) => {
                            let b = self
                                .ctx
                                .program
                                .lookup_prefixed_in_unit(self.unit, p, name.sym)?;
                            return match b.setter.or(b.getter)? {
                                Element::Variable(v) => Some(self.ctx.var_ty(v)),
                                Element::Function(f) => self.setter_parameter_ty(f),
                                _ => None,
                            };
                        }
                        _ => {}
                    }
                }
                let rty = match self.expr(*recv).kind {
                    ExprKind::Super => self.super_ty_for(&n, true, Some(target)),
                    _ => {
                        let rty = self.type_of(*recv);
                        self.receiver_ty(*recv, rty)
                    }
                };
                if let Some(m) = self.access_member(Some(target), &rty.non_null(), &n, true) {
                    return Some(self.ctx.member_ty(&m));
                }
                // A setter of an applicable extension.
                self.extension_parameter_ty(&rty, &n, true, 0)
            }
            ExprKind::Index { target: recv, .. } => {
                let rty = self.type_of(*recv);
                let rty = self.receiver_ty(*recv, rty);
                let rty = self.operator_target_ty(target, *recv, rty, "[]=");
                match self
                    .ctx
                    .lookup_member(&rty.non_null(), "[]=", false, self.lib)
                {
                    Some(m) => match self.ctx.member_ty(&m) {
                        Ty::Fn { pos, .. } => pos.get(1).cloned(),
                        _ => None,
                    },
                    None => self.extension_parameter_ty(&rty, "[]=", false, 1),
                }
            }
            _ => None,
        }
    }

    /// The iterable of a `for`-in over a `dynamic` value, cast to
    /// `Iterable<dynamic>` (`Stream<dynamic>` for `await for`) as the CFE does.
    pub fn checked_iterable(&self, iterable: ExprId, js: Js, ty: Ty, stream: bool) -> (Js, Ty) {
        let class = if stream {
            self.ctx.stream_
        } else {
            self.ctx.iterable_
        };
        // A type variable promoted to another one has the members of that one.
        let promoted = match &ty {
            Ty::Param { .. } => self.promoted_bound(iterable),
            _ => None,
        };
        let receiver = promoted.as_ref().unwrap_or(&ty);
        let dynamic = self.ctx.resolve_param_bound(receiver).is_dynamic();
        match class {
            Some(class) if dynamic => {
                let target = Ty::iface_args(class, vec![Ty::Dynamic]);
                if self.checks.downcasts {
                    (self.as_cast(&js, &target), target)
                } else {
                    (self.trusted(&js, &target), ty)
                }
            }
            _ => (js, ty),
        }
    }

    /// The loop variable's value of a `for`-in: `value` cast to the declared
    /// type when the elements are `dynamic`.
    pub fn checked_loop_value(
        &mut self,
        iterable: ExprId,
        value: &str,
        element: &Ty,
        declared: &Ty,
    ) -> String {
        match self.written_function(iterable, &Js::prim(value.to_string())) {
            Some((function, _)) => function.at(P_ASSIGN).into_owned(),
            None => self.checked_element(value, element, declared),
        }
    }

    /// `value`, converted to `declared` when `element` is `dynamic`.
    fn checked_element(&self, value: &str, element: &Ty, declared: &Ty) -> String {
        if element.is_dynamic() && !declared.is_dynamic() {
            (self.implicit_cast(&Js::prim(value.to_string()), declared)).code
        } else {
            value.to_string()
        }
    }

    /// [`Self::checked_loop_value`] of a loop that writes the existing
    /// `target`. For a local, only by what the common inference recorded: its
    /// type here may be the promoted one.
    pub fn checked_target_value(
        &mut self,
        iterable: ExprId,
        target: ExprId,
        value: &str,
        element: &Ty,
    ) -> (Js, Ty) {
        if let Some(function) = self.written_function(iterable, &Js::prim(value.to_string())) {
            return function;
        }
        let mut value = value.to_string();
        if element.is_dynamic() {
            let local = matches!(
                self.common_resolution(target),
                Some(Resolved::Local(_) | Resolved::Parameter { .. })
            );
            let written = match self.common_write_type(target) {
                None if !local => self.target_ty(target),
                recorded => recorded,
            };
            if let Some(t) = written {
                value = self.checked_element(&value, element, &t);
            }
        }
        (Js::prim(value), element.clone())
    }

    /// The parameter type of the setter `f`.
    fn setter_parameter_ty(&self, f: dartforge_elements::model::FunctionElementId) -> Option<Ty> {
        let function = self.ctx.program.function(f);
        if function.kind == FunctionKind::ImplicitAccessor {
            return function.variable.map(|v| self.ctx.var_ty(v));
        }
        if function.kind != FunctionKind::Setter {
            return None;
        }
        let p = self.ctx.outline.functions[f.0 as usize]
            .parameters
            .first()?;
        Some(self.ctx.ty_of(p.ty))
    }

    /// The type of positional parameter `i` of the member `name` of the
    /// extension applicable to `recv_ty`, instantiated for it.
    fn extension_parameter_ty(
        &self,
        recv_ty: &Ty,
        name: &str,
        setter: bool,
        i: usize,
    ) -> Option<Ty> {
        let (_, fid, subst) = self.find_extension_member(recv_ty, name, setter)?;
        if setter && let Some(v) = self.ctx.program.function(fid).variable {
            return Some(self.ctx.var_ty(v).subst_prop(&subst));
        }
        let p = self.ctx.outline.functions[fid.0 as usize]
            .parameters
            .get(i)?;
        Some(self.ctx.ty_of(p.ty).subst(&subst))
    }

    /// Writes `v` to the local `sym`, the JavaScript variable `js`. A `late final`
    /// one takes a single value, and looks after the evaluation of `v`, which may
    /// be what gives it one.
    pub(crate) fn local_write(&mut self, sym: dartforge_intern::SymbolId, js: &str, v: &Js) -> Js {
        let empty = self
            .lookup_local(sym)
            .and_then(|l| l.late.filter(|_| l.late_final));
        let Some(empty) = empty else {
            return Js::new(format!("{js} = {}", v.at(P_ASSIGN)), P_ASSIGN);
        };
        self.m.use_sdk("_internal");
        let name = js::string_literal(self.ctx.late_name(self.name(sym)));
        let write = |v: &str| {
            format!(
                "{js} === {empty} ? {js} = {v} : dart.throw(new _internal.LateError.localAI({name}))"
            )
        };
        if crate::settled::inert(&v.code) {
            return Js::new(write(&v.code), P_COND).paren();
        }
        let t = self.temp();
        Js::new(format!("{t} = {}, {}", v.at(P_ASSIGN), write(&t)), P_COMMA).paren()
    }

    /// Assigns `v` to the target. Returns the expression (whose value is `v`).
    pub fn emit_assign_to(&mut self, target: ExprId, v: &Js, vty: &Ty) -> (Js, Ty) {
        if let Some(r) = self.assign_to_extension_type(target, v, vty) {
            return r;
        }
        let t = self.expr(target);
        match &t.kind {
            ExprKind::Identifier(n) => {
                let name = self.name(n.sym).to_string();
                match self.ident_target(n.sym, target) {
                    IdentTarget::Local(js, lty) => {
                        // Promotion by assignment: a `dynamic`/nullable local takes the value's type when compatible.
                        if lty.is_nullable()
                            && !lty.is_dynamic()
                            && self.ctx.fits_with_check(vty, &lty)
                            && !vty.is_dynamic()
                            && !matches!(vty, Ty::Null)
                        {
                            self.set_local_ty(n.sym, vty.clone());
                        } else if matches!(vty, Ty::Null) && lty.is_nullable() {
                            // keep it
                        }
                        (self.local_write(n.sym, &js, v), lty)
                    }
                    IdentTarget::ThisMember(m) => {
                        let this_ty = self.ctx.this_ty(m.class);
                        let m2 = self
                            .ctx
                            .lookup_member(&this_ty, &name, true, self.lib)
                            .unwrap_or(m);
                        if let Some(js) = self.inline_setter(&Js::prim("this"), &this_ty, &name, v)
                        {
                            return (js, self.ctx.member_ty(&m2));
                        }
                        let access = self.member_access(&this_ty, &name, true);
                        let v = if self.ctx.is_js_member_kind(&m2.kind) {
                            self.assert_interop(v.clone(), vty)
                        } else {
                            v.clone()
                        };
                        (
                            Js::new(format!("this{access} = {}", v.at(P_ASSIGN)), P_ASSIGN),
                            self.ctx.member_ty(&m2),
                        )
                    }
                    IdentTarget::ThisExt => {
                        let t = self
                            .class
                            .map(|c| self.ctx.this_ty(c))
                            .unwrap_or(Ty::Dynamic);
                        self.choose_extension(Some(target), &format!("{name}_="));
                        let found = self.find_extension_member(&t, &name, true);
                        self.forced_ext = None;
                        if let Some((ext, fid, subst)) = found {
                            return (
                                self.extension_set(ext, fid, &subst, &Js::prim("this"), v, vty),
                                vty.clone(),
                            );
                        }
                        (Js::prim("null"), Ty::Dynamic)
                    }
                    IdentTarget::ExtField(ext, field) => {
                        let e = self.ctx.program.extension(ext);
                        let lib_var = self.lib_var(e.library);
                        let ext_name = self.extension_js_name(ext);
                        if crate::module::extension_setter(self.ctx, ext, &name).is_some() {
                            let result = self.temp();
                            return (
                                Js::prim(format!(
                                    "({lib_var}[{}]({result} = {}), {result})",
                                    js::string_literal(&format!("{ext_name}|set#{name}")),
                                    v.at(P_ASSIGN)
                                )),
                                vty.clone(),
                            );
                        }
                        let target = self.extension_field_ref(ext, field);
                        (
                            Js::new(format!("{target} = {}", v.at(P_ASSIGN)), P_ASSIGN),
                            vty.clone(),
                        )
                    }
                    tgt @ (IdentTarget::ExtThisMember(_)
                    | IdentTarget::ExtMember(..)
                    | IdentTarget::ExtStatic(..)) => {
                        // A setter that only the object has, if it does.
                        if let Some(Resolved::Dynamic) = self.common_resolution(target) {
                            let this = Js::prim("$this");
                            let js = self.dynamic_property(&this, &name, Some(v));
                            return (js, vty.clone());
                        }
                        let t = self.extension_this.clone().unwrap_or(Ty::Dynamic);
                        // A static setter of the extension itself.
                        if let IdentTarget::ExtStatic(ext, _) = tgt {
                            let e = self.ctx.program.extension(ext);
                            if let Some(fid) = self
                                .ctx
                                .sym(&format!("{name}_="))
                                .and_then(|k| e.static_members.get(&k).copied())
                            {
                                let lib_var = self.lib_var(e.library);
                                let ext_name = self.extension_js_name(ext);
                                let result = self.temp();
                                let pty = self.ctx.outline.functions[fid.0 as usize]
                                    .parameters
                                    .first()
                                    .map(|p| self.ctx.ty_of(p.ty))
                                    .unwrap_or(Ty::Dynamic);
                                return (
                                    Js::prim(format!(
                                        "({lib_var}[{}]({result} = {}), {result})",
                                        js::string_literal(&format!("{ext_name}|set#{name}")),
                                        v.at(P_ASSIGN)
                                    )),
                                    pty,
                                );
                            }
                        }
                        // The extension's own setter is lexical.
                        if let IdentTarget::ExtMember(ext, _) = tgt {
                            self.forced_ext = Some(ExtensionAccess(ext, ExtensionSite::Lexical));
                        } else {
                            self.choose_extension(Some(target), &format!("{name}_="));
                        }
                        if self.forced_ext.is_some() {
                            let found = self.find_extension_member(&t, &name, true);
                            self.forced_ext = None;
                            if let Some((ext, fid, subst)) = found {
                                let recv = Js::prim("$this");
                                return (
                                    self.extension_set(ext, fid, &subst, &recv, v, vty),
                                    vty.clone(),
                                );
                            }
                        }
                        // A setter of the `on` type wins over another
                        // extension's.
                        let own = matches!(tgt, IdentTarget::ExtThisMember(_))
                            && self.ctx.lookup_member(&t, &name, true, self.lib).is_some();
                        if !own
                            && let Some((ext, fid, subst)) =
                                self.find_extension_member(&t, &name, true)
                        {
                            return (
                                self.extension_set(ext, fid, &subst, &Js::prim("$this"), v, vty),
                                vty.clone(),
                            );
                        }
                        // `$this` is the extension's receiver, not the
                        // class's `this`: a covariant field's write is checked.
                        if let Some(js) =
                            self.checked_field_write(None, &Js::prim("$this"), &t, &name, v)
                        {
                            return (js, Ty::Dynamic);
                        }
                        let access = self.member_access(&t, &name, true);
                        let recv = self.native_receiver(&Js::prim("$this"), &t, &name, true);
                        (
                            Js::new(
                                format!("{}{access} = {}", recv.at(P_PRIMARY), v.at(P_ASSIGN)),
                                P_ASSIGN,
                            ),
                            Ty::Dynamic,
                        )
                    }
                    IdentTarget::Static(c, mk) => {
                        let smk = self.ctx.declared_static(c, &name, true).unwrap_or(mk);
                        if let Some(target_js) = self.ctx.js_class_static_ref(c, smk, &name) {
                            let v = self.assert_interop(v.clone(), vty);
                            return (
                                Js::new(format!("{target_js} = {}", v.at(P_ASSIGN)), P_ASSIGN),
                                Ty::Dynamic,
                            );
                        }
                        let target_js = self.static_ref(c, &name, smk);
                        (
                            Js::new(format!("{target_js} = {}", v.at(P_ASSIGN)), P_ASSIGN),
                            Ty::Dynamic,
                        )
                    }
                    IdentTarget::Element(el) => {
                        let mut v = v.clone();
                        let js = match el {
                            Element::Variable(vid) if self.ctx.is_js_var(vid) => {
                                let var = self.ctx.program.variable(vid);
                                v = self.assert_interop(v, vty);
                                self.ctx.js_static_ref(
                                    None,
                                    var.library,
                                    &MemberKind::Field(vid),
                                    &name,
                                )
                            }
                            Element::Variable(vid) => {
                                let var = self.ctx.program.variable(vid);
                                format!("{}{}", self.lib_var(var.library), js::prop_access(&name))
                            }
                            Element::Function(fid) if self.ctx.is_js_member(fid) => {
                                let f = self.ctx.program.function(fid);
                                v = self.assert_interop(v, vty);
                                self.ctx.js_static_ref(
                                    None,
                                    f.library,
                                    &MemberKind::Setter(fid),
                                    &name,
                                )
                            }
                            Element::Function(fid) => {
                                let f = self.ctx.program.function(fid);
                                format!("{}{}", self.lib_var(f.library), js::prop_access(&name))
                            }
                            _ => js::ident(&name),
                        };
                        (
                            Js::new(format!("{js} = {}", v.at(P_ASSIGN)), P_ASSIGN),
                            Ty::Dynamic,
                        )
                    }
                    _ => (
                        Js::new(
                            format!("{} = {}", js::ident(&name), v.at(P_ASSIGN)),
                            P_ASSIGN,
                        ),
                        Ty::Dynamic,
                    ),
                }
            }
            ExprKind::Property {
                target: recv,
                name,
                null_aware,
            } => {
                let n = self.name(name.sym).to_string();
                // `Ext.x = v`: a static field or setter of the extension.
                if let Some(ext) = self.extension_name(*recv) {
                    let e = self.ctx.program.extension(ext);
                    let lib_var = self.lib_var(e.library);
                    let ext_name = self.extension_js_name(ext);
                    let setter = crate::module::extension_setter(self.ctx, ext, &n);
                    if let Some(vid) = self
                        .ctx
                        .extension_field(ext, name.sym)
                        .filter(|_| setter.is_none())
                    {
                        let target = self.extension_field_ref(ext, vid);
                        return (
                            Js::new(format!("{target} = {}", v.at(P_ASSIGN)), P_ASSIGN),
                            self.ctx.var_ty(vid),
                        );
                    }
                    let result = self.temp();
                    return (
                        Js::prim(format!(
                            "({lib_var}[{}]({result} = {}), {result})",
                            js::string_literal(&format!("{ext_name}|set#{n}")),
                            v.at(P_ASSIGN)
                        )),
                        vty.clone(),
                    );
                }
                // Static through a class/prefix.
                if let Some((target_js, interop)) = self.try_static_lvalue(*recv, &n) {
                    let v = if interop {
                        self.assert_interop(v.clone(), vty)
                    } else {
                        v.clone()
                    };
                    return (
                        Js::new(format!("{target_js} = {}", v.at(P_ASSIGN)), P_ASSIGN),
                        Ty::Dynamic,
                    );
                }
                if let ExprKind::Super = self.expr(*recv).kind {
                    let sup_ty = self.super_ty_for(&n, true, Some(target));
                    let access = self.member_access(&sup_ty, &n, true);
                    if self.super_field_storage(&n) {
                        return (
                            Js::new(format!("this{access} = {}", v.at(P_ASSIGN)), P_ASSIGN),
                            Ty::Dynamic,
                        );
                    }
                    return (self.super_write(&access, v), Ty::Dynamic);
                }
                let (rjs, rty, mut guards) = self.emit_target(*recv);
                let (recv_js, recv_ty) = if *null_aware {
                    let t = self.temp();
                    guards.push(Guard {
                        temp: t.clone(),
                        init: rjs.code,
                    });
                    (Js::prim(t), rty.non_null())
                } else {
                    (rjs, rty)
                };
                self.choose_extension(Some(target), &format!("{n}_="));
                // `Ext(x).b = v`: the explicit extension's setter.
                if self.forced_ext.is_some() {
                    let found = self.find_extension_member(&recv_ty, &n, true);
                    self.forced_ext = None;
                    if let Some((ext, fid, subst)) = found {
                        let js = self.extension_set(ext, fid, &subst, &recv_js, v, vty);
                        return (self.wrap_guards(js, guards), vty.clone());
                    }
                }
                let setter = self.access_member(Some(target), &recv_ty, &n, true);
                let js = if recv_ty.is_dynamic() || setter.is_none() {
                    if let Some((ext, fid, subst)) = self.find_extension_member(&recv_ty, &n, true)
                    {
                        self.extension_set(ext, fid, &subst, &recv_js, v, vty)
                    } else if let Ty::Record { .. } = recv_ty {
                        Js::new(
                            format!(
                                "{}{} = {}",
                                recv_js.at(P_PRIMARY),
                                js::prop_access(&n),
                                v.at(P_ASSIGN)
                            ),
                            P_ASSIGN,
                        )
                    } else {
                        self.dynamic_property(&recv_js, &n, Some(v))
                    }
                } else if let Some(js) = self.inline_setter(&recv_js, &recv_ty, &n, v) {
                    js
                } else if let Some(js) =
                    self.checked_field_write(Some(*recv), &recv_js, &recv_ty, &n, v)
                {
                    js
                } else {
                    let access = self.member_access(&recv_ty, &n, true);
                    let recv_js = self.native_receiver(&recv_js, &recv_ty, &n, true);
                    let interop = setter.is_some_and(|m| self.ctx.is_js_member_kind(&m.kind));
                    let v = if interop {
                        self.assert_interop(v.clone(), vty)
                    } else {
                        v.clone()
                    };
                    Js::new(
                        format!("{}{access} = {}", recv_js.at(P_PRIMARY), v.at(P_ASSIGN)),
                        P_ASSIGN,
                    )
                };
                (self.wrap_guards(js, guards), vty.clone())
            }
            ExprKind::Index {
                target: recv,
                index,
                null_aware,
            } => {
                let (rjs, rty, mut guards) = self.emit_target(*recv);
                let rty = self.operator_target_ty(target, *recv, rty, "[]=");
                let (recv_js, recv_ty) = if *null_aware {
                    let t = self.temp();
                    guards.push(Guard {
                        temp: t.clone(),
                        init: rjs.code,
                    });
                    (Js::prim(t), rty.non_null())
                } else {
                    (rjs, rty)
                };
                self.choose_extension(Some(target), "[]=");
                let ijs = self.emit_index_operand(*index, &recv_ty, "[]=");
                let discarded = self.discarded_index_target == Some(target);
                let js = self.emit_index_set_with(&recv_js, &recv_ty, &ijs, v, discarded);
                (self.wrap_guards(js, guards), vty.clone())
            }
            ExprKind::Parenthesized(inner) => self.emit_assign_to(*inner, v, vty),
            ExprKind::CascadeTarget => (Js::prim("null"), Ty::Dynamic),
            _ => {
                let (js, _) = self.emit_expr(target, None);
                (
                    Js::new(format!("{} = {}", js.code, v.at(P_ASSIGN)), P_ASSIGN),
                    Ty::Dynamic,
                )
            }
        }
    }

    /// Write to an instance member of an extension type (`x.s = v`, `s = v`
    /// in the body, `x[i] = v`), when the common resolution of the target
    /// points to one.
    fn assign_to_extension_type(&mut self, target: ExprId, v: &Js, vty: &Ty) -> Option<(Js, Ty)> {
        let (owner, MemberRef::Function(f)) = self.ext_type_member(target)? else {
            return None;
        };
        let fe = self.ctx.program.function(f);
        let name = self.name(fe.name).trim_end_matches("_=").to_string();
        match &self.expr(target).kind {
            ExprKind::Identifier(_) => {
                let setter = if fe.kind == FunctionKind::Setter {
                    f
                } else {
                    self.ext_type_setter(owner, &name)?
                };
                Some(self.ext_type_write(&Js::prim("$this"), None, owner, setter, v, vty))
            }
            ExprKind::Property {
                target: recv,
                null_aware,
                ..
            } => {
                let setter = if fe.kind == FunctionKind::Setter {
                    f
                } else {
                    self.ext_type_setter(owner, &name)?
                };
                let (rjs, _, mut guards) = self.emit_target(*recv);
                let recv_js = if *null_aware {
                    let t = self.temp();
                    guards.push(Guard {
                        temp: t.clone(),
                        init: rjs.code,
                    });
                    Js::prim(t)
                } else {
                    rjs
                };
                let (js, ty) = self.ext_type_write(&recv_js, Some(*recv), owner, setter, v, vty);
                Some((self.wrap_guards(js, guards), ty))
            }
            ExprKind::Index {
                target: recv,
                index,
                null_aware,
            } if name == "[]=" => {
                let (rjs, _, mut guards) = self.emit_target(*recv);
                let recv_js = if *null_aware {
                    let t = self.temp();
                    guards.push(Guard {
                        temp: t.clone(),
                        init: rjs.code,
                    });
                    Js::prim(t)
                } else {
                    rjs
                };
                let ctx_i = self.ext_type_param(Some(*recv), owner, f, 0);
                let (ijs, _) = self.emit_expr(*index, ctx_i.as_ref());
                let t = self.temp();
                let assign = Js::new(format!("{t} = {}", v.at(P_ASSIGN)), P_ASSIGN);
                let (call, _) =
                    self.ext_type_operator(&recv_js, Some(*recv), owner, f, &[ijs, assign]);
                let js = Js::new(format!("({}, {t})", call.code), P_PRIMARY);
                Some((self.wrap_guards(js, guards), vty.clone()))
            }
            _ => None,
        }
    }

    fn try_static_lvalue(&mut self, recv: ExprId, name: &str) -> Option<(String, bool)> {
        match self.type_name(recv) {
            Some(Element::Class(c)) => return self.class_static_lvalue(c, name),
            // `Alias.x = v`: the static of the class the alias denotes.
            Some(Element::Typedef(td)) => {
                let (c, _, _) = self.alias_creation(td)?;
                return self.class_static_lvalue(c, name);
            }
            _ => {}
        }
        let t = self.expr(recv);
        match &t.kind {
            ExprKind::Identifier(id) => match self.ident_target(id.sym, recv) {
                IdentTarget::Prefix(p) => {
                    let sym = self.ctx.sym(name)?;
                    let b = self
                        .ctx
                        .program
                        .lookup_prefixed_in_unit(self.unit, p, sym)?;
                    match b.setter.or(b.getter)? {
                        Element::Variable(vid) if self.ctx.is_js_var(vid) => {
                            let var = self.ctx.program.variable(vid);
                            Some((
                                self.ctx.js_static_ref(
                                    None,
                                    var.library,
                                    &MemberKind::Field(vid),
                                    name,
                                ),
                                true,
                            ))
                        }
                        Element::Variable(vid) => {
                            let var = self.ctx.program.variable(vid);
                            Some((
                                format!("{}{}", self.lib_var(var.library), js::prop_access(name)),
                                false,
                            ))
                        }
                        Element::Function(fid) if self.ctx.is_js_member(fid) => {
                            let f = self.ctx.program.function(fid);
                            Some((
                                self.ctx.js_static_ref(
                                    None,
                                    f.library,
                                    &MemberKind::Setter(fid),
                                    name,
                                ),
                                true,
                            ))
                        }
                        Element::Function(fid) => {
                            let f = self.ctx.program.function(fid);
                            Some((
                                format!("{}{}", self.lib_var(f.library), js::prop_access(name)),
                                false,
                            ))
                        }
                        _ => None,
                    }
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// The static field or setter `name` of the class `c` (or of a superclass),
    /// as an lvalue.
    fn class_static_lvalue(&mut self, c: ClassId, name: &str) -> Option<(String, bool)> {
        let mut cur = Some(c);
        while let Some(k) = cur {
            if let Some(mk) = self
                .ctx
                .declared_static(k, name, true)
                .or_else(|| self.ctx.declared_static(k, name, false))
            {
                if let Some(js) = self.ctx.js_class_static_ref(k, mk, name) {
                    return Some((js, true));
                }
                return Some((self.static_ref(k, name, mk), false));
            }
            cur = self.ctx.superclass_of(k);
        }
        None
    }

    /// `recv[i] = v`; the expression evaluates to `v`.
    pub fn emit_index_set(&mut self, recv: &Js, recv_ty: &Ty, idx: &Js, v: &Js) -> Js {
        self.emit_index_set_with(recv, recv_ty, idx, v, false)
    }

    /// [`Self::emit_index_set`]; `discarded` when the assignment's value is
    /// not used.
    ///
    /// Production: the call itself keeps the order, `R[m](I, t = V), t`
    /// (`R[m](I, V)` when the value is discarded). JavaScript evaluates the
    /// receiver, reads the method, then the index and the value: the method
    /// read before `I` and `V` can only differ for a `null` receiver, which a
    /// non-nullable static type (the only one that gets here; `dynamic` goes
    /// through `dsend`, whose arguments are evaluated in order too) rules out.
    /// A receiver variable reassigned by `I` or `V` still receives the call
    /// (the old value was read first). `DARTFORGE_JSPROD_COMPACT_INDEX_SET=0`
    /// keeps every operand in a temporary.
    pub fn emit_index_set_with(
        &mut self,
        recv: &Js,
        recv_ty: &Ty,
        idx: &Js,
        v: &Js,
        discarded: bool,
    ) -> Js {
        if let Some(js) = self.trusted_index_set(recv, recv_ty, idx, v) {
            return js;
        }
        let dynamic = recv_ty.is_dynamic() && self.forced_ext.is_none();
        let member = if !dynamic && self.forced_ext.is_none() {
            self.lookup_member_here(recv_ty, "[]=", false)
        } else {
            None
        };
        let extension = if !dynamic && member.is_none() {
            let found = self.find_extension_member(recv_ty, "[]=", false);
            self.forced_ext = None;
            found
        } else {
            None
        };
        if member
            .as_ref()
            .is_some_and(|m| self.ctx.is_js_member_kind(&m.kind))
            || extension
                .as_ref()
                .is_some_and(|(_, f, _)| self.ctx.is_js_member(*f))
        {
            return Self::js_index_set(recv, idx, v);
        }
        if self.ctx.production()
            && dartforge_elements::env_switch!("DARTFORGE_JSPROD_COMPACT_INDEX_SET")
                .is_none_or(|x| x != "0")
        {
            let (value, tail) = if discarded {
                (v.at(P_ASSIGN).into_owned(), None)
            } else {
                let t = self.temp();
                (format!("{t} = {}", v.at(P_ASSIGN)), Some(t))
            };
            let index = idx.at(P_ASSIGN).into_owned();
            let recv_js = recv.at(P_PRIMARY).into_owned();
            let call = if dynamic {
                format!(
                    "dart.dsend({}, '_set', [{index}, {value}])",
                    recv.at(P_ASSIGN)
                )
            } else if member.is_some() {
                let access = self.member_access(recv_ty, "[]=", false);
                self.operator_call(&recv_js, &access, &[index, value])
            } else if let Some((ext, _, subst)) = extension {
                let e = self.ctx.program.extension(ext);
                let lib_var = self.lib_var(e.library);
                let ext_name = self.extension_js_name(ext);
                let mut args = self.ext_type_args(ext, &subst);
                args.extend([recv.at(P_ASSIGN).into_owned(), index, value]);
                format!(
                    "{lib_var}[{}]({})",
                    js::string_literal(&format!("{ext_name}|[]=")),
                    args.join(", ")
                )
            } else {
                format!(
                    "dart.dsend({}, '_set', [{index}, {value}])",
                    recv.at(P_ASSIGN)
                )
            };
            return match tail {
                None => Js::prim(call),
                Some(t) => Js::new(format!("{call}, {t}"), P_COMMA).paren(),
            };
        }
        // An identifier is cheap to read, but its binding can change while the
        // index or RHS runs. Snapshot both operands before evaluating the RHS.
        let mut parts = Vec::new();
        let recv_js = if matches!(recv.code.as_str(), "this" | "super") {
            recv.code.clone()
        } else {
            let t = self.temp();
            parts.push(format!("{t} = {}", recv.code));
            t
        };
        let index = self.temp();
        parts.push(format!("{index} = {}", idx.code));
        let value = self.temp();
        parts.push(format!("{value} = {}", v.code));
        let call = if dynamic {
            format!("dart.dsend({recv_js}, '_set', [{index}, {value}])")
        } else if member.is_some() {
            let access = self.member_access(recv_ty, "[]=", false);
            self.operator_call(&recv_js, &access, &[index, value.clone()])
        } else if let Some((ext, _, subst)) = extension {
            let e = self.ctx.program.extension(ext);
            let lib_var = self.lib_var(e.library);
            let ext_name = self.extension_js_name(ext);
            let mut args = self.ext_type_args(ext, &subst);
            args.extend([recv_js, index, value.clone()]);
            format!(
                "{lib_var}[{}]({})",
                js::string_literal(&format!("{ext_name}|[]=")),
                args.join(", ")
            )
        } else {
            format!("dart.dsend({recv_js}, '_set', [{index}, {value}])")
        };
        parts.push(call);
        // Assignment expressions yield the RHS, regardless of setter return.
        parts.push(value);
        Js::new(parts.join(", "), P_COMMA).paren()
    }

    /// `r[i] = v` with trusted index bounds (`-O4`, `dart2js:index-bounds:trust`)
    /// and without parameter checks in the SDK (`-O3` up: `JSArray.[]=` and
    /// the typed arrays' do not check the value against the element type),
    /// on a receiver the world proves an indexable primitive: the JavaScript
    /// element write. A typed array has nothing else to check; a `JSArray`
    /// keeps the unmodifiable-list check (`immutable$list`, which the const
    /// lists carry), through its own `checkMutable` when it is set. The
    /// receiver is read twice only when it is a name or `this`; the check
    /// runs before the index and the value, so they must have no effects
    /// (otherwise everything goes through temporaries, in order). A value that
    /// reads a property, maybe a getter, is evaluated before the check.
    /// `DARTFORGE_JSPROD_INDEX_SET=0` keeps the call.
    fn trusted_index_set(&mut self, recv: &Js, recv_ty: &Ty, idx: &Js, v: &Js) -> Option<Js> {
        if self.checks.index_bounds
            || self.forced_ext.is_some()
            || crate::checks::Checks::level_default(self.ctx).parameters
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_INDEX_SET")
                .is_some_and(|v| v == "0")
        {
            return None;
        }
        let class = self.indexable_receiver(recv_ty)?;
        let filter = self.ctx.filter?;
        if filter.typed_array_class(class) {
            return Some(Js::new(
                format!(
                    "{}[{}] = {}",
                    recv.at(P_PRIMARY),
                    idx.at(P_ASSIGN),
                    v.at(P_ASSIGN)
                ),
                P_ASSIGN,
            ));
        }
        let check = |r: &str, me: &mut Self| {
            format!(
                "{r}.immutable$list && {r}[{}](\"indexed set\")",
                me.dartx("checkMutable")
            )
        };
        if is_simple(&recv.code) && crate::settled::reads_no_property(&idx.code) {
            let r = recv.code.clone();
            if crate::settled::reads_no_property(&v.code) {
                let c = check(&r, self);
                return Some(
                    Js::new(
                        format!("{c}, {r}[{}] = {}", idx.at(P_ASSIGN), v.at(P_ASSIGN)),
                        P_COMMA,
                    )
                    .paren(),
                );
            }
            if is_pure_operand(&v.code) && self.settled(&recv.code) && self.settled(&idx.code) {
                let x = self.temp();
                let c = check(&r, self);
                return Some(
                    Js::new(
                        format!(
                            "{x} = {}, {c}, {r}[{}] = {x}",
                            v.at(P_ASSIGN),
                            idx.at(P_ASSIGN)
                        ),
                        P_COMMA,
                    )
                    .paren(),
                );
            }
        }
        let (r, i, x) = (self.temp(), self.temp(), self.temp());
        let c = check(&r, self);
        Some(
            Js::new(
                format!(
                    "{r} = {}, {i} = {}, {x} = {}, {c}, {r}[{i}] = {x}",
                    recv.at(P_ASSIGN),
                    idx.at(P_ASSIGN),
                    v.at(P_ASSIGN)
                ),
                P_COMMA,
            )
            .paren(),
        )
    }

    /// The receiver of a compound assignment, evaluated once: in the guard when
    /// the last access is null-aware, else in the prefix that goes with the read.
    fn compound_receiver(&mut self, receiver: Js, null_aware: bool) -> String {
        if matches!(receiver.code.as_str(), "this" | "super") {
            return receiver.code;
        }
        let temp = self.temp();
        if null_aware {
            self.compound_guards.push(Guard {
                temp: temp.clone(),
                init: receiver.code,
            });
        } else {
            self.pending_prefix
                .push(format!("{temp} = {}", receiver.code));
        }
        temp
    }

    /// `x op= v`, `++x`, `x++`.
    /// `node` is the compound assignment or the `++`/`--`: the common
    /// resolution of the operator is recorded on it.
    fn emit_compound(
        &mut self,
        target: ExprId,
        bop: BinaryOp,
        value: Option<ExprId>,
        literal: Option<i64>,
        prefix: bool,
        node: ExprId,
    ) -> (Js, Ty) {
        // `a?.b op= v`, `a?.b[i]++`: the null-aware receivers short-circuit
        // the whole read-modify-write.
        let saved = std::mem::take(&mut self.compound_guards);
        // The receiver that an outer `x[i] op= v` has emitted waits for its index,
        // and is not of the `i++` inside, which may not run.
        let outer = std::mem::take(&mut self.pending_prefix);
        let (js, ty) = self.emit_compound_inner(target, bop, value, literal, prefix, node);
        self.pending_prefix = outer;
        let guards = std::mem::replace(&mut self.compound_guards, saved);
        if guards.is_empty() {
            return (js, ty);
        }
        (self.wrap_guards(js, guards), ty.with_nullable(true))
    }

    /// The read of a compound assignment to `target`, when it writes through a
    /// top-level setter or a static one of the extension around it. The common
    /// resolution of the target is the setter's (JS40).
    fn compound_getter(&mut self, target: ExprId) -> Option<(Js, Ty)> {
        if let ExprKind::Identifier(name) = &self.expr(target).kind
            && let IdentTarget::ExtStatic(extension, written) = self.ident_target(name.sym, target)
        {
            if self.ctx.program.function(written).kind != FunctionKind::Setter {
                return None;
            }
            let name = self.name(name.sym).to_string();
            return self.extension_static_get(extension, &name);
        }
        let (getter, name) = self.top_level_getter(target)?;
        Some(self.emit_element_get(getter, &name))
    }

    /// The getter, or variable, that a compound assignment to the top-level name
    /// `target` (`x` or `prefix.x`) reads when it writes through a setter: it
    /// may be another library's.
    fn top_level_getter(&self, target: ExprId) -> Option<(Element, String)> {
        let program = self.ctx.program;
        let (sym, binding) = match &self.expr(target).kind {
            ExprKind::Identifier(name) => {
                let IdentTarget::Element(written) = self.ident_target(name.sym, target) else {
                    return None;
                };
                let binding = program.lookup_in_unit(self.unit, name.sym)?;
                if binding.setter != Some(written) {
                    return None;
                }
                (name.sym, binding)
            }
            ExprKind::Property {
                target: prefix,
                name,
                ..
            } => {
                let ExprKind::Identifier(id) = &self.expr(*prefix).kind else {
                    return None;
                };
                let IdentTarget::Prefix(prefix) = self.ident_target(id.sym, *prefix) else {
                    return None;
                };
                let binding = program.lookup_prefixed_in_unit(self.unit, prefix, name.sym)?;
                (name.sym, binding)
            }
            _ => return None,
        };
        let Some(Element::Function(setter)) = binding.setter else {
            return None;
        };
        if program.function(setter).kind != FunctionKind::Setter {
            return None;
        }
        Some((binding.getter?, self.name(sym).to_string()))
    }

    /// The write of `recv.name op= v` through the member of the object, or of
    /// the extension that applies to it.
    fn compound_property_write(
        &mut self,
        target: ExprId,
        recv_e: ExprId,
        recv: &str,
        recv_ty: &Ty,
        name: &str,
        v: &Js,
    ) -> Js {
        let this = Js::prim(recv);
        if recv_ty.is_dynamic()
            || self
                .access_member(Some(target), recv_ty, name, true)
                .is_none()
        {
            // An extension's setter (the read already went through its getter,
            // `emit_member_get`), as in a simple assignment.
            if let Some((ext, fid, subst)) = self.find_extension_member(recv_ty, name, true) {
                return self.extension_set(ext, fid, &subst, &this, v, &Ty::Dynamic);
            }
            return self.dynamic_property(&this, name, Some(v));
        }
        if let Some(js) = self.inline_setter(&this, recv_ty, name, v) {
            return js;
        }
        if let Some(js) = self.checked_field_write(Some(recv_e), &this, recv_ty, name, v) {
            return js;
        }
        let access = self.member_access(recv_ty, name, true);
        let recv = self.native_receiver(&this, recv_ty, name, true);
        Js::new(
            format!("{}{access} = {}", recv.at(P_PRIMARY), v.at(P_ASSIGN)),
            P_ASSIGN,
        )
    }

    /// The write of `recv[index] op= v` through the operator of the object, or
    /// of the extension chosen (`forced_ext`). `cast` is the type that the index
    /// is converted to again.
    fn compound_index_write(
        &mut self,
        recv: &str,
        recv_ty: &Ty,
        index: &str,
        cast: &Option<Ty>,
        discarded: bool,
        v: &Js,
    ) -> Js {
        let recv = Js::prim(recv);
        let idx = Js::prim(index);
        let Some(to) = cast else {
            return self.emit_index_set(&recv, recv_ty, &idx, v);
        };
        // An argument of the call, and so before the value; a value that is used
        // was computed before the call.
        let idx = self.implicit_cast(&idx, to);
        if discarded {
            return self.emit_index_set(&recv, recv_ty, &idx, v);
        }
        let t = self.temp();
        let kept = Js::prim(t.clone());
        let set = self.emit_index_set_with(&recv, recv_ty, &idx, &kept, true);
        let code = format!("{t} = {}, {}, {t}", v.at(P_ASSIGN), set.code);
        Js::new(code, P_COMMA).paren()
    }

    /// The type of the value that a compound assignment reads from `target`, a local:
    /// the scope of the emitter has the type declared, or that of the first value. That
    /// of a type variable promoted to an intersection is the promoted one, as in
    /// [`Self::receiver_ty`].
    fn compound_read_type(&self, target: ExprId) -> Option<Ty> {
        let unit = self.ctx.bodies.units.get(self.unit.0 as usize)?;
        let mut read = *unit.compound_reads.get(&target)?;
        if let dartforge_types::table::Type::Intersection { bound, .. } = self.ctx.table.get(read) {
            read = *bound;
        }
        self.common_ty_in_scope(read)
    }

    fn emit_compound_inner(
        &mut self,
        target: ExprId,
        bop: BinaryOp,
        value: Option<ExprId>,
        literal: Option<i64>,
        prefix: bool,
        node: ExprId,
    ) -> (Js, Ty) {
        // Read the target once, with temps for receivers/indices.
        let t = self.expr(target);
        let (read, read_ty, write): (Js, Ty, AssignmentWriter<'m, 'a>) = match &t.kind {
            ExprKind::Identifier(_) | ExprKind::Parenthesized(_) => {
                let this = Js::prim("$this");
                let extension_read = match (self.other_ext_type_accessor(target), &t.kind) {
                    (Some(Some((c, m))), _) => Some(self.ext_type_read(&this, None, c, m)),
                    // The extension type's setter, and the getter of a type that
                    // it implements.
                    (Some(None), ExprKind::Identifier(name))
                        if self.ext_type_member(target).is_some() =>
                    {
                        let ty = self.extension_this.clone().unwrap_or(Ty::Dynamic);
                        let name = self.name(name.sym).to_string();
                        Some(self.emit_compound_read(&this, &ty, &name, None))
                    }
                    _ => None,
                };
                let (r, rt) = match extension_read.or_else(|| self.compound_getter(target)) {
                    Some(read) => read,
                    None => self.emit_expr(target, None),
                };
                let rt = match self.compound_read_type(target) {
                    Some(read) => read,
                    None => self.receiver_ty(target, rt),
                };
                let tgt = target;
                (
                    r,
                    rt,
                    Box::new(move |s: &mut Self, v: &Js| s.emit_assign_to(tgt, v, &Ty::Dynamic).0),
                )
            }
            ExprKind::Property {
                target: recv,
                name,
                null_aware,
            } if self.compound_on_ext_type(target) => {
                // Extension type getter and setter: the receiver is evaluated once.
                // One of the two may be of a type that the extension type
                // implements, and that one is the object's.
                let written = self.ext_type_member(target);
                let n = self.name(name.sym).to_string();
                let recv_e = *recv;
                let (rjs, rty, guards) = self.emit_target(recv_e);
                self.compound_guards.extend(guards);
                let rty = if *null_aware { rty.non_null() } else { rty };
                let recv_js = self.compound_receiver(rjs, *null_aware);
                let this = Js::prim(recv_js.clone());
                let read = self.other_ext_type_accessor(target).unwrap_or(written);
                let (r, rt) = match read {
                    Some((c, getter)) => self.ext_type_read(&this, Some(recv_e), c, getter),
                    None => self.emit_compound_read(&this, &rty, &n, Some(recv_e)),
                };
                (
                    r,
                    rt,
                    Box::new(move |s: &mut Self, v: &Js| {
                        let Some((owner, _)) = written else {
                            return s
                                .compound_property_write(target, recv_e, &recv_js, &rty, &n, v);
                        };
                        match s.ext_type_setter(owner, &n) {
                            Some(f) => {
                                let recv = Js::prim(recv_js.clone());
                                s.ext_type_write(&recv, Some(recv_e), owner, f, v, &Ty::Dynamic)
                                    .0
                            }
                            None => v.clone(),
                        }
                    }),
                )
            }
            ExprKind::Index {
                target: recv,
                index,
                null_aware,
            } if self.compound_on_ext_type(target) => {
                // `x[i] op= v` with an extension type's `[]`/`[]=`. One of the two
                // may be of a type that the extension type implements, and that
                // one is the object's.
                let recv_e = *recv;
                let (rjs, rty, guards) = self.emit_target(recv_e);
                self.compound_guards.extend(guards);
                let rty = if *null_aware { rty.non_null() } else { rty };
                let recv_js = self.compound_receiver(rjs, *null_aware);
                let operator = |s: &Self, owner: ClassId, op: &str| {
                    s.ext_type_operator_fn(owner, op).map(|f| (owner, f))
                };
                let read_owner = self.ext_type_member(target).map(|(c, _)| c);
                let read_op = read_owner.and_then(|c| operator(self, c, "[]"));
                let write_op = match self.other_ext_type_accessor(target) {
                    Some(other) => other.and_then(|(c, _)| operator(self, c, "[]=")),
                    None => read_owner.and_then(|c| operator(self, c, "[]=")),
                };
                // The signature of an accessor of the object is the one of the type
                // that the extension type implements, and not the one of the
                // representation.
                let ctx_i = match read_op {
                    Some((c, f)) => self.ext_type_param(Some(recv_e), c, f, 0),
                    None => self.index_context(*index, &rty, "[]"),
                };
                let written = match write_op {
                    Some((c, f)) => self.ext_type_param(Some(recv_e), c, f, 0),
                    None => self.index_write_ty(*index, &rty, ctx_i.as_ref()),
                };
                let unread = self.discarded_index_target == Some(target);
                let first = unread && bop != BinaryOp::IfNull;
                let at = self.emit_compound_index(*index, ctx_i, written, first);
                // `x[i]++` gives the value read, and not the one written.
                let discarded = !prefix || unread;
                let this = Js::prim(recv_js.clone());
                let get_at = Js::prim(at.read.clone());
                let (r, rt) = match read_op {
                    Some((c, f)) => self.ext_type_operator(&this, Some(recv_e), c, f, &[get_at]),
                    None => self.emit_index_read(&this, &rty, &get_at, target, recv_e),
                };
                (
                    r,
                    rt,
                    Box::new(move |s: &mut Self, v: &Js| {
                        s.write_at(&at, discarded, v, |s, idx_js, v| match write_op {
                            Some((write_owner, f)) => {
                                let t = s.temp();
                                let assign = Js::new(format!("{t} = {}", v.at(P_ASSIGN)), P_ASSIGN);
                                let mut idx = Js::prim(idx_js);
                                // As for the other receivers, below.
                                let mut first = None;
                                let mut value = assign;
                                if let Some(to) = &at.cast {
                                    idx = s.implicit_cast(&idx, to);
                                    if !discarded {
                                        first = Some(std::mem::replace(
                                            &mut value,
                                            Js::prim(t.clone()),
                                        ));
                                    }
                                }
                                let (call, _) = s.ext_type_operator(
                                    &Js::prim(recv_js.clone()),
                                    Some(recv_e),
                                    write_owner,
                                    f,
                                    &[idx, value],
                                );
                                let first =
                                    first.map_or(String::new(), |a| format!("{}, ", a.code));
                                Js::new(format!("({first}{}, {t})", call.code), P_PRIMARY)
                            }
                            None => s.compound_index_write(
                                &recv_js, &rty, idx_js, &at.cast, discarded, v,
                            ),
                        })
                    }),
                )
            }
            ExprKind::Property {
                target: recv,
                name,
                null_aware,
            } => {
                let n = self.name(name.sym).to_string();
                if let Some(ext) = self.extension_name(*recv) {
                    // `Ext.x op= v`: a static field or accessor of the extension.
                    let (r, rt) = self
                        .extension_static_get(ext, &n)
                        .unwrap_or_else(|| (Js::prim("null"), Ty::Dynamic));
                    (
                        r,
                        rt,
                        Box::new(move |s: &mut Self, v: &Js| {
                            s.emit_assign_to(target, v, &Ty::Dynamic).0
                        }),
                    )
                } else if let Some((sjs, interop)) = self.try_static_lvalue(*recv, &n) {
                    let getter = self.compound_getter(target).or_else(|| {
                        interop
                            .then(|| self.try_static_property(*recv, &n))
                            .flatten()
                    });
                    let (read, rt) = match getter {
                        Some(read) => read,
                        None => (Js::prim(sjs.clone()), self.type_of(target)),
                    };
                    (
                        read,
                        rt,
                        Box::new(move |_s: &mut Self, v: &Js| {
                            Js::new(format!("{sjs} = {}", v.at(P_ASSIGN)), P_ASSIGN)
                        }),
                    )
                } else if let ExprKind::Super = self.expr(*recv).kind {
                    let sup_ty = self.super_ty_for(&n, false, Some(target));
                    let m = self.ctx.lookup_member(&sup_ty, &n, false, self.lib);
                    let rt = m.map(|m| self.ctx.member_ty(&m)).unwrap_or(Ty::Dynamic);
                    let get = self.member_access(&sup_ty, &n, false);
                    let set = self.member_access(&sup_ty, &n, true);
                    let storage = self.super_field_storage(&n);
                    let read = if storage {
                        format!("this{get}")
                    } else {
                        self.super_read(&get)
                    };
                    (
                        Js::prim(read),
                        rt,
                        Box::new(move |s: &mut Self, v: &Js| {
                            if storage {
                                return Js::new(
                                    format!("this{set} = {}", v.at(P_ASSIGN)),
                                    P_ASSIGN,
                                );
                            }
                            s.super_write(&set, v)
                        }),
                    )
                } else {
                    let (rjs, rty, guards) = self.emit_target(*recv);
                    self.compound_guards.extend(guards);
                    let rty = if *null_aware { rty.non_null() } else { rty };
                    let recv_js = self.compound_receiver(rjs, *null_aware);
                    // `Ext(x).b op= v`: the read and the write go through the
                    // explicit extension.
                    let explicit = self.forced_ext;
                    self.choose_extension(Some(target), &format!("{n}_="));
                    let forced = self.forced_ext;
                    self.forced_ext = explicit.or_else(|| self.compound_extension(target));
                    let object = Js::prim(recv_js.clone());
                    let (r, rt) = self.emit_compound_read(&object, &rty, &n, Some(*recv));
                    let recv_ty2 = rty.clone();
                    let recv_e2 = *recv;
                    let n2 = n.clone();
                    (
                        r,
                        rt,
                        Box::new(move |s: &mut Self, v: &Js| {
                            if forced.is_some() {
                                s.forced_ext = forced;
                                let found = s.find_extension_member(&recv_ty2, &n2, true);
                                s.forced_ext = None;
                                if let Some((ext, fid, subst)) = found {
                                    return s.extension_set(
                                        ext,
                                        fid,
                                        &subst,
                                        &Js::prim(recv_js.clone()),
                                        v,
                                        &Ty::Dynamic,
                                    );
                                }
                            }
                            s.compound_property_write(target, recv_e2, &recv_js, &recv_ty2, &n2, v)
                        }),
                    )
                }
            }
            ExprKind::Index {
                target: recv,
                index,
                null_aware,
            } => {
                let (rjs, rty, guards) = self.emit_target(*recv);
                self.compound_guards.extend(guards);
                let rty = if *null_aware { rty.non_null() } else { rty };
                let rty2 = self.operator_target_ty(target, *recv, rty.clone(), "[]=");
                let rty = self.operator_target_ty(target, *recv, rty, "[]");
                let recv_js = self.compound_receiver(rjs, *null_aware);
                let explicit = self.forced_ext;
                let forced = explicit.or_else(|| self.compound_extension(target));
                let reading = explicit.or_else(|| self.operator_extension(target));
                self.forced_ext = reading;
                let read = self.index_context(*index, &rty, "[]");
                self.forced_ext = forced;
                let written = self.index_write_ty(*index, &rty2, read.as_ref());
                self.forced_ext = reading;
                let unread = self.discarded_index_target == Some(target);
                let first = unread && bop != BinaryOp::IfNull;
                let at = self.emit_compound_index(*index, read, written, first);
                let object = Js::prim(recv_js.clone());
                let get_at = Js::prim(at.read.clone());
                let (r, rt) = self.emit_index_read(&object, &rty, &get_at, target, *recv);
                // As for an extension type, above.
                let discarded = !prefix || unread;
                (
                    r,
                    rt,
                    Box::new(move |s: &mut Self, v: &Js| {
                        s.write_at(&at, discarded, v, |s, idx, v| {
                            s.forced_ext = forced;
                            s.compound_index_write(&recv_js, &rty2, idx, &at.cast, discarded, v)
                        })
                    }),
                )
            }
            _ => {
                let (r, rt) = self.emit_expr(target, None);
                (r, rt, Box::new(|_s: &mut Self, v: &Js| v.clone()))
            }
        };
        let prefix_parts: Vec<String> = std::mem::take(&mut self.pending_prefix);
        if bop == BinaryOp::IfNull {
            let (v, vty) = match value {
                // The context is the type written, which may be nullable.
                Some(e) => {
                    let to = self.common_write_type(node);
                    self.emit_expr(e, Some(&to.unwrap_or_else(|| read_ty.non_null())))
                }
                None => (Js::prim("null"), Ty::Null),
            };
            let t = self.temp();
            let assign = write(self, &v);
            let ty = self.ctx.lub(&read_ty.non_null(), &vty);
            let mut parts = prefix_parts;
            parts.push(format!("{t} = {}", read.code));
            parts.push(format!("{t} == null ? {} : {t}", assign.at(P_COND)));
            return (Js::new(parts.join(", "), P_COMMA).paren(), ty);
        }
        let (v, vty) = match (value, literal) {
            (Some(e), _) => {
                let to = self.common_operand_type(e);
                self.emit_expr(e, to.as_ref())
            }
            (None, Some(n)) => (Js::prim(n.to_string()), self.ctx.t_int()),
            _ => (Js::prim("1"), self.ctx.t_int()),
        };
        if prefix {
            let (res, rty) = self.emit_binop_values(bop, read, &read_ty, v, &vty, Some(node));
            let res = self.compound_operator_check(res, node, &read_ty, binop_name(bop), &rty);
            // `++x` has the type that the operator gives, that of `x` in a number.
            let number = literal.is_some() && self.ctx.is_num_like_nullable(&read_ty);
            let ty = if number { read_ty } else { rty };
            let (res, ty) = self.converted_operator_result(node, res, ty);
            let assign = write(self, &res);
            let code = if prefix_parts.is_empty() {
                assign.code
            } else {
                format!("{}, {}", prefix_parts.join(", "), assign.code)
            };
            (Js::new(code, P_COMMA).paren(), ty)
        } else {
            // Postfix increment: the old value.
            let old = self.temp();
            let (res, rty) =
                self.emit_binop_values(bop, Js::prim(old.clone()), &read_ty, v, &vty, Some(node));
            let res = self.compound_operator_check(res, node, &read_ty, binop_name(bop), &rty);
            let (res, _) = self.converted_operator_result(node, res, rty);
            let assign = write(self, &res);
            // Production: `x++` of a local number that the emitter reads and
            // writes as a plain JavaScript variable with the JavaScript
            // operator is the JavaScript `x++` (the old number, then
            // `x = old + 1`). `DARTFORGE_JSPROD_COMPACT_INDEX_SET=0` keeps
            // the temporary.
            let op = if bop == BinaryOp::Add { "+" } else { "-" };
            if self.ctx.production()
                && dartforge_elements::env_switch!("DARTFORGE_JSPROD_COMPACT_INDEX_SET")
                    .is_none_or(|x| x != "0")
                && prefix_parts.is_empty()
                && matches!(bop, BinaryOp::Add | BinaryOp::Sub)
                && matches!(self.expr(target).kind, ExprKind::Identifier(_))
                && read.code != "this"
                && is_simple(&read.code)
                && !read.code.starts_with(|c: char| c.is_ascii_digit())
                && !read_ty.is_nullable()
                && self.ctx.is_num_like(&read_ty)
                && res.code == format!("{old} {op} 1")
                && assign.code == format!("{} = {}", read.code, res.code)
            {
                return (Js::new(format!("{}{op}{op}", read.code), P_UNARY), read_ty);
            }
            let mut parts = prefix_parts;
            parts.push(format!("{old} = {}", read.code));
            parts.push(assign.code);
            parts.push(old);
            (Js::new(parts.join(", "), P_COMMA).paren(), read_ty)
        }
    }

    // -----------------------------------------------------------------------
    // Switch expression
    // -----------------------------------------------------------------------

    /// A `switch` expression. Without a closure that could capture a variable
    /// of a pattern, it is a chain of conditionals,
    /// `(t = value, c1 ? b1 : c2 ? b2 : throw)`, whose pattern variables are
    /// temporaries of the function; otherwise each case keeps its own block in
    /// a function called in place (`docs/JS-PRODUCAO-VELOCIDADE.md` §16.34).
    fn emit_switch_expr(
        &mut self,
        value: ExprId,
        cases: &[ast::SwitchExprCase],
        expected: Option<&Ty>,
    ) -> (Js, Ty) {
        // Per case, the variables that a closure captures, and whether one of
        // them is also written: a closure then shares the variable with the
        // rest of the case, and only a block of its own gives that.
        let captured: Vec<(Vec<dartforge_intern::SymbolId>, bool)> =
            cases.iter().map(|c| self.case_captures(c)).collect();
        let shared = captured.iter().any(|(_, written)| *written);
        let (vjs, vty) = self.emit_expr(value, None);
        let saved_w = std::mem::take(&mut self.w);
        let t = self.temp();
        let mut head = vec![format!("{t} = {}", vjs.at(crate::js::P_ASSIGN))];
        // The reads that the cases' patterns share, cleared before the first.
        let patterns: Vec<ast::PatternId> = cases.iter().map(|c| c.pattern).collect();
        let guarded = cases.iter().any(|c| {
            c.guard
                .is_some_and(|g| !self.effect_free_guard(g, Some(c.pattern)))
        });
        let (mut scope, reset) = self.pattern_scope(&patterns, &vty, guarded);
        head.extend(reset);
        let mut result_ty: Option<Ty> = None;
        // Each case: its condition, its body, the variables its pattern
        // declares and the statements its emission wrote (none, so far).
        let mut arms = Vec::new();
        for (c, (copied, _)) in cases.iter().zip(&captured) {
            // The statements that the case writes go in its block.
            self.w.indent = 1;
            self.push_scope();
            let mut binds = Vec::new();
            self.hoist_pattern_vars = !shared;
            let mut full = self.pattern_cond_in(&mut scope, c.pattern, &t, &vty, &mut binds);
            self.hoist_pattern_vars = false;
            let outer_copies = self.closure_copies.len();
            if !shared {
                for (sym, _, jsn) in &binds {
                    if copied.contains(sym) {
                        self.closure_copies.push((*sym, jsn.clone()));
                    }
                }
            }
            if let Some(g) = c.guard {
                let (gjs, _) = self.emit_expr(g, Some(&self.ctx.t_bool()));
                full = format!("({full}) && {}", gjs.at(P_AND));
            }
            // Any conversion but that of a tear-off is of the whole, as in a conditional.
            self.uncoerced.insert(c.body);
            let (bjs, bty) = self.emit_expr(c.body, expected);
            result_ty = Some(match result_ty {
                None => bty,
                Some(r) => self.ctx.lub(&r, &bty),
            });
            self.closure_copies.truncate(outer_copies);
            self.pop_scope();
            let lines = std::mem::take(&mut self.w.out);
            arms.push((full, bjs, binds, lines));
        }
        self.w = saved_w;
        self.m.use_sdk("core");
        let error = "dart.throw(new core.StateError.new(\"Pattern matching error\"))";
        let result_ty = result_ty.unwrap_or(Ty::Dynamic);
        if !shared && arms.iter().all(|(.., lines)| lines.is_empty()) {
            let mut chain = error.to_string();
            for (full, bjs, ..) in arms.iter().rev() {
                chain = if full == "true" {
                    bjs.at(crate::js::P_ASSIGN).into_owned()
                } else {
                    format!("({full}) ? {} : {chain}", bjs.at(crate::js::P_ASSIGN))
                };
            }
            head.push(chain);
            return (Js::new(head.join(", "), P_COMMA).paren(), result_ty);
        }
        let mut w = crate::js::Writer::default();
        for h in &head {
            crate::emit_line!(w, "{h};");
        }
        for (full, bjs, binds, lines) in &arms {
            w.open("{");
            // Otherwise the variables are temporaries of the function.
            if shared {
                for (_, _, jsn) in binds {
                    crate::emit_line!(w, "let {jsn} = null;");
                }
            }
            w.out.push_str(lines);
            crate::emit_line!(w, "if ({full}) return {};", bjs.code);
            w.close("}");
        }
        crate::emit_line!(w, "{error};");
        (self.iife(&w.out), result_ty)
    }

    /// The expressions inside `e`, `e` included: they sit right below it in
    /// the arena, with spans inside its span (`FnEmitter::contains_closure`).
    fn subexprs(&self, e: ExprId) -> Vec<ExprId> {
        let ast = self.ast();
        let span = ast.expr(e).span;
        (0..=e.0)
            .rev()
            .map(ExprId)
            .take_while(|i| {
                let s = ast.expr(*i).span;
                s.start >= span.start && s.end <= span.end
            })
            .collect()
    }

    /// The variables that the pattern `p` declares.
    fn pattern_var_names(&self, p: ast::PatternId, out: &mut Vec<dartforge_intern::SymbolId>) {
        use ast::{ListPatternElement, PatternKind};
        match &self.ast().pattern(p).kind {
            PatternKind::Variable { name, .. } => {
                if self.wildcard != Some(name.sym) && !out.contains(&name.sym) {
                    out.push(name.sym);
                }
            }
            PatternKind::Or(a, b) | PatternKind::And(a, b) => {
                self.pattern_var_names(*a, out);
                self.pattern_var_names(*b, out);
            }
            PatternKind::NullCheck(x)
            | PatternKind::NullAssert(x)
            | PatternKind::Parenthesized(x)
            | PatternKind::Cast { pattern: x, .. } => self.pattern_var_names(*x, out),
            PatternKind::List { elements, .. } => {
                for el in elements.iter() {
                    if let ListPatternElement::Pattern(x) | ListPatternElement::Rest(Some(x)) = el {
                        self.pattern_var_names(*x, out);
                    }
                }
            }
            PatternKind::Map { entries, .. } => {
                for entry in entries.iter() {
                    self.pattern_var_names(entry.value, out);
                }
            }
            PatternKind::Record { fields } | PatternKind::Object { fields, .. } => {
                for f in fields.iter() {
                    self.pattern_var_names(f.pattern, out);
                }
            }
            PatternKind::Wildcard { .. }
            | PatternKind::Constant(_)
            | PatternKind::Relational { .. } => {}
        }
    }

    /// The variables of the `switch` expression case `c` that a closure in
    /// its guard or body names, and whether one of them may be written in the
    /// case: by an assignment, `++`/`--`, a pattern assignment (any variable)
    /// or a `for (x in …)`.
    fn case_captures(&self, c: &ast::SwitchExprCase) -> (Vec<dartforge_intern::SymbolId>, bool) {
        let mut vars = Vec::new();
        self.pattern_var_names(c.pattern, &mut vars);
        if vars.is_empty() {
            return (vars, false);
        }
        let ast = self.ast();
        let mut ids = self.subexprs(c.body);
        if let Some(g) = c.guard {
            ids.extend(self.subexprs(g));
        }
        let closures: Vec<_> = ids
            .iter()
            .map(|i| ast.expr(*i))
            .filter(|x| matches!(x.kind, ExprKind::FunctionExpression(_)))
            .map(|x| x.span)
            .collect();
        if closures.is_empty() {
            return (Vec::new(), false);
        }
        let ident = |e: ExprId| match &ast.expr(e).kind {
            ExprKind::Identifier(n) => Some(n.sym),
            _ => None,
        };
        let mut copied = Vec::new();
        let mut written = Vec::new();
        let mut any_written = false;
        let in_closure = |x: &ast::Expr| {
            (closures.iter()).any(|c| x.span.start >= c.start && x.span.end <= c.end)
        };
        for &i in &ids {
            let x = ast.expr(i);
            match &x.kind {
                ExprKind::Identifier(n)
                    if vars.contains(&n.sym) && !copied.contains(&n.sym) && in_closure(x) =>
                {
                    copied.push(n.sym);
                }
                ExprKind::Assign { target, .. } => written.extend(ident(*target)),
                ExprKind::Unary {
                    op:
                        UnaryOp::PrefixInc
                        | UnaryOp::PrefixDec
                        | UnaryOp::PostfixInc
                        | UnaryOp::PostfixDec,
                    operand,
                } => written.extend(ident(*operand)),
                ExprKind::PatternAssign { pattern, .. } => {
                    any_written = true;
                    // The names that the pattern writes are not expressions.
                    if in_closure(x) {
                        let mut names = Vec::new();
                        self.pattern_var_names(*pattern, &mut names);
                        copied.extend(names.iter().filter(|n| vars.contains(n)));
                    }
                }
                ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } => {
                    for el in elements.iter() {
                        for_in_targets(el, &ident, &mut written);
                    }
                }
                _ => {}
            }
        }
        for st in &ast.stmts {
            if st.span.start >= c.span.start
                && st.span.end <= c.span.end
                && let ast::StmtKind::ForIn {
                    target: ast::ForInTarget::Expression(t),
                    ..
                } = &st.kind
            {
                written.extend(ident(*t));
            }
        }
        let shared = copied.iter().any(|s| any_written || written.contains(s));
        (copied, shared)
    }

    /// The temporaries that the closure `e` copies: those of the pattern
    /// variables in `closure_copies` that it names and that still are what
    /// the name means here (not a variable of the same name declared after).
    fn closure_copies_of(&self, e: ExprId) -> Vec<String> {
        if self.closure_copies.is_empty() {
            return Vec::new();
        }
        let ast = self.ast();
        let mut out: Vec<String> = Vec::new();
        for i in self.subexprs(e) {
            if let ExprKind::Identifier(n) = &ast.expr(i).kind
                && let Some(l) = self.lookup_local(n.sym)
                && self
                    .closure_copies
                    .iter()
                    .any(|(s, j)| *s == n.sym && *j == l.js)
                && !out.contains(&l.js)
            {
                out.push(l.js.clone());
            }
        }
        out
    }

    // -----------------------------------------------------------------------
    // Instantiation
    // -----------------------------------------------------------------------

    fn emit_instance_creation(
        &mut self,
        keyword: Option<ast::CreationKeyword>,
        ty: ast::TypeId,
        constructor: Option<&ast::Name>,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
    ) -> (Js, Ty) {
        let is_const =
            keyword == Some(ast::CreationKeyword::Const) || (keyword.is_none() && self.in_const);
        if let Some((class, args, explicit, name)) = self.named_creation(ty, constructor) {
            let saved = self.in_const;
            self.in_const |= is_const;
            let r = self
                .emit_constructor_call(class, args, explicit, &name, arguments, expected, is_const);
            self.in_const = saved;
            return r;
        }
        let mut t = self.resolve_type(ty);
        let mut ctor_name = constructor
            .map(|n| self.name(n.sym).to_string())
            .unwrap_or_default();
        // `const C.name(...)`: the parser may read `C.name` as a prefixed type.
        if !matches!(t, Ty::Iface { .. }) && constructor.is_none() {
            if let ast::TypeKind::Named { name: parts, .. } = &self.ast().ty(ty).kind {
                if parts.len() == 2 {
                    if let Some(Element::Class(c)) = self
                        .ctx
                        .program
                        .lookup_in_unit(self.unit, parts[0].sym)
                        .and_then(|b| b.getter)
                    {
                        t = self.ctx.this_ty_default(c);
                        ctor_name = self.name(parts[1].sym).to_string();
                    }
                }
            }
        }
        let Ty::Iface { class, args, .. } = &t else {
            return (Js::prim("null"), Ty::Dynamic);
        };
        let explicit_args = !self.explicit_type_args(ty).is_empty();
        let class_args = if explicit_args { args.clone() } else { vec![] };
        let saved = self.in_const;
        if is_const {
            self.in_const = true;
        }
        let r = self.emit_constructor_call(
            *class,
            class_args,
            explicit_args,
            &ctor_name,
            arguments,
            expected,
            is_const,
        );
        self.in_const = saved;
        r
    }

    /// The class, type arguments (`bool`: fixed) and constructor of a creation
    /// with a keyword whose written type does not tell them: of an extension
    /// type, which as a type is its representation, and `new A.name()` of an
    /// alias `A`, which the parser may read as a prefixed type.
    fn named_creation(
        &self,
        ty: ast::TypeId,
        constructor: Option<&ast::Name>,
    ) -> Option<(ClassId, Vec<Ty>, bool, String)> {
        let ast::TypeKind::Named { name: parts, args } = &self.ast().ty(ty).kind else {
            return None;
        };
        let written: Vec<Ty> = args.iter().map(|a| self.resolve_type(*a)).collect();
        let program = self.ctx.program;
        let named = constructor.map_or("", |n| self.name(n.sym));
        let of_unit = |n: &ast::Name| program.lookup_in_unit(self.unit, n.sym);
        let (binding, name, prefixed) = match &parts[..] {
            [n] => (of_unit(n), named, false),
            [p, n] => match program.lookup_prefixed_in_unit(self.unit, p.sym, n.sym) {
                Some(b) => (Some(b), named, false),
                None if constructor.is_none() => (of_unit(p), self.name(n.sym), true),
                None => return None,
            },
            _ => return None,
        };
        let name = if name == "new" { "" } else { name };
        let (class, args, explicit) = match binding?.getter? {
            Element::Class(c) => (c, written, !args.is_empty()),
            Element::Typedef(td) if prefixed => self.alias_creation(td)?,
            Element::Typedef(td) => self.alias_extension_type(td, &written)?,
            _ => return None,
        };
        let by_alias = prefixed && !matches!(binding?.getter?, Element::Class(_));
        (by_alias || crate::extension_type::has_support_constructor(self.ctx, class, name))
            .then(|| (class, args, explicit, name.to_string()))
    }

    fn explicit_type_args(&self, t: ast::TypeId) -> Vec<ast::TypeId> {
        match &self.ast().ty(t).kind {
            ast::TypeKind::Named { args, .. } => args.to_vec(),
            _ => vec![],
        }
    }

    /// The type of the constructor `name` that the named mixin application
    /// `class` forwards to its superclass (`class C<T> = B<T> with M;`), in
    /// terms of the parameters of `class`, so that the arguments are checked
    /// against the superclass constructor's parameters like in the CFE. As in
    /// the type of a declared constructor, those parameters are free: the
    /// callers put type arguments in their place.
    fn forwarded_constructor_ty(
        &self,
        class: ClassId,
        name: dartforge_intern::SymbolId,
    ) -> Option<Ty> {
        let (constructor, declares) = self.ctx.program.constructor_or_forwarded(class, name)?;
        let params = &self.ctx.class_params[class.0 as usize];
        let mut current = Ty::Iface {
            class,
            args: params
                .iter()
                .map(|p| Ty::Param {
                    id: p.id,
                    name: p.name.clone(),
                    nullable: false,
                })
                .collect(),
            nullable: false,
        };
        let own = current.clone();
        // Up the same chain of applications as `constructor_or_forwarded`:
        // each step goes to another class, at most the number of classes.
        for _ in 0..=self.ctx.program.classes.len() {
            let Ty::Iface { class: c, args, .. } = &current else {
                return None;
            };
            if *c == declares {
                let Ty::Fn {
                    ret,
                    pos,
                    opt,
                    named,
                    nullable,
                    ..
                } = self.ctx.fn_ty(constructor)
                else {
                    return None;
                };
                let map: HashMap<u32, Ty> = self.ctx.class_params[c.0 as usize]
                    .iter()
                    .zip(args.iter())
                    .map(|(p, a)| (p.id, a.clone()))
                    .collect();
                let inner = Ty::Fn {
                    type_params: vec![],
                    ret,
                    pos,
                    opt,
                    named,
                    nullable,
                }
                .subst(&map);
                let Ty::Fn {
                    pos,
                    opt,
                    named,
                    nullable,
                    ..
                } = inner
                else {
                    return None;
                };
                return Some(Ty::Fn {
                    type_params: vec![],
                    ret: Box::new(own),
                    pos,
                    opt,
                    named,
                    nullable,
                });
            }
            let superclass = self.ctx.program.class(*c).supertype_class?;
            current = self.ctx.as_super(&current, superclass)?;
        }
        None
    }

    /// The signature of the constructor `name` of `target` in an initializer
    /// (`super(…)`, `this(…)`) of a constructor of `class`: the type arguments
    /// are those of `class`'s own supertype `target`, not inferred.
    pub fn initializer_signature(
        &self,
        class: ClassId,
        target: ClassId,
        name: Option<dartforge_intern::SymbolId>,
    ) -> Ty {
        let Some(name) = name else {
            return Ty::Dynamic;
        };
        let own = self.ctx.program.class(target).constructors.get(&name);
        let Some(signature) = own
            .map(|&f| self.ctx.fn_ty(f))
            .or_else(|| self.forwarded_constructor_ty(target, name))
        else {
            return Ty::Dynamic;
        };
        let Ty::Fn {
            ret,
            pos,
            opt,
            named,
            nullable,
            ..
        } = signature
        else {
            return signature;
        };
        let map: HashMap<u32, Ty> = match self.ctx.as_super(&self.ctx.this_ty(class), target) {
            Some(Ty::Iface { args, .. }) => self.ctx.class_params[target.0 as usize]
                .iter()
                .zip(args)
                .map(|(p, a)| (p.id, a))
                .collect(),
            _ => HashMap::default(),
        };
        Ty::Fn {
            type_params: vec![],
            ret,
            pos,
            opt,
            named,
            nullable,
        }
        .subst(&map)
    }

    /// Constructor call `C<args>.name(...)`; infers type arguments when they are missing.
    pub fn emit_constructor_call(
        &mut self,
        class: ClassId,
        class_args: Vec<Ty>,
        explicit_args: bool,
        ctor_name: &str,
        arguments: &ast::Arguments,
        expected: Option<&Ty>,
        is_const: bool,
    ) -> (Js, Ty) {
        // Explicit `C.new(...)` names the unnamed constructor. Its element
        // determines factory dispatch and argument inference, just as `C(...)`.
        let ctor_name = if ctor_name == "new" { "" } else { ctor_name };
        // Only constant contexts read declarations. dart2js replaces ordinary
        // environment invocations with an unsupported operation.
        if !is_const && !self.in_const {
            if let Some(result) = self.environment_unsupported(class, ctor_name, arguments) {
                return result;
            }
        }
        if is_const || self.in_const {
            if ctor_name == "fromEnvironment" {
                if let Some(result) = self.environment_constant(class, arguments) {
                    return result;
                }
            }
            if ctor_name == "hasEnvironment" && Some(class) == self.ctx.bool_ {
                if let Some(name) = self.environment_name(arguments) {
                    let declared = name.as_deref().is_some_and(|name| {
                        if let Some(environment) = &self.ctx.program.compilation_environment {
                            environment.get(name).is_some()
                        } else {
                            name.strip_prefix("dart.library.").is_some_and(|library| {
                                self.ctx.program.supported_sdk_libraries.contains(library)
                            })
                        }
                    });
                    return (
                        Js::prim(if declared { "true" } else { "false" }),
                        self.ctx.t_bool(),
                    );
                }
            }
        }
        if crate::extension_type::has_support_constructor(self.ctx, class, ctor_name) {
            let _ = is_const;
            return self.ext_type_construct(
                class,
                class_args,
                explicit_args,
                ctor_name,
                arguments,
                expected,
            );
        }
        let cls = self.ctx.program.class(class);
        let key = if ctor_name.is_empty() {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(ctor_name)
        };
        let fid = key.and_then(|k| cls.constructors.get(&k).copied());
        let params = &self.ctx.class_params[class.0 as usize];
        // Function type of the constructor with the class's parameters as generics.
        let ctor_fn = match fid
            .map(|f| self.ctx.fn_ty(f))
            .or_else(|| key.and_then(|k| self.forwarded_constructor_ty(class, k)))
        {
            Some(t) => t,
            // The inference refuses a constructor that does not exist: one that
            // got here would give a wrong type without a warning.
            None => {
                let class = self.name(cls.name);
                let msg = format!("Internal error: no constructor '{ctor_name}' in '{class}'.");
                self.language_error(arguments.span, msg);
                Ty::Fn {
                    type_params: vec![],
                    ret: Box::new(Ty::Dynamic),
                    pos: vec![],
                    opt: vec![],
                    named: vec![],
                    nullable: false,
                }
            }
        };
        let (ctor_tps, ctor_fn) = match ctor_fn {
            Ty::Fn {
                type_params,
                ret,
                pos,
                opt,
                named,
                nullable,
            } => (
                type_params,
                Ty::Fn {
                    type_params: vec![],
                    ret,
                    pos,
                    opt,
                    named,
                    nullable,
                },
            ),
            t => (vec![], t),
        };
        let _ = ctor_tps;
        let anonymous = self.ctx.js_classes.get(&class).is_some_and(|j| j.anonymous)
            && fid.is_some_and(|f| self.ctx.program.function(f).external);
        let mut subst: HashMap<u32, Ty> = HashMap::default();
        let mut targs: Vec<Ty> = Vec::new();
        // Without written arguments, the instantiation the common inference
        // chose for the class (the constructor is inferred as a generic
        // function over the class's parameters).
        let common = if explicit_args || params.is_empty() {
            None
        } else {
            self.common_instantiation(arguments, params.len())
        };
        if let Some(inst) = common {
            for (p, a) in params.iter().zip(inst) {
                subst.insert(p.id, a.clone());
                targs.push(a);
            }
        } else if explicit_args || params.is_empty() {
            for (p, a) in params.iter().zip(class_args.iter()) {
                subst.insert(p.id, a.clone());
                targs.push(a.clone());
            }
        } else {
            // Inference: expected context and arguments.
            let free: Vec<u32> = params.iter().map(|p| p.id).collect();
            if let Some(e) = expected {
                if let Some(ec) = e.non_null().class() {
                    // `C<T..>` seen as the expected supertype, matched against the expected type.
                    let this_ty = self.ctx.this_ty(class);
                    if let Some(sup) = self.ctx.as_super(&this_ty, ec) {
                        let mut tmp = HashMap::default();
                        self.match_type(&sup, &e.non_null(), &free, &mut tmp);
                        for (k, v) in tmp {
                            if !v.is_dynamic() && !v.mentions_params() {
                                subst.insert(k, v);
                            }
                        }
                    }
                }
            }
            let saved_interop = self.interop_args;
            self.interop_args = fid.is_some_and(|f| self.ctx.is_js_member(f));
            let (arg_js, _arg_tys) = self
                .emit_args_with_keys(&ctor_fn, arguments, &free, &mut subst, expected, anonymous);
            self.interop_args = saved_interop;
            self.constrain_by_bounds(params, &free, &mut subst);
            let defaults = self.ctx.default_arguments(params, |_| false);
            for (p, default) in params.iter().zip(defaults) {
                let t = subst.get(&p.id).cloned().unwrap_or(default);
                targs.push(t.clone());
                subst.insert(p.id, t);
            }
            return self.finish_ctor_call(class, targs, fid, ctor_name, arg_js, is_const);
        }
        let saved_interop = self.interop_args;
        self.interop_args = fid.is_some_and(|f| self.ctx.is_js_member(f));
        let (arg_js, _) = self.emit_args_with_keys(
            &ctor_fn.subst(&subst),
            arguments,
            &[],
            &mut HashMap::default(),
            expected,
            anonymous,
        );
        self.interop_args = saved_interop;
        self.finish_ctor_call(class, targs, fid, ctor_name, arg_js, is_const)
    }

    /// Mirrors dart2js's external environment-constructor replacement (SDK
    /// 3.6.2, ssa/builder.dart). CFE hoists named arguments preceding a
    /// positional argument; the replacement does not evaluate call arguments
    /// or perform their parameter casts. Keep those hoisted side effects.
    pub fn environment_unsupported(
        &mut self,
        class: ClassId,
        constructor: &str,
        arguments: &ast::Arguments,
    ) -> Option<(Js, Ty)> {
        let (name, ty) = if Some(class) == self.ctx.bool_ {
            ("bool", self.ctx.t_bool())
        } else if Some(class) == self.ctx.int_ {
            ("int", self.ctx.t_int())
        } else if Some(class) == self.ctx.string_ {
            ("String", self.ctx.t_string())
        } else {
            return None;
        };
        if constructor != "fromEnvironment" && !(constructor == "hasEnvironment" && name == "bool")
        {
            return None;
        }
        if !self.ctx.production() {
            // CFE hoists named values preceding a positional argument without
            // their parameter casts. The name is checked before later values;
            // the saved default is checked when forming the SDK call.
            let mut prefix = Vec::new();
            let mut positional = None;
            let mut default_value = None;
            for argument in &arguments.args {
                let (value, value_type) = self.emit_expr(argument.value, None);
                let value = if argument.name.is_none() {
                    self.coerce_with(value, value_type.clone(), &self.ctx.t_string(), true)
                        .0
                } else {
                    value
                };
                let temporary = self.temp();
                prefix.push(format!("{temporary} = {}", value.at(js::P_ASSIGN)));
                let value = Js::prim(temporary);
                if argument.name.is_none() {
                    positional = Some(value);
                } else {
                    default_value = Some((value, value_type));
                }
            }
            let mut call_args = vec![positional?.into_at(js::P_ASSIGN)];
            if let Some((value, value_type)) = default_value {
                let value = self.coerce_with(value, value_type, &ty, true).0;
                call_args.push(format!("{{defaultValue: {}}}", value.at(js::P_ASSIGN)));
            }
            prefix.push(format!(
                "{}.{}({})",
                self.class_ref(class),
                static_member_name(constructor),
                call_args.join(", ")
            ));
            return Some((Js::prim(format!("({})", prefix.join(", "))), ty));
        }
        let last_positional = arguments
            .args
            .iter()
            .rposition(|argument| argument.name.is_none());
        let mut prefix = Vec::new();
        for (index, argument) in arguments.args.iter().enumerate() {
            if argument.name.is_some() && last_positional.is_some_and(|last| index < last) {
                prefix.push(self.emit_expr(argument.value, None).0.into_at(js::P_ASSIGN));
            }
        }
        self.m.use_sdk("core");
        let message = js::string_literal(&format!(
            "{name}.{constructor} can only be used as a const constructor"
        ));
        prefix.push(format!(
            "dart.throw(new core.UnsupportedError.new({message}))"
        ));
        Some((Js::prim(format!("({})", prefix.join(", "))), ty))
    }

    /// A known UTF-16 name can contain unpaired surrogates. Such a name
    /// cannot match the UTF-8 command-line declarations, but is still constant.
    fn environment_name(&self, arguments: &ast::Arguments) -> Option<Option<String>> {
        let first = arguments
            .args
            .iter()
            .find(|argument| argument.name.is_none())?;
        let value = self.ctx.compilation_constant(self.unit, first.value)?;
        Some(String::from_utf16(value.as_text()?).ok())
    }

    /// Value of a constant environment constructor under this compilation's
    /// declarations; ordinary invocations use the patched SDK runtime.
    pub fn environment_constant(
        &mut self,
        class: ClassId,
        arguments: &ast::Arguments,
    ) -> Option<(Js, Ty)> {
        let (default_js, ty) = if Some(class) == self.ctx.bool_ {
            ("false", self.ctx.t_bool())
        } else if Some(class) == self.ctx.int_ {
            ("0", self.ctx.t_int())
        } else if Some(class) == self.ctx.string_ {
            ("\"\"", self.ctx.t_string())
        } else {
            return None;
        };
        let name = self.environment_name(arguments)?;
        if let Some(environment) = &self.ctx.program.compilation_environment {
            if let Some(name) = name.as_deref() {
                let value = if Some(class) == self.ctx.bool_ {
                    environment.boolean(name).map(|value| value.to_string())
                } else if Some(class) == self.ctx.int_ {
                    environment.integer(name).map(|value| match value {
                        dartforge_elements::environment::EnvironmentInteger::Native(value) => {
                            value.to_string()
                        }
                        dartforge_elements::environment::EnvironmentInteger::JavaScript(value) => {
                            value.to_string()
                        }
                    })
                } else {
                    environment.get(name).map(js::string_literal)
                };
                if let Some(value) = value {
                    return Some((Js::prim(value), ty));
                }
            }
        } else if (Some(class) == self.ctx.bool_ || Some(class) == self.ctx.string_)
            && name
                .as_deref()
                .and_then(|name| name.strip_prefix("dart.library."))
                .is_some_and(|library| self.ctx.program.supported_sdk_libraries.contains(library))
        {
            return Some((
                Js::prim(if Some(class) == self.ctx.bool_ {
                    "true"
                } else {
                    "\"true\""
                }),
                ty,
            ));
        }
        let default_arg = arguments.args.iter().find(|argument| {
            argument
                .name
                .as_ref()
                .is_some_and(|name| self.name(name.sym) == "defaultValue")
        });
        Some(match default_arg {
            Some(argument) => self.emit_expr(argument.value, Some(&ty)),
            None => (Js::prim(default_js), ty),
        })
    }

    fn finish_ctor_call(
        &mut self,
        class: ClassId,
        targs: Vec<Ty>,
        fid: Option<dartforge_elements::model::FunctionElementId>,
        ctor_name: &str,
        mut arg_js: Vec<String>,
        is_const: bool,
    ) -> (Js, Ty) {
        let ty = Ty::Iface {
            class,
            args: targs.clone(),
            nullable: false,
        };
        let cls = self.ctx.program.class(class);
        let cls_ref = self.class_ref(class);
        let jsname = if ctor_name.is_empty() {
            "new".to_string()
        } else {
            static_member_name(ctor_name)
        };
        let is_factory = fid.is_some_and(|f| self.ctx.program.function(f).factory);
        let generic = self.ctx.requires_rti(class);
        // JS interop (`visitConstructorInvocation`/`_emitJSInteropNew`): an
        // `@anonymous` type becomes an object literal; an `external` (or
        // synthetic) constructor is `new dart.global.Name(args)`, without rti;
        // a non-`external` factory stays in the emitted class.
        if let Some(jc) = self.ctx.js_classes.get(&class) {
            let external = fid.is_none_or(|f| {
                let fun = self.ctx.program.function(f);
                fun.external || fun.kind == FunctionKind::SyntheticConstructor
            });
            if external {
                // Object literal: `@anonymous` (package:js) and an `external`
                // extension type constructor with only named parameters
                // (`dart:js_interop`, compiler.dart:6948) — `{a: 1, b: 2}`.
                let only_named = fid.is_some_and(|f| {
                    let ps = &self.ctx.outline.functions[f.0 as usize].parameters;
                    !ps.is_empty() && ps.iter().all(|p| p.kind == ast::ParameterKind::Named)
                });
                if jc.anonymous || only_named {
                    let obj = arg_js
                        .last()
                        .filter(|a| a.starts_with('{'))
                        .cloned()
                        .unwrap_or_else(|| "{}".to_string());
                    return (Js::prim(obj), ty);
                }
                return (
                    Js::prim(format!(
                        "new {}({})",
                        self.ctx.js_class_global(class),
                        arg_js.join(", ")
                    )),
                    ty,
                );
            }
        }
        // Factory redirection `= Other`: resolve the target.
        if is_factory {
            if let Some(target) = self.factory_redirect_target_type(fid.unwrap()) {
                let (tclass, tname, is_target_factory, target_ty) = target;
                let tref = self.class_ref(tclass);
                let tgeneric = self.ctx.requires_rti(tclass);
                if tgeneric {
                    // The target type with this call's class arguments.
                    let map: HashMap<u32, Ty> = self.ctx.class_params[class.0 as usize]
                        .iter()
                        .enumerate()
                        .map(|(i, p)| (p.id, targs.get(i).cloned().unwrap_or(Ty::Dynamic)))
                        .collect();
                    let tt = match target_ty.subst(&map) {
                        t @ Ty::Iface { .. } => t,
                        _ => ty.clone(),
                    };
                    arg_js.insert(0, self.rti(&tt));
                }
                let tjs = if tname.is_empty() {
                    "new".to_string()
                } else {
                    static_member_name(&tname)
                };
                let call = if is_target_factory {
                    format!("{tref}.{tjs}({})", arg_js.join(", "))
                } else {
                    format!("new {tref}.{tjs}({})", arg_js.join(", "))
                };
                let call = if is_const {
                    self.const_slot(format!("dart.const({call})"))
                } else {
                    call
                };
                self.m.note_class(class);
                return (Js::prim(call), ty);
            }
        }
        if generic {
            arg_js.insert(0, self.constructor_rti(&ty));
        }
        self.m.note_class(class);
        let _ = cls;
        let call = if is_factory {
            format!("{cls_ref}.{jsname}({})", arg_js.join(", "))
        } else {
            format!("new {cls_ref}.{jsname}({})", arg_js.join(", "))
        };
        let call = if is_const {
            self.const_slot(format!("dart.const({call})"))
        } else {
            call
        };
        (Js::prim(call), ty)
    }

    /// Target of `factory C.x(...) = D.y;`.
    pub fn factory_redirect_target(
        &self,
        fid: dartforge_elements::model::FunctionElementId,
    ) -> Option<(ClassId, String, bool)> {
        self.factory_redirect_target_type(fid)
            .map(|(c, n, f, _)| (c, n, f))
    }

    /// [`Self::factory_redirect_target`] with the effective target's type, in
    /// terms of the redirecting constructor class's type parameters (`C() =
    /// D<int>` and `D<T>() = E<double, T>` give `E<double, int>`). A factory
    /// that redirects to a deferred library is its own target: its body checks
    /// that the library is loaded.
    pub fn factory_redirect_target_type(
        &self,
        fid: dartforge_elements::model::FunctionElementId,
    ) -> Option<(ClassId, String, bool, Ty)> {
        self.redirect_target_from(fid, false)
    }

    /// [`Self::factory_redirect_target_type`] for the body of the factory `fid`
    /// itself, which redirects to a deferred library too.
    pub(crate) fn factory_body_target(
        &self,
        fid: dartforge_elements::model::FunctionElementId,
    ) -> Option<(ClassId, String, bool, Ty)> {
        self.redirect_target_from(fid, true)
    }

    fn redirect_target_from(
        &self,
        fid: dartforge_elements::model::FunctionElementId,
        in_body: bool,
    ) -> Option<(ClassId, String, bool, Ty)> {
        let fid = self.ctx.program.function(fid).patched_by.unwrap_or(fid);
        let f = self.ctx.program.function(fid);
        let dartforge_elements::model::FunctionRef::Constructor { unit, member } = f.node else {
            return None;
        };
        let m = self.ctx.program.unit(unit).ast.member(member);
        let ast::MemberKind::Constructor(ctor) = &m.kind else {
            return None;
        };
        let redirect = ctor.redirect.as_ref()?;
        if !in_body
            && dartforge_types::redirection::deferred_prefix(self.ctx.program, unit, redirect)
                .is_some()
        {
            return None;
        }
        let (class, name) = dartforge_types::redirection::aliased_class_and_constructor(
            self.ctx.program,
            self.ctx.outline,
            self.ctx.table,
            unit,
            redirect,
        )?;
        if self.ctx.program.class(class).kind == ClassKind::ExtensionType {
            return None;
        }
        // The type that inference gives the target, also without written type
        // arguments (`factory A(T x) = B;` creates a `B<T>`).
        let inferred = self
            .ctx
            .bodies
            .units
            .get(unit.0 as usize)
            .and_then(|u| u.redirect_types.get(&redirect.ty));
        let t = match inferred {
            Some(&t) => self.ctx.ty_of(t),
            // In the context of the constructor's unit.
            None => FnEmitter::new(self.ctx, self.m, unit, f.class, true).resolve_type(redirect.ty),
        };
        let t = match t {
            Ty::Iface { class: c, .. } if c == class => t,
            _ => Ty::iface(class),
        };
        let Ty::Iface { ref args, .. } = t else {
            return None;
        };
        let mut name = name
            .map(|n| self.name(n.sym).to_string())
            .unwrap_or_default();
        if name == "new" {
            name.clear();
        }
        let key = if name.is_empty() {
            self.ctx.empty_sym
        } else {
            self.ctx.sym(&name)
        };
        let tfid = key.and_then(|k| self.ctx.program.class(class).constructors.get(&k).copied());
        let is_factory = tfid.is_some_and(|x| self.ctx.program.function(x).factory);
        // If the target redirects too, follow it, composing the arguments.
        if let Some(tf) = tfid {
            if is_factory {
                if let Some((c2, n2, f2, t2)) = self.factory_redirect_target_type(tf) {
                    let map: HashMap<u32, Ty> = self.ctx.class_params[class.0 as usize]
                        .iter()
                        .enumerate()
                        .map(|(i, p)| (p.id, args.get(i).cloned().unwrap_or(Ty::Dynamic)))
                        .collect();
                    return Some((c2, n2, f2, t2.subst(&map)));
                }
            }
        }
        Some((class, name, is_factory, t))
    }
}

/// Dart name of the binary operator.
pub fn binop_name(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::TruncDiv => "~/",
        BinaryOp::Rem => "%",
        BinaryOp::Shl => "<<",
        BinaryOp::Shr => ">>",
        BinaryOp::UShr => ">>>",
        BinaryOp::BitAnd => "&",
        BinaryOp::BitOr => "|",
        BinaryOp::BitXor => "^",
        BinaryOp::Eq => "==",
        BinaryOp::NotEq => "!=",
        BinaryOp::Lt => "<",
        BinaryOp::Gt => ">",
        BinaryOp::LtEq => "<=",
        BinaryOp::GtEq => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
        BinaryOp::IfNull => "??",
        // `a ~ b`: a compile-time error (`NOT_BINARY_OPERATOR`); it never reaches emission.
        BinaryOp::NotBinary => "~",
    }
}

/// `e` is a selector chain (or an assignment or increment of one) with a
/// null-aware link (`?.`, `?[`) below its last selector: when that link's
/// receiver is `null`, the whole chain is `null`, whatever its last selector
/// gives. Parentheses end a chain.
pub(crate) fn null_shorted(ast: &ast::Ast, e: ExprId) -> bool {
    let mut cur = e;
    loop {
        cur = match &ast.expr(cur).kind {
            ExprKind::Property {
                target, null_aware, ..
            }
            | ExprKind::Index {
                target, null_aware, ..
            } => {
                if *null_aware {
                    return true;
                }
                *target
            }
            ExprKind::Call { target, .. }
            | ExprKind::TypeArguments { target, .. }
            | ExprKind::Assign { target, .. } => *target,
            ExprKind::Unary {
                op:
                    UnaryOp::NullAssert
                    | UnaryOp::PrefixInc
                    | UnaryOp::PrefixDec
                    | UnaryOp::PostfixInc
                    | UnaryOp::PostfixDec,
                operand,
            } => *operand,
            _ => return false,
        };
    }
}

/// The nearest value a JavaScript number holds, written like the literal
/// (`0x…` or decimal), when the `int` literal `text` (no `_`) is not one of
/// them; `None` when it is exact (or does not parse as a 64-bit literal, which
/// the front end reports).
fn inexact_in_javascript(text: &str) -> Option<String> {
    let hex = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"));
    let v: u128 = match hex {
        Some(h) => u128::from_str_radix(h, 16).ok()?,
        None => text.parse().ok()?,
    };
    if v > u128::from(u64::MAX) {
        return None;
    }
    let nearest = v as f64 as u128;
    if nearest == v {
        return None;
    }
    Some(match hex {
        Some(_) => format!("0x{nearest:x}"),
        None => nearest.to_string(),
    })
}

fn parse_int(text: &str) -> String {
    if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        match u64::from_str_radix(hex, 16) {
            Ok(v) => v.to_string(),
            // Beyond 64 bits (only valid as a `double`): the decimal digits
            // of the nearest double.
            Err(_) => {
                let v = u128::from_str_radix(hex, 16).map_or_else(
                    |_| {
                        hex.chars()
                            .filter_map(|c| c.to_digit(16))
                            .fold(0f64, |acc, d| acc * 16.0 + f64::from(d))
                    },
                    |v| v as f64,
                );
                format!("{v:.0}")
            }
        }
    } else {
        let t = text.trim_start_matches('0');
        if t.is_empty() {
            "0".to_string()
        } else {
            t.to_string()
        }
    }
}

/// JavaScript text that reads and computes without effects: names,
/// literals, operators, plain property and element reads. No call (a `(`
/// right after a name or a closing bracket), no assignment, `++` or `--`, no
/// read through a symbol key (`[$…]`, possibly a getter), no string or
/// template literal (whose text is not inspected), no `new`, `yield`,
/// `await`, `delete` or function.
pub(crate) fn is_pure_operand(code: &str) -> bool {
    let b = code.as_bytes();
    if code.contains("++")
        || code.contains("--")
        || code.contains("[$")
        || code.contains("=>")
        || code.contains(">>=")
        || code.contains("<<=")
        || ["new ", "yield", "await", "function", "delete"]
            .iter()
            .any(|w| code.contains(w))
    {
        return false;
    }
    for (k, &c) in b.iter().enumerate() {
        match c {
            b'"' | b'\'' | b'`' | b'{' | b'}' | b';' => return false,
            b'(' => {
                let before = code[..k].trim_end().bytes().last();
                if before.is_some_and(|p| {
                    // `\x01`: the end of a placeholder of a hoisted field
                    // read (`crate::accessor_inline`), a name.
                    p.is_ascii_alphanumeric() || matches!(p, b'_' | b'$' | b')' | b']' | 0x01)
                }) {
                    return false;
                }
            }
            b'=' => {
                let prev = if k > 0 { b[k - 1] } else { b' ' };
                let next = b.get(k + 1).copied().unwrap_or(b' ');
                // `==`, `===`, `!=`, `!==`, `<=`, `>=` compare.
                if !(matches!(prev, b'=' | b'!' | b'<' | b'>') || next == b'=') {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

pub fn is_simple(code: &str) -> bool {
    // `\u{1}` delimits the placeholder of a hoisted read of a final field
    // of `this` (`crate::accessor_inline`), which becomes a name or
    // `this.f`: as simple as the name it stood for before.
    code == "this"
        || code
            .chars()
            .all(|c| c.is_alphanumeric() || c == '$' || c == '_' || c == '\u{1}')
}

/// Values that JavaScript's `==` compares without converting one of them.
#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum JsEqualityKind {
    Number,
    String,
    Bool,
    /// Two objects are compared by identity.
    Enum,
}

pub(crate) fn js_equality_kind(ctx: &crate::ctx::Ctx, t: &Ty) -> Option<JsEqualityKind> {
    let class = ctx.resolve_param_bound(t).class();
    Some(match class? {
        c if [ctx.int_, ctx.double_, ctx.num_].contains(&Some(c)) => JsEqualityKind::Number,
        c if Some(c) == ctx.string_ => JsEqualityKind::String,
        c if Some(c) == ctx.bool_ => JsEqualityKind::Bool,
        c if ctx.is_enum_class(c) => JsEqualityKind::Enum,
        _ => return None,
    })
}

impl Ty {
    pub fn non_null_if(&self, cond: bool) -> Ty {
        if cond { self.non_null() } else { self.clone() }
    }
}

#[allow(dead_code)]
fn _unused(_: ClassKind, _: LibraryId) {}

/// The property key of a member access (`.name` or `[key]`), as an
/// expression: `"name"` or `key`.
fn access_key(access: &str) -> String {
    match access.strip_prefix('.') {
        Some(name) => format!("\"{name}\""),
        None => access
            .strip_prefix('[')
            .and_then(|a| a.strip_suffix(']'))
            .unwrap_or(access)
            .to_string(),
    }
}

/// The positive `int` divisor of the production profile's literal modulo
/// (`emit_binop_values`): a decimal literal from 1 to 2^31 - 1.
/// `dartforge_world` applies the same rule to the source literal.
pub(crate) fn literal_modulus(code: &str) -> Option<u32> {
    if code.is_empty() || !code.bytes().all(|b| b.is_ascii_digit()) || code.starts_with('0') {
        return None;
    }
    code.parse::<u32>()
        .ok()
        .filter(|k| *k >= 1 && *k <= 0x7fff_ffff)
}

/// A decimal literal from 0 to 2^31 - 1: `x & k` is non-negative.
pub(crate) fn literal_mask(code: &str) -> bool {
    literal_shift(code).is_some()
}

/// The shift count of the production profile's literal shifts
/// (`emit_binop_values`): a decimal literal from 0 to 2^31 - 1.
/// `dartforge_world` applies the same rule to the source literal.
pub(crate) fn literal_shift(code: &str) -> Option<u32> {
    if code.is_empty()
        || !code.bytes().all(|b| b.is_ascii_digit())
        || (code.len() > 1 && code.starts_with('0'))
    {
        return None;
    }
    code.parse::<u32>().ok().filter(|k| *k <= 0x7fff_ffff)
}

/// `-v`, with parentheses when the text of `v` starts with a minus: `- -x`
/// written `--x` is a decrement, and `--1` does not parse.
pub(crate) fn negation(v: &Js) -> String {
    let x = v.at(P_UNARY);
    if x.starts_with('-') {
        format!("-({x})")
    } else {
        format!("-{x}")
    }
}

/// The variables that a `for (x in …)` of the collection element `el` (or of
/// one inside it) writes.
fn for_in_targets(
    el: &CollectionElement,
    ident: &dyn Fn(ExprId) -> Option<dartforge_intern::SymbolId>,
    out: &mut Vec<dartforge_intern::SymbolId>,
) {
    match el {
        CollectionElement::If { then, else_, .. } => {
            for_in_targets(then, ident, out);
            if let Some(e) = else_ {
                for_in_targets(e, ident, out);
            }
        }
        CollectionElement::For { body, .. } => for_in_targets(body, ident, out),
        CollectionElement::ForIn { target, body, .. } => {
            if let ast::ForInTarget::Expression(t) = target {
                out.extend(ident(*t));
            }
            for_in_targets(body, ident, out);
        }
        _ => {}
    }
}
