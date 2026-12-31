//! Cuts a function of thousands of instructions into functions of a few hundred.
//!
//! What LLVM spends on a function grows faster than the function: with the square
//! of the calls in it (`InstCombine`, `CodeGenPrepare`), or with the cube of the
//! stores of a basic block (the merging of stores in `DAGCombiner`). A list, a set or
//! a map literal with 2 000 computed elements is such a function, and took minutes.
//!
//! The control-flow graph is seen without the edges of the pending exception
//! (`FnBuilder::check_exception`). There, a block and its immediate postdominator,
//! which it also dominates, bound a part with one way in and one way out: the blocks
//! of a long function form chains of them. Consecutive parts are joined until they
//! are large enough to be a function, called where they were:
//!
//! * the values the part reads from outside are its parameters, and the only one it
//!   leaves to the rest is the result, with the same ids;
//! * a pending exception leaves the part with its default result, and the call has the
//!   check of any other call, with the destination that the part had. All the checks
//!   of a part have the same destination. A part with no check cannot fail and does
//!   not check the stack either, so its call has none: which handler would take that
//!   failure is not known. It has to fit in what a chain without checks may take
//!   (`stack_need`);
//! * what belongs to the frame stays: an `alloca`, and an address inside an object
//!   (which the roots of one frame protect);
//! * from a handler until it clears the exception, everything stays: the check after
//!   a call would see that exception, which is not of the part.
//!
//! Only without debug information: the part is a frame of its own, which the stack
//! trace would show.

use super::cfg::{NONE, dominators, successors};
use super::effects::{instruction_throws, is_check};
use super::operands::*;
use crate::hir::*;
use std::collections::{HashMap, HashSet};

/// A function over this many instructions is cut (the elements of an allocation count).
const LIMIT: usize = 3000;
/// The smallest part that becomes a function.
const PART: usize = 600;
/// The most values that a part receives.
const PARAMETERS: usize = 24;

/// How many instructions `inst` stands for.
fn weight(inst: &Instruction) -> usize {
    match inst {
        Instruction::AllocList { elements } | Instruction::AllocRecord { elements } => {
            1 + elements.len()
        }
        _ => 1,
    }
}

fn size(f: &Function) -> usize {
    (f.blocks.iter().flat_map(|b| &b.instructions))
        .map(|(_, i, _)| weight(i))
        .sum()
}

/// Cuts the long functions of the module; the number of functions made.
pub(crate) fn split(module: &mut Module) -> usize {
    let long: Vec<usize> = (module.functions.iter().enumerate())
        .filter(|(_, f)| f.debug_info.is_none() && super::valid(f) && size(f) > LIMIT)
        .map(|(k, _)| k)
        .collect();
    if long.is_empty() {
        return 0;
    }
    // A function whose callers expect no failure stays whole: its frame and that of a
    // part would be in a chain that nobody measured together.
    let callees = Callees {
        chains: super::stack_need::chains(module),
        do_not_throw: super::effects::do_not_throw(module),
    };
    let mut parts = Vec::new();
    for k in long {
        let f = &mut module.functions[k];
        if !callees.do_not_throw.contains(&f.symbol) {
            parts.extend(cut(f, &callees, PART));
        }
    }
    let made = parts.len();
    for part in parts {
        (module.inline_policies).insert(part.symbol.clone(), InlinePolicy::Never);
        if part.blocks.iter().any(|b| pending_target(b).is_some()) {
            module.checks_deep_stack.insert(part.symbol.clone());
        }
        module.functions.push(part);
    }
    made
}

/// What a part has to know of the functions it calls.
#[derive(Default)]
struct Callees {
    do_not_throw: HashSet<String>,
    /// The stack that each one takes without a check.
    chains: HashMap<String, usize>,
}

/// The blocks of `f` in pieces of about `length` instructions, between which the parts
/// begin and end; the `phi`s alone in the first one. A call and its check stay together.
fn into_pieces(f: &mut Function, length: usize) {
    let mut next = largest_ids(f).1 + 1;
    let mut last: HashMap<BlockId, BlockId> = HashMap::new();
    let mut blocks = Vec::with_capacity(f.blocks.len());
    for mut b in std::mem::take(&mut f.blocks) {
        let id = b.id;
        let phis = (b.instructions.iter())
            .take_while(|(_, i, _)| matches!(i, Instruction::Phi { .. }))
            .count();
        // After the last check there is only what it decides.
        let last_check = (b.instructions.iter()).rposition(|(_, i, _)| is_check(i));
        let end = last_check.map_or(b.instructions.len(), |c| c.saturating_sub(1));
        let mut cuts = Vec::new();
        let mut from = 0;
        for k in 1..=end.min(b.instructions.len().saturating_sub(1)) {
            if k == phis || (k > phis && k - from >= length) {
                cuts.push(k);
                from = k;
            }
        }
        if phis > 0 && phis == b.instructions.len() {
            cuts = vec![phis];
        }
        let mut current = id;
        let mut start = 0;
        let mut rest = std::mem::take(&mut b.instructions).into_iter();
        for k in cuts {
            blocks.push(BasicBlock {
                id: current,
                instructions: rest.by_ref().take(k - start).collect(),
                terminator: Terminator::Branch(BlockId(next)),
            });
            (current, start, next) = (BlockId(next), k, next + 1);
        }
        blocks.push(BasicBlock {
            id: current,
            instructions: rest.collect(),
            terminator: b.terminator,
        });
        last.insert(id, current);
    }
    f.blocks = blocks;
    for (_, inst, _) in f.blocks.iter_mut().flat_map(|b| &mut b.instructions) {
        if let Instruction::Phi { incoming, .. } = inst {
            for (from, _) in incoming {
                *from = last.get(from).copied().unwrap_or(*from);
            }
        }
    }
}

