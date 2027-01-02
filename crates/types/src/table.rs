//! Type representation and hash-consed table (`TypeTable`).
//!
//! Memory discipline (docs/FRONTEND-ARQUITETURA.md §2):
//! - Semantic types are hash-consed: a single [`TypeId`] per structurally equal type.
//! - Nullability is part of the structural identity (`int` ≠ `int?`).
//! - No cyclic heap pointers (`Rc`/`RefCell` forbidden); nodes reference other
//!   types exclusively through [`TypeId`] and [`TypeParamId`].
//! - Continuous tracking of `payload_bytes` and the type count for plateau
//!   monitoring in the compiler and the LSP.

use dartforge_elements::model::{
    ClassId, ExtensionId, FunctionElementId, LibraryId, Program, TypedefId,
};
use dartforge_intern::{Interner, SymbolId};
use hashbrown::HashTable;
use rustc_hash::{FxBuildHasher, FxHashMap};
use std::hash::BuildHasher;

/// Identifier of a type interned in the [`TypeTable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeId(pub u32);

/// Identifier of a type parameter in the [`TypeTable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TypeParamId(pub u32);

/// Owner of a type parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeParamOwner {
    Class(ClassId),
    Extension(ExtensionId),
    Typedef(TypedefId),
    Function(FunctionElementId),
    GenericFunctionType,
}

/// Variance of a type parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Variance {
    #[default]
    Unspecified,
    Covariant,
    Contravariant,
    Invariant,
}

/// Metadata of a type parameter registered in the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeParameterData {
    pub name: SymbolId,
    pub owner: TypeParamOwner,
    pub bound: TypeId,
    pub variance: Variance,
    /// The bound was written (`T extends Object?`), and is not the implicit
    /// `Object?`: instantiation to bounds and display tell them apart.
    pub explicit: bool,
    /// What the parameter is when nobody gives its argument (the CFE's
    /// `TypeParameter.defaultType`), where those of its declaration are not the
    /// instantiation to bounds because of a position: `void Function(Never)` for
    /// `T extends void Function(T)` ([`crate::ops::record_default_types`]).
    pub default_type: Option<TypeId>,
}

/// Semantic representation of a Dart 3 type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    /// The `dynamic` type.
    Dynamic,
    /// The `void` type.
    Void,
    /// The `Never` type (bottom of the type system).
    Never,
    /// The `Null` type.
    Null,
    /// Interface type of a class, mixin or enum: `C<T1, ..., Tn>` or `C<T1, ..., Tn>?`.
    Interface {
        class: ClassId,
        args: Box<[TypeId]>,
        nullable: bool,
    },
    /// Structural function type: `U Function<X extends B>(P, [O], {N})`.
    Function {
        type_params: Box<[TypeParamId]>,
        ret: TypeId,
        positional: Box<[TypeId]>,
        optional: Box<[TypeId]>,
        /// Named parameters canonically ordered by `SymbolId`: `(the_name, ty, required)`.
        named: Box<[(SymbolId, TypeId, bool)]>,
        nullable: bool,
    },
    /// Tuple/record type: `(T1, ..., Tn, {N1: U1, ...})`.
    Record {
        positional: Box<[TypeId]>,
        /// Named fields canonically ordered by `SymbolId`: `(the_name, ty)`.
        named: Box<[(SymbolId, TypeId)]>,
        nullable: bool,
    },
    /// Type parameter in scope: `X` or `X?`.
    TypeParameter { param: TypeParamId, nullable: bool },
    /// Union type `FutureOr<T>` or `FutureOr<T>?`.
    FutureOr { arg: TypeId, nullable: bool },
    /// Extension type (Dart 3.3+): keeps its static identity and erases on demand.
    ExtensionType {
        decl: ClassId,
        args: Box<[TypeId]>,
        nullable: bool,
    },
    /// Promoted type variable `X & B` (`flow-analysis.md`, "promote"): only
    /// exists as the static type of a promoted read.
    ///
    /// `nullable`: the variable is `X?` and the promoted type accepts `null` too (`x is
    /// int?`, with `T? x`): `bound` keeps its `?`, and the type without the promotion
    /// is `X?`.
    Intersection {
        param: TypeParamId,
        bound: TypeId,
        nullable: bool,
    },
}

/// How deep a walk over the structure of a type, or up an inheritance chain, goes
/// before it gives up. Such a walk ends by itself; the limit is there for programs
/// with cycles that another check reports, and is far above what a real program has.
pub const MAX_NESTING: u32 = 512;

impl Type {
    /// Tells whether the type was explicitly annotated as nullable with `?`.
    pub fn is_declared_nullable(&self) -> bool {
        match self {
            Type::Dynamic | Type::Void | Type::Null | Type::Never => false,
            Type::Interface { nullable, .. }
            | Type::Function { nullable, .. }
            | Type::Record { nullable, .. }
            | Type::TypeParameter { nullable, .. }
            | Type::FutureOr { nullable, .. }
            | Type::Intersection { nullable, .. }
            | Type::ExtensionType { nullable, .. } => *nullable,
        }
    }
}

/// The hash of a type's structure, the same for the whole process.
fn structure_hash(ty: &Type) -> u64 {
    FxBuildHasher.hash_one(ty)
}

/// Original formal parameters paired with their substituted bounds.
type FormalSubstitution = (Box<[TypeParamId]>, Box<[TypeId]>);

