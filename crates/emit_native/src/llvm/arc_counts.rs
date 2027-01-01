//! Where the real ARC counts out of line.
//!
//! The helpers that count inline (`arc_tag_guards::prompt_helpers`) have ten blocks, and
//! Clang expands each call of them even without optimization. The exits by exception of a
//! function release its owners once per call that may fail, and the code that builds a
//! large literal is one straight line: with 16,000 entries, the expansion of both took
//! Clang more than 6 GB. There the count is a call of the same helper: nothing that runs
//! twice gets slower by it, and the words it writes are the same.

use super::*;
use std::collections::{HashMap, HashSet};

/// How many counts a function has before its straight lines count out of line: inline,
/// each takes Clang about 0.12 MB, so this many take 123 MB.
const MANY: usize = 1024;

/// The blocks of `func` whose counts come out of line: the ones only an exception
/// reaches and, in a function with many counts, the others, always without the loops,
/// also those after a `catch`. `pending` are the conditions of the exits by exception,
/// and `pads` its landing pads.
pub(super) fn out_of_line(
    func: &Function,
    pending: &HashSet<ValueId>,
    pads: &HashSet<BlockId>,
) -> HashSet<BlockId> {
    let counts = |b: &BasicBlock| {
        b.instructions
            .iter()
            .filter(|(_, i, _)| {
                matches!(i, Instruction::ArcCopy { .. } | Instruction::ArcDrop { .. })
            })
            .count()
    };
    if func.blocks.iter().all(|b| counts(b) == 0) {
        return HashSet::new();
    }
    let index: HashMap<BlockId, usize> = func
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (b.id, i))
        .collect();
    let edges: Vec<Vec<usize>> = func
        .blocks
        .iter()
        .map(|b| {
            let exceptional = match &b.terminator {
                Terminator::CondBranch {
                    cond: Operand::Val(c),
                    then_block,
                    ..
                } if pending.contains(c) => Some(*then_block),
                _ => None,
            };
            crate::optimize::cfg::successors(&b.terminator)
                .into_iter()
                .filter(|s| Some(*s) != exceptional && !pads.contains(s))
                .filter_map(|s| index.get(&s).copied())
                .collect()
        })
        .collect();
    let mut usual = vec![false; func.blocks.len()];
    let mut queue = vec![0];
    while let Some(b) = queue.pop() {
        if !std::mem::replace(&mut usual[b], true) {
            queue.extend(&edges[b]);
        }
    }
    let many = func
        .blocks
        .iter()
        .zip(&usual)
        .filter(|(_, usual)| **usual)
        .map(|(b, _)| counts(b))
        .sum::<usize>()
        > MANY;
    // A body that suspends starts with a `switch` on its state, and a suspension is a
    // return: a loop with an `await` is no cycle here. A `switch` of the program in the
    // first block is taken for one, and only costs the memory of Clang.
    let suspends = matches!(func.blocks[0].terminator, Terminator::Switch { .. });
    let straight = many && !suspends;
    let mut in_a_loop = vec![false; func.blocks.len()];
    for c in crate::optimize::scc::components(&edges) {
        if c.len() > 1 || edges[c[0]].contains(&c[0]) {
            c.into_iter().for_each(|b| in_a_loop[b] = true);
        }
    }
    func.blocks
        .iter()
        .enumerate()
        .filter(|(i, _)| (!usual[*i] || straight) && !in_a_loop[*i])
        .map(|(_, b)| b.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(id: u32, drops: usize, terminator: Terminator) -> BasicBlock {
        let drop = |k: usize| {
            (
                ValueId(1000 * id + k as u32),
                Instruction::ArcDrop {
                    value: Operand::Val(ValueId(0)),
                },
                Type::Void,
            )
        };
        BasicBlock {
            id: BlockId(id),
            instructions: (0..drops).map(drop).collect(),
            terminator,
        }
    }

    /// 0 -> 1, where 1 is a loop over itself; 1 -> 2 by exception, 1 -> 3; 3 -> 4 by
    /// exception, 3 -> 5.
    fn function(drops: usize) -> Function {
        let branch = |c: u32, then_block: u32, else_block: u32| Terminator::CondBranch {
            cond: Operand::Val(ValueId(c)),
            then_block: BlockId(then_block),
            else_block: BlockId(else_block),
        };
        Function {
            symbol: "f".into(),
            name: "f".into(),
            debug_info: None,
            params: vec![(ValueId(0), "x".into(), Type::Ref)],
            return_ty: Type::Void,
            blocks: vec![
                block(0, 1, Terminator::Branch(BlockId(1))),
                block(1, 1, branch(7, 1, 6)),
                block(2, 1, Terminator::Return(None)),
                block(3, drops, branch(8, 4, 5)),
                block(4, 1, Terminator::Return(None)),
                block(5, 1, Terminator::Return(None)),
                block(6, 1, branch(8, 2, 3)),
            ],
        }
    }

    #[test]
    fn the_exits_by_exception_and_the_long_straight_lines_count_out_of_line() {
        let ids = |f: &Function, pads: &[u32]| {
            let pads = pads.iter().map(|b| BlockId(*b)).collect();
            let mut ids: Vec<u32> = out_of_line(f, &HashSet::from([ValueId(8)]), &pads)
                .into_iter()
                .map(|b| b.0)
                .collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(ids(&function(1), &[]), [2, 4]);
        assert_eq!(ids(&function(MANY - 4), &[]), [2, 4]);
        // The loop (1) still counts inline.
        assert_eq!(ids(&function(MANY), &[]), [0, 2, 3, 4, 5, 6]);
        // What only a landing pad reaches is an exit by exception too.
        assert_eq!(ids(&function(1), &[5]), [2, 4, 5]);
        // A loop that only an exception reaches runs more than once.
        let mut f = function(1);
        f.blocks[4].terminator = Terminator::Branch(BlockId(4));
        assert_eq!(ids(&f, &[]), [2]);
        // A body that suspends: its loops do not show, and only the exits change.
        let mut f = function(MANY);
        f.blocks[0].terminator = Terminator::Switch {
            val: Operand::Val(ValueId(9)),
            default: BlockId(1),
            cases: vec![(1, BlockId(3))],
        };
        assert_eq!(ids(&f, &[]), [2, 4]);
    }
}
