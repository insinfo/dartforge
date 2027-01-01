//! Static classification of the liveness obligation of Finalizable (§22.4).
//! The lowering writes the fences (`FnBuilder::fence_scopes`, `lower/locals.rs`).

use dartforge_elements::model::ClassId;
use dartforge_types::{
    TypeId,
    hierarchy::ClassHierarchy,
    table::{Type, TypeTable},
};
use std::collections::HashSet;

/// Whether `ty` is a subtype of `FutureOr<Finalizable?>?`, as the VM's compiler asks.
/// None requires completing the proof; it is not permission to omit protection.
pub(crate) fn classify(
    table: &TypeTable,
    hierarchy: &ClassHierarchy,
    marker: Option<ClassId>,
    future: Option<ClassId>,
    ty: TypeId,
) -> Option<bool> {
    classify_from(table, hierarchy, marker, future, ty, false)
}

/// Classifies the receiver by static identity, without forging a TypeId.
pub(crate) fn classify_receiver(
    table: &TypeTable,
    hierarchy: &ClassHierarchy,
    marker: Option<ClassId>,
    future: Option<ClassId>,
    class: ClassId,
) -> Option<bool> {
    let direct = classify_class(hierarchy, marker, class);
    match future_value(table, hierarchy, future, class, &[]) {
        Some(value) if direct == Some(false) => {
            classify_from(table, hierarchy, marker, future, value, true)
        }
        _ => direct,
    }
}

/// `of_future`: `ty` is the value of a `Future`, and has to be `Finalizable?` itself.
fn classify_from(
    table: &TypeTable,
    hierarchy: &ClassHierarchy,
    marker: Option<ClassId>,
    future: Option<ClassId>,
    mut ty: TypeId,
    mut of_future: bool,
) -> Option<bool> {
    if marker.is_none() {
        return Some(false);
    }
    let mut seen_set = HashSet::new();
    loop {
        if !seen_set.insert((ty, of_future)) {
            return None;
        }
        match table.get(ty) {
            Type::Never
            | Type::Null
            | Type::Dynamic
            | Type::Void
            | Type::Function { .. }
            | Type::Record { .. } => return Some(false),
            Type::Interface { class, args, .. }
            | Type::ExtensionType {
                decl: class, args, ..
            } => {
                let direct = classify_class(hierarchy, marker, *class);
                match future_value(table, hierarchy, future, *class, args) {
                    Some(value) if direct == Some(false) && !of_future => ty = value,
                    _ => return direct,
                }
                of_future = true;
            }
            Type::FutureOr { .. } if of_future => return Some(false),
            Type::FutureOr { arg, .. } => {
                ty = *arg;
                of_future = true;
            }
            Type::TypeParameter { param, .. } => ty = table.param(*param).bound,
            Type::Intersection { bound, .. } => ty = *bound,
        }
    }
}

/// The `T` of the `Future<T>` that `class<args>` is, if it is one.
fn future_value(
    table: &TypeTable,
    hierarchy: &ClassHierarchy,
    future: Option<ClassId>,
    class: ClassId,
    args: &[TypeId],
) -> Option<TypeId> {
    let future = future?;
    if class == future {
        return args.first().copied();
    }
    let data = hierarchy.get(class)?;
    let Type::Interface { args: given, .. } = table.get(*data.supertypes.get(&future)?) else {
        return None;
    };
    let value = *given.first()?;
    // A parameter of the class is its argument. A receiver has none: its bound counts.
    let own = match table.get(value) {
        Type::TypeParameter { param, .. } => data.type_params.iter().position(|p| p == param),
        _ => None,
    };
    Some(own.and_then(|i| args.get(i).copied()).unwrap_or(value))
}

