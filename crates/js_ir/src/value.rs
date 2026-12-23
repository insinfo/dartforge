//! The abstract values: what an expression may evaluate to at run time
//! (`inferrer/abstract_value_domain.dart`, `inferrer/typemasks/`).
//!
//! `dart2js` represents primitives, arrays and objects alike as masks over the
//! class hierarchy (`FlatTypeMask`: exact, subclass or subtype of a class;
//! `UnionTypeMask` of up to four), with `null`, the late sentinel and the array
//! properties as a powerset beside them. Here everything that is not an object of
//! a class is a bit of the powerset ([`kind`]): the kinds are disjoint and closed
//! under union and intersection, so an `int?` or a `String | bool` is exact, and
//! the class masks are left for objects. A [`Value`] is `Copy`, has no table
//! behind it and is compared by its bits: the functions of a program are
//! optimized in parallel without a lock.

use dartforge_elements::model::{ClassId, ClassKind, Program};
use dartforge_intern::Interner;
use rustc_hash::FxHashSet;

/// The disjoint kinds of run-time values.
pub mod kind {
    /// `null`, or `undefined` read as `null`.
    pub const NULL: u32 = 1;
    /// The value of a `late` variable or field not yet written.
    pub const SENTINEL: u32 = 1 << 1;
    pub const FALSE: u32 = 1 << 2;
    pub const TRUE: u32 = 1 << 3;
    pub const STRING: u32 = 1 << 4;
    /// An integer from 0 to 2^31 - 1, not `-0.0`.
    pub const UINT31: u32 = 1 << 5;
    /// An integer from 2^31 to 2^32 - 1.
    pub const UINT32_HIGH: u32 = 1 << 6;
    /// A finite integer from 2^32 up.
    pub const BIG: u32 = 1 << 7;
    /// A finite integer below 0.
    pub const NEGATIVE: u32 = 1 << 8;
    /// `-0.0`: `is int` on the web, but not an index nor the result of a bit
    /// operation, and `1 / x` tells it from 0.
    pub const MINUS_ZERO: u32 = 1 << 9;
    /// `Infinity` and `-Infinity` (`is int` on the web), and the `NaN` that an
    /// operator of two `int`s gives (`inf - inf`, `inf * 0`, `x % 0`): it has the
    /// static type `int`, which the program and `dart2js` trust, so `is int` is
    /// taken as true of it.
    pub const INFINITE: u32 = 1 << 10;
    /// Not an integer: a fraction, or a `NaN` that no `int` operator gave.
    pub const FRACTION: u32 = 1 << 11;
    /// The kinds a `NaN` may be of. The two are not disjoint in this one value:
    /// only a value with neither is sure not to be `NaN`.
    pub const MAY_BE_NAN: u32 = INFINITE | FRACTION;
    /// A `JSArray` that grows.
    pub const GROWABLE_ARRAY: u32 = 1 << 12;
    /// A `JSArray` of fixed length whose elements can be written.
    pub const FIXED_ARRAY: u32 = 1 << 13;
    /// A `JSArray` that cannot be written (constant, `List.unmodifiable`).
    pub const UNMODIFIABLE_ARRAY: u32 = 1 << 14;
    /// A JavaScript function: a closure, a tear-off or a function of JavaScript
    /// (not an object with `call`).
    pub const FUNCTION: u32 = 1 << 15;
    pub const RECORD: u32 = 1 << 16;
    /// The runtime representation of a type.
    pub const TYPE: u32 = 1 << 17;

    pub const BOOL: u32 = FALSE | TRUE;
    pub const UINT32: u32 = UINT31 | UINT32_HIGH;
    /// `JSPositiveInt`: a finite integer from 0 up.
    pub const POSITIVE_INT: u32 = UINT32 | BIG;
    /// `x is int` holds.
    pub const INT: u32 = POSITIVE_INT | NEGATIVE | MINUS_ZERO | INFINITE;
    /// `x is double` holds: every number.
    pub const NUM: u32 = INT | FRACTION;
    pub const ARRAY: u32 = GROWABLE_ARRAY | FIXED_ARRAY | UNMODIFIABLE_ARRAY;
    /// JavaScript primitives other than `null`.
    pub const PRIMITIVE: u32 = BOOL | STRING | NUM;
    /// Everything but the sentinel.
    pub const ANY: u32 = NULL | PRIMITIVE | ARRAY | FUNCTION | RECORD | TYPE;
    /// `TypeMaskSpecialValue`: what a mask may have beside its values.
    pub const SPECIAL: u32 = NULL | SENTINEL;
    /// How many kinds there are.
    pub const COUNT: usize = 18;
}