/// Where the exception pending at the end of a block goes.
#[derive(Clone, PartialEq, Debug)]
enum Exit {
    /// A block that only returns this constant.
    Returns(String),
    Handler(BlockId),
}

/// The graph of a function in pieces, without the edges of the pending exception.
struct Graph {
    index: HashMap<BlockId, usize>,
    successors: Vec<Vec<usize>>,
    predecessors: Vec<Vec<usize>>,
    /// The pending exception that each block sends away, and the block it goes to.
    exits: Vec<Option<(Exit, BlockId)>>,
    children: Vec<Vec<usize>>,
    /// The order of each block in the dominator tree, and the end of what it dominates.
    span: Vec<(usize, usize)>,
    order: Vec<usize>,
    /// The end of the part that begins at each block, or [`NONE`].
    next: Vec<usize>,
}

impl Graph {
    fn new(f: &Function) -> Graph {
        let n = f.blocks.len();
        let index: HashMap<BlockId, usize> = (f.blocks.iter().enumerate())
            .map(|(k, b)| (b.id, k))
            .collect();
        // Two more nodes: before the entry and the handlers, and after every end.
        let (root, end) = (n, n + 1);
        let (mut succ, mut pred) = (vec![Vec::new(); n + 2], vec![Vec::new(); n + 2]);
        let mut exits = vec![None; n];
        let mut starts = vec![0];
        for (k, b) in f.blocks.iter().enumerate() {
            let pending = pending_target(b);
            if let Some(target) = pending {
                let t = &f.blocks[index[&target]];
                let exit = match &t.terminator {
                    Terminator::Return(None) if t.instructions.is_empty() => {
                        Exit::Returns(String::new())
                    }
                    Terminator::Return(Some(Operand::Constant(c))) if t.instructions.is_empty() => {
                        Exit::Returns(format!("{c:?}"))
                    }
                    _ => Exit::Handler(target),
                };
                exits[k] = Some((exit, target));
                starts.push(index[&target]);
            }
            let mut seen = HashSet::new();
            for s in successors(&b.terminator) {
                if Some(s) != pending && seen.insert(s) {
                    succ[k].push(index[&s]);
                    pred[index[&s]].push(k);
                }
            }
            if succ[k].is_empty() {
                succ[k].push(end);
                pred[end].push(k);
            }
        }
        starts.sort_unstable();
        starts.dedup();
        for s in starts {
            succ[root].push(s);
            pred[s].push(root);
        }
        let (idom, _) = dominators(std::iter::once(root), &succ, &pred);
        let (postdom, _) = dominators(std::iter::once(end), &pred, &succ);
        let mut children = vec![Vec::new(); n + 2];
        for k in 0..n {
            if idom[k] != NONE {
                children[idom[k]].push(k);
            }
        }
        let mut span = vec![(NONE, NONE); n + 2];
        let mut order = Vec::with_capacity(n + 2);
        let mut way = vec![(root, 0)];
        while let Some((b, k)) = way.last_mut() {
            if *k == 0 {
                span[*b].0 = order.len();
                order.push(*b);
            }
            if let Some(&c) = children[*b].get(*k) {
                *k += 1;
                way.push((c, 0));
            } else {
                span[*b].1 = order.len();
                way.pop();
            }
        }
        let next = (0..n)
            .map(|k| {
                let p = postdom[k];
                if p < n && idom[p] == k { p } else { NONE }
            })
            .collect();
        Graph {
            index,
            successors: succ,
            predecessors: pred,
            exits,
            children,
            span,
            order,
            next,
        }
    }

    fn dominates(&self, a: usize, b: usize) -> bool {
        self.span[b].0 != NONE && (self.span[a].0..self.span[a].1).contains(&self.span[b].0)
    }

    /// The blocks from `from` to right before `to`, of the same chain.
    fn between(&self, from: usize, to: usize) -> impl Iterator<Item = usize> {
        let (start, stop) = self.span[from];
        let (skip, after) = self.span[to];
        (self.order[start..skip].iter())
            .chain(&self.order[after..stop])
            .copied()
    }
}

/// The destination of the pending exception, if the block ends in its check.
fn pending_target(b: &BasicBlock) -> Option<BlockId> {
    let Terminator::CondBranch {
        cond: Operand::Val(c),
        then_block,
        ..
    } = &b.terminator
    else {
        return None;
    };
    let [
        ..,
        (p, check, _),
        (v, Instruction::ICmp(ICmpOp::Ne, Operand::Val(x), zero), _),
    ] = b.instructions.as_slice()
    else {
        return None;
    };
    (is_check(check) && v == c && x == p && matches!(zero, Operand::Constant(Constant::Int(0))))
        .then_some(*then_block)
}

/// Does the block have to stay in the function?
fn stays(b: &BasicBlock, addresses: &HashSet<ValueId>, do_not_throw: &HashSet<String>) -> bool {
    let checked = pending_target(b).is_some();
    let n = b.instructions.len();
    (b.instructions.iter().enumerate()).any(|(k, (v, inst, _))| {
        addresses.contains(v)
            || match inst {
                Instruction::Alloca(_) => true,
                Instruction::AllocObject { class_id, .. } => {
                    *class_id == crate::lower::async_sm::ASYNC_FRAME_ID
                }
                _ if is_check(inst) => !(checked && k + 2 == n),
                // Checked later, by whatever comes after.
                _ => {
                    instruction_throws(inst, do_not_throw)
                        && !b
                            .instructions
                            .get(k + 1)
                            .is_some_and(|(_, i, _)| is_check(i))
                }
            }
    })
}

