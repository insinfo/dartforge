//! Adds nodes to a graph and simplifies them on the way in.
//!
//! `dart2js` builds the whole graph and then runs its phases over it
//! (`optimize.dart:143-238`). The regions of [`crate::graph`] let most of that
//! work happen as a node is added, when everything that dominates it is already
//! there: the simplifier (`SsaInstructionSimplifier`), the global value numbering
//! (`SsaGlobalValueNumberer`) and the load elimination (`SsaLoadElimination`) are
//! questions about what came before. The ones that look at what comes after (the
//! uses, what a loop changes) are the passes of [`crate::opt`], which copy a graph
//! through this same assembler.
//!
//! The state that a region sees:
//!
//! * `available`: the nodes without effects that dominate this point, by what they
//!   compute. One that reads memory is dropped by a node that writes that place.
//! * `memory`: the last value read from or written to a field through a value. The
//!   same rule drops it; a join keeps what all its exits agree on.
//! * `facts`: what the conditions around this point say of the values.

use crate::effects::{INDEX, INSTANCE, STATIC, SideEffects};
use crate::graph::*;
use crate::kernel::ConstValue;
use crate::value::{Classes, Maybe, Value, kind};
use dartforge_elements::model::VariableId;
use dartforge_types::table::TypeId;
use rustc_hash::FxHashMap;

/// What the program says beyond the function.
pub trait World {
    fn classes(&self) -> &Classes;
    /// The values that a program without broken promises gives to a variable of
    /// the type (`_trustType`), and whether they are exactly those of the type.
    fn declared(&self, t: TypeId) -> crate::declared::Declared;
    /// The values that the program writes in the field, when they are known to be
    /// fewer than those of its type.
    fn field(&self, _: VariableId) -> Option<Value> {
        None
    }
    /// Nobody writes the field after its object can be seen.
    fn is_final(&self, v: VariableId) -> bool;
    /// Every object in `v` keeps the field `f` as a property of its own, with
    /// no accessor in its place: what [`Op::FieldGet`] takes for granted. `null`
    /// is asked apart ([`can_throw`]).
    fn has_field(&self, f: VariableId, v: Value) -> bool;
    /// What the call may write and read.
    fn effects(&self, callee: Callee) -> SideEffects;
    /// No object of the type exists in the program.
    fn is_uninhabited(&self, _: TypeId) -> bool {
        false
    }
}

/// A place in memory, by the value that holds the object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Field(VariableId, NodeId),
    Static(VariableId),
}

#[derive(Debug, Clone, Copy)]
struct Stored {
    place: Place,
    value: NodeId,
}

/// The part of the state that is not undone by leaving a region but joined.
#[derive(Debug, Clone, Default)]
pub struct Memory(Vec<Stored>);

/// What to undo when a region ends.
#[derive(Debug, Clone, Copy)]
pub struct Mark {
    log: usize,
    facts: usize,
}

type Key = (Op, SourceId, Vec<NodeId>);

#[derive(Debug, Clone, Copy)]
struct Fact {
    of: NodeId,
    value: Value,
    region: RegionId,
}

pub struct Assembler<'w> {
    pub graph: Graph,
    pub world: &'w dyn World,
    /// Where the next node goes; nothing is reached after an exit.
    pub region: Option<RegionId>,
    pub source: SourceId,
    pub memory: Memory,
    available: FxHashMap<Key, (NodeId, u32)>,
    /// The keys added and what each one replaced.
    log: Vec<(Key, Option<(NodeId, u32)>)>,
    /// How many times each place was written: a node that reads one is available
    /// while its count is the same.
    writes: [u32; 3],
    /// What is known of a value, and the region from whose end on it is not.
    facts: Vec<Fact>,
}