/// Hash-consed type table.
///
/// Survives the whole compiler session and grows as the SDK and packages
/// are loaded. Guarantees that each structurally identical type gets
/// exactly the same [`TypeId`].
#[derive(Debug, Clone)]
pub struct TypeTable {
    types: Vec<Type>,
    /// For each type, whether a type parameter occurs in it
    /// ([`TypeTable::has_parameters`]).
    open: Vec<bool>,
    /// The interned types by structure: the table holds only the ids, and
    /// compares and hashes the types in [`TypeTable::types`].
    lookup: HashTable<TypeId>,
    type_params: Vec<TypeParameterData>,
    payload_bytes: usize,
    /// Types decorated for display (C9): the `typedef` alias with which the type
    /// was written (the analyzer's `TypeImpl.alias`) and `Never?` (which is
    /// `Null` semantically). Each decorated type is its own `TypeId` with the
    /// same structure as the target (`get` returns the target's), outside
    /// hash-consing; they only exist with [`TypeTable::preserve_decoration`] on
    /// (analysis: parity, LSP), never in compilation.
    display: FxHashMap<TypeId, DisplayDecoration>,
    decorated: FxHashMap<(TypeId, DisplayDecoration), TypeId>,
    canonical: FxHashMap<TypeId, TypeId>,
    /// Enables the creation of decorated types ([`TypeTable::decorate`]).
    pub preserve_decoration: bool,
    /// The types are for a compiler (JS or native), which refuses a program on
    /// its errors, and not for `analyze` or the language server: where the
    /// analyzer and the CFE disagree, the verdict is the CFE's (a `void`
    /// scrutinee, a constant `a!`…), so that no program the official compilers
    /// accept is refused. It also types patterns with the full pattern flow
    /// (`inference/patterns/matching.rs`): what a `case` that did not match says
    /// of the scrutinee reaches the next cases (after `case null`, the value is
    /// not null). `analyze` has that flow through
    /// [`TypeTable::preserve_decoration`].
    pub for_compile: bool,
    /// The program is for the web, set by the JS compilers together with
    /// [`TypeTable::for_compile`]: where `dart2js` and the VM disagree, the
    /// verdict is `dart2js`'s. An integral constant is both an `int` and a
    /// `double` (`const double d = 1.0 as int`), and an enum's constructor can be
    /// torn off.
    pub web_target: bool,
    /// With [`TypeTable::for_compile`], the bounds written through an alias with
    /// arguments (`X extends Finv<Y>`), decorated with it: the default types of
    /// the parameters depend on the alias's variances
    /// ([`crate::ops::default_types`]), which the expansion does not have. The
    /// bound itself ([`TypeParameterData::bound`]) stays plain.
    pub alias_bounds: FxHashMap<TypeParamId, TypeId>,
    /// The sentinel parameter of the unknown `_` ([`CoreTypes::unknown_param`]),
    /// displayed as `_` like in the analyzer (`B<_>`).
    pub the_unknown_param: Option<TypeParamId>,
    /// The fresh formals of a generic function type whose bounds change in a
    /// substitution (`crate::ops::substitute`), keyed by the original formals
    /// and the substituted bounds: the same substitution gives the same
    /// formals.
    pub(crate) fresh_formals: FxHashMap<FormalSubstitution, Box<[TypeParamId]>>,
    /// The type parameters without a `defaultType` in the analyzer: those of
    /// function literals and of function types written in the body
    /// (`DefaultTypesBuilder` only runs on declarations). The exhaustiveness
    /// `TypeParameterReplacer` of 3.6.2 throws on one of them
    /// (`exhaustiveness.dart:771`).
    pub without_default_type: std::collections::HashSet<TypeParamId>,
    /// The slots of type parameters nothing kept refers to any more
    /// ([`TypeTable::collect_dropping`]): [`TypeTable::alloc_type_param`]
    /// takes them before growing the arena.
    free_params: Vec<TypeParamId>,
    /// The epoch each type parameter was allocated in (parallel to
    /// `type_params`): a reload over a cut starts a new one
    /// ([`TypeTable::note_reload`]).
    param_epochs: Vec<u32>,
    epoch: u32,
    /// The reloads since the last collection: the element counts each kept
    /// (classes, extensions, typedefs, functions) and the epoch it started.
    /// A parameter allocated before a reload, whose owner that reload
    /// replaced, is dead.
    reloads: Vec<([usize; 4], u32)>,
    /// Types and type parameters right after the last collection, and how
    /// many collections there were.
    collected: (usize, usize, usize),
}

impl CoreTypes {
    /// Every type the core types hold ([`TypeTable::collect`]).
    pub fn for_each_type(&mut self, f: &mut dyn FnMut(&mut TypeId)) {
        for t in [
            &mut self.dynamic_,
            &mut self.void_,
            &mut self.never,
            &mut self.null,
            &mut self.object,
            &mut self.object_nullable,
            &mut self.int,
            &mut self.num,
            &mut self.string,
            &mut self.bool_,
            &mut self.function,
            &mut self.record,
            &mut self.double,
            &mut self.type_,
            &mut self.symbol,
            &mut self.unknown,
        ] {
            f(t);
        }
    }
}

/// Where each type of a table went in [`TypeTable::collect`].
#[derive(Debug)]
pub struct TypeRemap(Vec<u32>);

impl TypeRemap {
    /// The new id of a kept type.
    ///
    /// # Panics
    ///
    /// When `t` was not kept (a root was missing).
    pub fn get(&self, t: TypeId) -> TypeId {
        let n = self.0[t.0 as usize];
        assert!(n != u32::MAX, "type {t:?} was collected");
        TypeId(n)
    }
}

/// The types `t` is made of.
fn type_children(t: &Type, out: &mut Vec<TypeId>) {
    match t {
        Type::Interface { args, .. } | Type::ExtensionType { args, .. } => out.extend(args.iter()),
        Type::Function {
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            out.push(*ret);
            out.extend(positional.iter());
            out.extend(optional.iter());
            out.extend(named.iter().map(|(_, t, _)| *t));
        }
        Type::Record {
            positional, named, ..
        } => {
            out.extend(positional.iter());
            out.extend(named.iter().map(|(_, t)| *t));
        }
        Type::FutureOr { arg, .. } => out.push(*arg),
        Type::Intersection { bound, .. } => out.push(*bound),
        Type::Dynamic | Type::Void | Type::Never | Type::Null | Type::TypeParameter { .. } => {}
    }
}

impl TypeTable {
    /// Whether `t`, written in full, has more than `limit` types in it. Looks at no
    /// more than those.
    pub fn is_larger_than(&self, t: TypeId, limit: usize) -> bool {
        let mut pending = vec![t];
        for _ in 0..limit {
            let Some(t) = pending.pop() else {
                return false;
            };
            type_children(self.get(t), &mut pending);
        }
        !pending.is_empty()
    }
}

/// Whether `f` holds for some of the types `t` is made of.
fn type_children_any(t: &Type, f: &mut dyn FnMut(TypeId) -> bool) -> bool {
    match t {
        Type::Interface { args, .. } | Type::ExtensionType { args, .. } => {
            args.iter().any(|t| f(*t))
        }
        Type::Function {
            ret,
            positional,
            optional,
            named,
            ..
        } => {
            f(*ret)
                || positional.iter().any(|t| f(*t))
                || optional.iter().any(|t| f(*t))
                || named.iter().any(|(_, t, _)| f(*t))
        }
        Type::Record {
            positional, named, ..
        } => positional.iter().any(|t| f(*t)) || named.iter().any(|(_, t)| f(*t)),
        Type::FutureOr { arg, .. } => f(*arg),
        Type::Intersection { bound, .. } => f(*bound),
        Type::Dynamic | Type::Void | Type::Never | Type::Null | Type::TypeParameter { .. } => false,
    }
}

/// `t` with its types mapped through `f`.
fn remap_type(t: &Type, f: &dyn Fn(TypeId) -> TypeId) -> Type {
    let all = |ts: &[TypeId]| ts.iter().map(|t| f(*t)).collect();
    match t {
        Type::Interface {
            class,
            args,
            nullable,
        } => Type::Interface {
            class: *class,
            args: all(args),
            nullable: *nullable,
        },
        Type::ExtensionType {
            decl,
            args,
            nullable,
        } => Type::ExtensionType {
            decl: *decl,
            args: all(args),
            nullable: *nullable,
        },
        Type::Function {
            type_params,
            ret,
            positional,
            optional,
            named,
            nullable,
        } => Type::Function {
            type_params: type_params.clone(),
            ret: f(*ret),
            positional: all(positional),
            optional: all(optional),
            named: named.iter().map(|(s, t, r)| (*s, f(*t), *r)).collect(),
            nullable: *nullable,
        },
        Type::Record {
            positional,
            named,
            nullable,
        } => Type::Record {
            positional: all(positional),
            named: named.iter().map(|(s, t)| (*s, f(*t))).collect(),
            nullable: *nullable,
        },
        Type::FutureOr { arg, nullable } => Type::FutureOr {
            arg: f(*arg),
            nullable: *nullable,
        },
        Type::Intersection {
            param,
            bound,
            nullable,
        } => Type::Intersection {
            param: *param,
            bound: f(*bound),
            nullable: *nullable,
        },
        other => other.clone(),
    }
}