/// The blocks that begin with an exception pending, or that may.
fn with_exception(f: &Function, graph: &Graph, do_not_throw: &HashSet<String>) -> Vec<bool> {
    let clears = |i: &Instruction| matches!(i, Instruction::CallRuntime { name, .. } if name == "dartforge_exception_clear");
    let mut pending = vec![false; f.blocks.len()];
    let mut open: Vec<usize> = (graph.exits.iter().flatten())
        .map(|(_, target)| graph.index[target])
        .collect();
    for (k, b) in f.blocks.iter().enumerate() {
        // Thrown here, and left to the blocks that come next.
        let last = (b.instructions.iter())
            .rposition(|(_, i, _)| is_check(i) || clears(i) || instruction_throws(i, do_not_throw));
        if last.is_some_and(|n| instruction_throws(&b.instructions[n].1, do_not_throw)) {
            open.extend(&graph.successors[k]);
        }
    }
    while let Some(k) = open.pop() {
        if k < f.blocks.len() && !std::mem::replace(&mut pending[k], true) {
            let b = &f.blocks[k];
            if !b.instructions.iter().any(|(_, i, _)| clears(i)) {
                open.extend(&graph.successors[k]);
            }
        }
    }
    pending
}

/// What the parts of `f` are found with.
struct Cutter<'a> {
    f: &'a Function,
    callees: &'a Callees,
    /// The smallest part.
    part: usize,
    graph: Graph,
    types: HashMap<ValueId, Type>,
    /// The block of each value, and the blocks that read it (of a `phi`, also the one
    /// each value comes from).
    defined: HashMap<ValueId, usize>,
    uses: HashMap<ValueId, Vec<usize>>,
    /// The addresses inside an object.
    addresses: HashSet<ValueId>,
    /// The blocks that stay in the function.
    fixed: Vec<bool>,
    /// The weight of what each block dominates.
    below: Vec<usize>,
}

/// A part: its first block, the one after it, and what the call gives.
struct Part {
    from: usize,
    to: usize,
    result: Option<ValueId>,
}

fn has_phi(b: &BasicBlock) -> bool {
    matches!(
        b.instructions.first(),
        Some((_, Instruction::Phi { .. }, _))
    )
}

impl<'a> Cutter<'a> {
    fn new(f: &'a Function, callees: &'a Callees, part: usize) -> Self {
        let graph = Graph::new(f);
        let addresses: HashSet<ValueId> = crate::derived::owners(f).into_keys().collect();
        let mut defined = HashMap::new();
        let mut uses: HashMap<ValueId, Vec<usize>> = HashMap::new();
        for (k, b) in f.blocks.iter().enumerate() {
            let mut read = |o: &Operand, at: usize| {
                if let Operand::Val(v) = o {
                    let places = uses.entry(*v).or_default();
                    if places.last() != Some(&at) {
                        places.push(at);
                    }
                }
            };
            for (v, inst, _) in &b.instructions {
                defined.insert(*v, k);
                if let Instruction::Phi { incoming, .. } = inst {
                    for (from, o) in incoming {
                        read(o, graph.index.get(from).copied().unwrap_or(k));
                    }
                }
                operands(inst, &mut |o| read(o, k));
            }
            terminator_operands(&b.terminator, &mut |o| read(o, k));
        }
        let mut below: Vec<usize> = (f.blocks.iter())
            .map(|b| {
                1 + b
                    .instructions
                    .iter()
                    .map(|(_, i, _)| weight(i))
                    .sum::<usize>()
            })
            .collect();
        below.resize(f.blocks.len() + 2, 0);
        for &b in graph.order.iter().rev() {
            below[b] += graph.children[b].iter().map(|&c| below[c]).sum::<usize>();
        }
        Cutter {
            fixed: (f.blocks.iter())
                .zip(with_exception(f, &graph, &callees.do_not_throw))
                .map(|(b, pending)| pending || stays(b, &addresses, &callees.do_not_throw))
                .collect(),
            callees,
            addresses,
            types: function_types(f),
            f,
            part,
            graph,
            defined,
            uses,
            below,
        }
    }

    /// The parts of the function, none inside another.
    fn parts(&self) -> Vec<Part> {
        let mut found = Vec::new();
        // The first block of each chain still to be seen.
        let mut chains: Vec<usize> = self.graph.children[self.f.blocks.len()].clone();
        while let Some(first) = chains.pop() {
            let mut chain = vec![first];
            while let Some(&b) = chain.last()
                && self.graph.next[b] != NONE
            {
                chain.push(self.graph.next[b]);
            }
            if self.below[first] < self.part {
                continue;
            }
            self.parts_of(&chain, &mut found, &mut chains);
        }
        found
    }

