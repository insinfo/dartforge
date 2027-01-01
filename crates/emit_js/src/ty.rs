//! Emitter types: an own representation, independent of the `TypeTable`, so
//! that types can be built freely during emission (the table is immutable here).

use dartforge_elements::model::ClassId;
use rustc_hash::FxHashMap as HashMap;

/// Required positional, optional positional and sorted named parameter types.
///
/// ```
/// use dartforge_emit_js::ty::ParameterTypes;
/// let parameters: ParameterTypes = (vec![], vec![], vec![]);
/// assert!(parameters.0.is_empty());
/// ```
pub type ParameterTypes = (Vec<Ty>, Vec<Ty>, Vec<(String, Ty, bool)>);

/// Type parameter: a unique `id` (the `TypeTable` one for outline parameters;
/// high ids for the ones the emitter creates in generic closures).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TyParam {
    pub id: u32,
    pub name: String,
    pub bound: Box<Ty>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    Dynamic,
    Void,
    Never,
    Null,
    Iface {
        class: ClassId,
        args: Vec<Ty>,
        nullable: bool,
    },
    Fn {
        type_params: Vec<TyParam>,
        ret: Box<Ty>,
        pos: Vec<Ty>,
        opt: Vec<Ty>,
        /// `(name, type, required)`, sorted by name.
        named: Vec<(String, Ty, bool)>,
        nullable: bool,
    },
    Record {
        pos: Vec<Ty>,
        /// Sorted by name.
        named: Vec<(String, Ty)>,
        nullable: bool,
    },
    Param {
        id: u32,
        name: String,
        nullable: bool,
    },
    FutureOr {
        arg: Box<Ty>,
        nullable: bool,
    },
}

impl Ty {
    pub fn iface(class: ClassId) -> Ty {
        Ty::Iface {
            class,
            args: vec![],
            nullable: false,
        }
    }
    pub fn iface_args(class: ClassId, args: Vec<Ty>) -> Ty {
        Ty::Iface {
            class,
            args,
            nullable: false,
        }
    }
    pub fn is_dynamic(&self) -> bool {
        matches!(self, Ty::Dynamic)
    }
    pub fn is_nullable(&self) -> bool {
        match self {
            Ty::Dynamic | Ty::Void | Ty::Null => true,
            Ty::Never => false,
            Ty::Iface { nullable, .. }
            | Ty::Fn { nullable, .. }
            | Ty::Record { nullable, .. }
            | Ty::Param { nullable, .. }
            | Ty::FutureOr { nullable, .. } => *nullable,
        }
    }
    pub fn with_nullable(&self, n: bool) -> Ty {
        let mut t = self.clone();
        match &mut t {
            Ty::Iface { nullable, .. }
            | Ty::Fn { nullable, .. }
            | Ty::Record { nullable, .. }
            | Ty::Param { nullable, .. }
            | Ty::FutureOr { nullable, .. } => *nullable = n,
            Ty::Never if n => return Ty::Null,
            _ => {}
        }
        t
    }
    pub fn non_null(&self) -> Ty {
        match self {
            Ty::Null => Ty::Never,
            _ => self.with_nullable(false),
        }
    }
    pub fn class(&self) -> Option<ClassId> {
        match self {
            Ty::Iface { class, .. } => Some(*class),
            _ => None,
        }
    }
    pub fn args(&self) -> &[Ty] {
        match self {
            Ty::Iface { args, .. } => args,
            _ => &[],
        }
    }
    pub fn is_class(&self, c: Option<ClassId>) -> bool {
        match (self, c) {
            (Ty::Iface { class, .. }, Some(c)) => *class == c,
            _ => false,
        }
    }
    pub fn instantiate_function(mut self, args: &[Ty]) -> Ty {
        let Ty::Fn { type_params, .. } = &mut self else {
            return Ty::Dynamic;
        };
        let map = type_params
            .drain(..)
            .map(|p| p.id)
            .zip(args.iter().cloned())
            .collect();
        self.subst_prop(&map)
    }

