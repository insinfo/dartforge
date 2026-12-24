//! Checks a graph (`HValidator`, `ssa/validate.dart`): what the builder, the
//! passes and the generator take for granted.
//!
//! * Regions: a tree under the entry, each one of the structure that owns it
//!   ("Instruction in wrong block", "dominated block not pointing back").
//! * Ends: a region is not empty and goes somewhere ("empty block", "block ends
//!   with non-tail node", "Non-exit block without successor"). It ends with an
//!   exit, or with a structure that nothing leaves: the block after that one
//!   would have no predecessor, and `dart2js` does not open it either
//!   (`SsaBranchBuilder`, both branches aborted). The other way holds too:
//!   nothing follows an exit or such a structure, and something follows a
//!   structure that is left. A `finally` that does not complete is never left,
//!   whatever its body does.
//! * Jumps: `break` and `continue` are inside what they leave or repeat, a
//!   `break` not from its `finally` ("Break or continue node without one
//!   successor").
//! * Values: every input is computed on the way to its use, in this region
//!   before it or in one around, before the structure ("Definition does not
//!   dominate use").
//! * Types: a field is only read from what is known to have it, by the value of
//!   the input alone. What a test says of it is a `Known` made inside the test,
//!   which the rule above keeps there: `dart2js` does not ask it, and a read
//!   taken out of its test runs the accessor of another class.
//! * Phis: right after their structure, one for each value of every break that
//!   leaves it (inputs × predecessors), and what each break gives is in the set
//!   of the phi. The same for the parameters of a loop, its entry and its
//!   `continue`s.
//! * Uses: the number of inputs of each operation, and a condition is a `bool`.
//!
//! Critical edges have no counterpart: a phi is written where its structure ends,
//! not in a predecessor. The order of the effects is checked on the text
//! (`emit_js`, `ssa/generate.rs`, `check_order`).
//!
//! The production emitter runs it with `DARTFORGE_JSPROD_SSA_VERIFY=1`, which the
//! fuzzer sets (`scripts/fuzz-js-ssa.py`), and in builds with debug assertions.

use crate::assemble::World;
use crate::graph::*;
use crate::value::{Value, kind};
use rustc_hash::FxHashMap;

pub fn verify(g: &Graph, world: &dyn World) -> Result<(), String> {
    let mut place = FxHashMap::default();
    for (r, nodes) in g.regions.iter().enumerate() {
        for (at, &n) in nodes.iter().enumerate() {
            if place.insert(n, at).is_some() {
                return Err(format!("{n:?} is in two places"));
            }
            if g.node(n).region.index() != r {
                return Err(format!("{n:?} is not in the region it says"));
            }
        }
    }
    let v = Verifier { g, world, place };
    let mut reached = 1;
    v.region(ENTRY, &mut reached)?;
    Ok(())
}

struct Verifier<'g> {
    g: &'g Graph,
    world: &'g dyn World,
    /// The index of each node in its region.
    place: FxHashMap<NodeId, usize>,
}