fn remap_decoration(d: &DisplayDecoration, f: &dyn Fn(TypeId) -> TypeId) -> DisplayDecoration {
    match d {
        DisplayDecoration::Alias { typedef, args } => DisplayDecoration::Alias {
            typedef: *typedef,
            args: args.iter().map(|t| f(*t)).collect(),
        },
        other => other.clone(),
    }
}

/// The display decoration of a type (see [`TypeTable`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DisplayDecoration {
    /// Written as the `typedef` alias with these arguments.
    Alias {
        typedef: dartforge_elements::model::TypedefId,
        args: Box<[TypeId]>,
    },
    /// `Never?` (estrutura `Null`).
    NeverNullable,
    /// The analyzer's `InvalidType` (`dynamic` structure): the recovery type of
    /// a name or type that does not resolve. Behaves like `dynamic`, suppresses
    /// type diagnostics and is displayed as `InvalidType`.
    Invalid,
}

impl Default for TypeTable {
    fn default() -> Self {
        Self::new()
    }
}

/// How [`TypeTable::format_with`] writes a type.
#[derive(Clone, Copy)]
struct Style {
    /// The alias, when the type was written with one.
    alias: bool,
    /// `(int,)`, and not `(int)`.
    comma: bool,
    /// Whether a named parameter that is `required` says it.
    required: bool,
    /// `x: int` in the parameters of a function, and not `int x`.
    name_first: bool,
}

impl Style {
    const ANALYZER: Style = Style {
        alias: true,
        comma: true,
        required: true,
        name_first: false,
    };
    const CFE: Style = Style {
        alias: false,
        comma: false,
        ..Style::ANALYZER
    };
}

impl TypeTable {
    /// Creates a new empty table.
    pub fn new() -> Self {
        Self {
            types: Vec::with_capacity(1024),
            open: Vec::with_capacity(1024),
            lookup: HashTable::with_capacity(1024),
            type_params: Vec::with_capacity(256),
            payload_bytes: 0,
            display: FxHashMap::default(),
            decorated: FxHashMap::default(),
            canonical: FxHashMap::default(),
            preserve_decoration: false,
            for_compile: false,
            web_target: false,
            alias_bounds: FxHashMap::default(),
            the_unknown_param: None,
            fresh_formals: FxHashMap::default(),
            without_default_type: std::collections::HashSet::new(),
            free_params: Vec::new(),
            param_epochs: Vec::with_capacity(256),
            epoch: 0,
            reloads: Vec::new(),
            collected: (0, 0, 0),
        }
    }

    /// The type `target` with the display decoration `ex` (a new `TypeId` with the
    /// same structure); without [`TypeTable::preserve_decoration`], `target` itself.
    pub fn decorate(&mut self, target: TypeId, ex: DisplayDecoration) -> TypeId {
        if !self.preserve_decoration {
            return target;
        }
        let c = self.canonical(target);
        if let Some(&d) = self.decorated.get(&(c, ex.clone())) {
            return d;
        }
        let id = TypeId(self.types.len() as u32);
        let structure = self.types[c.0 as usize].clone();
        self.types.push(structure);
        let open = self.open[c.0 as usize]
            || matches!(&ex, DisplayDecoration::Alias { args, .. }
                if args.iter().any(|a| self.open[a.0 as usize]));
        self.open.push(open);
        self.display.insert(id, ex.clone());
        self.canonical.insert(id, c);
        self.decorated.insert((c, ex), id);
        id
    }

    /// The `InvalidType` (see [`DisplayDecoration::Invalid`]); without
    /// [`TypeTable::preserve_decoration`], `dynamic` itself.
    pub fn invalid(&mut self, dynamic_: TypeId) -> TypeId {
        self.decorate(dynamic_, DisplayDecoration::Invalid)
    }

    /// Whether `t` is the `InvalidType` (at the top).
    pub fn is_invalid(&self, t: TypeId) -> bool {
        matches!(self.decoration(t), Some(DisplayDecoration::Invalid))
    }

    /// Whether `t` is the `InvalidType` or contains it in some position (type
    /// argument, parameter, return, record field): the analyzer's
    /// `hasInvalidType` (`dart/constant/has_invalid_type.dart:9-28`), which
    /// silences exhaustiveness, type argument bounds and unnecessary type
    /// warnings.
    pub fn contains_invalid(&self, t: TypeId) -> bool {
        self.contains_invalid_up_to(t, 0)
    }

    fn contains_invalid_up_to(&self, t: TypeId, prof: u32) -> bool {
        if self.is_invalid(t) {
            return true;
        }
        if prof > MAX_NESTING {
            return false;
        }
        match self.get(t) {
            Type::Interface { args, .. } | Type::ExtensionType { args, .. } => args
                .iter()
                .any(|&a| self.contains_invalid_up_to(a, prof + 1)),
            Type::Function {
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                self.contains_invalid_up_to(*ret, prof + 1)
                    || positional
                        .iter()
                        .chain(optional.iter())
                        .any(|&a| self.contains_invalid_up_to(a, prof + 1))
                    || named
                        .iter()
                        .any(|&(_, a, _)| self.contains_invalid_up_to(a, prof + 1))
            }
            Type::Record {
                positional, named, ..
            } => {
                positional
                    .iter()
                    .any(|&a| self.contains_invalid_up_to(a, prof + 1))
                    || named
                        .iter()
                        .any(|&(_, a)| self.contains_invalid_up_to(a, prof + 1))
            }
            Type::FutureOr { arg, .. } => self.contains_invalid_up_to(*arg, prof + 1),
            _ => false,
        }
    }

    /// The type without the top-level decoration (the interned one).
    pub fn canonical(&self, t: TypeId) -> TypeId {
        self.canonical.get(&t).copied().unwrap_or(t)
    }

    /// Whether no decorated type was created.
    pub fn empty_display(&self) -> bool {
        self.display.is_empty()
    }

    /// The display decoration of `t`, if any.
    pub fn decoration(&self, t: TypeId) -> Option<&DisplayDecoration> {
        if self.display.is_empty() {
            return None;
        }
        self.display.get(&t)
    }

    /// Returns the number of unique types interned in the table.
    pub fn len(&self) -> usize {
        self.types.len()
    }

    /// The number of type parameters registered in the table.
    pub fn type_param_count(&self) -> usize {
        self.type_params.len()
    }

    /// Tells whether the table is empty.
    pub fn is_empty(&self) -> bool {
        self.types.is_empty()
    }

    /// The table split into its structures, each with its name and how many
    /// entries it has, for a memory measure that drops them one at a time
    /// (the LSP resident's `measure_memory`).
    pub fn into_parts(self) -> Vec<(&'static str, usize, Box<dyn std::any::Any>)> {
        vec![
            ("types", self.types.len(), Box::new(self.types)),
            ("lookup", self.lookup.len(), Box::new(self.lookup)),
            (
                "type parameters",
                self.type_params.len(),
                Box::new(self.type_params),
            ),
            (
                "decorations (display, decorated, canonical)",
                self.display.len() + self.decorated.len() + self.canonical.len(),
                Box::new((self.display, self.decorated, self.canonical)),
            ),
            (
                "fresh formals",
                self.fresh_formals.len(),
                Box::new(self.fresh_formals),
            ),
            (
                "parameters without a default type",
                self.without_default_type.len(),
                Box::new(self.without_default_type),
            ),
        ]
    }

