//! The type of a member that `super` reaches, when the program is compiled.
//!
//! The front end of the SDK makes a method or a setter over an inherited one where the word
//! `covariant` of a supertype lets the interface take more than the implementation
//! (`ForwardingNode.finalize`, `front_end/lib/src/kernel/forwarding_node.dart`). It is a
//! member of the superclass, with the type of the interface, and `super.m(x)` calls it
//! (`lookupInstanceMember`): an argument that only the interface takes is no error, and the
//! member checks it. The analyzer uses the type of the implementation.

use super::BodyInferrer;
use crate::inheritance::{Param, written_covariance};
use crate::table::{Type, TypeId};
use dartforge_elements::model::{ClassId, ClassKind, FunctionElementId, FunctionKind};
use dartforge_frontend::ast::ParameterKind;
use dartforge_intern::SymbolId;
use std::collections::{HashMap, HashSet};

/// Why a parameter is covariant: the word (`true`), or a type parameter of its class.
type Reason = (Param, bool);

/// The member that a class has, while the superclasses and the mixins are gone through from
/// `Object` down.
#[derive(Default)]
struct Reached {
    /// The type of the member that a call runs, as the class of `super` sees it.
    target: Option<TypeId>,
    /// The reasons that the front end has given to the member so far.
    reasons: HashSet<Reason>,
}

/// The member `super.name`, or `super.name =`, of the class `class`, whose type is `this`.
struct Looked {
    class: ClassId,
    this: TypeId,
    name: SymbolId,
    key: SymbolId,
    setter: bool,
}