impl Verifier<'_> {
    fn region(&self, r: RegionId, reached: &mut usize) -> Result<(), String> {
        *reached += 1;
        // Each region has one owner: more visits than regions is a cycle.
        if *reached > self.g.regions.len() + 1 {
            return Err(format!("{r:?} is in two structures"));
        }
        let nodes = self.g.region(r);
        for (at, &n) in nodes.iter().enumerate() {
            let op = self.g.op(n);
            // A structure that no `break` leaves also ends its region.
            let last = at + 1 == nodes.len();
            let ends = op.is_exit() || last && op.is_structure() && self.left(n) == 0;
            if ends != last || !last && op.is_structure() && self.left(n) == 0 {
                return Err(format!("{r:?}: {op:?} at {at} of {}", nodes.len()));
            }
            self.node(n, at).map_err(|e| format!("{n:?} {op:?}: {e}"))?;
            for inner in op.regions() {
                if self.g.owners[inner.index()] != Some(n) {
                    return Err(format!("{inner:?} is not of {n:?}"));
                }
                self.region(inner, reached)?;
            }
        }
        if nodes.is_empty() {
            return Err(format!("{r:?} is empty"));
        }
        Ok(())
    }

    /// `n` runs before the node at `at` of `r` whenever that one does.
    fn dominates(&self, n: NodeId, mut r: RegionId, mut at: usize) -> bool {
        let Some(&place) = self.place.get(&n) else {
            return false;
        };
        let of = self.g.node(n).region;
        loop {
            if r == of {
                return place < at;
            }
            let Some(owner) = self.g.owners[r.index()] else {
                return false;
            };
            let Some(&outer) = self.place.get(&owner) else {
                return false;
            };
            (r, at) = (self.g.node(owner).region, outer);
        }
    }

    fn within(&self, small: Value, large: Value) -> bool {
        self.world.classes().is_in(small, large)
    }

    /// The values that the exits `is` of `of` carry, all inside one of its
    /// `regions`.
    fn exits(
        &self,
        of: NodeId,
        is: Op,
        regions: &[RegionId],
        count: usize,
    ) -> Result<Vec<NodeId>, String> {
        let mut out = Vec::new();
        for r in 0..self.g.regions.len() {
            let Some(&last) = self.g.regions[r].last() else {
                continue;
            };
            if self.g.op(last) != is || !self.lives(RegionId(r as u32)) {
                continue;
            }
            let mut inside = RegionId(r as u32);
            while !regions.contains(&inside) {
                let Some(owner) = self.g.owners[inside.index()] else {
                    return Err(format!("{last:?} leaves {of:?} from outside"));
                };
                inside = self.g.node(owner).region;
            }
            let inputs = &self.g.node(last).inputs;
            if inputs.len() != count {
                return Err(format!("{last:?} gives {} of {count} values", inputs.len()));
            }
            out.push(last);
        }
        Ok(out)
    }

    /// How many exits go on right after `n`.
    fn left(&self, n: NodeId) -> usize {
        // A `finally` that does not complete replaces every exit of the body.
        if let Op::Try {
            finally: Some(f), ..
        } = self.g.op(n)
            && (self.g.region(f).last()).is_none_or(|&l| self.g.op(l) != Op::EndFinally)
        {
            return 0;
        }
        (self.g.regions.iter().enumerate())
            .filter(|(r, nodes)| {
                nodes.last().is_some_and(|&l| self.g.op(l) == Op::Break(n))
                    && self.lives(RegionId(*r as u32))
            })
            .count()
    }

    /// The region is reached from the entry.
    fn lives(&self, mut r: RegionId) -> bool {
        while let Some(owner) = self.g.owners[r.index()] {
            if !self.place.contains_key(&owner) {
                return false;
            }
            r = self.g.node(owner).region;
        }
        r == ENTRY
    }

    fn node(&self, n: NodeId, at: usize) -> Result<(), String> {
        let g = self.g;
        let node = g.node(n);
        for &i in &node.inputs {
            if !self.dominates(i, node.region, at) {
                return Err(format!("{i:?} {:?} is not computed here", g.op(i)));
            }
            if matches!(g.op(i), op if op.is_exit() || op.is_structure()) {
                return Err(format!("{i:?} has no value"));
            }
        }
        let condition = |i: usize| {
            let x = node.inputs[i];
            let bool_ = world_bool(self.world, g.value(x));
            bool_
                .then_some(())
                .ok_or(format!("{x:?} is not a condition"))
        };
        let call = |c: CallId| {
            let c = &g.calls[c.index()];
            (c.input_types.len() == node.inputs.len() && c.named.len() <= node.inputs.len())
                .then_some(node.inputs.len())
                .ok_or(format!("{} static types", c.input_types.len()))
        };
        let expected = match node.op {
            Op::This | Op::Param(_) | Op::Constant(_) | Op::Null | Op::Bool(_) => 0,
            Op::Phi { of, .. } | Op::LoopParam { of, .. } => {
                self.joined(n, of, at)?;
                0
            }
            Op::CellNew(c) | Op::CellSet(c) | Op::CellGet(c) => {
                if c.index() >= g.cells.len() {
                    return Err("no such variable".into());
                }
                usize::from(!matches!(node.op, Op::CellGet(_)))
            }
            Op::FieldGet(f) => {
                let x = node.inputs[0];
                if !self.world.has_field(f, g.value(x)) {
                    return Err(format!("{x:?} may be an object without {f:?}"));
                }
                1
            }
            Op::FieldSet(_) => 2,
            Op::StaticGet(_) => 0,
            Op::StaticSet(_) => 1,
            Op::Call(c) | Op::Getter(c) | Op::Setter(c) | Op::Concat(c) => call(c)?,
            Op::As(_, c) => {
                call(c)?;
                1
            }
            Op::Identical | Op::Same | Op::Equals(_) => 2,
            Op::Not | Op::If { .. } => {
                condition(0)?;
                1
            }
            Op::MoveNext | Op::Current => {
                let of = node.inputs.first().map(|&i| g.op(i));
                if !matches!(of, Some(Op::Iterate(_))) {
                    return Err("of something that is not an iteration".into());
                }
                1
            }
            Op::Iterate(_) | Op::IsNull | Op::Is(_) | Op::Known(_) | Op::NullCheck => 1,
            Op::Block(_) | Op::Try { .. } | Op::Caught(_) => 0,
            Op::Loop(body) => {
                let count = node.inputs.len();
                self.exits(n, Op::Continue(n), &[body], count)?;
                count
            }
            Op::EndFinally => {
                let owner = g.owners[node.region.index()].map(|o| g.op(o));
                match owner {
                    Some(Op::Try { finally, .. }) if finally == Some(node.region) => 0,
                    _ => return Err("outside a `finally`".into()),
                }
            }
            Op::Break(of) | Op::Continue(of) => {
                if !self.place.contains_key(&of) || !g.sees(node.region, of) {
                    return Err(format!("{of:?} is not around"));
                }
                node.inputs.len()
            }
            Op::Rethrow(of) => {
                let catch = match g.op(of) {
                    Op::Try { catch, .. } => catch,
                    _ => None,
                };
                let mut r = Some(node.region);
                while r.is_some() && r != catch {
                    r = r
                        .and_then(|r| g.owners[r.index()])
                        .map(|o| g.node(o).region);
                }
                if r.is_none() {
                    return Err(format!("outside the `catch` of {of:?}"));
                }
                0
            }
            Op::Return => node.inputs.len().min(1),
            Op::Throw => 1,
            Op::Unreachable => 0,
        };
        if node.inputs.len() != expected {
            return Err(format!("{} inputs", node.inputs.len()));
        }
        // Each value of the breaks has a phi.
        if node.op.is_structure() {
            let phis = g.region(node.region)[at + 1..]
                .iter()
                .take_while(|&&p| matches!(g.op(p), Op::Phi { of, .. } if of == n))
                .count();
            let regions: Vec<RegionId> = match node.op {
                Op::Try { body, catch, .. } => std::iter::once(body).chain(catch).collect(),
                op => op.regions().collect(),
            };
            self.exits(n, Op::Break(n), &regions, phis)?;
        }
        Ok(())
    }

    /// A phi or a parameter of a loop: where it is and what it may be.
    fn joined(&self, n: NodeId, of: NodeId, at: usize) -> Result<(), String> {
        let g = self.g;
        let node = g.node(n);
        let nodes = g.region(node.region);
        let (first, index, exits, mut given) = match node.op {
            Op::Phi { index, .. } => {
                let first = match self.place.get(&of) {
                    Some(&p) if g.node(of).region == node.region => p + 1,
                    _ => return Err(format!("{of:?} is not next to it")),
                };
                (first, index, Op::Break(of), Vec::new())
            }
            Op::LoopParam { index, .. } => {
                if g.owners[node.region.index()] != Some(of) {
                    return Err(format!("it is not in {of:?}"));
                }
                let entry = g.node(of).inputs.get(index as usize).copied();
                let entry = entry.ok_or("without a first value")?;
                (0, index, Op::Continue(of), vec![entry])
            }
            _ => unreachable!("a phi or a parameter"),
        };
        if at != first + index as usize
            || nodes[first..at]
                .iter()
                .any(|&p| std::mem::discriminant(&g.op(p)) != std::mem::discriminant(&node.op))
        {
            return Err(format!("at {at}, the structure ends at {first}"));
        }
        for r in 0..g.regions.len() {
            if let Some(&last) = g.regions[r].last()
                && g.op(last) == exits
                && self.lives(RegionId(r as u32))
            {
                let v = g.node(last).inputs.get(index as usize).copied();
                given.push(v.ok_or(format!("{last:?} does not give it"))?);
            }
        }
        for x in given {
            // What the assembler knew at the exit may be less than the node says.
            if !self.within(g.value(g.unchecked(x)), node.value) && !node.value_is_declared() {
                return Err(format!("{x:?} may be more than it: {:?}", g.value(x)));
            }
        }
        Ok(())
    }
}

impl Node {
    /// The set comes from the static type, which a trusted cast may break.
    fn value_is_declared(&self) -> bool {
        matches!(self.op, Op::LoopParam { .. })
    }
}

fn world_bool(world: &dyn World, v: Value) -> bool {
    // A value of a promoted or trusted type still has `bool`s in it.
    !world.classes().disjoint(v, Value::BOOL) || v.only(kind::NULL)
}