    /// Returns the size in bytes taken by the structures interned in the table.
    pub fn payload_bytes(&self) -> usize {
        self.payload_bytes
    }

    /// Gets a reference to the type definition by its [`TypeId`].
    pub fn get(&self, id: TypeId) -> &Type {
        &self.types[id.0 as usize]
    }

    /// Whether a type parameter occurs in `id` (or it is a generic function
    /// type, whose formals' bounds may mention one): a substitution leaves any
    /// other type as it is.
    pub fn has_parameters(&self, id: TypeId) -> bool {
        self.open[id.0 as usize]
    }

    /// Gets the data of a type parameter by its [`TypeParamId`].
    pub fn param(&self, id: TypeParamId) -> &TypeParameterData {
        &self.type_params[id.0 as usize]
    }

    /// [`TypeTable::param`], or `None` for an id that is not of this table (a
    /// parameter that a compiler made up).
    pub fn get_param(&self, id: TypeParamId) -> Option<&TypeParameterData> {
        self.type_params.get(id.0 as usize)
    }

    /// Gets a mutable reference to the data of a type parameter.
    pub fn param_mut(&mut self, id: TypeParamId) -> &mut TypeParameterData {
        &mut self.type_params[id.0 as usize]
    }

    /// Registers a new type parameter in the table.
    pub fn alloc_type_param(
        &mut self,
        name: SymbolId,
        owner: TypeParamOwner,
        bound: TypeId,
        variance: Variance,
    ) -> TypeParamId {
        let data = TypeParameterData {
            name,
            owner,
            bound,
            variance,
            explicit: false,
            default_type: None,
        };
        if let Some(id) = self.free_params.pop() {
            self.type_params[id.0 as usize] = data;
            self.param_epochs[id.0 as usize] = self.epoch;
            self.alias_bounds.remove(&id);
            return id;
        }
        let id = TypeParamId(self.type_params.len() as u32);
        self.type_params.push(data);
        self.param_epochs.push(self.epoch);
        self.payload_bytes += std::mem::size_of::<TypeParameterData>();
        id
    }

    /// Updates the bound (*bound*) of a type parameter (useful for mutual recursion / F-bounds).
    ///
    /// Marks the bound as written ([`TypeParameterData::explicit`]); copies of
    /// parameters restore the original's mark.
    pub fn set_type_param_bound(&mut self, id: TypeParamId, bound: TypeId) {
        let d = &mut self.type_params[id.0 as usize];
        d.bound = bound;
        d.explicit = true;
    }

    /// Interns a structural type in the table, guaranteeing uniqueness by hash-consing.
    ///
    /// Also guarantees canonicity by ordering named fields in records and function types.
    pub fn intern(&mut self, mut ty: Type) -> TypeId {
        // Canonical ordering for hash uniqueness and equality
        match &mut ty {
            Type::Function { named, .. } => {
                named.sort_by_key(|(sym, _, _)| sym.as_u32());
            }
            Type::Record { named, .. } => {
                named.sort_by_key(|(sym, _)| sym.as_u32());
            }
            _ => {}
        }

        let hash = structure_hash(&ty);
        if let Some(&existing) = self.lookup.find(hash, |t| self.types[t.0 as usize] == ty) {
            return existing;
        }

        let extra_bytes = match &ty {
            Type::Interface { args, .. } => args.len() * std::mem::size_of::<TypeId>(),
            Type::Function {
                type_params,
                positional,
                optional,
                named,
                ..
            } => {
                type_params.len() * std::mem::size_of::<TypeParamId>()
                    + (positional.len() + optional.len()) * std::mem::size_of::<TypeId>()
                    + named.len() * std::mem::size_of::<(SymbolId, TypeId, bool)>()
            }
            Type::Record {
                positional, named, ..
            } => {
                positional.len() * std::mem::size_of::<TypeId>()
                    + named.len() * std::mem::size_of::<(SymbolId, TypeId)>()
            }
            Type::ExtensionType { args, .. } => args.len() * std::mem::size_of::<TypeId>(),
            _ => 0,
        };

        let id = TypeId(self.types.len() as u32);
        self.payload_bytes +=
            std::mem::size_of::<Type>() + extra_bytes + std::mem::size_of::<TypeId>() + 1;
        let open = match &ty {
            Type::TypeParameter { .. } | Type::Intersection { .. } => true,
            // The bounds of the formals may mention outer parameters.
            Type::Function { type_params, .. } if !type_params.is_empty() => true,
            t => type_children_any(t, &mut |c| self.open[c.0 as usize]),
        };
        self.open.push(open);
        self.types.push(ty);
        let types = &self.types;
        self.lookup
            .insert_unique(hash, id, |t| structure_hash(&types[t.0 as usize]));
        id
    }

    /// Keeps only the types reachable from `roots`, from the bounds of the
    /// type parameters and from the decorations of what is kept, renumbered
    /// in their old order; returns where each kept type went. Whoever holds a
    /// `TypeId` of this table maps it through the result (a type that is not
    /// kept has no place: [`TypeRemap::get`] panics). For a table that
    /// outlives many loads over a kept prefix (the LSP's resident): the
    /// outlines of the earlier loads go away.
    pub fn collect(&mut self, roots: impl IntoIterator<Item = TypeId>) -> TypeRemap {
        self.collect_params(roots, None)
    }

    /// [`TypeTable::collect`] that also drops the type parameters nothing
    /// kept refers to: those whose owner `dropped` says is gone (an element
    /// after the cut of a load over a kept prefix) and the generic function
    /// types' that no kept type has. Their slots are reused by the next
    /// parameters ([`TypeTable::alloc_type_param`]), so the arena stays the
    /// size of what is alive instead of growing with every load; their bounds
    /// no longer keep types alive.
    ///
    /// The contract is the caller's: no kept structure outside this table may
    /// hold a [`TypeParamId`] of a dropped owner, nor one of a generic
    /// function type except inside a kept type.
    pub fn collect_dropping(
        &mut self,
        roots: impl IntoIterator<Item = TypeId>,
        dropped: &dyn Fn(TypeParamOwner) -> bool,
    ) -> TypeRemap {
        self.collect_params(roots, Some(&|owner, _| dropped(owner)))
    }

    /// Records a reload over a cut that keeps the first `kept` elements of
    /// each arena (classes, extensions, typedefs, functions): the type
    /// parameters allocated so far whose owner comes after them belong to
    /// elements the reload replaced. The next [`TypeTable::collect_reloaded`]
    /// drops them (unless a kept type still has them), whenever it runs: the
    /// parameters allocated from here on start a new epoch, so the new
    /// elements' parameters, with the same owner ids, are not mistaken for
    /// the old ones.
    pub fn note_reload(&mut self, kept: [usize; 4]) {
        self.epoch += 1;
        self.reloads.push((kept, self.epoch));
    }

