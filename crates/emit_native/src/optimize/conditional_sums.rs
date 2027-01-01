//! `if (c) s += v`, with `s` and `v` doubles: the sum leaves the branch.
//!
//! LLVM turns that branch into a selection between `s + v` and `s`, and the
//! chain of a loop that accumulates then has an addition and a selection per
//! element. Here the phi of `s + v` and `s` becomes a phi of `v` and `-0.0`, and
//! the addition goes after it: the selection leaves the chain. `s + -0.0` and
//! `s - 0.0` are `s` for every double, the signed zeros and a quiet NaN included.
//! A signalling NaN would become quiet, which the program can see through
//! `ByteData`, so `s` has to come from constants and arithmetic.
//!
//! Only a block that holds nothing but the addition is rewritten: that is the one
//! LLVM runs always. With more in it the branch stays, and an addition after it
//! would cost where the branch is rarely taken.

use super::operands::{function_types, largest_ids, operand_type, operands, terminator_operands};
use crate::hir::*;
use std::collections::{HashMap, HashSet};

/// What one phi becomes.
struct Sum {
    block: usize,
    /// Position of the phi in the block.
    phi: usize,
    accumulator: Operand,
    subtract: bool,
    terms: Vec<(BlockId, Operand)>,
    /// The blocks whose only instruction leaves.
    emptied: Vec<usize>,
}

/// Rewrites the conditional sums of `f`; how many.
pub(super) fn rewrite(f: &mut Function) -> usize {
    if f.debug_info.is_some() {
        return 0;
    }
    // One does not change what another needs: the sum of a block has one use,
    // and a rewritten phi keeps the id of its value.
    let sums = find(f);
    let count = sums.len();
    if count == 0 {
        return 0;
    }
    let first = largest_ids(f).0;
    if u32::try_from(count).is_ok_and(|n| first.checked_add(n).is_none()) {
        return 0;
    }
    for (id, sum) in (first + 1..).map(ValueId).zip(sums) {
        for b in sum.emptied {
            f.blocks[b].instructions.clear();
        }
        let instructions = &mut f.blocks[sum.block].instructions;
        let result = instructions[sum.phi].0;
        instructions[sum.phi] = (
            id,
            Instruction::Phi {
                incoming: sum.terms,
                ty: Type::F64,
            },
            Type::F64,
        );
        let after = instructions
            .iter()
            .position(|(_, i, _)| !matches!(i, Instruction::Phi { .. }))
            .unwrap_or(instructions.len());
        let (a, b) = (sum.accumulator, Operand::Val(id));
        let operation = if sum.subtract {
            Instruction::FSub(a, b)
        } else {
            Instruction::FAdd(a, b)
        };
        instructions.insert(after, (result, operation, Type::F64));
    }
    count
}

/// The addition or subtraction that is all that `b` does.
fn only_sum(b: &BasicBlock) -> Option<(ValueId, &Operand, &Operand, bool)> {
    let ([(id, i, Type::F64)], Terminator::Branch(_)) = (&b.instructions[..], &b.terminator) else {
        return None;
    };
    match i {
        Instruction::FAdd(a, b) => Some((*id, a, b, false)),
        Instruction::FSub(a, b) => Some((*id, a, b, true)),
        _ => None,
    }
}