impl<'w> Assembler<'w> {
    pub fn new(world: &'w dyn World) -> Self {
        let mut graph = Graph::default();
        let entry = graph.add_region();
        Assembler {
            graph,
            world,
            region: Some(entry),
            source: SourceId(0),
            memory: Memory::default(),
            available: FxHashMap::default(),
            log: Vec::new(),
            writes: [0; 3],
            facts: Vec::new(),
        }
    }

    /// The writes counted, to go back to with [`Self::restore`].
    pub fn state(&self) -> [u32; 3] {
        self.writes
    }
    pub fn restore(&mut self, writes: [u32; 3]) {
        self.writes = writes;
    }

    pub fn reached(&self) -> bool {
        self.region.is_some()
    }

    // --- What is known here ---------------------------------------------------

    /// What `n` may be at this point.
    pub fn value(&self, n: NodeId) -> Value {
        let n = self.graph.unchecked(n);
        let mut v = self.graph.value(n);
        for f in &self.facts {
            if f.of == n {
                v = self.world.classes().intersection(v, f.value);
            }
        }
        v
    }

    /// What `n` may be before the structure still open at the end of `region`:
    /// only what was known by then.
    fn value_at(&self, region: RegionId, n: NodeId) -> Value {
        let n = self.graph.unchecked(n);
        let mut v = self.graph.value(n);
        for f in &self.facts {
            if f.of == n && self.graph.is_within(region, f.region) {
                v = self.world.classes().intersection(v, f.value);
            }
        }
        v
    }

    /// From here on, in this region, `n` is in `v`.
    pub fn assume(&mut self, n: NodeId, v: Value) {
        self.facts.push(Fact {
            of: self.graph.unchecked(n),
            value: v,
            region: self.region.unwrap_or(NOWHERE),
        });
    }

    /// The statements of `inner` became those of `outer`, and what was learned
    /// in them since `m` with them.
    pub fn move_facts(&mut self, m: Mark, inner: RegionId, outer: RegionId) {
        for f in &mut self.facts[m.facts..] {
            if f.region == inner {
                f.region = outer;
            }
        }
    }

    /// The condition `n` came out `holds`.
    pub fn assume_condition(&mut self, n: NodeId, holds: bool) {
        self.assume(n, Value::of(if holds { kind::TRUE } else { kind::FALSE }));
        let input = |i: usize| self.graph.node(n).inputs[i];
        match self.graph.op(n) {
            Op::Not => self.assume_condition(input(0), !holds),
            Op::IsNull => {
                let x = input(0);
                let v = self.value(x);
                let null = kind::NULL;
                let v = if holds {
                    self.world.classes().intersection(v, Value::NULL)
                } else {
                    v.without(null)
                };
                self.assume(x, v);
            }
            Op::Is(t) => {
                let x = input(0);
                let d = self.world.declared(t);
                if holds {
                    self.assume(x, d.value);
                } else if d.precise {
                    // Only the kinds: the classes have no complement.
                    let v = self.value(x).without(d.value.kinds);
                    self.assume(x, v);
                }
            }
            // `a === b`: both are what the two may be.
            Op::Identical | Op::Same if holds => {
                let (a, b) = (input(0), input(1));
                let both = self
                    .world
                    .classes()
                    .intersection(self.value(a), self.value(b));
                // `-0.0` and `0`, `null` and `undefined` are identical too, but
                // the sets have both of each pair or the comparison is false.
                if both.may(kind::MINUS_ZERO | kind::UINT31) {
                    return;
                }
                self.assume(a, both);
                self.assume(b, both);
            }
            // `a && b` as a value: a phi of `b` and `false`.
            _ => {}
        }
    }

    pub fn mark(&self) -> Mark {
        Mark {
            log: self.log.len(),
            facts: self.facts.len(),
        }
    }

    /// Leaves a region: what it added is not seen any more.
    pub fn undo(&mut self, m: Mark) {
        self.facts.truncate(m.facts);
        while self.log.len() > m.log {
            let (key, old) = self.log.pop().expect("longer than the mark");
            match old {
                Some(x) => self.available.insert(key, x),
                None => self.available.remove(&key),
            };
        }
    }

