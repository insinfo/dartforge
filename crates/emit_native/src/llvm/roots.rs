//! Placement of the collector roots (G1, docs/NATIVO-PLANO.md §6.5) by
//! liveness: only a `Ref` value live at a collection point needs to be in the
//! roots frame, and two values that are never live together share the
//! same slot (Julia's root placement pass does the same).
//!
//! * A **collection point** is every instruction that may allocate (a Dart call, a call to
//!   an allocating runtime function, a box, a boxing conversion, a string constant…),
//!   decided by the emitter (`may_collect`), plus the `throw` and the end of a
//!   block that converts the entry of a `phi` (the conversion may box).
//! * **Rooted** is a value live at the ENTRY of a collection point —
//!   its operands included: the runtime relies on the caller to keep
//!   the arguments alive during the call (`dartforge_string_concat` allocates
//!   the result while reading both strings).
//! * Two rooted values **interfere** when one is live at the
//!   definition of the other: the `store` of the definition overwrites the slot, and the
//!   live value would lose its root. Parameters interfere with each other and with what
//!   is live at the entry; the `phi`s of a block, with each other and with what is live
//!   at its start.
//! * An address into an object (`crate::derived`) is no reference, but each of
//!   its uses is also one of the object: whatever points into it, it lives.
//! * The `alloca`s of type `Ref` (mutable locals, G2) keep their own
//!   slot: the slot follows each write.
//!
//! A slot keeps, between uses, a value that already died — still a valid handle,
//! because it was rooted, and the collector would mark it (a loop variable kept the
//! whole tree of the previous iteration alive while the next one was built). So the
//! slot that may hold such a value and that no live value occupies is zeroed before
//! the next collection point ([`Roots::clear_at`]), and in a function where that takes
//! too many writes also where two paths meet ([`Roots::clear_at_entry`]).

use crate::hir::*;
use crate::lower::async_sm::{successors, terminator_uses, uses_of};
use std::collections::HashMap;
use std::ops::Range;

/// A set of `Ref` values (dense indices), or of slots. In a long function it holds a few
/// of thousands (the elements of a literal live one by one), and there is one of these
/// per block: the elements in order, until the bits of all take no more than they do.
#[derive(Clone)]
struct Set {
    /// How many indices there are.
    n: usize,
    /// The elements, in ascending order, while there are no `bits`.
    few: Vec<u32>,
    bits: Vec<u64>,
}

impl Set {
    fn empty(n: usize) -> Self {
        Set {
            n,
            few: Vec::new(),
            bits: Vec::new(),
        }
    }
    fn has(&self, i: usize) -> bool {
        match self.bits.get(i / 64) {
            Some(word) => word >> (i % 64) & 1 == 1,
            None => self.few.binary_search(&(i as u32)).is_ok(),
        }
    }
    fn by(&mut self, i: usize) {
        if let Some(word) = self.bits.get_mut(i / 64) {
            *word |= 1 << (i % 64);
        } else if let Err(at) = self.few.binary_search(&(i as u32)) {
            self.few.insert(at, i as u32);
            self.limit();
        }
    }
    fn take_out(&mut self, i: usize) {
        if let Some(word) = self.bits.get_mut(i / 64) {
            *word &= !(1 << (i % 64));
        } else if let Ok(at) = self.few.binary_search(&(i as u32)) {
            self.few.remove(at);
        }
    }
    /// Goes to the bits when the elements take as much as they would.
    fn limit(&mut self) {
        if self.few.len() > self.n / 32 {
            self.bits = bits(self.n, &std::mem::take(&mut self.few));
        }
    }
    fn join_set(&mut self, o: &Set) {
        if o.bits.is_empty() && (!self.bits.is_empty() || o.few.len() <= 4) {
            o.few.iter().for_each(|&i| self.by(i as usize));
            return;
        }
        if self.bits.is_empty() && o.bits.is_empty() {
            let mine = std::mem::take(&mut self.few);
            let mut theirs = o.few.iter().copied().peekable();
            self.few.reserve(mine.len() + o.few.len());
            for i in mine {
                while let Some(before) = theirs.next_if(|&t| t < i) {
                    self.few.push(before);
                }
                theirs.next_if_eq(&i);
                self.few.push(i);
            }
            self.few.extend(theirs);
            self.limit();
            return;
        }
        if self.bits.is_empty() {
            self.bits = bits(self.n, &std::mem::take(&mut self.few));
        }
        for (a, b) in self.bits.iter_mut().zip(&o.bits) {
            *a |= b;
        }
    }
    /// The elements in ascending order, which keeps the coloring of the slots
    /// deterministic.
    fn elements(&self) -> impl Iterator<Item = usize> + '_ {
        let few = self.few.iter().map(|&i| i as usize);
        few.chain(self.bits.iter().enumerate().flat_map(|(k, &w)| {
            let mut remaining = w;
            std::iter::from_fn(move || {
                if remaining == 0 {
                    return None;
                }
                let bit = remaining.trailing_zeros() as usize;
                remaining &= remaining - 1;
                Some(k * 64 + bit)
            })
        }))
    }
}

impl PartialEq for Set {
    fn eq(&self, o: &Self) -> bool {
        if self.bits.is_empty() == o.bits.is_empty() {
            self.few == o.few && self.bits == o.bits
        } else {
            self.elements().eq(o.elements())
        }
    }
}