/// `AbstractBool`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maybe {
    False,
    True,
    Maybe,
}

impl Maybe {
    pub fn of(b: bool) -> Maybe {
        if b { Maybe::True } else { Maybe::False }
    }
    pub fn definitely(self) -> bool {
        self == Maybe::True
    }
    pub fn never(self) -> bool {
        self == Maybe::False
    }
    pub fn possible(self) -> bool {
        self != Maybe::False
    }
}

/// `FlatTypeMask` without the powerset: the objects of one class (`Exact`), of
/// it and what extends it (`Subclass`) or implements it (`Subtype`). Mixing a
/// class in is implementing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cone(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConeKind {
    Exact = 1,
    Subclass = 2,
    Subtype = 3,
}

impl Cone {
    const NONE: Cone = Cone(u32::MAX);
    pub fn new(class: ClassId, kind: ConeKind) -> Cone {
        Cone(class.0 << 2 | kind as u32)
    }
    pub fn class(self) -> ClassId {
        ClassId(self.0 >> 2)
    }
    pub fn kind(self) -> ConeKind {
        match self.0 & 3 {
            1 => ConeKind::Exact,
            2 => ConeKind::Subclass,
            _ => ConeKind::Subtype,
        }
    }
}

/// `UnionTypeMask.maxUnionLength`.
const MAX_CONES: usize = 4;

/// Index of what the inference knows beyond the kinds and the classes
/// (`ForwardingTypeMask`: the element type and length of a list, the key and
/// value types of a map, the fields of a record): an entry of
/// [`crate::global::Refinements`]. 0 is nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Refinement(pub u32);

/// A set of run-time values. The cones are disjoint and sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Value {
    pub kinds: u32,
    cones: [Cone; MAX_CONES],
    /// Dropped by a union with anything different.
    pub refinement: Refinement,
}

impl Value {
    /// No value: the expression does not complete.
    pub const EMPTY: Value = Value::of(0);
    pub const NULL: Value = Value::of(kind::NULL);
    pub const BOOL: Value = Value::of(kind::BOOL);
    pub const STRING: Value = Value::of(kind::STRING);
    pub const INT: Value = Value::of(kind::INT);
    pub const NUM: Value = Value::of(kind::NUM);
    pub const UINT31: Value = Value::of(kind::UINT31);
    pub const UINT32: Value = Value::of(kind::UINT32);
    pub const POSITIVE_INT: Value = Value::of(kind::POSITIVE_INT);
    pub const FUNCTION: Value = Value::of(kind::FUNCTION);
    pub const GROWABLE_ARRAY: Value = Value::of(kind::GROWABLE_ARRAY);

    pub const fn of(kinds: u32) -> Value {
        Value {
            kinds,
            cones: [Cone::NONE; MAX_CONES],
            refinement: Refinement(0),
        }
    }
    pub fn cones(&self) -> impl Iterator<Item = Cone> + '_ {
        self.cones.iter().copied().take_while(|&c| c != Cone::NONE)
    }
    pub fn has_objects(&self) -> bool {
        self.cones[0] != Cone::NONE
    }
    pub fn is_empty(&self) -> bool {
        self.kinds == 0 && !self.has_objects()
    }
    /// Every value is of one of `kinds` (vacuously for no value).
    pub fn only(&self, kinds: u32) -> bool {
        self.kinds & !kinds == 0 && !self.has_objects()
    }
    /// Some value may be of one of `kinds`.
    pub fn may(&self, kinds: u32) -> bool {
        self.kinds & kinds != 0
    }
    /// Whether the value is of one of `kinds`.
    pub fn is(&self, kinds: u32) -> Maybe {
        if !self.may(kinds) {
            Maybe::False
        } else if self.only(kinds) {
            Maybe::True
        } else {
            Maybe::Maybe
        }
    }
    pub fn nullable(&self) -> bool {
        self.may(kind::NULL)
    }
    #[must_use]
    pub fn without(mut self, kinds: u32) -> Value {
        self.kinds &= !kinds;
        self.drop_stale_refinement();
        self
    }
    /// A refinement speaks of the values beside `null` and the sentinel: with
    /// none left (`ForwardingTypeMask._nonEmptyIntersection`), the value is the
    /// one without it.
    fn drop_stale_refinement(&mut self) {
        if self.only(kind::SPECIAL) {
            self.refinement = Refinement(0);
        }
    }
    #[must_use]
    pub fn refined(mut self, r: Refinement) -> Value {
        self.refinement = r;
        self.drop_stale_refinement();
        self
    }
    /// The value of `null` and the sentinel alone, when it is one of them.
    pub fn only_special(&self) -> bool {
        self.only(kind::SPECIAL)
    }
    #[must_use]
    pub fn with(mut self, kinds: u32) -> Value {
        self.kinds |= kinds;
        self
    }
    /// The one class of every object, when the value is one (`getExactClass`).
    pub fn exact_class(&self) -> Option<ClassId> {
        (self.kinds == 0 && self.cones[1] == Cone::NONE)
            .then_some(self.cones[0])
            .filter(|&c| c != Cone::NONE && c.kind() == ConeKind::Exact)
            .map(Cone::class)
    }
}