impl BodyInferrer<'_> {
    /// The type of `super.name` (the value taken, for a `setter`) in the class `class` of
    /// type `this`, where `found` is that of the implementation.
    pub(crate) fn type_through_super(
        &mut self,
        class: ClassId,
        this: TypeId,
        name: SymbolId,
        setter: bool,
        found: TypeId,
    ) -> TypeId {
        let key = if setter {
            self.setter_key(name)
        } else {
            Some(name)
        };
        let Some(key) = key.filter(|_| self.table.for_compile) else {
            return found;
        };
        let program = self.program;
        let data = program.class(class);
        // In a mixin, `super` has the interface of the `on` types already.
        if data.kind == ClassKind::Mixin {
            return found;
        }
        let of = Looked {
            class,
            this,
            name,
            key,
            setter,
        };
        // Without the word, no interface takes more than the implementation.
        let all = self.with_supertypes(class);
        if !self.covariance(&of, &all).iter().any(|&(_, word)| word) {
            return found;
        }
        let mut chain: Vec<ClassId> = Vec::new();
        let mut above = data.supertype_class;
        while let Some(k) = above.filter(|k| !chain.contains(k)) {
            chain.push(k);
            above = program.class(k).supertype_class;
        }
        let mut reached = Reached::default();
        for &k in chain.iter().rev() {
            self.reach_applications(&of, k, &mut reached);
            let classes = self.with_supertypes(k);
            let reasons = self.covariance(&of, &classes);
            let more = !reasons.is_subset(&reached.reasons);
            match self.declared_of(&of, k) {
                // The front end gives an abstract declaration the implementation's types.
                Some(f) if program.function(f).abstract_ => {}
                Some(f) => reached.target = Some(self.type_of_declared(&of, k, f)),
                None if more => {
                    let made = self.interface_type(&of, k);
                    if !self.put_over(&mut reached, made) {
                        continue;
                    }
                }
                None => {}
            }
            reached.reasons.extend(reasons);
        }
        self.reach_applications(&of, class, &mut reached);
        match reached.target {
            Some(t) if setter || self.returns_the_same(found, t) => t,
            _ => found,
        }
    }

    /// Goes through the applications of the mixins of `k` over its superclass, each one a
    /// class of its own.
    fn reach_applications(&mut self, of: &Looked, k: ClassId, reached: &mut Reached) {
        let program = self.program;
        let mut mixins = Vec::new();
        for &m in program.class(k).mixin_classes.iter() {
            self.add_applied(m, &mut Vec::new(), &mut mixins);
        }
        if mixins.is_empty() {
            return;
        }
        let superclass = program.class(k).supertype_class;
        let mut classes = superclass.map_or_else(Vec::new, |s| self.with_supertypes(s));
        let mut interface = superclass.and_then(|s| self.interface_type(of, s));
        for m in mixins {
            classes.extend(self.with_supertypes(m));
            let reasons = self.covariance(of, &classes);
            let more = !reasons.is_subset(&reached.reasons);
            let declared = self.declared_of(of, m);
            interface = match declared {
                Some(f) => Some(self.type_of_declared(of, m, f)),
                None => {
                    let other = self.interface_type(of, m);
                    self.more_specific(of, interface, other)
                }
            };
            match declared {
                Some(f) if !program.function(f).abstract_ => reached.target = interface,
                _ if more && !self.put_over(reached, interface) => continue,
                _ => {}
            }
            reached.reasons.extend(reasons);
        }
    }

    /// Puts a member of type `made` over the one reached, and says whether the front end does:
    /// it makes none with more parameters than that one has, which cannot take them.
    fn put_over(&self, reached: &mut Reached, made: Option<TypeId>) -> bool {
        let Some((under, over)) = reached.target.zip(made) else {
            return true;
        };
        let parameters = |t: TypeId| match self.table.get(t) {
            Type::Function {
                positional,
                optional,
                named,
                ..
            } => (positional.len() + optional.len(), named.len()),
            _ => (0, 0),
        };
        let ((has, names), (takes, other_names)) = (parameters(under), parameters(over));
        if takes > has || other_names > names {
            return false;
        }
        reached.target = made;
        true
    }

    /// Adds `m` to the mixins `out`, after those that it applies itself (`mixin class A =
    /// Object with M`). `path` has the ones being added: one that applies itself is an error
    /// that stays in the model.
    fn add_applied(&self, m: ClassId, path: &mut Vec<ClassId>, out: &mut Vec<ClassId>) {
        if !path.contains(&m) {
            path.push(m);
            for &inner in self.program.class(m).mixin_classes.iter() {
                self.add_applied(inner, path, out);
            }
            path.pop();
        }
        out.push(m);
    }

    /// `k` and its supertypes.
    fn with_supertypes(&self, k: ClassId) -> Vec<ClassId> {
        let data = self.outline.hierarchy.get(k).into_iter();
        std::iter::once(k)
            .chain(data.flat_map(|d| d.supertypes.keys().copied()))
            .collect()
    }

    fn declared_of(&self, of: &Looked, k: ClassId) -> Option<FunctionElementId> {
        let class = self.program.class(k);
        let private = self.interner.resolve(of.name).starts_with('_');
        if private && class.library != self.program.class(of.class).library {
            return None;
        }
        class.instance_members.get(&of.key).copied()
    }

    /// The type of the declaration `f` of `k`, as the class of `super` sees it.
    fn type_of_declared(&mut self, of: &Looked, k: ClassId, f: FunctionElementId) -> TypeId {
        let t = self.declared_member_type(f, of.setter).0;
        self.substitute_from_owner(of.this, of.class, k, t)
    }

    /// The type of the member in the interface of `k`, as the class of `super` sees it.
    fn interface_type(&mut self, of: &Looked, k: ClassId) -> Option<TypeId> {
        let hierarchy = &self.outline.hierarchy;
        let t = hierarchy.supertype_of(of.this, k, self.table, self.core)?;
        self.interface_member(t, of.name, of.setter).map(|m| m.ty)
    }

    /// The more specific of two types of the member: of a setter, the one that takes more.
    fn more_specific(
        &mut self,
        of: &Looked,
        a: Option<TypeId>,
        b: Option<TypeId>,
    ) -> Option<TypeId> {
        let (Some(first), Some(second)) = (a, b) else {
            return a.or(b);
        };
        let specific = |s: &mut Self, x: TypeId, y: TypeId| match of.setter {
            true => s.sub(y, x),
            false => s.sub(x, y),
        };
        if !specific(self, first, second) && specific(self, second, first) {
            return b;
        }
        a
    }

    /// Why the declarations of `classes` make the parameters of the member covariant.
    fn covariance(&self, of: &Looked, classes: &[ClassId]) -> HashSet<Reason> {
        let program = self.program;
        let mut out = HashSet::new();
        for &k in classes {
            let Some(f) = self.declared_of(of, k) else {
                continue;
            };
            let e = program.function(f);
            let field = e.kind == FunctionKind::ImplicitAccessor;
            // The word in a field is that of its setter.
            if field && !of.setter {
                continue;
            }
            out.extend(
                written_covariance(program, f)
                    .into_iter()
                    .map(|p| (p, true)),
            );
            let class_params = &self.outline.classes[k.0 as usize].type_params;
            if class_params.is_empty() {
                continue;
            }
            let by_class = |t: TypeId| {
                class_params
                    .iter()
                    .any(|&x| crate::variance::occurs_covariantly(self.table, self.outline, x, t))
            };
            if field {
                let declared = e.variable.map(|v| &self.outline.variables[v.0 as usize]);
                let t = declared.and_then(|v| v.declared_type.or(v.inferred));
                if t.is_some_and(by_class) {
                    out.insert((Param::Index(0), false));
                }
                continue;
            }
            let parameters = &self.outline.functions[f.0 as usize].parameters;
            for (i, p) in parameters.iter().enumerate() {
                if by_class(p.ty) {
                    let name = (p.external_name).filter(|_| p.kind == ParameterKind::Named);
                    out.insert((name.map_or(Param::Index(i), Param::MemberName), false));
                }
            }
        }
        out
    }

    /// The member of type `made` gives what the one of type `found` returns.
    fn returns_the_same(&mut self, found: TypeId, made: TypeId) -> bool {
        let parts = |t: TypeId| match self.table.get(t) {
            Type::Function {
                type_params, ret, ..
            } => Some((type_params.clone(), *ret)),
            _ => None,
        };
        let Some(((own, from), (others, to))) = parts(found).zip(parts(made)) else {
            return true;
        };
        // The two declarations of a generic method have type parameters of their own.
        let mut same = HashMap::default();
        for (&param, &other) in own.iter().zip(others.iter()) {
            let nullable = false;
            let t = (self.table).intern(Type::TypeParameter { param, nullable });
            same.insert(other, t);
        }
        let to = crate::ops::substitute(to, &same, self.table);
        own.len() == others.len() && self.sub(from, to)
    }
}