/// The elements as the bits of `n`, one word at least.
fn bits(n: usize, elements: &[u32]) -> Vec<u64> {
    let mut bits = vec![0; n.div_ceil(64).max(1)];
    for &i in elements {
        bits[i as usize / 64] |= 1 << (i % 64);
    }
    bits
}

/// The values that one value interferes with, which come in any order and once or twice
/// each: a list of them, until the bits of all take no more than it.
#[derive(Clone, Default)]
struct Neighbors {
    few: Vec<u32>,
    bits: Vec<u64>,
}

impl Neighbors {
    fn add(&mut self, i: usize, n: usize) {
        if let Some(word) = self.bits.get_mut(i / 64) {
            *word |= 1 << (i % 64);
            return;
        }
        self.few.push(i as u32);
        if self.few.len() > n / 32 {
            self.bits = bits(n, &std::mem::take(&mut self.few));
        }
    }
    fn for_each(&self, mut f: impl FnMut(usize)) {
        self.few.iter().for_each(|&i| f(i as usize));
        for (k, &word) in self.bits.iter().enumerate() {
            let mut remaining = word;
            while remaining != 0 {
                f(k * 64 + remaining.trailing_zeros() as usize);
                remaining &= remaining - 1;
            }
        }
    }
}

/// The result of the roots analysis of a function.
#[derive(Default)]
pub struct Roots {
    /// The slots of the frame: `Ref` `alloca`s with their own slot, then the
    /// rooted SSA values, with a shared slot when they do not interfere.
    pub slots: HashMap<ValueId, usize>,
    /// The rooted SSA values (live at the entry of some collection
    /// point), in definition order.
    pub rooted_set: Vec<ValueId>,
    /// For each instruction that is a collection point, the `Ref` SSA values live
    /// at its entry (operands included: the runtime relies on the caller
    /// to keep them alive during the call).
    pub live_at: HashMap<ValueId, Vec<ValueId>>,
    /// The same for the collection point at the end of a block (the `throw`, the
    /// conversions of `phi` entries).
    pub live_at_end: HashMap<BlockId, Vec<ValueId>>,
    /// The rooted values live at the entry of each block (after its
    /// `phi`s); only the blocks that have any.
    pub live_at_entry_set: HashMap<BlockId, Vec<ValueId>>,
    /// The shared slots to zero before each collection point: the slot may
    /// still hold a value that died since it was written, and no value live at
    /// the point is in it. Without the zeroing, the collector would mark the dead
    /// value (a whole tree that a loop variable held the previous iteration)
    /// until the slot was reused or the frame closed. Each range is one write; one of
    /// many slots may go over empty ones, never over that of a live value.
    pub clear_at: HashMap<ValueId, Vec<Range<usize>>>,
    /// The same for the collection point at the end of a block.
    pub clear_at_end: HashMap<BlockId, Vec<Range<usize>>>,
    /// The same at the entry of a block, after its `phi`s and their roots. Only in a
    /// function with too many writes without it ([`dead_slots`]).
    pub clear_at_entry: HashMap<BlockId, Vec<Range<usize>>>,
}

/// The full analysis: the slots (the shadow stack) and the liveness at each
/// collection point (roots by maps,
/// docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md §14.8).
pub fn analyze(
    func: &Function,
    types: &HashMap<ValueId, Type>,
    may_collect: &dyn Fn(&Instruction) -> bool,
    phi_converting_blocks: &dyn Fn(BlockId) -> bool,
) -> Roots {
    analyze_with(func, types, may_collect, phi_converting_blocks, &|_| false)
}

/// [`analyze`] with the call rooting its own arguments:
/// `callee_roots(i)` says that collection point `i` is a call to a
/// Dart function with its own roots frame, without an allocating conversion between
/// the operands and the call. The callee puts in its frame the
/// parameter it still uses after one of its collection points; what only
/// lives until the call needs no root in the caller (the collector does not move
/// objects). There only what lives AFTER the call stays rooted. The runtime
/// still relies on the caller ([`analyze`]): its functions read the
/// arguments after allocating.
pub fn analyze_with(
    func: &Function,
    types: &HashMap<ValueId, Type>,
    may_collect: &dyn Fn(&Instruction) -> bool,
    phi_converting_blocks: &dyn Fn(BlockId) -> bool,
    callee_roots: &dyn Fn(&Instruction) -> bool,
) -> Roots {
    analyze_with_options(
        func,
        types,
        may_collect,
        phi_converting_blocks,
        callee_roots,
        &Options::default(),
    )
}

/// What [`analyze_with_options`] may leave out of the frame.
#[derive(Default)]
pub struct Options<'a> {
    /// The instructions whose value the collector never frees nor moves (a
    /// text of the static image): no root, no slot.
    pub immortal: Option<&'a dyn Fn(&Instruction) -> bool>,
    /// Zero the slots of dead values ([`Roots::clear_at`]) only at the
    /// collection points of blocks inside a cycle of the control flow, where a
    /// dead value can accumulate (a loop variable keeping the whole tree of the
    /// previous iteration). Elsewhere it stays in its slot until the slot is
    /// written again or the frame closes: more memory held, never a dangling
    /// root (the slot stays a root, which the collector reads and updates).
    pub clear_in_loops_only: bool,
}