/// The classes whose instances are the kinds of [`kind`], and those whose
/// instances JavaScript creates: what the SDK library names mean to the values.
///
/// The names are those of `dart:_interceptors` in both runtimes: `js_dev_runtime`
/// (DDC, which production uses) and `js_runtime` (`dart2js`), whose number
/// classes are finer.
#[derive(Debug, Clone)]
pub struct RuntimeClasses {
    pub object: ClassId,
    /// `Null` and `JSNull`.
    pub null: Vec<ClassId>,
    /// `int`: `JSNumber` implements it in DDC, but a fraction is not one.
    pub int: Option<ClassId>,
    /// The values of the kinds are the instances of the class.
    pub kinds: Vec<(ClassId, u32)>,
    /// `JavaScriptObject`: its subclasses are the objects of JavaScript, native
    /// and interop ones.
    pub js_object: Option<ClassId>,
    /// The `@JS()` classes: all of them have the instances of `js_object`.
    pub interop: FxHashSet<ClassId>,
    /// `_Enum`, the superclass of every `enum`.
    pub enums: Option<ClassId>,
}

impl RuntimeClasses {
    /// The superclass at run time. The model gives none to an `enum`, whose
    /// superclass is `_Enum`, and to a `mixin`, whose superclass is `Object`.
    pub fn superclass(&self, p: &Program, c: ClassId) -> Option<ClassId> {
        let class = p.class(c);
        class.supertype_class.or(match class.kind {
            ClassKind::Enum => self.enums.or(Some(self.object)),
            ClassKind::ExtensionType => None,
            _ => Some(self.object).filter(|&o| o != c),
        })
    }
    /// The kinds of the instances of each class of the SDK whose instances are
    /// values of kinds. The interfaces of `dart:core` come first.
    const CORE: [(&str, u32); 8] = [
        ("int", kind::INT),
        ("double", kind::NUM),
        ("num", kind::NUM),
        ("bool", kind::BOOL),
        ("String", kind::STRING),
        ("Function", kind::FUNCTION),
        ("Record", kind::RECORD),
        ("Type", kind::TYPE),
    ];
    const INTERCEPTORS: [(&str, u32); 15] = [
        ("JSBool", kind::BOOL),
        ("JSString", kind::STRING),
        ("JSNumber", kind::NUM),
        ("JSInt", kind::INT),
        ("JSPositiveInt", kind::POSITIVE_INT),
        ("JSUInt32", kind::UINT32),
        ("JSUInt31", kind::UINT31),
        ("JSNumNotInt", kind::FRACTION),
        ("JSArray", kind::ARRAY),
        ("JSMutableArray", kind::GROWABLE_ARRAY | kind::FIXED_ARRAY),
        ("JSFixedArray", kind::FIXED_ARRAY),
        ("JSExtendableArray", kind::GROWABLE_ARRAY),
        ("JSUnmodifiableArray", kind::UNMODIFIABLE_ARRAY),
        ("JSFunction", kind::FUNCTION),
        ("JavaScriptFunction", kind::FUNCTION),
    ];