    /// Joins the links of a chain (`chain[k]` up to `chain[k + 1]`) into parts. What a
    /// link too large for that has inside goes to `chains`.
    fn parts_of(&self, chain: &[usize], found: &mut Vec<Part>, chains: &mut Vec<usize>) {
        let graph = &self.graph;
        let links = chain.len() - 1;
        let inner = |k: usize, chains: &mut Vec<usize>| {
            let after = chain.get(k + 1).copied();
            chains.extend(
                graph.children[chain[k]]
                    .iter()
                    .filter(|c| Some(**c) != after),
            );
        };
        inner(links, chains);
        // The link of each block, of those that may be in a part.
        let mut link_of: HashMap<usize, usize> = HashMap::new();
        let mut whole = vec![false; links];
        for k in 0..links {
            let own = self.below[chain[k]] - self.below[chain[k + 1]];
            whole[k] = own <= 4 * self.part
                && graph
                    .between(chain[k], chain[k + 1])
                    .all(|b| !self.fixed[b]);
            if whole[k] {
                link_of.extend(graph.between(chain[k], chain[k + 1]).map(|b| (b, k)));
            } else {
                inner(k, chains);
            }
        }
        // The values that go out of each link, and the last one that reads them.
        let mut leaving: Vec<Vec<(ValueId, usize)>> = vec![Vec::new(); links];
        for (k, leaving) in leaving.iter_mut().enumerate().filter(|(k, _)| whole[*k]) {
            for b in graph.between(chain[k], chain[k + 1]) {
                for (v, _, _) in &self.f.blocks[b].instructions {
                    let last = (self.uses.get(v).into_iter().flatten())
                        .map(|u| link_of.get(u).copied().unwrap_or(NONE))
                        .max();
                    if let Some(last) = last
                        && last > k
                    {
                        leaving.push((*v, last));
                    }
                }
            }
        }
        let mut from = 0;
        while from < links {
            // A part begins where no `phi` depends on the way in.
            if !whole[from] || has_phi(&self.f.blocks[chain[from]]) {
                from += 1;
                continue;
            }
            let mut weight = 0;
            let mut alive: Vec<(ValueId, usize)> = Vec::new();
            let mut exit: Option<Exit> = None;
            let mut to = from;
            let mut end = None;
            while to < links && whole[to] && weight < 4 * self.part {
                // One way in, also for the blocks between two links, one way out and one place for
                // the pending exception.
                let inside = |b: usize| link_of.get(&b).is_some_and(|k| (from..=to).contains(k));
                let one = graph.between(chain[to], chain[to + 1]).all(|b| {
                    let entered =
                        b == chain[from] || graph.predecessors[b].iter().all(|&p| inside(p));
                    // A loop without an end has no way to the postdominator.
                    let stays =
                        (graph.successors[b].iter()).all(|&s| inside(s) || s == chain[to + 1]);
                    let left = match (&graph.exits[b], &exit) {
                        (None, _) => true,
                        (Some((e, _)), None) => {
                            exit = Some(e.clone());
                            true
                        }
                        (Some((e, _)), Some(x)) => e == x,
                    };
                    entered && stays && left
                });
                if !one {
                    break;
                }
                weight += self.below[chain[to]] - self.below[chain[to + 1]];
                alive.extend(&leaving[to]);
                alive.retain(|(_, last)| *last > to);
                to += 1;
                if (weight >= self.part || (to == links && weight >= self.part / 4))
                    && alive.len() <= 1
                    && !has_phi(&self.f.blocks[chain[to]])
                {
                    end = Some(alive.first().map(|(v, _)| *v));
                    break;
                }
            }
            if let Some(result) = end {
                let part = Part {
                    from: chain[from],
                    to: chain[to],
                    result,
                };
                if self.fits(&part) {
                    found.push(part);
                    from = to;
                    continue;
                }
            }
            // What was too large to be grouped is looked at inside.
            for k in from..to.max(from + 1) {
                inner(k, chains);
            }
            from = to.max(from + 1);
        }
    }

    /// The values that the part reads and does not have.
    fn parameters(&self, part: &Part) -> Vec<ValueId> {
        let blocks: HashSet<usize> = self.graph.between(part.from, part.to).collect();
        let mut seen = HashSet::new();
        let mut found = Vec::new();
        for b in self.graph.between(part.from, part.to) {
            let mut read = |o: &Operand| {
                if let Operand::Val(v) = o
                    && self.defined.get(v).is_none_or(|d| !blocks.contains(d))
                    && seen.insert(*v)
                {
                    found.push(*v);
                }
            };
            let block = &self.f.blocks[b];
            (block.instructions.iter()).for_each(|(_, i, _)| operands(i, &mut read));
            terminator_operands(&block.terminator, &mut read);
        }
        found
    }

    /// Can the part be called: few parameters, of the types that a call passes, and a
    /// result that only what comes after it reads?
    fn fits(&self, part: &Part) -> bool {
        let passes = |v: &ValueId| {
            matches!(
                self.types.get(v),
                Some(Type::Ref | Type::I64 | Type::F64 | Type::I1)
            )
        };
        let parameters = self.parameters(part);
        let inside =
            |b: usize| self.graph.dominates(part.from, b) && !self.graph.dominates(part.to, b);
        parameters.len() <= PARAMETERS
            && parameters.iter().chain(&part.result).all(passes)
            // An address inside an object stays with the frame that protects it.
            && !(parameters.iter()).any(|v| self.addresses.contains(v))
            && part.result.iter().all(|v| {
                (self.uses[v].iter()).all(|&u| inside(u) || self.graph.dominates(part.to, u))
            })
            && self.same_at_handler(part)
            && self.has_room(part, parameters.len())
    }

    /// May the part run without a check of the stack, if it has none to report it?
    fn has_room(&self, part: &Part, parameters: usize) -> bool {
        let blocks = || self.graph.between(part.from, part.to);
        if blocks().any(|b| self.graph.exits[b].is_some()) {
            return true;
        }
        let instructions = || blocks().flat_map(|b| &self.f.blocks[b].instructions);
        let below = instructions()
            .filter_map(|(_, i, _)| match i {
                Instruction::CallStatic { symbol, .. } => self.callees.chains.get(symbol),
                _ => None,
            })
            .max();
        256 + super::stack_need::values(instructions()) + 24 * parameters + below.unwrap_or(&0)
            <= super::stack_need::UNCHECKED_CHAIN
    }