    // --- Memory -----------------------------------------------------------------

    /// Something here may write `places`.
    pub fn clobber(&mut self, places: u8) {
        for (i, p) in [INDEX, INSTANCE, STATIC].into_iter().enumerate() {
            if places & p != 0 {
                self.writes[i] += 1;
            }
        }
        let world = self.world;
        self.memory.0.retain(|s| match s.place {
            Place::Field(f, _) => places & INSTANCE == 0 || world.is_final(f),
            Place::Static(f) => places & STATIC == 0 || world.is_final(f),
        });
    }

    /// The state after a structure, from the one at each of its exits.
    pub fn join_memory(&mut self, exits: &[Memory]) {
        self.memory = match exits {
            [] => Memory::default(),
            [first, others @ ..] => Memory(
                first
                    .0
                    .iter()
                    .filter(|s| {
                        others
                            .iter()
                            .all(|m| m.0.iter().any(|t| t.place == s.place && t.value == s.value))
                    })
                    .copied()
                    .collect(),
            ),
        };
    }

    /// Drops what speaks of nodes that a structure left behind.
    pub fn keep_visible(&mut self, region: RegionId) {
        let graph = &self.graph;
        self.memory.0.retain(|s| {
            graph.sees(region, s.value)
                && match s.place {
                    Place::Field(_, r) => graph.sees(region, r),
                    Place::Static(_) => true,
                }
        });
    }

    fn find(&self, place: Place) -> Option<NodeId> {
        let s = self.memory.0.iter().rev().find(|s| s.place == place)?;
        Some(s.value)
    }

    fn store(&mut self, place: Place, value: NodeId) {
        self.memory.0.push(Stored { place, value });
    }

    /// The reads of a place that a write to `place` may change. Two objects are
    /// taken for the same unless both were made here.
    fn overwrite(&mut self, place: Place) {
        let graph = &self.graph;
        let made = |n: NodeId| matches!(graph.op(n), Op::Call(c) if matches!(graph.calls[c.index()].callee, Callee::Constructor(_)));
        self.memory.0.retain(|s| match (s.place, place) {
            (Place::Field(f, a), Place::Field(g, b)) => f != g || a != b && made(a) && made(b),
            (Place::Static(f), Place::Static(g)) => f != g,
            _ => true,
        });
    }

    // --- Nodes --------------------------------------------------------------------

    /// What the node may write and read (`HInstruction.sideEffects`).
    pub fn effects(&self, op: Op, inputs: &[NodeId]) -> SideEffects {
        effects(&self.graph, self.world, op, inputs, &|n| self.value(n))
    }

    pub fn bool(&mut self, b: bool, ty: TypeId) -> NodeId {
        self.add(Op::Bool(b), &[], ty)
    }

    fn constant(&self, n: NodeId) -> Option<&ConstValue> {
        match self.graph.op(n) {
            Op::Constant(c) => {
                let source = &self.graph.sources[self.graph.node(n).source.index()];
                Some(&source.body.constant(c).value)
            }
            _ => None,
        }
    }

    /// The node that computes `op`: a new one, or one that already did.
    pub fn add(&mut self, op: Op, inputs: &[NodeId], ty: TypeId) -> NodeId {
        let inputs: Vec<NodeId> = inputs.to_vec();
        let n = match self.simplify(op, &inputs, ty) {
            Some(n) => n,
            None => self.add_raw(op, inputs, ty),
        };
        // A condition that a test around this point decided.
        if matches!(
            op,
            Op::Identical | Op::Same | Op::IsNull | Op::Not | Op::Is(_)
        ) && !matches!(self.graph.op(n), Op::Bool(_))
            && let Some(b) = self.decided(n)
        {
            return self.bool(b, ty);
        }
        n
    }

