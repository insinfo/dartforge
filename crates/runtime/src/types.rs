// Native runtime: runtime types (RTI, docs/NATIVO-PLANO.md
// §7.7), following the dart2js design (`sdk/lib/_internal/js_runtime/lib/rti.dart`):
//
// * a **universe** of canonical types per isolate: each type is an id
//   (`i64`) of a *hash-consed* table — the same type always has the
//   same id, so type equality is id equality;
// * **recipes**: the compiler describes a type by a short text (the
//   grammar is in `Reader`) that the runtime reads once (the getter of the
//   recipe's global keeps the id). A recipe can have **variables**:
//   `P<i>`, the i-th type parameter of the class that declares the current
//   code, and `M<i>`, the i-th type argument of the current generic
//   function. `dartforge_rti_eval` replaces the variables with the types of
//   the environment (the type of `this` seen as that class, and the tuple of
//   function arguments) — dart2js's `_Rti._eval`;
// * **supertype rules** per class (dart2js's `_Universe.findRule`):
//   for each class `C<X…>`, its supertypes written in `P<i>`;
//   registered by the generated code at startup;
// * the **type of each generic object** lives in the `metadata` of the block
//   header (`layout::Header`, `id + 1`; docs/NATIVO-ESPACO-UNIFICADO.md
//   §2.15), for every object of the space — lists and closures included; an
//   object without metadata has the raw type of its class (`dynamic` arguments).
//
// Subtyping follows the rules of the specification (Dart 3, no legacy types;
// "Subtypes", dart2js's `_isSubtype`), with a per-pair cache.

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Type {
    Dynamic,
    Void,
    Never,
    Null,
    /// Class (RTI id) and arguments.
    Interface(i64, Vec<i64>),
    /// `T?` (normalized: `T` is neither nullable nor top).
    Nullable(i64),
    FutureOr(i64),
    /// `R Function<X…>(pos…, [opt…], {named…})`: `n_required` of the
    /// positionals are required; the named ones come sorted by name, those of
    /// a tear-off in the order of the declaration, as the VM writes them. The
    /// order is only for the text: [`Universe::with_sorted_names`].
    Function {
        generics: usize,
        /// The bounds of the type parameters (which may name them, `B<i>`);
        /// empty when every one is a top type.
        bounds: Vec<i64>,
        ret: i64,
        pos: Vec<i64>,
        n_required: usize,
        named: Vec<(String, i64, bool)>,
    },
    /// Bound variable of a generic function type (De Bruijn index).
    Enabled(usize),
    Record {
        pos: Vec<i64>,
        named: Vec<(String, i64)>,
    },
    /// Recipe variables: class parameter and function argument.
    ClassParam(usize),
    FunctionParam(usize),
    /// The type arguments of a generic call (the `M<i>` environment).
    Tuple(Vec<i64>),
}

/// The SDK classes the runtime needs to know (registered by the
/// generated code): `dartforge_rti_runtime_class`.
#[derive(Default)]
struct RuntimeClasses {
    int: i64,
    double: i64,
    bool_: i64,
    string: i64,
    list: i64,
    map: i64,
    set: i64,
    function: i64,
    record: i64,
    future: i64,
    object: i64,
    string_buffer: i64,
    regexp: i64,
    matchc: i64,
    type_: i64,
}

/// A class that left the program in a reload ([`Universe::retired`]).
#[derive(Clone)]
struct Retired {
    /// The supertype rules of its last text.
    rules: Vec<(i64, i64)>,
    /// The superclasses it had then.
    superclasses: Vec<i64>,
}

impl Retired {
    /// The superclasses, each with its type arguments in the parameters of the class.
    fn arguments(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        let above = |(sup, _): &(i64, i64)| self.superclasses.contains(sup);
        self.rules.iter().copied().filter(above)
    }
}

/// A class as the objects see it that were created before an edit of the type arguments
/// of its superclasses (`extends S<int>`, now `extends S<String>`): an object has those
/// it was created with. In the type of such an object ([`ref_type`]), and nowhere else,
/// the class is the number of this entry ([`kept_class`]), which has rules of its own.
struct Kept {
    class: i64,
    /// The superclasses of then, each with its type arguments in the parameters of
    /// `class`.
    arguments: Vec<(i64, i64)>,
}

/// The [`Kept`] classes of the process, as the types are: an object takes its type to
/// another isolate.
static KEPT: std::sync::RwLock<Vec<Kept>> = std::sync::RwLock::new(Vec::new());

/// Set by the first publication: what gives an isolate the rules of the [`Kept`]
/// classes, at the end of its registrations. Only a reload refers to that code, so an
/// executable does not have it.
static KEPT_RULES: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// The number in types of entry `index` of [`KEPT`], a class `class`: above 32 bits, where
/// no class of the program is.
fn kept_number(class: i64, index: usize) -> i64 {
    class | (index as i64 + 1) << 32
}

/// The class declared in the program that `class`, maybe a [`Kept`] one, is.
fn declared_class(class: i64) -> i64 {
    if class >> 32 > 0 {
        class & 0xffff_ffff
    } else {
        class
    }
}

/// The number of the [`Kept`] class of `class` with `arguments`, the same in every isolate.
fn kept_class(class: i64, arguments: Vec<(i64, i64)>) -> i64 {
    let mut kept = KEPT.write().unwrap_or_else(|e| e.into_inner());
    let known = (kept.iter()).position(|k| k.class == class && k.arguments == arguments);
    let index = known.unwrap_or_else(|| {
        kept.push(Kept { class, arguments });
        kept.len() - 1
    });
    kept_number(class, index)
}

/// The type arguments of the supertype `sup` in `rules`.
fn rule_of(rules: &[(i64, i64)], sup: i64) -> Option<i64> {
    let rule = rules.iter().find(|(c, _)| *c == sup);
    rule.map(|&(_, model)| model)
}

#[derive(Default)]
struct Universe {
    /// Local copy (without lock) of the types of the [`GlobalUniverse`] that
    /// this isolate has already seen, by id.
    types: Vec<Option<&'static Type>>,
    ix: HashMap<Type, i64>,
    /// Supertypes of each class: (supertype class, model in `P<i>`).
    rules: HashMap<i64, Vec<(i64, i64)>>,
    /// Name and number of type parameters of each class (RTI id).
    classes: HashMap<i64, (String, usize)>,
    /// The declaration-site variance of the parameters of a class of the
    /// `variance` experiment (`class C<in T, inout U>`), one per parameter:
    /// 0 covariant (also `out` and the legacy default), 2 contravariant
    /// (`in`), 3 invariant (`inout`) — the codes of DDC's
    /// `addTypeParameterVariances`. A class without an entry is covariant.
    variances: HashMap<i64, Vec<u8>>,
    /// During the publication of a reload, the classes that the table of the new
    /// text has not named yet: in the end, those that left the program.
    left: HashSet<i64>,
    /// During the publication of a reload, the rules that each class which the table
    /// named had before.
    previous: HashMap<i64, Vec<(i64, i64)>>,
    /// What the last text of each class that left the program said of it. Its `rules`
    /// are derived from this and from the current text of the others.
    retired: HashMap<i64, Retired>,
    /// RTI class of a heap class id that is not the same number (the
    /// runtime's error classes 1000–1012).
    from_heap: HashMap<i64, i64>,
    rt: RuntimeClasses,
    /// The bounds of the variables of the generic function types being
    /// compared, by level (`Type::Enabled`): those of `S` in `S <: T`.
    bound_env: Vec<i64>,
    cache_sub: HashMap<(i64, i64), bool>,
    eval_cache: HashMap<(i64, i64, i64, i64), i64>,
    recipes: HashMap<Vec<u16>, i64>,
    /// `Interface(class, [])` already interned, per class: the type of every
    /// `int`, `double`, `String`… of a check, without building and hashing the
    /// `Type` each time (interned ids never change).
    no_args: HashMap<i64, i64>,
    /// The raw type of each class, with the arity it was computed with (a
    /// reload that changes the arity recomputes it).
    raws: HashMap<i64, (usize, i64)>,
    /// Direct-mapped memo (no collision resolution: the new entry takes the slot)
    /// of `v is t`, by the value key ([`value_key`]): `(key, t,
    /// answer)`. Avoids building the value's type and the subtype cache on every
    /// covariance check (`K`/`V` of a map's `[]=`, `E` of a list's
    /// `add`), which the VM does with an inline class test.
    memo_and: Vec<(i64, i64, bool)>,
    /// The same for `dartforge_rti_eval`: `[key of this, model,
    /// class, tuple, result]`.
    memo_eval: Vec<[i64; 5]>,
    /// The same for `dartforge_rti_set` of a runtime collection:
    /// `[concrete class, requested type, stored type]` — the `List<E>` of a
    /// literal seen as `_GrowableList<E>` went through `as_supertype`
    /// (and a new `Vec`) on every list created (N17).
    memo_set: Vec<[i64; 3]>,
    /// Concrete list types derived from immutable constructor tuple ids.
    /// A bounded memo avoids cloning and hashing their argument vectors on
    /// each allocation, without retaining any managed object.
    memo_list_tuple: Vec<[i64; 3]>,
    memo_list_tuple_enabled: bool,
}

/// The size of the direct-mapped memos of the [`Universe`] (power of 2).
const MEMO_N: usize = 1 << 10;
const LIST_TUPLE_MEMO_N: usize = 64;

/// The first of the two ways of `(tuple, class)` in the list-tuple memo.
fn list_tuple_set(tuple: i64, class: i64) -> usize {
    memo_slot(tuple, class, 0) & (LIST_TUPLE_MEMO_N - 2)
}

/// Sorts the named parameters or fields of a recipe by name, stably: a few
/// entries, where an insertion sort is as fast as the standard one in a small
/// part of its code (each standard sort instance took ~5 KB of a WebAssembly
/// module).
fn sort_named<T>(named: &mut [T], name: impl Fn(&T) -> &str) {
    for i in 1..named.len() {
        let mut j = i;
        while j > 0 && name(&named[j - 1]) > name(&named[j]) {
            named.swap(j - 1, j);
            j -= 1;
        }
    }
}

/// The slot of a key in the direct-mapped memos.
fn memo_slot(a: i64, b: i64, c: i64) -> usize {
    let h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ (c as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    (h >> (64 - MEMO_N.trailing_zeros())) as usize
}

/// A key that determines the type of `h` in [`value_type`] without
/// building it (§2.15): the reified type stored in the object (the metadata, > 0), or,
/// without it, `-16 - cid` — for every value: `null` and `Smi` by cids 1 and 2,
/// the others by the header cid. A positional record without metadata has
/// no key (its type comes from the fields). `None` also for what is not a
/// valid value.
fn value_key(h: i64) -> Option<i64> {
    use crate::layout::{HANDLE_OFFSET, cid};
    if h == 0 {
        return Some(-16 - i64::from(cid::NULL));
    }
    if smi::is_smi(h) {
        return Some(-16 - i64::from(cid::SMI));
    }
    if !crate::layout::is_object(h) {
        return None;
    }
    // The metadata and the class in the header, without the heap (the handle is the block + 2;
    // also holds for the image statics).
    // SAFETY: the handle of a live object (the value the generated code
    // passed) points to its block header.
    #[allow(unsafe_code)]
    let c = unsafe { *((h - HANDLE_OFFSET) as *const crate::layout::Header) };
    let ty = crate::layout::type_word(c.metadata);
    if ty != 0 {
        return Some(i64::from(ty));
    }
    (c.class_id != cid::RECORD).then(|| -16 - i64::from(c.class_id))
}

thread_local! {
    static RTI: IsolateCell<Universe> = isolate_cell(Universe::new());
}

/// Type ids belong to the PROCESS, not to the isolate (docs/NATIVO-PROJETOS-REAIS.md,
/// C11): an id kept as a raw word — the type argument `T` that a
/// generic closure captured in its context, the type tuple of a call —
/// crosses `Isolate.spawn` copied as a number, and in the new isolate it had to
/// denote the same type. With one universe per isolate, the main isolate's id
/// pointed to another type (or outside the table: the
/// "index out of bounds" panic of `NotificationServiceWorker` in new_sali/backend).
/// The VM sends type arguments as objects. Here the canonical table is
/// a single one, append-only (each type leaked to live for the whole process); each
/// isolate keeps its local copy of those it has already seen, and only a new type goes
/// through the lock.
struct GlobalUniverse {
    types: Vec<&'static Type>,
    ix: HashMap<Type, i64>,
}

fn global_universe() -> &'static std::sync::RwLock<GlobalUniverse> {
    static G: std::sync::OnceLock<std::sync::RwLock<GlobalUniverse>> = std::sync::OnceLock::new();
    G.get_or_init(|| {
        let mut g = GlobalUniverse {
            types: Vec::new(),
            ix: HashMap::default(),
        };
        // The fixed ids: T_DINAMICO, T_VAZIO, T_NUNCA, T_NULO.
        for t in [Type::Dynamic, Type::Void, Type::Never, Type::Null] {
            let id = g.types.len() as i64;
            g.types.push(Box::leak(Box::new(t.clone())));
            g.ix.insert(t, id);
        }
        std::sync::RwLock::new(g)
    })
}

/// The type `id` of the process table.
fn global_type(id: i64) -> Option<&'static Type> {
    let g = global_universe().read().unwrap_or_else(|e| e.into_inner());
    usize::try_from(id)
        .ok()
        .and_then(|i| g.types.get(i).copied())
}

/// Slots of the [`FAST_MEMO`] (power of 2).
const FAST_MEMO_N: usize = 256;

thread_local! {
    /// The direct-mapped memo of `v is t` in front of the [`Universe`]
    /// (docs/NATIVO-PLANO.md §13.2, item 7): `[key of the value, t, response]`,
    /// the same key and the same answers as `memo_and`, but in a thread
    /// static with no destructor nor `RefCell`. A hit avoids accessing the
    /// universe, the `borrow` and the `test_without_value` lookups — which weighs
    /// on the two covariance checks of each `map[k] = v`. Forgotten
    /// together with the universe memos ([`Universe::forget_memos`]). An empty
    /// slot is all zeros (no key is 0), so the memo is zero-fill memory.
    static FAST_MEMO: std::cell::UnsafeCell<[[i64; 3]; FAST_MEMO_N]> =
        const { std::cell::UnsafeCell::new([[0; 3]; FAST_MEMO_N]) };
}

