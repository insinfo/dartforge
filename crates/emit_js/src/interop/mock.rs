//! Whether a class can stand for a `@staticInterop` one in
//! `createStaticInteropMock` (`StaticInteropMockValidator`).

use super::exports::{Exports, Kind, Member, Node};
use super::text::Style;
use super::{
    Check, ClassId, ExtensionId, FunctionElementId, FunctionKind, FunctionRef, Span, Type, TypeId,
    UnitId, VariableRef,
};
use rustc_hash::FxHashMap as HashMap;
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

#[derive(Default)]
pub(super) struct State {
    /// The extensions on each `@staticInterop` class, in the whole program.
    extensions: Option<HashMap<ClassId, Vec<ExtensionId>>>,
    interfaces: HashMap<ClassId, Rc<Interface>>,
}

/// The external instance members of a class's extensions, by JavaScript name.
type Interface = BTreeMap<String, Vec<Descriptor>>;

struct Descriptor {
    /// `Extension.member`, with `=` for a setter.
    label: String,
    kind: Kind,
    /// Of the getter or the setter's parameter, or the function type; the type
    /// parameters replaced by their bounds.
    ty: TypeId,
}

impl Check<'_> {
    /// Both type arguments are known to be classes, the second one exportable.
    pub(super) fn mock(
        &mut self,
        u: UnitId,
        span: Span,
        js: ClassId,
        dart: ClassId,
        exports: &Exports,
    ) {
        let interface = self.interface(js);
        let class = self.name(dart);
        for (property, wanted) in interface.iter() {
            let mut implemented = false;
            if let Some(members) = exports.members.get(property) {
                if let [m] = &members[..]
                    && m.kind == Kind::Method
                {
                    implemented = wanted.iter().any(|d| self.implements(Some(m), d));
                } else {
                    let (getter, setter) = getter_and_setter(members);
                    let mut half = |kind, member: Option<&Member>| {
                        let mut of_kind = wanted.iter().filter(|d| d.kind == kind).peekable();
                        let asked = of_kind.peek().is_some();
                        (asked, of_kind.any(|d| self.implements(member, d)))
                    };
                    let (reads, reads_ok) = half(Kind::Getter, getter);
                    let (writes, writes_ok) = half(Kind::Setter, setter);
                    implemented = reads_ok || writes_ok;
                    if reads && writes && reads_ok != writes_ok {
                        let (has, lacks, kind) = if reads_ok {
                            ("getter", "setter", Kind::Setter)
                        } else {
                            ("setter", "getter", Kind::Getter)
                        };
                        let missing = self.list(wanted.iter().filter(|d| d.kind == kind));
                        self.report(u, span, format!("Dart class '{class}' has a {has}, but does not have a {lacks} to implement any of the following extension member(s) with export name '{property}': {missing}."));
                    }
                }
            }
            if !implemented {
                let missing = self.list(wanted.iter());
                self.report(u, span, format!("Dart class '{class}' does not have any members that implement any of the following extension member(s) with export name '{property}': {missing}."));
            }
        }
    }

    /// `getAsErrorString`.
    fn list<'d>(&self, wanted: impl Iterator<Item = &'d Descriptor>) -> String {
        let mut all: Vec<_> = wanted
            .map(|d| {
                let ty = self.write(d.ty, Style::Text);
                let ty = match d.kind {
                    Kind::Getter => format!("{ty} Function()"),
                    Kind::Setter => format!("void Function({ty})"),
                    _ => ty,
                };
                format!("{} (FunctionType({ty}))", d.label)
            })
            .collect();
        all.sort_unstable();
        all.join(", ")
    }

    fn implements(&mut self, member: Option<&Member>, wanted: &Descriptor) -> bool {
        let Some(member) = member else { return false };
        // A type without a value here has nothing to refuse.
        let Some(ty) = self.member_type(member) else {
            return true;
        };
        let ty = self.to_bounds(ty);
        match wanted.kind {
            Kind::Getter => member.is_getter() && self.eval.sub(ty, wanted.ty),
            Kind::Setter => member.is_setter() && self.eval.sub(wanted.ty, ty),
            _ => member.kind == Kind::Method && self.eval.sub(ty, wanted.ty),
        }
    }

    /// The type of the value read or written, or of the method.
    fn member_type(&mut self, m: &Member) -> Option<TypeId> {
        let p = self.eval.program;
        match m.node {
            Node::Function(unit, function) => {
                let index = p.index();
                let functions = &index.unit_functions[unit.0 as usize];
                let node = FunctionRef::Function { unit, function };
                let &f = functions.iter().find(|&&f| p.function(f).node == node)?;
                let sig = &self.eval.outline.functions[f.0 as usize];
                Some(match m.kind {
                    Kind::Getter => sig.return_type,
                    Kind::Setter => sig.parameters.first()?.ty,
                    _ => sig.signature,
                })
            }
            Node::Field(unit, member, index) => {
                let variables = &p.index().unit_variables[unit.0 as usize];
                let node = VariableRef::Field {
                    unit,
                    member,
                    index,
                };
                let &v = variables.iter().find(|&&v| p.variable(v).node == node)?;
                let data = &self.eval.outline.variables[v.0 as usize];
                data.declared_type.or(data.inferred)
            }
        }
    }

    /// `_computeImplementableExtensionMembers`: of the class and of its
    /// supertypes.
    fn interface(&mut self, js: ClassId) -> Rc<Interface> {
        if let Some(i) = self.mocks.interfaces.get(&js) {
            return i.clone();
        }
        let p = self.eval.program;
        let mut interface = Interface::new();
        let mut seen = HashSet::new();
        let mut pending = vec![js];
        while let Some(c) = pending.pop() {
            if !seen.insert(c) {
                continue;
            }
            for e in self.extensions_on(c) {
                for f in self.external_members(e) {
                    let (name, d) = self.descriptor(e, f);
                    interface.entry(name).or_default().push(d);
                }
            }
            let class = p.class(c);
            pending.extend(class.supertype_class);
            pending.extend(&class.mixin_classes);
            pending.extend(&class.interface_classes);
        }
        let interface = Rc::new(interface);
        self.mocks.interfaces.insert(js, interface.clone());
        interface
    }

    fn extensions_on(&mut self, c: ClassId) -> Vec<ExtensionId> {
        if self.mocks.extensions.is_none() {
            let p = self.eval.program;
            let mut all: HashMap<ClassId, Vec<ExtensionId>> = HashMap::default();
            for (i, e) in p.extensions.iter().enumerate() {
                if p.library(e.library).is_sdk {
                    continue;
                }
                let on = self.eval.outline.extensions[i].on;
                if let &Type::Interface { class, .. } = self.eval.table.get(on)
                    && self.class_marks(class).static_interop
                {
                    all.entry(class).or_default().push(ExtensionId(i as u32));
                }
            }
            self.mocks.extensions = Some(all);
        }
        let all = self.mocks.extensions.as_ref();
        all.and_then(|a| a.get(&c)).cloned().unwrap_or_default()
    }

    fn external_members(&self, e: ExtensionId) -> Vec<FunctionElementId> {
        let p = self.eval.program;
        let members = p.extension(e).instance_members.values().copied();
        let mut all: Vec<_> = members
            .filter(|&f| {
                let f = p.function(f);
                f.external && !f.static_ && f.kind != FunctionKind::Operator
            })
            .collect();
        all.sort_unstable();
        all
    }

    fn descriptor(&mut self, e: ExtensionId, f: FunctionElementId) -> (String, Descriptor) {
        let p = self.eval.program;
        let names = self.eval.interner;
        let element = p.function(f);
        // The setter of a field is an element of its own (`x_=`).
        let own = match element.variable {
            Some(v) => p.variable(v).name,
            None => element.name,
        };
        let own = names.resolve(own);
        let sig = &self.eval.outline.functions[f.0 as usize];
        let (kind, ty) = match element.kind {
            FunctionKind::Function => (Kind::Method, sig.signature),
            _ => match sig.parameters.first() {
                Some(p) => (Kind::Setter, p.ty),
                None => (Kind::Getter, sig.return_type),
            },
        };
        let own = own.strip_suffix("_=").unwrap_or(own);
        let renamed = self.function_marks(f).js_name.clone();
        let extension = p
            .extension(e)
            .name
            .map_or("<unnamed>", |n| names.resolve(n));
        let set = if kind == Kind::Setter { "=" } else { "" };
        let label = format!("{extension}.{own}{set}");
        let ty = self.without_parameters(ty);
        let ty = self.to_bounds(ty);
        let name = if renamed.is_empty() {
            own.to_owned()
        } else {
            renamed
        };
        (name, Descriptor { label, kind, ty })
    }

    /// A method's own type parameters do not count: only their bounds do.
    fn without_parameters(&mut self, ty: TypeId) -> TypeId {
        let mut t = self.eval.table.get(ty).clone();
        if let Type::Function { type_params, .. } = &mut t
            && !type_params.is_empty()
        {
            *type_params = Box::default();
            return self.eval.table.intern(t);
        }
        ty
    }

    /// `TypeParameterResolver`: each type parameter by its bound, which loses
    /// the `?` of `T?`.
    fn to_bounds(&mut self, ty: TypeId) -> TypeId {
        if let &Type::TypeParameter { param, .. } = self.eval.table.get(ty) {
            return self.bound(param);
        }
        let mut t = self.eval.table.get(ty).clone();
        match &mut t {
            Type::Interface { args, .. } | Type::ExtensionType { args, .. } => {
                self.all_to_bounds(args);
            }
            Type::FutureOr { arg, .. } => *arg = self.to_bounds(*arg),
            Type::Record {
                positional, named, ..
            } => {
                self.all_to_bounds(positional);
                for (_, t) in named.iter_mut() {
                    *t = self.to_bounds(*t);
                }
            }
            Type::Function {
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                *ret = self.to_bounds(*ret);
                self.all_to_bounds(positional);
                self.all_to_bounds(optional);
                for (_, t, _) in named.iter_mut() {
                    *t = self.to_bounds(*t);
                }
            }
            _ => return ty,
        }
        if t == *self.eval.table.get(ty) {
            return ty;
        }
        self.eval.table.intern(t)
    }

    fn all_to_bounds(&mut self, types: &mut [TypeId]) {
        for t in types {
            *t = self.to_bounds(*t);
        }
    }
}

/// `getGetterSetter`: of a field of which a subclass overrides one half, the
/// half that remains.
fn getter_and_setter(members: &[Member]) -> (Option<&Member>, Option<&Member>) {
    let only = |kinds: &[Kind]| members.iter().find(|m| kinds.contains(&m.kind));
    let field = only(&[Kind::Field]);
    (
        only(&[Kind::Getter, Kind::FinalField]).or(field),
        only(&[Kind::Setter]).or(field),
    )
}
