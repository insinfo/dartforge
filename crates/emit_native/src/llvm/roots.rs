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
//! the next collection point ([`Roots::clear_at`]).

use crate::hir::*;
use crate::lower::async_sm::{successors, terminator_uses, uses_of};
use std::collections::HashMap;

/// A set of `Ref` values (dense indices) out of `n`.
///
/// The analysis keeps one per value, per collection point and per block. In a
/// function with 80 thousand `Ref` values (the literal of a large table) as many
/// bits per set took gigabytes, while a set there holds a few values: above
/// [`SMALL`] a set lists its values until the bits are the smaller form.
#[derive(Clone)]
enum Set {
    Bits(Vec<u64>),
    /// Ascending, and the size of the universe.
    List(Vec<u32>, u32),
}

/// The largest universe whose sets are always bits (256 bytes each).
const SMALL: usize = 2048;

#[cfg(not(test))]
fn small() -> usize {
    SMALL
}

/// The tests run the same analysis with each form.
#[cfg(test)]
fn small() -> usize {
    tests::LIMIT.get()
}

/// Observation of one instruction's definition and liveness before/after it.
type RootVisitor<'a> =
    dyn FnMut(Option<&Instruction>, Option<ValueId>, Option<usize>, &Set, &Set) + 'a;

impl Set {
    fn empty(n: usize) -> Self {
        match u32::try_from(n) {
            Ok(universe) if n > small() => Set::List(Vec::new(), universe),
            _ => Set::Bits(vec![0; n.div_ceil(64)]),
        }
    }
    fn has(&self, i: usize) -> bool {
        match self {
            Set::Bits(bits) => bits[i / 64] >> (i % 64) & 1 == 1,
            Set::List(list, _) => list.binary_search(&(i as u32)).is_ok(),
        }
    }
    fn by(&mut self, i: usize) {
        match self {
            Set::Bits(bits) => bits[i / 64] |= 1 << (i % 64),
            Set::List(list, _) => {
                if let Err(at) = list.binary_search(&(i as u32)) {
                    list.insert(at, i as u32);
                    self.shrink();
                }
            }
        }
    }
    fn take_out(&mut self, i: usize) {
        match self {
            Set::Bits(bits) => bits[i / 64] &= !(1 << (i % 64)),
            Set::List(list, _) => {
                if let Ok(at) = list.binary_search(&(i as u32)) {
                    list.remove(at);
                }
            }
        }
    }
    fn join_set(&mut self, o: &Set) {
        match (&mut *self, o) {
            (Set::Bits(bits), Set::Bits(other)) => {
                for (a, b) in bits.iter_mut().zip(other) {
                    *a |= b;
                }
            }
            (Set::List(list, _), Set::List(other, _)) => {
                if list.is_empty() {
                    list.clone_from(other);
                } else if !other.is_empty() {
                    list.extend_from_slice(other);
                    list.sort_unstable();
                    list.dedup();
                }
                self.shrink();
            }
            (Set::List(list, _), Set::Bits(_)) => {
                let list = std::mem::take(list);
                *self = o.clone();
                list.iter().for_each(|&i| self.by(i as usize));
            }
            (Set::Bits(_), Set::List(other, _)) => {
                other.iter().for_each(|&i| self.by(i as usize));
            }
        }
    }
    /// A list longer than the bits of its universe becomes bits.
    fn shrink(&mut self) {
        if let Set::List(list, universe) = self
            && list.len() > *universe as usize / 32
        {
            let mut bits = vec![0u64; (*universe as usize).div_ceil(64)];
            for &i in list.iter() {
                bits[i as usize / 64] |= 1 << (i % 64);
            }
            *self = Set::Bits(bits);
        }
    }
    /// In ascending order: it preserves the deterministic coloring of the slots.
    fn elements(&self) -> impl Iterator<Item = usize> + '_ {
        let (bits, list): (&[u64], &[u32]) = match self {
            Set::Bits(bits) => (bits, &[]),
            Set::List(list, _) => (&[], list),
        };
        let of_bits = bits.iter().enumerate().flat_map(|(k, &w)| {
            let mut remaining = w;
            std::iter::from_fn(move || {
                if remaining == 0 {
                    return None;
                }
                let bit = remaining.trailing_zeros() as usize;
                remaining &= remaining - 1;
                Some(k * 64 + bit)
            })
        });
        of_bits.chain(list.iter().map(|&i| i as usize))
    }
}