/// The slot of `(key, t)` in the [`FAST_MEMO`].
#[inline(always)]
fn fast_slot(key: i64, t: i64) -> usize {
    let h = (key as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (t as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    (h >> (64 - FAST_MEMO_N.trailing_zeros())) as usize
}

/// `v is t` stored in the [`FAST_MEMO`] for the value key. No key
/// is 0: the empty slot never matches.
#[inline(always)]
#[allow(unsafe_code)]
fn fast_memo_read(key: i64, t: i64) -> Option<u8> {
    // SAFETY: the memo belongs to this thread and no reference to it outlives the
    // read.
    let e = FAST_MEMO.with(|m| unsafe { (*m.get())[fast_slot(key, t)] });
    (e[0] == key && e[1] == t).then_some(e[2] as u8)
}

#[allow(unsafe_code)]
fn fast_memo_store(key: i64, t: i64, r: bool) {
    // SAFETY: as in `fast_memo_read`.
    FAST_MEMO.with(|m| unsafe { (*m.get())[fast_slot(key, t)] = [key, t, i64::from(r)] });
}

#[allow(unsafe_code)]
fn fast_memo_forget() {
    // SAFETY: as in `fast_memo_read`.
    FAST_MEMO.with(|m| unsafe { *m.get() = [[0; 3]; FAST_MEMO_N] });
}

impl Type {
    /// The type with each child type replaced by `f(child)`.
    fn with_children(&self, mut f: impl FnMut(i64) -> i64) -> Type {
        match self {
            Type::Interface(c, args) => Type::Interface(*c, args.iter().map(|&x| f(x)).collect()),
            Type::Nullable(x) => Type::Nullable(f(*x)),
            Type::FutureOr(x) => Type::FutureOr(f(*x)),
            Type::Function {
                generics,
                bounds,
                ret,
                pos,
                n_required,
                named,
            } => Type::Function {
                generics: *generics,
                bounds: bounds.iter().map(|&x| f(x)).collect(),
                ret: f(*ret),
                pos: pos.iter().map(|&x| f(x)).collect(),
                n_required: *n_required,
                named: named
                    .iter()
                    .map(|(n, x, r)| (n.clone(), f(*x), *r))
                    .collect(),
            },
            Type::Record { pos, named } => Type::Record {
                pos: pos.iter().map(|&x| f(x)).collect(),
                named: named.iter().map(|(n, x)| (n.clone(), f(*x))).collect(),
            },
            Type::Tuple(args) => Type::Tuple(args.iter().map(|&x| f(x)).collect()),
            Type::Dynamic
            | Type::Void
            | Type::Never
            | Type::Null
            | Type::Enabled(_)
            | Type::ClassParam(_)
            | Type::FunctionParam(_) => self.clone(),
        }
    }
}

/// The result of `make` for `root`, which is made from those of other ones, found in `made`:
/// `make` gives `None` and the ones that are `missing`, and is asked again when they are
/// there. A value nests as deep as the program builds it (a list made of records), and so
/// does its type: no walk over them may be a recursion on the stack of the program, nor
/// visit one again for each place where it is.
fn from_the_inside(
    root: i64,
    made: &mut HashMap<i64, i64>,
    mut make: impl FnMut(i64, &HashMap<i64, i64>, &mut Vec<i64>) -> Option<i64>,
) -> i64 {
    if let Some(&known) = made.get(&root) {
        return known;
    }
    let (mut pending, mut missing) = (vec![root], Vec::new());
    loop {
        let &one = pending.last().expect("the root is the last to leave");
        let result = match made.get(&one) {
            Some(&known) => Some(known),
            None => make(one, made, &mut missing),
        };
        let Some(result) = result else {
            pending.append(&mut missing);
            continue;
        };
        pending.pop();
        made.insert(one, result);
        if pending.is_empty() {
            return result;
        }
    }
}

/// The result for `one` in `made`; if there is none, `one` goes to `missing`
/// ([`from_the_inside`]) and the answer does not count.
fn known_or_missing(one: i64, made: &HashMap<i64, i64>, missing: &mut Vec<i64>) -> i64 {
    made.get(&one).copied().unwrap_or_else(|| {
        missing.push(one);
        0
    })
}

/// The types of a message to another isolate: each id of this isolate's
/// universe becomes an index of its own table, with children before
/// parents (type ids are per isolate; class ids, per program).
#[derive(Clone, Default)]
pub struct MessageTypes {
    types: Vec<Type>,
    ix: HashMap<i64, i64>,
}

impl MessageTypes {
    /// The index (in the message table) of this isolate's type `id`.
    pub fn export(&mut self, id: i64) -> i64 {
        let MessageTypes { types, ix } = self;
        from_the_inside(id, ix, |id, ix, missing| {
            let t = RTI.with(|u| u.borrow().ty(id));
            let local = t.with_children(|child| known_or_missing(child, ix, missing));
            missing.is_empty().then(|| {
                types.push(local);
                types.len() as i64 - 1
            })
        })
    }

    /// The ids, in this isolate's universe, of all types in the table.
    pub fn import(&self) -> Vec<i64> {
        RTI.with(|u| {
            let mut u = u.borrow_mut();
            let mut ids: Vec<i64> = Vec::with_capacity(self.types.len());
            for t in &self.types {
                let t = t.with_children(|child| ids[child as usize]);
                ids.push(u.intern(t));
            }
            ids
        })
    }
}

/// The first type in `t` (only in its arguments, with `only_arguments`) that no message takes
/// out of the isolate group, and the text of the error
/// (`AbstractType::IsTypeClassAllowedBySpawnUri`, `runtime/vm/object.cc`).
pub(crate) fn type_kept_in_the_group(t: i64, only_arguments: bool) -> Option<(i64, &'static str)> {
    RTI.with(|u| {
        let u = u.borrow();
        let mut pending = match u.ty(t) {
            Type::Interface(_, args) if only_arguments => args.clone(),
            _ if only_arguments => return None,
            _ => vec![t],
        };
        while let Some(t) = pending.pop() {
            let bare = match u.ty(t) {
                Type::Nullable(inner) => *inner,
                _ => t,
            };
            match u.ty(bare) {
                Type::Interface(class, args) if type_leaves_the_group(*class) => {
                    pending.extend(args)
                }
                Type::Interface(..) | Type::FutureOr(_) => return Some((t, "is a Type")),
                Type::Function { .. } => return Some((t, "is a FunctionType reachable via ")),
                Type::Record { .. } => return Some((t, "is a RecordType reachable via ")),
                _ => {}
            }
        }
        None
    })
}

const T_DYNAMIC: i64 = 0;
const T_VOID: i64 = 1;
const T_NEVER: i64 = 2;
const T_NULL: i64 = 3;

impl Universe {
    fn new() -> Self {
        let mut u = Universe {
            // Runtime-only ablation: both paths produce the same canonical type.
            memo_list_tuple_enabled: !crate::console::env_var("DARTFORGE_RTI_LIST_TUPLE_CACHE")
                .is_ok_and(|value| value == "0"),
            ..Universe::default()
        };
        for t in [Type::Dynamic, Type::Void, Type::Never, Type::Null] {
            u.intern(t);
        }
        u
    }

    /// Forgets the direct-mapped memos (a new rule, class or runtime shape
    /// can change a stored answer).
    fn forget_memos(&mut self) {
        fast_memo_forget();
        crate::heap::TABLES.with(crate::heap::ThreadTables::rti_memo_clear);
        list_shape_memo_forget();
        self.memo_and.clear();
        self.memo_eval.clear();
        self.memo_set.clear();
        self.memo_list_tuple.clear();
    }

    /// `v is t` stored for the value key.
    fn memo_and_read(&self, key: i64, t: i64) -> Option<bool> {
        let (c, tt, r) = *self.memo_and.get(memo_slot(key, t, 0))?;
        (c == key && tt == t).then_some(r)
    }

    fn memo_and_store(&mut self, key: i64, t: i64, r: bool) {
        if self.memo_and.is_empty() {
            // An empty slot never matches: no key is 0 (metadata
            // is > 0, kinds < 0).
            self.memo_and = vec![(0, 0, false); MEMO_N];
        }
        let i = memo_slot(key, t, 0);
        self.memo_and[i] = (key, t, r);
    }

    /// Stored `dartforge_rti_eval`.
    fn memo_eval_read(&self, k: [i64; 4]) -> Option<i64> {
        let e = self
            .memo_eval
            .get(memo_slot(k[0], k[1], k[2] ^ k[3].rotate_left(32)))?;
        (e[..4] == k).then_some(e[4])
    }

    fn memo_eval_store(&mut self, k: [i64; 4], r: i64) {
        if self.memo_eval.is_empty() {
            self.memo_eval = vec![[0, -1, 0, 0, 0]; MEMO_N];
        }
        let i = memo_slot(k[0], k[1], k[2] ^ k[3].rotate_left(32));
        self.memo_eval[i] = [k[0], k[1], k[2], k[3], r];
    }
    /// The type `t`, or, for a function type with the named parameters in the order
    /// of the declaration, the same type with them in alphabetical order.
    fn with_sorted_names(&mut self, t: i64) -> i64 {
        let Type::Function { named, .. } = self.ty(t) else {
            return t;
        };
        if named.is_sorted_by(|a, b| a.0 <= b.0) {
            return t;
        }
        let mut sorted = self.ty(t).clone();
        if let Type::Function { named, .. } = &mut sorted {
            sort_named(named, |e| e.0.as_str());
        }
        self.intern(sorted)
    }

    fn intern(&mut self, mut t: Type) -> i64 {
        if let Some(&id) = self.ix.get(&t) {
            return id;
        }
        // The bounds of a generic function type that are all the implicit
        // `Object?` (written so, or left so by substitution) are the absent
        // list: `<X>() => void` is one type however it was built.
        if let Type::Function { bounds, .. } = &mut t
            && !bounds.is_empty()
            && bounds
                .iter()
                .all(|&b| matches!(self.ty(b), Type::Nullable(x) if self.e_object(*x)))
        {
            bounds.clear();
            if let Some(&id) = self.ix.get(&t) {
                return id;
            }
        }
        let (id, r) = {
            let mut g = global_universe().write().unwrap_or_else(|e| e.into_inner());
            match g.ix.get(&t) {
                Some(&id) => (id, g.types[id as usize]),
                None => {
                    let id = g.types.len() as i64;
                    let r: &'static Type = Box::leak(Box::new(t.clone()));
                    g.types.push(r);
                    g.ix.insert(t.clone(), id);
                    (id, r)
                }
            }
        };
        let i = id as usize;
        if self.types.len() <= i {
            self.types.resize(i + 1, None);
        }
        self.types[i] = Some(r);
        self.ix.insert(t, id);
        id
    }

    /// The type `id`, if it exists (the local copy, otherwise the process table).
    fn get_value(&self, id: i64) -> Option<&'static Type> {
        match usize::try_from(id)
            .ok()
            .and_then(|i| self.types.get(i).copied().flatten())
        {
            Some(t) => Some(t),
            None => global_type(id),
        }
    }

    fn ty(&self, id: i64) -> &'static Type {
        self.get_value(id).expect("invalid type")
    }

    fn is_top(&self, id: i64) -> bool {
        match self.ty(id) {
            Type::Dynamic | Type::Void => true,
            Type::Nullable(x) => self.e_object(*x),
            Type::FutureOr(x) => self.is_top(*x),
            _ => false,
        }
    }

    /// `v is t` when the answer does not depend on the value's type: `t` is a
    /// top type, or `Object` and `v` is not null. The case of every `as E` with
    /// `E` = `Object?`/`dynamic` in SDK collections; spares building the value's
    /// type (the heap, the metadata, the universe) and the subtype cache.
    fn test_without_value(&self, v: i64, t: i64) -> Option<bool> {
        if self.is_top(t) {
            return Some(true);
        }
        if v != 0 && self.e_object(t) {
            return Some(true);
        }
        None
    }

    fn e_object(&self, id: i64) -> bool {
        matches!(self.ty(id), Type::Interface(c, a) if *c == self.rt.object && a.is_empty())
    }

    /// Normalized `T?` (specification, "Type normalization").
    fn nullable(&mut self, t: i64) -> i64 {
        match self.ty(t).clone() {
            Type::Dynamic | Type::Void | Type::Null | Type::Nullable(_) => t,
            Type::Never => T_NULL,
            Type::FutureOr(x) if self.is_nullable(x) => t,
            _ => self.intern(Type::Nullable(t)),
        }
    }

    fn is_nullable(&self, t: i64) -> bool {
        match self.ty(t) {
            Type::Dynamic | Type::Void | Type::Null | Type::Nullable(_) => true,
            Type::FutureOr(x) => self.is_nullable(*x),
            _ => false,
        }
    }

    /// Normalized `FutureOr<T>`.
    fn future_or(&mut self, t: i64) -> i64 {
        if self.is_top(t) || self.e_object(t) {
            return t;
        }
        match self.ty(t) {
            Type::Never => self.interface(self.rt.future, vec![T_NEVER]),
            Type::Null => {
                let f = self.interface(self.rt.future, vec![T_NULL]);
                self.nullable(f)
            }
            _ => self.intern(Type::FutureOr(t)),
        }
    }

    fn interface(&mut self, class: i64, args: Vec<i64>) -> i64 {
        if args.is_empty() {
            if let Some(&id) = self.no_args.get(&class) {
                return id;
            }
            let id = self.intern(Type::Interface(class, args));
            self.no_args.insert(class, id);
            return id;
        }
        self.intern(Type::Interface(class, args))
    }

    /// The RTI class of a heap class id.
    fn heap_class(&self, id: i64) -> i64 {
        self.from_heap.get(&id).copied().unwrap_or(id)
    }

    /// Raw type of a class: `dynamic` arguments.
    fn raw_value(&mut self, class: i64) -> i64 {
        let n = self.classes.get(&class).map_or(0, |c| c.1);
        if let Some(&(arity, id)) = self.raws.get(&class)
            && arity == n
        {
            return id;
        }
        let id = self.interface(class, vec![T_DYNAMIC; n]);
        self.raws.insert(class, (n, id));
        id
    }

    /// The rules of `class`, which left the program, with the direct supertypes that
    /// the program has `now` ([`settle_left_classes`]).
    fn settle_rules(&mut self, class: i64, now: &SupertypeEdges) {
        let Some(own) = self.retired.get(&class).cloned() else {
            return;
        };
        let arguments: Vec<_> = own.arguments().collect();
        let rules = self.derived_rules(class, own.rules, &arguments, now);
        self.rules.insert(class, rules);
    }

    /// Gives each [`Kept`] class its rules, with the direct supertypes that the program
    /// has `now`: as those of a class that left the program, from the text that the class
    /// has, or had last, and the type arguments of its objects.
    fn settle_kept_classes(&mut self, now: &SupertypeEdges) {
        let kept = KEPT.read().unwrap_or_else(|e| e.into_inner());
        for (i, Kept { class, arguments }) in kept.iter().enumerate() {
            let Some(described) = self.classes.get(class).cloned() else {
                continue;
            };
            let mut arguments = arguments.clone();
            if let Some(own) = self.retired.get(class) {
                let gained = |(sup, _): &(i64, i64)| rule_of(&arguments, *sup).is_none();
                let gained: Vec<_> = own.arguments().filter(gained).collect();
                arguments.extend(gained);
            }
            let parameters = (0..described.1)
                .map(|i| self.intern(Type::ClassParam(i)))
                .collect();
            let declared = self.interface(*class, parameters);
            let mut text = self.text_rules(*class);
            text.push((*class, declared));
            let rules = self.derived_rules(*class, text, &arguments, now);
            let number = kept_number(*class, i);
            self.rules.insert(number, rules);
            self.classes.insert(number, described);
        }
    }

    /// The rules of `class`, whose text has the rules `text`, with the direct supertypes
    /// that the program has `now`. Its superclasses have the type arguments of
    /// `arguments`; one that is not there, those that the class below gives it.
    fn derived_rules(
        &mut self,
        class: i64,
        text: Vec<(i64, i64)>,
        arguments: &[(i64, i64)],
        now: &SupertypeEdges,
    ) -> Vec<(i64, i64)> {
        type Level = (i64, Vec<(i64, i64)>, Option<Vec<i64>>);
        // What the edges cannot say: the class itself and what has no edges.
        let mut rules = text.clone();
        rules.retain(|(sup, _)| *sup == class || !now.contains_key(sup));
        // The class and its superclasses, with the rules of their own text and their
        // type arguments in the parameters of `class` (`None`: the class itself).
        let mut levels: Vec<Level> = vec![(class, text, None)];
        for sup in superclasses_of(class, now) {
            let (_, text, args) = levels.last().expect("the class itself");
            let model = match rule_of(arguments, sup) {
                Some(model) => model,
                None => match rule_of(text, sup) {
                    Some(model) => self.model_within(model, args.as_deref()),
                    None => continue,
                },
            };
            rules.push((sup, model));
            levels.push((sup, self.text_rules(sup), Some(self.arguments_of(model))));
        }
        for (level, text, args) in &levels {
            let mut direct = Vec::new();
            for &sup in now.get(level).into_iter().flatten().skip(1) {
                if let Some(model) = rule_of(text, sup) {
                    direct.push((sup, self.model_within(model, args.as_deref())));
                }
            }
            // What the text says of the class itself comes before what it inherits.
            let mut found = direct.clone();
            for (sup, model) in direct {
                let args = self.arguments_of(model);
                for (above, model) in self.rules.get(&sup).cloned().unwrap_or_default() {
                    found.push((above, self.model_within(model, Some(&args))));
                }
            }
            for (sup, model) in found {
                if rule_of(&rules, sup).is_none() {
                    rules.push((sup, model));
                }
            }
        }
        rules
    }

    /// The classes, in types, that the objects change at the publication of a reload, each
    /// with what it becomes: a class of the program becomes the [`Kept`] one when the edit
    /// changed the type arguments of a superclass that it still has, and a [`Kept`] one the
    /// class of the program when the text has its type arguments again.
    fn classes_of_objects(
        &mut self,
        before: &SupertypeEdges,
        now: &SupertypeEdges,
    ) -> HashMap<i64, i64> {
        let mut changes = HashMap::default();
        for (class, old) in std::mem::take(&mut self.previous) {
            let text = self.text_rules(class);
            if old == text {
                continue;
            }
            let above = superclasses_of(class, now);
            // Does an object with the superclasses `arguments` have type arguments that
            // the program does not give to a new one? With another number of them, which
            // is that of the declaration of the superclass, there is nothing to keep.
            let differ = |arguments: &[(i64, i64)]| {
                arguments.iter().any(|&(sup, model)| {
                    let of_object = self.arguments_of(model);
                    match rule_of(&text, sup).filter(|_| above.contains(&sup)) {
                        Some(new) => {
                            new != model && self.arguments_of(new).len() == of_object.len()
                        }
                        // The superclass may come back.
                        None => !of_object.is_empty(),
                    }
                })
            };
            for (i, k) in (KEPT.read().unwrap_or_else(|e| e.into_inner()).iter()).enumerate() {
                if k.class == class && !differ(&k.arguments) {
                    changes.insert(kept_number(class, i), class);
                }
            }
            let arguments: Vec<_> = superclasses_of(class, before)
                .into_iter()
                .filter_map(|sup| Some((sup, rule_of(&old, sup)?)))
                .collect();
            if differ(&arguments) {
                changes.insert(class, kept_class(class, arguments));
            }
        }
        changes
    }

    /// Puts in `types`, which has the type that each object of a class that changed has
    /// now, that of each record with such an object in its fields, or in those of a record
    /// in them. `records` has every record with its metadata: the type it was created with,
    /// or 0. Each record is visited once, after those in its fields, and without
    /// recursion: a list made of records is as deep as it is long.
    fn add_types_of_records(
        &mut self,
        heap: &Heap,
        records: &HashMap<i64, i64>,
        types: &mut HashMap<i64, i64>,
    ) {
        let mut visited = HashSet::default();
        for (&h, &metadata) in records.iter().filter(|(_, metadata)| **metadata != 0) {
            // A record, its type, and whether those in its fields are done.
            let mut pending = vec![(h, metadata - 1, false)];
            while let Some((h, t, ready)) = pending.pop() {
                if !ready && !visited.insert(h) {
                    continue;
                }
                let Type::Record { mut pos, mut named } = self.ty(t).clone() else {
                    continue;
                };
                let values: Vec<i64> = match (heap.record(h), heap.object(h)) {
                    (Some(fields), _) => fields.to_vec(),
                    (None, Some(object)) => object.iter().map(|(bits, _)| bits).collect(),
                    (None, None) => continue,
                };
                let fields = pos.iter_mut().chain(named.iter_mut().map(|(_, t)| t));
                if !ready {
                    pending.push((h, t, true));
                    let inside = fields.zip(values).map(|(t, value)| (value, *t, false));
                    pending.extend(inside.filter(|(value, ..)| records.contains_key(value)));
                    continue;
                }
                let mut changed = false;
                for (t, value) in fields.zip(values) {
                    if let Some(&ty) = types.get(&value) {
                        *t = ty;
                        changed = true;
                    }
                }
                if changed {
                    types.insert(h, self.intern(Type::Record { pos, named }));
                }
            }
        }
    }

    /// The rules of `class` as its own text has them.
    fn text_rules(&self, class: i64) -> Vec<(i64, i64)> {
        match self.retired.get(&class) {
            Some(retired) => retired.rules.clone(),
            None => self.rules.get(&class).cloned().unwrap_or_default(),
        }
    }

    /// `model`, a rule of a class with the type arguments `args`; without them, a rule
    /// as it was written.
    fn model_within(&mut self, model: i64, args: Option<&[i64]>) -> i64 {
        match args {
            Some(args) => self.substitute(model, args, &[]),
            None => model,
        }
    }

    /// The type arguments of the interface type `t`.
    fn arguments_of(&self, t: i64) -> Vec<i64> {
        match self.ty(t) {
            Type::Interface(_, args) => args.clone(),
            _ => Vec::new(),
        }
    }

    /// Replaces the recipe variables with the environment types.
    fn substitute(&mut self, t: i64, class: &[i64], function: &[i64]) -> i64 {
        self.substitute_at(t, class, function, 0)
    }

    /// [`Self::substitute`] under `depth` generic function binders: a
    /// replacement (a closed type, whose bound variables are its own) moves
    /// down as many levels.
    fn substitute_at(&mut self, t: i64, class: &[i64], function: &[i64], depth: usize) -> i64 {
        match self.ty(t).clone() {
            Type::ClassParam(i) => {
                let r = class.get(i).copied().unwrap_or(T_DYNAMIC);
                self.shift_enabled(r, depth)
            }
            Type::FunctionParam(i) => {
                let r = function.get(i).copied().unwrap_or(T_DYNAMIC);
                self.shift_enabled(r, depth)
            }
            Type::Interface(c, args) => {
                if args.is_empty() {
                    return t;
                }
                let a = args
                    .iter()
                    .map(|&x| self.substitute_at(x, class, function, depth))
                    .collect();
                self.interface(c, a)
            }
            Type::Nullable(x) => {
                let y = self.substitute_at(x, class, function, depth);
                self.nullable(y)
            }
            Type::FutureOr(x) => {
                let y = self.substitute_at(x, class, function, depth);
                self.future_or(y)
            }
            Type::Function {
                generics,
                bounds,
                ret,
                pos,
                n_required,
                named,
            } => {
                let bounds = bounds
                    .iter()
                    .map(|&x| self.substitute_at(x, class, function, depth + generics))
                    .collect();
                let ret = self.substitute_at(ret, class, function, depth + generics);
                let pos = pos
                    .iter()
                    .map(|&x| self.substitute_at(x, class, function, depth + generics))
                    .collect();
                let named = named
                    .iter()
                    .map(|(n, x, r)| {
                        (
                            n.clone(),
                            self.substitute_at(*x, class, function, depth + generics),
                            *r,
                        )
                    })
                    .collect();
                let f = self.intern(Type::Function {
                    generics,
                    bounds,
                    ret,
                    pos,
                    n_required,
                    named,
                });
                self.normalize_never_bounds(f, depth)
            }
            Type::Record { pos, named } => {
                let pos = pos
                    .iter()
                    .map(|&x| self.substitute_at(x, class, function, depth))
                    .collect();
                let named = named
                    .iter()
                    .map(|(n, x)| (n.clone(), self.substitute_at(*x, class, function, depth)))
                    .collect();
                self.intern(Type::Record { pos, named })
            }
            Type::Tuple(args) => {
                let a = args
                    .iter()
                    .map(|&x| self.substitute_at(x, class, function, depth))
                    .collect();
                self.intern(Type::Tuple(a))
            }
            _ => t,
        }
    }

    /// NORM of a generic function type whose own variables (at levels
    /// `depth..`) have the bound `Never`: each such variable is `Never`
    /// itself (`<X extends Never>(Object?) => X` is `<X extends
    /// Never>(Object?) => Never`), until no bound becomes `Never` (`<S
    /// extends Never, R extends S>` makes both `Never`).
    fn normalize_never_bounds(&mut self, f: i64, depth: usize) -> i64 {
        let mut f = f;
        let mut done: Vec<usize> = Vec::new();
        loop {
            let Type::Function { bounds, .. } = self.ty(f).clone() else {
                return f;
            };
            let never: Vec<usize> = bounds
                .iter()
                .enumerate()
                .filter(|&(i, &b)| b == T_NEVER && !done.contains(&(depth + i)))
                .map(|(i, _)| depth + i)
                .collect();
            if never.is_empty() {
                return f;
            }
            f = self.replace_never_variables(f, &never);
            done.extend(never);
        }
    }

    /// The generic function type `f` with its variables at `never` replaced
    /// by `Never` (body and bounds).
    fn replace_never_variables(&mut self, f: i64, never: &[usize]) -> i64 {
        let Type::Function {
            generics,
            bounds,
            ret,
            pos,
            n_required,
            named,
        } = self.ty(f).clone()
        else {
            return f;
        };
        let ret = self.replace_enabled(ret, never);
        let pos = pos
            .iter()
            .map(|&x| self.replace_enabled(x, never))
            .collect();
        let named = named
            .iter()
            .map(|(n, x, r)| (n.clone(), self.replace_enabled(*x, never), *r))
            .collect();
        let bounds = bounds
            .iter()
            .map(|&x| self.replace_enabled(x, never))
            .collect();
        self.intern(Type::Function {
            generics,
            bounds,
            ret,
            pos,
            n_required,
            named,
        })
    }

    /// `t` with the bound variables at `levels` replaced by `Never`.
    fn replace_enabled(&mut self, t: i64, levels: &[usize]) -> i64 {
        match self.ty(t).clone() {
            Type::Enabled(i) if levels.contains(&i) => T_NEVER,
            Type::Interface(c, args) if !args.is_empty() => {
                let a = args
                    .iter()
                    .map(|&x| self.replace_enabled(x, levels))
                    .collect();
                self.interface(c, a)
            }
            Type::Nullable(x) => {
                let y = self.replace_enabled(x, levels);
                self.nullable(y)
            }
            Type::FutureOr(x) => {
                let y = self.replace_enabled(x, levels);
                self.future_or(y)
            }
            ty @ (Type::Function { .. } | Type::Record { .. }) => {
                let mapped = ty.with_children(|x| self.replace_enabled(x, levels));
                self.intern(mapped)
            }
            _ => t,
        }
    }

    /// `t` with each bound variable `B<i>` moved to `B<i + by>`.
    fn shift_enabled(&mut self, t: i64, by: usize) -> i64 {
        if by == 0 {
            return t;
        }
        match self.ty(t).clone() {
            Type::Enabled(i) => self.intern(Type::Enabled(i + by)),
            Type::Interface(c, args) if !args.is_empty() => {
                let a = args.iter().map(|&x| self.shift_enabled(x, by)).collect();
                self.interface(c, a)
            }
            Type::Nullable(x) => {
                let y = self.shift_enabled(x, by);
                self.nullable(y)
            }
            Type::FutureOr(x) => {
                let y = self.shift_enabled(x, by);
                self.future_or(y)
            }
            ty @ (Type::Function { .. } | Type::Record { .. }) => {
                let mapped = ty.with_children(|x| self.shift_enabled(x, by));
                self.intern(mapped)
            }
            _ => t,
        }
    }

    /// The arguments of the supertype `target` of `class<args>` (the class itself
    /// or one of its rules).
    fn as_supertype(&mut self, class: i64, args: &[i64], target: i64) -> Option<Vec<i64>> {
        if class == target {
            return Some(args.to_vec());
        }
        let model = self
            .rules
            .get(&class)?
            .iter()
            .find(|(c, _)| *c == target)?
            .1;
        let s = self.substitute(model, args, &[]);
        match self.ty(s) {
            Type::Interface(_, a) => Some(a.clone()),
            _ => None,
        }
    }

    fn sub(&mut self, s: i64, t: i64) -> bool {
        if s == t {
            return true;
        }
        // Inside a generic function type the answer for its bound variables
        // depends on the bounds in scope (`bound_env`): not cached.
        if !self.bound_env.is_empty() {
            return self.sub_without_cache(s, t);
        }
        if let Some(&r) = self.cache_sub.get(&(s, t)) {
            return r;
        }
        let r = self.sub_without_cache(s, t);
        self.cache_sub.insert((s, t), r);
        r
    }

    fn sub_without_cache(&mut self, s: i64, t: i64) -> bool {
        if self.is_top(t) {
            return true;
        }
        let ts = self.ty(s).clone();
        let tt = self.ty(t).clone();
        if matches!(ts, Type::Never) {
            return true;
        }
        if matches!(ts, Type::Dynamic | Type::Void) {
            return false;
        }
        // A bound variable of an enclosing generic function type is a subtype
        // of what its bound is (`Y1 extends Y0`: `Y1 <: Y0`); the other rules
        // (`T?`, `FutureOr<T>` on the right) still apply below.
        if let Type::Enabled(i) = ts {
            if let Some(&b) = self.bound_env.get(i)
                && self.sub(b, t)
            {
                return true;
            }
            if self.e_object(t) {
                return false;
            }
        }
        if self.e_object(t) {
            return match ts {
                Type::Null | Type::Nullable(_) => false,
                Type::FutureOr(x) => self.sub(x, t),
                _ => true,
            };
        }
        if matches!(ts, Type::Null) {
            return match tt {
                Type::Null | Type::Nullable(_) => true,
                Type::FutureOr(y) => self.sub(T_NULL, y),
                _ => false,
            };
        }
        if let Type::Nullable(x) = ts {
            return self.sub(T_NULL, t) && self.sub(x, t);
        }
        if let Type::FutureOr(x) = ts {
            let fx = self.interface(self.rt.future, vec![x]);
            return self.sub(fx, t) && self.sub(x, t);
        }
        if let Type::Nullable(y) = tt {
            return self.sub(s, y);
        }
        if let Type::FutureOr(y) = tt {
            if self.sub(s, y) {
                return true;
            }
            let fy = self.interface(self.rt.future, vec![y]);
            return self.sub(s, fy);
        }
        match (ts, tt) {
            (Type::Interface(c1, a1), Type::Interface(c2, a2)) => {
                let Some(seen) = self.as_supertype(c1, &a1, c2) else {
                    return false;
                };
                let variances = self.variances.get(&c2).cloned();
                seen.iter().zip(a2.iter()).enumerate().all(|(i, (&x, &y))| {
                    match variances.as_ref().and_then(|v| v.get(i)) {
                        Some(2) => self.sub(y, x),
                        Some(3) => self.sub(x, y) && self.sub(y, x),
                        _ => self.sub(x, y),
                    }
                })
            }
            (Type::Function { .. }, Type::Interface(c2, _)) => c2 == self.rt.function,
            (Type::Record { .. }, Type::Interface(c2, _)) => c2 == self.rt.record,
            (
                Type::Function {
                    generics: g1,
                    bounds: b1,
                    ret: r1,
                    pos: p1,
                    n_required: o1,
                    named: n1,
                },
                Type::Function {
                    generics: g2,
                    bounds: b2,
                    ret: r2,
                    pos: p2,
                    n_required: o2,
                    named: n2,
                },
            ) => {
                if g1 != g2 || o1 > o2 || p1.len() < p2.len() {
                    return false;
                }
                // The variables of both types are bound at the same levels,
                // with the bounds of `S` (equal to those of `T`, checked below).
                let level = self.bound_env.len();
                for i in 0..g1 {
                    self.bound_env.push(b1.get(i).copied().unwrap_or(T_DYNAMIC));
                }
                let r = 'body: {
                    // The type parameters must have the same bounds (each a
                    // subtype of the other); an absent one is a top type.
                    for i in 0..g1 {
                        let x = b1.get(i).copied().unwrap_or(T_DYNAMIC);
                        let y = b2.get(i).copied().unwrap_or(T_DYNAMIC);
                        if x != y && !(self.sub(x, y) && self.sub(y, x)) {
                            break 'body false;
                        }
                    }
                    if !self.sub(r1, r2) {
                        break 'body false;
                    }
                    for (i, &q) in p2.iter().enumerate() {
                        if !self.sub(q, p1[i]) {
                            break 'body false;
                        }
                    }
                    for (name, q, req) in &n2 {
                        match n1.iter().find(|(m, _, _)| m == name) {
                            Some((_, p, _)) => {
                                if !self.sub(*q, *p) {
                                    break 'body false;
                                }
                            }
                            None => break 'body false,
                        }
                        let _ = req;
                    }
                    // Every required named parameter of S must be passed by T.
                    n1.iter()
                        .filter(|(_, _, r)| *r)
                        .all(|(m, _, _)| n2.iter().any(|(n, _, r)| n == m && *r))
                };
                self.bound_env.truncate(level);
                r
            }
            (Type::Record { pos: p1, named: n1 }, Type::Record { pos: p2, named: n2 }) => {
                p1.len() == p2.len()
                    && n1.len() == n2.len()
                    && p1.iter().zip(&p2).all(|(&x, &y)| self.sub(x, y))
                    && n1
                        .iter()
                        .zip(&n2)
                        .all(|((a, x), (b, y))| a == b && self.sub(*x, *y))
            }
            (Type::Enabled(i), Type::Enabled(j)) => i == j,
            _ => false,
        }
    }

    /// The text of a type, like the VM's `Type.toString()`.
    fn text(&self, t: i64) -> String {
        self.text_in(t, &mut Vec::new(), 0, false)
    }

    /// The text of a `Type` object as the field of a record: there the VM writes
    /// the type itself, not its `toString`.
    fn type_object_text(&self, t: i64, in_record: bool) -> String {
        if !in_record {
            return self.text(t);
        }
        let inner = match self.ty(t) {
            Type::Nullable(x) => *x,
            _ => t,
        };
        let text = self.text_in(t, &mut Vec::new(), 0, true);
        match self.ty(inner) {
            Type::Function { .. } | Type::Record { .. } => text,
            _ => format!("Type: {text}"),
        }
    }

    /// [`Self::text`] under generic function binders: `names` has the name of
    /// each bound variable by level, `depth` the number of enclosing generic
    /// function types (the VM names the parameters of a nested one
    /// `F1Y0`, `F2Y0`…); `internal`: the text inside a record.
    fn text_in(&self, t: i64, names: &mut Vec<String>, depth: usize, internal: bool) -> String {
        match self.ty(t) {
            Type::Dynamic => "dynamic".to_string(),
            Type::Void => "void".to_string(),
            Type::Never => "Never".to_string(),
            Type::Null => "Null".to_string(),
            Type::Interface(c, args) => {
                let name = self
                    .classes
                    .get(c)
                    .map_or_else(|| format!("Class{c}"), |x| x.0.clone());
                if args.is_empty() {
                    name
                } else {
                    let a: Vec<String> = args
                        .iter()
                        .map(|&x| self.text_in(x, names, depth, internal))
                        .collect();
                    format!("{name}<{}>", a.join(", "))
                }
            }
            Type::Nullable(x) => {
                let text = self.text_in(*x, names, depth, internal);
                // `(() => int)?` is not `() => int?`.
                match self.ty(*x) {
                    Type::Function { .. } => format!("({text})?"),
                    _ => format!("{text}?"),
                }
            }
            Type::FutureOr(x) => format!("FutureOr<{}>", self.text_in(*x, names, depth, internal)),
            Type::Function {
                ret,
                pos,
                n_required,
                named,
                generics,
                bounds,
            } => {
                let level = names.len();
                let inner = if *generics > 0 { depth + 1 } else { depth };
                for i in 0..*generics {
                    names.push(if depth == 0 {
                        format!("Y{i}")
                    } else {
                        format!("F{depth}Y{i}")
                    });
                }
                let depth = inner;
                let mut part_list: Vec<String> = pos[..*n_required]
                    .iter()
                    .map(|&x| self.text_in(x, names, depth, internal))
                    .collect();
                if internal {
                    // `FunctionType::ToCString` lists the implicit closure argument.
                    part_list.insert(0, "dynamic".to_string());
                }
                if pos.len() > *n_required {
                    let o: Vec<String> = pos[*n_required..]
                        .iter()
                        .map(|&x| self.text_in(x, names, depth, internal))
                        .collect();
                    part_list.push(format!("[{}]", o.join(", ")));
                }
                if !named.is_empty() {
                    let n: Vec<String> = named
                        .iter()
                        .map(|(m, x, r)| {
                            format!(
                                "{}{} {m}",
                                if *r { "required " } else { "" },
                                self.text_in(*x, names, depth, internal)
                            )
                        })
                        .collect();
                    part_list.push(format!("{{{}}}", n.join(", ")));
                }
                let g = if *generics > 0 {
                    // Like the VM: `<Y0, Y1 extends num>(Y0) => Y1`.
                    let v: Vec<String> = (0..*generics)
                        .map(|i| {
                            let name = names[level + i].clone();
                            match bounds.get(i) {
                                Some(&b) if !self.is_top(b) => {
                                    format!(
                                        "{name} extends {}",
                                        self.text_in(b, names, depth, internal)
                                    )
                                }
                                _ => name,
                            }
                        })
                        .collect();
                    format!("<{}>", v.join(", "))
                } else {
                    String::new()
                };
                let r = format!(
                    "{g}({}) => {}",
                    part_list.join(", "),
                    self.text_in(*ret, names, depth, internal)
                );
                names.truncate(level);
                r
            }
            Type::Record { .. } => {
                // Records nest without a limit: a list of what is left to write, not a
                // recursion on the stack of the program.
                let (mut text, mut left) = (String::new(), vec![Part::Type(t)]);
                while let Some(part) = left.pop() {
                    match part {
                        Part::Text(part) => text.push_str(part),
                        Part::Type(t) => match self.ty(t) {
                            Type::Record { pos, named } => push_record(&mut left, pos, named),
                            _ => text.push_str(&self.text_in(t, names, depth, internal)),
                        },
                    }
                }
                text
            }
            Type::Enabled(i) => names.get(*i).cloned().unwrap_or_else(|| format!("Y{i}")),
            Type::ClassParam(i) => format!("P{i}"),
            Type::FunctionParam(i) => format!("M{i}"),
            Type::Tuple(a) => {
                let v: Vec<String> = a
                    .iter()
                    .map(|&x| self.text_in(x, names, depth, internal))
                    .collect();
                format!("<{}>", v.join(", "))
            }
        }
    }
}

