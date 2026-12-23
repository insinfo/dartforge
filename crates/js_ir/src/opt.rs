//! The passes that need to see what comes after a node.

use crate::assemble::{World, can_throw, effects};
use crate::graph::*;
use rustc_hash::FxHashMap;

/// Takes out what nobody uses and whose execution nobody can tell
/// (`SsaDeadCodeEliminator`), and the values a structure gives to a phi nobody
/// reads.
pub fn remove_dead(g: &mut Graph, world: &dyn World) {
    let mut breaks: FxHashMap<NodeId, Vec<NodeId>> = FxHashMap::default();
    let mut phis: FxHashMap<NodeId, Vec<NodeId>> = FxHashMap::default();
    for r in &g.regions {
        for &n in r {
            match g.op(n) {
                Op::Break(of) => breaks.entry(of).or_default().push(n),
                // In the order of their indices.
                Op::Phi { of, .. } => phis.entry(of).or_default().push(n),
                _ => {}
            }
        }
    }
    let mut uses = g.uses();
    let mut dead = vec![false; g.nodes.len()];
    let mut work: Vec<NodeId> = g.regions.iter().flatten().copied().collect();
    loop {
        while let Some(n) = work.pop() {
            if dead[n.index()] || uses[n.index()] != 0 {
                continue;
            }
            let mut released = Vec::new();
            if let Op::Phi { of, index } = g.op(n) {
                for &b in breaks.get(&of).into_iter().flatten() {
                    released.push(g.nodes[b.index()].inputs.remove(index as usize));
                }
                let l = phis.get_mut(&of).expect("has this one");
                l.retain(|&p| p != n);
                for (i, &p) in l.iter().enumerate() {
                    let index = i as u32;
                    g.nodes[p.index()].op = Op::Phi { of, index };
                }
            } else {
                let node = g.node(n);
                let value = |x: NodeId| g.value(x);
                if node.op.is_exit()
                    || node.op.is_structure()
                    || matches!(
                        node.op,
                        Op::CellNew(_) | Op::CellSet(_) | Op::LoopParam { .. }
                    )
                    || effects(g, world, node.op, &node.inputs, &value).has_side_effects()
                    || can_throw(g, node.op, &node.inputs, &value)
                {
                    continue;
                }
                released = std::mem::take(&mut g.nodes[n.index()].inputs);
            }
            dead[n.index()] = true;
            for i in released {
                uses[i.index()] -= 1;
                work.push(i);
            }
        }
        let mut merged = false;
        // An `if` whose branches do nothing any more, or leave in the same way:
        // only its condition is left.
        for r in (0..g.regions.len()).rev() {
            for k in 0..g.regions[r].len() {
                let n = g.regions[r][k];
                let Op::If { then, otherwise } = g.op(n) else {
                    continue;
                };
                let idle = |r: RegionId| {
                    let mut left = g.region(r).iter().filter(|x| !dead[x.index()]);
                    matches!((left.next(), left.next()), (Some(&b), None) if g.op(b) == Op::Break(n))
                };
                if !dead[n.index()]
                    && phis.get(&n).is_none_or(|l| l.is_empty())
                    && idle(then)
                    && idle(otherwise)
                {
                    dead[n.index()] = true;
                    for i in std::mem::take(&mut g.nodes[n.index()].inputs) {
                        uses[i.index()] -= 1;
                        work.push(i);
                    }
                }
                let last = |r: RegionId| g.region(r).last().map(|&x| g.op(x));
                if dead[n.index()] || last(then) != last(otherwise) {
                    continue;
                }
                let live = |r: RegionId| -> Vec<NodeId> {
                    let nodes = g.region(r).iter().copied();
                    nodes.filter(|x| !dead[x.index()]).collect()
                };
                let (a, b) = (live(then), live(otherwise));
                if !same_exit(g, n, &a, &b) {
                    continue;
                }
                // Nothing runs after an `if` that does not complete.
                merged = true;
                let mut gone = b;
                gone.push(n);
                for x in gone {
                    dead[x.index()] = true;
                    if let Op::Break(of) = g.op(x) {
                        let l = breaks.get_mut(&of).expect("has this one");
                        l.retain(|&b| b != x);
                    }
                    for i in std::mem::take(&mut g.nodes[x.index()].inputs) {
                        uses[i.index()] -= 1;
                        work.push(i);
                    }
                }
                for &x in &a {
                    g.nodes[x.index()].region = RegionId(r as u32);
                }
                g.regions[then.index()].clear();
                g.regions[r].splice(k + 1.., a);
                break;
            }
        }
        if work.is_empty() && !merged {
            break;
        }
    }
    for r in &mut g.regions {
        r.retain(|n| !dead[n.index()]);
    }
}

/// Takes out the [`Op::Known`]s, whose value is their input
/// (`SsaTypeKnownRemover`, `ssa/codegen_helpers.dart`): nothing is moved to
/// another region after this.
pub fn remove_known(g: &mut Graph) {
    // What is in no region is not written, and an input of it may be a node that
    // the dead code elimination emptied.
    let written: Vec<usize> = g.regions.iter().flatten().map(|n| n.index()).collect();
    for n in written {
        for k in 0..g.nodes[n].inputs.len() {
            let mut i = g.nodes[n].inputs[k];
            while let Op::Known(_) = g.op(i) {
                i = g.node(i).inputs[0];
            }
            g.nodes[n].inputs[k] = i;
        }
    }
    let nodes = &g.nodes;
    for r in &mut g.regions {
        r.retain(|n| !matches!(nodes[n.index()].op, Op::Known(_)));
    }
}

/// Whether the two branches of `n` only leave, both to the same place with the
/// same values.
fn same_exit(g: &Graph, n: NodeId, a: &[NodeId], b: &[NodeId]) -> bool {
    let (Some((&x, a)), Some((&y, b))) = (a.split_last(), b.split_last()) else {
        return false;
    };
    let literal = |n: NodeId| matches!(g.op(n), Op::Null | Op::Bool(_));
    let (p, q) = (g.node(x), g.node(y));
    p.op.is_exit()
        && p.op == q.op
        && p.op != Op::Break(n)
        && p.inputs.len() == q.inputs.len()
        && a.iter().chain(b).all(|&n| literal(n))
        && (p.inputs.iter().zip(&q.inputs))
            .all(|(&i, &j)| i == j || literal(i) && g.op(i) == g.op(j))
}
