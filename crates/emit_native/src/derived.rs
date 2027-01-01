//! Scalars that are only good while an object lives: the address of the
//! elements of a list or of the bytes of a struct, and what is read from the
//! header of a typed list. They are no references, so nothing roots their
//! object by itself.
//!
//! * An **address** keeps its owner alive: every use of the address, or of an
//!   address computed from it, is a use of the owner. The roots
//!   ([`owners`], `llvm/roots.rs`) and the ARC preparation
//!   (`optimize/arc/derived_set.rs`) start from the same table ([`SOURCES`]).
//! * A **number** read from the object (a length, an offset, the class) outlives
//!   it. Its load carries `!invariant.load`, which lets LLVM move it down past a
//!   call; past the collection that frees the object it would read freed memory.
//!   The reads whose number may be used after a collection ([`Lasting`]) get a
//!   use that LLVM cannot move (`llvm/object_reads.rs`).

use crate::hir::*;
use crate::llvm::roots::Roots;
use crate::optimize::cfg::{Cfg, dominators, step};
use crate::optimize::operands::{operands, terminator_operands};
use rustc_hash::{FxHashMap, FxHashSet};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The storage of a core list: it changes when the list grows.
pub(crate) const CORE_STORAGE: &str = "df.core_storage";

/// The calls that give an address into the object of their first argument.
pub(crate) const SOURCES: &[&str] = &[
    "df.typed_data",
    CORE_STORAGE,
    "df.list_storage",
    "df.list_grow",
    "dartforge_ffi_compound_address",
];

/// Where an address comes from.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Origin {
    /// The object whose memory it points into.
    pub owner: ValueId,
    /// The call of [`SOURCES`] that gave it.
    pub root: ValueId,
    pub source: &'static str,
}

/// The addresses of `f` that come from `sources`, by themselves or plus an
/// offset.
pub(crate) fn origins(f: &Function, sources: &[&'static str]) -> HashMap<ValueId, Origin> {
    let mut found = HashMap::new();
    loop {
        let before = found.len();
        for (v, inst, _) in f.blocks.iter().flat_map(|b| &b.instructions) {
            let origin = match inst {
                Instruction::CallRuntime { name, args, .. } => {
                    match (sources.iter().find(|s| *s == name), args.first()) {
                        (Some(source), Some((Operand::Val(owner), Type::Ref))) => Some(Origin {
                            owner: *owner,
                            root: *v,
                            source,
                        }),
                        _ => None,
                    }
                }
                Instruction::Add(a, b) if !found.is_empty() => {
                    [a, b].into_iter().find_map(|o| match o {
                        Operand::Val(x) => found.get(x).copied(),
                        _ => None,
                    })
                }
                Instruction::Sub(Operand::Val(a), _) => found.get(a).copied(),
                _ => None,
            };
            if let Some(origin) = origin {
                found.entry(*v).or_insert(origin);
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

/// The owner of each address of `f`.
pub(crate) fn owners(f: &Function) -> HashMap<ValueId, ValueId> {
    origins(f, SOURCES)
        .into_iter()
        .map(|(v, o)| (v, o.owner))
        .collect()
}

/// What an instruction does with a number it reads, for the code LLVM makes of it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Use {
    /// The result may be computed from the number alone: LLVM may move the
    /// computation, and the read with it, down to the uses of the result.
    Computes,
    /// The number stops here: a write keeps its place among the calls, and
    /// what a load gives comes from memory that any collection may write.
    Ends,
    /// The number may be read inside the instruction after a collection, or
    /// goes to a variable that LLVM turns back into a value.
    Outlasts,
}

/// The [`Use`] of an instruction that does not collect. There is no `_` arm: a
/// new instruction has to be decided here, and `Computes` is the answer that is
/// never wrong.
fn use_of(inst: &Instruction) -> Use {
    use Instruction as I;
    match inst {
        I::Add(..)
        | I::Sub(..)
        | I::Mul(..)
        | I::SDiv(..)
        | I::SRem(..)
        | I::Shl(..)
        | I::AShr(..)
        | I::LShr(..)
        | I::And(..)
        | I::Or(..)
        | I::Xor(..)
        | I::Neg(_)
        | I::Not(_)
        | I::FAdd(..)
        | I::FSub(..)
        | I::FMul(..)
        | I::FDiv(..)
        | I::FNeg(_)
        | I::ICmp(..)
        | I::FCmp(..)
        | I::LNot(_)
        | I::IntToDouble(_)
        | I::DoubleToInt(_)
        | I::ZExt { .. }
        | I::Trunc { .. }
        | I::Bitcast { .. }
        | I::Simd { .. }
        | I::Phi { .. }
        // A boxed `bool` is one of two constants.
        | I::Box { .. }
        | I::Unbox { .. }
        | I::ArcCopy { .. }
        | I::ArcMove { .. }
        | I::CheckNotNull(_)
        | I::IsClass { .. }
        // LLVM inlines calls and helpers, and finds out which ones are pure.
        | I::CallStatic { .. }
        | I::CallInterface { .. }
        | I::CallDynamic { .. }
        | I::CallClosure { .. }
        | I::CallClosureForward { .. }
        | I::CallSelector { .. }
        | I::CallSelectorForward { .. }
        | I::CallRuntime { .. }
        | I::DeclaredFieldCall { .. }
        | I::TypedCall { .. }
        | I::NativeCall { .. }
        | I::CompositeNativeCall { .. } => Use::Computes,
        I::ArcDrop { .. }
        | I::ArcStoreStrong { .. }
        | I::SetField { .. }
        | I::SetListElement { .. }
        | I::CellSet { .. }
        | I::StoreGlobal { .. }
        | I::NativeWrite { .. }
        | I::ArcLoadStrong { .. }
        | I::Load { .. }
        | I::GetField { .. }
        | I::GetListElement { .. }
        | I::CellGet { .. }
        | I::EnvGet { .. }
        | I::LoadIndexed { .. }
        | I::NativeLoad { .. }
        // No operand.
        | I::Const(_)
        | I::Alloca(_)
        | I::LoadGlobal { .. }
        | I::TearOff { .. }
        | I::ConstArray(_)
        | I::FunctionTable(_) => Use::Ends,
        I::Store { .. }
        | I::AllocObject { .. }
        | I::AllocList { .. }
        | I::AllocRecord { .. }
        | I::AllocCell { .. }
        | I::AllocEnv { .. }
        | I::AllocClosure { .. }
        | I::AllocClosureTyped { .. }
        | I::ConcatStrings { .. } => Use::Outlasts,
    }
}

/// Whether LLVM can never remove `inst`: the branch that decides if it runs
/// stays a branch, and the loop it is in stays a loop. `false` is the answer
/// that is never wrong.
fn stays(inst: &Instruction) -> bool {
    use Instruction as I;
    match inst {
        I::SetField { .. }
        | I::SetListElement { .. }
        | I::CellSet { .. }
        | I::StoreGlobal { .. }
        | I::NativeWrite { .. }
        | I::ArcStoreStrong { .. }
        | I::AllocObject { .. }
        | I::AllocList { .. }
        | I::AllocRecord { .. }
        | I::AllocCell { .. }
        | I::AllocEnv { .. }
        | I::AllocClosure { .. }
        | I::AllocClosureTyped { .. }
        | I::ConcatStrings { .. }
        // The lookup of the method calls the runtime when the site misses.
        | I::CallSelector { .. }
        | I::CallSelectorForward { .. }
        | I::CallInterface { .. }
        | I::CallDynamic { .. }
        | I::NativeCall { .. }
        | I::CompositeNativeCall { .. }
        | I::Simd {
            op: OpSimd::Writes, ..
        } => true,
        I::CallRuntime { name, .. } | I::DeclaredFieldCall { name, .. } => {
            name.starts_with("dartforge_") && {
                let effects = crate::llvm::externs::effects_of(name);
                effects.allocates || effects.throws
            }
        }
        _ => false,
    }
}

/// The kind of an instruction and the function it calls: two instructions of
/// different arms that LLVM may join have the same.
type Effect<'f> = (std::mem::Discriminant<Instruction>, Option<&'f str>);

fn effect(inst: &Instruction) -> Effect<'_> {
    let name = match inst {
        Instruction::CallRuntime { name, .. } | Instruction::DeclaredFieldCall { name, .. } => {
            Some(name.as_str())
        }
        _ => None,
    };
    (std::mem::discriminant(inst), name)
}

/// Whether `inst` may release a reference, for the objects that die by
/// reference counting.
pub(crate) fn releases(inst: &Instruction) -> bool {
    match inst {
        Instruction::CallRuntime { name, .. } | Instruction::DeclaredFieldCall { name, .. } => {
            !name.starts_with("df.") || name.starts_with("df.arc.")
        }
        Instruction::Phi { .. } | Instruction::NativeWrite { .. } => false,
        _ => use_of(inst) != Use::Computes || stays(inst),
    }
}

/// A natural loop: its blocks, and whether every turn of it has an instruction
/// that [`stays`].
struct Loop {
    header: usize,
    blocks: Rc<FxHashSet<usize>>,
    /// The first and the last place of its blocks in the order.
    span: (usize, usize),
    stays: bool,
}

/// The dominator tree of the blocks, with the answer to "is `b` under `a`" in one
/// step.
struct Tree {
    /// The number of each block in an order where those under it come right
    /// after it, and the number that follows them.
    span: Vec<(usize, usize)>,
}

/// No block, and an order after that of every block.
const NONE: usize = crate::optimize::cfg::NONE;

impl Tree {
    /// `order` has the blocks of the tree, each one after its `parent`, which is
    /// [`NONE`] for one that nothing dominates.
    fn new(parent: &[usize], order: &[usize]) -> Tree {
        let mut size = vec![1; parent.len()];
        for &b in order.iter().rev() {
            if parent[b] != NONE {
                size[parent[b]] += size[b];
            }
        }
        // The next free number under each block.
        let mut free = vec![0; parent.len()];
        let mut span = vec![(NONE, NONE); parent.len()];
        let mut roots = 0;
        for &b in order {
            let next = match parent[b] {
                NONE => &mut roots,
                p => &mut free[p],
            };
            let at = *next;
            *next += size[b];
            free[b] = at + 1;
            span[b] = (at, at + size[b]);
        }
        Tree { span }
    }

    fn dominates(&self, a: usize, b: usize) -> bool {
        self.span[a].0 <= self.span[b].0 && self.span[b].0 < self.span[a].1
    }
}

/// How long the numbers of a function are used, for the reads whose load
/// carries `!invariant.load`. LLVM may move such a load down to the only use of
/// its value, across the calls in between, so the question is not where the HIR
/// uses the number, but where LLVM may compute what is made from it:
/// * by data, through every instruction that is not known to stop it ([`use_of`]);
/// * by a branch on it: arms without an effect become a `select`, and the
///   `phi`s where they meet a function of the condition;
/// * by the exit of a loop on it: what the loop counts becomes a formula of the
///   condition, and the loop goes away;
/// * by the return, since the caller may inline the function: there the emitter
///   holds the returned value ([`Lasting::pins`]).
///
/// The read outlasts its object when any of those values lives across a
/// collection where the object is not rooted. Where it is ([`Roots`], after all
/// that changes them), the object is there and the load may move.
pub(crate) struct Lasting {
    cfg: Cfg,
    /// The position of each block in [`Cfg::rpo`], which has the blocks of each
    /// loop [`together`].
    order: Vec<usize>,
    tree: Tree,
    /// Where each value is defined. In a block, the instructions are numbered
    /// from 0; the collection at its end comes next, then the terminator and
    /// the `phi` entries of the successors.
    definition: FxHashMap<ValueId, (usize, usize)>,
    uses: FxHashMap<ValueId, Vec<(usize, usize)>>,
    /// The `phi`s that read a value.
    phis: FxHashMap<ValueId, Vec<ValueId>>,
    /// The collection points of each block, in order.
    collections: Vec<Vec<usize>>,
    loops: Vec<Loop>,
    /// The loops that contain each block.
    around: Vec<Vec<usize>>,
    /// What each loop gives to the code after it ([`Self::counted`]) and where it
    /// ends ([`Self::exits`]), once asked.
    counted: FxHashMap<usize, Rc<(bool, Vec<ValueId>)>>,
    exits: FxHashMap<usize, Rc<Exits>>,
    /// A cycle that is no natural loop.
    irreducible: bool,
    /// The addresses of the function and their owners ([`owners`]).
    addresses: HashMap<ValueId, ValueId>,
    /// The collection points where each value lives, once asked.
    crossed: FxHashMap<ValueId, Rc<Vec<Point>>>,
    /// What the branch at the end of a block decides.
    decided: FxHashMap<usize, Rc<Decided>>,
    /// The instructions of each block that [`stays`], in order, with the number
    /// of their [`Effect`].
    stops: Vec<Vec<(usize, u32)>>,
    /// The first [`Instruction::Store`] of each block.
    stores: Vec<Option<usize>>,
    /// The blocks that the walks of [`Self::arms`] looked at, by the effects that
    /// do not stop a path, and the [`Regions`] that replace those walks once
    /// they looked at `patience` times the blocks of the function.
    walked: FxHashMap<Rc<[u32]>, usize>,
    regions: FxHashMap<Rc<[u32]>, Rc<Regions>>,
    patience: usize,
    /// What is known about the collection points, for each question.
    gone: FxHashMap<Asked, Gone>,
    /// What each value reaches in the whole function ([`Self::fate`]), by the
    /// objects of the read; without objects, with every one of them rooted.
    fates: FxHashMap<Option<Vec<ValueId>>, FxHashMap<Node, Option<bool>>>,
    /// Whether a path forwards from each block goes through a collection.
    ahead: Vec<bool>,
}

/// A value, and whether it may be that of an object of another turn of a loop.
type Node = (ValueId, bool);

/// What decides if a collection point finds the object of a read without a root:
/// the objects, whether they may be those of another turn, the loop where the
/// question is asked, and the effects that do not stop a path.
type Asked = (Vec<ValueId>, bool, Option<usize>, Rc<[u32]>);

/// Where a loop ends.
struct Exits {
    /// The blocks right after the loop, in order.
    blocks: Vec<usize>,
    /// Whether a collection may run from there on.
    collecting: Vec<bool>,
    /// Whether every path to that block comes from inside the loop.
    entered: Vec<bool>,
    /// Which of them come before each block of the largest loop around it, or
    /// before every block when the function has another kind of cycle.
    before: FxHashMap<usize, Vec<usize>>,
    /// Which of them come before the blocks where that loop ends, by the place in
    /// the order: no path from there comes back.
    beyond: Arms,
}

/// The paths of a function that only go forwards and stop at every effect but the
/// ones of a set, seen as a tree of dominators: what the paths from a block find
/// in the blocks under it is known without walking them, and the paths that go on
/// leave through its frontier.
struct Regions {
    tree: Tree,
    children: Vec<Vec<usize>>,
    /// The blocks that a path from under each block reaches first out of there,
    /// forwards and backwards.
    onward: Vec<Vec<usize>>,
    back: Vec<Vec<usize>>,
    under: Vec<Under>,
    /// The blocks that a path comes from to each block and goes to, forwards.
    from: Vec<Vec<usize>>,
    to: Vec<Vec<usize>>,
    /// Whether the paths that enter each block leave it.
    open: Vec<bool>,
    /// What the paths find from each block to the end of the function.
    rest: Vec<Under>,
    /// The blocks after a loop header with a path that goes back to it, once asked.
    returning: RefCell<FxHashMap<usize, Rc<FxHashSet<usize>>>>,
}

/// What the paths find in some blocks: one and those it dominates, or one and
/// all that come after it.
#[derive(Clone)]
struct Under {
    /// The effects where they stop, in order.
    effects: Rc<[u32]>,
    /// The values returned, up to two: with two, one is not that of another arm.
    returned: Vec<Operand>,
    /// The place in the order of the first block with an [`Instruction::Store`].
    stored: usize,
    /// The places of the first and of the last block with a collection point.
    points: Option<(usize, usize)>,
    /// Whether a path goes backwards from one of them.
    turns: bool,
    /// The place of the last block.
    last: usize,
}

impl Under {
    fn returns(&mut self, value: &Operand) {
        if self.returned.len() < 2 && !self.returned.contains(value) {
            self.returned.push(value.clone());
        }
    }

    fn add(&mut self, other: &Under) {
        let missing = |e: &&u32| self.effects.binary_search(e).is_err();
        if self.effects.is_empty() {
            self.effects = other.effects.clone();
        } else if other.effects.iter().any(|e| missing(&e)) {
            let mut all: Vec<u32> = other.effects.iter().filter(missing).copied().collect();
            all.extend(self.effects.iter());
            all.sort_unstable();
            self.effects = all.into();
        }
        other.returned.iter().for_each(|v| self.returns(v));
        self.stored = self.stored.min(other.stored);
        self.points = match (self.points, other.points) {
            (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.max(b.1))),
            (a, b) => a.or(b),
        };
        self.turns |= other.turns;
        self.last = self.last.max(other.last);
    }
}

/// Where a read needs a use that LLVM cannot move, to stay before the
/// collections that may free its object.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Pins {
    None,
    /// Right after the read.
    Here,
    /// At the start of these blocks, where the loop of the read ends: inside
    /// it, the object is rooted, and the use would only keep LLVM from
    /// vectorizing the loop.
    After(Vec<usize>),
}

