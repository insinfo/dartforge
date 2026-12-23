//! Members and supertypes that the tables of the inference do not record at a
//! node: the getter behind a compound assignment, the operator that writes an
//! element, the element type of an iterable.

use super::*;

/// The element type of an iterable, as far as it is needed.
#[derive(Clone, Copy)]
pub(super) enum ElementType {
    Is(TypeId),
    /// It mentions a type parameter that was replaced: it is not `dynamic`.
    Composite,
}

impl<'a> Lower<'a> {
    pub(super) fn symbol(&self, text: &str) -> Lowered<SymbolId> {
        self.input
            .interner
            .lookup(text)
            .ok_or(Refusal("name not in the program"))
    }

    /// The class whose members a value of type `t` has.
    fn member_class(&self, t: TypeId) -> Option<ClassId> {
        match self.get(t) {
            Type::Interface { class, .. } => Some(*class),
            Type::ExtensionType { .. } => None,
            Type::TypeParameter { param, .. } => {
                self.member_class(self.input.table.param(*param).bound)
            }
            Type::Intersection { bound, .. } => self.member_class(*bound),
            _ => self.input.core.object_class,
        }
    }

    /// The member called `key` (`x`, `[]=`; a setter is `x_=`) of the interface
    /// of `t`, the nearest declaration first. Which of several declarations of
    /// one interface member is found does not matter: they have the same
    /// selector, and the type of the access is the recorded one.
    pub(super) fn find_member(&self, t: TypeId, key: SymbolId) -> Lowered<Member> {
        let missing = Refusal("member not found");
        let first = self.member_class(t).ok_or(missing)?;
        let program = self.input.program;
        let library = program.unit(self.unit).library;
        let private = self.input.interner.resolve(key).starts_with('_');
        let mut queue = vec![first];
        queue.extend(self.input.core.object_class.filter(|&o| o != first));
        // `Object` is the last one.
        let mut next = 0;
        while next < queue.len() {
            let c = program.class(queue[next]);
            if let Some(&f) = c.instance_members.get(&key)
                && (!private || c.library == library)
            {
                return Ok(self.function_member(f));
            }
            for &s in c
                .supertype_class
                .iter()
                .chain(&c.mixin_classes)
                .chain(&c.interface_classes)
                .chain(&c.on_classes)
            {
                if !queue.contains(&s) {
                    queue.push(s);
                }
            }
            next += 1;
        }
        Err(missing)
    }

    /// The same, for an operator or method.
    pub(super) fn find_function(&self, t: TypeId, key: SymbolId) -> Lowered<FunctionElementId> {
        match self.find_member(t, key)? {
            Member::Function(f)
                if matches!(
                    self.kind_of(f),
                    ElementKind::Function | ElementKind::Operator
                ) =>
            {
                Ok(f)
            }
            _ => refuse("member not found"),
        }
    }

    /// The `E` of the `Iterable<E>` that `t` implements.
    pub(super) fn element_type(&self, t: TypeId) -> Option<ElementType> {
        let (class, args) = match self.get(t) {
            Type::Interface { class, args, .. } => (*class, args),
            Type::TypeParameter { param, .. } => {
                return self.element_type(self.input.table.param(*param).bound);
            }
            Type::Intersection { bound, .. } => return self.element_type(*bound),
            _ => return None,
        };
        if Some(class) == self.input.core.iterable_class {
            return args.first().map(|&a| ElementType::Is(a));
        }
        let data = &self.input.outline.classes[class.0 as usize];
        let found = data
            .supertype
            .iter()
            .chain(data.mixins.iter())
            .chain(data.interfaces.iter())
            .chain(data.on.iter())
            .find_map(|&s| self.element_type(s))?;
        let ElementType::Is(e) = found else {
            return Some(found);
        };
        if let Type::TypeParameter { param, nullable } = self.get(e)
            && let Some(i) = data.type_params.iter().position(|p| p == param)
        {
            let &a = args.get(i)?;
            return Some(if !nullable || self.is_dynamic(a) {
                ElementType::Is(a)
            } else {
                ElementType::Composite
            });
        }
        Some(if self.input.table.has_parameters(e) {
            ElementType::Composite
        } else {
            found
        })
    }
}
