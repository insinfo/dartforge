//! Scalars that are only good while an object lives: the address of the
//! elements of a list or of the bytes of a struct, and what is read from the
//! header of a typed list. They are no references, so nothing roots their
//! object by itself.
//!
//! * An **address** keeps its owner alive: every use of the address, or of an
//!   address computed from it, is a use of the owner. The roots
//!   ([`owners`], `llvm/roots.rs`) and the ARC preparation
//!   (`optimize/arc/derived_set.rs`) start from the same table ([`SOURCES`]).
//! * A **length** or an offset is a number that outlives the object. Its read
//!   carries `!invariant.load`, which lets LLVM move it down past a call; past
//!   the collection that frees the object it would read freed memory. The reads
//!   used after a collection ([`outlasting_reads`]) go without the mark.

use crate::hir::*;
use crate::lower::async_sm::{successors, terminator_uses, uses_of};
use std::collections::{HashMap, HashSet};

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

/// The helpers of `llvm/ir_typed.rs` that are only loads marked
/// `!invariant.load` and arithmetic, and give a number.
pub(crate) const INVARIANT_READS: &[&str] = &[
    "df.typed_len",
    "df.typed_len_writable",
    "df.typed_bytes",
    "df.typed_offset",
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

/// Arithmetic on scalars, which LLVM moves freely together with its operands.
fn arithmetic(inst: &Instruction) -> bool {
    matches!(
        inst,
        Instruction::Add(..)
            | Instruction::Sub(..)
            | Instruction::Mul(..)
            | Instruction::Shl(..)
            | Instruction::AShr(..)
            | Instruction::LShr(..)
            | Instruction::And(..)
            | Instruction::Or(..)
            | Instruction::Xor(..)
            | Instruction::Neg(_)
            | Instruction::Not(_)
            | Instruction::LNot(_)
            | Instruction::ICmp(..)
            | Instruction::ZExt { .. }
            | Instruction::Trunc { .. }
            | Instruction::IntToDouble(_)
            | Instruction::FAdd(..)
            | Instruction::FSub(..)
            | Instruction::FMul(..)
            | Instruction::FDiv(..)
            | Instruction::FNeg(_)
            | Instruction::FCmp(..)
    )
}

/// The reads of [`INVARIANT_READS`] whose value, or arithmetic on it, may be
/// used after a collection point that follows the read (`may_collect`, and the
/// end of the blocks of `collects_at_end`). A value that leaves
/// the function, enters another one or meets others in a `phi` counts: LLVM
/// inlines and joins.
pub(crate) fn outlasting_reads(
    f: &Function,
    may_collect: &dyn Fn(&Instruction) -> bool,
    collects_at_end: &dyn Fn(BlockId) -> bool,
) -> HashSet<ValueId> {
    let is_read = |inst: &Instruction| {
        matches!(inst, Instruction::CallRuntime { name, .. }
            if INVARIANT_READS.contains(&name.as_str()))
    };
    let mut reads = Vec::new();
    for (b, block) in f.blocks.iter().enumerate() {
        for (k, (v, inst, _)) in block.instructions.iter().enumerate() {
            if is_read(inst) {
                reads.push((b, k, *v));
            }
        }
    }
    if reads.is_empty() {
        return HashSet::new();
    }
    // Where each value is used; the terminator is one past the last instruction.
    let mut uses: HashMap<ValueId, Vec<(usize, usize)>> = HashMap::new();
    let mut position = HashMap::new();
    for (b, block) in f.blocks.iter().enumerate() {
        position.insert(block.id, b);
        for (k, (_, inst, _)) in block.instructions.iter().enumerate() {
            for v in uses_of(inst) {
                uses.entry(v).or_default().push((b, k));
            }
        }
        for v in terminator_uses(&block.terminator) {
            let end = block.instructions.len();
            uses.entry(v).or_default().push((b, end));
        }
    }
    let after: Vec<Vec<usize>> = f
        .blocks
        .iter()
        .map(|b| {
            successors(&b.terminator)
                .iter()
                .filter_map(|s| position.get(s).copied())
                .collect()
        })
        .collect();
    let mut before: Vec<Vec<usize>> = vec![Vec::new(); f.blocks.len()];
    for (b, next) in after.iter().enumerate() {
        for &s in next {
            before[s].push(b);
        }
    }
    let outlasts = |&(block, at, read): &(usize, usize, ValueId)| -> bool {
        // The uses that stay where they are.
        let mut fixed: HashSet<(usize, usize)> = HashSet::new();
        let mut moving = vec![read];
        let mut seen: HashSet<ValueId> = moving.iter().copied().collect();
        while let Some(v) = moving.pop() {
            for &(b, k) in uses.get(&v).into_iter().flatten() {
                let Some((result, inst, _)) = f.blocks[b].instructions.get(k) else {
                    if matches!(
                        f.blocks[b].terminator,
                        Terminator::Return(_) | Terminator::Throw(_)
                    ) {
                        return true;
                    }
                    fixed.insert((b, k));
                    continue;
                };
                if arithmetic(inst) {
                    if seen.insert(*result) {
                        moving.push(*result);
                    }
                } else if matches!(inst, Instruction::Phi { .. })
                    || !matches!(inst, Instruction::CallRuntime { .. }) && may_collect(inst)
                {
                    return true;
                } else {
                    fixed.insert((b, k));
                }
            }
        }
        // The blocks from which one of those uses is ahead, up to the read.
        let mut ahead: HashSet<usize> = HashSet::new();
        let mut pending: Vec<usize> = Vec::new();
        for &(b, k) in &fixed {
            if (b != block || k < at) && ahead.insert(b) {
                pending.push(b);
            }
        }
        while let Some(b) = pending.pop() {
            for &p in &before[b] {
                if p != block && ahead.insert(p) {
                    pending.push(p);
                }
            }
        }
        // Forward from the read, with or without a collection behind.
        let mut visited: HashSet<(usize, bool)> = HashSet::new();
        let mut paths = vec![(block, at + 1, false)];
        while let Some((b, from, mut collected)) = paths.pop() {
            let instructions = &f.blocks[b].instructions;
            let mut again = false;
            for k in from..=instructions.len() {
                if collected && fixed.contains(&(b, k)) {
                    return true;
                }
                if (b, k) == (block, at) {
                    again = true;
                    break;
                }
                collected |= instructions.get(k).is_some_and(|(_, i, _)| may_collect(i));
            }
            if again {
                continue;
            }
            collected |= collects_at_end(f.blocks[b].id);
            for &s in &after[b] {
                if (ahead.contains(&s) || s == block) && visited.insert((s, collected)) {
                    paths.push((s, 0, collected));
                }
            }
        }
        false
    };
    reads
        .iter()
        .filter(|r| outlasts(r))
        .map(|&(_, _, v)| v)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn a_length_used_after_a_collection_outlasts_the_list() {
        let read = || (runtime("df.typed_len", list(), Type::I64), Type::I64);
        let test = || {
            (
                Instruction::ICmp(ICmpOp::Ult, val(1), Operand::Constant(Constant::Int(3))),
                Type::I1,
            )
        };
        let branch = |cond: u32| Terminator::CondBranch {
            cond: val(cond),
            then_block: BlockId(1),
            else_block: BlockId(2),
        };
        let end = || (Vec::new(), Terminator::Return(None));
        let outlasting = |f: &Function| outlasting_reads(f, &collects, &|_| false).len();
        // The bounds test before the access.
        let f = function(vec![(vec![read(), test()], branch(2)), end(), end()]);
        assert_eq!(outlasting(&f), 0);
        // The same with a collection in between, or at the end of the block.
        let f = function(vec![
            (vec![read(), test(), (collection(), Type::Void)], branch(2)),
            end(),
            end(),
        ]);
        assert_eq!(outlasting(&f), 1);
        // The use in another block, before and after the collection.
        for (first, expected) in [(false, 0), (true, 1)] {
            let store = (
                Instruction::NativeWrite {
                    address: val(0),
                    index: Operand::Constant(Constant::Int(0)),
                    ty: CType::I64,
                    value: val(1),
                },
                Type::Void,
            );
            let gc = (collection(), Type::Void);
            let then = if first {
                vec![gc, store]
            } else {
                vec![store, gc]
            };
            let f = function(vec![
                (vec![read(), test()], branch(2)),
                (then, Terminator::Return(None)),
                end(),
            ]);
            assert_eq!(outlasting(&f), expected);
        }
        // A loop: the collection comes after the use, and the read is repeated.
        let f = function(vec![
            (Vec::new(), Terminator::Branch(BlockId(1))),
            (
                vec![read(), test(), (collection(), Type::Void)],
                Terminator::Branch(BlockId(1)),
            ),
        ]);
        assert_eq!(outlasting(&f), 0);
        // The value leaves the function.
        let f = function(vec![(vec![read()], Terminator::Return(Some(val(1))))]);
        assert_eq!(outlasting(&f), 1);
    }
}