/// What LLVM may compute from the condition of a branch.
#[derive(Default)]
struct Decided {
    values: Vec<ValueId>,
    /// Which value the function returns.
    returned: bool,
    /// What a variable holds.
    stored: bool,
    /// The collections on the way there: LLVM moves what the arms have in
    /// common out of them, to before the choice.
    points: Vec<Point>,
    /// The same, when [`Regions`] answered: the collections of those blocks.
    parts: Option<Parts>,
}

/// The blocks that the arms of a branch go through.
struct Parts {
    regions: Rc<Regions>,
    shared: Rc<[u32]>,
    blocks: Vec<(usize, Covers)>,
    /// The place in the order of the last block that counts.
    limit: usize,
}

/// What a block of [`Parts`] stands for.
#[derive(Clone, Copy, PartialEq)]
enum Covers {
    Itself,
    /// It and the blocks it dominates.
    Under,
    /// It and every block that a path from it goes to, forwards.
    Rest,
}

/// The blocks under which, and the ones after which, a collection point finds the
/// object without a root, with the place in the order of one of them, or without
/// any.
#[derive(Default)]
struct Gone {
    under: FxHashMap<usize, Option<usize>>,
    after: FxHashMap<usize, Option<usize>>,
}

/// What a number of a loop reaches: the values defined in the largest loop around
/// it, the first ones after that loop, and whether the function returns one of
/// them or one that it chose.
struct Reached {
    values: FxHashSet<ValueId>,
    beyond: Vec<ValueId>,
    returned: bool,
}

/// What is asked about a value and what is computed from it.
struct Question {
    /// The objects of the read.
    objects: Vec<ValueId>,
    /// The headers of the loops that make them: in the next turn, the root is
    /// that of another object. A value goes from one turn to the next through a
    /// `phi` of the header, and no root counts for it from there on.
    remade: FxHashSet<usize>,
    /// Where a collection counts.
    place: Place,
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    Everywhere,
    Loop(usize),
    /// No collection counts, only the uses that no pin before them helps.
    Nowhere,
}

/// A collection point: a block and an instruction of it, or the end of the block.
type Point = (usize, usize);

impl Lasting {
    pub(crate) fn new(
        f: &Function,
        may_collect: &dyn Fn(&Instruction) -> bool,
        collects_at_end: &dyn Fn(BlockId) -> bool,
    ) -> Lasting {
        let mut cfg = Cfg::new(f);
        let mut order = vec![usize::MAX; f.blocks.len()];
        for (k, &b) in cfg.rpo.iter().enumerate() {
            order[b] = k;
        }
        let mut parent = cfg.idom.clone();
        if let Some(entry) = parent.first_mut() {
            *entry = NONE;
        }
        let tree = Tree::new(&parent, &cfg.rpo);
        let position: FxHashMap<BlockId, usize> = f
            .blocks
            .iter()
            .enumerate()
            .map(|(b, x)| (x.id, b))
            .collect();
        let mut definition = FxHashMap::default();
        let mut uses: FxHashMap<ValueId, Vec<(usize, usize)>> = FxHashMap::default();
        let mut phis: FxHashMap<ValueId, Vec<ValueId>> = FxHashMap::default();
        let mut collections = Vec::with_capacity(f.blocks.len());
        let mut stops = Vec::with_capacity(f.blocks.len());
        let mut stores = Vec::with_capacity(f.blocks.len());
        let mut effects: FxHashMap<Effect, u32> = FxHashMap::default();
        for (b, block) in f.blocks.iter().enumerate() {
            let end = block.instructions.len();
            let mut points = Vec::new();
            let mut stopping = Vec::new();
            stores.push(
                (block.instructions.iter())
                    .position(|(_, i, _)| matches!(i, Instruction::Store { .. })),
            );
            for (k, (v, inst, _)) in block.instructions.iter().enumerate() {
                definition.insert(*v, (b, k));
                if stays(inst) {
                    let next = effects.len() as u32;
                    stopping.push((k, *effects.entry(effect(inst)).or_insert(next)));
                }
                if let Instruction::Phi { incoming, .. } = inst {
                    for (from, value) in incoming {
                        if let (Operand::Val(x), Some(&p)) = (value, position.get(from)) {
                            let at = f.blocks[p].instructions.len() + 1;
                            uses.entry(*x).or_default().push((p, at));
                            phis.entry(*x).or_default().push(*v);
                        }
                    }
                    continue;
                }
                operands(inst, &mut |o| {
                    if let Operand::Val(x) = o {
                        uses.entry(*x).or_default().push((b, k));
                    }
                });
                if may_collect(inst) {
                    points.push(k);
                }
            }
            terminator_operands(&block.terminator, &mut |o| {
                if let Operand::Val(x) = o {
                    uses.entry(*x).or_default().push((b, end + 1));
                }
            });
            if matches!(block.terminator, Terminator::Throw(_)) || collects_at_end(block.id) {
                points.push(end);
            }
            collections.push(points);
            stops.push(stopping);
        }
        let (mut loops, irreducible) = loops(f, &cfg, &order, &tree);
        let mut around = vec![Vec::new(); f.blocks.len()];
        for (l, blocks) in loops.iter().map(|l| &l.blocks).enumerate() {
            blocks.iter().for_each(|b| around[*b].push(l));
        }
        let apart = |l: &Loop| l.span.1 - l.span.0 >= l.blocks.len();
        if !irreducible && loops.iter().any(apart) {
            let blocks = together(&cfg, &order, &loops, &around);
            debug_assert_eq!(blocks.len(), cfg.rpo.len());
            if blocks.len() == cfg.rpo.len() {
                cfg.rpo = blocks;
                for (k, &b) in cfg.rpo.iter().enumerate() {
                    order[b] = k;
                }
                for l in &mut loops {
                    l.span = span(&l.blocks, &order);
                }
            }
        }
        let mut ahead = vec![false; f.blocks.len()];
        for &b in cfg.rpo.iter().rev() {
            ahead[b] = !collections[b].is_empty()
                || (cfg.successors[b].iter()).any(|s| order[*s] > order[b] && ahead[*s]);
        }
        Lasting {
            cfg,
            order,
            tree,
            definition,
            uses,
            phis,
            collections,
            loops,
            around,
            counted: FxHashMap::default(),
            exits: FxHashMap::default(),
            irreducible,
            addresses: owners(f),
            crossed: FxHashMap::default(),
            decided: FxHashMap::default(),
            stops,
            stores,
            walked: FxHashMap::default(),
            regions: FxHashMap::default(),
            patience: 8,
            gone: FxHashMap::default(),
            fates: FxHashMap::default(),
            ahead,
        }
    }

    /// The objects that the instruction `v` of `f` reads, among the values of type
    /// `Ref` of `types` and the owners of the addresses.
    fn read_by(&self, f: &Function, v: ValueId, types: &HashMap<ValueId, Type>) -> Vec<ValueId> {
        let (b, k) = self.definition[&v];
        let mut found = Vec::new();
        operands(&f.blocks[b].instructions[k].1, &mut |o| {
            if let Operand::Val(x) = o {
                if types.get(x) == Some(&Type::Ref) {
                    found.push(*x);
                } else if let Some(owner) = self.addresses.get(x) {
                    found.push(*owner);
                }
            }
        });
        found
    }

    /// Where the read `v` of an object needs a pin: where it or what LLVM may
    /// compute from it may be used after a collection that finds the object
    /// without a root; and whether the function has to hold what it returns, for
    /// the collections of a caller that inlines it. `roots`: those of the code
    /// being emitted; `None` when the objects of the function die otherwise
    /// (reference counting).
    pub(crate) fn pins(
        &mut self,
        f: &Function,
        types: &HashMap<ValueId, Type>,
        roots: Option<&Roots>,
        v: ValueId,
    ) -> (Pins, bool) {
        let mut asked = self.question(f, types, v);
        if let Some(returned) = self.fate(f, roots, &asked, (v, self.irreducible)) {
            return (Pins::None, returned);
        }
        let (home, _) = self.definition[&v];
        // The largest loop with the object rooted all along.
        let mut around = self.around[home].clone();
        around.sort_by_key(|l| (std::cmp::Reverse(self.loops[*l].blocks.len()), *l));
        for l in around {
            asked.place = Place::Loop(l);
            if let Some(reached) = self.reaches(f, roots, &asked, v, l)
                && let Some(blocks) = self.ends(f, l, home, &reached)
            {
                return (Pins::After(blocks), reached.returned);
            }
        }
        (Pins::Here, false)
    }

    /// The blocks after loop `l` where a pin of a value of block `home` keeps it
    /// before the collections that follow; `None` when a way out has no such
    /// block, goes to a collection and uses what was computed from the value.
    fn ends(
        &mut self,
        f: &Function,
        l: usize,
        home: usize,
        reached: &Reached,
    ) -> Option<Vec<usize>> {
        let exits = self.exits(l);
        // The exits with a use of the value after them.
        let mut used = BTreeSet::new();
        if reached.returned {
            used.extend(0..exits.blocks.len());
        } else {
            let mut beyond = Vec::new();
            for v in &reached.values {
                for b in self.used_in(*v) {
                    step(1);
                    match exits.before.get(&b) {
                        Some(before) => used.extend(before),
                        None if self.loops[l].blocks.contains(&b) => {}
                        None => beyond.push(b),
                    }
                }
            }
            self.used_beyond(f, &exits, beyond, &reached.beyond, &mut used);
        }
        let mut pinned = Vec::new();
        for k in used.into_iter().filter(|k| exits.collecting[*k]) {
            let exit = exits.blocks[k];
            if !exits.entered[k] || !self.tree.dominates(home, exit) {
                return None;
            }
            pinned.push(exit);
        }
        (!pinned.is_empty()).then_some(pinned)
    }

    /// The blocks that read `v`, with those of its `phi`s.
    fn used_in(&self, v: ValueId) -> Vec<usize> {
        let phis = (self.phis.get(&v).into_iter().flatten()).map(|p| self.definition[p].0);
        (self.uses.get(&v).into_iter().flatten())
            .map(|(b, _)| *b)
            .chain(phis)
            .collect()
    }

    /// Adds to `used` the exits with a path to one of the `blocks`, or to a use of
    /// one of the `values` or of what is computed from them: all after the largest
    /// loop. The blocks are taken in order, each with the exits before it, until
    /// what is left says nothing more.
    fn used_beyond(
        &mut self,
        f: &Function,
        exits: &Exits,
        mut blocks: Vec<usize>,
        values: &[ValueId],
        used: &mut BTreeSet<usize>,
    ) {
        let nowhere = Question::nowhere();
        let mut waiting = exits.beyond.clone();
        // How many blocks wait with each exit.
        let mut live = vec![0_usize; exits.blocks.len()];
        for k in waiting.values().flatten() {
            step(1);
            live[*k] += 1;
        }
        let mut open: BTreeSet<usize> = (0..live.len())
            .filter(|k| exits.collecting[*k] && live[*k] > 0 && !used.contains(k))
            .collect();
        let mut before: FxHashMap<usize, BTreeSet<usize>> = FxHashMap::default();
        // The uses in blocks still to come, and the values with uses defined there.
        let mut marked: FxHashSet<usize> = FxHashSet::default();
        let mut later: FxHashMap<usize, Vec<ValueId>> = FxHashMap::default();
        let mut seen: FxHashSet<ValueId> = values.iter().copied().collect();
        let mut values: Vec<ValueId> = seen.iter().copied().collect();
        loop {
            while let Some(v) = values.pop() {
                step(1);
                if !self.uses.contains_key(&v) {
                    continue;
                }
                let home = self.definition[&v].0;
                if !before.contains_key(&home) {
                    later.entry(home).or_default().push(v);
                    continue;
                }
                blocks.extend(self.used_in(v));
                let (_, made) = (self.look(f, None, &nowhere, (v, false)))
                    .expect("a value that goes on has no use that needs the pin");
                values.extend(made.into_iter().map(|(x, _)| x).filter(|x| seen.insert(*x)));
            }
            for b in blocks.drain(..) {
                step(1);
                match before.get(&b) {
                    Some(k) => used.extend(k),
                    None => {
                        marked.insert(b);
                    }
                }
            }
            open.retain(|k| live[*k] > 0 && !used.contains(k));
            if open.is_empty() || marked.is_empty() && later.is_empty() {
                return;
            }
            let Some((at, arms)) = waiting.pop_first() else {
                return;
            };
            if waiting.is_empty() {
                // Every path to what is left goes through here.
                used.extend(arms);
                return;
            }
            let b = self.cfg.rpo[at];
            for &s in &self.cfg.successors[b] {
                if self.order[s] > at {
                    let next = waiting.entry(self.order[s]).or_default();
                    for k in &arms {
                        step(1);
                        live[*k] += next.insert(*k) as usize;
                    }
                }
            }
            for k in &arms {
                step(1);
                live[*k] -= 1;
            }
            if marked.remove(&b) {
                used.extend(&arms);
            }
            before.insert(b, arms);
            values.extend(later.remove(&b).into_iter().flatten());
        }
    }