    /// Substitutes type parameters using the map.
    pub fn subst(&self, map: &HashMap<u32, Ty>) -> Ty {
        if map.is_empty() {
            return self.clone();
        }
        match self {
            Ty::Dynamic | Ty::Void | Ty::Never | Ty::Null => self.clone(),
            Ty::Iface {
                class,
                args,
                nullable,
            } => Ty::Iface {
                class: *class,
                args: args.iter().map(|a| a.subst(map)).collect(),
                nullable: *nullable,
            },
            Ty::Fn {
                type_params,
                ret,
                pos,
                opt,
                named,
                nullable,
            } => Ty::Fn {
                type_params: type_params
                    .iter()
                    .map(|p| TyParam {
                        id: p.id,
                        name: p.name.clone(),
                        bound: Box::new(p.bound.subst(map)),
                    })
                    .collect(),
                ret: Box::new(ret.subst(map)),
                pos: pos.iter().map(|a| a.subst(map)).collect(),
                opt: opt.iter().map(|a| a.subst(map)).collect(),
                named: named
                    .iter()
                    .map(|(n, t, r)| (n.clone(), t.subst(map), *r))
                    .collect(),
                nullable: *nullable,
            },
            Ty::Record {
                pos,
                named,
                nullable,
            } => Ty::Record {
                pos: pos.iter().map(|a| a.subst(map)).collect(),
                named: named
                    .iter()
                    .map(|(n, t)| (n.clone(), t.subst(map)))
                    .collect(),
                nullable: *nullable,
            },
            Ty::Param { id, nullable, .. } => match map.get(id) {
                Some(t) => {
                    if *nullable {
                        t.with_nullable(true)
                    } else {
                        t.clone()
                    }
                }
                None => self.clone(),
            },
            Ty::FutureOr { arg, nullable } => Ty::FutureOr {
                arg: Box::new(arg.subst(map)),
                nullable: *nullable,
            },
        }
    }
    /// Like [`Ty::subst`], consuming the type: with an empty map it returns
    /// the value itself instead of cloning the whole tree.
    pub fn subst_prop(self, map: &HashMap<u32, Ty>) -> Ty {
        if map.is_empty() {
            self
        } else {
            self.subst(map)
        }
    }

    /// [`Ty::subst`] by the upper types of `map`, with `Never` instead where
    /// the parameter is in a contravariant position (`against` for the whole
    /// type). The bounds of a generic function type take the upper types.
    pub fn subst_by_position(&self, map: &HashMap<u32, Ty>, against: bool) -> Ty {
        let by = |t: &Ty| t.subst_by_position(map, against);
        let flipped = |t: &Ty| t.subst_by_position(map, !against);
        match self {
            Ty::Dynamic | Ty::Void | Ty::Never | Ty::Null => self.clone(),
            Ty::Iface {
                class,
                args,
                nullable,
            } => Ty::Iface {
                class: *class,
                args: args.iter().map(by).collect(),
                nullable: *nullable,
            },
            Ty::Fn {
                type_params,
                ret,
                pos,
                opt,
                named,
                nullable,
            } => {
                // A bound that mentions a replaced parameter makes the whole
                // type take the upper types (`replace_rec` of the analysis).
                let mut bound = Vec::new();
                for p in type_params {
                    p.bound.collect_params(&mut bound);
                }
                if bound.iter().any(|id| map.contains_key(id)) {
                    return self.subst(map);
                }
                Ty::Fn {
                    type_params: type_params.clone(),
                    ret: Box::new(by(ret)),
                    pos: pos.iter().map(flipped).collect(),
                    opt: opt.iter().map(flipped).collect(),
                    named: (named.iter())
                        .map(|(n, t, required)| (n.clone(), flipped(t), *required))
                        .collect(),
                    nullable: *nullable,
                }
            }
            Ty::Record {
                pos,
                named,
                nullable,
            } => Ty::Record {
                pos: pos.iter().map(by).collect(),
                named: named.iter().map(|(n, t)| (n.clone(), by(t))).collect(),
                nullable: *nullable,
            },
            Ty::Param { id, nullable, .. } if against && map.contains_key(id) => {
                Ty::Never.with_nullable(*nullable)
            }
            Ty::Param { .. } => self.subst(map),
            Ty::FutureOr { arg, nullable } => Ty::FutureOr {
                arg: Box::new(by(arg)),
                nullable: *nullable,
            },
        }
    }