    /// Whether the loads since the last collection left enough behind to
    /// collect: the table grew by an eighth (and at least 4,096 types or 256
    /// type parameters), or 16 reloads passed. A collection walks the whole
    /// table, so it is amortized over the reloads; until it runs, what they
    /// left behind stays.
    pub fn collection_due(&self) -> bool {
        let (types, params, _) = self.collected;
        self.types.len() > types + (types / 8).max(4096)
            || self.type_params.len() > params + (params / 8).max(256)
            || self.reloads.len() >= 16
    }

    /// How many collections the table had.
    pub fn collections(&self) -> usize {
        self.collected.2
    }

    /// [`TypeTable::collect_dropping`] with the parameters that the reloads
    /// recorded since the last collection ([`TypeTable::note_reload`])
    /// replaced.
    pub fn collect_reloaded(&mut self, roots: impl IntoIterator<Item = TypeId>) -> TypeRemap {
        let reloads = std::mem::take(&mut self.reloads);
        let dead = move |owner: TypeParamOwner, epoch: u32| {
            let (kind, id) = match owner {
                TypeParamOwner::Class(c) => (0, c.0 as usize),
                TypeParamOwner::Extension(e) => (1, e.0 as usize),
                TypeParamOwner::Typedef(t) => (2, t.0 as usize),
                TypeParamOwner::Function(f) => (3, f.0 as usize),
                TypeParamOwner::GenericFunctionType => return false,
            };
            reloads
                .iter()
                .any(|(kept, started)| epoch < *started && id >= kept[kind])
        };
        self.collect_params(roots, Some(&dead))
    }

    fn collect_params(
        &mut self,
        roots: impl IntoIterator<Item = TypeId>,
        dropped: Option<&dyn Fn(TypeParamOwner, u32) -> bool>,
    ) -> TypeRemap {
        let n = self.types.len();
        let mut live = vec![false; n];
        let mut stack: Vec<TypeId> = roots.into_iter().collect();
        // Without `dropped`, every parameter stays (and its bound).
        let mut param_live = vec![dropped.is_none(); self.type_params.len()];
        if let Some(dropped) = dropped {
            let free: std::collections::HashSet<TypeParamId> =
                self.free_params.iter().copied().collect();
            for (i, p) in self.type_params.iter().enumerate() {
                param_live[i] = !free.contains(&TypeParamId(i as u32))
                    && p.owner != TypeParamOwner::GenericFunctionType
                    && !dropped(p.owner, self.param_epochs[i]);
            }
            if let Some(u) = self.the_unknown_param {
                param_live[u.0 as usize] = true;
            }
        }
        let types_of = |p: TypeParamId| {
            let data = &self.type_params[p.0 as usize];
            let alias = self.alias_bounds.get(&p).copied();
            [Some(data.bound), data.default_type, alias]
                .into_iter()
                .flatten()
        };
        for (i, _) in param_live.iter().enumerate().filter(|(_, l)| **l) {
            stack.extend(types_of(TypeParamId(i as u32)));
        }
        let mut children: Vec<TypeId> = Vec::new();
        while let Some(t) = stack.pop() {
            let i = t.0 as usize;
            if i >= n || live[i] {
                continue;
            }
            live[i] = true;
            children.clear();
            type_children(&self.types[i], &mut children);
            stack.extend(children.iter().copied());
            // The parameters a kept type has are kept, with their bounds.
            let mut keep_param = |p: TypeParamId, stack: &mut Vec<TypeId>| {
                if let Some(l) = param_live.get_mut(p.0 as usize)
                    && !*l
                {
                    *l = true;
                    stack.extend(types_of(p));
                }
            };
            match &self.types[i] {
                Type::Function { type_params, .. } => {
                    for p in type_params.iter() {
                        keep_param(*p, &mut stack);
                    }
                }
                Type::TypeParameter { param, .. } | Type::Intersection { param, .. } => {
                    keep_param(*param, &mut stack);
                }
                _ => {}
            }
            if let Some(c) = self.canonical.get(&t) {
                stack.push(*c);
            }
            if let Some(DisplayDecoration::Alias { args, .. }) = self.display.get(&t) {
                stack.extend(args.iter().copied());
            }
        }
        let mut map = vec![u32::MAX; n];
        let mut next = 0u32;
        for (i, l) in live.iter().enumerate() {
            if *l {
                map[i] = next;
                next += 1;
            }
        }
        let remap = TypeRemap(map);
        let f = |t: TypeId| remap.get(t);
        // In place: the kept types move down, renumbered.
        let mut next = 0;
        for (i, &l) in live.iter().enumerate() {
            if l {
                self.types[next] = remap_type(&self.types[i], &f);
                self.open[next] = self.open[i];
                next += 1;
            }
        }
        self.types.truncate(next);
        self.open.truncate(next);
        let kept = |t: &TypeId| live.get(t.0 as usize).copied().unwrap_or(false);
        self.display = std::mem::take(&mut self.display)
            .into_iter()
            .filter(|(t, _)| kept(t))
            .map(|(t, d)| (f(t), remap_decoration(&d, &f)))
            .collect();
        self.canonical = std::mem::take(&mut self.canonical)
            .into_iter()
            .filter(|(t, c)| kept(t) && kept(c))
            .map(|(t, c)| (f(t), f(c)))
            .collect();
        self.decorated = std::mem::take(&mut self.decorated)
            .into_iter()
            .filter(|((c, d), t)| {
                kept(c)
                    && kept(t)
                    && match d {
                        DisplayDecoration::Alias { args, .. } => args.iter().all(kept),
                        _ => true,
                    }
            })
            .map(|((c, d), t)| ((f(c), remap_decoration(&d, &f)), f(t)))
            .collect();
        let param_kept = |p: &TypeParamId| param_live.get(p.0 as usize).copied().unwrap_or(false);
        self.fresh_formals = std::mem::take(&mut self.fresh_formals)
            .into_iter()
            .filter(|((params, bounds), fresh)| {
                bounds.iter().all(kept)
                    && params.iter().all(param_kept)
                    && fresh.iter().all(param_kept)
            })
            .map(|((params, bounds), fresh)| {
                ((params, bounds.iter().map(|b| f(*b)).collect()), fresh)
            })
            .collect();
        self.without_default_type.retain(param_kept);
        self.alias_bounds.retain(|p, _| param_kept(p));
        self.alias_bounds.values_mut().for_each(|t| *t = f(*t));
        self.free_params.clear();
        for (i, p) in self.type_params.iter_mut().enumerate() {
            if param_live[i] {
                p.bound = f(p.bound);
                p.default_type = p.default_type.map(f);
            } else {
                // A free slot: its bound is no longer a type of the table.
                p.bound = TypeId(0);
                p.default_type = None;
                self.free_params.push(TypeParamId(i as u32));
            }
        }
        // The lowest slots first.
        self.free_params.reverse();
        // Into the old table (its ids are the old ones).
        self.lookup.clear();
        for (i, t) in self.types.iter().enumerate() {
            if !self.display.contains_key(&TypeId(i as u32)) {
                let types = &self.types;
                self.lookup
                    .insert_unique(structure_hash(t), TypeId(i as u32), |t| {
                        structure_hash(&types[t.0 as usize])
                    });
            }
        }
        self.payload_bytes = self.types.len()
            * (std::mem::size_of::<Type>() + std::mem::size_of::<TypeId>() + 1)
            + self.type_params.len() * std::mem::size_of::<TypeParameterData>();
        self.collected = (
            self.types.len(),
            self.type_params.len(),
            self.collected.2 + 1,
        );
        remap
    }