fn find(f: &Function) -> Vec<Sum> {
    let sums: HashMap<BlockId, usize> = f
        .blocks
        .iter()
        .enumerate()
        .filter(|(_, b)| only_sum(b).is_some())
        .map(|(i, b)| (b.id, i))
        .collect();
    if sums.is_empty() {
        return Vec::new();
    }
    let types = function_types(f);
    let mut definitions = HashMap::new();
    let mut uses: HashMap<ValueId, usize> = HashMap::new();
    let mut count = |o: &Operand| {
        if let Operand::Val(v) = o {
            *uses.entry(*v).or_default() += 1;
        }
    };
    for (block, b) in f.blocks.iter().enumerate() {
        for (id, i, _) in &b.instructions {
            definitions.insert(*id, (block, i));
            operands(i, &mut count);
        }
        terminator_operands(&b.terminator, &mut count);
    }
    // The sum of the block `from`, when that is the value it brings to a phi.
    let sum_of = |from: &BlockId, value: &Operand| {
        let at = *sums.get(from)?;
        let (id, a, b, subtract) = only_sum(&f.blocks[at])?;
        (*value == Operand::Val(id) && uses.get(&id) == Some(&1)).then_some((at, a, b, subtract))
    };
    let mut known = HashMap::new();
    let mut found = Vec::new();
    for (block, b) in f.blocks.iter().enumerate() {
        for (phi, (_, i, _)) in b.instructions.iter().enumerate() {
            let Instruction::Phi {
                incoming,
                ty: Type::F64,
            } = i
            else {
                break;
            };
            let Some(subtract) = incoming
                .iter()
                .find_map(|(from, value)| sum_of(from, value))
                .map(|(_, _, _, subtract)| subtract)
            else {
                continue;
            };
            let Some(accumulator @ Operand::Val(s)) = incoming
                .iter()
                .find(|(from, value)| sum_of(from, value).is_none())
                .map(|(_, value)| value)
            else {
                continue;
            };
            // A value of this very block would be that of the turn before.
            if definitions.get(s).is_none_or(|(at, _)| *at == block)
                || !quiet(*s, &definitions, &mut known)
            {
                continue;
            }
            let mut emptied = Vec::new();
            let terms: Option<Vec<_>> = incoming
                .iter()
                .map(|(from, value)| {
                    let term = match sum_of(from, value) {
                        None if value == accumulator => {
                            Operand::Constant(Constant::Double(if subtract { 0.0 } else { -0.0 }))
                        }
                        Some((at, a, b, kind)) if kind == subtract => {
                            emptied.push(at);
                            if a == accumulator {
                                b.clone()
                            } else if b == accumulator && !subtract {
                                a.clone()
                            } else {
                                return None;
                            }
                        }
                        _ => return None,
                    };
                    (operand_type(&term, &types) == Some(Type::F64)).then_some((*from, term))
                })
                .collect();
            if let Some(terms) = terms {
                found.push(Sum {
                    block,
                    phi,
                    accumulator: accumulator.clone(),
                    subtract,
                    terms,
                    emptied,
                });
            }
        }
    }
    found
}

/// Whether `v` is never a signalling NaN: every value it may have is a constant
/// number or the result of arithmetic, which is quiet. `known` keeps the answers.
fn quiet(
    v: ValueId,
    definitions: &HashMap<ValueId, (usize, &Instruction)>,
    known: &mut HashMap<ValueId, bool>,
) -> bool {
    let number = |c: &Constant| matches!(c, Constant::Double(d) if !d.is_nan());
    let mut seen = HashSet::new();
    let mut pending = vec![v];
    while let Some(next) = pending.pop() {
        if known.get(&next) == Some(&true) || !seen.insert(next) {
            continue;
        }
        let mut values = Vec::new();
        let ok = known.get(&next) != Some(&false)
            && match definitions.get(&next).map(|(_, i)| *i) {
                Some(Instruction::Const(c)) => number(c),
                Some(
                    Instruction::FAdd(..)
                    | Instruction::FSub(..)
                    | Instruction::FMul(..)
                    | Instruction::FDiv(..)
                    | Instruction::IntToDouble(_),
                ) => true,
                Some(Instruction::FNeg(a)) => {
                    values.push(a);
                    true
                }
                Some(Instruction::Phi { incoming, .. }) => {
                    values.extend(incoming.iter().map(|(_, value)| value));
                    true
                }
                _ => false,
            }
            && values.into_iter().all(|o| match o {
                Operand::Val(v) => {
                    pending.push(*v);
                    true
                }
                Operand::Constant(c) => number(c),
            });
        if !ok {
            known.insert(v, false);
            return false;
        }
    }
    known.extend(seen.into_iter().map(|v| (v, true)));
    true
}

#[cfg(test)]
mod tests;