    /// Does the handler of the part take the same values whatever the check that led to
    /// it, and none that the part computes?
    fn same_at_handler(&self, part: &Part) -> bool {
        let exit =
            (self.graph.between(part.from, part.to)).find_map(|b| self.graph.exits[b].as_ref());
        let Some((Exit::Handler(target), _)) = exit else {
            return true;
        };
        let inside =
            |b: usize| self.graph.dominates(part.from, b) && !self.graph.dominates(part.to, b);
        (self.f.blocks[self.graph.index[target]].instructions.iter()).all(|(_, i, _)| {
            let Instruction::Phi { incoming, .. } = i else {
                return true;
            };
            let mut values = (incoming.iter())
                .filter(|(p, _)| self.graph.index.get(p).is_some_and(|&b| inside(b)))
                .map(|(_, o)| o);
            let Some(first) = values.next() else {
                return true;
            };
            let outside = !matches!(first, Operand::Val(v)
                if self.defined.get(v).is_some_and(|&d| inside(d)));
            outside && values.all(|o| o == first)
        })
    }
}

/// Cuts `f`; the functions made from its parts.
fn cut(f: &mut Function, callees: &Callees, part: usize) -> Vec<Function> {
    let original = f.clone();
    into_pieces(f, (part / 16).max(2));
    let whole = std::mem::replace(f, original);
    let cutter = Cutter::new(&whole, callees, part);
    let parts = cutter.parts();
    if parts.is_empty() {
        return Vec::new();
    }
    let (mut value, _) = largest_ids(&whole);
    let mut made = Vec::with_capacity(parts.len());
    // The blocks that left the function, and the call that took the place of a part.
    let mut gone = vec![false; whole.blocks.len()];
    let mut calls: HashMap<usize, BasicBlock> = HashMap::new();
    let mut sent: HashMap<BlockId, BlockId> = HashMap::new();
    for (k, part) in parts.iter().enumerate() {
        let symbol = format!("{}$part{k}", whole.symbol);
        let ty = part.result.map_or(Type::Ref, |v| cutter.types[&v]);
        let parameters = cutter.parameters(part);
        let id = whole.blocks[part.from].id;
        let to = whole.blocks[part.to].id;
        // The entry of a function has the id 0 and no way back to it.
        let names: HashMap<BlockId, BlockId> = (cutter.graph.between(part.from, part.to))
            .enumerate()
            .map(|(n, b)| (whole.blocks[b].id, BlockId(n as u32 + 1)))
            .collect();
        let count = names.len() as u32;
        let (done, failed) = (BlockId(count + 1), BlockId(count + 2));
        let mut blocks = vec![BasicBlock {
            id: BlockId(0),
            instructions: Vec::new(),
            terminator: Terminator::Branch(names[&id]),
        }];
        let mut target = None;
        for b in cutter.graph.between(part.from, part.to) {
            gone[b] = true;
            let mut copy = whole.blocks[b].clone();
            copy.id = names[&copy.id];
            for (_, inst, _) in &mut copy.instructions {
                if let Instruction::Phi { incoming, .. } = inst {
                    (incoming.iter_mut()).for_each(|(from, _)| *from = names[from]);
                }
            }
            if let Some((_, t)) = &cutter.graph.exits[b] {
                target.get_or_insert(*t);
                sent.insert(whole.blocks[b].id, id);
            }
            let pending = cutter.graph.exits[b].is_some();
            let mut first = true;
            successors_mut(&mut copy.terminator, &mut |s| {
                // The first destination of a check is that of the exception.
                *s = if pending && std::mem::take(&mut first) {
                    failed
                } else if *s == to {
                    done
                } else {
                    names[s]
                };
            });
            blocks.push(copy);
        }
        let end = |id, value| BasicBlock {
            id,
            instructions: Vec::new(),
            terminator: Terminator::Return(Some(value)),
        };
        blocks.push(end(
            done,
            part.result.map_or(default_constant(ty), Operand::Val),
        ));
        if target.is_some() {
            blocks.push(end(failed, default_constant(ty)));
        }
        let mut new = || {
            value += 1;
            ValueId(value)
        };
        let result = part.result.unwrap_or_else(&mut new);
        let call = Instruction::CallStatic {
            symbol: symbol.clone(),
            args: parameters.iter().map(|v| Operand::Val(*v)).collect(),
            ret_ty: ty,
        };
        let mut instructions = vec![(result, call, ty)];
        let terminator = match target {
            Some(target) => {
                let (pending, failed) = (new(), new());
                let check = Instruction::CallRuntime {
                    name: "dartforge_exception_pending".to_string(),
                    args: Vec::new(),
                    ret_ty: Type::I8,
                };
                let zero = Operand::Constant(Constant::Int(0));
                let compare = Instruction::ICmp(ICmpOp::Ne, Operand::Val(pending), zero);
                instructions.push((pending, check, Type::I8));
                instructions.push((failed, compare, Type::I1));
                Terminator::CondBranch {
                    cond: Operand::Val(failed),
                    then_block: target,
                    else_block: to,
                }
            }
            None => Terminator::Branch(to),
        };
        calls.insert(
            part.from,
            BasicBlock {
                id,
                instructions,
                terminator,
            },
        );
        made.push(Function {
            symbol,
            name: whole.name.clone(),
            params: (parameters.iter())
                .map(|v| (*v, format!("v{}", v.0), cutter.types[v]))
                .collect(),
            return_ty: ty,
            blocks,
            debug_info: None,
        });
    }
    let mut blocks = Vec::new();
    for (k, b) in whole.blocks.iter().enumerate() {
        if let Some(call) = calls.remove(&k) {
            blocks.push(call);
        } else if !gone[k] {
            blocks.push(b.clone());
        }
    }
    // The handlers hear of the call instead of the checks that went into the part.
    for (_, inst, _) in blocks.iter_mut().flat_map(|b| &mut b.instructions) {
        if let Instruction::Phi { incoming, .. } = inst {
            let mut seen = HashSet::new();
            incoming.retain_mut(|(from, _)| match sent.get(from) {
                Some(call) => {
                    *from = *call;
                    seen.insert(*call)
                }
                None => true,
            });
        }
    }
    f.blocks = blocks;
    super::simplify::remove_unreachable(f);
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(n: i64) -> Operand {
        Operand::Constant(Constant::Int(n))
    }

    /// A random function of calls, additions, branches, loops, handlers and returns.
    struct Maker<'a> {
        random: &'a mut dyn FnMut(usize) -> usize,
        blocks: Vec<BasicBlock>,
        values: u32,
        /// The block of the handler and what each check gives to its `phi`.
        handler: Option<(BlockId, Vec<(BlockId, Operand)>)>,
        current: BlockId,
    }

    impl Maker<'_> {
        fn block(&mut self) -> BlockId {
            let id = BlockId(self.blocks.len() as u32);
            self.blocks.push(BasicBlock {
                id,
                instructions: Vec::new(),
                terminator: Terminator::Unreachable,
            });
            id
        }

        fn emit(&mut self, inst: Instruction, ty: Type) -> Operand {
            self.values += 1;
            let v = ValueId(self.values);
            let block = &mut self.blocks[self.current.0 as usize];
            block.instructions.push((v, inst, ty));
            Operand::Val(v)
        }

        fn end(&mut self, terminator: Terminator) {
            self.blocks[self.current.0 as usize].terminator = terminator;
        }

        fn any(&mut self, scope: &[Operand]) -> Operand {
            // Often a recent one, as in a program.
            let n = scope.len();
            let k = if (self.random)(3) > 0 {
                n - 1 - (self.random)(n.min(3))
            } else {
                (self.random)(n)
            };
            scope[k].clone()
        }

        fn call(&mut self, scope: &mut Vec<Operand>) {
            let args = vec![self.any(scope), self.any(scope)];
            let v = self.emit(
                Instruction::CallStatic {
                    symbol: "external".into(),
                    args,
                    ret_ty: Type::I64,
                },
                Type::I64,
            );
            let check = Instruction::CallRuntime {
                name: "dartforge_exception_pending".into(),
                args: Vec::new(),
                ret_ty: Type::I8,
            };
            let p = self.emit(check, Type::I8);
            let c = self.emit(Instruction::ICmp(ICmpOp::Ne, p, int(0)), Type::I1);
            let given = self.any(scope);
            let then_block = match &mut self.handler {
                Some((h, incoming)) => {
                    // The same value from most of the checks.
                    let given = match incoming.last() {
                        Some((_, last)) if scope.contains(last) && (self.random)(20) > 0 => {
                            last.clone()
                        }
                        _ => given,
                    };
                    incoming.push((self.current, given));
                    *h
                }
                None => {
                    let exit = self.block();
                    self.blocks[exit.0 as usize].terminator = Terminator::Return(Some(int(0)));
                    exit
                }
            };
            let else_block = self.block();
            self.end(Terminator::CondBranch {
                cond: c,
                then_block,
                else_block,
            });
            self.current = else_block;
            scope.push(v);
        }

        fn condition(&mut self, scope: &[Operand]) -> Operand {
            let (a, k) = (self.any(scope), (self.random)(6) as i64);
            let low = self.emit(Instruction::And(a, int(7)), Type::I64);
            self.emit(Instruction::ICmp(ICmpOp::Ne, low, int(k)), Type::I1)
        }

        /// Statements that leave the block open.
        fn body(&mut self, scope: &mut Vec<Operand>, count: usize, depth: usize) {
            for _ in 0..count {
                match (self.random)(if depth == 0 { 7 } else { 12 }) {
                    0..=3 => self.call(scope),
                    4..=6 => {
                        let (a, b) = (self.any(scope), self.any(scope));
                        let v = self.emit(Instruction::Add(a, b), Type::I64);
                        scope.push(v);
                    }
                    7 | 8 => {
                        let cond = self.condition(scope);
                        let (then_block, else_block) = (self.block(), self.block());
                        self.end(Terminator::CondBranch {
                            cond,
                            then_block,
                            else_block,
                        });
                        let join = self.block();
                        let mut incoming = Vec::new();
                        for side in [then_block, else_block] {
                            self.current = side;
                            let mut inner = scope.clone();
                            let count = (self.random)(12);
                            self.body(&mut inner, count, depth - 1);
                            if side == then_block && (self.random)(8) == 0 {
                                let v = self.any(&inner);
                                self.end(Terminator::Return(Some(v)));
                                continue;
                            }
                            incoming.push((self.current, self.any(&inner)));
                            self.end(Terminator::Branch(join));
                        }
                        self.current = join;
                        let phi = Instruction::Phi {
                            ty: Type::I64,
                            incoming,
                        };
                        scope.push(self.emit(phi, Type::I64));
                    }
                    9 | 10 => {
                        let header = self.block();
                        let start = (self.current, self.any(scope));
                        self.end(Terminator::Branch(header));
                        self.current = header;
                        let phi = Instruction::Phi {
                            ty: Type::I64,
                            incoming: vec![start],
                        };
                        let v = self.emit(phi, Type::I64);
                        let mut inner = scope.clone();
                        inner.push(v.clone());
                        let count = 1 + (self.random)(16);
                        self.body(&mut inner, count, depth - 1);
                        let cond = self.condition(&inner);
                        let back = (self.current, self.any(&inner));
                        let after = self.block();
                        self.end(Terminator::CondBranch {
                            cond,
                            then_block: header,
                            else_block: after,
                        });
                        if let Instruction::Phi { incoming, .. } =
                            &mut self.blocks[header.0 as usize].instructions[0].1
                        {
                            incoming.push(back);
                        }
                        self.current = after;
                        scope.push(v);
                    }
                    _ => {
                        let handler = self.block();
                        let outer = self.handler.replace((handler, Vec::new()));
                        let mut inner = scope.clone();
                        let count = 1 + (self.random)(24);
                        self.body(&mut inner, count, depth - 1);
                        let join = self.block();
                        let mut last = vec![(self.current, self.any(&inner))];
                        self.end(Terminator::Branch(join));
                        let (_, incoming) = std::mem::replace(&mut self.handler, outer).unwrap();
                        self.current = handler;
                        if !incoming.is_empty() {
                            let phi = Instruction::Phi {
                                ty: Type::I64,
                                incoming,
                            };
                            let v = self.emit(phi, Type::I64);
                            // The tests of the clauses come before the exception is cleared.
                            let mut sum = v.clone();
                            for _ in 0..(self.random)(40) {
                                sum = self.emit(Instruction::Add(sum, int(1)), Type::I64);
                            }
                            if (self.random)(2) == 0 {
                                let next = self.block();
                                self.end(Terminator::Branch(next));
                                self.current = next;
                            }
                            let clear = Instruction::CallRuntime {
                                name: "dartforge_exception_clear".into(),
                                args: Vec::new(),
                                ret_ty: Type::Void,
                            };
                            self.emit(clear, Type::Void);
                            last.push((self.current, sum));
                            self.end(Terminator::Branch(join));
                        }
                        self.current = join;
                        let phi = Instruction::Phi {
                            ty: Type::I64,
                            incoming: last,
                        };
                        scope.push(self.emit(phi, Type::I64));
                    }
                }
            }
        }
    }

    fn function(random: &mut dyn FnMut(usize) -> usize) -> Function {
        let mut maker = Maker {
            random,
            blocks: Vec::new(),
            values: 2,
            handler: None,
            current: BlockId(0),
        };
        maker.block();
        let mut scope = vec![Operand::Val(ValueId(1)), Operand::Val(ValueId(2))];
        let count = 6 + (maker.random)(40);
        maker.body(&mut scope, count, 3);
        let v = maker.any(&scope);
        maker.end(Terminator::Return(Some(v)));
        let mut f = Function {
            symbol: "f".into(),
            name: "f".into(),
            params: vec![
                (ValueId(1), "a".into(), Type::I64),
                (ValueId(2), "b".into(), Type::I64),
            ],
            return_ty: Type::I64,
            blocks: maker.blocks,
            debug_info: None,
        };
        crate::optimize::simplify::remove_unreachable(&mut f);
        f
    }

    /// Runs a function: what each call of `external` received, and the pending exception.
    #[derive(Default, PartialEq, Debug)]
    struct Run {
        calls: Vec<(i64, i64)>,
        pending: bool,
        seed: i64,
        /// How many blocks may still run: a loop may have no call.
        blocks: usize,
    }

    impl Run {
        /// The result; `None` after a number of calls.
        fn run(&mut self, all: &HashMap<&str, &Function>, name: &str, args: &[i64]) -> Option<i64> {
            let f = all[name];
            assert_eq!(f.params.len(), args.len());
            let mut env: HashMap<ValueId, i64> = f
                .params
                .iter()
                .map(|p| p.0)
                .zip(args.iter().copied())
                .collect();
            let blocks: HashMap<BlockId, &BasicBlock> =
                f.blocks.iter().map(|b| (b.id, b)).collect();
            assert_eq!(blocks.len(), f.blocks.len());
            assert_eq!(f.blocks[0].id, BlockId(0));
            let (mut from, mut at) = (None, BlockId(0));
            loop {
                let block = blocks[&at];
                self.blocks = self.blocks.checked_sub(1)?;
                let mut phis = Vec::new();
                for (v, inst, _) in &block.instructions {
                    if !matches!(inst, Instruction::Phi { .. }) {
                        env.extend(phis.drain(..));
                    }
                    let get = |o: &Operand| match o {
                        Operand::Val(v) => env[v],
                        Operand::Constant(Constant::Int(n)) => *n,
                        o => panic!("{o:?}"),
                    };
                    let value = match inst {
                        Instruction::Phi { incoming, .. } => {
                            let (_, o) = incoming.iter().find(|(p, _)| Some(*p) == from).unwrap();
                            phis.push((*v, get(o)));
                            continue;
                        }
                        Instruction::Add(a, b) => get(a).wrapping_add(get(b)),
                        Instruction::And(a, b) => get(a) & get(b),
                        Instruction::ICmp(ICmpOp::Ne, a, b) => i64::from(get(a) != get(b)),
                        Instruction::CallRuntime { name, .. } if name.ends_with("pending") => {
                            i64::from(self.pending)
                        }
                        Instruction::CallRuntime { .. } => {
                            self.pending = false;
                            0
                        }
                        Instruction::CallStatic { symbol, args, .. } if symbol == "external" => {
                            assert!(!self.pending, "a call with an exception pending");
                            let (a, b) = (get(&args[0]), get(&args[1]));
                            self.calls.push((a, b));
                            if self.calls.len() > 400 {
                                return None;
                            }
                            let n = self.calls.len() as i64;
                            let v = (a ^ b.rotate_left(17) ^ self.seed)
                                .wrapping_add(n)
                                .wrapping_mul(0x9e37_79b9_7f4a_7c15_u64 as i64)
                                >> 7;
                            self.pending = v & 0xf000 == 0;
                            v
                        }
                        Instruction::CallStatic { symbol, args, .. } => {
                            // The check after it would take that exception for one of the part.
                            assert!(!self.pending, "a part with an exception pending");
                            let args: Vec<i64> = args.iter().map(get).collect();
                            self.run(all, symbol, &args)?
                        }
                        i => panic!("{i:?}"),
                    };
                    env.insert(*v, value);
                }
                env.extend(phis);
                let get = |o: &Operand| match o {
                    Operand::Val(v) => env[v],
                    Operand::Constant(Constant::Int(n)) => *n,
                    Operand::Constant(Constant::Null) => 0,
                    o => panic!("{o:?}"),
                };
                from = Some(at);
                at = match &block.terminator {
                    Terminator::Return(Some(o)) => return Some(get(o)),
                    Terminator::Branch(b) => *b,
                    Terminator::CondBranch {
                        cond,
                        then_block,
                        else_block,
                    } => {
                        if get(cond) != 0 {
                            *then_block
                        } else {
                            *else_block
                        }
                    }
                    t => panic!("{t:?}"),
                };
            }
        }
    }

    #[test]
    fn the_parts_of_a_function_do_what_it_did() {
        let mut state = 0x51_7cc1_b727_2202_u64;
        let mut random = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 33) as usize % n
        };
        let (mut made, mut in_handlers) = (0, 0);
        for round in 0..400 {
            let whole = function(&mut random);
            let mut rest = whole.clone();
            let parts = cut(&mut rest, &Callees::default(), 8 + round % 40);
            made += parts.len();
            in_handlers += usize::from(rest.blocks.iter().any(|b| {
                b.instructions.iter().any(|(_, i, _)| {
                    matches!(i, Instruction::CallStatic { symbol, .. } if symbol != "external")
                }) && b.terminator_leads_to_phi(&rest)
            }));
            let one = HashMap::from([("f", &whole)]);
            let mut all = HashMap::from([("f", &rest)]);
            all.extend(parts.iter().map(|p| (p.symbol.as_str(), p)));
            for seed in 0..6 {
                let (mut a, mut b) = (Run::default(), Run::default());
                (a.seed, b.seed) = (seed, seed);
                (a.blocks, b.blocks) = (10_000, 100_000);
                let before = a.run(&one, "f", &[seed, 5]);
                if a.blocks == 0 {
                    continue;
                }
                let after = b.run(&all, "f", &[seed, 5]);
                (a.blocks, b.blocks) = (0, 0);
                assert_eq!(
                    (before, a),
                    (after, b),
                    "round {round}: {whole:?}\n{rest:?}\n{parts:?}"
                );
            }
        }
        assert!(
            made > 1000 && in_handlers > 20,
            "{made} parts, {in_handlers} inside a handler"
        );
    }

    impl BasicBlock {
        /// Does the exception pending at the end go to a block with a `phi`?
        fn terminator_leads_to_phi(&self, f: &Function) -> bool {
            pending_target(self).is_some_and(|t| f.blocks.iter().any(|b| b.id == t && has_phi(b)))
        }
    }

    /// 4 000 instructions in one block, each on the value of the one before.
    fn line(inst: impl Fn(u32) -> Instruction) -> Function {
        Function {
            symbol: "f".into(),
            name: "f".into(),
            params: vec![(ValueId(0), "a".into(), Type::I64)],
            return_ty: Type::I64,
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: (1..=4000)
                    .map(|k| (ValueId(k), inst(k - 1), Type::I64))
                    .collect(),
                terminator: Terminator::Return(Some(Operand::Val(ValueId(4000)))),
            }],
            debug_info: None,
        }
    }

    #[test]
    fn a_long_line_becomes_a_line_of_parts() {
        let mut f = line(|k| Instruction::Add(Operand::Val(ValueId(k)), int(1)));
        let parts = cut(&mut f, &Callees::default(), PART);
        assert_eq!(parts.len(), 7);
        assert!(
            parts.iter().all(|p| size(p) < PART + PART / 8),
            "{:?}",
            parts.iter().map(size).collect::<Vec<_>>()
        );
        assert!(size(&f) < PART);
    }

    #[test]
    fn a_part_that_cannot_fail_is_called_without_a_check_and_fits_in_the_stack_left() {
        for (chain, made) in [(16 << 10, 7), (47 << 10, 0)] {
            let callees = Callees {
                do_not_throw: HashSet::from(["g".to_string()]),
                chains: HashMap::from([("g".to_string(), chain)]),
            };
            let mut f = line(|k| Instruction::CallStatic {
                symbol: "g".into(),
                args: vec![Operand::Val(ValueId(k))],
                ret_ty: Type::I64,
            });
            assert_eq!(cut(&mut f, &callees, PART).len(), made);
            let checked = f.blocks.iter().any(|b| pending_target(b).is_some());
            assert!(!checked, "nobody would know where that failure goes");
        }
    }
}