    /// The largest loop with loop `l` in it, unless the function has a cycle of
    /// another kind: then nothing says that no path comes back.
    fn largest(&self, l: usize) -> Option<Rc<FxHashSet<usize>>> {
        let around = self.around[self.loops[l].header].iter();
        (around.map(|l| &self.loops[*l].blocks))
            .max_by_key(|blocks| blocks.len())
            .filter(|_| !self.irreducible)
            .cloned()
    }

    fn exits(&mut self, l: usize) -> Rc<Exits> {
        if let Some(known) = self.exits.get(&l) {
            return known.clone();
        }
        let inside = &self.loops[l].blocks;
        let largest = self.largest(l);
        let ends: BTreeSet<usize> = (inside.iter())
            .flat_map(|b| &self.cfg.successors[*b])
            .copied()
            .filter(|b| !inside.contains(b))
            .collect();
        let mut found = Exits {
            blocks: ends.iter().copied().collect(),
            collecting: Vec::new(),
            entered: Vec::new(),
            before: FxHashMap::default(),
            beyond: Arms::new(),
        };
        for (k, exit) in ends.into_iter().enumerate() {
            let mut after = FxHashSet::default();
            let mut pending = vec![exit];
            let mut collecting = false;
            while let Some(b) = pending.pop() {
                step(1);
                if inside.contains(&b) {
                    continue;
                }
                if largest.as_ref().is_some_and(|l| !l.contains(&b)) {
                    collecting |= self.ahead[b];
                    let before = found.beyond.entry(self.order[b]).or_default();
                    before.insert(k);
                } else if after.insert(b) {
                    collecting |= !self.collections[b].is_empty();
                    pending.extend(self.cfg.successors[b].iter().copied());
                }
            }
            for b in after {
                found.before.entry(b).or_default().push(k);
            }
            let entered = (self.cfg.predecessors[exit].iter()).all(|p| inside.contains(p));
            found.entered.push(entered);
            found.collecting.push(collecting);
        }
        let found = Rc::new(found);
        self.exits.insert(l, found.clone());
        found
    }

    /// The question about the read `v`, for the collections of the whole function.
    fn question(&self, f: &Function, types: &HashMap<ValueId, Type>, v: ValueId) -> Question {
        let objects = self.read_by(f, v, types);
        let remade = (objects.iter())
            .filter_map(|o| self.definition.get(o))
            .flat_map(|d| &self.around[d.0])
            .map(|l| self.loops[*l].header)
            .collect();
        Question {
            objects,
            remade,
            place: Place::Everywhere,
        }
    }

    /// Whether the function returns `start` or what is computed from it; `None`
    /// when something of that is used after a collection that finds the object
    /// without a root. The values that reach each other have the same answer, and
    /// every value found on the way keeps its own.
    fn fate(
        &mut self,
        f: &Function,
        roots: Option<&Roots>,
        asked: &Question,
        start: Node,
    ) -> Option<bool> {
        /// A value on the way to the one in hand.
        struct Open {
            node: Node,
            /// The number of the first value it reaches among those with no answer.
            low: usize,
            made: Vec<Node>,
            returned: bool,
        }
        let of = (asked.place != Place::Nowhere).then(|| asked.objects.clone());
        let mut known = self.fates.remove(&of).unwrap_or_default();
        let mut number: FxHashMap<Node, usize> = FxHashMap::default();
        let mut unanswered: Vec<Node> = Vec::new();
        let mut way: Vec<Open> = Vec::new();
        let mut next = Some(start).filter(|n| !known.contains_key(n));
        while next.is_some() || !way.is_empty() {
            if let Some(node) = next.take() {
                let Some((returned, made)) = self.look(f, roots, asked, node) else {
                    // Every value without an answer reaches this one.
                    known.insert(node, None);
                    known.extend(unanswered.drain(..).map(|n| (n, None)));
                    break;
                };
                let low = number.len();
                number.insert(node, low);
                unanswered.push(node);
                way.push(Open {
                    node,
                    low,
                    made,
                    returned,
                });
            }
            let last = way.last_mut().expect("a value is in hand");
            if let Some(x) = last.made.pop() {
                step(1);
                match (known.get(&x), number.get(&x)) {
                    (Some(Some(returned)), _) => last.returned |= returned,
                    (Some(None), _) => {
                        known.extend(unanswered.drain(..).map(|n| (n, None)));
                        break;
                    }
                    (None, Some(n)) => last.low = last.low.min(*n),
                    (None, None) => next = Some(x),
                }
                continue;
            }
            let done = way.pop().expect("a value is in hand");
            if done.low == number[&done.node] {
                while let Some(n) = unanswered.pop() {
                    known.insert(n, Some(done.returned));
                    if n == done.node {
                        break;
                    }
                }
            }
            if let Some(before) = way.last_mut() {
                before.low = before.low.min(done.low);
                before.returned |= done.returned;
            }
        }
        let found = known[&start];
        self.fates.insert(of, known);
        found
    }

    /// What the read `v` of loop `l` reaches, for the collections of that loop;
    /// `None` as in [`Self::fate`].
    fn reaches(
        &mut self,
        f: &Function,
        roots: Option<&Roots>,
        asked: &Question,
        v: ValueId,
        l: usize,
    ) -> Option<Reached> {
        let largest = self.largest(l);
        let nowhere = Question::nowhere();
        let mut beyond = Vec::new();
        let mut returned = false;
        let mut pending = vec![(v, self.irreducible)];
        let mut seen: FxHashSet<Node> = pending.iter().copied().collect();
        let mut values = FxHashSet::default();
        while let Some((v, old)) = pending.pop() {
            let home = self.definition[&v].0;
            if largest.as_ref().is_some_and(|l| !l.contains(&home)) {
                // No collection of the loop comes after it.
                returned |= self.fate(f, roots, &nowhere, (v, false))?;
                beyond.push(v);
                continue;
            }
            values.insert(v);
            let (returns, made) = self.look(f, roots, asked, (v, old))?;
            returned |= returns;
            for (x, old) in made {
                if !seen.contains(&(x, true)) && seen.insert((x, old)) {
                    pending.push((x, old));
                }
            }
        }
        Some(Reached {
            values,
            beyond,
            returned,
        })
    }

    /// What `v` alone gives: whether the function returns it or a value that it
    /// chose, and the values computed from it; `None` as in [`Self::fate`].
    fn look(
        &mut self,
        f: &Function,
        roots: Option<&Roots>,
        asked: &Question,
        (v, old): Node,
    ) -> Option<(bool, Vec<Node>)> {
        let objects = &asked.objects;
        let rooted = |(b, k): Point| {
            let block = &f.blocks[b];
            let live = roots.and_then(|r| match block.instructions.get(k) {
                Some((inst, _, _)) => r.live_at.get(inst),
                None => r.live_at_end.get(&block.id),
            });
            !objects.is_empty() && live.is_some_and(|l| objects.iter().all(|o| l.contains(o)))
        };
        let (within, place) = match asked.place {
            Place::Loop(l) => (Some(l), Some(self.loops[l].blocks.clone())),
            _ => (None, None),
        };
        let anywhere = asked.place != Place::Nowhere;
        let gone = |p: &Point| {
            anywhere && place.as_ref().is_none_or(|l| l.contains(&p.0)) && (old || !rooted(*p))
        };
        if anywhere {
            let crossed = self.crossed(v);
            step(crossed.len());
            if crossed.iter().any(gone) {
                return None;
            }
        }
        let mut returned = false;
        let mut made = self.phis.get(&v).cloned().unwrap_or_default();
        let uses = self.uses.get(&v).cloned().unwrap_or_default();
        step(1 + made.len() + uses.len());
        for (b, k) in uses {
            let block = &f.blocks[b];
            if let Some((result, inst, ty)) = block.instructions.get(k) {
                let inside = self.collections[b].binary_search(&k).is_ok();
                if inside && gone(&(b, k)) {
                    return None;
                }
                match use_of(inst) {
                    // An allocation with the object alive.
                    Use::Outlasts if inside && !matches!(inst, Instruction::Store { .. }) => {}
                    Use::Outlasts => return None,
                    Use::Computes if *ty != Type::Void => made.push(*result),
                    Use::Computes | Use::Ends => {}
                }
                continue;
            }
            let mut read = false;
            terminator_operands(&block.terminator, &mut |o| read |= *o == Operand::Val(v));
            if !read {
                // The entry of a `phi`, already in `made`.
                continue;
            }
            match &block.terminator {
                Terminator::Return(_) => returned = true,
                Terminator::Throw(_) => return None,
                Terminator::CondBranch { .. } | Terminator::Switch { .. } => {
                    let decided = self.decided_by(f, b);
                    let chooses = decided.returned || !decided.values.is_empty();
                    step(decided.points.len() + decided.values.len());
                    if decided.stored
                        || anywhere
                            && chooses
                            && (decided.points.iter().any(gone)
                                || self.gone_under(&decided, objects, old, within, &gone))
                    {
                        return None;
                    }
                    returned |= decided.returned;
                    made.extend(&decided.values);
                }
                Terminator::Branch(_) | Terminator::Unreachable => {}
            }
        }
        let made = (made.into_iter())
            .map(|x| {
                let (b, k) = self.definition[&x];
                let header = matches!(f.blocks[b].instructions[k].1, Instruction::Phi { .. })
                    && asked.remade.contains(&b);
                (x, old || header)
            })
            .collect();
        Some((returned, made))
    }

    /// The collection points after the definition of `v` and before a use of it.
    fn crossed(&mut self, v: ValueId) -> Rc<Vec<Point>> {
        if let Some(known) = self.crossed.get(&v) {
            return known.clone();
        }
        let mut points = BTreeSet::new();
        let mut add = |b: usize, from: usize, to: usize| {
            let all = &self.collections[b];
            let from = all.partition_point(|k| *k < from);
            points.extend(all[from..].iter().take_while(|k| **k < to).map(|k| (b, *k)));
        };
        let (home, at) = self.definition[&v];
        let mut seen = FxHashSet::default();
        let mut pending = Vec::new();
        for &(b, k) in self.uses.get(&v).into_iter().flatten() {
            if b == home && k > at {
                add(b, at + 1, k);
            } else {
                add(b, 0, k);
                pending.extend(self.cfg.predecessors[b].iter().copied());
            }
        }
        while let Some(b) = pending.pop() {
            step(1);
            if !seen.insert(b) {
                continue;
            }
            if b == home {
                add(b, at + 1, usize::MAX);
            } else {
                add(b, 0, usize::MAX);
                pending.extend(self.cfg.predecessors[b].iter().copied());
            }
        }
        let points: Rc<Vec<Point>> = Rc::new(points.into_iter().collect());
        self.crossed.insert(v, points.clone());
        points
    }

    /// What LLVM may compute from the condition at the end of block `b`.
    fn decided_by(&mut self, f: &Function, b: usize) -> Rc<Decided> {
        if let Some(known) = self.decided.get(&b) {
            return known.clone();
        }
        let mut found = self.meetings(f, b);
        self.counted_until(f, b, &mut found);
        let found = Rc::new(found);
        self.decided.insert(b, found.clone());
        found
    }

    /// What depends on the arm that `b` takes: the `phi`s of the blocks where
    /// paths from different arms meet, and the value returned. A path stops at an
    /// instruction that [`stays`], since the branch stays with it, unless another
    /// arm has the same one: LLVM then runs it once, before the choice.
    fn meetings(&mut self, f: &Function, b: usize) -> Decided {
        let mut shared: Vec<u32> = Vec::new();
        loop {
            let (found, stops) = self.arms(f, b, &Rc::from(shared.as_slice()));
            let before = shared.len();
            let mut from: FxHashMap<u32, usize> = FxHashMap::default();
            step(stops.len());
            for (arm, effect) in stops {
                if *from.entry(effect).or_insert(arm) != arm && !shared.contains(&effect) {
                    shared.push(effect);
                }
            }
            if shared.len() == before {
                return found;
            }
            shared.sort_unstable();
        }
    }

    /// One pass of [`Self::meetings`], which goes on after the effects `shared`,
    /// and the effect where each path stopped, with its arm.
    fn arms(&mut self, f: &Function, b: usize, shared: &Rc<[u32]>) -> Pass {
        if !self.regions.contains_key(shared) {
            let walked = self.walked.get(shared).copied().unwrap_or(0);
            let left = (self.patience.saturating_mul(f.blocks.len())).saturating_sub(walked);
            let (found, looked) = self.walk(f, b, shared, left);
            self.walked.insert(shared.clone(), walked + looked);
            if let Some(found) = found {
                return found;
            }
            let regions = Rc::new(self.regions(f, shared));
            self.regions.insert(shared.clone(), regions);
        }
        let regions = self.regions[shared].clone();
        self.arms_by_regions(f, b, shared, regions)
    }

    /// Where a path that enters block `b` stops, when only the effects `shared`
    /// do not stop it: the instruction and its effect.
    fn stop(&self, b: usize, shared: &[u32]) -> Option<(usize, u32)> {
        (self.stops[b].iter())
            .find(|(_, e)| !shared.contains(e))
            .copied()
    }