    /// The field `f` of `r`, whose static type here is `receiver`.
    ///
    /// `dart2js` gives the uses after a test the `HTypeKnown` of the test
    /// instead of the value (`SsaTypeConversionInserter`), pinned to its
    /// branch. Here the value stays the same node and what is known of it is
    /// beside the graph, so the read asks for its own.
    pub fn field_get(&mut self, f: VariableId, r: NodeId, receiver: TypeId, ty: TypeId) -> NodeId {
        // Nothing is read again.
        if let Some(v) = self.find(Place::Field(f, self.graph.unchecked(r))) {
            return v;
        }
        let needed = self.world.declared(receiver).value;
        let known = self.world.classes().is_in(self.graph.value(r), needed);
        let r = if known {
            r
        } else {
            self.add(Op::Known(receiver), &[r], receiver)
        };
        self.add(Op::FieldGet(f), &[r], ty)
    }

    /// The condition, when it is known here.
    pub fn decided(&self, n: NodeId) -> Option<bool> {
        let v = self.value(n);
        match (v.kinds, v.has_objects()) {
            (kind::TRUE, false) => Some(true),
            (kind::FALSE, false) => Some(false),
            _ => None,
        }
    }

    /// [`Self::add`] without the simplifications.
    pub fn add_raw(&mut self, op: Op, inputs: Vec<NodeId>, ty: TypeId) -> NodeId {
        // Loads and stores.
        let place = match op {
            Op::FieldGet(f) | Op::FieldSet(f) => {
                Some(Place::Field(f, self.graph.unchecked(inputs[0])))
            }
            Op::StaticGet(f) | Op::StaticSet(f) => Some(Place::Static(f)),
            _ => None,
        };
        let is_set = matches!(op, Op::FieldSet(_) | Op::StaticSet(_));
        if let Some(place) = place
            && !is_set
            && let Some(v) = self.find(place)
        {
            return v;
        }
        if let Some(place) = place
            && is_set
        {
            let value = *inputs.last().expect("a store has a value");
            // Storing what is already there.
            if self.find(place) == Some(value) {
                return value;
            }
            self.overwrite(place);
        }
        let effects = self.effects(op, &inputs);
        let numbered = !effects.has_side_effects()
            && !op.is_exit()
            && !op.is_structure()
            && place.is_none()
            && !matches!(
                op,
                Op::Phi { .. }
                    | Op::LoopParam { .. }
                    | Op::Caught(_)
                    | Op::CellNew(_)
                    | Op::CellGet(_)
                    | Op::CellSet(_)
                    | Op::Call(_)
                    | Op::Getter(_)
            );
        // What it reads, as a number that a write changes.
        let version = [INDEX, INSTANCE, STATIC]
            .into_iter()
            .enumerate()
            .filter(|&(_, p)| effects.depends_on(p))
            .map(|(i, _)| self.writes[i])
            .sum();
        let source = match op {
            Op::Constant(_) => self.source,
            _ => SourceId(0),
        };
        let key = (op, source, inputs);
        if numbered
            && let Some(&(n, v)) = self.available.get(&key)
            && v == version
        {
            return n;
        }
        let n = NodeId(self.graph.nodes.len() as u32);
        let here = self.region.unwrap_or(NOWHERE);
        let region = self.outside_loops(op, &key.2, effects, here);
        let value = self.value_of(op, &key.2, ty, region);
        self.graph.nodes.push(Node {
            op,
            inputs: key.2.clone(),
            region,
            ty,
            value,
            source: self.source,
            name: None,
        });
        if self.region.is_none() {
            // It never runs: what is after it does not see it, and it reads and
            // writes nothing that what is after it (a `finally`) would ask for.
            return n;
        }
        let nodes = &mut self.graph.regions[region.index()];
        // The loop is the last one until it is closed.
        let at = nodes.len() - usize::from(region != here);
        nodes.insert(at, n);
        for r in op.regions() {
            self.graph.owners[r.index()] = Some(n);
        }
        if numbered {
            let old = self.available.insert(key.clone(), (n, version));
            self.log.push((key, old));
        }
        if let Some(place) = place {
            let v = if is_set {
                *self
                    .graph
                    .node(n)
                    .inputs
                    .last()
                    .expect("a store has a value")
            } else {
                n
            };
            // Other places are not changed by a store to this one.
            self.store(place, v);
        } else if effects.has_side_effects() {
            self.clobber(effects.changes());
        }
        if op.is_exit() {
            self.region = None;
        }
        n
    }