    /// The type with `top` in place of each `dynamic` and `void`. The emitter's
    /// subtyping accepts a `dynamic` as any type; with `Object?` as `top` the
    /// answer is that of the language.
    pub fn with_tops(&self, top: &Ty) -> Ty {
        let all = |ts: &[Ty]| ts.iter().map(|t| t.with_tops(top)).collect::<Vec<_>>();
        match self {
            Ty::Dynamic | Ty::Void => top.clone(),
            Ty::Never | Ty::Null | Ty::Param { .. } => self.clone(),
            Ty::Iface {
                class,
                args,
                nullable,
            } => Ty::Iface {
                class: *class,
                args: all(args),
                nullable: *nullable,
            },
            Ty::Fn {
                type_params,
                ret,
                pos,
                opt,
                named,
                nullable,
            } => Ty::Fn {
                type_params: type_params.clone(),
                ret: Box::new(ret.with_tops(top)),
                pos: all(pos),
                opt: all(opt),
                named: named
                    .iter()
                    .map(|(n, t, required)| (n.clone(), t.with_tops(top), *required))
                    .collect(),
                nullable: *nullable,
            },
            Ty::Record {
                pos,
                named,
                nullable,
            } => Ty::Record {
                pos: all(pos),
                named: named
                    .iter()
                    .map(|(n, t)| (n.clone(), t.with_tops(top)))
                    .collect(),
                nullable: *nullable,
            },
            Ty::FutureOr { arg, nullable } => Ty::FutureOr {
                arg: Box::new(arg.with_tops(top)),
                nullable: *nullable,
            },
        }
    }

    /// Collects the ids of the type parameters used.
    pub fn collect_params(&self, out: &mut Vec<u32>) {
        match self {
            Ty::Dynamic | Ty::Void | Ty::Never | Ty::Null => {}
            Ty::Iface { args, .. } => args.iter().for_each(|a| a.collect_params(out)),
            Ty::Fn {
                type_params,
                ret,
                pos,
                opt,
                named,
                ..
            } => {
                ret.collect_params(out);
                pos.iter().for_each(|a| a.collect_params(out));
                opt.iter().for_each(|a| a.collect_params(out));
                named.iter().for_each(|(_, t, _)| t.collect_params(out));
                type_params.iter().for_each(|p| p.bound.collect_params(out));
                // The function type's own parameters are bound; remove them.
                out.retain(|id| !type_params.iter().any(|p| p.id == *id));
            }
            Ty::Record { pos, named, .. } => {
                pos.iter().for_each(|a| a.collect_params(out));
                named.iter().for_each(|(_, t)| t.collect_params(out));
            }
            Ty::Param { id, .. } => {
                if !out.contains(id) {
                    out.push(*id)
                }
            }
            Ty::FutureOr { arg, .. } => arg.collect_params(out),
        }
    }
    pub fn mentions_params(&self) -> bool {
        let mut v = Vec::new();
        self.collect_params(&mut v);
        !v.is_empty()
    }

    /// True if **no** `Ty::Param` appears in the tree, including the ones
    /// bound by a function type. Does not allocate (unlike
    /// [`Ty::mentions_params`]) and is conservative: it decides whether the
    /// result of a conversion depends on the runtime type environment.
    pub fn has_no_params(&self) -> bool {
        match self {
            Ty::Dynamic | Ty::Void | Ty::Never | Ty::Null => true,
            Ty::Param { .. } => false,
            Ty::Iface { args, .. } => args.iter().all(|a| a.has_no_params()),
            Ty::Fn {
                type_params,
                ret,
                pos,
                opt,
                named,
                ..
            } => {
                type_params.is_empty()
                    && ret.has_no_params()
                    && pos.iter().all(|a| a.has_no_params())
                    && opt.iter().all(|a| a.has_no_params())
                    && named.iter().all(|(_, t, _)| t.has_no_params())
            }
            Ty::Record { pos, named, .. } => {
                pos.iter().all(|a| a.has_no_params())
                    && named.iter().all(|(_, t)| t.has_no_params())
            }
            Ty::FutureOr { arg, .. } => arg.has_no_params(),
        }
    }
}