/// What is left to write of the text of a record type, in [`Universe::text_in`].
enum Part {
    Text(&'static str),
    Type(i64),
}

/// Puts in `left`, whose last part is the next one, `(T, …, {T name, …})`.
fn push_record(left: &mut Vec<Part>, pos: &'static [i64], named: &'static [(String, i64)]) {
    let start = left.len();
    left.push(Part::Text("("));
    for (i, &t) in pos.iter().enumerate() {
        left.extend((i > 0).then_some(Part::Text(", ")));
        left.push(Part::Type(t));
    }
    for (i, (name, t)) in named.iter().enumerate() {
        left.push(Part::Text(match (i, pos.is_empty()) {
            (0, true) => "{",
            (0, false) => ", {",
            _ => ", ",
        }));
        left.extend([Part::Type(*t), Part::Text(" "), Part::Text(name)]);
    }
    left.push(Part::Text(if named.is_empty() { ")" } else { "})" }));
    left[start..].reverse();
}

/// Recipe reader (UTF-16 units of the text). The grammar:
///
/// ```text
/// T := 'D' | 'V' | 'N' | 'U'              dynamic, void, Never, Null
///    | 'C' n [ '<' T (',' T)* '>' ]       class (RTI id) with arguments
///    | 'O' '<' T '>'                      FutureOr
///    | 'P' n | 'M' n | 'B' n              class parameter, function parameter, bound variable
///    | 'F' '<' g [':' T*] ';' T ';' n ';' T* ';' ['='] (name ':' T ['!'])* '>'
///                                         function: generics (and their bounds,
///                                         when one is not a top type), ret,
///                                         required count, positional, named
///                                         ('!' = required; '=' = in the order
///                                         of the declaration)
///    | 'R' '<' T* ';' (name ':' T)* '>'   record
///    | 'L' '<' T* '>'                     tuple of type arguments
///    | T '?'                              nullable
/// ```
/// Lists separated by `,`.
struct Reader<'x> {
    u: &'x [u16],
    i: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<char> {
        self.u
            .get(self.i)
            .map(|&c| char::from_u32(u32::from(c)).unwrap_or('\0'))
    }
    fn take(&mut self) -> char {
        let c = self.peek().expect("truncated type recipe");
        self.i += 1;
        c
    }
    fn wait_for(&mut self, c: char) {
        let d = self.take();
        assert!(d == c, "type recipe: expected {c:?}, got {d:?}");
    }
    fn number(&mut self) -> i64 {
        let mut neg = false;
        if self.peek() == Some('-') {
            self.i += 1;
            neg = true;
        }
        let mut n: i64 = 0;
        while let Some(c) = self.peek().filter(char::is_ascii_digit) {
            n = n * 10 + i64::from(c as u8 - b'0');
            self.i += 1;
        }
        if neg { -n } else { n }
    }
    fn name(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self
            .peek()
            .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
        {
            s.push(c);
            self.i += 1;
        }
        s
    }
    fn list(&mut self, u: &mut Universe, end: char) -> Vec<i64> {
        let mut v = Vec::new();
        if self.peek() == Some(end) {
            return v;
        }
        loop {
            v.push(self.ty(u));
            if self.peek() == Some(',') {
                self.i += 1;
            } else {
                return v;
            }
        }
    }
    fn ty(&mut self, u: &mut Universe) -> i64 {
        let mut t = match self.take() {
            'D' => T_DYNAMIC,
            'V' => T_VOID,
            'N' => T_NEVER,
            'U' => T_NULL,
            'C' => {
                let c = self.number();
                let mut args = Vec::new();
                if self.peek() == Some('<') {
                    self.i += 1;
                    args = self.list(u, '>');
                    self.wait_for('>');
                }
                u.interface(c, args)
            }
            'O' => {
                self.wait_for('<');
                let x = self.ty(u);
                self.wait_for('>');
                u.future_or(x)
            }
            'P' => {
                let n = self.number() as usize;
                u.intern(Type::ClassParam(n))
            }
            'M' => {
                let n = self.number() as usize;
                u.intern(Type::FunctionParam(n))
            }
            'B' => {
                let n = self.number() as usize;
                u.intern(Type::Enabled(n))
            }
            'F' => {
                self.wait_for('<');
                let generics = self.number() as usize;
                // `F<2:B0,num;…`: the bounds, when one is not a top type.
                let bounds = if self.peek() == Some(':') {
                    self.i += 1;
                    self.list(u, ';')
                } else {
                    Vec::new()
                };
                self.wait_for(';');
                let ret = self.ty(u);
                self.wait_for(';');
                let n_required = self.number() as usize;
                self.wait_for(';');
                let pos = self.list(u, ';');
                self.wait_for(';');
                let declared = self.peek() == Some('=');
                if declared {
                    self.i += 1;
                }
                let mut named = Vec::new();
                while self.peek() != Some('>') {
                    let n = self.name();
                    self.wait_for(':');
                    let x = self.ty(u);
                    let req = self.peek() == Some('!');
                    if req {
                        self.i += 1;
                    }
                    named.push((n, x, req));
                    if self.peek() == Some(',') {
                        self.i += 1;
                    }
                }
                self.wait_for('>');
                if !declared {
                    sort_named(&mut named, |e| e.0.as_str());
                }
                u.intern(Type::Function {
                    generics,
                    bounds,
                    ret,
                    pos,
                    n_required,
                    named,
                })
            }
            'R' => {
                self.wait_for('<');
                let pos = self.list(u, ';');
                self.wait_for(';');
                let mut named = Vec::new();
                while self.peek() != Some('>') {
                    let n = self.name();
                    self.wait_for(':');
                    let x = self.ty(u);
                    named.push((n, x));
                    if self.peek() == Some(',') {
                        self.i += 1;
                    }
                }
                self.wait_for('>');
                sort_named(&mut named, |e| e.0.as_str());
                u.intern(Type::Record { pos, named })
            }
            'L' => {
                self.wait_for('<');
                let a = self.list(u, '>');
                self.wait_for('>');
                u.intern(Type::Tuple(a))
            }
            c => panic!("type recipe: unexpected character {c:?}"),
        };
        while self.peek() == Some('?') {
            self.i += 1;
            t = u.nullable(t);
        }
        t
    }
}