    /// The region where the node may be computed once for all the iterations
    /// (`SsaGlobalValueNumberer.moveLoopInvariantCode`): it reads nothing that
    /// changes, cannot throw, and its inputs are made outside.
    ///
    /// It then runs also when the conditions around it do not hold. A read takes
    /// what it needs of its receiver from the value of that input alone, so the
    /// input carries the condition: a [`Op::Known`] goes out only up to where
    /// what is known by then is enough for it.
    fn outside_loops(
        &self,
        op: Op,
        inputs: &[NodeId],
        effects: SideEffects,
        mut region: RegionId,
    ) -> RegionId {
        let needed = match op {
            Op::Known(t) => Some(self.world.declared(t).value),
            Op::FieldGet(_) | Op::StaticGet(_) => None,
            _ => return region,
        };
        if region == NOWHERE
            || effects.has_side_effects()
            || effects.depends_on_something()
            || can_throw(&self.graph, op, inputs, &|n| self.graph.value(n))
        {
            return region;
        }
        let mut r = region;
        while let Some(owner) = self.graph.owners[r.index()] {
            r = self.graph.node(owner).region;
            if let Op::Loop(_) = self.graph.op(owner) {
                let holds = |v: Value| self.world.classes().is_in(self.value_at(r, inputs[0]), v);
                if !inputs.iter().all(|&i| self.graph.sees(r, i)) || !needed.is_none_or(holds) {
                    break;
                }
                region = r;
            }
        }
        region
    }

    /// What the result may be, from the operation alone, computed in `region`.
    fn value_of(&self, op: Op, inputs: &[NodeId], ty: TypeId, region: RegionId) -> Value {
        let declared = || self.world.declared(ty).value;
        match op {
            Op::Null => Value::NULL,
            // JavaScript throws anything, `null` too.
            Op::Caught(0) => self.world.classes().any(),
            Op::Bool(true) => Value::of(kind::TRUE),
            Op::Bool(false) => Value::of(kind::FALSE),
            Op::Identical | Op::Same | Op::IsNull | Op::Not | Op::Is(_) => Value::BOOL,
            Op::Concat(_) => Value::STRING,
            Op::NullCheck => self.value(inputs[0]).without(kind::NULL),
            Op::As(..) => self
                .world
                .classes()
                .intersection(self.value(inputs[0]), declared()),
            Op::Known(_) => {
                let v = self
                    .world
                    .classes()
                    .intersection(self.value_at(region, inputs[0]), declared());
                // The intersection of two sets may be larger than each.
                if self.world.classes().is_in(v, declared()) {
                    v
                } else {
                    declared()
                }
            }
            Op::Constant(_) => {
                // The kind of a number or string literal.
                let n = match op {
                    Op::Constant(c) => {
                        let s = &self.graph.sources[self.source.index()];
                        &s.body.constant(c).value
                    }
                    _ => unreachable!(),
                };
                match n {
                    ConstValue::Null => Value::NULL,
                    ConstValue::Bool(true) => Value::of(kind::TRUE),
                    ConstValue::Bool(false) => Value::of(kind::FALSE),
                    ConstValue::Int(i) => Value::of(crate::numbers::kind_of(*i as f64)),
                    ConstValue::Double(d) => Value::of(crate::numbers::kind_of(*d)),
                    ConstValue::String(_) => Value::STRING,
                    _ => declared(),
                }
            }
            Op::FieldGet(f) => match self.world.field(f) {
                Some(v) => self.world.classes().intersection(v, declared()),
                None => declared(),
            },
            op if op.is_exit() || op.is_structure() => Value::EMPTY,
            _ => declared(),
        }
    }

