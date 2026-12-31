//! Whether a type alias is only another name of a class
//! (`isProperRenameForTypeDeclaration`,
//! `front_end/lib/src/kernel/expression_generator_helper.dart`): it passes its
//! parameters to the class in order, each with a bound equivalent to that of the
//! parameter of the class. A constructor torn off through such an alias is the one
//! of the class; one torn off through any other alias with parameters is a function
//! of the alias:
//!
//! ```dart
//! class C<T> {}
//! typedef Same<T extends dynamic> = C<T>; // Same.new == C.new
//! typedef Num<T extends num> = C<T>;      // Num.new != C.new
//! ```

use crate::resolve::OutlineTypes;
use crate::table::{CoreTypes, Type, TypeId, TypeParamId, TypeTable};
use dartforge_elements::model::TypedefId;

/// Whether the alias `td` is a proper rename of a class or an extension type.
pub fn is_proper_rename(
    td: TypedefId,
    outline: &OutlineTypes,
    table: &TypeTable,
    core: &CoreTypes,
) -> bool {
    let alias = &outline.typedefs[td.0 as usize];
    let (class, args) = match table.get(alias.target_type) {
        Type::Interface {
            class,
            args,
            nullable: false,
        }
        | Type::ExtensionType {
            decl: class,
            args,
            nullable: false,
        } => (*class, args),
        _ => return false,
    };
    let formals = &outline.classes[class.0 as usize].type_params;
    let params = &alias.type_params;
    if args.len() != params.len() || formals.len() != params.len() {
        return false;
    }
    let passes = args.iter().zip(params).all(|(&a, &p)| {
        matches!(table.get(a), Type::TypeParameter { param, nullable: false } if *param == p)
    });
    let same = Renamed {
        from: params,
        to: formals,
        table,
        core,
    };
    passes
        && params
            .iter()
            .zip(formals)
            .all(|(&p, &f)| same.types(table.param(p).bound, table.param(f).bound, &mut Vec::new()))
}

/// Compares types up to a renaming of the parameters `from` to `to`.
struct Renamed<'a> {
    from: &'a [TypeParamId],
    to: &'a [TypeParamId],
    table: &'a TypeTable,
    core: &'a CoreTypes,
}

impl Renamed<'_> {
    fn lists(
        &self,
        a: &[TypeId],
        b: &[TypeId],
        bound: &mut Vec<(TypeParamId, TypeParamId)>,
    ) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(&x, &y)| self.types(x, y, bound))
    }

    /// Whether `a`, in terms of `from`, is mutually a subtype of `b`, in terms of
    /// `to`. `bound`: the parameters of the generic function types around them.
    fn types(&self, a: TypeId, b: TypeId, bound: &mut Vec<(TypeParamId, TypeParamId)>) -> bool {
        let top = |t| crate::ops::is_top_norm(self.table, self.core, t);
        if top(a) || top(b) {
            return top(a) && top(b);
        }
        match (self.table.get(a), self.table.get(b)) {
            (
                Type::TypeParameter { param, nullable },
                Type::TypeParameter {
                    param: other,
                    nullable: n,
                },
            ) => {
                nullable == n
                    && match bound.iter().rev().find(|(x, y)| x == param || y == other) {
                        Some(pair) => *pair == (*param, *other),
                        None => match self.from.iter().position(|p| p == param) {
                            Some(i) => self.to[i] == *other,
                            None => param == other,
                        },
                    }
            }
            (
                Type::Interface {
                    class,
                    args,
                    nullable,
                },
                Type::Interface {
                    class: other,
                    args: others,
                    nullable: n,
                },
            )
            | (
                Type::ExtensionType {
                    decl: class,
                    args,
                    nullable,
                },
                Type::ExtensionType {
                    decl: other,
                    args: others,
                    nullable: n,
                },
            ) => class == other && nullable == n && self.lists(args, others, bound),
            (
                Type::FutureOr { arg, nullable },
                Type::FutureOr {
                    arg: other,
                    nullable: n,
                },
            ) => nullable == n && self.types(*arg, *other, bound),
            (
                Type::Record {
                    positional,
                    named,
                    nullable,
                },
                Type::Record {
                    positional: others,
                    named: other_named,
                    nullable: n,
                },
            ) => {
                nullable == n
                    && self.lists(positional, others, bound)
                    && named.len() == other_named.len()
                    && named
                        .iter()
                        .zip(other_named)
                        .all(|(x, y)| x.0 == y.0 && self.types(x.1, y.1, bound))
            }
            (
                Type::Function {
                    type_params,
                    ret,
                    positional,
                    optional,
                    named,
                    nullable,
                },
                Type::Function {
                    type_params: other_params,
                    ret: other_ret,
                    positional: other_positional,
                    optional: other_optional,
                    named: other_named,
                    nullable: n,
                },
            ) => {
                if nullable != n || type_params.len() != other_params.len() {
                    return false;
                }
                let outer = bound.len();
                bound.extend(
                    type_params
                        .iter()
                        .copied()
                        .zip(other_params.iter().copied()),
                );
                let same = type_params.iter().zip(other_params).all(|(&x, &y)| {
                    self.types(self.table.param(x).bound, self.table.param(y).bound, bound)
                }) && self.types(*ret, *other_ret, bound)
                    && self.lists(positional, other_positional, bound)
                    && self.lists(optional, other_optional, bound)
                    && named.len() == other_named.len()
                    && named
                        .iter()
                        .zip(other_named)
                        .all(|(x, y)| x.0 == y.0 && x.2 == y.2 && self.types(x.1, y.1, bound));
                bound.truncate(outer);
                same
            }
            _ => self.table.canonical(a) == self.table.canonical(b),
        }
    }
}