// `smi` for all fragments.
use crate::heap::smi;

/// The type of an unboxed value or one in a `Ref` position.
#[allow(dead_code)]
fn value_type(u: &mut Universe, v: crate::heap::Value) -> i64 {
    use crate::heap::Value;
    match v {
        Value::Int(_) => u.interface(u.rt.int, Vec::new()),
        Value::Double(_) => u.interface(u.rt.double, Vec::new()),
        Value::Bool(_) => u.interface(u.rt.bool_, Vec::new()),
        Value::Ref(r) => ref_type(u, r),
    }
}

/// The type of a `Ref` (null, `Smi` or object), dispatched by cid (§2.15). That of a
/// positional record is made here from its fields: a test does not need it
/// ([`value_is`]).
fn ref_type(u: &mut Universe, h: i64) -> i64 {
    let fields = match stored_type(u, h) {
        Ok(t) => return t,
        Err(fields) => fields,
    };
    let of_record = |u: &mut Universe, pos: Vec<i64>| {
        let named = Vec::new();
        u.intern(Type::Record { pos, named })
    };
    let pos: Result<Vec<i64>, _> = fields.iter().map(|&f| stored_type(u, f)).collect();
    if let Ok(pos) = pos {
        return of_record(u, pos);
    }
    from_the_inside(h, &mut HashMap::default(), |record, made, missing| {
        let fields = match stored_type(u, record) {
            Ok(t) => return Some(t),
            Err(fields) => fields,
        };
        let pos = (fields.into_iter())
            .map(|f| match stored_type(u, f) {
                Ok(t) => t,
                Err(_) => known_or_missing(f, made, missing),
            })
            .collect();
        missing.is_empty().then(|| of_record(u, pos))
    })
}

/// The type of a `Ref` by its header, or the fields of a positional record, which does not
/// store its type.
fn stored_type(u: &mut Universe, h: i64) -> Result<i64, Vec<i64>> {
    use crate::layout::cid;
    if h == 0 {
        return Ok(T_NULL);
    }
    if smi::is_smi(h) {
        return Ok(u.interface(u.rt.int, Vec::new()));
    }
    enum Shape {
        Ready(i64),
        Raw(i64),
        Record(Vec<i64>),
    }
    let shape = HEAP.with(|heap| {
        let heap = heap.borrow();
        let c = *heap.header(h);
        let ty = crate::layout::type_word(c.metadata);
        if ty != 0 {
            return Shape::Ready(i64::from(ty) - 1);
        }
        match c.class_id {
            cid::MINT => Shape::Raw(u.rt.int),
            cid::DOUBLE => Shape::Raw(u.rt.double),
            cid::BOOL => Shape::Raw(u.rt.bool_),
            cid::ONE_BYTE_STRING | cid::TWO_BYTE_STRING => Shape::Raw(u.rt.string),
            cid::CLOSURE => Shape::Raw(u.rt.function),
            cid::RECORD => Shape::Record(heap.record(h).map(<[i64]>::to_vec).unwrap_or_default()),
            // The runtime's internal classes (context, cell, accumulator,
            // `RegExp` program) never reach the program as values.
            cid::CONTEXT | cid::CELL | cid::STRING_ACCUMULATOR | cid::REGEXP_PROGRAM => {
                Shape::Raw(u.rt.object)
            }
            // List without a stored type (literal with dynamic `E`, runtime
            // list), typed list, object: the concrete class
            // (`_GrowableList`, `_List`, `_ImmutableList`…), as in the VM —
            // raw `List` is not a subtype of `ListBase`, and the SDK's `addAll`
            // converts to it.
            c => Shape::Raw(u.heap_class(i64::from(c))),
        }
    });
    match shape {
        Shape::Ready(t) => Ok(t),
        Shape::Raw(c) => Ok(u.raw_value(c)),
        Shape::Record(fields) => Err(fields),
    }
}

/// `v is t`. A positional record is tested field by field, as the VM does: only as deep
/// as `t` is, and without making the type of the record. The fields that are records wait
/// in a list, not in a recursion: the type argument of a class can be as deep as the value.
fn value_is(u: &mut Universe, v: i64, t: i64) -> bool {
    // The pairs are remembered only after so many that the same one may come again and
    // again, for each place where the record is.
    const FEW: usize = 64;
    let (mut left, mut count, mut seen) = (Vec::new(), 0, HashSet::default());
    let mut next = Some((v, t));
    while let Some((v, t)) = next {
        let Some(fields) = HEAP.with(|heap| positional_record(&heap.borrow(), v).map(<[i64]>::len))
        else {
            // Only the value of the caller: no other one waits.
            return value_without_fields_is(u, v, t);
        };
        count += 1;
        next = match u.ty(t) {
            _ if u.test_without_value(v, t) == Some(true) => left.pop(),
            _ if count > FEW && !seen.insert((v, t)) => left.pop(),
            Type::Nullable(x) | Type::FutureOr(x) => Some((v, *x)),
            Type::Interface(c, _) if *c == u.rt.record => left.pop(),
            Type::Record { pos, named } if named.is_empty() && pos.len() == fields => {
                for (i, &t) in pos.iter().enumerate() {
                    let (field, waits) = HEAP.with(|heap| {
                        let heap = heap.borrow();
                        let field = positional_record(&heap, v).expect("the record of before")[i];
                        (field, positional_record(&heap, field).is_some())
                    });
                    if waits {
                        left.push((field, t));
                    } else if !value_without_fields_is(u, field, t) {
                        return false;
                    }
                }
                left.pop()
            }
            _ => return false,
        };
    }
    true
}

/// [`value_is`], of a value that is no positional record or stores its type.
fn value_without_fields_is(u: &mut Universe, v: i64, t: i64) -> bool {
    u.test_without_value(v, t).unwrap_or_else(|| {
        let s = ref_type(u, v);
        u.sub(s, t)
    })
}

/// The fields of `v` if it is a positional record that does not store its type.
fn positional_record(heap: &Heap, v: i64) -> Option<&[i64]> {
    heap.record(v).filter(|_| heap.metadata(v) == 0)
}