/// [`analyze_with`] with [`Options`].
pub fn analyze_with_options(
    func: &Function,
    types: &HashMap<ValueId, Type>,
    may_collect: &dyn Fn(&Instruction) -> bool,
    phi_converting_blocks: &dyn Fn(BlockId) -> bool,
    callee_roots: &dyn Fn(&Instruction) -> bool,
    options: &Options<'_>,
) -> Roots {
    let mut slots = HashMap::new();
    for block in &func.blocks {
        for (vid, inst, _) in &block.instructions {
            if matches!(inst, Instruction::Alloca(Type::Ref)) {
                let n = slots.len();
                slots.insert(*vid, n);
            }
        }
    }
    let base = slots.len();

    // The candidate `Ref` SSA values, in definition order (the IR comes out
    // deterministic): parameters, then the instructions.
    let mut candidates: Vec<ValueId> = Vec::new();
    for (vid, _, ty) in &func.params {
        if *ty == Type::Ref {
            candidates.push(*vid);
        }
    }
    for block in &func.blocks {
        for (vid, inst, _) in &block.instructions {
            if types.get(vid) == Some(&Type::Ref)
                && !matches!(
                    inst,
                    Instruction::Const(Constant::Null) | Instruction::Alloca(_)
                )
                && !options.immortal.is_some_and(|f| f(inst))
            {
                candidates.push(*vid);
            }
        }
    }
    if candidates.is_empty() {
        return Roots {
            slots,
            ..Roots::default()
        };
    }
    let index: HashMap<ValueId, usize> = candidates
        .iter()
        .enumerate()
        .map(|(i, v)| (*v, i))
        .collect();
    let n = candidates.len();
    let idx = |v: &ValueId| index.get(v).copied();
    let owners = crate::derived::owners(func);
    // The candidate that a use of `v` keeps alive: `v` itself, or the owner of
    // the address `v`.
    let used = |v: &ValueId| idx(v).or_else(|| idx(owners.get(v)?));

    let position: HashMap<BlockId, usize> = func
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (b.id, i))
        .collect();
    // What each block reads from each predecessor through its `phi`s.
    let mut phi_uses: HashMap<(BlockId, BlockId), Vec<usize>> = HashMap::new();
    let mut phi_defs: Vec<Vec<usize>> = vec![Vec::new(); func.blocks.len()];
    for (bi, block) in func.blocks.iter().enumerate() {
        for (vid, inst, _) in &block.instructions {
            let Instruction::Phi { incoming, .. } = inst else {
                continue;
            };
            if let Some(i) = idx(vid) {
                phi_defs[bi].push(i);
            }
            for (origin, op) in incoming {
                if let Operand::Val(v) = op
                    && let Some(i) = used(v)
                {
                    phi_uses.entry((*origin, block.id)).or_default().push(i);
                }
            }
        }
    }

    // Liveness per block (fixpoint), from back to front.
    let live_at_exit_set = |b: usize, entry: &[Set]| -> Set {
        let mut s = Set::empty(n);
        let block = &func.blocks[b];
        for succ in successors(&block.terminator) {
            let Some(&p) = position.get(&succ) else {
                continue;
            };
            // What the `phi`s of the successor define is not live here, unless
            // something else reads it.
            if phi_defs[p].is_empty() {
                s.join_set(&entry[p]);
            } else {
                let mut e = entry[p].clone();
                for &d in &phi_defs[p] {
                    e.take_out(d);
                }
                s.join_set(&e);
            }
            if let Some(u) = phi_uses.get(&(block.id, succ)) {
                for &i in u {
                    s.by(i);
                }
            }
        }
        s
    };
    // What is live before the instruction, from what is live after it.
    let step_back = |live_set: &mut Set, vid: &ValueId, inst: &Instruction| {
        if let Some(d) = idx(vid) {
            live_set.take_out(d);
        }
        for v in uses_of(inst) {
            if let Some(i) = used(&v) {
                live_set.by(i);
            }
        }
    };
    let before_terminator = |live_set: &mut Set, block: &BasicBlock| {
        for v in terminator_uses(&block.terminator) {
            if let Some(i) = used(&v) {
                live_set.by(i);
            }
        }
    };
    // What is live at the entry of the block (after the `phi`s, which are not uses).
    // The set changes in place, here and in the walk below: a copy per instruction was
    // quadratic in a function with tens of thousands of `Ref` values
    // (`regress/regress41983`, `corpus/native/122`).
    let live_at_entry = |b: usize, mut live_set: Set| -> Set {
        let block = &func.blocks[b];
        before_terminator(&mut live_set, block);
        for (vid, inst, _) in block.instructions.iter().rev() {
            if !matches!(inst, Instruction::Phi { .. }) {
                step_back(&mut live_set, vid, inst);
            }
        }
        live_set
    };
    let nb = func.blocks.len();
    let mut entry = vec![Set::empty(n); nb];
    let flow = Flow::new(func, &position);
    to_fixpoint(flow.after.iter().copied(), &flow.from, |b| {
        let exit = live_at_exit_set(b, &entry);
        let e = live_at_entry(b, exit);
        let changed = e != entry[b];
        entry[b] = e;
        changed
    });

    // The rooted values and the interferences.
    let mut rooted = Set::empty(n);
    let mut interfere = vec![Neighbors::default(); n];
    let mark = |a: usize, live_set: &Set, interfere: &mut Vec<Neighbors>| {
        for b in live_set.elements() {
            if b != a {
                interfere[a].add(b, n);
                interfere[b].add(a, n);
            }
        }
    };
    // Each collection point, with the values live at its entry: all of them are rooted.
    let mut r = Roots::default();
    let root = |live_set: &Set, rooted: &mut Set| -> Vec<ValueId> {
        rooted.join_set(live_set);
        live_set.elements().map(|i| candidates[i]).collect()
    };
    for (b, definitions) in phi_defs.iter().enumerate() {
        let block = &func.blocks[b];
        let mut live_set = live_at_exit_set(b, &entry);
        before_terminator(&mut live_set, block);
        // The `throw` and the `phi` conversions at the end of the block.
        if matches!(block.terminator, Terminator::Throw(_)) || phi_converting_blocks(block.id) {
            r.live_at_end.insert(block.id, root(&live_set, &mut rooted));
        }
        for (vid, inst, _) in block.instructions.iter().rev() {
            if matches!(inst, Instruction::Phi { .. }) {
                continue;
            }
            let d = idx(vid);
            let collects = may_collect(inst);
            let by_callee = collects && callee_roots(inst);
            if let Some(d) = d {
                mark(d, &live_set, &mut interfere);
            }
            if by_callee {
                let mut after = live_set.clone();
                if let Some(d) = d {
                    after.take_out(d);
                }
                r.live_at.insert(*vid, root(&after, &mut rooted));
            }
            step_back(&mut live_set, vid, inst);
            if collects && !by_callee {
                r.live_at.insert(*vid, root(&live_set, &mut rooted));
            }
        }
        // The `phi`s of the block: defined together at its start.
        for &d in definitions {
            live_set.by(d);
        }
        for &d in definitions {
            mark(d, &live_set, &mut interfere);
        }
    }
    // The parameters: defined together at the entry.
    if !func.blocks.is_empty() {
        let mut live_set = entry[0].clone();
        let params: Vec<usize> = func.params.iter().filter_map(|(v, _, _)| idx(v)).collect();
        for &p in &params {
            live_set.by(p);
        }
        for &p in &params {
            mark(p, &live_set, &mut interfere);
        }
    }

    // Colors: the smallest free slot among the already colored neighbors.
    let mut color: Vec<Option<usize>> = vec![None; n];
    for a in 0..n {
        if !rooted.has(a) {
            continue;
        }
        let mut occupied: Vec<bool> = Vec::new();
        interfere[a].for_each(|b| {
            if let Some(c) = color[b] {
                if occupied.len() <= c {
                    occupied.resize(c + 1, false);
                }
                occupied[c] = true;
            }
        });
        let c = occupied.iter().position(|&o| !o).unwrap_or(occupied.len());
        color[a] = Some(c);
        slots.insert(candidates[a], base + c);
    }
    let values = |c: &Set| -> Vec<ValueId> {
        c.elements()
            .filter(|&i| rooted.has(i))
            .map(|i| candidates[i])
            .collect()
    };
    r.slots = slots;
    r.rooted_set = values(&rooted);
    for (b, e) in entry.iter().enumerate() {
        let v = values(e);
        if !v.is_empty() {
            r.live_at_entry_set.insert(func.blocks[b].id, v);
        }
    }
    let most_writes = 4 * r.rooted_set.len() + 1024;
    dead_slots(
        func,
        &position,
        options.clear_in_loops_only,
        most_writes,
        &mut r,
    );
    r
}

