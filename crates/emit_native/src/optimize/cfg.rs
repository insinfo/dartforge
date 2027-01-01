//! The flow graph of a function: predecessors, reachable blocks and the
//! dominator tree (Georgiadis, "Linear-Time Algorithms for Dominators and
//! Related Problems", the semidominators and their closest common ancestor),
//! with the dominance frontiers.

use super::operands::successors_mut;
use crate::hir::*;
use std::collections::HashMap;

pub struct Cfg {
    pub successors: Vec<Vec<usize>>,
    pub predecessors: Vec<Vec<usize>>,
    /// Reverse post-order from the entry (reachable blocks only).
    pub rpo: Vec<usize>,
    /// The immediate dominator of each reachable block (the entry points
    /// to itself); [`NONE`] for unreachable ones.
    pub idom: Vec<usize>,
}

pub fn successors(t: &Terminator) -> Vec<BlockId> {
    let mut t = t.clone();
    let mut v = Vec::new();
    successors_mut(&mut t, &mut |b| v.push(*b));
    v
}

impl Cfg {
    pub fn new(func: &Function) -> Cfg {
        let pos: HashMap<BlockId, usize> = func
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| (b.id, i))
            .collect();
        let n = func.blocks.len();
        let mut succ = vec![Vec::new(); n];
        let mut pred = vec![Vec::new(); n];
        for (i, b) in func.blocks.iter().enumerate() {
            for s in successors(&b.terminator) {
                if let Some(&j) = pos.get(&s)
                    && !succ[i].contains(&j)
                {
                    succ[i].push(j);
                    pred[j].push(i);
                }
            }
        }
        let entry = (0..n).take(1);
        let (mut idom, post_order) = dominators(entry, &succ, &pred);
        if let Some(entry) = idom.first_mut() {
            *entry = 0;
        }
        let rpo: Vec<usize> = post_order.iter().rev().copied().collect();
        Cfg {
            successors: succ,
            predecessors: pred,
            rpo,
            idom,
        }
    }

    pub fn reachable(&self, b: usize) -> bool {
        self.idom[b] != usize::MAX
    }

    /// The dominance frontiers of each reachable block.
    pub fn boundaries(&self) -> Vec<Vec<usize>> {
        let n = self.idom.len();
        let mut df = vec![Vec::new(); n];
        for b in 0..n {
            if !self.reachable(b) {
                continue;
            }
            let preds: Vec<usize> = self.predecessors[b]
                .iter()
                .copied()
                .filter(|&p| self.reachable(p))
                .collect();
            if preds.len() < 2 {
                continue;
            }
            for p in preds {
                let mut r = p;
                while r != self.idom[b] {
                    if !df[r].contains(&b) {
                        df[r].push(b);
                    }
                    if r == self.idom[r] {
                        break;
                    }
                    r = self.idom[r];
                }
            }
        }
        df
    }

    /// The children of each block in the dominator tree.
    pub fn children(&self) -> Vec<Vec<usize>> {
        let mut f = vec![Vec::new(); self.idom.len()];
        for &b in &self.rpo {
            if b != 0 {
                f[self.idom[b]].push(b);
            }
        }
        f
    }
}

/// The immediate dominator of each block, [`NONE`] for the ones without and for
/// those that no path reaches; and the blocks in post-order. The paths begin at
/// the `starts`, and none goes from one of them to another.
pub(crate) fn dominators(
    starts: impl Iterator<Item = usize>,
    successors: &[Vec<usize>],
    predecessors: &[Vec<usize>],
) -> (Vec<usize>, Vec<usize>) {
    let n = successors.len();
    // The number of each block in the order of discovery, from 1: 0 stands for
    // what comes before the starts. And the block of each number, with that of the
    // block it was found from.
    let mut number = vec![NONE; n];
    let mut found = vec![NONE];
    let mut parent = vec![0];
    let mut post_order = Vec::with_capacity(n);
    let mut way: Vec<(usize, usize)> = Vec::new();
    for start in starts {
        number[start] = found.len();
        found.push(start);
        parent.push(0);
        way.push((start, 0));
        while let Some((b, k)) = way.last_mut() {
            step(1);
            if let Some(&s) = successors[*b].get(*k) {
                *k += 1;
                if number[s] == NONE {
                    number[s] = found.len();
                    found.push(s);
                    parent.push(number[*b]);
                    way.push((s, 0));
                }
            } else {
                post_order.push(*b);
                way.pop();
            }
        }
    }
    // The semidominators, from the last block to the first. `best` is the block
    // with the smallest one on the way from a block up to `above`, which jumps
    // further with each question.
    let count = found.len();
    let mut semi: Vec<usize> = (0..count).collect();
    let mut best = semi.clone();
    let mut above = parent.clone();
    let mut way = Vec::new();
    for w in (1..count).rev() {
        let mut least = parent[w];
        for &p in &predecessors[found[w]] {
            let v = number[p];
            if v == NONE {
                continue;
            }
            if v <= w {
                least = least.min(v);
                continue;
            }
            let mut last = v;
            while above[last] > w {
                step(1);
                way.push(last);
                last = above[last];
            }
            while let Some(x) = way.pop() {
                if semi[best[last]] < semi[best[x]] {
                    best[x] = best[last];
                }
                above[x] = above[last];
                last = x;
            }
            least = least.min(semi[best[v]]);
        }
        semi[w] = least;
    }
    // The dominator is the closest one above that is not after the semidominator.
    let mut closest = parent;
    let mut idom = vec![NONE; n];
    for w in 1..count {
        while closest[w] > semi[w] {
            step(1);
            closest[w] = closest[closest[w]];
        }
        idom[found[w]] = found[closest[w]];
    }
    (idom, post_order)
}