/// The type `runtimeType` reports for the RTI type `t` of a value: the VM's
/// list classes (`_List`, `_GrowableList`, `_ImmutableList`) are `List<E>`,
/// also as the fields of a record, so `List<int>.filled(3, 1)`,
/// `List<int>.filled(3, 1, growable: true)` and `List<int>.unmodifiable(…)`
/// have the same `Type`, equal to `List<int>`, as in the VM. A [`Kept`] class is the
/// declared one.
pub(crate) fn user_visible_type(t: i64) -> i64 {
    RTI.with(|u| visible_type(&mut u.borrow_mut(), t))
}

fn visible_type(u: &mut Universe, t: i64) -> i64 {
    match u.ty(t).clone() {
        Type::Interface(c, args) if c != declared_class(c) => {
            let declared = u.interface(declared_class(c), args);
            visible_type(u, declared)
        }
        Type::Interface(c, args)
            if u.rt.list != 0
                && c != u.rt.list
                && args.len() == 1
                // Registered under their visible name, `List`, and
                // implementing `List`.
                && u.classes.get(&c).is_some_and(|(name, _)| name == "List")
                && u.rules
                    .get(&c)
                    .is_some_and(|r| r.iter().any(|&(s, _)| s == u.rt.list)) =>
        {
            u.interface(u.rt.list, args)
        }
        Type::Record { .. } => from_the_inside(t, &mut HashMap::default(), |t, made, missing| {
            let record = u.ty(t);
            let visible = record.with_children(|x| match u.ty(x) {
                Type::Record { .. } => known_or_missing(x, made, missing),
                _ => visible_type(u, x),
            });
            missing.is_empty().then(|| u.intern(visible))
        }),
        _ => t,
    }
}

/// The `_List` and `_GrowableList` natives receive the tuple of the constructor's
/// type arguments as the last parameter. Converts `L<E>` into the type of the
/// concrete object (`_List<E>` or `_GrowableList<E>`) that will be stored in the
/// metadata of the heap slot. The concrete class preserves `P0` in the SDK
/// methods declared in those classes, such as `_GrowableList.toList`.
pub(crate) fn tuple_list_type(tuple: i64, concrete_class: Option<i64>) -> Option<i64> {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        let class = concrete_class.unwrap_or(u.rt.list);
        if class == 0 {
            return None;
        }
        // Two ways per set: the tuples of two allocation sites that share a set
        // (the HTTP server's `HashMap` buckets and `jsonEncode`'s key-value list)
        // evicted each other on every request in a direct-mapped memo.
        let set = list_tuple_set(tuple, class);
        if u.memo_list_tuple_enabled {
            for way in set..set + 2 {
                if let Some(&[cached_tuple, cached_class, result]) = u.memo_list_tuple.get(way)
                    && cached_tuple == tuple
                    && cached_class == class
                {
                    return Some(result);
                }
            }
        }
        let args = match u.ty(tuple) {
            Type::Tuple(args) => args.clone(),
            _ => vec![T_DYNAMIC],
        };
        let result = u.intern(Type::Interface(class, args));
        if u.memo_list_tuple_enabled {
            if u.memo_list_tuple.is_empty() {
                u.memo_list_tuple = vec![[0; 3]; LIST_TUPLE_MEMO_N];
            }
            // The newest entry takes way 0; the previous one moves to way 1.
            u.memo_list_tuple[set + 1] = u.memo_list_tuple[set];
            u.memo_list_tuple[set] = [tuple, class, result];
        }
        Some(result)
    })
}

/// Does the reified type `meta` of a list (`Interface(List, [E])`) accept an
/// `int` (`code` 1), `double` (2) or `bool` (3) value? Only reads the universe
/// (without interning): `E` is `dynamic`, `void`, `Object`, the class itself, or
/// a nullable or `FutureOr` of them. Any other `E` (`num`, `Comparable`…)
/// answers false, and the caller goes through the SDK's `[]=`, which checks.
pub(crate) fn list_accepts_scalar(meta: i64, code: i64) -> bool {
    RTI.with(|u| {
        let u = u.borrow();
        let target = match code {
            1 => u.rt.int,
            2 => u.rt.double,
            3 => u.rt.bool_,
            _ => return false,
        };
        let Some(Type::Interface(_, args)) = u.get_value(meta) else {
            return false;
        };
        let mut e = args.first().copied().unwrap_or(T_DYNAMIC);
        loop {
            match u.get_value(e) {
                Some(Type::Dynamic | Type::Void) => return true,
                Some(Type::Nullable(x) | Type::FutureOr(x)) => e = *x,
                Some(Type::Interface(c, a)) => {
                    return a.is_empty() && (*c == target || *c == u.rt.object);
                }
                _ => return false,
            }
        }
    })
}

/// The element shape (N14) of a list with reified type `meta`
/// (`Interface(List, [E])`): compact when `E` is exactly non-nullable `int`,
/// `double` or `bool` — then only that scalar enters through the SDK's
/// `[]=`/`add` (covariance checks the value against the reified
/// `E`), and the 8 bytes of the bits are enough; otherwise the general one. Only reads the
/// universe.
pub(crate) fn type_list_shape(meta: i64) -> crate::lists::Element {
    use crate::lists::Element;
    RTI.with(|u| {
        let u = u.borrow();
        let Some(Type::Interface(_, args)) = u.get_value(meta) else {
            return Element::General;
        };
        let Some(&e) = args.first() else {
            return Element::General;
        };
        match u.get_value(e) {
            Some(Type::Interface(c, a)) if a.is_empty() && *c != 0 => {
                if *c == u.rt.int {
                    Element::Int
                } else if *c == u.rt.double {
                    Element::Double
                } else if *c == u.rt.bool_ {
                    Element::Bool
                } else {
                    Element::General
                }
            }
            _ => Element::General,
        }
    })
}

/// Puts the list `h` in the shape of its reified type (N14,
/// [`type_list_shape`]): called whenever the metadata of a list
/// is stored. The switch is of the storage (`Heap::list_adjust_shape`,
/// `lists.rs`, §2.15), which converts the existing elements in place,
/// without allocating; a list that does not fit the compact shape yet stays general.
/// None of this is observable.
pub(crate) fn adjust_list_shape(heap: &mut Heap, h: i64) {
    if !crate::layout::is_object(h) {
        return;
    }
    if list_shape_already(heap, h) {
        return;
    }
    if !heap.is_list(h) {
        return;
    }
    let meta = heap.metadata(h);
    let shape = if meta == 0 {
        crate::lists::Element::General
    } else {
        type_list_shape_memo(meta - 1)
    };
    if heap.list_shape(h) != shape {
        // The switch can allocate (the boxes of the general shape, §2.16): the list
        // stays rooted meanwhile (the caller has not always rooted it).
        let frame = heap.push_frame_with_slots(1);
        heap.set_root(frame, 0, h);
        heap.list_adjust_shape(h, shape);
        heap.pop_frame(frame);
    }
}

/// Slots of the [`LIST_SHAPE_MEMO`] (power of 2).
const LIST_SHAPE_MEMO_N: usize = 64;

thread_local! {
    /// `type id + 1 → shape code + 1` of [`type_list_shape`], direct-mapped and
    /// without `RefCell`: every list literal stores its type and asks for the
    /// shape (`dartforge_rti_set`). Forgotten with the universe memos.
    static LIST_SHAPE_MEMO: std::cell::UnsafeCell<[[i64; 2]; LIST_SHAPE_MEMO_N]> =
        const { std::cell::UnsafeCell::new([[0, 0]; LIST_SHAPE_MEMO_N]) };
}

/// [`type_list_shape`] through the [`LIST_SHAPE_MEMO`].
#[allow(unsafe_code)]
pub(crate) fn type_list_shape_memo(t: i64) -> crate::lists::Element {
    let slot =
        ((t as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 58) as usize & (LIST_SHAPE_MEMO_N - 1);
    // SAFETY: the memo belongs to this thread and no reference to it outlives the access.
    let e = LIST_SHAPE_MEMO.with(|m| unsafe { (*m.get())[slot] });
    if e[0] == t + 1 {
        return crate::lists::Element::from_code(e[1] - 1)
            .unwrap_or(crate::lists::Element::General);
    }
    let shape = type_list_shape(t);
    // SAFETY: as above.
    LIST_SHAPE_MEMO.with(|m| unsafe { (*m.get())[slot] = [t + 1, shape.code() + 1] });
    shape
}

#[allow(unsafe_code)]
fn list_shape_memo_forget() {
    // SAFETY: as in `type_list_shape_memo`.
    LIST_SHAPE_MEMO.with(|m| unsafe { *m.get() = [[0, 0]; LIST_SHAPE_MEMO_N] });
}

/// The list `h` already has the storage shape its metadata asks for, read from
/// the headers directly (no ARC, no handle validation): the common case of a
/// literal whose storage the compiler already built in the right shape.
#[allow(unsafe_code)]
fn list_shape_already(heap: &mut Heap, h: i64) -> bool {
    use crate::layout::{HANDLE_OFFSET, Header, cid, flags};
    if heap.arc.is_some() || heap.validate_handles {
        return false;
    }
    let b = (h - HANDLE_OFFSET) as *const Header;
    // SAFETY: an object handle the generated code passed: a live block.
    let (class, f, meta) = unsafe { ((*b).class_id, (*b).flags, i64::from((*b).metadata)) };
    let storage_flags = match class {
        cid::GROWABLE_LIST if f & flags::OUT_OF_LINE == 0 => {
            // SAFETY: a `_GrowableList` has two inline fields; field 1 is its storage.
            let data = unsafe { *crate::space::fields_of(b.cast_mut()).add(1) };
            // SAFETY: the storage is a live `_List`.
            unsafe { (*((data - HANDLE_OFFSET) as *const Header)).flags }
        }
        cid::LIST | cid::IMMUTABLE_LIST => f,
        _ => return false,
    };
    let want = if meta == 0 {
        crate::lists::Element::General
    } else {
        type_list_shape_memo(meta - 1)
    };
    if crate::lists::Element::from_flags(storage_flags) == want {
        return true;
    }
    // An empty `_GrowableList` (an empty literal, created general before its type
    // arrives): the shared empty storage of the wanted shape, swapped in directly.
    if class == cid::GROWABLE_LIST && f & flags::OUT_OF_LINE == 0 {
        // SAFETY: as above: field 1 is the storage, word 0 of its body the capacity.
        let data = unsafe { *crate::space::fields_of(b.cast_mut()).add(1) };
        let cap = unsafe { *crate::space::fields_of((data - HANDLE_OFFSET) as *mut Header) };
        let shared = heap.empty_storages[want.code() as usize];
        if cap == 0 && shared != 0 {
            // SAFETY: field 1 is already a reference in the list's map; the shared
            // storage is a root, and the list may be old (remembered below).
            unsafe { *crate::space::fields_of(b.cast_mut()).add(1) = shared };
            heap.objects_remember(b.cast_mut());
            return true;
        }
    }
    false
}

/// The storage of the core list `obj` (the list itself for `_List` and
/// `_ImmutableList`, field 1 of an inline `_GrowableList`) and its flags, read from
/// the headers; `None` for anything else, or under ARC or handle validation.
#[allow(unsafe_code)]
fn list_storage_state(obj: i64) -> Option<(i64, u8)> {
    use crate::layout::{HANDLE_OFFSET, Header, cid, flags};
    if !crate::layout::is_object(obj) {
        return None;
    }
    let b = (obj - HANDLE_OFFSET) as *const Header;
    // SAFETY: an object handle the generated code passed: a live block.
    let (class, f) = unsafe { ((*b).class_id, (*b).flags) };
    let storage = match class {
        cid::GROWABLE_LIST if f & flags::OUT_OF_LINE == 0 => {
            // SAFETY: a `_GrowableList` has two inline fields; field 1 is its storage.
            unsafe { *crate::space::fields_of(b.cast_mut()).add(1) }
        }
        cid::LIST | cid::IMMUTABLE_LIST => obj,
        _ => return None,
    };
    if !crate::layout::is_object(storage) {
        return None;
    }
    if HEAP.with(|h| {
        let h = h.borrow();
        h.arc.is_some() || h.validate_handles
    }) {
        return None;
    }
    // SAFETY: the storage of a live list is a live `_List`.
    let storage_flags = unsafe { (*((storage - HANDLE_OFFSET) as *const Header)).flags };
    Some((storage, storage_flags))
}

/// Stores the reified type `meta` (the metadata, `type + 1`) of the list `h` and
/// puts it in its shape ([`adjust_list_shape`]).
pub(crate) fn set_list_type(h: i64, meta: i64) {
    HEAP.with(|heap| {
        let mut heap = heap.borrow_mut();
        heap.set_metadata(h, meta);
        adjust_list_shape(&mut heap, h);
    });
}

/// `List<String>` in the concrete class of a list the runtime creates (the
/// VM's `Dart_NewListOfTypeFilled`).
pub(crate) fn string_list_type(concrete_class: Option<i64>) -> Option<i64> {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        let class = concrete_class.unwrap_or(u.rt.list);
        if class == 0 || u.rt.string == 0 {
            return None;
        }
        let string = u.rt.string;
        let text = u.interface(string, Vec::new());
        Some(u.intern(Type::Interface(class, vec![text])))
    })
}

/// `_List._sliceInternal` creates another concrete list class, but keeps
/// the receiver's `E` argument. The native receives no separate type tuple.
pub(crate) fn copied_list_type(origin: i64, concrete_class: Option<i64>) -> Option<i64> {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        let class = concrete_class.unwrap_or(u.rt.list);
        if class == 0 {
            return None;
        }
        let origin = ref_type(&mut u, origin);
        let args = match u.ty(origin) {
            Type::Interface(_, args) => args.clone(),
            _ => vec![T_DYNAMIC],
        };
        Some(u.intern(Type::Interface(class, args)))
    })
}

// --- Generated code ABI --------------------------------------------------

/// The program's RTI registrations in a table (`lower/rti.rs`): one line
/// per registration — `C<id> <parameters> <name>` (the class name),
/// `R<id> <recipe>` (a supertype rule), `F<shape> <id>` (the class of
/// a runtime shape) and `V<id> <digits>` (the variance of each parameter,
/// `Universe::variances`), `B<id> <uri> <name>` (the declaration, for
/// `dart:mirrors`), `U<id> <kind> …` (not sendable in a message) and `N<id> <name> …`
/// (the names of the fields) —, read in order. A large table comes compressed,
/// to [`dartforge_rti_init_table_compressed`].
///
/// # Safety
/// `data` points to the words of the module's constant vector, with at least
/// `len` readable bytes (packed in little-endian) of UTF-8 text. The vector
/// lives for the whole process.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_rti_init_table(data: *const i64, len: i64) {
    // SAFETY: guaranteed by the caller (a module constant).
    let bytes: &'static [u8] =
        unsafe { std::slice::from_raw_parts(data.cast::<u8>(), usize::try_from(len).unwrap_or(0)) };
    register_rti_table(bytes);
}

/// [`dartforge_rti_init_table`] of a table in the compressed form of
/// `rti_table`: a separate entry, so the decompressor only enters the modules
/// whose table is large.
///
/// # Safety
/// As [`dartforge_rti_init_table`], with the compressed form in the bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_rti_init_table_compressed(data: *const i64, len: i64) {
    // SAFETY: guaranteed by the caller (a module constant).
    let bytes: &'static [u8] =
        unsafe { std::slice::from_raw_parts(data.cast::<u8>(), usize::try_from(len).unwrap_or(0)) };
    register_rti_table(crate::rti_table::decompressed(bytes));
}