/// The blocks inside a cycle of the control flow (a strongly connected component
/// with more than one block, or a block that branches to itself), by index.
fn blocks_in_cycles(func: &Function, position: &HashMap<BlockId, usize>) -> Vec<bool> {
    let nb = func.blocks.len();
    let succ: Vec<Vec<usize>> = func
        .blocks
        .iter()
        .map(|b| {
            successors(&b.terminator)
                .iter()
                .filter_map(|s| position.get(s).copied())
                .collect()
        })
        .collect();
    // Tarjan's algorithm, iterative.
    let mut index = vec![usize::MAX; nb];
    let mut low = vec![0usize; nb];
    let mut on_stack = vec![false; nb];
    let mut stack: Vec<usize> = Vec::new();
    let mut in_cycle = vec![false; nb];
    let mut next = 0usize;
    for root in 0..nb {
        if index[root] != usize::MAX {
            continue;
        }
        let mut work: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on_stack[root] = true;
        while let Some(top) = work.last_mut() {
            let v = top.0;
            if top.1 < succ[v].len() {
                let w = succ[v][top.1];
                top.1 += 1;
                if w == v {
                    in_cycle[v] = true;
                }
                if index[w] == usize::MAX {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    work.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                work.pop();
                if let Some(&(parent, _)) = work.last() {
                    low[parent] = low[parent].min(low[v]);
                }
                if low[v] == index[v] {
                    let mut component = Vec::new();
                    while let Some(w) = stack.pop() {
                        on_stack[w] = false;
                        component.push(w);
                        if w == v {
                            break;
                        }
                    }
                    if component.len() > 1 {
                        for w in component {
                            in_cycle[w] = true;
                        }
                    }
                }
            }
        }
    }
    in_cycle
}

/// The edges between the blocks of a function, by position, and an order of all of them.
struct Flow {
    to: Vec<Vec<usize>>,
    from: Vec<Vec<usize>>,
    /// Each block after those it goes to, but for the edges back to a loop: what a
    /// block needs from the next ones is there in the first round, wherever the text
    /// has them.
    after: Vec<usize>,
}

impl Flow {
    fn new(func: &Function, position: &HashMap<BlockId, usize>) -> Flow {
        let n = func.blocks.len();
        let to: Vec<Vec<usize>> = (func.blocks.iter())
            .map(|b| {
                (successors(&b.terminator).iter())
                    .filter_map(|s| position.get(s).copied())
                    .collect()
            })
            .collect();
        let mut from = vec![Vec::new(); n];
        for (b, next) in to.iter().enumerate() {
            next.iter().for_each(|&s| from[s].push(b));
        }
        let mut after = Vec::with_capacity(n);
        let mut seen = vec![false; n];
        for first in 0..n {
            if std::mem::replace(&mut seen[first], true) {
                continue;
            }
            let mut way = vec![(first, 0)];
            while let Some((b, k)) = way.last_mut() {
                let Some(&s) = to[*b].get(*k) else {
                    after.push(*b);
                    way.pop();
                    continue;
                };
                *k += 1;
                if !std::mem::replace(&mut seen[s], true) {
                    way.push((s, 0));
                }
            }
        }
        Flow { to, from, after }
    }
}

/// Visits the blocks in `order` until none changes: `visit` says whether the block
/// did, and `readers` who has to be visited again then. The sets only grow from
/// empty, so what they end as does not depend on the order.
fn to_fixpoint(
    order: impl Iterator<Item = usize> + Clone,
    readers: &[Vec<usize>],
    mut visit: impl FnMut(usize) -> bool,
) {
    let mut pending = vec![true; readers.len()];
    let mut left = readers.len();
    while left > 0 {
        for b in order.clone() {
            if !std::mem::replace(&mut pending[b], false) {
                continue;
            }
            left -= 1;
            crate::optimize::cfg::step(1);
            if visit(b) {
                for &r in &readers[b] {
                    left += usize::from(!std::mem::replace(&mut pending[r], true));
                }
            }
        }
    }
}

/// The writes that zero the `dead` slots, in ascending order. Many of them with no slot
/// of a live value in between are one write, which goes over the few empty ones there
/// may be too: zeroing those changes nothing. The others are one write each.
fn writes(dead: &[usize], live: &Set) -> Vec<Range<usize>> {
    /// The most slots that are zeroed one by one.
    const MOST_ALONE: usize = 16;
    /// The most empty slots between two dead ones of the same write.
    const MOST_EMPTY: usize = 8;
    let mut writes = Vec::new();
    for run in dead.chunk_by(|&a, &b| b - a <= MOST_EMPTY + 1 && !(a + 1..b).any(|s| live.has(s))) {
        if run.len() > MOST_ALONE {
            writes.push(run[0]..run[run.len() - 1] + 1);
        } else {
            writes.extend(run.iter().map(|&s| s..s + 1));
        }
    }
    writes
}

/// Where the dead slots are zeroed.
#[derive(Clone, Copy)]
enum Site {
    /// At the entry of the block.
    Entry,
    /// Before an instruction, which is a collection point.
    Before(ValueId),
    /// At the end of the block, which is a collection point.
    End,
}

/// The zeroing of dead slots ([`Roots::clear_at`]): a forward pass, per block
/// to the fixpoint, of the shared slots that may hold a value (written by the
/// definition of a rooted value, the `phi`s and the parameters included). At a
/// collection point, each one of those slots that no live value occupies is zeroed
/// (and holds nothing until written again). The frame is born zeroed.
///
/// Where a path that zeroed a slot meets one that did not (`x.length` is a read, or a
/// call when `x` is no list of the library), the slot may hold a value again, and the
/// next collection point zeroes it once more: with thousands of variables and of such
/// branches, the writes are as many as the product. A function with more than
/// `most_writes` also zeroes the dead slots where the paths meet, each value once.
fn dead_slots(
    func: &Function,
    position: &HashMap<BlockId, usize>,
    in_loops_only: bool,
    most_writes: usize,
    r: &mut Roots,
) {
    let Some(&first) = r.rooted_set.iter().filter_map(|v| r.slots.get(v)).min() else {
        return;
    };
    let n = r
        .rooted_set
        .iter()
        .filter_map(|v| r.slots.get(v))
        .max()
        .map_or(0, |m| m + 1);
    let slot_of = |v: &ValueId| r.slots.get(v).copied().filter(|&s| s >= first);
    let nb = func.blocks.len();
    let clears: Vec<bool> = if in_loops_only {
        blocks_in_cycles(func, position)
    } else {
        vec![true; nb]
    };
    if !clears.contains(&true) {
        return;
    }
    let flow = Flow::new(func, position);
    let mut entry_state = Set::empty(n);
    for (v, _, _) in &func.params {
        if let Some(s) = slot_of(v) {
            entry_state.by(s);
        }
    }
    // What each live set occupies.
    let occupied = |live: &[ValueId]| {
        let mut o = Set::empty(n);
        for v in live {
            if let Some(s) = slot_of(v) {
                o.by(s);
            }
        }
        o
    };
    let live_at: HashMap<ValueId, Set> = r.live_at.iter().map(|(k, v)| (*k, occupied(v))).collect();
    let live_at_end: HashMap<BlockId, Set> = r
        .live_at_end
        .iter()
        .map(|(k, v)| (*k, occupied(v)))
        .collect();
    // Each block as its steps, computed once (the fixpoint below visits every
    // block several times, and hashing every instruction on every visit was the
    // cost of a function with tens of thousands of instructions,
    // `regress/regress41983`): a collection point (its live slots) or the
    // write of a slot, in order, then the end of the block.
    enum Step<'s> {
        Point(ValueId, &'s Set),
        Write(usize),
    }
    type Record<'r> = dyn FnMut(Site, &[usize], &Set) + 'r;
    let steps: Vec<Vec<Step<'_>>> = func
        .blocks
        .iter()
        .map(|block| {
            let mut v = Vec::new();
            for (vid, _, _) in &block.instructions {
                if let Some(live) = live_at.get(vid) {
                    v.push(Step::Point(*vid, live));
                }
                if let Some(s) = slot_of(vid) {
                    v.push(Step::Write(s));
                }
            }
            v
        })
        .collect();
    let ends: Vec<Option<&Set>> = func
        .blocks
        .iter()
        .map(|block| live_at_end.get(&block.id))
        .collect();
    // The pass over a block: from the slots that may hold a value at its entry, those at its
    // exit; `record` receives the slots zeroed at each site, and those of the live
    // values there. `meets` has the live slots at the entry of the blocks that zero there.
    let walk = |meets: &[Option<Set>], b: usize, mut state: Set, record: &mut Record<'_>| -> Set {
        let clear = |state: &mut Set, live: &Set, site: Site, record: &mut Record<'_>| {
            if !clears[b] {
                return;
            }
            let dead: Vec<usize> = state.elements().filter(|&s| !live.has(s)).collect();
            for &s in &dead {
                state.take_out(s);
            }
            if !dead.is_empty() {
                record(site, &dead, live);
            }
        };
        if let Some(live) = &meets[b] {
            clear(&mut state, live, Site::Entry, record);
        }
        for step in &steps[b] {
            match step {
                Step::Point(vid, live) => clear(&mut state, live, Site::Before(*vid), record),
                Step::Write(s) => state.by(*s),
            }
        }
        if let Some(live) = ends[b] {
            clear(&mut state, live, Site::End, record);
        }
        state
    };
    let entry_of = |b: usize, exit: &[Set]| {
        let mut s = if b == 0 {
            entry_state.clone()
        } else {
            Set::empty(n)
        };
        for &p in &flow.from[b] {
            s.join_set(&exit[p]);
        }
        s
    };
    // What may hold a value at the exit of each block, and how many writes there are.
    let solve = |meets: &[Option<Set>]| -> (Vec<Set>, usize) {
        let mut exit = vec![Set::empty(n); nb];
        to_fixpoint(flow.after.iter().rev().copied(), &flow.to, |b| {
            let e = walk(meets, b, entry_of(b, &exit), &mut |_, _, _| {});
            let changed = e != exit[b];
            exit[b] = e;
            changed
        });
        let mut count = 0;
        for b in 0..nb {
            walk(meets, b, entry_of(b, &exit), &mut |_, dead, live| {
                count += writes(dead, live).len();
            });
        }
        (exit, count)
    };
    let mut meets: Vec<Option<Set>> = vec![None; nb];
    let (mut exit, count) = solve(&meets);
    if count > most_writes {
        // Whether a collection point comes after the entry of each block: when none
        // does, as on the way out of an exception, what the slots hold is the same.
        let mut ahead: Vec<bool> = (0..nb)
            .map(|b| ends[b].is_some() || steps[b].iter().any(|s| matches!(s, Step::Point(..))))
            .collect();
        to_fixpoint(flow.after.iter().copied(), &flow.from, |b| {
            let found = !ahead[b] && flow.to[b].iter().any(|&s| ahead[s]);
            ahead[b] |= found;
            found
        });
        // The entry of the function opens the frame, and nothing meets there.
        let all: Vec<Option<Set>> = (0..nb)
            .map(|b| {
                (b > 0 && clears[b] && ahead[b] && flow.from[b].len() > 1).then(|| {
                    let live = r.live_at_entry_set.get(&func.blocks[b].id);
                    occupied(live.map_or(&[] as &[ValueId], Vec::as_slice))
                })
            })
            .collect();
        let (with_all, fewer) = solve(&all);
        if fewer < count {
            (exit, meets) = (with_all, all);
        }
    }
    for (b, block) in func.blocks.iter().enumerate() {
        walk(&meets, b, entry_of(b, &exit), &mut |site, dead, live| {
            let ranges = writes(dead, live);
            match site {
                Site::Entry => r.clear_at_entry.insert(block.id, ranges),
                Site::Before(v) => {
                    r.clear_at.insert(v, ranges);
                    None
                }
                Site::End => r.clear_at_end.insert(block.id, ranges),
            };
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{Neighbors, Roots, Set, analyze};
    use crate::hir::*;
    use std::collections::{BTreeMap, BTreeSet};

    /// The time follows the function also when the text has its blocks in the opposite
    /// order of the flow, as with the blocks where the two sides of a branch meet.
    #[test]
    fn a_block_is_visited_once_wherever_the_text_has_it() {
        use crate::optimize::cfg::STEPS;
        let call = |args: Vec<Operand>, ret_ty| Instruction::CallStatic {
            symbol: "f".into(),
            args,
            ret_ty,
        };
        let visits = |n: u32| {
            // Block `k` makes the value `2k` and uses that of the block before it.
            let mut blocks: Vec<BasicBlock> = (0..n)
                .map(|k| BasicBlock {
                    id: BlockId(k),
                    instructions: vec![
                        (ValueId(2 * k), call(Vec::new(), Type::Ref), Type::Ref),
                        (
                            ValueId(2 * k + 1),
                            call(
                                vec![Operand::Val(ValueId(2 * k.saturating_sub(1)))],
                                Type::Void,
                            ),
                            Type::Void,
                        ),
                    ],
                    terminator: match k + 1 == n {
                        true => Terminator::Return(None),
                        false => Terminator::Branch(BlockId(k + 1)),
                    },
                })
                .collect();
            blocks[1..].reverse();
            let func = Function {
                symbol: "f".into(),
                name: "f".into(),
                debug_info: None,
                params: Vec::new(),
                return_ty: Type::Void,
                blocks,
            };
            let types = (func.blocks.iter().flat_map(|b| &b.instructions))
                .map(|(v, _, t)| (*v, *t))
                .collect();
            STEPS.set(0);
            let options = super::Options {
                immortal: None,
                clear_in_loops_only: false,
            };
            let roots = super::analyze_with_options(
                &func,
                &types,
                &|_| true,
                &|_| false,
                &|_| false,
                &options,
            );
            assert_eq!(roots.rooted_set.len(), n as usize - 1);
            assert!(!roots.clear_at.is_empty());
            STEPS.get()
        };
        // Each analysis looks at each block once.
        assert_eq!((visits(50), visits(5_000)), (100, 10_000));
    }

    fn call(args: Vec<ValueId>, ret_ty: Type) -> Instruction {
        Instruction::CallStatic {
            symbol: "f".into(),
            args: args.into_iter().map(Operand::Val).collect(),
            ret_ty,
        }
    }

    fn function(blocks: Vec<BasicBlock>) -> Function {
        Function {
            symbol: "f".into(),
            name: "f".into(),
            debug_info: None,
            params: Vec::new(),
            return_ty: Type::Void,
            blocks,
        }
    }

    fn two_ways(then_block: u32, else_block: u32) -> Terminator {
        Terminator::CondBranch {
            cond: Operand::Constant(Constant::Bool(true)),
            then_block: BlockId(then_block),
            else_block: BlockId(else_block),
        }
    }

    fn analysis(func: &Function) -> Roots {
        let types = (func.blocks.iter().flat_map(|b| &b.instructions))
            .map(|(v, _, t)| (*v, *t))
            .collect();
        analyze(
            func,
            &types,
            &|i| !matches!(i, Instruction::Phi { .. }),
            &|_| false,
        )
    }

    /// Values made one after the other, each read later by a branch where one side only
    /// collects, in the order they were made or the even ones first: the writes that zero
    /// the dead ones follow how many values there are, not their square.
    #[test]
    fn a_value_that_died_is_zeroed_once() {
        let count = |n: u32, even_first: bool| {
            let mut made = Vec::new();
            for k in 0..n {
                made.push((ValueId(k), call(Vec::new(), Type::Ref), Type::Ref));
            }
            let order: Vec<u32> = match even_first {
                true => (0..n).step_by(2).chain((1..n).step_by(2)).collect(),
                false => (0..n).collect(),
            };
            let mut blocks = vec![BasicBlock {
                id: BlockId(0),
                instructions: made,
                terminator: two_ways(1, 2),
            }];
            for (k, &read) in (0..n).zip(&order) {
                let slow = (
                    ValueId(n + k),
                    call(vec![ValueId(read)], Type::Void),
                    Type::Void,
                );
                blocks.push(BasicBlock {
                    id: BlockId(2 * k + 1),
                    instructions: vec![slow],
                    terminator: Terminator::Branch(BlockId(2 * k + 2)),
                });
                blocks.push(BasicBlock {
                    id: BlockId(2 * k + 2),
                    instructions: Vec::new(),
                    terminator: match k + 1 == n {
                        true => Terminator::Return(None),
                        false => two_ways(2 * k + 3, 2 * k + 4),
                    },
                });
            }
            let roots = analysis(&function(blocks));
            assert_eq!(roots.rooted_set.len(), n as usize);
            let all = (roots.clear_at.values())
                .chain(roots.clear_at_end.values())
                .chain(roots.clear_at_entry.values());
            all.map(Vec::len).sum::<usize>()
        };
        for even_first in [false, true] {
            for n in [1_000, 4_000] {
                assert!(count(n, even_first) <= 2 * n as usize, "{n} {even_first}");
            }
        }
    }

    /// What the frame holds on the way through random functions: each live value is in
    /// its slot at every collection point, and nothing else is in the frame there.
    #[test]
    fn the_frame_holds_the_live_values_and_no_other() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut random = move |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 33) as usize % n
        };
        let mut zeroed_where_paths_meet = 0;
        for round in 0..3_000 {
            let count = 2 + random(14);
            let ends: Vec<Vec<usize>> = (0..count)
                .map(|b| match random(8) {
                    0 if b > 0 => Vec::new(),
                    1 | 2 => vec![1 + random(count - 1)],
                    _ => vec![(b + 1).min(count - 1).max(1), 1 + random(count - 1)],
                })
                .collect();
            let terminator = |next: &Vec<usize>| match next[..] {
                [] => Terminator::Return(None),
                [a] => Terminator::Branch(BlockId(a as u32)),
                _ => two_ways(next[0] as u32, next[1] as u32),
            };
            let mut func = function(
                (ends.iter().enumerate())
                    .map(|(b, next)| BasicBlock {
                        id: BlockId(b as u32),
                        instructions: Vec::new(),
                        terminator: terminator(next),
                    })
                    .collect(),
            );
            // Each block makes values from those of the blocks that dominate it.
            let cfg = crate::optimize::Cfg::new(&func);
            let mut made: Vec<Vec<ValueId>> = vec![Vec::new(); count];
            let mut next_id = 0;
            for &b in &cfg.rpo {
                let mut seen = Vec::new();
                let mut above = b;
                while above != 0 {
                    above = cfg.idom[above];
                    seen.extend(made[above].iter().copied());
                }
                for _ in 0..random(5) {
                    let args = match seen.len() {
                        0 => Vec::new(),
                        n => (0..random(3)).map(|_| seen[random(n)]).collect(),
                    };
                    let (id, ty) = (ValueId(next_id), [Type::Ref, Type::Void][random(4) / 3]);
                    next_id += 1;
                    func.blocks[b].instructions.push((id, call(args, ty), ty));
                    if ty == Type::Ref {
                        seen.push(id);
                        made[b].push(id);
                    }
                }
            }
            let mut roots = analysis(&func);
            // As in a function with too many writes.
            let position = (func.blocks.iter().enumerate())
                .map(|(i, b)| (b.id, i))
                .collect();
            roots.clear_at.clear();
            super::dead_slots(&func, &position, false, 0, &mut roots);
            zeroed_where_paths_meet += roots.clear_at_entry.len();
            for _ in 0..8 {
                let mut frame: BTreeMap<usize, ValueId> = BTreeMap::new();
                let mut b = 0;
                for _ in 0..40 {
                    let zero = |frame: &mut BTreeMap<usize, ValueId>, at: Option<&Vec<_>>| {
                        for run in at.into_iter().flatten() {
                            let run: &std::ops::Range<usize> = run;
                            frame.retain(|slot, _| !run.contains(slot));
                        }
                    };
                    let block = &func.blocks[b];
                    zero(&mut frame, roots.clear_at_entry.get(&block.id));
                    for (v, _, _) in &block.instructions {
                        zero(&mut frame, roots.clear_at.get(v));
                        // A function that makes no `Ref` has no collection points.
                        let live = roots.live_at.get(v);
                        assert!(live.is_some() || roots.slots.is_empty());
                        let live = live.into_iter().flatten().map(|x| (roots.slots[x], *x));
                        let live: BTreeMap<usize, ValueId> = live.collect();
                        assert_eq!(frame, live, "round {round}, {v:?} of {func:?}");
                        if let Some(slot) = roots.slots.get(v) {
                            frame.insert(*slot, *v);
                        }
                    }
                    match ends[b].len() {
                        0 => break,
                        n => b = ends[b][random(n)],
                    }
                }
            }
        }
        assert_ne!(zeroed_where_paths_meet, 0);
    }

    /// Many dead slots are one write, over empty ones too, and never over a live one.
    #[test]
    fn the_writes_go_around_the_live_slots() {
        let mut live = Set::empty(100);
        live.by(50);
        let all: Vec<usize> = (0..100).filter(|s| *s != 50).collect();
        assert_eq!(super::writes(&all, &live), [0..50, 51..100]);
        let even: Vec<usize> = (0..40).step_by(2).collect();
        assert_eq!(super::writes(&even, &live), [0..39]);
        assert_eq!(super::writes(&[3, 4, 9], &live), [3..4, 4..5, 9..10]);
        let apart: Vec<usize> = (0..50).step_by(10).collect();
        assert_eq!(super::writes(&apart, &live).len(), 5);
    }

    /// Every operation against a set of the library, with few elements and with many.
    #[test]
    fn a_set_gives_the_same_in_both_forms() {
        let mut seed = 0x6a09_e667_f3bc_c909u64;
        let mut next = |limit: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 20) as usize % limit
        };
        let mut forms = [0, 0];
        for n in [1, 31, 32, 63, 64, 65, 200, 1000] {
            let mut sets = vec![(Set::empty(n), BTreeSet::new()); 4];
            for _ in 0..4000 {
                let (a, b, i) = (next(4), next(4), next(n));
                match next(12) {
                    0 => sets[a] = (Set::empty(n), BTreeSet::new()),
                    1 => {
                        let (other, model) = sets[b].clone();
                        sets[a].0.join_set(&other);
                        sets[a].1.extend(model);
                    }
                    2..6 => {
                        sets[a].0.take_out(i);
                        sets[a].1.remove(&i);
                    }
                    _ => {
                        sets[a].0.by(i);
                        sets[a].1.insert(i);
                    }
                }
                let (set, model) = &sets[a];
                assert!(set.elements().eq(model.iter().copied()));
                assert_eq!(set.has(i), model.contains(&i));
                assert_eq!(*set == sets[b].0, *model == sets[b].1);
                forms[usize::from(set.bits.is_empty())] += 1;
            }
        }
        assert!(forms.iter().all(|&f| f > 1000), "{forms:?}");
    }

    #[test]
    fn the_neighbors_are_those_added() {
        for (n, added) in [(40, 3), (1000, 20), (1000, 400)] {
            let mut neighbors = Neighbors::default();
            let all: Vec<usize> = (0..added).map(|k| k * 7919 % n).collect();
            for &i in all.iter().chain(&all) {
                neighbors.add(i, n);
            }
            let mut found = BTreeSet::new();
            neighbors.for_each(|i| {
                found.insert(i);
            });
            assert_eq!(found, all.into_iter().collect());
        }
    }
}