/// The same values, whatever the form of each set.
impl PartialEq for Set {
    fn eq(&self, o: &Set) -> bool {
        match (self, o) {
            (Set::Bits(a), Set::Bits(b)) => a == b,
            (Set::List(a, _), Set::List(b, _)) => a == b,
            _ => self.elements().eq(o.elements()),
        }
    }
}

/// The result of the roots analysis of a function.
#[derive(Default, Debug, PartialEq)]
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
    /// until the slot was reused or the frame closed.
    pub clear_at: HashMap<ValueId, Vec<usize>>,
    /// The same for the collection point at the end of a block.
    pub clear_at_end: HashMap<BlockId, Vec<usize>>,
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
            let mut e = entry[p].clone();
            for &d in &phi_defs[p] {
                e.take_out(d);
            }
            s.join_set(&e);
            if let Some(u) = phi_uses.get(&(block.id, succ)) {
                for &i in u {
                    s.by(i);
                }
            }
        }
        s
    };
    // The pass over a block: starting from what is live at the exit, visits each
    // instruction (what is live after it, the definition, the uses) and returns what is
    // live at the entry of the block (after the `phi`s, which are not uses).
    let walk_block = |b: usize, exit: Set, visit: &mut RootVisitor<'_>| -> Set {
        let block = &func.blocks[b];
        let mut live_set = exit;
        // The terminator: uses; `throw` and the `phi` conversions at the end of the
        // block are collection points.
        let mut before = live_set.clone();
        for v in terminator_uses(&block.terminator) {
            if let Some(i) = used(&v) {
                before.by(i);
            }
        }
        if matches!(block.terminator, Terminator::Throw(_)) || phi_converting_blocks(block.id) {
            visit(None, None, None, &live_set, &before);
        }
        live_set = before;
        for (vid, inst, _) in block.instructions.iter().rev() {
            if matches!(inst, Instruction::Phi { .. }) {
                continue;
            }
            let d = idx(vid);
            let mut before = live_set.clone();
            if let Some(d) = d {
                before.take_out(d);
            }
            for v in uses_of(inst) {
                if let Some(i) = used(&v) {
                    before.by(i);
                }
            }
            visit(Some(inst), Some(*vid), d, &live_set, &before);
            live_set = before;
        }
        live_set
    };

    // The fixpoint only needs what is live at the entry of each block: the
    // same walk as `walk_block`, in place, without the copies of the live set
    // that the visitor needs (one per instruction: quadratic in a function
    // with tens of thousands of `Ref` values, `regress/regress41983`).
    let live_at_entry = |b: usize, exit: Set| -> Set {
        let block = &func.blocks[b];
        let mut live_set = exit;
        for v in terminator_uses(&block.terminator) {
            if let Some(i) = used(&v) {
                live_set.by(i);
            }
        }
        for (vid, inst, _) in block.instructions.iter().rev() {
            if matches!(inst, Instruction::Phi { .. }) {
                continue;
            }
            if let Some(d) = idx(vid) {
                live_set.take_out(d);
            }
            for v in uses_of(inst) {
                if let Some(i) = used(&v) {
                    live_set.by(i);
                }
            }
        }
        live_set
    };
    let nb = func.blocks.len();
    let mut entry = vec![Set::empty(n); nb];
    loop {
        let mut changed = false;
        for b in (0..nb).rev() {
            let exit = live_at_exit_set(b, &entry);
            let e = live_at_entry(b, exit);
            if e != entry[b] {
                entry[b] = e;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    // The rooted values and the interferences.
    let mut rooted = Set::empty(n);
    let mut interfere: Vec<Set> = vec![Set::empty(n); n];
    let mark = |a: usize, live_set: &Set, interfere: &mut Vec<Set>| {
        for b in live_set.elements() {
            if b != a {
                interfere[a].by(b);
                interfere[b].by(a);
            }
        }
    };
    // The collection points, with what is live at the entry of each one:
    // (the instruction, or `None` at the end of the block; the block; the live values).
    let mut points: Vec<(Option<ValueId>, usize, Set)> = Vec::new();
    for (b, definitions) in phi_defs.iter().enumerate() {
        let exit = live_at_exit_set(b, &entry);
        let e = walk_block(b, exit, &mut |inst, who, d, after, before| {
            let collection = inst.is_none_or(may_collect);
            if collection {
                let roots = match inst {
                    Some(i) if callee_roots(i) => {
                        let mut r = after.clone();
                        if let Some(d) = d {
                            r.take_out(d);
                        }
                        r
                    }
                    _ => before.clone(),
                };
                rooted.join_set(&roots);
                points.push((who, b, roots));
            }
            if let Some(d) = d {
                mark(d, after, &mut interfere);
            }
        });
        // The `phi`s of the block: defined together at its start.
        let mut live_set = e;
        for &d in definitions {
            live_set.by(d);
        }
        for &d in definitions {
            mark(d, &live_set, &mut interfere);
        }
    }
    // The parameters: defined together at the entry.
    if let Some(first_one) = func.blocks.first() {
        let _ = first_one;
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
        for b in interfere[a].elements() {
            if let Some(c) = color[b] {
                if occupied.len() <= c {
                    occupied.resize(c + 1, false);
                }
                occupied[c] = true;
            }
        }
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
    let mut r = Roots {
        slots,
        rooted_set: values(&rooted),
        ..Roots::default()
    };
    for (who, b, live_set) in &points {
        let v = values(live_set);
        match who {
            Some(inst) => {
                r.live_at.insert(*inst, v);
            }
            None => {
                r.live_at_end.insert(func.blocks[*b].id, v);
            }
        }
    }
    for (b, e) in entry.iter().enumerate() {
        let v = values(e);
        if !v.is_empty() {
            r.live_at_entry_set.insert(func.blocks[b].id, v);
        }
    }
    dead_slots(func, &position, options.clear_in_loops_only, &mut r);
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

/// The zeroing of dead slots ([`Roots::clear_at`]): a forward pass, per block
/// to the fixpoint, of the shared slots that may hold a value (written by the
/// definition of a rooted value, the `phi`s and the parameters included). At a
/// collection point, each one of those slots that no live value occupies is zeroed
/// (and holds nothing until written again). The frame is born zeroed.
fn dead_slots(
    func: &Function,
    position: &HashMap<BlockId, usize>,
    in_loops_only: bool,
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
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); nb];
    for (b, block) in func.blocks.iter().enumerate() {
        for succ in successors(&block.terminator) {
            if let Some(&p) = position.get(&succ) {
                preds[p].push(b);
            }
        }
    }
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
    // exit; `record` receives the zeroings.
    let walk =
        |b: usize, mut state: Set, record: &mut dyn FnMut(Option<ValueId>, Vec<usize>)| -> Set {
            let clears_here = clears[b];
            let clear =
                |state: &mut Set,
                 live: &Set,
                 who: Option<ValueId>,
                 record: &mut dyn FnMut(Option<ValueId>, Vec<usize>)| {
                    if !clears_here {
                        return;
                    }
                    let dead: Vec<usize> = state.elements().filter(|&s| !live.has(s)).collect();
                    for &s in &dead {
                        state.take_out(s);
                    }
                    if !dead.is_empty() {
                        record(who, dead);
                    }
                };
            for step in &steps[b] {
                match step {
                    Step::Point(vid, live) => clear(&mut state, live, Some(*vid), record),
                    Step::Write(s) => state.by(*s),
                }
            }
            if let Some(live) = ends[b] {
                clear(&mut state, live, None, record);
            }
            state
        };
    let mut exit = vec![Set::empty(n); nb];
    let entry_of = |b: usize, exit: &[Set]| {
        let mut s = if b == 0 {
            entry_state.clone()
        } else {
            Set::empty(n)
        };
        for &p in &preds[b] {
            s.join_set(&exit[p]);
        }
        s
    };
    loop {
        let mut changed = false;
        for b in 0..nb {
            let e = walk(b, entry_of(b, &exit), &mut |_, _| {});
            if e != exit[b] {
                exit[b] = e;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for b in 0..nb {
        let id = func.blocks[b].id;
        walk(b, entry_of(b, &exit), &mut |who, dead| match who {
            Some(v) => {
                r.clear_at.insert(v, dead);
            }
            None => {
                r.clear_at_end.insert(id, dead);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        pub(super) static LIMIT: std::cell::Cell<usize> = const { std::cell::Cell::new(SMALL) };
    }

    /// A function with a random graph of blocks: `Ref` values defined by calls
    /// that collect and by constants, `phi`s, slots of `Ref` and uses anywhere.
    /// `wide` keeps many values alive at once.
    fn random_function(random: &mut dyn FnMut(usize) -> usize, wide: bool) -> Function {
        let size = [1, 6, 24][random(3)];
        let count = 1 + random(size);
        let per_block = if wide { 40 } else { 1 + random(12) };
        let next = |random: &mut dyn FnMut(usize) -> usize, b: usize| {
            BlockId(if random(5) == 0 {
                random(count)
            } else {
                (b + 1 + random(3)).min(count - 1)
            } as u32)
        };
        let mut terminators: Vec<Terminator> = Vec::new();
        for b in 0..count {
            terminators.push(match random(if b + 1 == count { 1 } else { 8 }) {
                0 => Terminator::Return(None),
                1..=3 => Terminator::Branch(next(random, b)),
                _ => Terminator::CondBranch {
                    cond: Operand::Constant(Constant::Bool(true)),
                    then_block: next(random, b),
                    else_block: next(random, b),
                },
            });
        }
        let mut into: Vec<Vec<BlockId>> = vec![Vec::new(); count];
        for (b, t) in terminators.iter().enumerate() {
            for s in successors(t) {
                if !into[s.0 as usize].contains(&BlockId(b as u32)) {
                    into[s.0 as usize].push(BlockId(b as u32));
                }
            }
        }
        let total = (count * per_block) as u32 + 3;
        let any = |random: &mut dyn FnMut(usize) -> usize, near: u32| {
            // Mostly a recent value; sometimes any, defined before or not.
            let v = if random(3) == 0 {
                random(total as usize) as u32
            } else {
                near.saturating_sub(random(6) as u32)
            };
            Operand::Val(ValueId(v))
        };
        let call = |args: Vec<Operand>, ret_ty: Type| Instruction::CallStatic {
            symbol: "f".into(),
            args,
            ret_ty,
        };
        let mut v = 3;
        let mut blocks = Vec::new();
        for (b, mut terminator) in terminators.into_iter().enumerate() {
            let mut instructions = Vec::new();
            for k in 0..per_block {
                let (instruction, ty) = match random(12) {
                    0..=2 if k == 0 && !into[b].is_empty() => {
                        let incoming = into[b].iter().map(|p| (*p, any(random, v))).collect();
                        (
                            Instruction::Phi {
                                incoming,
                                ty: Type::Ref,
                            },
                            Type::Ref,
                        )
                    }
                    0 => (Instruction::Alloca(Type::Ref), Type::Ptr),
                    1 | 2 => (Instruction::Const(Constant::String("s".into())), Type::Ref),
                    3 => (Instruction::Const(Constant::Null), Type::Ref),
                    4..=6 => (
                        call(vec![any(random, v), any(random, v)], Type::Void),
                        Type::Void,
                    ),
                    7 => (
                        Instruction::ArcCopy {
                            value: any(random, v),
                        },
                        Type::Ref,
                    ),
                    _ => (call(vec![any(random, v)], Type::Ref), Type::Ref),
                };
                instructions.push((ValueId(v), instruction, ty));
                v += 1;
            }
            if wide && b + 1 == count {
                // Everything is still used at the end.
                let all = (3..v).map(|v| Operand::Val(ValueId(v))).collect();
                instructions.push((ValueId(v), call(all, Type::Void), Type::Void));
                v += 1;
            }
            if matches!(terminator, Terminator::Return(None)) {
                match random(4) {
                    0 => terminator = Terminator::Throw(any(random, v)),
                    1 => terminator = Terminator::Return(Some(any(random, v))),
                    _ => {}
                }
            }
            blocks.push(BasicBlock {
                id: BlockId(b as u32),
                instructions,
                terminator,
            });
        }
        Function {
            symbol: "f".into(),
            name: "f".into(),
            params: (0..3)
                .map(|p| (ValueId(p), format!("p{p}"), Type::Ref))
                .collect(),
            return_ty: Type::Ref,
            blocks,
            debug_info: None,
        }
    }

    /// The whole analysis gives the same roots, slots and zeroings whether the
    /// sets are bits, lists, or lists that become bits on the way.
    #[test]
    fn the_analysis_is_the_same_with_each_form_of_set() {
        let mut state = 0x5851_f42d_4c95_7f2d_u64;
        let mut random = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 33) as usize % n
        };
        let (mut rooted, mut cleared, mut large) = (0, 0, 0);
        for round in 0..20_000 {
            let wide = round % 50 == 0;
            let f = random_function(&mut random, wide);
            let types = crate::optimize::operands::function_types(&f);
            let collects = |i: &Instruction| matches!(i, Instruction::CallStatic { .. });
            let owns = |i: &Instruction| {
                matches!(
                    i,
                    Instruction::CallStatic {
                        ret_ty: Type::Void,
                        ..
                    }
                )
            };
            let converts = |b: BlockId| b.0 % 5 == 4;
            for loops in [false, true] {
                for callee in [false, true] {
                    let options = Options {
                        immortal: None,
                        clear_in_loops_only: loops,
                    };
                    let callee_roots = |i: &Instruction| callee && owns(i);
                    let [bits, lists] = [usize::MAX, 0].map(|limit| {
                        LIMIT.set(limit);
                        analyze_with_options(
                            &f,
                            &types,
                            &collects,
                            &converts,
                            &callee_roots,
                            &options,
                        )
                    });
                    LIMIT.set(SMALL);
                    assert_eq!(bits, lists, "round {round}: {f:?}");
                    rooted += usize::from(!bits.rooted_set.is_empty());
                    cleared += usize::from(!bits.clear_at.is_empty());
                    large += usize::from(bits.live_at.values().any(|l| l.len() > 100));
                }
            }
        }
        // The functions exercise what they are for.
        for n in [rooted, cleared, large] {
            assert!(n > 500, "{rooted} {cleared} {large}");
        }
    }

    #[test]
    fn set_bit_iteration_matches_membership_in_ascending_order() {
        let patterns = [
            0,
            u64::MAX,
            1,
            1 << 63,
            0x5555_5555_5555_5555,
            0xaaaa_aaaa_aaaa_aaaa,
        ];
        let check = |words: Vec<u64>| {
            let bits = words.len() * 64;
            let set = Set::Bits(words);
            let expected: Vec<_> = (0..bits).filter(|&bit| set.has(bit)).collect();
            assert_eq!(set.elements().collect::<Vec<_>>(), expected);
        };
        check(Vec::new());
        for pattern in patterns {
            check(vec![0, pattern, 0, pattern.rotate_left(17), u64::MAX]);
        }
        for bit in 0..64 {
            check(vec![1 << bit, 0, 1 << (63 - bit)]);
        }
        let mut seed = 0x6a09_e667_f3bc_c909u64;
        for _ in 0..256 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            check(vec![seed, 0, seed.reverse_bits(), !seed]);
        }
    }

    /// Both forms, and the passage between them, against a plain ordered set.
    #[test]
    fn listed_and_bit_sets_hold_the_same_values() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        for n in [1, 64, super::SMALL, super::SMALL + 1, 5000, 70_000] {
            let mut sets = vec![(Set::empty(n), std::collections::BTreeSet::new()); 3];
            for step in 0..3000 {
                let k = next(3);
                // Close values too, and a full range now and then.
                let i = if step % 3 == 0 {
                    next(n)
                } else {
                    next(n.min(300))
                };
                match next(12) {
                    0..=6 => {
                        sets[k].0.by(i);
                        sets[k].1.insert(i);
                    }
                    7..=9 => {
                        sets[k].0.take_out(i);
                        sets[k].1.remove(&i);
                    }
                    10 => {
                        let other = sets[(k + 1) % 3].clone();
                        sets[k].0.join_set(&other.0);
                        sets[k].1.extend(other.1);
                    }
                    _ if step % 5 == 0 => sets[k] = (Set::empty(n), Default::default()),
                    _ => {}
                }
                assert_eq!(sets[k].0.has(i), sets[k].1.contains(&i));
                assert_eq!(sets[0].0 == sets[1].0, sets[0].1 == sets[1].1);
                if step % 50 == 0 {
                    assert!(sets[k].0.elements().eq(sets[k].1.iter().copied()));
                }
            }
        }
    }
}