    /// `None` without `Object`: the program has no `dart:core`.
    pub fn find(
        p: &Program,
        interner: &Interner,
        interop: FxHashSet<ClassId>,
    ) -> Option<RuntimeClasses> {
        let class = |library: &str, name: &str| {
            let name = interner.lookup(name)?;
            let i = p
                .classes
                .iter()
                .position(|c| c.name == name && p.library(c.library).uri == library)?;
            Some(ClassId(i as u32))
        };
        let of = |library: &'static str, names: &[(&str, u32)]| {
            let l: Vec<(ClassId, u32)> = names
                .iter()
                .filter_map(|&(n, kinds)| Some((class(library, n)?, kinds)))
                .collect();
            l
        };
        let mut kinds = of("dart:core", &Self::CORE);
        kinds.extend(of("dart:_interceptors", &Self::INTERCEPTORS));
        kinds.extend(of("dart:_runtime", &[("RecordImpl", kind::RECORD)]));
        kinds.extend(of("dart:_rti", &[("_Type", kind::TYPE)]));
        Some(RuntimeClasses {
            object: class("dart:core", "Object")?,
            null: [
                class("dart:core", "Null"),
                class("dart:_interceptors", "JSNull"),
            ]
            .into_iter()
            .flatten()
            .collect(),
            int: class("dart:core", "int"),
            kinds,
            js_object: class("dart:_interceptors", "JavaScriptObject"),
            interop,
            enums: class("dart:core", "_Enum"),
        })
    }
}

/// The class hierarchy of the closed world, as the abstract values ask for it
/// (`universe/class_hierarchy.dart`). A subclass is what has the class in its
/// chain of `extends`.
pub struct Classes {
    object: ClassId,
    parent: Vec<Option<ClassId>>,
    /// Preorder interval in the tree of `extends`.
    tree: Vec<(u32, u32)>,
    /// Supertypes of each class, itself included, sorted.
    supertypes: Vec<Box<[ClassId]>>,
    /// The instantiated classes below each class by subtyping, itself included,
    /// sorted.
    instantiated: Vec<Box<[ClassId]>>,
    /// How many of them are also subclasses.
    subclasses: Vec<u32>,
    /// The kinds whose values are instances of each class.
    kinds: Vec<u32>,
    null: Box<[ClassId]>,
    js_object: Option<ClassId>,
    interop: FxHashSet<ClassId>,
}

