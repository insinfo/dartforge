//! Where a function opens its roots frame (the shadow stack, `RootFrame`).
//!
//! The frame used to open in the entry block of every function that has slots. A
//! function whose fast path keeps nothing alive across a collection point paid
//! for it anyway: the leaf of a recursive tree builder (`Node(null, null)`, half
//! of the calls) zeroed and chained a frame it never used. Here the frame opens in
//! the nearest common dominator of the blocks that touch a slot, when that block
//! is outside every cycle (it must open once per call) and starts without `phi`s
//! (nothing may precede the push). Every return restores the top of the shadow
//! stack read at the entry, which is right whether or not the frame opened.
//!
//! A slot is only written by the block that defines its value or by a block that
//! clears it before a collection point, and a value is live only where its
//! definition dominates, so the frame is open at every collection point where a
//! slot holds a live value. `DARTFORGE_NO_FRAME_PLACEMENT=1` at compile time
//! keeps the frame in the entry block (measurement).

use crate::hir::*;
use crate::optimize::Cfg;

/// The placement is allowed by the environment.
pub(super) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("DARTFORGE_NO_FRAME_PLACEMENT").is_none_or(|v| v.is_empty() || v == "0")
    })
}

/// The block (index in `func.blocks`) where the frame opens, given the blocks
/// that touch a slot: `None` when none does (the frame never opens), the entry
/// when no later block qualifies.
pub(super) fn frame_block(func: &Function, needs: &[usize]) -> Option<usize> {
    if needs.is_empty() {
        return None;
    }
    let cfg = Cfg::new(func);
    if needs.iter().any(|&b| !cfg.reachable(b)) {
        return Some(0);
    }
    let d = common_dominator(&cfg, needs);
    let starts_with_phi = func.blocks[d]
        .instructions
        .first()
        .is_some_and(|(_, i, _)| matches!(i, Instruction::Phi { .. }));
    if d == 0 || starts_with_phi || in_cycle(&cfg, d) {
        return Some(0);
    }
    Some(d)
}

/// The nearest block that dominates all the `blocks`, which are reachable. Of those
/// still waiting, the last one in the order dominates no other, so its dominator
/// waits in its place, until one is left. Each block is looked at once: a large
/// literal has thousands of blocks in one chain, and all of them touch a slot.
fn common_dominator(cfg: &Cfg, blocks: &[usize]) -> usize {
    let mut waits = vec![false; cfg.idom.len()];
    let mut left = 0;
    for &b in blocks {
        left += usize::from(!std::mem::replace(&mut waits[b], true));
    }
    for &b in cfg.rpo.iter().rev() {
        if !waits[b] {
            continue;
        }
        if left == 1 {
            return b;
        }
        if std::mem::replace(&mut waits[cfg.idom[b]], true) {
            left -= 1;
        }
    }
    unreachable!("the entry dominates every block")
}

/// Some path leaves `b` and comes back to it.
fn in_cycle(cfg: &Cfg, b: usize) -> bool {
    let mut seen = vec![false; cfg.successors.len()];
    let mut stack: Vec<usize> = cfg.successors[b].clone();
    while let Some(x) = stack.pop() {
        if x == b {
            return true;
        }
        if !std::mem::replace(&mut seen[x], true) {
            stack.extend(cfg.successors[x].iter().copied());
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn function(next: &[Vec<usize>]) -> Function {
        let block = |(b, next): (usize, &Vec<usize>)| BasicBlock {
            id: BlockId(b as u32),
            instructions: Vec::new(),
            terminator: match next[..] {
                [] => Terminator::Return(None),
                [a] => Terminator::Branch(BlockId(a as u32)),
                _ => Terminator::CondBranch {
                    cond: Operand::Constant(Constant::Bool(true)),
                    then_block: BlockId(next[0] as u32),
                    else_block: BlockId(next[1] as u32),
                },
            },
        };
        Function {
            symbol: "f".into(),
            name: "f".into(),
            params: Vec::new(),
            return_ty: Type::Void,
            blocks: next.iter().enumerate().map(block).collect(),
            debug_info: None,
        }
    }

    /// The blocks that dominate `b`, from the nearest one.
    fn above(cfg: &Cfg, b: usize) -> Vec<usize> {
        let mut found = vec![b];
        while found[found.len() - 1] != 0 {
            found.push(cfg.idom[found[found.len() - 1]]);
        }
        found
    }

    #[test]
    fn the_common_dominator_is_that_of_the_definition() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut random = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 33) as usize % n
        };
        for round in 0..20_000 {
            let count = 2 + random(20);
            let next: Vec<Vec<usize>> = (0..count)
                .map(|b| match random(8) {
                    0 if b > 0 => Vec::new(),
                    1..=3 => vec![1 + random(count - 1)],
                    _ => vec![(b + 1).min(count - 1), 1 + random(count - 1)],
                })
                .collect();
            let cfg = Cfg::new(&function(&next));
            let reached: Vec<usize> = (0..count).filter(|b| cfg.reachable(*b)).collect();
            let blocks: Vec<usize> = (0..=random(6))
                .map(|_| reached[random(reached.len())])
                .collect();
            let expected = above(&cfg, blocks[0])
                .into_iter()
                .find(|d| blocks.iter().all(|b| above(&cfg, *b).contains(d)));
            let found = common_dominator(&cfg, &blocks);
            assert_eq!(
                Some(found),
                expected,
                "round {round}: {blocks:?} in {next:?}"
            );
        }
    }

    /// A chain where every block needs the frame: minutes when each one goes up the
    /// whole chain.
    #[test]
    fn a_long_chain_is_looked_at_once() {
        let count = 400_000;
        let next: Vec<Vec<usize>> = (0..count)
            .map(|b| {
                if b + 1 < count {
                    vec![b + 1]
                } else {
                    Vec::new()
                }
            })
            .collect();
        let needs: Vec<usize> = (1..count).collect();
        assert_eq!(frame_block(&function(&next), &needs), Some(1));
    }
}