/// No block.
pub(crate) const NONE: usize = usize::MAX;

#[cfg(test)]
thread_local! {
    /// What the analyses of the graph looked at in this thread: blocks, values, uses
    /// and points.
    pub(crate) static STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Counts `n` steps, in the tests of how the time grows with the function.
#[inline(always)]
pub(crate) fn step(_n: usize) {
    #[cfg(test)]
    STEPS.set(STEPS.get() + _n);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(next: &[Vec<u32>]) -> Function {
        let block = |(b, next): (usize, &Vec<u32>)| BasicBlock {
            id: BlockId(b as u32),
            instructions: Vec::new(),
            terminator: match next[..] {
                [] => Terminator::Return(None),
                [a] => Terminator::Branch(BlockId(a)),
                [a, b, ..] => Terminator::CondBranch {
                    cond: Operand::Constant(Constant::Bool(true)),
                    then_block: BlockId(a),
                    else_block: BlockId(b),
                },
            },
        };
        Function {
            symbol: "f".into(),
            name: "f".into(),
            debug_info: None,
            params: Vec::new(),
            return_ty: Type::Void,
            blocks: next.iter().enumerate().map(block).collect(),
        }
    }

    /// The blocks reached from the entry without going through `without`.
    fn reached(next: &[Vec<u32>], without: usize) -> Vec<bool> {
        let mut seen = vec![false; next.len()];
        let mut pending = vec![0];
        while let Some(b) = pending.pop() {
            if b != without && !std::mem::replace(&mut seen[b], true) {
                pending.extend(next[b].iter().map(|s| *s as usize));
            }
        }
        seen
    }

    /// In random graphs, the immediate dominator is the block that dominates and
    /// that every other dominator dominates, by the definition: without it, the
    /// block is not reached.
    #[test]
    fn the_dominators_are_those_of_the_definition() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut random = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 33) as usize % n
        };
        for round in 0..3_000 {
            let count = 1 + random(24);
            let near = random(2) == 0;
            let next: Vec<Vec<u32>> = (0..count)
                .map(|b| {
                    (0..random(3))
                        .map(|_| match near && random(6) > 0 {
                            true => (b + 1 + random(3)).min(count - 1) as u32,
                            false => random(count) as u32,
                        })
                        .collect()
                })
                .collect();
            let cfg = Cfg::new(&graph(&next));
            let all = reached(&next, usize::MAX);
            // `dominated[a][b]`: `a` is on every way to `b`.
            let dominated: Vec<Vec<bool>> = (0..count)
                .map(|a| {
                    (reached(&next, a).iter().zip(&all))
                        .map(|(r, all)| *all && !r)
                        .collect()
                })
                .collect();
            for b in 0..count {
                let expected = match b {
                    _ if !all[b] => usize::MAX,
                    0 => 0,
                    _ => (0..count)
                        .find(|a| {
                            *a != b
                                && dominated[*a][b]
                                && (0..count)
                                    .all(|o| o == b || !dominated[o][b] || dominated[o][*a])
                        })
                        .expect("the entry dominates every block"),
                };
                assert_eq!(cfg.idom[b], expected, "round {round}, block {b}: {next:?}");
            }
        }
    }
}