    /// The `TypeId` of an already interned type, without interning.
    pub fn intern_lookup(&self, ty: Type) -> Option<TypeId> {
        self.lookup
            .find(structure_hash(&ty), |t| self.types[t.0 as usize] == ty)
            .copied()
    }

    /// The display names of the formal parameters of function `ty`, besides
    /// those already renamed in `ren` (see `display_string`).
    fn rename_formals(
        &self,
        ty: TypeId,
        interner: &Interner,
        ren: &[(TypeParamId, String)],
    ) -> Vec<(TypeParamId, String)> {
        let mut output = ren.to_vec();
        let Type::Function { type_params, .. } = self.get(ty) else {
            return output;
        };
        if type_params.is_empty() {
            return output;
        }
        let mut referenced: Vec<TypeParamId> = Vec::new();
        self.referenced_parameters(ty, &mut referenced, 0);
        let name_of = |p: TypeParamId| -> String {
            ren.iter()
                .rev()
                .find(|(q, _)| *q == p)
                .map(|(_, n)| n.clone())
                .unwrap_or_else(|| interner.resolve(self.param(p).name).to_string())
        };
        let mut avoid: std::collections::HashSet<String> = referenced
            .iter()
            .filter(|p| !type_params.contains(p))
            .map(|&p| name_of(p))
            .collect();
        for &p in type_params.iter() {
            let base = interner.resolve(self.param(p).name).to_string();
            let mut the_name = base.clone();
            let mut counter = 0u32;
            while !avoid.insert(the_name.clone()) {
                let sub: String = counter
                    .to_string()
                    .chars()
                    .map(|c| char::from_u32(0x2080 + (c as u32 - '0' as u32)).unwrap_or(c))
                    .collect();
                the_name = format!("{base}{sub}");
                counter += 1;
            }
            output.push((p, the_name));
        }
        output
    }

    /// `collectTypeParameters`: the type parameters referenced in `ty` (bounds
    /// of function formals, parameters, return, arguments).
    fn referenced_parameters(&self, ty: TypeId, out: &mut Vec<TypeParamId>, prof: u32) {
        if prof > MAX_NESTING {
            return;
        }
        match self.get(ty) {
            Type::TypeParameter { param, .. } | Type::Intersection { param, .. } => {
                if !out.contains(param) {
                    out.push(*param);
                }
            }
            Type::Function {
                type_params,
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                for &p in type_params.iter() {
                    self.referenced_parameters(self.param(p).bound, out, prof + 1);
                }
                for &x in positional.iter().chain(optional.iter()) {
                    self.referenced_parameters(x, out, prof + 1);
                }
                for &(_, x, _) in named.iter() {
                    self.referenced_parameters(x, out, prof + 1);
                }
                self.referenced_parameters(*ret, out, prof + 1);
            }
            Type::Interface { args, .. } | Type::ExtensionType { args, .. } => {
                for &x in args.iter() {
                    self.referenced_parameters(x, out, prof + 1);
                }
            }
            Type::FutureOr { arg, .. } => self.referenced_parameters(*arg, out, prof + 1),
            _ => {}
        }
    }

    /// Returns a readable textual representation of a type for diagnostic
    /// messages: the `getDisplayString(preferTypeAlias: true)` with which the
    /// analyzer's `ErrorReporter` converts the argument types.
    pub fn format(&self, ty: TypeId, interner: &Interner, program: &Program) -> String {
        self.format_with(ty, interner, program, Style::ANALYZER, &[])
    }

    /// `getDisplayString()` without the alias (`DartType.toString`).
    pub fn format_without_alias(
        &self,
        ty: TypeId,
        interner: &Interner,
        program: &Program,
    ) -> String {
        let style = Style {
            alias: false,
            ..Style::ANALYZER
        };
        self.format_with(ty, interner, program, style, &[])
    }

    /// The type as the messages of the CFE show it (`TypeLabeler`): no alias and
    /// no comma in a record of one field. The one of SDK 3.6.2 does not say which
    /// named parameters are `required`.
    pub fn format_in_cfe_message(
        &self,
        ty: TypeId,
        interner: &Interner,
        program: &Program,
        required: bool,
    ) -> String {
        let style = Style {
            required,
            ..Style::CFE
        };
        self.format_with(ty, interner, program, style, &[])
    }

    /// The type as the nodes of Kernel show it (`toText`): in a function type,
    /// `{required x: int}`.
    pub fn format_in_kernel(&self, ty: TypeId, interner: &Interner, program: &Program) -> String {
        let style = Style {
            name_first: true,
            ..Style::CFE
        };
        self.format_with(ty, interner, program, style, &[])
    }

