//! The values a declared type admits (`CommonMasks.createFromStaticType`,
//! `inferrer/typemasks/masks.dart:319-445`).

use crate::value::{Classes, Value, kind};
use dartforge_types::table::{CoreTypes, Type, TypeId, TypeTable};

/// `AbstractValueWithPrecision`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Declared {
    /// Every value that has the type is in it.
    pub value: Value,
    /// Every value in it has the type: `x is T` is `x` being in it.
    pub precise: bool,
}

/// What is needed to read a declared type. `representation` gives the
/// representation type of an extension type, in terms of its own parameters.
pub struct DeclaredTypes<'a> {
    pub classes: &'a Classes,
    pub table: &'a TypeTable,
    pub core: &'a CoreTypes,
    pub representation: &'a dyn Fn(dartforge_elements::model::ClassId) -> Option<TypeId>,
}

/// More bounds or representations than this one inside the other are a cycle,
/// which is an error already reported.
const MAX_DEPTH: u32 = 64;

impl DeclaredTypes<'_> {
    pub fn of(&self, t: TypeId) -> Declared {
        self.at(t, 0)
    }

    /// `isTopType` after erasure: `dynamic`, `void`, `Object?`.
    pub fn is_top(&self, t: TypeId) -> bool {
        match self.table.get(t) {
            Type::Dynamic | Type::Void => true,
            Type::Interface {
                class, nullable, ..
            } => *nullable && *class == self.classes.object(),
            Type::FutureOr { arg, .. } => self.is_top(*arg),
            _ => false,
        }
    }

    fn at(&self, t: TypeId, depth: u32) -> Declared {
        let any = Declared {
            value: self.classes.any(),
            precise: false,
        };
        if depth > MAX_DEPTH {
            return any;
        }
        if self.is_top(t) {
            return Declared {
                precise: true,
                ..any
            };
        }
        let with_null = |d: Declared, nullable: bool| Declared {
            value: if nullable {
                d.value.with(kind::NULL)
            } else {
                d.value
            },
            ..d
        };
        match self.table.get(t) {
            Type::Dynamic | Type::Void => any,
            Type::Never => Declared {
                value: Value::EMPTY,
                precise: true,
            },
            Type::Null => Declared {
                value: Value::NULL,
                precise: true,
            },
            Type::Interface {
                class,
                args,
                nullable,
            } => {
                // An interop class is any JavaScript object to a check, but not
                // to a program that never compares them: not precise. The type
                // arguments are ignored when every one is a top type.
                let precise =
                    !self.classes.is_interop(*class) && args.iter().all(|&a| self.is_top(a));
                let value = self.classes.instances(*class);
                with_null(Declared { value, precise }, *nullable)
            }
            Type::Function { nullable, .. } => {
                let value = match self.core.function_class {
                    Some(f) => self.classes.instances(f),
                    None => Value::FUNCTION,
                };
                let d = Declared {
                    value,
                    precise: false,
                };
                with_null(d, *nullable)
            }
            // The fields are a refinement, which only the inference builds.
            Type::Record { nullable, .. } => {
                let d = Declared {
                    value: Value::of(kind::RECORD),
                    precise: false,
                };
                with_null(d, *nullable)
            }
            // `type is TypeVariableType`: the bound, never precise.
            Type::TypeParameter { param, nullable } => {
                let bound = self.table.param(*param).bound;
                let d = Declared {
                    precise: false,
                    ..self.at(bound, depth + 1)
                };
                with_null(d, *nullable)
            }
            Type::Intersection { bound, .. } => Declared {
                precise: false,
                ..self.at(*bound, depth + 1)
            },
            Type::ExtensionType { decl, nullable, .. } => match (self.representation)(*decl) {
                Some(r) => {
                    let d = Declared {
                        precise: false,
                        ..self.at(r, depth + 1)
                    };
                    with_null(d, *nullable)
                }
                None => any,
            },
            // `createFromStaticType` has no case for it either.
            Type::FutureOr { .. } => any,
        }
    }
}