impl Classes {
    /// `instantiated` tells the classes some object of the program may have as
    /// its own: also the native classes whose objects the browser creates, and
    /// `PlainJavaScriptObject`, `UnknownJavaScriptObject`, `JavaScriptBigInt` and
    /// `JavaScriptSymbol` when a value of JavaScript may reach the program. What
    /// it says of the classes of the kinds is ignored: their instances are not
    /// objects here.
    pub fn new(
        p: &Program,
        runtime: &RuntimeClasses,
        instantiated: &dyn Fn(ClassId) -> bool,
    ) -> Classes {
        let parent = (0..p.classes.len() as u32)
            .map(|c| runtime.superclass(p, ClassId(c)))
            .collect();
        let interfaces = |c: ClassId| {
            let k = p.class(c);
            let l = k.mixin_classes.iter().chain(&k.interface_classes);
            l.chain(&k.on_classes).copied().collect()
        };
        Classes::from_edges(runtime, parent, &interfaces, instantiated)
    }
    /// `parent` has the superclass of each class and `interfaces` gives what else
    /// it is a direct subtype of.
    pub fn from_edges(
        runtime: &RuntimeClasses,
        parent: Vec<Option<ClassId>>,
        interfaces: &dyn Fn(ClassId) -> Vec<ClassId>,
        instantiated: &dyn Fn(ClassId) -> bool,
    ) -> Classes {
        let n = parent.len();
        let mut children: Vec<Vec<u32>> = vec![Vec::new(); n];
        let mut roots = Vec::new();
        for (i, q) in parent.iter().enumerate() {
            match q {
                Some(q) if q.0 as usize != i => children[q.0 as usize].push(i as u32),
                _ => roots.push(i as u32),
            }
        }
        // A class left at (MAX, 0) is in a cycle, which is an error already
        // reported: it is only its own subclass.
        let mut tree = vec![(u32::MAX, 0); n];
        let mut next = 0;
        let mut stack: Vec<(u32, bool)> = roots.iter().rev().map(|&r| (r, false)).collect();
        while let Some((c, done)) = stack.pop() {
            if done {
                tree[c as usize].1 = next;
                continue;
            }
            tree[c as usize].0 = next;
            next += 1;
            stack.push((c, true));
            stack.extend(children[c as usize].iter().rev().map(|&k| (k, false)));
        }
        let mut supertypes: Vec<Box<[ClassId]>> = Vec::with_capacity(n);
        for i in 0..n {
            let mut seen = FxHashSet::default();
            let mut work = vec![ClassId(i as u32)];
            while let Some(c) = work.pop() {
                if !seen.insert(c) {
                    continue;
                }
                work.extend(parent[c.0 as usize]);
                work.extend(interfaces(c));
            }
            let mut l: Vec<ClassId> = seen.into_iter().collect();
            l.sort_unstable();
            supertypes.push(l.into_boxed_slice());
        }
        Classes::with_supertypes(runtime, parent, tree, supertypes, instantiated)
    }
    fn with_supertypes(
        runtime: &RuntimeClasses,
        parent: Vec<Option<ClassId>>,
        tree: Vec<(u32, u32)>,
        supertypes: Vec<Box<[ClassId]>>,
        instantiated: &dyn Fn(ClassId) -> bool,
    ) -> Classes {
        let n = parent.len();
        let mut kinds = vec![0; n];
        for &(c, k) in &runtime.kinds {
            for &s in &supertypes[c.0 as usize] {
                kinds[s.0 as usize] |= k;
            }
        }
        if let Some(int) = runtime.int {
            kinds[int.0 as usize] = kind::INT;
        }
        let of_a_kind = |c: ClassId| {
            runtime.kinds.iter().any(|&(k, _)| k == c)
                || runtime.null.contains(&c)
                || runtime.interop.contains(&c)
        };
        let mut below: Vec<Vec<ClassId>> = vec![Vec::new(); n];
        for (i, above) in supertypes.iter().enumerate() {
            let c = ClassId(i as u32);
            if instantiated(c) && !of_a_kind(c) {
                for &s in above {
                    below[s.0 as usize].push(c);
                }
            }
        }
        let mut classes = Classes {
            object: runtime.object,
            parent,
            tree,
            supertypes,
            instantiated: below.into_iter().map(Vec::into_boxed_slice).collect(),
            subclasses: Vec::new(),
            kinds,
            null: runtime.null.clone().into_boxed_slice(),
            js_object: runtime.js_object,
            interop: runtime.interop.clone(),
        };
        classes.subclasses = (0..n)
            .map(|i| {
                let c = ClassId(i as u32);
                let below = classes.instantiated[i].iter();
                below.filter(|&&k| classes.is_subclass(k, c)).count() as u32
            })
            .collect();
        classes
    }
    pub fn is_subclass(&self, sub: ClassId, sup: ClassId) -> bool {
        let (a, b) = (self.tree[sub.0 as usize], self.tree[sup.0 as usize]);
        sub == sup || (b.0 <= a.0 && a.1 <= b.1 && a.0 != u32::MAX && b.0 != u32::MAX)
    }
    pub fn is_subtype(&self, sub: ClassId, sup: ClassId) -> bool {
        self.supertypes[sub.0 as usize].binary_search(&sup).is_ok()
    }
    pub fn supertypes(&self, c: ClassId) -> &[ClassId] {
        &self.supertypes[c.0 as usize]
    }
    pub fn superclass(&self, c: ClassId) -> Option<ClassId> {
        self.parent[c.0 as usize]
    }
    /// The instantiated classes below `c` by subtyping, itself included.
    pub fn instantiated_subtypes(&self, c: ClassId) -> &[ClassId] {
        &self.instantiated[c.0 as usize]
    }
    pub fn is_instantiated(&self, c: ClassId) -> bool {
        self.instantiated[c.0 as usize].binary_search(&c).is_ok()
    }