    /// The collection points of block `b` that such a path goes through.
    fn points_until(&self, b: usize, stop: Option<(usize, u32)>) -> impl Iterator<Item = Point> {
        (self.collections[b].iter())
            .take_while(move |k| stop.is_none_or(|(at, _)| **k < at))
            .map(move |k| (b, *k))
    }

    /// Whether such a path writes a variable in block `b`.
    fn stores_until(&self, b: usize, stop: Option<(usize, u32)>) -> bool {
        self.stores[b].is_some_and(|k| stop.is_none_or(|(at, _)| k < at))
    }

    /// [`Self::arms`] by going through the blocks, at most `left`, and the number
    /// of blocks looked at.
    fn walk(&self, f: &Function, b: usize, shared: &[u32], left: usize) -> (Option<Pass>, usize) {
        let mut found = Decided::default();
        let mut stops = Vec::new();
        let mut looked = 0;
        // The arms that reach each block, by the order of the graph; a block
        // where two of them met counts as an arm of its own from there on.
        let (mut waiting, mut behind) = self.start(b);
        let mut returned: Vec<(usize, &Operand)> = Vec::new();
        // Whether an arm other than the last one stopped or returned.
        let mut ended: Option<usize> = None;
        let mut others_ended = false;
        // How many blocks wait for each arm, and for all, there or behind.
        let mut of_arm: FxHashMap<usize, usize> = FxHashMap::default();
        let mut of_all = 0;
        for arm in waiting.values().chain(behind.values()).flatten() {
            *of_arm.entry(*arm).or_default() += 1;
            of_all += 1;
        }
        while let Some((at, arms)) = waiting.pop_first() {
            for arm in &arms {
                *of_arm.get_mut(arm).expect("counted when it came") -= 1;
                of_all -= 1;
            }
            let x = self.cfg.rpo[at];
            let arm = if arms.len() > 1 {
                found.values.extend(phis(f, x));
                x
            } else {
                *arms.first().expect("a block is reached from an arm")
            };
            if !others_ended
                && ended.is_none_or(|a| a == arm)
                && of_arm.get(&arm).copied().unwrap_or(0) == of_all
            {
                break;
            }
            if looked == left {
                return (None, looked);
            }
            looked += 1;
            step(1);
            let mut ends = |arm: usize| {
                others_ended |= ended.is_some_and(|a| a != arm);
                ended = Some(arm);
            };
            let block = &f.blocks[x];
            let stop = self.stop(x, shared);
            found.stored |= self.stores_until(x, stop);
            found.points.extend(self.points_until(x, stop));
            if let Some((_, effect)) = stop {
                ends(arm);
                stops.push((arm, effect));
                continue;
            }
            if let Terminator::Return(Some(value)) = &block.terminator {
                ends(arm);
                returned.push((arm, value));
            }
            for &s in &self.cfg.successors[x] {
                let next = if self.order[s] > at {
                    &mut waiting
                } else {
                    &mut behind
                };
                if next.entry(self.order[s]).or_default().insert(arm) {
                    *of_arm.entry(arm).or_default() += 1;
                    of_all += 1;
                }
            }
        }
        found.returned = differ(returned.into_iter());
        self.meet_behind(f, behind, &mut found);
        (Some((found, stops)), looked)
    }

    /// The first blocks of the arms of the branch at the end of `b`, forwards and
    /// backwards.
    fn start(&self, b: usize) -> (Arms, Arms) {
        let (mut waiting, mut behind) = (Arms::new(), Arms::new());
        for &s in (self.cfg.successors[b].iter()).filter(|s| self.cfg.reachable(**s)) {
            let next = if self.order[s] > self.order[b] {
                &mut waiting
            } else {
                &mut behind
            };
            next.entry(self.order[s]).or_default().insert(s);
        }
        (waiting, behind)
    }

    /// The `phi`s of the loop headers that more than one arm goes back to.
    fn meet_behind(&self, f: &Function, behind: Arms, found: &mut Decided) {
        for (at, arms) in behind {
            if arms.len() > 1 {
                found.values.extend(phis(f, self.cfg.rpo[at]));
            }
        }
    }

    /// The [`Regions`] of the paths that the effects `shared` do not stop.
    fn regions(&self, f: &Function, shared: &[u32]) -> Regions {
        let n = f.blocks.len();
        step(n);
        let rpo = &self.cfg.rpo;
        let stop: Vec<Option<(usize, u32)>> = (0..n).map(|b| self.stop(b, shared)).collect();
        // The blocks that a path comes from to each block and goes to, forwards.
        let mut from: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut to: Vec<Vec<usize>> = vec![Vec::new(); n];
        for &b in rpo.iter().filter(|b| stop[**b].is_none()) {
            for &s in &self.cfg.successors[b] {
                if self.order[s] > self.order[b] {
                    from[s].push(b);
                    to[b].push(s);
                }
            }
        }
        // The closest block that all those paths share.
        let starts = rpo.iter().copied().filter(|b| from[*b].is_empty());
        let (parent, _) = dominators(starts, &to, &from);
        let tree = Tree::new(&parent, rpo);
        let mut onward: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut back: Vec<Vec<usize>> = vec![Vec::new(); n];
        for &x in rpo {
            for &p in &from[x] {
                let mut b = p;
                // Above a block that has `x`, all have it.
                while b != parent[x] && onward[b].last() != Some(&x) {
                    step(1);
                    onward[b].push(x);
                    b = parent[b];
                }
            }
            if stop[x].is_none() {
                for &s in &self.cfg.successors[x] {
                    let mut b = x;
                    // From a block that has the header `s` too, the way stays
                    // under it: no other arm goes back there, unless the cycle has
                    // more than one way in.
                    while self.order[s] <= self.order[x]
                        && b != NONE
                        && (self.irreducible || !tree.dominates(b, s))
                        && !back[b].contains(&s)
                    {
                        step(back[b].len() + 1);
                        back[b].push(s);
                        b = parent[b];
                    }
                }
            }
        }
        let mut under: Vec<Under> = (0..n).map(|b| self.alone(f, b, stop[b])).collect();
        let mut children = vec![Vec::new(); n];
        for &b in rpo.iter().rev() {
            if let Some(p) = Some(parent[b]).filter(|p| *p != NONE) {
                children[p].push(b);
                let of_b = under[b].clone();
                under[p].add(&of_b);
            }
        }
        let mut rest: Vec<Under> = (0..n).map(|b| self.alone(f, b, stop[b])).collect();
        for &b in rpo.iter().rev() {
            for &s in &to[b] {
                let after = rest[s].clone();
                rest[b].add(&after);
            }
        }
        Regions {
            tree,
            children,
            onward,
            back,
            under,
            from,
            to,
            open: stop.iter().map(Option::is_none).collect(),
            rest,
            returning: RefCell::default(),
        }
    }

    /// What a path that stops at `stop` finds in block `b` alone.
    fn alone(&self, f: &Function, b: usize, stop: Option<(usize, u32)>) -> Under {
        let at = self.order[b];
        let mut found = Under {
            effects: stop.iter().map(|(_, e)| *e).collect(),
            returned: Vec::new(),
            stored: if self.stores_until(b, stop) { at } else { NONE },
            turns: stop.is_none() && (self.cfg.successors[b].iter()).any(|s| self.order[*s] <= at),
            points: self.points_until(b, stop).next().map(|_| (at, at)),
            last: at,
        };
        if let (None, Terminator::Return(Some(value))) = (stop, &f.blocks[b].terminator) {
            found.returns(value);
        }
        found
    }

    /// [`Self::arms`] by going from a block to its frontier, over those it
    /// dominates: a path to them goes through it, so they are all of its arm.
    fn arms_by_regions(
        &self,
        f: &Function,
        b: usize,
        shared: &Rc<[u32]>,
        regions: Rc<Regions>,
    ) -> Pass {
        let mut found = Decided::default();
        let (mut waiting, mut behind) = self.start(b);
        // `b` itself may stop the paths that enter it, and then the tree does not
        // know that it goes to the first blocks of its arms: above one of them, a
        // block stands only for itself.
        let first: Vec<usize> = match self.stop(b, shared) {
            Some(_) => waiting.keys().map(|at| self.cfg.rpo[*at]).collect(),
            None => Vec::new(),
        };
        // Each block with its arm.
        let mut parts: Vec<(usize, usize, Covers)> = Vec::new();
        while let Some((at, arms)) = waiting.pop_first() {
            let x = self.cfg.rpo[at];
            let arm = if arms.len() > 1 {
                found.values.extend(phis(f, x));
                x
            } else {
                *arms.first().expect("a block is reached from an arm")
            };
            step(1);
            // With no other way open, all that comes after is of this arm, and no
            // `phi` there depends on the branch.
            if waiting.is_empty()
                && let Some(headers) = self.headers_back(&regions, x, arm, &behind)
            {
                for s in headers {
                    behind.entry(s).or_default().insert(arm);
                }
                parts.push((x, arm, Covers::Rest));
                break;
            }
            let whole = (first.iter()).all(|s| *s == x || !regions.tree.dominates(x, *s));
            parts.push((x, arm, if whole { Covers::Under } else { Covers::Itself }));
            if whole {
                for &s in &regions.onward[x] {
                    waiting.entry(self.order[s]).or_default().insert(arm);
                }
                for &s in &regions.back[x] {
                    behind.entry(self.order[s]).or_default().insert(arm);
                }
            } else {
                for &s in &self.cfg.successors[x] {
                    let next = if self.order[s] > at {
                        &mut waiting
                    } else {
                        &mut behind
                    };
                    next.entry(self.order[s]).or_default().insert(arm);
                }
            }
        }
        let alone: Vec<Under> = (parts.iter())
            .map(|&(x, _, covers)| match covers {
                Covers::Itself => self.alone(f, x, self.stop(x, shared)),
                Covers::Under => regions.under[x].clone(),
                Covers::Rest => regions.rest[x].clone(),
            })
            .collect();
        // The walk ends where only the last arm goes on, if no other stopped,
        // returned or went back: after the last block of the others.
        let last = (parts.iter().zip(&alone)).max_by_key(|(_, u)| u.last);
        let limit = last.map_or(NONE, |((_, last, _), _)| {
            let ends = |u: &Under| !u.effects.is_empty() || !u.returned.is_empty() || u.turns;
            let others = || (parts.iter().zip(&alone)).filter(|((_, arm, _), _)| arm != last);
            let behind = || behind.values().flatten();
            if others().any(|(_, u)| ends(u)) || behind().any(|arm| arm != last) {
                NONE
            } else {
                others().map(|(_, u)| u.last).max().unwrap_or(0)
            }
        });
        let mut stops = Vec::new();
        let mut returned = Vec::new();
        for ((_, arm, _), u) in parts.iter().zip(&alone) {
            found.stored |= u.stored != NONE && u.stored <= limit;
            stops.extend(u.effects.iter().map(|e| (*arm, *e)));
            returned.extend(u.returned.iter().map(|v| (*arm, v)));
        }
        found.returned = differ(returned.into_iter());
        self.meet_behind(f, behind, &mut found);
        found.parts = Some(Parts {
            regions,
            shared: shared.clone(),
            blocks: parts.into_iter().map(|(x, _, c)| (x, c)).collect(),
            limit,
        });
        (found, stops)
    }

    /// The headers, by their places in the order, where a path from block `x` of
    /// `arm` meets another arm that went back there (`behind`); `None` when one of
    /// them comes after `x`. No other header says anything about the branch.
    fn headers_back(
        &self,
        regions: &Regions,
        x: usize,
        arm: usize,
        behind: &Arms,
    ) -> Option<Vec<usize>> {
        let mut found = Vec::new();
        for (&at, _) in (behind.iter()).filter(|(_, arms)| arms.iter().any(|a| *a != arm)) {
            if at >= self.order[x] {
                return None;
            }
            let header = self.cfg.rpo[at];
            let known = regions.returning.borrow().get(&header).cloned();
            let returning = known.unwrap_or_else(|| {
                let blocks = Rc::new(self.returning(regions, header));
                (regions.returning.borrow_mut()).insert(header, blocks.clone());
                blocks
            });
            step(1);
            if returning.contains(&x) {
                found.push(at);
            }
        }
        Some(found)
    }

    /// The blocks after `header` in the order with a path that goes back to it.
    fn returning(&self, regions: &Regions, header: usize) -> FxHashSet<usize> {
        let at = self.order[header];
        let mut found = FxHashSet::default();
        let mut pending: Vec<usize> = (self.cfg.predecessors[header].iter().copied())
            .filter(|b| self.cfg.reachable(*b) && regions.open[*b])
            .collect();
        while let Some(b) = pending.pop() {
            step(1);
            if self.order[b] > at && found.insert(b) {
                pending.extend(&regions.from[b]);
            }
        }
        found
    }

    /// Whether some collection point of `decided.parts` is `gone`, for the read of
    /// `objects`; `old` and `within` as in [`Self::look`].
    fn gone_under(
        &mut self,
        decided: &Decided,
        objects: &[ValueId],
        old: bool,
        within: Option<usize>,
        gone: &dyn Fn(&Point) -> bool,
    ) -> bool {
        let Some(parts) = &decided.parts else {
            return false;
        };
        let asked = (objects.to_vec(), old, within, parts.shared.clone());
        let mut known = self.gone.remove(&asked).unwrap_or_default();
        let inside = within.map_or((0, NONE), |l| self.loops[l].span);
        let found = parts.blocks.iter().any(|&(x, covers)| match covers {
            Covers::Itself => self.order[x] <= parts.limit && self.gone_in(x, &parts.shared, gone),
            Covers::Under => self.gone_from(parts, x, inside, gone, &mut known.under),
            Covers::Rest => self.gone_after(parts, x, inside, gone, &mut known.after),
        });
        self.gone.insert(asked, known);
        found
    }

    fn gone_in(&self, x: usize, shared: &[u32], gone: &dyn Fn(&Point) -> bool) -> bool {
        self.points_until(x, self.stop(x, shared)).any(|p| gone(&p))
    }

