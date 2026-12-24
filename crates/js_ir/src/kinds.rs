//! The kinds of number that the values of a whole graph may be
//! (`SsaTypePropagator`, `ssa/types_propagation.dart`).
//!
//! The assembler gives each node its value when it makes it: the variable of a
//! loop has its declared type then, for nobody has seen what the iterations
//! write. Here the operators, the phis and the variables of the loops start with
//! no kind and get the ones their inputs give, until nothing changes: the least
//! set that holds for every iteration. The rules of the operators
//! ([`crate::numbers`]) only grow with the kinds of their operands, and there
//! are eight kinds, so it ends.

use crate::graph::*;
use crate::numbers::{self, BinaryOp};
use crate::value::kind::{FRACTION, INFINITE, INT, NUM};
use dartforge_frontend::ast;
use rustc_hash::FxHashMap;

fn number_operator(op: ast::BinaryOp) -> Option<BinaryOp> {
    use ast::BinaryOp as B;
    Some(match op {
        B::Add => BinaryOp::Add,
        B::Sub => BinaryOp::Subtract,
        B::Mul => BinaryOp::Multiply,
        B::Div => BinaryOp::Divide,
        B::TruncDiv => BinaryOp::TruncatingDivide,
        B::Rem => BinaryOp::Modulo,
        B::Shl => BinaryOp::ShiftLeft,
        B::Shr => BinaryOp::ShiftRight,
        B::UShr => BinaryOp::ShiftRightUnsigned,
        B::BitAnd => BinaryOp::And,
        B::BitOr => BinaryOp::Or,
        B::BitXor => BinaryOp::Xor,
        B::Eq | B::NotEq | B::Lt | B::Gt | B::LtEq | B::GtEq => return None,
        B::And | B::Or | B::IfNull | B::NotBinary => return None,
    })
}

/// The kinds of each node, by its index: those of its value unless it is a
/// number that the operators, the phis or the loops make.
pub fn number_kinds(g: &Graph) -> Vec<u32> {
    let mut exits: FxHashMap<Op, Vec<NodeId>> = FxHashMap::default();
    let mut moving = Vec::new();
    let mut kinds: Vec<u32> = g.nodes.iter().map(|n| n.value.kinds).collect();
    let number = |n: NodeId| g.value(n).only(NUM);
    for &n in g.regions.iter().flatten() {
        let node = g.node(n);
        match node.op {
            Op::Break(_) | Op::Continue(_) => exits.entry(node.op).or_default().push(n),
            Op::Phi { .. } | Op::LoopParam { .. } if number(n) => moving.push(n),
            Op::Call(c)
                if number(n)
                    && node.inputs.iter().all(|&i| number(i))
                    && (g.calls[c.index()].operator)
                        .is_some_and(|o| number_operator(o).is_some()) =>
            {
                moving.push(n);
            }
            _ => {}
        }
    }
    for &n in &moving {
        kinds[n.index()] = 0;
    }
    let given = |kinds: &[u32], exit: Op, index: u32| {
        exits.get(&exit).into_iter().flatten().fold(0, |all, &x| {
            all | kinds[g.node(x).inputs[index as usize].index()]
        })
    };
    loop {
        let mut changed = false;
        for &n in &moving {
            let node = g.node(n);
            let of = |i: usize| kinds[node.inputs[i].index()];
            let now = match node.op {
                Op::Phi { of, index } => given(&kinds, Op::Break(of), index),
                Op::LoopParam { of, index } => {
                    kinds[g.node(of).inputs[index as usize].index()]
                        | given(&kinds, Op::Continue(of), index)
                }
                Op::Call(c) => {
                    let op = g.calls[c.index()].operator.and_then(number_operator);
                    let r = numbers::binary(op.expect("an operator of numbers"), of(0), of(1));
                    // The `NaN` of an `int` is with its infinities.
                    if node.value.only(INT) && r & FRACTION != 0 {
                        r & INT | INFINITE
                    } else {
                        r
                    }
                }
                _ => unreachable!("not one that moves"),
            };
            // What the assembler knew still holds.
            let now = now & node.value.kinds;
            if now != kinds[n.index()] {
                kinds[n.index()] = now;
                changed = true;
            }
        }
        if !changed {
            return kinds;
        }
    }
}