    /// The instantiated classes of a cone.
    fn members(&self, c: Cone) -> impl Iterator<Item = ClassId> + '_ {
        let (class, kind) = (c.class(), c.kind());
        let below = self.instantiated[class.0 as usize].iter().copied();
        below.filter(move |&k| match kind {
            ConeKind::Exact => k == class,
            ConeKind::Subclass => self.is_subclass(k, class),
            ConeKind::Subtype => true,
        })
    }
    fn contains(&self, c: Cone, class: ClassId) -> bool {
        match c.kind() {
            ConeKind::Exact => c.class() == class,
            ConeKind::Subclass => self.is_subclass(class, c.class()),
            ConeKind::Subtype => self.is_subtype(class, c.class()),
        }
    }
    /// The narrowest cone with the same objects (`FlatTypeMask.normalized`);
    /// `None` when there is none.
    fn normalized(&self, c: Cone) -> Option<Cone> {
        let class = c.class();
        let below = &self.instantiated[class.0 as usize];
        let count = match c.kind() {
            ConeKind::Exact => u32::from(self.is_instantiated(class)),
            ConeKind::Subclass => self.subclasses[class.0 as usize],
            ConeKind::Subtype => below.len() as u32,
        };
        match count {
            0 => None,
            1 => self
                .members(c)
                .next()
                .map(|k| Cone::new(k, ConeKind::Exact)),
            _ if c.kind() == ConeKind::Subtype
                && self.subclasses[class.0 as usize] == below.len() as u32 =>
            {
                Some(Cone::new(class, ConeKind::Subclass))
            }
            _ => Some(c),
        }
    }
    /// Every object of `a` is in `b`.
    fn cone_in(&self, a: Cone, b: Cone) -> bool {
        a == b
            || match (a.kind(), b.kind()) {
                (_, ConeKind::Exact) => false,
                (ConeKind::Exact | ConeKind::Subclass, ConeKind::Subclass) => {
                    self.is_subclass(a.class(), b.class())
                }
                (ConeKind::Subtype, ConeKind::Subclass) => {
                    b.class() == self.object || self.members(a).all(|k| self.contains(b, k))
                }
                (_, ConeKind::Subtype) => self.is_subtype(a.class(), b.class()),
            }
    }
    /// The one cone that is the union of the two, when one covers the other or
    /// they share the hierarchy (`FlatTypeMask.union`).
    fn cone_union(&self, a: Cone, b: Cone) -> Option<Cone> {
        if self.cone_in(a, b) {
            return Some(b);
        }
        if self.cone_in(b, a) {
            return Some(a);
        }
        let (x, y) = (a.class(), b.class());
        let wider = a.kind().max(b.kind()).max(ConeKind::Subclass);
        if self.is_subclass(y, x) {
            Some(Cone::new(x, wider))
        } else if self.is_subclass(x, y) {
            Some(Cone::new(y, wider))
        } else if self.is_subtype(y, x) {
            Some(Cone::new(x, ConeKind::Subtype))
        } else if self.is_subtype(x, y) {
            Some(Cone::new(y, ConeKind::Subtype))
        } else {
            None
        }
    }

    /// Makes the value of the objects of `cones` (`UnionTypeMask.unionOf`).
    fn set_cones(&self, v: &mut Value, cones: &[Cone]) {
        let mut out: Vec<Cone> = Vec::with_capacity(cones.len());
        for &c in cones {
            let Some(mut c) = self.normalized(c) else {
                continue;
            };
            // A cone that absorbs another may then absorb a third.
            while let Some(i) = out.iter().position(|&o| self.cone_union(o, c).is_some()) {
                let o = out.swap_remove(i);
                let u = self.cone_union(o, c).unwrap_or(c);
                c = self.normalized(u).unwrap_or(u);
            }
            out.push(c);
        }
        if out.len() > MAX_CONES {
            out = vec![self.flatten(&out)];
        }
        out.sort_unstable();
        v.cones = [Cone::NONE; MAX_CONES];
        v.cones[..out.len()].copy_from_slice(&out);
    }
    /// The smallest cone of a common supertype (`UnionTypeMask.flatten`).
    fn flatten(&self, cones: &[Cone]) -> Cone {
        let subclass = cones.iter().all(|c| c.kind() != ConeKind::Subtype);
        let mut best = (u32::MAX, Cone::new(self.object, ConeKind::Subclass));
        for &s in self.supertypes(cones[0].class()) {
            if !cones.iter().all(|c| self.is_subtype(c.class(), s)) {
                continue;
            }
            let as_subclass = subclass && cones.iter().all(|c| self.is_subclass(c.class(), s));
            let candidate = if as_subclass {
                (
                    self.subclasses[s.0 as usize],
                    Cone::new(s, ConeKind::Subclass),
                )
            } else {
                (
                    self.instantiated[s.0 as usize].len() as u32,
                    Cone::new(s, ConeKind::Subtype),
                )
            };
            best = best.min(candidate);
        }
        self.normalized(best.1).unwrap_or(best.1)
    }

    /// The objects of `kind` of `class`: nothing when none is instantiated.
    pub fn objects(&self, class: ClassId, kind: ConeKind) -> Value {
        let mut v = Value::EMPTY;
        self.set_cones(&mut v, &[Cone::new(class, kind)]);
        v
    }
    /// Every value `v` for which `v is C` holds, whatever the type arguments:
    /// the objects below the class and the kinds that implement it. This is the
    /// one meaning of a class as a type (`TypeMask.nonNullSubtype`).
    pub fn instances(&self, class: ClassId) -> Value {
        if self.null.contains(&class) {
            return Value::NULL;
        }
        let mut v = Value::EMPTY;
        let own = Cone::new(class, ConeKind::Subtype);
        match self.js_object.filter(|_| self.interop.contains(&class)) {
            // The interop classes are one type at run time. A Dart class may
            // implement one (a mock).
            Some(js) => {
                self.set_cones(&mut v, &[own, Cone::new(js, ConeKind::Subtype)]);
                v.kinds = self.kinds[js.0 as usize];
            }
            None => {
                self.set_cones(&mut v, &[own]);
                v.kinds = self.kinds[class.0 as usize];
            }
        }
        v
    }
    pub fn is_interop(&self, class: ClassId) -> bool {
        self.interop.contains(&class)
    }
    /// The kinds whose values are instances of `class`.
    pub fn kinds_of(&self, class: ClassId) -> u32 {
        self.kinds[class.0 as usize]
    }
    pub fn object(&self) -> ClassId {
        self.object
    }
    /// Any value, `null` included.
    pub fn any(&self) -> Value {
        let mut v = self.objects(self.object, ConeKind::Subclass);
        v.kinds = kind::ANY;
        v
    }
    pub fn union(&self, a: Value, b: Value) -> Value {
        if a == b || b.is_empty() {
            return a;
        }
        if a.is_empty() {
            return b;
        }
        let mut v = a;
        v.kinds |= b.kinds;
        // `null` and the sentinel do not weaken what is known of the others.
        let special = kind::NULL | kind::SENTINEL;
        v.refinement = if a.refinement == b.refinement || b.only(special) {
            a.refinement
        } else if a.only(special) {
            b.refinement
        } else {
            Refinement(0)
        };
        if a.cones != b.cones {
            let all: Vec<Cone> = a.cones().chain(b.cones()).collect();
            self.set_cones(&mut v, &all);
        }
        v
    }
    pub fn intersection(&self, a: Value, b: Value) -> Value {
        if a == b {
            return a;
        }
        let mut v = a;
        v.kinds &= b.kinds;
        // Each side holds for what is in both.
        if a.refinement == Refinement(0) {
            v.refinement = b.refinement;
        }
        if a.cones != b.cones {
            let mut out = Vec::new();
            for x in a.cones() {
                for y in b.cones() {
                    if self.cone_in(x, y) {
                        out.push(x);
                    } else if self.cone_in(y, x) {
                        out.push(y);
                    } else {
                        // `commonSubclasses`: the instantiated classes of both.
                        let both = self.members(x).filter(|&k| self.contains(y, k));
                        let both: Vec<ClassId> = both.collect();
                        if both.len() > MAX_CONES {
                            // One side alone is still right.
                            out.push(x);
                        } else {
                            out.extend(both.iter().map(|&k| Cone::new(k, ConeKind::Exact)));
                        }
                    }
                }
            }
            self.set_cones(&mut v, &out);
        }
        v.drop_stale_refinement();
        v
    }
    /// No value is in both.
    pub fn disjoint(&self, a: Value, b: Value) -> bool {
        a.kinds & b.kinds == 0
            && a.cones().all(|x| {
                b.cones().all(|y| {
                    !self.cone_in(x, y)
                        && !self.cone_in(y, x)
                        && !self.members(x).any(|k| self.contains(y, k))
                })
            })
    }
    /// Every value of `a` is in `b`.
    pub fn is_in(&self, a: Value, b: Value) -> bool {
        a.kinds & !b.kinds == 0
            && a.cones().all(|x| {
                b.cones().any(|y| self.cone_in(x, y))
                    || self
                        .members(x)
                        .all(|k| b.cones().any(|y| self.contains(y, k)))
            })
    }
    /// The classes of the objects of `v`, instantiated ones only.
    pub fn classes_of<'c>(&'c self, v: &'c Value) -> impl Iterator<Item = ClassId> + 'c {
        v.cones().flat_map(|c| self.members(c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Object ⊃ A ⊃ {B, C}; I implemented by C and D; D and E extend Object.
    fn world() -> Classes {
        let parent = [None, Some(0), Some(1), Some(1), None, Some(0), Some(0)];
        let sup: [&[u32]; 7] = [
            &[0],
            &[0, 1],
            &[0, 1, 2],
            &[0, 1, 3, 4],
            &[0, 4],
            &[0, 4, 5],
            &[0, 6],
        ];
        let tree = vec![(0, 6), (1, 4), (2, 3), (3, 4), (6, 7), (4, 5), (5, 6)];
        let runtime = RuntimeClasses {
            object: ClassId(0),
            null: Vec::new(),
            int: None,
            kinds: Vec::new(),
            js_object: None,
            interop: FxHashSet::default(),
            enums: None,
        };
        Classes::with_supertypes(
            &runtime,
            parent.iter().map(|p| p.map(ClassId)).collect(),
            tree,
            sup.iter()
                .map(|s| s.iter().map(|&x| ClassId(x)).collect())
                .collect(),
            // I (4) is abstract.
            &|c| c.0 != 4,
        )
    }

    fn all_values(w: &Classes) -> Vec<Value> {
        let mut out = vec![Value::EMPTY, Value::NULL, Value::INT, Value::BOOL, w.any()];
        for i in 0..7 {
            for k in [ConeKind::Exact, ConeKind::Subclass, ConeKind::Subtype] {
                let v = w.objects(ClassId(i), k);
                out.push(v);
                out.push(v.with(kind::NULL | kind::STRING));
            }
        }
        out
    }

    /// What the operations say of the classes, against the sets of classes.
    #[test]
    fn operations_are_sound() {
        let w = world();
        let set = |v: &Value| {
            let mut s: Vec<ClassId> = w.classes_of(v).collect();
            s.sort_unstable();
            s.dedup();
            s
        };
        let values = all_values(&w);
        for a in &values {
            for b in &values {
                let (sa, sb) = (set(a), set(b));
                let u = w.union(*a, *b);
                let i = w.intersection(*a, *b);
                assert_eq!(u, w.union(*b, *a), "{a:?} {b:?}");
                assert_eq!(u.kinds, a.kinds | b.kinds);
                assert_eq!(i.kinds, a.kinds & b.kinds);
                let su = set(&u);
                assert!(sa.iter().chain(&sb).all(|k| su.contains(k)), "{a:?} {b:?}");
                let si = set(&i);
                for k in sa.iter().filter(|k| sb.contains(k)) {
                    assert!(si.contains(k), "{a:?} {b:?} {i:?}");
                }
                if w.disjoint(*a, *b) {
                    assert!(i.is_empty(), "{a:?} {b:?}");
                }
                let inside = sa.iter().all(|k| sb.contains(k)) && a.kinds & !b.kinds == 0;
                assert_eq!(w.is_in(*a, *b), inside, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn cones_are_normalized() {
        let w = world();
        // B has no subclass; the only subtypes of I are C and D.
        assert_eq!(
            w.objects(ClassId(2), ConeKind::Subtype),
            w.objects(ClassId(2), ConeKind::Exact)
        );
        assert!(w.objects(ClassId(4), ConeKind::Exact).is_empty());
        let c_or_d = w.union(
            w.objects(ClassId(3), ConeKind::Exact),
            w.objects(ClassId(5), ConeKind::Exact),
        );
        assert_eq!(c_or_d.cones().count(), 2);
        assert_eq!(
            w.objects(ClassId(3), ConeKind::Exact).exact_class(),
            Some(ClassId(3))
        );
    }

    #[test]
    fn kinds_are_exact() {
        let v = Value::UINT31.with(kind::NULL);
        assert!(v.only(kind::INT | kind::NULL));
        assert_eq!(v.is(kind::INT), Maybe::Maybe);
        assert_eq!(v.without(kind::NULL).is(kind::INT), Maybe::True);
        assert_eq!(v.is(kind::STRING), Maybe::False);
    }
}