    /// [`Self::gone_under`] for block `x` and those it dominates; `inside` has the
    /// first and the last place in the order where a point can be `gone`. Without
    /// a limit, each block is looked at once for each question.
    fn gone_from(
        &self,
        parts: &Parts,
        x: usize,
        inside: (usize, usize),
        gone: &dyn Fn(&Point) -> bool,
        known: &mut FxHashMap<usize, Option<usize>>,
    ) -> bool {
        // The way to the block in hand, each with the number of children left.
        let mut path: Vec<(usize, usize)> = Vec::new();
        let mut next = Some(x);
        loop {
            step(1);
            if let Some(b) = next.take()
                && let Some((first, last)) = parts.regions.under[b].points
                && first <= parts.limit.min(inside.1)
                && last >= inside.0
                && known.get(&b) != Some(&None)
            {
                let at = match known.get(&b) {
                    Some(Some(at)) if *at <= parts.limit => Some(*at),
                    _ if self.order[b] <= parts.limit && self.gone_in(b, &parts.shared, gone) => {
                        Some(self.order[b])
                    }
                    _ => None,
                };
                path.push((b, parts.regions.children[b].len()));
                if at.is_some() {
                    known.extend(path.iter().map(|(b, _)| (*b, at)));
                    return true;
                }
            }
            let Some((b, left)) = path.last_mut() else {
                return false;
            };
            if *left > 0 {
                *left -= 1;
                next = Some(parts.regions.children[*b][*left]);
            } else {
                // Blocks after the limit were not looked at.
                if parts.regions.under[*b]
                    .points
                    .is_some_and(|(_, last)| last <= parts.limit)
                {
                    known.insert(*b, None);
                }
                path.pop();
            }
        }
    }

    /// [`Self::gone_from`] for block `x` and every one that a path from it goes to.
    fn gone_after(
        &self,
        parts: &Parts,
        x: usize,
        inside: (usize, usize),
        gone: &dyn Fn(&Point) -> bool,
        known: &mut FxHashMap<usize, Option<usize>>,
    ) -> bool {
        let Regions { rest, to, .. } = &*parts.regions;
        // The way to the block in hand, each with the number of successors left.
        let mut path: Vec<(usize, usize)> = Vec::new();
        let mut seen = FxHashSet::default();
        let mut next = Some(x);
        loop {
            step(1);
            if let Some(b) = next.take()
                && let Some((first, last)) = rest[b].points
                && first <= parts.limit.min(inside.1)
                && last >= inside.0
                && known.get(&b) != Some(&None)
                && seen.insert(b)
            {
                let at = match known.get(&b) {
                    Some(Some(at)) if *at <= parts.limit => Some(*at),
                    _ if self.gone_in(b, &parts.shared, gone) => Some(self.order[b]),
                    _ => None,
                };
                path.push((b, to[b].len()));
                if at.is_some() {
                    known.extend(path.iter().map(|(b, _)| (*b, at)));
                    return true;
                }
            }
            let Some((b, left)) = path.last_mut() else {
                return false;
            };
            if *left > 0 {
                *left -= 1;
                next = Some(to[*b][*left]);
            } else {
                // Blocks after the limit were not looked at.
                if (rest[*b].points).is_some_and(|(_, last)| last <= parts.limit) {
                    known.insert(*b, None);
                }
                path.pop();
            }
        }
    }

    /// Adds the values that the loops that `b` leaves give to the code after them.
    fn counted_until(&mut self, f: &Function, b: usize, found: &mut Decided) {
        let mut values: Vec<ValueId> = Vec::new();
        for l in self.around[b].clone() {
            let of = &self.loops[l];
            if of.stays || (self.cfg.successors[b].iter()).all(|s| of.blocks.contains(s)) {
                continue;
            }
            let counted = self.counted(f, l);
            found.stored |= counted.0;
            values.extend(&counted.1);
        }
        // The blocks of a loop come in no order.
        values.sort_unstable_by_key(|v| v.0);
        found.values.extend(values);
    }

    /// Whether loop `l` writes a variable, and its values that are used after it.
    fn counted(&mut self, f: &Function, l: usize) -> Rc<(bool, Vec<ValueId>)> {
        if let Some(known) = self.counted.get(&l) {
            return known.clone();
        }
        let inside = &self.loops[l].blocks;
        let outside = |v: &ValueId| {
            (self.uses.get(v).into_iter().flatten()).any(|(u, _)| !inside.contains(u))
                || (self.phis.get(v).into_iter().flatten())
                    .any(|p| !inside.contains(&self.definition[p].0))
        };
        let values = (inside.iter())
            .flat_map(|x| &f.blocks[*x].instructions)
            .map(|(v, _, _)| *v)
            .filter(outside)
            .collect();
        let stored = inside.iter().any(|x| self.stores[*x].is_some());
        step(inside.len());
        let found = Rc::new((stored, values));
        self.counted.insert(l, found.clone());
        found
    }
}

impl Question {
    fn nowhere() -> Question {
        Question {
            objects: Vec::new(),
            remade: FxHashSet::default(),
            place: Place::Nowhere,
        }
    }
}

/// What a branch decides, and the effects where the paths of its arms stop, with
/// the arm.
type Pass = (Decided, Vec<(usize, u32)>);

/// The arms that reach each block, by its place in the order of the graph.
type Arms = BTreeMap<usize, BTreeSet<usize>>;

fn phis(f: &Function, b: usize) -> impl Iterator<Item = ValueId> {
    (f.blocks[b].instructions.iter())
        .filter(|(_, i, _)| matches!(i, Instruction::Phi { .. }))
        .map(|(v, _, _)| *v)
}

/// Whether two arms return different values: the same value from every arm says
/// nothing about the condition.
fn differ<'f>(mut returned: impl Iterator<Item = (usize, &'f Operand)>) -> bool {
    let Some((arm, value)) = returned.next() else {
        return false;
    };
    let (mut same_arm, mut same_value) = (false, false);
    for (a, v) in returned {
        match (a == arm, v == value) {
            (false, false) => return true,
            (true, false) => same_arm = true,
            (false, true) => same_value = true,
            (true, true) => {}
        }
    }
    same_arm && same_value
}

/// The first and the last place of the `blocks` in the order.
fn span(blocks: &FxHashSet<usize>, order: &[usize]) -> (usize, usize) {
    (blocks.iter().map(|b| order[*b])).fold((NONE, 0), |(a, b), at| (a.min(at), b.max(at)))
}

/// The blocks in an order where each one still comes after those that go to it
/// forwards, and the ones of a loop come one after the other. In a reverse
/// post-order, the code after a loop may come before the body: the arm that leaves
/// the loop and the one that stays would go side by side to the end of the
/// function, when nothing of one meets the other. `around` has the loops of each
/// block, which all have one way in.
fn together(cfg: &Cfg, order: &[usize], loops: &[Loop], around: &[Vec<usize>]) -> Vec<usize> {
    let n = around.len();
    let smallest = |b: usize, but: usize| {
        (around[b].iter().copied())
            .filter(|l| *l != but)
            .min_by_key(|l| loops[*l].blocks.len())
            .unwrap_or(loops.len())
    };
    let mut headed = vec![NONE; n];
    for (l, of) in loops.iter().enumerate() {
        headed[of.header] = l;
    }
    // How many blocks still have to come before each one.
    let mut left = vec![0_usize; n];
    for &b in &cfg.rpo {
        for &s in (cfg.successors[b].iter()).filter(|s| order[**s] > order[b]) {
            left[s] += 1;
        }
    }
    // The blocks that may come next, in each loop and out of all of them; the
    // header of a loop is one of the loop around it.
    let mut ready: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); loops.len() + 1];
    let mut inside = vec![loops.len()];
    let mut found = Vec::with_capacity(cfg.rpo.len());
    if let Some(entry) = cfg.rpo.first() {
        ready[smallest(*entry, headed[*entry])].insert(0);
    }
    while let Some(&l) = inside.last() {
        let Some(at) = ready[l].pop_first() else {
            inside.pop();
            continue;
        };
        step(1);
        let b = cfg.rpo[at];
        found.push(b);
        if headed[b] != NONE {
            inside.push(headed[b]);
        }
        for &s in (cfg.successors[b].iter()).filter(|s| order[**s] > at) {
            left[s] -= 1;
            if left[s] == 0 {
                ready[smallest(s, headed[s])].insert(order[s]);
            }
        }
    }
    found
}

/// The natural loops of `f`, those with the same header joined, and whether it
/// has another kind of cycle.
fn loops(f: &Function, cfg: &Cfg, order: &[usize], tree: &Tree) -> (Vec<Loop>, bool) {
    let mut irreducible = false;
    let mut bodies: BTreeMap<usize, FxHashSet<usize>> = BTreeMap::new();
    for &end in &cfg.rpo {
        for &header in &cfg.successors[end] {
            if !tree.dominates(header, end) {
                irreducible |= order[header] <= order[end];
                continue;
            }
            let body = bodies
                .entry(header)
                .or_insert_with(|| FxHashSet::from_iter([header]));
            let mut pending = vec![end];
            while let Some(b) = pending.pop() {
                step(1);
                if cfg.reachable(b) && body.insert(b) {
                    pending.extend(cfg.predecessors[b].iter().copied());
                }
            }
        }
    }
    let effect: Vec<bool> = (f.blocks.iter())
        .map(|b| b.instructions.iter().any(|(_, i, _)| stays(i)))
        .collect();
    let loops = (bodies.into_iter())
        .map(|(header, blocks)| {
            // A turn without an effect: from the header back to it.
            let mut seen = FxHashSet::default();
            let mut pending = vec![header];
            let mut turn = false;
            while let Some(b) = pending.pop() {
                step(1);
                if effect[b] || !seen.insert(b) {
                    continue;
                }
                for s in &cfg.successors[b] {
                    turn |= *s == header;
                    if blocks.contains(s) {
                        pending.push(*s);
                    }
                }
            }
            Loop {
                header,
                span: span(&blocks, order),
                blocks: Rc::new(blocks),
                stays: !turn,
            }
        })
        .collect();
    (loops, irreducible)
}

/// The helpers and externs that take an address into an object: they read or
/// write through it and give none back.
const TAKE_ADDRESSES: &[&str] = &[
    "df.core_shape",
    "df.word_ref",
    "df.list_len",
    "df.list_shape",
    "df.list_capacity",
    "df.list_read",
    "df.list_write_ref",
];

static VERIFY: AtomicBool = AtomicBool::new(cfg!(debug_assertions));

/// Makes the emitter look for a [`lost_address`] in each function, as debug
/// builds and `DARTFORGE_HIR_VERIFY=1` do. The differential harness calls it
/// before the first program.
pub fn verify_addresses() {
    VERIFY.store(true, Ordering::Relaxed);
}

pub(crate) fn verifies() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    VERIFY.load(Ordering::Relaxed)
        || *ASKED.get_or_init(|| std::env::var("DARTFORGE_HIR_VERIFY").is_ok_and(|v| v == "1"))
}