/// Reads the lines of an RTI table (see [`dartforge_rti_init_table`]).
fn register_rti_table(bytes: &[u8]) {
    let text = std::str::from_utf8(bytes).expect("RTI table in UTF-8");
    for line in text.lines() {
        let (ty, rest) = line.split_at(1);
        let (a, b) = rest.split_once(' ').expect("RTI registration");
        let id: i64 = a.parse().expect("RTI id");
        match ty {
            "C" => {
                let (n, name) = b.split_once(' ').unwrap_or((b, ""));
                let n: usize = n.parse().unwrap_or(0);
                RTI.with(|u| {
                    let mut u = u.borrow_mut();
                    // A reload redoes the table: the lines of a class that come after
                    // this one replace those of the previous text. The answers go at
                    // the end (`settle_left_classes`).
                    if u.classes.insert(id, (name.to_string(), n)).is_some() {
                        u.left.remove(&id);
                        u.retired.remove(&id);
                        let rules = u.rules.remove(&id).unwrap_or_default();
                        u.previous.insert(id, rules);
                        u.variances.remove(&id);
                        NOT_SENDABLE.with(|n| n.borrow_mut().remove(&id));
                        FIELD_NAMES.with(|n| n.borrow_mut().remove(&id));
                    }
                    u.forget_memos();
                });
            }
            "R" => {
                let model = units_recipe(b.encode_utf16().collect());
                dartforge_rti_rule(id, model);
            }
            "F" => dartforge_rti_runtime_class(id, b.parse().expect("RTI id")),
            // The variance of each parameter of a class of the `variance`
            // experiment, one digit per parameter (`Universe::variances`).
            "V" => RTI.with(|u| {
                let mut u = u.borrow_mut();
                u.variances
                    .insert(id, b.bytes().map(|d| d.wrapping_sub(b'0')).collect());
                u.cache_sub.clear();
                u.forget_memos();
            }),
            // A class whose instances no message carries (`ports.rs`).
            "U" => register_unsendable_class(id, b),
            // The names of the fields of its objects (`message_path.rs`).
            "N" => FIELD_NAMES.with(|n| {
                n.borrow_mut().insert(id, b.to_string());
            }),
            // The library and the declared name of the class (`dart:mirrors`).
            "B" => {
                let (uri, name) = b.split_once(' ').unwrap_or((b, ""));
                register_class_library(id, uri, name);
            }
            _ => panic!("unknown RTI registration: {line}"),
        }
    }
    // An isolate created after a reload. A publication does it at its end.
    if RTI.with(|u| u.borrow().previous.is_empty())
        && let Some(settle) = KEPT_RULES.get()
    {
        settle();
    }
}

/// Before the publication of a reload registers the types of the new text again.
fn expect_rti_classes() {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        u.left = u.classes.keys().copied().collect();
    });
}

/// After it: the supertypes of the classes that left the program, which live objects
/// may still have, follow those of their superclasses, whose text may have changed
/// (the direct supertypes were `before` and are `now`). A superclass that the last text
/// of the class had and that is still one keeps its type arguments, which the object
/// has had since it was created; the interfaces and the mixins are those of the new
/// text. Nothing depends on the edits in between.
///
/// An object of a class that is still there has the type arguments it was created with
/// too: when the new text gives others to a superclass, its type names a [`Kept`] class.
fn settle_left_classes(before: &SupertypeEdges, now: &SupertypeEdges) {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        let u = &mut *u;
        let mut left = std::mem::take(&mut u.left);
        left.retain(|class| now.contains_key(class));
        for &class in &left {
            let rules = u.rules.get(&class);
            u.retired.entry(class).or_insert_with(|| Retired {
                rules: rules.cloned().unwrap_or_default(),
                superclasses: superclasses_of(class, before),
            });
        }
        let mut settled = HashSet::default();
        for &class in &left {
            // Each one after those above it that left too.
            let mut above: Vec<(usize, i64)> = supertypes_of(class, now)
                .into_iter()
                .filter(|c| left.contains(c) && settled.insert(*c))
                .map(|c| (supertypes_of(c, now).len(), c))
                .collect();
            above.sort_unstable();
            for (_, c) in above {
                u.settle_rules(c, now);
            }
        }
        let changes = u.classes_of_objects(before, now);
        u.settle_kept_classes(now);
        HEAP.with(|heap| keep_created_types(&mut heap.borrow_mut(), u, &changes));
        u.cache_sub.clear();
        u.eval_cache.clear();
        u.forget_memos();
    });
    KEPT_RULES.get_or_init(|| {
        || {
            let now = supertype_edges();
            RTI.with(|u| u.borrow_mut().settle_kept_classes(&now));
        }
    });
}

/// The objects of this isolate whose class is one of `changes`
/// ([`Universe::classes_of_objects`]) take the type with the other class. So does the type
/// of a record with such an object.
fn keep_created_types(heap: &mut Heap, u: &mut Universe, changes: &HashMap<i64, i64>) {
    if changes.is_empty() {
        return;
    }
    let (mut types, mut records) = (HashMap::default(), HashMap::default());
    heap.for_each_live_object(|h, class, metadata| {
        let class = i64::from(class);
        if class == i64::from(crate::layout::cid::RECORD)
            || class >= i64::from(crate::layout::SHAPE_BASE_ID)
        {
            records.insert(h, metadata);
            return;
        }
        let ty = match metadata {
            0 if changes.contains_key(&class) => u.raw_value(class),
            0 => return,
            metadata => metadata - 1,
        };
        if let Type::Interface(c, args) = u.ty(ty)
            && let Some(&class) = changes.get(c)
        {
            let args = args.clone();
            types.insert(h, u.interface(class, args));
        }
    });
    if types.is_empty() {
        return;
    }
    u.add_types_of_records(heap, &records, &mut types);
    // A positional record has no type of its own, nor has an object without type arguments,
    // unless its class is a `Kept` one.
    types.retain(|h, _| records.get(h) != Some(&0));
    for ty in types.values_mut() {
        *ty = match u.ty(*ty) {
            Type::Interface(c, args) if args.is_empty() && *c == declared_class(*c) => 0,
            _ => *ty + 1,
        };
    }
    heap.set_metadata_of(&types);
}

/// Registers a supertype rule: `class` has the supertype `model` (an
/// already read recipe, in `P<i>` of the parameters of `class`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_rule(class: i64, model: i64) {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        let sup = match u.ty(model) {
            Type::Interface(c, _) => *c,
            _ => return,
        };
        let rules = u.rules.entry(class).or_default();
        if !rules.contains(&(sup, model)) {
            rules.push((sup, model));
            // A new rule can change an already stored answer.
            u.cache_sub.clear();
            u.forget_memos();
        }
    });
}

/// The RTI class of one of the runtime shapes (0 int, 1 double, 2 bool,
/// 3 String, 4 List, 5 Map, 6 Set, 7 Function, 8 Record, 9 Future,
/// 10 Object, 11 StringBuffer, 12 RegExp, 13 Match, 14 Type) or, with
/// `shape` ≥ 1000, the RTI class of the heap class id `shape`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_runtime_class(shape: i64, class: i64) {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        u.forget_memos();
        let rt = &mut u.rt;
        match shape {
            0 => rt.int = class,
            1 => rt.double = class,
            2 => rt.bool_ = class,
            3 => rt.string = class,
            4 => rt.list = class,
            5 => rt.map = class,
            6 => rt.set = class,
            7 => rt.function = class,
            8 => rt.record = class,
            9 => rt.future = class,
            10 => rt.object = class,
            11 => rt.string_buffer = class,
            12 => rt.regexp = class,
            13 => rt.matchc = class,
            14 => rt.type_ = class,
            f => {
                u.from_heap.insert(f, class);
            }
        }
    });
}

/// Reads a recipe (a heap `String`; the getter of its global keeps the
/// result).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_recipe(text: i64) -> i64 {
    let units: Vec<u16> = HEAP.with(|h| {
        h.borrow()
            .text(text)
            .map(|t| t.units().collect())
            .unwrap_or_default()
    });
    units_recipe(units)
}

/// The recipe (in UTF-16) read and interned.
fn units_recipe(units: Vec<u16>) -> i64 {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        if let Some(&t) = u.recipes.get(&units) {
            return t;
        }
        let mut l = Reader { u: &units, i: 0 };
        let t = l.ty(&mut u);
        assert!(l.i == units.len(), "type recipe with leftover");
        u.recipes.insert(units, t);
        t
    })
}

/// The recipe `model` in the environment: `P<i>` is the i-th argument of the type of
/// `this` seen as the class `class` (0 = no `this`), `M<i>` the i-th
/// of the tuple `tuple` (0 = none: `dynamic`).
///
/// The receiver is borrowed, including the children of records without metadata.
/// Only reads the heap; interning and memos use native structures, with no collection,
/// Dart allocation, field writes, handle publication or pending exit.
/// The IDs belong to the RTI universe, not managed references.
///
/// # Panics
/// Inconsistent IDs or a receiver without valid lifetime: internal error, no Dart exception.
///
/// ```
/// use dartforge_runtime::abi::dartforge_rti_eval;
/// assert_eq!(dartforge_rti_eval(0, 0, 0, 0), 0); // dynamic stays dynamic.
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_eval(model: i64, this: i64, class: i64, tuple: i64) -> i64 {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        // The type of `this` only enters through its key: the direct-mapped memo
        // answers without building it.
        let this_key = if this == 0 { Some(0) } else { value_key(this) };
        let memo = this_key.map(|c| [c, model, class, tuple]);
        if let Some(r) = memo.and_then(|k| u.memo_eval_read(k)) {
            return r;
        }
        let this_type = if this == 0 { 0 } else { ref_type(&mut u, this) };
        let key = (model, this_type, class, tuple);
        if let Some(&r) = u.eval_cache.get(&key) {
            if let Some(k) = memo {
                u.memo_eval_store(k, r);
            }
            return r;
        }
        let class_args: Vec<i64> = match u.ty(this_type).clone() {
            Type::Interface(c, a) if this != 0 => u.as_supertype(c, &a, class).unwrap_or_default(),
            _ => Vec::new(),
        };
        let function_args: Vec<i64> = if tuple > 0 {
            match u.ty(tuple) {
                Type::Tuple(a) => a.clone(),
                _ => Vec::new(),
            }
        } else {
            Vec::new()
        };
        let r = u.substitute(model, &class_args, &function_args);
        u.eval_cache.insert(key, r);
        if let Some(k) = memo {
            u.memo_eval_store(k, r);
        }
        r
    })
}

/// [`dartforge_rti_eval`] (without tuple) of a use site with an inline
/// cache (`llvm/mod.rs`, N17): `cache` are the two words of the site in the
/// isolate's globals area — the key of `this` ([`value_key`] of
/// an object of the space: the metadata, or `-16 - class`) and the result. The
/// generated code compares the key read from the header of `this` with the
/// first word and only calls here on a miss; here the answer is stored
/// when `this` is an object of the space (other values do not have the key in the
/// header and always come back to the runtime).
///
/// # Safety
/// `cache` points to two writable words of the isolate area.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C" fn dartforge_rti_eval_cache(
    cache: *mut i64,
    model: i64,
    this: i64,
    class: i64,
) -> i64 {
    let r = dartforge_rti_eval(model, this, class, 0);
    if crate::heap::is_object(this)
        && let Some(key) = value_key(this)
        && key != 0
    {
        // SAFETY: the contract above; only the isolate's thread writes the area.
        unsafe {
            *cache = key;
            *cache.add(1) = r;
        }
        if class >= 0 {
            crate::heap::TABLES.with(|c| c.rti_memo_store(key, model, class, r));
        }
    }
    r
}

/// [`dartforge_rti_set`] through the cache of the use site (two words of the
/// isolate's area, `llvm/mod.rs`, `emit_rti_set_cached`): stores the type and,
/// when the object is neither an image static nor a list (whose compact shape
/// the runtime may have to adjust), remembers `(class << 32 | ty, metadata)`
/// so that the next object of the same class with the same requested type gets
/// its metadata from generated code, without the call.
///
/// # Safety
/// `cache` points to two writable words of the area of this isolate.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C" fn dartforge_rti_set_cache(cache: *mut i64, obj: i64, ty: i64) {
    let storage_before = list_storage_state(obj);
    dartforge_rti_set(obj, ty);
    if !crate::layout::is_object(obj) || !(0..i64::from(i32::MAX)).contains(&ty) {
        return;
    }
    let header = (obj - crate::layout::HANDLE_OFFSET) as *const crate::layout::Header;
    // SAFETY: the handle of a live object points to its header.
    let (state, cid, metadata) =
        unsafe { ((*header).state, (*header).class_id, (*header).metadata) };
    if state == crate::layout::state::PERMANENT || cid < 0 {
        return;
    }
    let list = crate::layout::cid::is_list(cid);
    // A list joins the cache of the site only when storing its type left its
    // storage as it was (the shape already right): a literal site builds its
    // storage in the same shape every time (`llvm/ir_lists.rs`), so the next list
    // of the site with the same type needs only the metadata. A shape that
    // changed (an `<int>[]` that takes the shared empty `int` storage) keeps
    // calling. Lists never enter the thread's memo, which other sites share.
    if list && (storage_before.is_none() || storage_before != list_storage_state(obj)) {
        return;
    }
    // SAFETY: the contract above; only the isolate's thread writes the area.
    unsafe {
        *cache = (i64::from(cid) << 32) | ty;
        *cache.add(1) = i64::from(metadata);
    }
    if list {
        return;
    }
    crate::heap::TABLES.with(|c| {
        c.rti_memo_store(
            i64::from(cid),
            ty,
            crate::layout::rti_memo::SET,
            i64::from(metadata),
        );
    });
}

/// Stores the type of a generic object (in the header `metadata`).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_set(obj: i64, ty: i64) {
    if !crate::layout::is_object(obj) {
        return;
    }
    // The lowering of literals reifies `List<E>`, `Map<K,V>` or `Set<E>`, but
    // the objects belong to the SDK's concrete classes. The methods of those
    // classes (and of their mixins) evaluate `P<i>` from the receiver.
    // The class and the metadata in the block header (`layout::Header`), without
    // consulting the heap — as the generated code reads them.
    let header = (obj - crate::layout::HANDLE_OFFSET) as *mut crate::layout::Header;
    // SAFETY: the handle of a live object points to its header.
    #[allow(unsafe_code)]
    let (state, cid) = unsafe { ((*header).state, (*header).class_id) };
    // An image static (`PERMANENT`) is read-only and has no type to
    // store (string literals and the `bool` boxes).
    if state == crate::layout::state::PERMANENT {
        return;
    }
    let concrete_class = Some(i64::from(cid));
    let ty = if let Some(class) = concrete_class {
        RTI.with(|u| {
            let mut u = u.borrow_mut();
            // Only the collection interface of another class changes; the common case
            // (the object's own class: `Future<T>`, `_Map<K, V>`…) leaves
            // without copying the type. Only that case enters the memo, read before.
            let slot = memo_slot(class, ty, 1);
            if let Some(&[mc, mt, r]) = u.memo_set.get(slot)
                && mc == class
                && mt == ty
            {
                return r;
            }
            let (c, args) = match u.ty(ty) {
                Type::Interface(c, args)
                    if *c != class && [u.rt.list, u.rt.map, u.rt.set].contains(c) =>
                {
                    (*c, args.clone())
                }
                _ => return ty,
            };
            let r = if u.as_supertype(class, &args, c).as_deref() == Some(args.as_slice()) {
                u.intern(Type::Interface(class, args))
            } else {
                ty
            };
            if u.memo_set.is_empty() {
                // An empty slot never matches: no requested type is -1.
                u.memo_set = vec![[0, -1, 0]; MEMO_N];
            }
            u.memo_set[slot] = [class, ty, r];
            r
        })
    } else {
        ty
    };
    // The metadata (`id + 1`) is not a reference: no barrier.
    // SAFETY: as above; the header belongs to the object and only this thread writes it.
    #[allow(unsafe_code)]
    unsafe {
        (*header).metadata = u32::try_from(ty + 1).expect("metadata beyond 32 bits");
    }
    // An `<int>[…]` literal (N14): the compact list.
    if crate::layout::cid::is_list(cid) {
        HEAP.with(|h| adjust_list_shape(&mut h.borrow_mut(), obj));
    }
}

/// What a value has to be to go into `list`, for a place whose values all have the type of
/// `recipe`: -1 when the list takes each of them, otherwise the element type, which
/// [`dartforge_rti_e`] tests. Its metadata is the reified type of its concrete class
/// (`_GrowableList<E>`, stored by [`dartforge_rti_set`]), or 0 for the raw list, whose
/// element type is `dynamic`; types are interned, so equal ids are equal types.
///
/// Generated code asks it in `@df.list_takes`, which answers from `cache` while the lists
/// have the same metadata: the metadata plus one (an empty cache has 0), and the answer.
/// `read` keeps the type of `recipe` plus one, which is read only the first time. Only
/// reads the heap.
///
/// # Safety
/// `list` is a live `_List` or `_GrowableList`, `cache` and `read` point to two writable
/// words each of the area of this isolate, and `recipe` to `len` bytes of UTF-8.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C" fn dartforge_list_takes(
    cache: *mut i64,
    read: *mut i64,
    list: i64,
    recipe: *const u8,
    len: i64,
) -> i64 {
    let header = (list - crate::layout::HANDLE_OFFSET) as *const crate::layout::Header;
    // SAFETY: the contract above; only the isolate's thread writes the area.
    unsafe {
        let metadata = i64::from((*header).metadata);
        let s = match *read {
            0 => {
                let text = std::slice::from_raw_parts(recipe, len as usize);
                let text = std::str::from_utf8(text).expect("a type recipe is UTF-8");
                let s = units_recipe(text.encode_utf16().collect());
                *read = s + 1;
                s
            }
            s => s - 1,
        };
        let answer = element_to_test(metadata, s);
        *cache = metadata + 1;
        *cache.add(1) = answer;
        answer
    }
}