    /// The simplifier: a node that already has the value.
    fn simplify(&mut self, op: Op, inputs: &[NodeId], ty: TypeId) -> Option<NodeId> {
        let v = |i: usize| self.value(inputs[i]);
        let answer = |m: Maybe| match m {
            Maybe::True => Some(true),
            Maybe::False => Some(false),
            Maybe::Maybe => None,
        };
        // A pure condition that a test around this one decided.
        let known = match op {
            Op::Is(t) => {
                let (x, d) = (v(0), self.world.declared(t));
                if self.world.is_uninhabited(t) {
                    Some(false)
                } else if d.precise && self.world.classes().is_in(x, d.value) {
                    Some(true)
                } else if self.world.classes().disjoint(x, d.value) {
                    Some(false)
                } else {
                    None
                }
            }
            Op::IsNull => answer(v(0).is(kind::NULL)),
            Op::Not => self.decided(inputs[0]).map(|b| !b),
            Op::Identical | Op::Same => self.identical(inputs[0], inputs[1]),
            _ => None,
        };
        if let Some(b) = known {
            return Some(self.bool(b, ty));
        }
        match op {
            Op::Not if self.graph.op(inputs[0]) == Op::Not => {
                Some(self.graph.node(inputs[0]).inputs[0])
            }
            // The `==` of a string or a `bool` is identity, and so is the one of
            // two numbers: `===` tells `NaN` from itself as `==` does.
            Op::Equals(_)
                if v(0).only(kind::STRING | kind::BOOL)
                    || v(0).only(kind::NUM) && v(1).only(kind::NUM) =>
            {
                Some(self.add(Op::Identical, inputs, ty))
            }
            Op::NullCheck if !v(0).nullable() => Some(inputs[0]),
            // A cast that cannot fail.
            Op::As(t, _) => {
                let d = self.world.declared(t);
                (d.precise && self.world.classes().is_in(v(0), d.value)).then_some(inputs[0])
            }
            Op::Identical => {
                // Against the literal `null`.
                let null = |n: NodeId| self.value(n).only(kind::NULL);
                if null(inputs[1]) {
                    Some(self.add(Op::IsNull, &inputs[..1], ty))
                } else if null(inputs[0]) {
                    Some(self.add(Op::IsNull, &inputs[1..], ty))
                } else if !v(0).nullable() || !v(1).nullable() {
                    // A test around this one may have decided it.
                    let key = (Op::Identical, SourceId(0), inputs.to_vec());
                    match self.available.get(&key) {
                        Some(&(n, _)) => Some(n),
                        None => Some(self.add(Op::Same, inputs, ty)),
                    }
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// `identical(a, b)`, when it is decided here.
    fn identical(&self, a: NodeId, b: NodeId) -> Option<bool> {
        let (va, vb) = (self.value(a), self.value(b));
        // `NaN` is not identical to itself.
        if self.graph.unchecked(a) == self.graph.unchecked(b) && !va.may(kind::MAY_BE_NAN) {
            return Some(true);
        }
        if va.only(kind::NULL) && vb.only(kind::NULL) {
            return Some(true);
        }
        if let (Some(x), Some(y)) = (self.constant(a), self.constant(b)) {
            match (x, y) {
                (ConstValue::String(x), ConstValue::String(y)) => return Some(x == y),
                (ConstValue::Bool(x), ConstValue::Bool(y)) => return Some(x == y),
                (ConstValue::Int(x), ConstValue::Int(y)) => return Some(x == y),
                _ => {}
            }
        }
        // The kinds of numbers cut one value in two (`0 === -0`), so the sets are
        // compared with all the numbers for one.
        let wide = |v: Value| {
            if v.may(kind::NUM) {
                v.with(kind::NUM)
            } else {
                v
            }
        };
        self.world
            .classes()
            .disjoint(wide(va), wide(vb))
            .then_some(false)
    }
}

/// `HInstruction.sideEffects` of a node with these inputs.
pub fn effects(
    graph: &Graph,
    world: &dyn World,
    op: Op,
    inputs: &[NodeId],
    value: &dyn Fn(NodeId) -> Value,
) -> SideEffects {
    match op {
        Op::FieldGet(f) if world.is_final(f) => SideEffects::EMPTY,
        Op::StaticGet(f) if world.is_final(f) => SideEffects::EMPTY,
        Op::FieldGet(_) => SideEffects::reads(INSTANCE),
        Op::StaticGet(_) => SideEffects::reads(STATIC),
        Op::FieldSet(_) => SideEffects::writes(INSTANCE),
        Op::StaticSet(_) => SideEffects::writes(STATIC),
        Op::Call(c) => call_effects(world, &graph.calls[c.index()], inputs, value),
        Op::Getter(c) | Op::Setter(c) => world.effects(graph.calls[c.index()].callee),
        // The operator of a primitive writes nothing.
        Op::Equals(_) => {
            if value(inputs[0]).only(kind::PRIMITIVE | kind::NULL) {
                SideEffects::EMPTY
            } else {
                SideEffects::ALL
            }
        }
        // `toString` of an object.
        Op::Concat(_) => {
            if inputs
                .iter()
                .all(|&i| value(i).only(kind::PRIMITIVE | kind::NULL))
            {
                SideEffects::EMPTY
            } else {
                SideEffects::ALL
            }
        }
        // Calls, whatever the generator writes for them.
        Op::Iterate(_) | Op::MoveNext | Op::Current => SideEffects::ALL,
        // What runs inside is counted node by node.
        _ => SideEffects::EMPTY,
    }
}

fn call_effects(
    world: &dyn World,
    call: &Call,
    inputs: &[NodeId],
    value: &dyn Fn(NodeId) -> Value,
) -> SideEffects {
    // An arithmetic operator of numbers, whose operands are all of them.
    if let Callee::Instance(_) = call.callee
        && call.operator.is_some()
        && inputs.iter().all(|&i| value(i).only(kind::NUM))
    {
        return SideEffects::EMPTY;
    }
    world.effects(call.callee)
}

/// Whether the node may throw (`HInstruction.canThrow`): it is then kept, and in
/// its place, also when nobody uses its value.
pub fn can_throw(
    graph: &Graph,
    op: Op,
    inputs: &[NodeId],
    value: &dyn Fn(NodeId) -> Value,
) -> bool {
    match op {
        Op::FieldGet(_) | Op::FieldSet(_) => value(inputs[0]).nullable(),
        Op::Call(c) => {
            let call = &graph.calls[c.index()];
            let total = call.operator.is_some_and(|o| {
                use dartforge_frontend::ast::BinaryOp::*;
                // `~/` and `%` throw on zero, the shifts on a negative count.
                matches!(
                    o,
                    Add | Sub | Mul | Div | Lt | Gt | LtEq | GtEq | BitAnd | BitOr | BitXor
                )
            });
            !(total && inputs.iter().all(|&i| value(i).only(kind::NUM)))
        }
        Op::Getter(_) | Op::Setter(_) | Op::As(..) | Op::NullCheck => true,
        Op::Iterate(_) | Op::MoveNext | Op::Current => true,
        Op::Equals(_) | Op::Concat(_) => !inputs
            .iter()
            .all(|&i| value(i).only(kind::PRIMITIVE | kind::NULL)),
        op => op.is_exit() || op.is_structure(),
    }
}
