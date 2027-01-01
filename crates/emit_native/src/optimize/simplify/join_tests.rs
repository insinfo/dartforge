//! The merging of chained blocks against one pair at a time.

use super::*;

/// `join_blocks` by its definition: one pair, then the whole function again.
fn one_at_a_time(func: &mut Function) -> bool {
    let mut changed = false;
    loop {
        let edges = func.blocks.iter().flat_map(|b| successors(&b.terminator));
        let edges: Vec<BlockId> = edges.collect();
        let pair = func.blocks.iter().find_map(|b| match b.terminator {
            Terminator::Branch(s) if s != b.id && s.0 != 0 => {
                (edges.iter().filter(|&&e| e == s).count() == 1).then_some((b.id, s))
            }
            _ => None,
        });
        let Some((first, second)) = pair else {
            return changed;
        };
        let at = |func: &Function, id| func.blocks.iter().position(|b| b.id == id).unwrap();
        let child = func.blocks.remove(at(func, second));
        let first_index = at(func, first);
        let parent = &mut func.blocks[first_index];
        parent.terminator = child.terminator;
        let mut values = HashMap::new();
        for (v, inst, ty) in child.instructions {
            match inst {
                Instruction::Phi { incoming, .. } => {
                    values.insert(v, incoming[0].1.clone());
                }
                inst => parent.instructions.push((v, inst, ty)),
            }
        }
        for (_, inst, _) in func.blocks.iter_mut().flat_map(|b| &mut b.instructions) {
            if let Instruction::Phi { incoming, .. } = inst {
                let origins = incoming.iter_mut().filter(|(o, _)| *o == second);
                origins.for_each(|(o, _)| *o = first);
            }
        }
        // The values of one block may be each other's.
        for _ in 0..values.len() {
            replace(func, &|v| values.get(&v).cloned());
        }
        changed = true;
    }
}

/// Any graph of `count` blocks, mostly chains, in any order. A value reads earlier ones.
fn random_function(count: usize, random: &mut dyn FnMut(usize) -> usize) -> Function {
    let mut blocks = Vec::new();
    let mut last = 0;
    for b in 0..count {
        let mut instructions = Vec::new();
        for k in 0..random(4) {
            let value = |random: &mut dyn FnMut(usize) -> usize| match last {
                0 => Operand::Constant(Constant::Int(7)),
                _ => Operand::Val(ValueId(random(last as usize) as u32)),
            };
            let inst = if k == 0 || random(3) == 0 {
                let incoming = (0..1 + random(2))
                    .map(|_| (BlockId(random(count) as u32), value(random)))
                    .collect();
                let ty = Type::I64;
                Instruction::Phi { incoming, ty }
            } else {
                Instruction::Add(value(random), value(random))
            };
            instructions.push((ValueId(last), inst, Type::I64));
            last += 1;
        }
        let to = BlockId(match random(6) {
            0 => random(count),
            _ => (b + 1) % count,
        } as u32);
        let terminator = match random(8) {
            0 => Terminator::Return(None),
            1 => Terminator::CondBranch {
                cond: Operand::Constant(Constant::Bool(true)),
                then_block: to,
                else_block: BlockId(random(count) as u32),
            },
            _ => Terminator::Branch(to),
        };
        blocks.push(BasicBlock {
            id: BlockId(b as u32),
            instructions,
            terminator,
        });
    }
    for k in (2..count).rev() {
        blocks.swap(k, 1 + random(k));
    }
    Function {
        symbol: "f".into(),
        name: "f".into(),
        params: vec![],
        return_ty: Type::Void,
        blocks,
        debug_info: None,
    }
}

#[test]
fn one_pass_gives_the_same_as_one_pair_at_a_time() {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut random = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 20) as usize % n
    };
    let mut merged = 0;
    for _ in 0..20_000 {
        let f = random_function(1 + random(14), &mut random);
        let (mut now, mut expected) = (f.clone(), f.clone());
        let changed = join_blocks(&mut now);
        assert_eq!(changed, one_at_a_time(&mut expected), "{f:?}");
        assert_eq!(format!("{now:?}"), format!("{expected:?}"), "{f:?}");
        merged += f.blocks.len() - now.blocks.len();
    }
    assert!(merged > 40_000, "{merged}");
}

/// The blocks of a literal of 200 000 elements.
#[test]
fn a_long_chain_becomes_one_block() {
    let count = 200_000;
    let mut f = random_function(1, &mut |_| 0);
    f.blocks = (0..count)
        .map(|b| BasicBlock {
            id: BlockId(b),
            instructions: vec![(
                ValueId(b),
                Instruction::Phi {
                    incoming: vec![(
                        BlockId(b.saturating_sub(1)),
                        match b {
                            0 => Operand::Constant(Constant::Int(7)),
                            _ => Operand::Val(ValueId(b - 1)),
                        },
                    )],
                    ty: Type::I64,
                },
                Type::I64,
            )],
            terminator: match b + 1 {
                next if next == count => Terminator::Return(Some(Operand::Val(ValueId(b)))),
                next => Terminator::Branch(BlockId(next)),
            },
        })
        .collect();
    assert!(join_blocks(&mut f));
    assert_eq!(f.blocks.len(), 1);
    assert_eq!(f.blocks[0].instructions.len(), 1);
    let first = Operand::Val(ValueId(0));
    assert!(matches!(&f.blocks[0].terminator, Terminator::Return(Some(v)) if *v == first));
}