/// Whether the class is the marker or one of its subclasses.
fn classify_class(
    hierarchy: &ClassHierarchy,
    marker: Option<ClassId>,
    class: ClassId,
) -> Option<bool> {
    let Some(marker) = marker else {
        return Some(false);
    };
    if class == marker {
        return Some(true);
    }
    hierarchy
        .get(class)
        .map(|h| h.supertypes.contains_key(&marker))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dartforge_intern::Interner;
    use dartforge_types::{
        hierarchy::ClassHierarchyData,
        table::{TypeParamOwner, Variance},
    };

    #[test]
    fn identity_supertypes_nullability_futureor_and_extension() {
        let mut table = TypeTable::new();
        let marker = ClassId(0);
        let target = table.intern(Type::Interface {
            class: marker,
            args: Box::new([]),
            nullable: false,
        });
        let mut hierarchy = ClassHierarchy::new(3);
        let mut sub = ClassHierarchyData::default();
        sub.supertypes.insert(marker, target);
        hierarchy.set(ClassId(1), sub);
        hierarchy.set(ClassId(2), ClassHierarchyData::default());
        for class in [marker, ClassId(1), ClassId(2)] {
            for nullable in [false, true] {
                let t = table.intern(Type::Interface {
                    class,
                    args: Box::new([]),
                    nullable,
                });
                let future = table.intern(Type::FutureOr { arg: t, nullable });
                let ext = table.intern(Type::ExtensionType {
                    decl: class,
                    args: Box::new([]),
                    nullable,
                });
                for ty in [t, future, ext] {
                    assert_eq!(
                        classify(&table, &hierarchy, Some(marker), None, ty),
                        Some(class != ClassId(2))
                    );
                }
            }
        }
        let never = table.intern(Type::Never);
        let future = table.intern(Type::FutureOr {
            arg: never,
            nullable: true,
        });
        assert_eq!(
            classify(&table, &hierarchy, Some(marker), None, future),
            Some(false)
        );
        let unknown = table.intern(Type::Interface {
            class: ClassId(3),
            args: Box::new([]),
            nullable: false,
        });
        assert_eq!(
            classify(&table, &hierarchy, Some(marker), None, unknown),
            None
        );
    }

    #[test]
    fn a_future_of_finalizable_counts_and_a_future_of_that_does_not() {
        let mut table = TypeTable::new();
        let mut interner = Interner::new();
        let [marker, future, other, own] = [ClassId(0), ClassId(1), ClassId(2), ClassId(3)];
        let mut of = |class, args: &[TypeId]| {
            table.intern(Type::Interface {
                class,
                args: args.into(),
                nullable: false,
            })
        };
        let finalizable = of(marker, &[]);
        let plain = of(other, &[]);
        let object = of(ClassId(4), &[]);
        let yes = of(future, &[finalizable]);
        let no = of(future, &[plain]);
        let twice = of(future, &[yes]);
        let owned = of(own, &[finalizable]);
        let owned_plain = of(own, &[plain]);
        let param = table.alloc_type_param(
            interner.intern("T"),
            TypeParamOwner::Class(own),
            object,
            Variance::Unspecified,
        );
        let t = table.intern(Type::TypeParameter {
            param,
            nullable: false,
        });
        let as_future = table.intern(Type::Interface {
            class: future,
            args: Box::new([t]),
            nullable: false,
        });
        let either = table.intern(Type::FutureOr {
            arg: yes,
            nullable: false,
        });
        let mut hierarchy = ClassHierarchy::new(5);
        for class in [future, other, ClassId(4)] {
            hierarchy.set(class, ClassHierarchyData::default());
        }
        let mut data = ClassHierarchyData {
            type_params: Box::new([param]),
            ..Default::default()
        };
        data.supertypes.insert(future, as_future);
        hierarchy.set(own, data);
        let (m, f) = (Some(marker), Some(future));
        for (ty, expected) in [
            (yes, true),
            (no, false),
            (twice, false),
            (either, false),
            (owned, true),
            (owned_plain, false),
        ] {
            assert_eq!(
                classify(&table, &hierarchy, m, f, ty),
                Some(expected),
                "{:?}",
                table.get(ty)
            );
        }
        // `this` in `class own<T> implements Future<T>`: what the bound says.
        let receiver = |table: &TypeTable| classify_receiver(table, &hierarchy, m, f, own);
        assert_eq!(receiver(&table), Some(false));
        table.set_type_param_bound(param, finalizable);
        assert_eq!(receiver(&table), Some(true));
    }

    #[test]
    fn limits_promotion_and_recursion_give_no_false_proof() {
        let mut table = TypeTable::new();
        let mut interner = Interner::new();
        let marker = ClassId(0);
        let target = table.intern(Type::Interface {
            class: marker,
            args: Box::new([]),
            nullable: false,
        });
        let param = table.alloc_type_param(
            interner.intern("T"),
            TypeParamOwner::GenericFunctionType,
            target,
            Variance::Unspecified,
        );
        let t = table.intern(Type::TypeParameter {
            param,
            nullable: true,
        });
        let hierarchy = ClassHierarchy::new(1);
        assert_eq!(
            classify(&table, &hierarchy, Some(marker), None, t),
            Some(true)
        );
        let promoted = table.intern(Type::Intersection {
            param,
            bound: target,
            nullable: false,
        });
        assert_eq!(
            classify(&table, &hierarchy, Some(marker), None, promoted),
            Some(true)
        );
        table.set_type_param_bound(param, t);
        assert_eq!(classify(&table, &hierarchy, Some(marker), None, t), None);
    }
}