    fn format_with(
        &self,
        ty: TypeId,
        interner: &Interner,
        program: &Program,
        style: Style,
        ren: &[(TypeParamId, String)],
    ) -> String {
        match self.decoration(ty) {
            Some(DisplayDecoration::NeverNullable) => return "Never?".to_string(),
            Some(DisplayDecoration::Invalid) => return "InvalidType".to_string(),
            Some(DisplayDecoration::Alias { typedef, args }) if style.alias => {
                let the_name = interner.resolve(program.typedefs[typedef.0 as usize].name);
                let q = if self.get(ty).is_declared_nullable() {
                    "?"
                } else {
                    ""
                };
                if args.is_empty() {
                    return format!("{the_name}{q}");
                }
                let a: Vec<String> = args
                    .iter()
                    .map(|&x| self.format_with(x, interner, program, style, ren))
                    .collect();
                return format!("{the_name}<{}>{q}", a.join(", "));
            }
            _ => {}
        }
        let t = self.get(ty);
        match t {
            Type::Dynamic => "dynamic".to_string(),
            Type::Void => "void".to_string(),
            Type::Never => "Never".to_string(),
            Type::Null => "Null".to_string(),
            Type::Interface {
                class,
                args,
                nullable,
            } => {
                let name = interner.resolve(program.classes[class.0 as usize].name);
                let q = if *nullable { "?" } else { "" };
                if args.is_empty() {
                    format!("{name}{q}")
                } else {
                    let formatted_args: Vec<String> = args
                        .iter()
                        .map(|&a| self.format_with(a, interner, program, style, ren))
                        .collect();
                    format!("{name}<{}>{q}", formatted_args.join(", "))
                }
            }
            Type::Function {
                ret,
                positional,
                optional,
                named,
                nullable,
                ..
            } => {
                let q = if *nullable { "?" } else { "" };
                // `_uniqueTypeParameters` (`display_string_builder.dart:552-614`):
                // a type parameter of the function with the name of a free parameter
                // referenced inside it gets a subscript (`T₀`, `T₁`).
                let ren2 = self.rename_formals(ty, interner, ren);
                let ren: &[(TypeParamId, String)] = &ren2;
                let mut p_strs = Vec::new();
                for &p in positional.iter() {
                    p_strs.push(self.format_with(p, interner, program, style, ren));
                }
                if !optional.is_empty() {
                    let opt_strs: Vec<String> = optional
                        .iter()
                        .map(|&p| self.format_with(p, interner, program, style, ren))
                        .collect();
                    p_strs.push(format!("[{}]", opt_strs.join(", ")));
                }
                if !named.is_empty() {
                    // The analyzer's `FunctionType` keeps the named parameters in
                    // alphabetical order (`type.dart:157`); the table keeps them in
                    // the order the names were interned.
                    let mut order: Vec<&(SymbolId, TypeId, bool)> = named.iter().collect();
                    order.sort_by(|a, b| interner.resolve(a.0).cmp(interner.resolve(b.0)));
                    let named_strs: Vec<String> = order
                        .into_iter()
                        .map(|(n, t, req)| {
                            let r = if *req && style.required {
                                "required "
                            } else {
                                ""
                            };
                            let t = self.format_with(*t, interner, program, style, ren);
                            let n = interner.resolve(*n);
                            if style.name_first {
                                format!("{r}{n}: {t}")
                            } else {
                                format!("{r}{t} {n}")
                            }
                        })
                        .collect();
                    p_strs.push(format!("{{{}}}", named_strs.join(", ")));
                }
                let ret_str = self.format_with(*ret, interner, program, style, ren);
                // Generic: `T Function<T>(T)`, with the bound when it is not `Object?`.
                let tps = match t {
                    Type::Function { type_params, .. } if !type_params.is_empty() => {
                        let ps: Vec<String> = type_params
                            .iter()
                            .map(|&p| {
                                let d = self.param(p);
                                let the_name = ren
                                    .iter()
                                    .rev()
                                    .find(|(q, _)| *q == p)
                                    .map(|(_, n)| n.as_str())
                                    .unwrap_or(interner.resolve(d.name));
                                match self.get(d.bound) {
                                    Type::Interface {
                                        nullable: true,
                                        class,
                                        ..
                                    } if !d.explicit
                                        && interner
                                            .resolve(program.classes[class.0 as usize].name)
                                            == "Object" =>
                                    {
                                        the_name.to_string()
                                    }
                                    Type::Dynamic => the_name.to_string(),
                                    _ => format!(
                                        "{the_name} extends {}",
                                        self.format_with(d.bound, interner, program, style, ren)
                                    ),
                                }
                            })
                            .collect();
                        format!("<{}>", ps.join(", "))
                    }
                    _ => String::new(),
                };
                format!("{ret_str} Function{tps}({}){q}", p_strs.join(", "))
            }
            Type::Record {
                positional,
                named,
                nullable,
            } => {
                let q = if *nullable { "?" } else { "" };
                let mut parts = Vec::new();
                for &p in positional.iter() {
                    parts.push(self.format_with(p, interner, program, style, ren));
                }
                // Like the analyzer: named ones between braces, and `(int,)` with a
                // single positional one.
                if !named.is_empty() {
                    // The analyzer's `RecordType` sorts the named fields by name.
                    let mut order: Vec<&(SymbolId, TypeId)> = named.iter().collect();
                    order.sort_by(|a, b| interner.resolve(a.0).cmp(interner.resolve(b.0)));
                    let named_args: Vec<String> = order
                        .into_iter()
                        .map(|(n, t)| {
                            format!(
                                "{} {}",
                                self.format_with(*t, interner, program, style, ren),
                                interner.resolve(*n)
                            )
                        })
                        .collect();
                    parts.push(format!("{{{}}}", named_args.join(", ")));
                } else if positional.len() == 1 && style.comma {
                    return format!("({},){q}", parts[0]);
                }
                format!("({}){q}", parts.join(", "))
            }
            Type::FutureOr { arg, nullable } => {
                let q = if *nullable { "?" } else { "" };
                format!(
                    "FutureOr<{}>{q}",
                    self.format_with(*arg, interner, program, style, ren)
                )
            }
            Type::TypeParameter { param, nullable } => {
                let q = if *nullable { "?" } else { "" };
                if Some(*param) == self.the_unknown_param {
                    return format!("_{q}");
                }
                if let Some((_, n)) = ren.iter().rev().find(|(p, _)| p == param) {
                    return format!("{n}{q}");
                }
                let name = interner.resolve(self.param(*param).name);
                format!("{name}{q}")
            }
            Type::Intersection {
                param,
                bound,
                nullable,
            } => {
                // The promoted parameter uses the renamed name, when there is one.
                let the_name = ren
                    .iter()
                    .rev()
                    .find(|(p, _)| p == param)
                    .map(|(_, n)| n.as_str())
                    .unwrap_or(interner.resolve(self.param(*param).name));
                let q = if *nullable { "?" } else { "" };
                format!(
                    "{the_name}{q} & {}",
                    self.format_with(*bound, interner, program, style, ren)
                )
            }
            Type::ExtensionType {
                decl,
                args,
                nullable,
            } => {
                let name = interner.resolve(program.classes[decl.0 as usize].name);
                let q = if *nullable { "?" } else { "" };
                if args.is_empty() {
                    format!("{name}{q}")
                } else {
                    let formatted_args: Vec<String> = args
                        .iter()
                        .map(|&a| self.format_with(a, interner, program, style, ren))
                        .collect();
                    format!("{name}<{}>{q}", formatted_args.join(", "))
                }
            }
        }
    }
}

/// Fundamental Dart types (`dart:core` and `dart:async`) cached for fast lookups.
#[derive(Debug, Clone)]
pub struct CoreTypes {
    pub dynamic_: TypeId,
    pub void_: TypeId,
    pub never: TypeId,
    pub null: TypeId,
    pub object: TypeId,
    pub object_nullable: TypeId,
    pub int: TypeId,
    pub num: TypeId,
    pub string: TypeId,
    pub bool_: TypeId,
    pub function: TypeId,
    pub record: TypeId,
    pub object_class: Option<ClassId>,
    pub int_class: Option<ClassId>,
    pub num_class: Option<ClassId>,
    pub string_class: Option<ClassId>,
    pub bool_class: Option<ClassId>,
    pub function_class: Option<ClassId>,
    pub record_class: Option<ClassId>,
    pub future_class: Option<ClassId>,
    pub iterable_class: Option<ClassId>,
    pub list_class: Option<ClassId>,
    pub map_class: Option<ClassId>,
    pub core_library: Option<LibraryId>,
    pub async_library: Option<LibraryId>,
    /// `double`.
    pub double: TypeId,
    pub double_class: Option<ClassId>,
    /// `Type` (the type of a type literal).
    pub type_: TypeId,
    /// `Symbol`.
    pub symbol: TypeId,
    pub set_class: Option<ClassId>,
    pub stream_class: Option<ClassId>,
    pub map_entry_class: Option<ClassId>,
    pub null_class: Option<ClassId>,
    /// The unknown type `_` of context schemas (`inference.md`, "Type schemas").
    /// Represented by a sentinel type parameter that never appears in final
    /// types: no inferred type contains it.
    pub unknown: TypeId,
    pub unknown_param: TypeParamId,
}

impl CoreTypes {
    /// `t` is the unknown `_` (with or without `?`).
    pub fn is_unknown(&self, table: &TypeTable, t: TypeId) -> bool {
        matches!(table.get(t), Type::TypeParameter { param, .. } if *param == self.unknown_param)
    }
}

