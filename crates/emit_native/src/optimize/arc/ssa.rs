//! Structural preconditions for publishing the ARC plans of a function: the
//! graph and SSA of [`hir::structure`], and the references that ownership
//! needs. Provenance still belongs to other passes.

use super::super::verify as hir;
use crate::hir::*;

pub(super) fn verify(f: &Function) -> Result<(), String> {
    let error = |m: String| format!("ARC SSA in {}: {m}", f.symbol);
    let types = hir::structure(f)
        .map_err(|e| format!("ARC SSA in {e}"))?
        .types;
    let reference = |op: &Operand| {
        matches!(op, Operand::Constant(Constant::Null))
            || matches!(op, Operand::Val(v) if types.get(v) == Some(&Type::Ref))
    };
    for b in &f.blocks {
        for (v, inst, _) in &b.instructions {
            match inst {
                Instruction::ArcCopy { value }
                | Instruction::ArcMove { value }
                | Instruction::ArcDrop { value }
                | Instruction::ArcStoreStrong { value, .. }
                    if !reference(value) =>
                {
                    return Err(error(format!(
                        "v{}: ARC operation requires an SSA reference or null",
                        v.0
                    )));
                }
                Instruction::Phi { incoming, ty, .. }
                    if *ty == Type::Ref && !incoming.iter().all(|(_, op)| reference(op)) =>
                {
                    return Err(error(format!(
                        "Phi v{} requires an SSA Ref or null entry",
                        v.0
                    )));
                }
                _ => {}
            }
            if let Instruction::ArcLoadStrong { slot } | Instruction::ArcStoreStrong { slot, .. } =
                inst
                && let StrongSlot::Frame { frame, .. } = slot
                && !matches!(frame, Operand::Val(q) if types.get(q) == Some(&Type::I64))
            {
                return Err(error(format!("v{}: ARC frame requires SSA I64", v.0)));
            }
        }
        if f.return_ty == Type::Ref
            && let Terminator::Return(Some(op)) = &b.terminator
            && !reference(op)
            && !matches!(
                op,
                Operand::Constant(Constant::String(_) | Constant::StringWtf8(_))
            )
        {
            return Err(error(format!(
                "Ref return in b{} requires SSA Ref, null or a permanent literal",
                b.id.0
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn ref_return_does_not_accept_scalar_with_owned_contract() {
        let f = Function {
            symbol: "retorno_ref".into(),
            name: "retorno_ref".into(),
            debug_info: None,
            params: vec![(ValueId(0), "bits".into(), Type::I64)],
            return_ty: Type::Ref,
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![],
                terminator: Terminator::Return(Some(Operand::Val(ValueId(0)))),
            }],
        };
        let mut classes = HashMap::from([(ValueId(0), super::super::Ownership::Owned)]);
        let before = classes.clone();
        let mut plan = super::super::TokenPlan {
            ret: super::super::TokenReturn::Owned,
            ..Default::default()
        };
        assert!(
            super::super::produce_and_verify_tokens(
                &f,
                &mut classes,
                &mut plan,
                &FunctionTables::default(),
                &super::super::ScopePlan::default()
            )
            .unwrap_err()
            .contains("Ref return")
        );
        assert_eq!(classes, before);
        assert!(plan.instructions.is_empty());
        let mut valid = f.clone();
        valid.params[0].2 = Type::Ref;
        super::super::produce_and_verify_tokens(
            &valid,
            &mut classes,
            &mut plan,
            &FunctionTables::default(),
            &super::super::ScopePlan::default(),
        )
        .unwrap();
        for constant in [
            Constant::Null,
            Constant::String("literal".into()),
            Constant::StringWtf8(vec![120]),
        ] {
            valid.blocks[0].terminator = Terminator::Return(Some(Operand::Constant(constant)));
            verify(&valid).unwrap();
        }
    }

    fn function() -> Function {
        Function {
            symbol: "ssa".into(),
            name: "ssa".into(),
            debug_info: None,
            params: vec![(ValueId(0), "x".into(), Type::Ref)],
            return_ty: Type::Ref,
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![(
                    ValueId(1),
                    Instruction::ArcCopy {
                        value: Operand::Val(ValueId(0)),
                    },
                    Type::Ref,
                )],
                terminator: Terminator::Return(Some(Operand::Val(ValueId(1)))),
            }],
        }
    }

    #[test]
    fn arc_operations_do_not_create_references_by_annotation() {
        let mut f = function();
        f.params[0].2 = Type::I64;
        assert!(verify(&f).unwrap_err().contains("SSA reference or null"));
        f.blocks[0].instructions[0].1 = Instruction::ArcCopy {
            value: Operand::Constant(Constant::Int(0)),
        };
        assert!(verify(&f).is_err());
        f.blocks[0].instructions[0].1 = Instruction::ArcCopy {
            value: Operand::Constant(Constant::Null),
        };
        verify(&f).unwrap();
        f.blocks[0].instructions[0].1 = Instruction::ArcLoadStrong {
            slot: StrongSlot::Frame {
                frame: Operand::Val(ValueId(0)),
                index: 0,
            },
        };
        verify(&f).unwrap();
        f.params[0].2 = Type::Ref;
        assert!(
            verify(&f)
                .unwrap_err()
                .contains("ARC frame requires SSA I64")
        );
    }

    #[test]
    fn rejects_invalid_destinations_ids_and_uses() {
        let mut f = function();
        verify(&f).unwrap();
        f.blocks[0].terminator = Terminator::Branch(BlockId(99));
        assert!(verify(&f).unwrap_err().contains("absent b99"));
        let mut classes = HashMap::from([(ValueId(0), super::super::Ownership::Owned)]);
        let before = classes.clone();
        let mut plan = super::super::TokenPlan::default();
        assert!(
            super::super::produce_and_verify_tokens(
                &f,
                &mut classes,
                &mut plan,
                &FunctionTables::default(),
                &super::super::ScopePlan::default()
            )
            .is_err()
        );
        assert_eq!(classes, before);
        assert!(plan.instructions.is_empty());
        f = function();
        f.blocks[0].instructions[0].0 = ValueId(0);
        assert!(verify(&f).unwrap_err().contains("repeated v0"));
        f = function();
        f.blocks[0].instructions[0].1 = Instruction::ArcCopy {
            value: Operand::Val(ValueId(1)),
        };
        assert!(verify(&f).unwrap_err().contains("does not dominate"));
        f.blocks[0].instructions[0].1 = Instruction::ArcCopy {
            value: Operand::Val(ValueId(99)),
        };
        assert!(verify(&f).unwrap_err().contains("missing v99"));
    }

    #[test]
    fn loop_phi_uses_edge_value_and_requires_coverage() {
        let mut f = function();
        f.blocks[0].terminator = Terminator::Branch(BlockId(1));
        f.blocks.push(BasicBlock {
            id: BlockId(1),
            instructions: vec![
                (
                    ValueId(2),
                    Instruction::Phi {
                        ty: Type::Ref,
                        incoming: vec![
                            (BlockId(0), Operand::Val(ValueId(1))),
                            (BlockId(1), Operand::Val(ValueId(3))),
                        ],
                    },
                    Type::Ref,
                ),
                (
                    ValueId(3),
                    Instruction::ArcMove {
                        value: Operand::Val(ValueId(2)),
                    },
                    Type::Ref,
                ),
            ],
            terminator: Terminator::Branch(BlockId(1)),
        });
        verify(&f).unwrap();
        if let Instruction::Phi { incoming, .. } = &mut f.blocks[1].instructions[0].1 {
            incoming[0].1 = Operand::Val(ValueId(3));
        }
        assert!(verify(&f).unwrap_err().contains("does not dominate"));
        if let Instruction::Phi { incoming, .. } = &mut f.blocks[1].instructions[0].1 {
            incoming[0].1 = Operand::Val(ValueId(1));
        }
        if let Instruction::Phi { incoming, .. } = &mut f.blocks[1].instructions[0].1 {
            incoming.pop();
        }
        assert!(verify(&f).unwrap_err().contains("does not cover"));
        // A dead predecessor needs no entry: the cleanup removes the block.
        if let Instruction::Phi { incoming, .. } = &mut f.blocks[1].instructions[0].1 {
            incoming.push((BlockId(1), Operand::Val(ValueId(3))));
        }
        f.blocks.push(BasicBlock {
            id: BlockId(2),
            instructions: vec![],
            terminator: Terminator::Branch(BlockId(1)),
        });
        verify(&f).unwrap();
        if let Instruction::Phi { incoming, .. } = &mut f.blocks[1].instructions[0].1 {
            incoming.pop();
        }
        if let Instruction::Phi { incoming, .. } = &mut f.blocks[1].instructions[0].1 {
            incoming.push((BlockId(0), Operand::Val(ValueId(1))));
        }
        assert!(verify(&f).unwrap_err().contains("invalid Phi entry"));
    }
}
