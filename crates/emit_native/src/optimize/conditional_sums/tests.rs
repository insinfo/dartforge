//! Which conditional sums leave their branch, and what they become.
use super::*;

fn v(n: u32) -> Operand {
    Operand::Val(ValueId(n))
}

fn number(d: f64) -> Operand {
    Operand::Constant(Constant::Double(d))
}

fn block(id: u32, instructions: Vec<(u32, Instruction, Type)>, to: Terminator) -> BasicBlock {
    BasicBlock {
        id: BlockId(id),
        instructions: instructions
            .into_iter()
            .map(|(v, i, t)| (ValueId(v), i, t))
            .collect(),
        terminator: to,
    }
}

fn phi(incoming: Vec<(u32, Operand)>) -> Instruction {
    Instruction::Phi {
        incoming: incoming.into_iter().map(|(b, o)| (BlockId(b), o)).collect(),
        ty: Type::F64,
    }
}

/// `var s = start; while (c) { if (c) s = sum; } return s;`, where the phi of
/// the loop is 3 (`s`), the sum 4 and the value after the `if` 5. The
/// parameters are `c` (0), `v` (1) and `start` (2).
fn accumulating(start: Operand, sum: Instruction) -> Function {
    let when = |then, other| Terminator::CondBranch {
        cond: v(0),
        then_block: BlockId(then),
        else_block: BlockId(other),
    };
    Function {
        symbol: "f".into(),
        name: "f".into(),
        params: vec![
            (ValueId(0), "c".into(), Type::I1),
            (ValueId(1), "v".into(), Type::F64),
            (ValueId(2), "start".into(), Type::F64),
        ],
        return_ty: Type::F64,
        blocks: vec![
            block(0, vec![], Terminator::Branch(BlockId(1))),
            block(
                1,
                vec![(3, phi(vec![(0, start), (4, v(5))]), Type::F64)],
                when(2, 5),
            ),
            block(2, vec![], when(3, 4)),
            block(3, vec![(4, sum, Type::F64)], Terminator::Branch(BlockId(4))),
            block(
                4,
                vec![(5, phi(vec![(3, v(4)), (2, v(3))]), Type::F64)],
                Terminator::Branch(BlockId(1)),
            ),
            block(5, vec![], Terminator::Return(Some(v(3)))),
        ],
        debug_info: None,
    }
}

/// The terms that the phi joins and the operation after it, as text: `==` of
/// the constants takes the two zeros for one.
fn joined(f: &Function) -> String {
    format!("{:?}", f.blocks[4].instructions)
}

fn expected(other: f64, operation: Instruction) -> String {
    let join = phi(vec![(3, v(1)), (2, number(other))]);
    format!(
        "{:?}",
        [
            (ValueId(6), join, Type::F64),
            (ValueId(5), operation, Type::F64),
        ]
    )
}

#[test]
fn the_sum_goes_after_the_phi_of_its_term() {
    for sum in [Instruction::FAdd(v(3), v(1)), Instruction::FAdd(v(1), v(3))] {
        let mut f = accumulating(number(0.0), sum);
        assert_eq!(rewrite(&mut f), 1);
        assert_eq!(joined(&f), expected(-0.0, Instruction::FAdd(v(3), v(6))));
        assert!(f.blocks[3].instructions.is_empty());
        assert_eq!(rewrite(&mut f), 0);
    }
    let mut f = accumulating(number(-0.0), Instruction::FSub(v(3), v(1)));
    assert_eq!(rewrite(&mut f), 1);
    assert_eq!(joined(&f), expected(0.0, Instruction::FSub(v(3), v(6))));
}

#[test]
fn a_value_that_may_be_a_signalling_nan_keeps_the_branch() {
    for start in [v(2), number(f64::NAN)] {
        let mut f = accumulating(start, Instruction::FAdd(v(3), v(1)));
        assert_eq!(rewrite(&mut f), 0);
    }
}

#[test]
fn other_shapes_keep_the_branch() {
    let add = || Instruction::FAdd(v(3), v(1));
    for other in [
        // `v - s` and `v + v` do not accumulate in `s`; the product is another neutral.
        Instruction::FSub(v(1), v(3)),
        Instruction::FAdd(v(1), v(1)),
        Instruction::FMul(v(3), v(1)),
    ] {
        assert_eq!(rewrite(&mut accumulating(number(0.0), other)), 0);
    }
    // More work in the branch.
    let mut f = accumulating(number(0.0), add());
    let more = (ValueId(9), Instruction::FMul(v(1), v(1)), Type::F64);
    f.blocks[3].instructions.insert(0, more);
    assert_eq!(rewrite(&mut f), 0);
    // The sum has another use.
    let mut f = accumulating(number(0.0), add());
    f.blocks[5].terminator = Terminator::Return(Some(v(4)));
    assert_eq!(rewrite(&mut f), 0);
    // The other way brings another value.
    let mut f = accumulating(number(0.0), add());
    f.blocks[4].instructions[0].1 = phi(vec![(3, v(4)), (2, v(1))]);
    assert_eq!(rewrite(&mut f), 0);
    // The branch brings a value that is not its sum.
    let mut f = accumulating(number(0.0), add());
    f.blocks[4].instructions[0].1 = phi(vec![(3, v(1)), (2, v(3))]);
    assert_eq!(rewrite(&mut f), 0);
}