/// The answer of [`dartforge_list_takes`] for a list with `metadata` and values of type `s`.
fn element_to_test(metadata: i64, s: i64) -> i64 {
    if metadata == 0 {
        return -1;
    }
    RTI.with(|u| {
        let u = u.borrow();
        match u.get_value(metadata - 1) {
            Some(Type::Interface(_, args)) if args.len() == 1 => {
                if args[0] == s || u.is_top(args[0]) {
                    -1
                } else {
                    args[0]
                }
            }
            // Not the type of a list: no value passes, and the `[]=` of the list answers.
            _ => T_NEVER,
        }
    })
}

/// Stores the structural type of a record with named fields. The object's
/// fields were already filled in canonical order (positionals, then sorted
/// names); the types come from the actual values, as `Record.runtimeType` requires.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_named_record(obj: i64, npos: i64, names: i64) {
    let npos = usize::try_from(npos).expect("invalid number of positional fields");
    let names = HEAP.with(|h| {
        h.borrow()
            .text(names)
            .map(|t| t.to_dart_string())
            .unwrap_or_default()
    });
    let fields = HEAP.with(|h| {
        let h = h.borrow();
        h.object(obj).expect("named record expected").to_vec()
    });
    let names: Vec<&str> = names.split(',').collect();
    assert_eq!(
        fields.len(),
        npos + names.len(),
        "shape of the named record"
    );
    let ty = RTI.with(|u| {
        let mut u = u.borrow_mut();
        let mut fields: Vec<i64> = fields
            .into_iter()
            .map(|(bits, is_ref)| {
                assert!(is_ref, "record field without reference");
                ref_type(&mut u, bits)
            })
            .collect();
        let named = names
            .into_iter()
            .zip(fields.drain(npos..))
            .map(|(n, t)| (n.to_string(), t))
            .collect();
        u.intern(Type::Record { pos: fields, named })
    });
    dartforge_rti_set(obj, ty);
}

/// Text with type arguments for the default `toString` of a value
/// (`Instance of 'Caixa<int>'`, like the VM), or `None` when the value's type
/// has no arguments — then the caller uses the registered class name.
pub(crate) fn text_with_arguments(v: i64) -> Option<String> {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        let t = ref_type(&mut u, v);
        let has_args = matches!(u.ty(t), Type::Interface(_, args) if !args.is_empty());
        has_args.then(|| u.text(t))
    })
}

/// The text of the runtime type of a `Ref` value (`runtimeType.toString()`).
pub(crate) fn type_text_of_value(v: i64) -> String {
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        let t = ref_type(&mut u, v);
        u.text(t)
    })
}

/// The type of a `Ref` value.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_of_value(v: i64) -> i64 {
    RTI.with(|u| ref_type(&mut u.borrow_mut(), v))
}

/// `v is T`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_e(v: i64, t: i64) -> u8 {
    let key = value_key(v);
    if let Some(r) = key.and_then(|c| fast_memo_read(c, t)) {
        return r;
    }
    RTI.with(|u| {
        let mut u = u.borrow_mut();
        let r = if let Some(r) = u.test_without_value(v, t) {
            r
        } else if let Some(r) = key.and_then(|c| u.memo_and_read(c, t)) {
            r
        } else {
            let r = value_is(&mut u, v, t);
            if debug() {
                let s = ref_type(&mut u, v);
                eprintln!("[depurar] {} is {} = {r}", u.text(s), u.text(t));
            }
            if let Some(c) = key {
                u.memo_and_store(c, t, r);
            }
            r
        };
        if let Some(c) = key {
            fast_memo_store(c, t, r);
        }
        u8::from(r)
    })
}

/// `v is T` from the cache of a use site (`emit_native`, `emit_rti_test_cached`):
/// answers like [`dartforge_rti_e`] and, for `null`, a `Smi` or an object of the
/// space with a value key, stores the key and `T << 1 | answer` in the two words
/// of `cache` — the pair that the runtime memo of `is` uses too. The site
/// computes the same key inline for those three kinds of value.
///
/// # Safety
/// `cache` points to two words of the isolate's area (only its thread writes them).
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C" fn dartforge_rti_e_cache(cache: *mut i64, v: i64, t: i64) -> u8 {
    let r = dartforge_rti_e(v, t);
    if (v == 0 || smi::is_smi(v) || crate::heap::is_object(v))
        && (0..1 << 62).contains(&t)
        && let Some(key) = value_key(v)
        && key != 0
    {
        // SAFETY: the contract above.
        unsafe {
            *cache = key;
            *cache.add(1) = (t << 1) | i64::from(r);
        }
        crate::heap::TABLES
            .with(|c| c.rti_memo_store(key, t, crate::layout::rti_memo::IS, i64::from(r)));
    }
    r
}

/// `S <: T`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_subtype(s: i64, t: i64) -> u8 {
    RTI.with(|u| u8::from(u.borrow_mut().sub(s, t)))
}

/// A type argument `s` of a dynamic call against the bound `t` of the type
/// parameter `name` (a `String`): pending `TypeError` when `s` is not a subtype
/// of `t` (the VM message: "type 'S' is not a subtype of type 'T' of 'U'").
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_bound(s: i64, t: i64, name: i64) {
    let failure = RTI.with(|u| {
        let mut u = u.borrow_mut();
        (!u.sub(s, t)).then(|| (u.text(s), u.text(t)))
    });
    if let Some((s, t)) = failure {
        let name = HEAP.with(|h| {
            h.borrow()
                .text(name)
                .map(|t| t.to_dart_string())
                .unwrap_or_default()
        });
        let msg = format!("type '{s}' is not a subtype of type '{t}' of '{name}'");
        let m = HEAP.with(|h| h.borrow_mut().allocate_str(&msg));
        let e = with_roots(&[m], || dartforge_type_error_with_message(m));
        with_roots(&[e], || dartforge_exception_throw(e, 3));
    }
}

impl Universe {
    /// `t` with the variables of the outermost generic function type
    /// replaced: `B<i>` by `args[i]` for the first `args.len()` levels, and the
    /// deeper levels shifted down (they bind the nested generic function types).
    /// `t` is under `depth` of those nested binders: an argument (a closed
    /// type, whose bound variables are its own) moves down as many levels.
    fn instantiate_bound_variables(&mut self, t: i64, args: &[i64], depth: usize) -> i64 {
        let n = args.len();
        match self.ty(t).clone() {
            Type::Enabled(i) if i < n => self.shift_enabled(args[i], depth),
            Type::Enabled(i) => self.intern(Type::Enabled(i - n)),
            Type::Interface(c, a) if !a.is_empty() => {
                let a = a
                    .iter()
                    .map(|&x| self.instantiate_bound_variables(x, args, depth))
                    .collect();
                self.interface(c, a)
            }
            Type::Nullable(x) => {
                let y = self.instantiate_bound_variables(x, args, depth);
                self.nullable(y)
            }
            Type::FutureOr(x) => {
                let y = self.instantiate_bound_variables(x, args, depth);
                self.future_or(y)
            }
            ty @ (Type::Function { .. } | Type::Record { .. }) => {
                let nested = match &ty {
                    Type::Function { generics, .. } => *generics,
                    _ => 0,
                };
                let mapped =
                    ty.with_children(|x| self.instantiate_bound_variables(x, args, depth + nested));
                let mapped = self.intern(mapped);
                self.normalize_never_bounds(mapped, depth)
            }
            _ => t,
        }
    }
}

/// The type of `f<T…>`, with `closure` the generic function value and `tuple`
/// the type arguments: that of the value with the arguments in the place of its
/// type parameters, which may accept more than the static type `ty` (a
/// covariant parameter is `Object?`); `ty` when the value has no such type.
///
/// Each argument is checked against the bound of its type parameter, as the VM's
/// eager instantiation check (a `C<Object>` holding a `C<int>` whose
/// `foo<S extends T>` is instantiated with `String`). Pending `TypeError` on a
/// failure.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_instantiated_type(closure: i64, tuple: i64, ty: i64) -> i64 {
    let mut instantiated = ty;
    let failure = RTI.with(|u| {
        let mut u = u.borrow_mut();
        let f = ref_type(&mut u, closure);
        let mut function = u.ty(f).clone();
        let Type::Function {
            generics, bounds, ..
        } = &mut function
        else {
            return None;
        };
        let Some(Type::Tuple(args)) = u.get_value(tuple).cloned() else {
            return None;
        };
        if args.len() != *generics {
            return None;
        }
        *generics = 0;
        let bounds = std::mem::take(bounds);
        for (i, &b) in bounds.iter().enumerate() {
            if u.is_top(b) {
                continue;
            }
            let bound = u.instantiate_bound_variables(b, &args, 0);
            if !u.sub(args[i], bound) {
                return Some((u.text(args[i]), u.text(bound), i));
            }
        }
        let function = function.with_children(|x| u.instantiate_bound_variables(x, &args, 0));
        instantiated = u.intern(function);
        None
    });
    if let Some((s, t, i)) = failure {
        let msg = format!("type '{s}' is not a subtype of type '{t}' of 'Y{i}'");
        let m = HEAP.with(|h| h.borrow_mut().allocate_str(&msg));
        let e = with_roots(&[m], || dartforge_type_error_with_message(m));
        with_roots(&[e], || dartforge_exception_throw(e, 3));
    }
    instantiated
}

/// `v as T`: pending `TypeError` if `v` is not a `T` (the VM message:
/// "type 'S' is not a subtype of type 'T' in type cast").
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_as(v: i64, t: i64) {
    dartforge_rti_as_with_context(v, t, 0, 0);
}

/// [`dartforge_rti_as`] with the check context, which changes the end of the
/// VM message: 0 the `as` (" in type cast"), 1 the implicit assignment of
/// a `dynamic` (no suffix), 2 the parameter `name` (a `String`) on entry
/// to a dynamic or covariant call (" of 'name'").
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_as_with_context(v: i64, t: i64, context: i64, name: i64) {
    let failed = RTI.with(|u| {
        let mut u = u.borrow_mut();
        if u.test_without_value(v, t) == Some(true) {
            return false;
        }
        let key = value_key(v);
        if key.and_then(|c| u.memo_and_read(c, t)) == Some(true) {
            return false;
        }
        let r = value_is(&mut u, v, t);
        if let Some(c) = key {
            u.memo_and_store(c, t, r);
        }
        !r
    });
    if failed {
        throw_rti_cast_error(v, t, context, name);
    }
}

#[cold]
#[inline(never)]
fn throw_rti_cast_error(value: i64, ty: i64, context: i64, name: i64) {
    let expected = RTI.with(|u| u.borrow().text(ty));
    let parameter;
    let context = match context {
        0 => CastContext::Explicit,
        1 => CastContext::Implicit,
        _ => {
            parameter = HEAP.with(|h| {
                h.borrow()
                    .text(name)
                    .map(|t| t.to_dart_string())
                    .unwrap_or_default()
            });
            CastContext::Parameter(&parameter)
        }
    };
    throw_type_error(value, &expected, context);
}

enum CastContext<'a> {
    Explicit,
    Implicit,
    Parameter(&'a str),
}

/// Only a failed check runs Dart. Keep the input and temporaries owned until
/// the pending exception takes over, including across the SDK helper call.
#[cold]
#[inline(never)]
fn throw_type_error(value: i64, expected: &str, context: CastContext<'_>) {
    in_native_scope_if_arc(|| {
        let actual = type_text_of_value(value);
        let mut text = format!("type '{actual}' is not a subtype of type '{expected}'");
        match context {
            CastContext::Explicit => text.push_str(" in type cast"),
            CastContext::Implicit => {}
            CastContext::Parameter(name) => text.push_str(&format!(" of '{name}'")),
        }
        let (frame, message) = HEAP.with(|h| {
            let mut h = h.borrow_mut();
            let frame = h.push_owning_frame(3);
            h.set_root(frame, 0, value);
            let message = h.allocate_str(&text);
            h.set_root(frame, 1, message);
            (frame, message)
        });
        let error = dartforge_type_error_with_message(message);
        if dartforge_exception_pending() == 0 {
            HEAP.with(|h| h.borrow_mut().set_root(frame, 2, error));
            dartforge_exception_throw(error, 3);
        }
        HEAP.with(|h| h.borrow_mut().pop_frame(frame));
    });
}

/// `_checkFutureValue(future, value)` of `async_patch.dart`: the value a
/// user-defined `Future<T>` passes to the continuation of an `await` must be
/// a `T`, as with the VM's callback instantiated with `T`
/// (`_awaitUserDefinedFuture`); otherwise a pending `TypeError` ("type 'int' is
/// not a subtype of type 'String' of 'value'").
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_check_future_value(future: i64, value: i64) {
    let t = RTI.with(|u| {
        let mut u = u.borrow_mut();
        let s = ref_type(&mut u, future);
        let Type::Interface(class, args) = u.ty(s).clone() else {
            return None;
        };
        let target = u.rt.future;
        u.as_supertype(class, &args, target)?.first().copied()
    });
    let Some(t) = t else { return };
    let name = HEAP.with(|h| h.borrow_mut().allocate_str("value"));
    with_roots(&[name], || dartforge_rti_as_with_context(value, t, 2, name));
}

/// `_setContinuationType(callback, future)` of `async_patch.dart`: the continuation of an
/// `await` of a user-defined `Future<T>` is a `dynamic Function(T)`, as the VM's callback
/// instantiated with `T` (`_awaitUserDefinedFuture`). Its code takes any value and checks it
/// with [`dartforge_native_DartForge_check_future_value`].
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_native_DartForge_set_continuation_type(callback: i64, future: i64) {
    let (model, class) = RTI.with(|u| {
        let mut u = u.borrow_mut();
        let value = u.intern(Type::ClassParam(0));
        let model = u.intern(Type::Function {
            generics: 0,
            bounds: Vec::new(),
            ret: T_DYNAMIC,
            pos: vec![value],
            n_required: 1,
            named: Vec::new(),
        });
        (model, u.rt.future)
    });
    dartforge_rti_set(callback, dartforge_rti_eval(model, future, class, 0));
}

/// Heap class id of the `Type` object (the VM's `_Type`): an object with the
/// type id in field 0, canonical per type (`identical(A, A)`, map
/// key). The compiler registers the class with its `toString`.
const TYPE_CLASS: i64 = crate::layout::TYPE_CLASS;

thread_local! {
    static TYPE_OBJECTS: RefCell<HashMap<i64, i64>> = RefCell::new(HashMap::default());
}

/// The canonical `Type` object of type `t` (permanent root, like enum
/// values).
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_object_type(t: i64) -> i64 {
    if let Some(h) = TYPE_OBJECTS.with(|m| m.borrow().get(&t).copied()) {
        return h;
    }
    let h = HEAP.with(|heap| {
        let mut heap = heap.borrow_mut();
        let h = heap.new_object(TYPE_CLASS, &[(t, false)]);
        // Permanent root in an id that the program globals (non-negative)
        // and the event loop (small negatives) do not use. The sabotage
        // `unrooted_type` (D12, docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md
        // §7.3) removes the registration: the cache then keeps a handle that
        // collection frees.
        if !crate::heap::sabotage("unrooted_type") {
            heap.set_global_root(-(1_i64 << 40) - t, h);
        }
        h
    });
    TYPE_OBJECTS.with(|m| m.borrow_mut().insert(t, h));
    h
}

/// [`dartforge_rti_object_type`] under ARC: the canonical `Type` object with a
/// code owner, independent of the cache's permanent root. May allocate
/// on the first lookup; does not throw nor run Dart.
///
/// ```
/// use dartforge_runtime::abi::*;
/// let a = dartforge_arc_rti_object_type_owned_v1(7);
/// let b = dartforge_arc_rti_object_type_owned_v1(7);
/// assert_eq!(a, b);
/// assert_eq!(dartforge_arc_observe_heap_v1(a), 3);
/// dartforge_arc_release(a);
/// dartforge_arc_release(b);
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_arc_rti_object_type_owned_v1(t: i64) -> i64 {
    let h = dartforge_rti_object_type(t);
    HEAP.with(|heap| heap.borrow_mut().retain_code_owner(h));
    h
}