impl CoreTypes {
    /// Initializes the fundamental types by registering them in the [`TypeTable`] and
    /// resolving the symbols in `dart:core` and `dart:async` from the [`Program`].
    pub fn init(table: &mut TypeTable, program: &Program, interner: &Interner) -> Self {
        let dynamic_ = table.intern(Type::Dynamic);
        let void_ = table.intern(Type::Void);
        let never = table.intern(Type::Never);
        let null = table.intern(Type::Null);

        let core_lib = program.core;
        let mut async_lib = None;
        for (i, lib) in program.libraries.iter().enumerate() {
            if lib.uri == "dart:async" {
                async_lib = Some(LibraryId(i as u32));
                break;
            }
        }

        let find_class = |lib_id: Option<LibraryId>, name: &str| -> Option<ClassId> {
            let lib = lib_id?;
            let sym = interner.lookup(name)?;
            let binding = program.lookup(lib, sym)?;
            match binding.getter {
                Some(dartforge_elements::model::Element::Class(cid)) => Some(cid),
                _ => None,
            }
        };

        let object_class = find_class(core_lib, "Object");
        let int_class = find_class(core_lib, "int");
        let num_class = find_class(core_lib, "num");
        let string_class = find_class(core_lib, "String");
        let bool_class = find_class(core_lib, "bool");
        let function_class = find_class(core_lib, "Function");
        let record_class = find_class(core_lib, "Record");
        let iterable_class = find_class(core_lib, "Iterable");
        let list_class = find_class(core_lib, "List");
        let map_class = find_class(core_lib, "Map");
        let future_class = find_class(async_lib, "Future");

        let make_interface =
            |table: &mut TypeTable, class_opt: Option<ClassId>, nullable: bool| -> TypeId {
                if let Some(class) = class_opt {
                    table.intern(Type::Interface {
                        class,
                        args: Box::new([]),
                        nullable,
                    })
                } else {
                    // Fallback for when the SDK has not been loaded yet (isolated unit tests)
                    if nullable { dynamic_ } else { never }
                }
            };

        let object = make_interface(table, object_class, false);
        let object_nullable = make_interface(table, object_class, true);
        let int = make_interface(table, int_class, false);
        let num = make_interface(table, num_class, false);
        let string = make_interface(table, string_class, false);
        let bool_ = make_interface(table, bool_class, false);
        let function = make_interface(table, function_class, false);
        let record = make_interface(table, record_class, false);
        let double_class = find_class(core_lib, "double");
        let double = make_interface(table, double_class, false);
        let type_ = make_interface(table, find_class(core_lib, "Type"), false);
        let symbol = make_interface(table, find_class(core_lib, "Symbol"), false);
        let set_class = find_class(core_lib, "Set");
        let stream_class = find_class(async_lib, "Stream");
        let map_entry_class = find_class(core_lib, "MapEntry");
        let null_class = find_class(core_lib, "Null");
        // Sentinel of the unknown `_`: a type parameter without a real owner.
        let name_unknown = interner
            .lookup("_")
            .or_else(|| object_class.map(|c| program.classes[c.0 as usize].name))
            .or_else(|| program.classes.first().map(|c| c.name))
            .or_else(|| interner.lookup("dynamic"))
            .unwrap_or_else(|| {
                interner
                    .texts()
                    .next()
                    .and_then(|t| interner.lookup(t))
                    .expect("empty interner")
            });
        let unknown_param = table.alloc_type_param(
            name_unknown,
            TypeParamOwner::GenericFunctionType,
            object_nullable,
            Variance::Unspecified,
        );
        table.the_unknown_param = Some(unknown_param);
        let unknown = table.intern(Type::TypeParameter {
            param: unknown_param,
            nullable: false,
        });

        Self {
            dynamic_,
            void_,
            never,
            null,
            object,
            object_nullable,
            int,
            num,
            string,
            bool_,
            function,
            record,
            object_class,
            int_class,
            num_class,
            string_class,
            bool_class,
            function_class,
            record_class,
            future_class,
            iterable_class,
            list_class,
            map_class,
            core_library: core_lib,
            async_library: async_lib,
            double,
            double_class,
            type_,
            symbol,
            set_class,
            stream_class,
            map_entry_class,
            null_class,
            unknown,
            unknown_param,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::substitute;
    use std::collections::HashMap;

    fn interface(table: &mut TypeTable, class: u32, args: &[TypeId]) -> TypeId {
        table.intern(Type::Interface {
            class: ClassId(class),
            args: args.into(),
            nullable: false,
        })
    }

    fn function(table: &mut TypeTable, formals: &[TypeParamId], ret: TypeId) -> TypeId {
        table.intern(Type::Function {
            type_params: formals.into(),
            ret,
            positional: Box::new([ret]),
            optional: Box::new([]),
            named: Box::new([]),
            nullable: false,
        })
    }

    /// The ids stay one per structure, before and after a collection moves the
    /// types, and so does what a type says of the parameters in it.
    #[test]
    fn structures_keep_one_id_and_their_parameters() {
        let mut interner = Interner::new();
        let mut table = TypeTable::new();
        let int = interface(&mut table, 1, &[]);
        let unused = interface(&mut table, 9, &[int]);
        let t = table.alloc_type_param(
            interner.intern("T"),
            TypeParamOwner::Class(ClassId(2)),
            int,
            Variance::Unspecified,
        );
        // A formal whose bound mentions `T`.
        let var = table.intern(Type::TypeParameter {
            param: t,
            nullable: false,
        });
        let list_t = interface(&mut table, 2, &[var]);
        let x = table.alloc_type_param(
            interner.intern("X"),
            TypeParamOwner::GenericFunctionType,
            list_t,
            Variance::Unspecified,
        );
        let list_int = interface(&mut table, 2, &[int]);
        let closed = function(&mut table, &[], list_int);
        let open = function(&mut table, &[], list_t);
        let bounded = function(&mut table, &[x], int);
        for (id, has) in [
            (int, false),
            (list_int, false),
            (closed, false),
            (var, true),
            (list_t, true),
            (open, true),
            (bounded, true),
        ] {
            assert_eq!(table.has_parameters(id), has, "{:?}", table.get(id));
        }
        let mapping = HashMap::from([(t, int)]);
        assert_eq!(substitute(closed, &mapping, &mut table), closed);
        assert_eq!(substitute(open, &mapping, &mut table), closed);
        let bounded_int = substitute(bounded, &mapping, &mut table);
        let Type::Function { type_params, .. } = table.get(bounded_int) else {
            panic!("a function type");
        };
        assert_eq!(table.param(type_params[0]).bound, list_int);

        let count = table.len();
        assert_eq!(interface(&mut table, 2, &[int]), list_int);
        assert_eq!(table.len(), count);
        let remap = table.collect([int, closed, open, bounded, bounded_int]);
        // `unused` goes away, and the type of the fresh formal of `bounded_int`,
        // which no kept type mentions.
        assert_eq!(remap.0[unused.0 as usize], u32::MAX);
        let count = count - 2;
        assert_eq!(table.len(), count);
        let [int, list_int, list_t, closed, open] =
            [int, list_int, list_t, closed, open].map(|t| remap.get(t));
        assert_eq!(interface(&mut table, 2, &[int]), list_int);
        assert_eq!(function(&mut table, &[], list_int), closed);
        assert_eq!(function(&mut table, &[], list_t), open);
        assert_eq!(table.len(), count);
        assert!(!table.has_parameters(closed) && table.has_parameters(open));
    }
}
