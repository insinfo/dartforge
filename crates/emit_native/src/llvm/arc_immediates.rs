//! Physical null and tagged Smi facts for ARC call emission, in the block of the value
//! and in the ones that only that block leads to.

use crate::hir::*;
use dartforge_runtime::layout::smi;
use std::collections::{HashMap, HashSet};

/// Physical non-handles only; logical ARC ownership is deliberately untouched.
#[derive(Default)]
pub(super) struct ImmediateRefs {
    sites: HashMap<ValueId, (BlockId, usize)>,
    /// The `Ref` of each boxed constant among them.
    boxes: HashMap<ValueId, i64>,
    /// The only predecessor of each block that has one. Who runs the block ran it.
    only_predecessor: HashMap<BlockId, BlockId>,
}

/// How many blocks back a fact is looked for: an exit by exception and the code after a
/// call are one or two blocks after the value.
const BLOCKS_BACK: usize = 8;

impl ImmediateRefs {
    pub(super) fn new(function: &Function, canonical_owned_box: bool) -> Self {
        if !function
            .blocks
            .iter()
            .flat_map(|block| &block.instructions)
            .any(|(_, instruction, _)| {
                matches!(
                    instruction,
                    Instruction::ArcCopy {
                        value: Operand::Val(_)
                    } | Instruction::ArcDrop {
                        value: Operand::Val(_)
                    }
                )
            })
        {
            return Self::default();
        }
        let mut values = HashSet::new();
        let mut blocks = HashSet::new();
        for (value, _, _) in &function.params {
            if !values.insert(*value) {
                return Self::default();
            }
        }
        for block in &function.blocks {
            if !blocks.insert(block.id) {
                return Self::default();
            }
            for (value, _, _) in &block.instructions {
                if !values.insert(*value) {
                    return Self::default();
                }
            }
        }
        let mut proof = Self {
            only_predecessor: only_predecessors(function),
            ..Self::default()
        };
        for block in &function.blocks {
            let mut integers = HashMap::new();
            for (position, (value, instruction, ty)) in block.instructions.iter().enumerate() {
                let integer = |operand: &Operand| match operand {
                    Operand::Constant(Constant::Int(n)) => Some(*n),
                    Operand::Val(v) => integers.get(v).copied(),
                    _ => None,
                };
                let immediate = *ty == Type::Ref
                    && match instruction {
                        Instruction::Const(Constant::Null) => true,
                        Instruction::Box {
                            op,
                            from: Type::I64,
                        } => integer(op).is_some_and(|n| smi::of(n).is_some()),
                        Instruction::CallRuntime {
                            name,
                            args,
                            ret_ty: Type::Ref,
                        } if canonical_owned_box && name == "dartforge_arc_box_int_owned_v1" => {
                            match args.as_slice() {
                                [(op, Type::I64)] => {
                                    integer(op).is_some_and(|n| smi::of(n).is_some())
                                }
                                _ => false,
                            }
                        }
                        Instruction::ArcCopy { value } | Instruction::ArcMove { value } => {
                            proof.contains(value, block.id, position)
                        }
                        _ => false,
                    };
                if immediate {
                    proof.sites.insert(*value, (block.id, position));
                    if let Instruction::CallRuntime { args, .. } = instruction
                        && let Some(bits) = integer(&args[0].0).and_then(smi::of)
                    {
                        proof.boxes.insert(*value, bits);
                    }
                }
                // Only earlier exact i64 definitions can supply a boxed constant.
                if let Instruction::Const(Constant::Int(n)) = instruction
                    && *ty == Type::I64
                {
                    integers.insert(*value, *n);
                }
            }
        }
        proof
    }

    pub(super) fn contains(&self, operand: &Operand, block: BlockId, position: usize) -> bool {
        match operand {
            Operand::Constant(Constant::Null) => true,
            Operand::Val(value) => self.sites.get(value).is_some_and(|&(origin, order)| {
                if origin == block {
                    return order < position;
                }
                std::iter::successors(Some(block), |b| self.only_predecessor.get(b).copied())
                    .take(BLOCKS_BACK)
                    .any(|b| b == origin)
            }),
            _ => false,
        }
    }

    /// The `Ref` that the call of `dartforge_arc_box_int_owned_v1` of `value` gives, when
    /// its argument is a constant that fits in a Smi.
    pub(super) fn boxed(&self, value: ValueId) -> Option<i64> {
        self.boxes.get(&value).copied()
    }
}

/// The only predecessor of each block, without the entry, which the caller also leads to.
fn only_predecessors(function: &Function) -> HashMap<BlockId, BlockId> {
    let mut found: HashMap<BlockId, Option<BlockId>> = HashMap::new();
    for block in &function.blocks {
        for next in crate::optimize::cfg::successors(&block.terminator) {
            found
                .entry(next)
                .and_modify(|p| *p = None)
                .or_insert(Some(block.id));
        }
    }
    if let Some(entry) = function.blocks.first() {
        found.insert(entry.id, None);
    }
    found
        .into_iter()
        .filter_map(|(b, p)| p.map(|p| (b, p)))
        .collect()
}