/// The type id of the `Type` object `h`, with the named parameters of a function
/// type in alphabetical order; `None` for any other object.
fn type_of_type_object(h: i64) -> Option<i64> {
    let t = HEAP.with(|heap| {
        let heap = heap.borrow();
        heap.object(h)
            .filter(|o| o.class_id == TYPE_CLASS)
            .and_then(|o| o.first())
            .map(|f| f.0)
    })?;
    Some(RTI.with(|u| u.borrow_mut().with_sorted_names(t)))
}

/// `Type.==` of the `Type` object `a` and any `b`: each type has one object, but two
/// function types that differ only in the order of the named parameters, which are
/// the same type, have one each.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_type_equal(a: i64, b: i64) -> u8 {
    u8::from(a == b || type_of_type_object(b).is_some_and(|t| type_of_type_object(a) == Some(t)))
}

/// `Type.hashCode` of the `Type` object `a`: equal types have equal hashes.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_type_hash(a: i64) -> i64 {
    let t = type_of_type_object(a).unwrap_or(0) as u64;
    ((t + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 34) as i64
}

/// The text of a type (`Type.toString()`), as a heap `String`.
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_rti_string(t: i64) -> i64 {
    let s = RTI.with(|u| u.borrow().text(t));
    HEAP.with(|h| h.borrow_mut().allocate_str(&s))
}

/// The text of a type under ARC, with a code owner of the result.
///
/// `t` is an RTI universe ID, not a heap reference. The caller transfers
/// the owner or calls release exactly once. Does not run Dart nor leave a
/// pending exception.
///
/// ```
/// use dartforge_runtime::abi::*;
/// let text = dartforge_arc_rti_string_owned_v1(0);
/// assert_eq!(dartforge_arc_observe_heap_v1(text), 3);
/// dartforge_arc_release(text);
/// dartforge_arc_collect();
/// assert_eq!(dartforge_arc_observe_heap_v1(text), 0);
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn dartforge_arc_rti_string_owned_v1(t: i64) -> i64 {
    let s = RTI.with(|u| u.borrow().text(t));
    HEAP.with(|h| {
        let mut heap = h.borrow_mut();
        let text = heap.allocate_str(&s);
        heap.retain_code_owner(text);
        text
    })
}

/// `TypeError` with the message. In the source SDK, the exception must be the real
/// `_TypeError` class for `e is TypeError` and `toString` dispatch.
fn dartforge_type_error_with_message(message: i64) -> i64 {
    if let Some(f) = helper("_dartforgeTypeError") {
        // SAFETY: the helper registered by `dart:core` receives a String and
        // returns the concrete `_TypeError` instance.
        let g = {
            let dart_target: usize = f;
            move |a0: i64| -> i64 { dart_r1(dart_target, a0) }
        };
        return with_roots(&[message], || g(message));
    }
    allocate_error_with_trace(1011, vec![(message, true)])
}

#[cfg(test)]
mod cast_error_tests {
    use super::*;

    fn check_error(expected: &str) {
        assert_ne!(dartforge_exception_pending(), 0);
        let error = dartforge_exception_peek_ref();
        HEAP.with(|h| {
            let mut heap = h.borrow_mut();
            heap.collect();
            let fields = heap.object(error).unwrap();
            assert_eq!(fields.class_id, 1011);
            let (message, is_ref) = fields.get(0).unwrap();
            assert!(is_ref);
            assert_eq!(heap.text(message).unwrap().to_dart_string(), expected);
        });
        dartforge_exception_clear();
        HEAP.with(|h| {
            let mut heap = h.borrow_mut();
            heap.collect();
            assert!(!heap.is_live_object(error));
        });
    }

    #[test]
    fn conversions_share_cast_messages_under_collection() {
        for arc in [false, true] {
            std::thread::spawn(move || {
                HEAP.with(|h| h.replace(Heap::new(true)));
                if arc {
                    HEAP.with(|h| h.borrow_mut().enable_arc());
                }
                register_rti_table(
                    b"F0 32001\nF3 32002\nC32001 0 int\nC32002 0 String\nC32003 1 Box\n",
                );
                let int = units_recipe("C32001".encode_utf16().collect());
                let n = dartforge_box_int(7);
                let allocations = HEAP.with(|h| h.borrow().stats().allocations);
                assert_eq!(dartforge_unbox_int(n), 7);
                assert_eq!(dartforge_exception_pending(), 0);
                assert_eq!(HEAP.with(|h| h.borrow().stats().allocations), allocations);

                assert_eq!(dartforge_unbox_bool(0), 0);
                check_error("type 'Null' is not a subtype of type 'bool'");
                assert_eq!(dartforge_unbox_double(n), 0.0);
                check_error("type 'int' is not a subtype of type 'double'");
                assert_eq!(dartforge_unbox_int(allocate_str("x")), 0);
                check_error("type 'String' is not a subtype of type 'int'");
                let value = HEAP.with(|h| h.borrow_mut().new_object(32003, &[]));
                dartforge_rti_set(
                    value,
                    units_recipe("C32003<C32001>".encode_utf16().collect()),
                );
                assert_eq!(dartforge_unbox_bool(value), 0);
                check_error("type 'Box<int>' is not a subtype of type 'bool'");
                dartforge_rti_as_with_context(0, int, 1, 0);
                check_error("type 'Null' is not a subtype of type 'int'");
                dartforge_rti_as(0, int);
                check_error("type 'Null' is not a subtype of type 'int' in type cast");
                dartforge_rti_as_with_context(0, int, 2, allocate_str("item"));
                check_error("type 'Null' is not a subtype of type 'int' of 'item'");
                let error = dartforge_type_error_new();
                with_roots(&[error], || dartforge_exception_throw(error, 3));
                check_error("Instance of 'TypeError'");
                let error = dartforge_null_check_error_new();
                with_roots(&[error], || dartforge_exception_throw(error, 3));
                check_error("Null check operator used on a null value");
                dartforge_dyn_op(OP_ADD, allocate_str("x"), n);
                check_error("type 'int' is not a subtype of type 'String' of 'other'");
                for get in [dartforge_iteravel_get_ref, dartforge_iteravel_get_bits] {
                    assert_eq!(get(n, 0), 0);
                    check_error("type 'int' is not a subtype of type 'Iterable<dynamic>'");
                }
            })
            .join()
            .unwrap();
        }
    }
}

#[cfg(test)]
mod tests_list_tuple_types {
    use super::*;

    #[test]
    fn collisions_and_disabled_memo_preserve_concrete_types_and_arguments() {
        std::thread::spawn(|| {
            let tuple = RTI.with(|u| u.borrow_mut().intern(Type::Tuple(vec![T_DYNAMIC])));
            let class = i64::from(crate::layout::cid::LIST);
            let set = list_tuple_set(tuple, class);
            let colliding_class = (10_000..20_000)
                .find(|&other| list_tuple_set(tuple, other) == set)
                .unwrap();
            let initial = tuple_list_type(tuple, Some(class)).unwrap();
            let collision = tuple_list_type(tuple, Some(colliding_class)).unwrap();
            assert_ne!(initial, collision);
            assert_eq!(tuple_list_type(tuple, Some(class)), Some(initial));
            RTI.with(|u| {
                let mut u = u.borrow_mut();
                assert_eq!(u.ty(initial), &Type::Interface(class, vec![T_DYNAMIC]));
                assert_eq!(
                    u.ty(collision),
                    &Type::Interface(colliding_class, vec![T_DYNAMIC])
                );
                u.memo_list_tuple_enabled = false;
            });
            assert_eq!(tuple_list_type(tuple, Some(class)), Some(initial));
            assert_eq!(
                tuple_list_type(tuple, Some(colliding_class)),
                Some(collision)
            );
            let void_tuple = RTI.with(|u| u.borrow_mut().intern(Type::Tuple(vec![T_VOID])));
            let different_argument = tuple_list_type(void_tuple, Some(class)).unwrap();
            assert_ne!(initial, different_argument);
            RTI.with(|u| {
                assert_eq!(
                    u.borrow().ty(different_argument),
                    &Type::Interface(class, vec![T_VOID])
                )
            });
        })
        .join()
        .unwrap();
    }

    #[test]
    fn canonical_list_metadata_survives_collection_and_rule_refresh() {
        std::thread::spawn(|| {
            let class = i64::from(crate::layout::cid::LIST);
            let expected = tuple_list_type(T_DYNAMIC, Some(class)).unwrap();
            let list = HEAP.with(|heap| {
                let mut heap = heap.borrow_mut();
                let list =
                    heap.new_list(crate::layout::cid::LIST, 2, crate::lists::Element::General);
                heap.set_global_root(-500_000, list);
                list
            });
            set_list_type(list, expected + 1);
            HEAP.with(|heap| heap.borrow_mut().collect());
            RTI.with(|u| u.borrow_mut().forget_memos());
            assert_eq!(tuple_list_type(T_DYNAMIC, Some(class)), Some(expected));
            HEAP.with(|heap| {
                let mut heap = heap.borrow_mut();
                assert_eq!(heap.metadata(list), expected + 1);
                assert_eq!(heap.list_len(list), 2);
                heap.set_global_root(-500_000, 0);
                heap.collect();
            });
        })
        .join()
        .unwrap();
    }

    /// The publication of a reload looks for the objects of a class that changed among all the
    /// objects, and a string that went in a message has a mark where the others have a type.
    #[test]
    fn a_text_of_a_message_has_no_type_that_a_reload_changes() {
        std::thread::spawn(|| {
            let (text, list) = HEAP.with(|heap| {
                let mut heap = heap.borrow_mut();
                let text = heap.allocate_str("sent");
                heap.set_global_root(-500_000, text);
                let list =
                    heap.new_list(crate::layout::cid::LIST, 2, crate::lists::Element::General);
                heap.set_global_root(-500_001, list);
                assert_ne!(heap.share_text(text), 0);
                (text, list)
            });
            let (before, after) = (70_001, 70_002);
            let (old, new) = RTI.with(|u| {
                let mut u = u.borrow_mut();
                (
                    u.interface(before, vec![T_NULL]),
                    u.interface(after, vec![T_NULL]),
                )
            });
            HEAP.with(|heap| {
                let mut heap = heap.borrow_mut();
                heap.set_metadata(list, old + 1);
                let mark = heap.text_mark(text);
                let changes = [(before, after)].into_iter().collect();
                RTI.with(|u| keep_created_types(&mut heap, &mut u.borrow_mut(), &changes));
                assert_eq!(heap.metadata(list), new + 1);
                assert_eq!(heap.text_mark(text), mark);
                heap.set_global_root(-500_000, 0);
                heap.set_global_root(-500_001, 0);
            });
        })
        .join()
        .unwrap();
    }
}

#[cfg(test)]
mod tests_nested_records {
    use super::*;

    /// A chain of records longer than the stack could follow, and records that have the
    /// one inside twice, 200 levels deep.
    #[test]
    fn the_type_of_a_record_does_not_depend_on_how_deep_it_is() {
        std::thread::spawn(|| {
            let (chain, shared) = HEAP.with(|heap| {
                let mut heap = heap.borrow_mut();
                let shared = (0..200).fold(0, |r, _| heap.new_record(&[r, r]));
                heap.set_global_root(-500_000, shared);
                let one = smi::of(1).unwrap();
                let chain = (0..200_000).fold(0, |l, _| heap.new_record(&[one, l]));
                (chain, shared)
            });
            let types = RTI.with(|u| {
                let u = &mut *u.borrow_mut();
                (u.rt.int, u.rt.record, u.rt.object) = (1000, 1001, 1002);
                let int = u.interface(u.rt.int, Vec::new());
                let mut record = |pos: Vec<i64>| {
                    let named = Vec::new();
                    u.intern(Type::Record { pos, named })
                };
                let (pair, three) = (record(vec![int, T_DYNAMIC]), record(vec![T_DYNAMIC; 3]));
                let pairs = record(vec![pair, pair]);
                assert!(value_is(u, chain, pair) && !value_is(u, chain, three));
                assert!(!value_is(u, shared, pair) && !value_is(u, shared, pairs));
                let types = [chain, shared].map(|h| ref_type(u, h));
                // Against types as deep as they are.
                assert!(value_is(u, chain, types[0]) && value_is(u, shared, types[1]));
                assert!(!value_is(u, shared, types[0]) && !value_is(u, chain, types[1]));
                assert_eq!(types.map(|t| visible_type(u, t)), types);
                assert_eq!(u.text(types[0]).matches('(').count(), 200_000);
                types
            });
            let mut message = MessageTypes::default();
            let places = types.map(|t| message.export(t) as usize);
            let arrived = message.import();
            assert_eq!(places.map(|i| arrived[i]), types);
        })
        .join()
        .unwrap();
    }

    #[test]
    fn the_text_of_a_record_type() {
        std::thread::spawn(|| {
            RTI.with(|u| {
                let u = &mut *u.borrow_mut();
                let mut text = |pos: &[i64], names: &[&str]| {
                    let named = names.iter().map(|n| (n.to_string(), T_NULL)).collect();
                    let pos = pos.to_vec();
                    let t = u.intern(Type::Record { pos, named });
                    (t, u.text(t))
                };
                assert_eq!(text(&[], &[]).1, "()");
                assert_eq!(text(&[], &["a", "b"]).1, "({Null a, Null b})");
                let (inside, one) = text(&[T_DYNAMIC], &["a"]);
                assert_eq!(one, "(dynamic, {Null a})");
                let two = text(&[inside, T_NEVER], &[]).1;
                assert_eq!(two, "((dynamic, {Null a}), Never)");
            });
        })
        .join()
        .unwrap();
    }
}

#[cfg(test)]
mod tests_arc_borrowed_evaluation {
    use super::*;

    #[test]
    #[allow(unsafe_code)]
    fn evaluating_types_preserves_fields_owners_heap_and_pending() {
        for arc in [false, true] {
            let previous = HEAP.with(|h| h.replace(crate::heap::Heap::new(true)));
            if arc {
                HEAP.with(|h| h.borrow_mut().enable_arc());
            }
            let previous_universe = RTI.with(|u| u.replace(Universe::new()));
            let recipe = |text: &str| units_recipe(text.encode_utf16().collect());
            let object = dartforge_arc_object_owned_v1(32001, 2);
            let child = dartforge_arc_box_int_owned_v1(i64::MAX);
            dartforge_arc_write_field_scalar_v1(object, 0, 42);
            dartforge_arc_write_field_ref_v1(object, 1, child);
            dartforge_rti_set(object, recipe("C32001<C200>"));
            let refs = [child, 0, crate::layout::smi::of(7).unwrap()];
            // SAFETY: live vector of three Refs held by the caller.
            let rec = unsafe { dartforge_record_from_refs(refs.as_ptr(), refs.len() as i64) };
            dartforge_arc_retain(rec);
            let parameter = recipe("P0");
            let method = recipe("M0");
            let tuple = recipe("L<C201>");
            let expected = recipe("C200");
            let expected_method = recipe("C201");
            let stats = HEAP.with(|h| h.borrow().stats());
            let pending = dartforge_exception_pending();
            for _ in 0..64 {
                assert_eq!(dartforge_rti_eval(parameter, object, 32001, 0), expected);
                assert_eq!(dartforge_rti_eval(method, 0, 0, tuple), expected_method);
                assert_eq!(dartforge_rti_eval(parameter, rec, 32001, 0), T_DYNAMIC);
                assert_eq!(
                    dartforge_rti_eval(parameter, crate::layout::smi::of(7).unwrap(), 32001, 0),
                    T_DYNAMIC
                );
            }
            HEAP.with(|h| {
                let h = h.borrow();
                assert_eq!(h.stats().allocations, stats.allocations);
                assert_eq!(h.stats().collections, stats.collections);
                assert_eq!(h.object(object).unwrap().class_id, 32001);
                assert_eq!(h.object(object).unwrap().get(0), Some((42, false)));
                assert_eq!(h.object(object).unwrap().get(1), Some((child, true)));
            });
            assert_eq!(dartforge_exception_pending(), pending);
            assert_eq!(dartforge_arc_observe_heap_v1(child), 3);
            dartforge_arc_release(rec);
            dartforge_arc_release(object);
            dartforge_arc_release(child);
            HEAP.with(|h| h.replace(previous));
            RTI.with(|u| u.replace(previous_universe));
        }
    }
}