/// The first place of `f` where an address of [`SOURCES`] goes where
/// [`owners`] does not follow it, or that has no known owner.
pub(crate) fn lost_address(f: &Function) -> Option<String> {
    let source = |inst: &Instruction| matches!(inst, Instruction::CallRuntime { name, .. } if SOURCES.contains(&name.as_str()));
    if !f
        .blocks
        .iter()
        .any(|b| b.instructions.iter().any(|(_, i, _)| source(i)))
    {
        return None;
    }
    let owners = owners(f);
    let address = |o: &Operand| matches!(o, Operand::Val(x) if owners.contains_key(x));
    for b in &f.blocks {
        for (v, inst, _) in &b.instructions {
            if source(inst) && !owners.contains_key(v) {
                return Some(format!("v{} of {} has no owner", v.0, f.symbol));
            }
            let mut lost = None;
            let mut check = |o: &Operand| {
                if address(o) {
                    lost = Some(o.clone());
                }
            };
            match inst {
                // The sum of two addresses is none.
                Instruction::Add(a, b) if !(address(a) && address(b)) => {}
                Instruction::Sub(_, b) => check(b),
                // A `bool`, which points nowhere.
                Instruction::ICmp(..) => {}
                Instruction::NativeLoad { index, .. } => check(index),
                Instruction::NativeWrite { index, value, .. } => {
                    check(index);
                    check(value);
                }
                Instruction::Simd {
                    op: OpSimd::Loads | OpSimd::Writes,
                    args,
                } => args.iter().skip(1).for_each(check),
                // The memory that C reads or writes during the call.
                Instruction::NativeCall { target, .. }
                | Instruction::CompositeNativeCall { target, .. } => check(target),
                Instruction::CallRuntime { name, .. }
                    if TAKE_ADDRESSES.contains(&name.as_str()) => {}
                _ => operands(inst, &mut check),
            }
            if let Some(Operand::Val(x)) = lost {
                return Some(format!(
                    "v{}, an address into v{}, goes to v{} of {}: {inst:?}",
                    x.0, owners[&x].0, v.0, f.symbol
                ));
            }
        }
        let mut lost = false;
        terminator_operands(&b.terminator, &mut |o| lost |= address(o));
        if lost {
            return Some(format!(
                "an address into an object leaves block {} of {}: {:?}",
                b.id.0, f.symbol, b.terminator
            ));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::optimize::cfg::STEPS;
    use std::collections::HashSet;

    fn val(v: u32) -> Operand {
        Operand::Val(ValueId(v))
    }

    fn runtime(name: &str, args: Vec<(Operand, Type)>, ret_ty: Type) -> Instruction {
        Instruction::CallRuntime {
            name: name.into(),
            args,
            ret_ty,
        }
    }

    fn load(address: u32) -> Instruction {
        Instruction::NativeLoad {
            address: val(address),
            index: Operand::Constant(Constant::Int(0)),
            ty: CType::I64,
        }
    }

    fn collection() -> Instruction {
        runtime("dartforge_gc_test", Vec::new(), Type::Void)
    }

    fn collects(inst: &Instruction) -> bool {
        matches!(inst, Instruction::CallRuntime { name, .. } if name == "dartforge_gc_test")
    }

    /// `v0` is the list; the instructions are numbered from 1 through the blocks.
    fn function(blocks: Vec<(Vec<(Instruction, Type)>, Terminator)>) -> Function {
        let mut next = 0;
        Function {
            symbol: "f".into(),
            name: "f".into(),
            debug_info: None,
            params: vec![(ValueId(0), "l".into(), Type::Ref)],
            return_ty: Type::I64,
            blocks: blocks
                .into_iter()
                .enumerate()
                .map(|(b, (instructions, terminator))| BasicBlock {
                    id: BlockId(b as u32),
                    instructions: instructions
                        .into_iter()
                        .map(|(inst, ty)| {
                            next += 1;
                            (ValueId(next), inst, ty)
                        })
                        .collect(),
                    terminator,
                })
                .collect(),
        }
    }

    fn list() -> Vec<(Operand, Type)> {
        vec![(val(0), Type::Ref)]
    }

    #[test]
    fn an_address_and_its_offsets_have_the_list_as_owner() {
        let f = function(vec![(
            vec![
                (runtime("df.typed_data", list(), Type::I64), Type::I64),
                (
                    Instruction::Add(val(1), Operand::Constant(Constant::Int(8))),
                    Type::I64,
                ),
                (load(2), Type::I64),
                (
                    Instruction::Add(val(3), Operand::Constant(Constant::Int(1))),
                    Type::I64,
                ),
            ],
            Terminator::Return(None),
        )]);
        let owners = owners(&f);
        assert_eq!(owners.get(&ValueId(1)), Some(&ValueId(0)));
        assert_eq!(owners.get(&ValueId(2)), Some(&ValueId(0)));
        // What was read through the address is no address.
        assert_eq!(owners.len(), 2);
    }

    /// Where the read `v` of a list needs a pin, with the roots of the emitter.
    fn pins_and_returned(f: &Function, v: u32) -> (Pins, bool) {
        let types = crate::optimize::operands::function_types(f);
        let roots = crate::llvm::roots::analyze(f, &types, &collects, &|_| false);
        Lasting::new(f, &collects, &|_| false).pins(f, &types, Some(&roots), ValueId(v))
    }

    fn pins(f: &Function, v: u32) -> Pins {
        pins_and_returned(f, v).0
    }

    fn outlasts(f: &Function, v: u32) -> bool {
        pins(f, v) != Pins::None
    }

    fn outlasting(f: &Function) -> bool {
        outlasts(f, 1)
    }

    fn read() -> (Instruction, Type) {
        (runtime("df.typed_len", list(), Type::I64), Type::I64)
    }

    fn gc() -> (Instruction, Type) {
        (collection(), Type::Void)
    }

    fn int(n: i64) -> Operand {
        Operand::Constant(Constant::Int(n))
    }

    /// `v < 3`.
    fn below(v: u32) -> (Instruction, Type) {
        (Instruction::ICmp(ICmpOp::Ult, val(v), int(3)), Type::I1)
    }

    fn write(v: u32) -> (Instruction, Type) {
        let write = Instruction::NativeWrite {
            address: int(8),
            index: int(0),
            ty: CType::I64,
            value: val(v),
        };
        (write, Type::Void)
    }

    fn phi(incoming: Vec<(u32, Operand)>) -> (Instruction, Type) {
        let incoming = incoming.into_iter().map(|(b, o)| (BlockId(b), o)).collect();
        let ty = Type::I64;
        (Instruction::Phi { incoming, ty }, ty)
    }

    fn branch(cond: u32, then_block: u32, else_block: u32) -> Terminator {
        Terminator::CondBranch {
            cond: val(cond),
            then_block: BlockId(then_block),
            else_block: BlockId(else_block),
        }
    }

    fn end() -> Terminator {
        Terminator::Return(None)
    }

    #[test]
    fn a_length_used_after_a_collection_outlasts_the_list() {
        let empty = || (Vec::new(), end());
        // The bounds test before the access, and with a collection in between.
        let f = function(vec![
            (vec![read(), below(1)], branch(2, 1, 2)),
            empty(),
            empty(),
        ]);
        assert!(!outlasting(&f));
        let f = function(vec![
            (vec![read(), below(1), gc()], branch(2, 1, 2)),
            empty(),
            empty(),
        ]);
        assert!(outlasting(&f));
        // The use in another block, before and after the collection.
        for (then, expected) in [(vec![write(1), gc()], false), (vec![gc(), write(1)], true)] {
            let f = function(vec![
                (vec![read(), below(1)], branch(2, 1, 2)),
                (then, end()),
                empty(),
            ]);
            assert_eq!(outlasting(&f), expected);
        }
        // A loop: the collection comes after the use, and the read is repeated.
        let f = function(vec![
            (Vec::new(), Terminator::Branch(BlockId(1))),
            (vec![read(), below(1), gc()], Terminator::Branch(BlockId(1))),
        ]);
        assert!(!outlasting(&f));
        // The value leaves the function: the `ret` holds it, and nothing else.
        let f = function(vec![(vec![read()], Terminator::Return(Some(val(1))))]);
        assert_eq!(pins_and_returned(&f, 1), (Pins::None, true));
        let f = function(vec![(vec![read(), gc()], Terminator::Return(Some(val(1))))]);
        assert!(outlasting(&f));
    }

    #[test]
    fn what_is_computed_from_a_length_outlasts_the_list() {
        for made in [
            Instruction::SDiv(val(1), int(3)),
            Instruction::SRem(val(1), int(3)),
            Instruction::IntToDouble(val(1)),
            Instruction::Bitcast {
                op: val(1),
                to: Type::F64,
            },
            runtime("df.any_helper", vec![(val(1), Type::I64)], Type::I64),
        ] {
            let block = |after: Vec<_>| {
                let mut all = vec![read(), (made.clone(), Type::I64)];
                all.extend(after);
                function(vec![(all, end())])
            };
            assert!(outlasting(&block(vec![gc(), write(2)])), "{made:?}");
            assert!(!outlasting(&block(vec![write(2), gc()])), "{made:?}");
        }
    }

    /// `length < 3 ? 7 : 11` is a `select` for LLVM, unless the arms do
    /// different things.
    #[test]
    fn a_choice_by_the_length_outlasts_the_list() {
        let new = || {
            let new = runtime("dartforge_object_new", Vec::new(), Type::Ref);
            (new, Type::Ref)
        };
        for (one, other, expected) in [
            (Vec::new(), Vec::new(), true),
            (vec![write(0)], vec![new()], false),
            // LLVM writes before the choice.
            (vec![write(0)], vec![write(0)], true),
        ] {
            let at = 3 + (one.len() + other.len()) as u32;
            let f = function(vec![
                (vec![read(), below(1)], branch(2, 1, 2)),
                (one, Terminator::Branch(BlockId(3))),
                (other, Terminator::Branch(BlockId(3))),
                (
                    vec![phi(vec![(1, int(7)), (2, int(11))]), gc(), write(at)],
                    end(),
                ),
            ]);
            assert_eq!(outlasting(&f), expected);
        }
        // Both arms collect: LLVM collects before the choice, too.
        for (last, expected) in [(write(5), true), (read(), false)] {
            let f = function(vec![
                (vec![read(), below(1)], branch(2, 1, 2)),
                (vec![gc()], Terminator::Branch(BlockId(3))),
                (vec![gc()], Terminator::Branch(BlockId(3))),
                (vec![phi(vec![(1, int(7)), (2, int(11))]), last], end()),
            ]);
            assert_eq!(outlasting(&f), expected);
        }
        // The same choice made by two returns.
        let f = function(vec![
            (vec![read(), below(1)], branch(2, 1, 2)),
            (Vec::new(), Terminator::Return(Some(int(1)))),
            (Vec::new(), Terminator::Return(Some(int(2)))),
        ]);
        assert_eq!(pins_and_returned(&f, 1), (Pins::None, true));
        // The same value from both says nothing.
        let f = function(vec![
            (vec![read(), below(1)], branch(2, 1, 2)),
            (Vec::new(), Terminator::Return(Some(int(1)))),
            (Vec::new(), Terminator::Return(Some(int(1)))),
        ]);
        assert_eq!(pins_and_returned(&f, 1), (Pins::None, false));
        // Only one arm goes on: the other one throws.
        let f = function(vec![
            (vec![read(), below(1)], branch(2, 1, 2)),
            (
                vec![(
                    runtime("dartforge_object_new", Vec::new(), Type::Ref),
                    Type::Ref,
                )],
                end(),
            ),
            (vec![gc()], end()),
        ]);
        assert!(!outlasting(&f));
    }

    /// `while (k < length) k++`: `k` ends as the length, without a loop.
    #[test]
    fn a_count_up_to_the_length_outlasts_the_list() {
        for (body, expected) in [(Vec::new(), true), (vec![write(3)], false)] {
            let next = 5 + body.len() as u32;
            let mut turn = body;
            turn.push((Instruction::Add(val(3), int(1)), Type::I64));
            let f = function(vec![
                (
                    vec![read(), (runtime("f", Vec::new(), Type::Void), Type::Void)],
                    Terminator::Branch(BlockId(1)),
                ),
                (
                    vec![
                        phi(vec![(0, int(0)), (2, val(next))]),
                        (Instruction::ICmp(ICmpOp::Slt, val(3), val(1)), Type::I1),
                    ],
                    branch(4, 2, 3),
                ),
                (turn, Terminator::Branch(BlockId(1))),
                (vec![gc(), write(3)], end()),
            ]);
            assert_eq!(outlasting(&f), expected);
        }
    }

    /// A loop that allocates between the read and the use of the length: the
    /// load may move while the list is used later, and may not once it is dead.
    #[test]
    fn a_length_does_not_outlast_a_rooted_list() {
        let turn = |last: Vec<(Instruction, Type)>| {
            let mut body = vec![read(), gc(), write(1)];
            body.extend(last);
            function(vec![
                (Vec::new(), Terminator::Branch(BlockId(1))),
                (body, Terminator::Branch(BlockId(1))),
            ])
        };
        // The list comes from outside the loop: the next turn reads it again.
        assert!(!outlasting(&turn(Vec::new())));
        // The same length in a block after the loop, where nothing uses the list.
        let dead = function(vec![(vec![read(), gc(), write(1)], end())]);
        assert!(outlasting(&dead));
        let alive = function(vec![(vec![read(), gc(), write(1), read()], end())]);
        assert!(!outlasting(&alive));
        // Alive at the first collection only.
        let f = function(vec![(vec![read(), gc(), read(), gc(), write(1)], end())]);
        assert!(outlasting(&f));
    }

    /// `for (; k < l.length; k++) { l[k] = ..; allocate } allocate`: the use
    /// that holds the length is after the loop.
    #[test]
    fn a_length_read_in_a_loop_is_pinned_after_it() {
        let f = |after: Vec<_>, last: Operand| {
            let compare = Instruction::ICmp(ICmpOp::Slt, val(1), val(2));
            function(vec![
                (Vec::new(), Terminator::Branch(BlockId(1))),
                (
                    vec![
                        phi(vec![(0, int(0)), (2, val(6))]),
                        (runtime("df.typed_len", list(), Type::I64), Type::I64),
                        (compare, Type::I1),
                    ],
                    branch(3, 2, 3),
                ),
                (
                    vec![
                        write(1),
                        gc(),
                        (Instruction::Add(val(2), int(1)), Type::I64),
                    ],
                    Terminator::Branch(BlockId(1)),
                ),
                (after, Terminator::Return(Some(last))),
            ])
        };
        let pins = |f| pins_and_returned(&f, 2);
        assert_eq!(pins(f(vec![gc()], val(2))), (Pins::After(vec![3]), true));
        assert_eq!(pins(f(vec![gc()], int(0))), (Pins::None, false));
        assert_eq!(pins(f(Vec::new(), val(2))), (Pins::None, true));
    }

    /// Each turn makes a list, and the length goes to the next turn: the list
    /// rooted there is another one.
    #[test]
    fn a_length_of_the_list_of_the_previous_turn_outlasts_it() {
        let make = || {
            (
                runtime("dartforge_gc_test", Vec::new(), Type::Ref),
                Type::Ref,
            )
        };
        let read = |list: u32| {
            let args = vec![(val(list), Type::Ref)];
            (runtime("df.typed_len", args, Type::I64), Type::I64)
        };
        for (next, expected) in [(val(3), true), (int(1), false)] {
            let turn = vec![
                phi(vec![(0, int(0)), (1, next)]),
                make(),
                read(2),
                gc(),
                write(1),
                write(3),
                read(2),
            ];
            let f = function(vec![
                (Vec::new(), Terminator::Branch(BlockId(1))),
                (turn, Terminator::Branch(BlockId(1))),
            ]);
            assert_eq!(outlasts(&f, 3), expected);
        }
    }

    /// A function with two lists read at its start, and a random graph of
    /// blocks without effects, with effects that stop a path, with variables, with
    /// collections, and with `phi`s and returns that depend on the reads.
    fn random_function(random: &mut dyn FnMut(usize) -> usize) -> Function {
        let most = [6, 12, 40][random(3)];
        let count = 3 + random(most);
        let any = |random: &mut dyn FnMut(usize) -> usize| {
            [val(1), val(2), val(5), int(0), int(1)][random(5)].clone()
        };
        let next = |random: &mut dyn FnMut(usize) -> usize, b: usize| {
            // Mostly forwards; the first block has no predecessor.
            if random(8) == 0 {
                1 + random(count - 1)
            } else {
                (b + 1 + random(3)).min(count - 1)
            }
        };
        let mut terminators = Vec::new();
        for b in 0..count {
            let out = if b == count - 1 { 0 } else { random(12) };
            terminators.push(match out {
                0 | 1 if b > 0 => match random(3) {
                    0 => Terminator::Return(None),
                    _ => Terminator::Return(Some(any(random))),
                },
                2 | 3 => Terminator::Branch(BlockId(next(random, b) as u32)),
                _ => {
                    let cond = [3, 6, 7][random(3)];
                    branch(cond, next(random, b) as u32, next(random, b) as u32)
                }
            });
        }
        let successors = |t: &Terminator| match t {
            Terminator::Branch(a) => vec![a.0],
            Terminator::CondBranch {
                then_block,
                else_block,
                ..
            } => vec![then_block.0, else_block.0],
            _ => Vec::new(),
        };
        // The question is only asked in code that something reaches.
        let mut reached = vec![false; count];
        let mut pending = vec![0];
        while let Some(b) = pending.pop() {
            if !std::mem::replace(&mut reached[b], true) {
                pending.extend(successors(&terminators[b]).iter().map(|s| *s as usize));
            }
        }
        for b in (0..count).filter(|b| !reached[*b]) {
            terminators[b] = Terminator::Return(None);
        }
        let mut into = vec![BTreeSet::new(); count];
        for (b, t) in terminators.iter().enumerate() {
            for s in successors(t) {
                into[s as usize].insert(b as u32);
            }
        }
        let made = runtime("dartforge_gc_test", Vec::new(), Type::Ref);
        let length_of = |list: u32| {
            let args = vec![(val(list), Type::Ref)];
            (runtime("df.typed_len", args, Type::I64), Type::I64)
        };
        let mut blocks = Vec::new();
        for (b, terminator) in terminators.into_iter().enumerate() {
            let mut code = Vec::new();
            if b == 0 {
                // 1 and 2 are read from the parameter, 5 from the new list 4.
                code = vec![
                    length_of(0),
                    length_of(0),
                    below(1),
                    (made.clone(), Type::Ref),
                ];
                code.extend([length_of(4), below(2), below(5)]);
            } else {
                if random(2) == 0 && !into[b].is_empty() {
                    code.push(phi(into[b].iter().map(|p| (*p, any(random))).collect()));
                }
                for _ in 0..random(4) {
                    code.push(match random(14) {
                        0 => gc(),
                        1 | 2 => write(1),
                        3 => length_of(0),
                        4 => length_of(4),
                        5 => (
                            Instruction::StoreGlobal {
                                symbol: "g".into(),
                                val: int(1),
                                ty: Type::I64,
                                root: None,
                            },
                            Type::Void,
                        ),
                        6 if random(4) == 0 => (
                            Instruction::Store {
                                ptr: int(8),
                                val: int(1),
                            },
                            Type::Void,
                        ),
                        7 | 8 => (
                            Instruction::CallStatic {
                                symbol: "g".into(),
                                args: Vec::new(),
                                ret_ty: Type::Void,
                            },
                            Type::Void,
                        ),
                        _ => (Instruction::Add(int(1), int(2)), Type::I64),
                    });
                }
            }
            blocks.push((code, terminator));
        }
        function(blocks)
    }

    /// The tree of dominators gives the answers of the walk of every path at each
    /// branch, from the first question on and after some walks.
    #[test]
    fn the_regions_answer_as_the_walk_of_every_path() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut random = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 33) as usize % n
        };
        let frees = |i: &Instruction| collects(i) || matches!(i, Instruction::CallStatic { .. });
        let (mut limited, mut asked, mut pinned, mut free) = (0, 0, 0, 0);
        for round in 0..30_000 {
            let f = random_function(&mut random);
            let types = crate::optimize::operands::function_types(&f);
            let roots = crate::llvm::roots::analyze(&f, &types, &frees, &|_| false);
            for roots in [Some(&roots), None] {
                let mut all = [usize::MAX, 0, 1].map(|patience| {
                    let mut lasting = Lasting::new(&f, &frees, &|_| false);
                    lasting.patience = patience;
                    lasting
                });
                for v in [1, 2, 5, 1] {
                    let [walk, regions, both] =
                        (all.each_mut()).map(|l| l.pins(&f, &types, roots, ValueId(v)));
                    assert_eq!(regions, walk, "round {round}, value {v}: {f:?}");
                    assert_eq!(both, walk, "round {round}, value {v}: {f:?}");
                    match walk.0 {
                        Pins::None => free += 1,
                        _ => pinned += 1,
                    }
                }
                let parts = |d: &Rc<Decided>| d.parts.as_ref().map(|p| p.limit);
                limited += (all[1].decided.values().filter_map(parts))
                    .any(|limit| limit != 0 && limit != NONE) as usize;
                asked += (!all[1].gone.is_empty()) as usize;
            }
        }
        // The functions exercise what they are for.
        for n in [limited, asked, pinned, free] {
            assert!(n > 500, "{limited} {asked} {pinned} {free}");
        }
    }

    /// The answers for the `reads` of `f`, the same whether the branches are
    /// walked or answered by [`Regions`].
    fn answers(f: &Function, roots: Option<&Roots>, reads: &[u32]) -> Vec<(Pins, bool)> {
        let frees = |i: &Instruction| collects(i) || matches!(i, Instruction::CallStatic { .. });
        let types = crate::optimize::operands::function_types(f);
        let mut all = [usize::MAX, 0, 1].map(|patience| {
            let mut lasting = Lasting::new(f, &frees, &|_| false);
            lasting.patience = patience;
            lasting
        });
        let answer = |v: &u32| {
            let [walk, regions, both] =
                (all.each_mut()).map(|l| l.pins(f, &types, roots, ValueId(*v)));
            assert_eq!(regions, walk, "value {v}: {f:?}");
            assert_eq!(both, walk, "value {v}: {f:?}");
            walk
        };
        reads.iter().map(answer).collect()
    }

    /// A random function of nested loops, with branches, more ways out and into
    /// them, and lengths read, added and carried from turn to turn anywhere; and
    /// its reads.
    fn random_loops(random: &mut dyn FnMut(usize) -> usize) -> (Function, Vec<u32>) {
        let most = [8, 20, 40][random(3)];
        let count = 4 + random(most);
        // Where each loop around the block in hand starts.
        let mut open: Vec<usize> = Vec::new();
        let mut next: Vec<Vec<usize>> = Vec::new();
        for b in 0..count {
            let on = (b + 1 + random(2)).min(count - 1);
            if b > 0 && random(3) == 0 {
                open.push(b);
            }
            let any = 1 + random(count - 1);
            next.push(match random(16) {
                _ if b == count - 1 => Vec::new(),
                0 if b > 0 => Vec::new(),
                1 => vec![any, on],
                2..=6 => vec![on],
                7..=11 if !open.is_empty() => {
                    let header = open.pop().expect("a loop is open");
                    match random(4) {
                        0 => vec![header],
                        _ => vec![header, on],
                    }
                }
                _ => vec![on, (on + 1 + random(4)).min(count - 1)],
            });
        }
        next.iter_mut().for_each(|n| n.dedup());
        let terminator = |n: &Vec<usize>, cond: Operand| match n[..] {
            [] => end(),
            [a] => Terminator::Branch(BlockId(a as u32)),
            _ => Terminator::CondBranch {
                cond,
                then_block: BlockId(n[0] as u32),
                else_block: BlockId(n[1] as u32),
            },
        };
        let mut f = function(
            next.iter()
                .map(|n| (Vec::new(), terminator(n, int(0))))
                .collect(),
        );
        let cfg = Cfg::new(&f);
        for b in (0..count).filter(|b| !cfg.reachable(*b)) {
            f.blocks[b].terminator = end();
            next[b].clear();
        }
        // The numbers and the lists defined on every way to each block.
        let mut numbers: Vec<Vec<u32>> = vec![Vec::new(); count];
        let mut lists: Vec<Vec<u32>> = vec![Vec::new(); count];
        let (mut last, mut reads, mut phis) = (0, Vec::new(), Vec::new());
        let one_of = |random: &mut dyn FnMut(usize) -> usize, from: &[u32]| match from.len() {
            0 => int(1),
            _ if random(8) == 0 => int(1),
            // Mostly the last ones, for long chains.
            n => val(from[n - 1 - random(n).min(random(n))]),
        };
        for &b in &cfg.rpo {
            (numbers[b], lists[b]) = match b {
                0 => (Vec::new(), vec![0]),
                _ => (numbers[cfg.idom[b]].clone(), lists[cfg.idom[b]].clone()),
            };
            let mut code: Vec<(ValueId, Instruction, Type)> = Vec::new();
            let mut add = |inst: Instruction, ty: Type| {
                last += 1;
                code.push((ValueId(last), inst, ty));
                last
            };
            let joins = cfg.predecessors[b]
                .iter()
                .filter(|p| cfg.reachable(**p))
                .count();
            if b > 0 && joins > 0 {
                for _ in 0..random(3) {
                    let (inst, ty) = phi(Vec::new());
                    let v = add(inst, ty);
                    phis.push((b, v));
                    numbers[b].push(v);
                }
            }
            for _ in 0..random(4) {
                match random(20) {
                    0 | 1 => {
                        add(collection(), Type::Void);
                    }
                    2 => {
                        let made = runtime("dartforge_gc_test", Vec::new(), Type::Ref);
                        lists[b].push(add(made, Type::Ref));
                    }
                    3..=8 => {
                        let list = lists[b][random(lists[b].len())];
                        let args = vec![(val(list), Type::Ref)];
                        let v = add(runtime("df.typed_len", args, Type::I64), Type::I64);
                        reads.push(v);
                        numbers[b].push(v);
                    }
                    9..=14 => {
                        let (x, y) = (one_of(random, &numbers[b]), one_of(random, &numbers[b]));
                        numbers[b].push(add(Instruction::Add(x, y), Type::I64));
                    }
                    15 if random(6) == 0 => {
                        let store = Instruction::Store {
                            ptr: int(8),
                            val: one_of(random, &numbers[b]),
                        };
                        add(store, Type::Void);
                    }
                    16 if !numbers[b].is_empty() => {
                        let v = numbers[b][random(numbers[b].len())];
                        add(write(v).0, Type::Void);
                    }
                    _ => {
                        let call = Instruction::CallStatic {
                            symbol: "g".into(),
                            args: Vec::new(),
                            ret_ty: Type::Void,
                        };
                        add(call, Type::Void);
                    }
                }
            }
            if next[b].len() > 1 {
                let x = one_of(random, &numbers[b]);
                let test = Instruction::ICmp(ICmpOp::Ult, x, int(3));
                f.blocks[b].terminator = terminator(&next[b], val(add(test, Type::I1)));
            } else if next[b].is_empty() && random(2) == 0 {
                let x = one_of(random, &numbers[b]);
                f.blocks[b].terminator = Terminator::Return(Some(x));
            }
            f.blocks[b].instructions = code;
        }
        for (b, v) in phis {
            let from = cfg.predecessors[b].iter().filter(|p| cfg.reachable(**p));
            let from = from
                .map(|p| (*p as u32, one_of(random, &numbers[*p])))
                .collect();
            let place = (f.blocks[b].instructions.iter_mut()).find(|(x, _, _)| x.0 == v);
            place.expect("the phi is there").1 = phi(from).0;
        }
        (f, reads)
    }

    /// The same for reads inside loops, where the pin may go after the loop.
    #[test]
    fn the_regions_answer_as_the_walk_of_every_path_in_loops() {
        /// Where a region that was not looked at to its end was taken for one
        /// without a collection.
        const WRONG_ONCE: &[u64] = &[0x3792_532e_e8bb_f269];
        let state = std::cell::Cell::new(0);
        let mut random = |n: usize| {
            let mut next: u64 = state.get();
            next ^= next << 13;
            next ^= next >> 7;
            next ^= next << 17;
            state.set(next);
            (next >> 33) as usize % n
        };
        let frees = |i: &Instruction| collects(i) || matches!(i, Instruction::CallStatic { .. });
        let mut kinds = [0; 4];
        for round in 0..WRONG_ONCE.len() + 20_000 {
            if round <= WRONG_ONCE.len() {
                state.set(*WRONG_ONCE.get(round).unwrap_or(&0xd1b5_4a32_d192_ed03));
            }
            let (f, reads) = random_loops(&mut random);
            let types = crate::optimize::operands::function_types(&f);
            let roots = crate::llvm::roots::analyze(&f, &types, &frees, &|_| false);
            for roots in [Some(&roots), None] {
                for (pins, returned) in answers(&f, roots, &reads) {
                    kinds[match pins {
                        Pins::None if returned => 0,
                        Pins::None => 1,
                        Pins::Here => 2,
                        Pins::After(_) => 3,
                    }] += 1;
                }
            }
        }
        // The functions exercise what they are for.
        assert!(kinds.iter().all(|n| *n > 1_000), "{kinds:?}");
    }

    /// Where the pins of the read `v` go, by the definition: the exits of a loop with a
    /// collection after them, and with a path to a use of `v` or of something
    /// computed from it. Every path is followed from each exit by itself.
    fn pins_by_every_path(
        lasting: &mut Lasting,
        f: &Function,
        roots: Option<&Roots>,
        v: u32,
    ) -> Pins {
        let v = ValueId(v);
        let types = crate::optimize::operands::function_types(f);
        let mut asked = lasting.question(f, &types, v);
        if (lasting.fate(f, roots, &asked, (v, lasting.irreducible))).is_some() {
            return Pins::None;
        }
        let home = lasting.definition[&v].0;
        let mut around = lasting.around[home].clone();
        around.sort_by_key(|l| (std::cmp::Reverse(lasting.loops[*l].blocks.len()), *l));
        for l in around {
            asked.place = Place::Loop(l);
            let Some(reached) = lasting.reaches(f, roots, &asked, v, l) else {
                continue;
            };
            let mut seen = HashSet::from([v]);
            let mut pending = vec![v];
            let mut uses = HashSet::new();
            while let Some(v) = pending.pop() {
                uses.extend(lasting.used_in(v));
                let (_, made) = (lasting.look(f, None, &Question::nowhere(), (v, false)))
                    .expect("what the loop reaches goes on");
                pending.extend(made.iter().map(|(x, _)| *x).filter(|x| seen.insert(*x)));
            }
            let inside = lasting.loops[l].blocks.clone();
            let exits: BTreeSet<usize> = (inside.iter())
                .flat_map(|b| &lasting.cfg.successors[*b])
                .copied()
                .filter(|b| !inside.contains(b))
                .collect();
            let mut pinned = Vec::new();
            for exit in exits {
                let mut after = HashSet::new();
                let mut pending = vec![exit];
                while let Some(b) = pending.pop() {
                    if !inside.contains(&b) && after.insert(b) {
                        pending.extend(&lasting.cfg.successors[b]);
                    }
                }
                let used = reached.returned || after.iter().any(|b| uses.contains(b));
                if used && after.iter().any(|b| !lasting.collections[*b].is_empty()) {
                    pinned.push(exit);
                }
            }
            let kept = |exit: &usize| {
                let mut from = lasting.cfg.predecessors[*exit].iter();
                from.all(|p| inside.contains(p)) && lasting.tree.dominates(home, *exit)
            };
            if !pinned.is_empty() && pinned.iter().all(kept) {
                return Pins::After(pinned);
            }
        }
        Pins::Here
    }

    /// The exits that need a pin are searched together. In the first functions a
    /// faster search took an exit without a use after it, or lost one with a use.
    #[test]
    fn the_pins_after_a_loop_are_those_of_every_path() {
        const WRONG_ONCE: &[u64] = &[
            0x1def_c718_3c33_2b06,
            0x2232_6fb3_061f_7316,
            0x27f1_de69_1c0a_57ca,
            0x2bf5_09b4_aa35_0224,
            0x02ed_f22f_cc04_aa7d,
            0x3abf_7dcd_1e0d_4d75,
            0x3e93_45a0_decf_5d22,
            0x404f_2afa_0934_d90b,
            0x42db_5c91_b3c1_6b9e,
            0x47fe_026e_c3a1_e4c2,
            0x544a_9ebc_8da1_4570,
            0x5620_7aa8_2c9c_dcdc,
            0x622c_7070_39e5_99b5,
            0x709c_61b0_cc1c_05d3,
            0x725a_813e_175e_182d,
            0x74a2_a259_53c5_a2e7,
            0x7d14_05bc_3459_03ce,
            0x88f8_f2b3_e575_7e20,
            0x08c8_c7f0_3991_c004,
            0x9a16_52de_266d_62d2,
            0x9acd_b73b_8701_d39c,
            0x9c3f_7021_26be_5c0e,
            0xa776_8b90_608e_5b2b,
            0xa96a_02fd_baf1_991f,
            0xb798_cb31_2fdb_8d46,
            0xc0a1_d9e5_a538_40a3,
            0xe0e6_6d0f_5fdc_ba32,
            0xf220_a931_78da_455f,
            0xf93e_0635_f227_4a02,
        ];
        let frees = |i: &Instruction| collects(i) || matches!(i, Instruction::CallStatic { .. });
        let state = std::cell::Cell::new(0);
        let mut random = |n: usize| {
            let mut next: u64 = state.get();
            next ^= next << 13;
            next ^= next >> 7;
            next ^= next << 17;
            state.set(next);
            (next >> 33) as usize % n
        };
        let mut after = 0;
        for round in 0..WRONG_ONCE.len() + 20_000 {
            if round <= WRONG_ONCE.len() {
                state.set(*WRONG_ONCE.get(round).unwrap_or(&0x9e37_79b9_7f4a_7c15));
            }
            let (f, reads) = random_loops(&mut random);
            let types = crate::optimize::operands::function_types(&f);
            let roots = crate::llvm::roots::analyze(&f, &types, &frees, &|_| false);
            for roots in [Some(&roots), None] {
                let mut lasting = Lasting::new(&f, &frees, &|_| false);
                for v in &reads {
                    let (found, _) = lasting.pins(&f, &types, roots, ValueId(*v));
                    let expected = pins_by_every_path(&mut lasting, &f, roots, *v);
                    after += matches!(found, Pins::After(_)) as usize;
                    assert_eq!(found, expected, "value {v}, round {round}: {f:?}");
                }
            }
        }
        // The functions exercise what they are for.
        assert!(after > 1_000, "{after}");
    }

    /// A `phi` that nothing reads is no use of the length: found by
    /// [`random_loops`] in the walk of the ways out of a loop.
    #[test]
    fn a_choice_that_nothing_reads_is_no_use_after_the_loop() {
        let one = || (Instruction::Add(int(1), int(1)), Type::I64);
        let call = || {
            let call = Instruction::CallStatic {
                symbol: "g".into(),
                args: Vec::new(),
                ret_ty: Type::Void,
            };
            (call, Type::Void)
        };
        let asked = |after: Vec<(Instruction, Type)>| {
            let mut last = vec![phi(vec![(2, val(4)), (3, val(7))])];
            last.extend(after);
            let f = function(vec![
                (Vec::new(), Terminator::Branch(BlockId(1))),
                (vec![read(), gc(), below(1)], branch(3, 2, 3)),
                (vec![one(), call()], Terminator::Branch(BlockId(4))),
                (vec![read(), one(), below(7)], branch(8, 1, 4)),
                (last, end()),
            ]);
            let types = crate::optimize::operands::function_types(&f);
            let roots = crate::llvm::roots::analyze(&f, &types, &collects, &|_| false);
            answers(&f, Some(&roots), &[1])
        };
        assert_eq!(asked(Vec::new()), [(Pins::Here, false)]);
        assert_eq!(asked(vec![write(9)]), [(Pins::After(vec![2]), false)]);
    }

    /// A function made block by block, with the reads to ask about.
    #[derive(Default)]
    struct Shape {
        blocks: Vec<(Vec<(Instruction, Type)>, Terminator)>,
        /// The number of the last instruction.
        last: u32,
        reads: Vec<u32>,
    }

    impl Shape {
        /// The number of the next block.
        fn next(&self) -> u32 {
            self.blocks.len() as u32
        }

        fn block(&mut self, code: Vec<(Instruction, Type)>, terminator: Terminator) {
            for (inst, _) in &code {
                self.last += 1;
                if matches!(inst, Instruction::CallRuntime { name, .. } if name == "df.typed_len") {
                    self.reads.push(self.last);
                }
            }
            self.blocks.push((code, terminator));
        }

        /// `depth` loops, one inside the other, that read the length at each turn;
        /// `sum` is added to in the innermost one, `leaves` says that it has a
        /// `break`, and `collects` that a collection follows each loop. Gives the
        /// number of the sum after them.
        fn nest(&mut self, depth: u32, sum: Operand, leaves: bool, collects: bool) -> Operand {
            let (header, before) = (self.next(), self.next() - 1);
            // The phi of the counter, that of the sum, the length and the test.
            let first = self.last + 1;
            self.block(Vec::new(), end());
            self.last += 4;
            self.reads.push(first + 2);
            let mut code = vec![(Instruction::Add(val(first), int(1)), Type::I64)];
            let next = self.last + 1;
            let mut out = Vec::new();
            let added = if depth > 1 {
                self.block(code, Terminator::Branch(BlockId(header + 2)));
                self.nest(depth - 1, val(first + 1), leaves, collects)
            } else {
                code.push((Instruction::Add(val(first + 1), val(first + 2)), Type::I64));
                if leaves {
                    code.push(below(next + 1));
                    self.block(code, branch(next + 2, header + 2, header + 3));
                    out.push(header + 1);
                    self.block(Vec::new(), Terminator::Branch(BlockId(header)));
                } else {
                    self.block(code, Terminator::Branch(BlockId(header)));
                }
                val(next + 1)
            };
            let latch = self.next() - 1;
            if let Terminator::Branch(to) = &mut self.blocks[latch as usize].1 {
                *to = BlockId(header);
            }
            let after = self.next();
            self.blocks[header as usize] = (
                vec![
                    phi(vec![(before, int(0)), (latch, val(next))]),
                    phi(vec![(before, sum), (latch, added.clone())]),
                    read(),
                    (
                        Instruction::ICmp(ICmpOp::Slt, val(first), val(first + 2)),
                        Type::I1,
                    ),
                ],
                branch(first + 3, header + 1, after),
            );
            let mut from = vec![(header, val(first + 1))];
            from.extend(out.iter().map(|b| (*b, added.clone())));
            let result = self.last + 1;
            let mut code = vec![phi(from)];
            if collects {
                code.push(gc());
            }
            self.block(code, Terminator::Branch(BlockId(after + 1)));
            val(result)
        }
    }

    /// The kinds of function whose time could grow faster than their size.
    #[derive(Clone, Copy, Debug)]
    enum Kind {
        /// A branch at each step: the other arm stops, returns, or goes to an exit
        /// that all the steps share; and whether it is the second one.
        Branches(u8, bool),
        /// One loop with a way out at each step.
        Breaks,
        /// The sum of a length read at each step.
        Sum,
        /// Loops of this depth one after the other; whether the innermost one has
        /// a `break`, whether a collection follows each loop, and whether the sum
        /// goes from each one to the next.
        Loops(u32, bool, bool, bool),
        /// The same loops, of depth 1, inside another one.
        Inside,
        /// Loops one after the other, each with an effect in one arm and a way to
        /// return.
        Guards,
    }

    fn shape(kind: Kind, size: u32) -> Shape {
        let nothing = || (Instruction::Add(int(1), int(2)), Type::I64);
        let effect = || {
            let effect = Instruction::StoreGlobal {
                symbol: "g".into(),
                val: int(1),
                ty: Type::I64,
                root: None,
            };
            (effect, Type::Void)
        };
        let mut s = Shape::default();
        s.block(vec![nothing()], Terminator::Branch(BlockId(1)));
        let steps = size / 2;
        let shared = 2 * steps + 1;
        let mut sum = int(0);
        match kind {
            Kind::Branches(other, second) => {
                for k in 0..steps {
                    let (at, v) = (s.next(), s.last + 1);
                    let (out, on) = (at + 1, if k + 1 == steps { shared + 1 } else { at + 2 });
                    let next = match second {
                        true => branch(v + 1, on, out),
                        false => branch(v + 1, out, on),
                    };
                    s.block(vec![read(), below(v)], next);
                    let (code, next) = match other {
                        0 => (effect(), end()),
                        1 => (nothing(), Terminator::Return(Some(int(i64::from(k))))),
                        _ => (nothing(), Terminator::Branch(BlockId(shared))),
                    };
                    s.block(vec![code], next);
                }
                s.block(vec![read()], end());
            }
            Kind::Breaks => {
                for k in 0..steps {
                    let (at, v) = (s.next(), s.last + 1);
                    let on = if k + 1 == steps { 1 } else { at + 2 };
                    s.block(vec![read(), below(v)], branch(v + 1, at + 1, on));
                    s.block(vec![nothing()], Terminator::Branch(BlockId(shared)));
                }
            }
            Kind::Sum => {
                while s.next() < size {
                    let (at, v) = (s.next(), s.last + 1);
                    let add = (Instruction::Add(sum, val(v)), Type::I64);
                    s.block(vec![read(), add, below(1)], branch(v + 2, at + 1, at + 2));
                    s.block(vec![effect()], end());
                    sum = val(v + 1);
                }
            }
            Kind::Loops(depth, leaves, collects, carries) => {
                while s.next() < size {
                    let from = if carries { sum } else { int(0) };
                    sum = s.nest(depth, from, leaves, collects);
                }
            }
            Kind::Guards => {
                while s.next() < size {
                    let (at, v) = (s.next(), s.last + 1);
                    let to = |k: u32| Terminator::Branch(BlockId(at + k));
                    // The length comes from a call in one arm.
                    let count = phi(vec![(at - 1, int(0)), (at + 6, val(v + 7))]);
                    s.block(
                        vec![count, read(), below(v + 1)],
                        branch(v + 2, at + 1, at + 3),
                    );
                    s.block(vec![effect()], to(2));
                    s.block(vec![nothing()], to(3));
                    let length = phi(vec![(at, val(v + 1)), (at + 2, val(v + 4))]);
                    let test = Instruction::ICmp(ICmpOp::Slt, val(v), val(v + 5));
                    s.block(
                        vec![length, (test, Type::I1)],
                        branch(v + 6, at + 4, at + 7),
                    );
                    let next = (Instruction::Add(val(v), int(1)), Type::I64);
                    s.block(
                        vec![next, read(), below(v + 8)],
                        branch(v + 9, at + 5, at + 6),
                    );
                    s.block(vec![nothing()], Terminator::Return(Some(int(0))));
                    s.block(vec![gc()], to(0));
                    s.block(vec![nothing()], to(8));
                }
            }
            Kind::Inside => {
                s.block(vec![nothing(), read(), below(3)], end());
                while s.next() < size {
                    s.nest(1, int(0), true, true);
                }
                let last = s.next();
                s.block(Vec::new(), Terminator::Branch(BlockId(1)));
                s.blocks[1].1 = branch(4, 2, last + 1);
            }
        }
        s.block(vec![gc()], Terminator::Return(Some(sum)));
        s
    }

    /// What the analysis looks at for the reads of a function, for each block of
    /// it, and how many need a pin after a loop.
    fn steps_of(kind: Kind, size: u32, rooted: bool) -> (f64, usize) {
        let shape = shape(kind, size);
        let f = function(shape.blocks);
        let types = crate::optimize::operands::function_types(&f);
        let roots = crate::llvm::roots::analyze(&f, &types, &collects, &|_| false);
        STEPS.set(0);
        let mut lasting = Lasting::new(&f, &collects, &|_| false);
        let mut ask = |v: &u32| {
            let roots = rooted.then_some(&roots);
            matches!(
                lasting.pins(&f, &types, roots, ValueId(*v)).0,
                Pins::After(_)
            )
        };
        let after = shape.reads.iter().filter(|v| ask(v)).count();
        (STEPS.get() as f64 / f.blocks.len() as f64, after)
    }

    /// The time grows in proportion to the function: the same shape with 4 and with
    /// 16 times the blocks takes as many steps for each block, and few. What
    /// makes them more is the depth of the loops, since the question is asked
    /// again for each one around the read.
    #[test]
    fn the_steps_for_each_block_are_the_same_in_a_longer_function() {
        let mut kinds = vec![
            (Kind::Breaks, 48.0),
            (Kind::Sum, 48.0),
            (Kind::Inside, 48.0),
            (Kind::Guards, 64.0),
        ];
        for other in 0..3 {
            kinds.extend([false, true].map(|second| (Kind::Branches(other, second), 48.0)));
        }
        for (depth, most) in [(1, 48.0), (3, 64.0), (8, 192.0)] {
            for (leaves, collects) in [(false, false), (false, true), (true, true)] {
                kinds
                    .extend([false, true].map(|c| (Kind::Loops(depth, leaves, collects, c), most)));
            }
        }
        let mut pinned = 0;
        for (kind, most) in kinds {
            for rooted in [false, true] {
                let [one, four, sixteen] = [500, 2_000, 8_000].map(|n| steps_of(kind, n, rooted));
                let steps = (one.0, four.0, sixteen.0);
                assert!(
                    four.0 < 1.05 * one.0 && sixteen.0 < 1.05 * one.0 && sixteen.0 < most,
                    "{kind:?}, {rooted}: {steps:?}"
                );
                pinned += (sixteen.1 > 0) as usize;
            }
        }
        assert!(pinned >= 12, "{pinned}");
    }

    #[test]
    fn an_address_that_loses_its_owner_is_found() {
        let address = || (runtime("df.typed_data", list(), Type::I64), Type::I64);
        let f = function(vec![(vec![address(), (load(1), Type::I64)], end())]);
        assert_eq!(lost_address(&f), None);
        // In a `phi`, through another operation, out of the function, written
        // to memory, given to a helper nobody checked, and without an owner.
        for lost in [
            vec![address(), phi(vec![(0, val(1))])],
            vec![address(), (Instruction::And(val(1), int(-8)), Type::I64)],
            vec![address(), write(1)],
            vec![
                address(),
                (
                    runtime("df.any_helper", vec![(val(1), Type::I64)], Type::I64),
                    Type::I64,
                ),
            ],
            vec![(
                runtime("df.typed_data", vec![(int(8), Type::I64)], Type::I64),
                Type::I64,
            )],
        ] {
            let f = function(vec![(lost, end())]);
            assert!(lost_address(&f).is_some(), "{f:?}");
        }
        let f = function(vec![(vec![address()], Terminator::Return(Some(val(1))))]);
        assert!(lost_address(&f).is_some());
    }
}
