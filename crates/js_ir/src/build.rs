//! From the Kernel form of a body to the graph (`ssa/builder.dart`), writing the
//! small functions it calls in place.
//!
//! The order of the nodes is the order in which Kernel evaluates. After an exit
//! nothing is added to a region ([`Assembler::reached`]), so that the code after a
//! `return` or a `throw` leaves no trace. When one branch of an `if` does not
//! complete, what follows the `if` is built inside the other one: its values and
//! what the condition says of them need no join.

use crate::assemble::{Assembler, Memory, World};
use crate::effects::{INDEX, INSTANCE, STATIC};
use crate::graph::*;
use crate::inline::Inline;
use crate::kernel::{
    ArgsId, AsFlags, Body, Catch, ConstValue, Expr, ExprId, FuncId, Function, LabelId, Member,
    Owner, Stmt, StmtId, Try, VarFlags, VarId,
};
use crate::lower::Refusal;
use crate::value::{ConeKind, Value, kind};
use dartforge_elements::model::{ClassId, FunctionElementId, FunctionKind, Program, VariableId};
use dartforge_frontend::ast::{AsyncModifier, BinaryOp};
use dartforge_intern::{Interner, SymbolId};
use dartforge_types::table::{CoreTypes, TypeId};
use std::sync::Arc;

type Built<T> = Result<T, Refusal>;

fn refuse<T>(reason: &'static str) -> Built<T> {
    Err(Refusal(reason))
}

/// What the builder asks of the program and of the emitter.
pub trait Host: World {
    /// Every value of the static type `receiver` but `null` has the field, as a
    /// property of the object: no accessor overrides or implements it. `this`:
    /// the values are only those that extend this class, the one of the function.
    fn is_plain(&self, v: VariableId, receiver: TypeId, this: Option<ClassId>) -> bool;
    /// What the members of `t` are looked up in: `B`, of a type variable `X`
    /// promoted to `X & B`.
    fn promoted(&self, t: TypeId) -> TypeId;
    /// The type of an object of a class, never `null`.
    fn is_object(&self, t: TypeId) -> bool;
    /// `this` in a member of `c` is always of a class that extends it.
    fn extends_only(&self, c: ClassId) -> bool;
    /// Writing the field checks the value: the type of the field in the object
    /// may be narrower than in the static type of the receiver.
    fn checks_write(&self, v: VariableId) -> bool;
    /// Reading the static may run its initializer.
    fn is_lazy(&self, v: VariableId) -> bool;
    /// The body of a function that may be written where it is called.
    fn inline(&self, f: FunctionElementId) -> Option<Inline>;
    /// The only member that `f` called on a value of type `receiver` can run.
    fn single_target(&self, f: FunctionElementId, receiver: TypeId) -> Option<FunctionElementId>;
    /// `dart:core`'s `identical`.
    fn is_identical(&self, f: FunctionElementId) -> bool;
    /// `num.isNaN`.
    fn is_nan(&self, f: FunctionElementId) -> bool;
    /// A static function that only returns its argument, unchecked.
    fn is_identity(&self, f: FunctionElementId) -> bool;
    /// `f` starts with `if (identical(p, q)) return b;`: the positions of the two
    /// parameters, and `b`.
    fn identity_guard(&self, f: FunctionElementId) -> Option<(usize, usize, bool)>;
    /// Implicit casts and conditions are not checked (`--omit-implicit-checks`).
    fn trusts_casts(&self) -> bool;
    /// `dart2js:as:trust`.
    fn trusts_explicit_casts(&self) -> bool;
    /// A value that becomes a `t` without a check still has to get its class.
    fn adopts(&self, t: TypeId) -> bool;
}

pub struct Context<'a> {
    pub program: &'a Program,
    pub interner: &'a Interner,
    pub core: &'a CoreTypes,
    pub host: &'a dyn Host,
    pub world: &'a dyn World,
}

/// The graph of a whole body.
pub fn build(cx: &Context<'_>, body: Arc<Body>) -> Built<Graph> {
    let Owner::Function(f) = body.owner else {
        return refuse("ssa: not a function");
    };
    if !body.initializers.is_empty() || body.functions.len() > 1 {
        return refuse("ssa: closure or constructor");
    }
    let mut b = Builder {
        cx,
        a: Assembler::new(cx.world),
        frame: Frame::new(body.clone()),
        stack: vec![f],
        loops: 0,
        thrown: false,
        tries: 0,
        catching: Vec::new(),
    };
    b.a.graph.sources.push(Source {
        unit: body.unit,
        body: body.clone(),
    });
    let function = *body.function(FuncId(0));
    if function.modifier != AsyncModifier::None {
        return refuse("ssa: asynchronous");
    }
    if body.this_class.is_some() {
        let i = body.exprs.iter().position(|e| matches!(e, Expr::This));
        let ty = i.map_or(cx.core.dynamic_, |i| body.types[i]);
        let this = b.a.add_raw(Op::This, Vec::new(), ty);
        if let Some(c) = body.this_class
            && i.is_some()
            && cx.host.extends_only(c)
        {
            let classes = cx.world.classes();
            let own = classes.objects(c, ConeKind::Subclass);
            let node = &mut b.a.graph.nodes[this.index()];
            node.value = classes.intersection(own, node.value);
        }
        b.frame.this = Some(this);
    }
    let positional = body.list(function.positional).iter();
    for &v in positional.chain(body.list(function.named)) {
        let ty = body.var(v).ty;
        let n = b.a.add_raw(Op::Param(v), Vec::new(), ty);
        b.declare(v, n)?;
    }
    b.stmt(function.body.ok_or(Refusal("ssa: no body"))?)?;
    if b.a.reached() {
        b.a.add_raw(Op::Return, Vec::new(), cx.core.void_);
    }
    Ok(b.a.graph)
}

/// What [`build`] would refuse, asked of the whole body in one pass: a function
/// that stays with the direct emitter does not pay for a graph.
pub fn covers(body: &Body) -> Built<()> {
    if !body.initializers.is_empty() || body.functions.len() > 1 {
        return refuse("ssa: closure or constructor");
    }
    if !body.switches.is_empty() {
        return refuse("ssa: switch");
    }
    for s in &body.stmts {
        match s {
            Stmt::Assert { .. } => return refuse("ssa: assert"),
            Stmt::Yield { .. } => return refuse("ssa: yield"),
            _ => {}
        }
    }
    body.exprs.iter().try_for_each(|e| supported(*e))
}

/// The expressions that have no node yet.
fn supported(e: Expr) -> Built<()> {
    match e {
        Expr::LocalFunctionInvocation { .. } | Expr::Function(_) => refuse("ssa: closure"),
        Expr::DynamicGet { .. } | Expr::DynamicSet { .. } | Expr::DynamicInvocation { .. } => {
            refuse("ssa: dynamic access")
        }
        Expr::SuperGet { .. }
        | Expr::SuperSet { .. }
        | Expr::SuperTearOff { .. }
        | Expr::SuperInvocation { .. } => refuse("ssa: super"),
        Expr::InstanceTearOff { .. }
        | Expr::StaticTearOff { .. }
        | Expr::FunctionTearOff { .. }
        | Expr::ConstructorTearOff { .. }
        | Expr::Instantiation { .. } => refuse("ssa: tear-off"),
        Expr::InstanceGetterInvocation { .. } => refuse("ssa: call of a getter"),
        Expr::ListLiteral { .. }
        | Expr::SetLiteral { .. }
        | Expr::MapLiteral { .. }
        | Expr::RecordLiteral { .. }
        | Expr::RecordIndexGet { .. }
        | Expr::RecordNameGet { .. }
        | Expr::TypeLiteral(_) => refuse("ssa: literal"),
        Expr::Await(_) | Expr::LoadLibrary(_) | Expr::CheckLibraryIsLoaded(_) => {
            refuse("ssa: asynchronous")
        }
        _ => Ok(()),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Slot {
    /// Not declared here.
    None,
    Value(NodeId),
    /// Assigned, and used in a `try`: a variable also in JavaScript.
    Cell(CellId),
}

/// The body being built: the function, or one written in place.
struct Frame {
    body: Arc<Body>,
    vars: Vec<Slot>,
    this: Option<NodeId>,
    /// The static type of what is `this` in an inner frame.
    this_ty: Option<TypeId>,
    /// What `break`, or `return` in an inner frame, leaves.
    joins: Vec<Join>,
    /// `return` leaves the first join.
    inner: bool,
}

impl Frame {
    fn new(body: Arc<Body>) -> Frame {
        Frame {
            vars: vec![Slot::None; body.vars.len()],
            body,
            this: None,
            this_ty: None,
            joins: Vec::new(),
            inner: false,
        }
    }
}

/// A structure whose exits are being collected.
struct Join {
    of: NodeId,
    /// The region the structure is in.
    region: RegionId,
    /// The variables and the memory when it was entered.
    vars: Vec<Slot>,
    exits: Vec<Exit>,
    label: Option<LabelId>,
    /// How many `try` it is in.
    tries: u32,
}

/// What a value goes to after a structure.
enum Place {
    /// One of the values of the structure.
    Value(usize),
    Variable(usize),
}

struct Exit {
    node: NodeId,
    vars: Vec<Slot>,
    memory: Memory,
}

const EVERYTHING: u8 = INDEX | INSTANCE | STATIC;

struct Builder<'c, 'a> {
    cx: &'c Context<'a>,
    a: Assembler<'c>,
    frame: Frame,
    /// The functions being written, outermost first.
    stack: Vec<FunctionElementId>,
    loops: u32,
    /// Inside the value of a `throw`.
    thrown: bool,
    tries: u32,
    /// The `try` of each `catch` around here.
    catching: Vec<NodeId>,
}

/// The nodes that a body written in place may have, and those for each of its
/// parameters (`InlineWeeder`).
const OUTSIDE_LOOP: (usize, usize) = (15, 3);
const INSIDE_LOOP: (usize, usize) = (34, 4);
const MAX_DEPTH: usize = 10;

impl Builder<'_, '_> {
    fn declare(&mut self, v: VarId, n: NodeId) -> Built<()> {
        let var = self.frame.body.var(v);
        if var.flags.has(VarFlags::LATE) {
            return refuse("ssa: late local");
        }
        if var.flags.has(VarFlags::ASSIGNED) {
            if var.flags.has(VarFlags::CAPTURED) {
                return refuse("ssa: variable of a closure");
            }
            if var.flags.has(VarFlags::IN_TRY) {
                let cell = CellId(self.a.graph.cells.len() as u32);
                let source = self.a.source;
                self.a.graph.cells.push(Cell { source, var: v });
                self.a
                    .add_raw(Op::CellNew(cell), vec![n], self.cx.core.void_);
                self.frame.vars[v.index()] = Slot::Cell(cell);
                return Ok(());
            }
        }
        self.name(n, var.name);
        self.frame.vars[v.index()] = Slot::Value(n);
        Ok(())
    }

    fn name(&mut self, n: NodeId, name: Option<SymbolId>) {
        let node = &mut self.a.graph.nodes[n.index()];
        node.name = node.name.or(name);
    }

    fn read(&mut self, v: VarId) -> Built<NodeId> {
        match self.frame.vars[v.index()] {
            Slot::Value(n) => Ok(n),
            Slot::Cell(c) => {
                let ty = self.frame.body.var(v).ty;
                Ok(self.a.add_raw(Op::CellGet(c), Vec::new(), ty))
            }
            Slot::None => refuse("ssa: variable not declared"),
        }
    }

    fn null(&mut self) -> NodeId {
        self.a.add(Op::Null, &[], self.cx.core.null)
    }

    fn call(
        &mut self,
        callee: Callee,
        types: &[TypeId],
        named: Vec<SymbolId>,
        input_types: Vec<TypeId>,
    ) -> CallId {
        self.a.graph.calls.push(Call {
            callee,
            types: types.to_vec(),
            named,
            input_types,
            operator: self.operator(callee),
        });
        CallId(self.a.graph.calls.len() as u32 - 1)
    }

    fn operator(&self, callee: Callee) -> Option<BinaryOp> {
        let Callee::Instance(f) = callee else {
            return None;
        };
        let f = self.cx.program.function(f);
        if f.kind != FunctionKind::Operator {
            return None;
        }
        Some(match self.cx.interner.resolve(f.name) {
            "+" => BinaryOp::Add,
            "-" => BinaryOp::Sub,
            "*" => BinaryOp::Mul,
            "/" => BinaryOp::Div,
            "~/" => BinaryOp::TruncDiv,
            "%" => BinaryOp::Rem,
            "<<" => BinaryOp::Shl,
            ">>" => BinaryOp::Shr,
            ">>>" => BinaryOp::UShr,
            "&" => BinaryOp::BitAnd,
            "|" => BinaryOp::BitOr,
            "^" => BinaryOp::BitXor,
            "<" => BinaryOp::Lt,
            ">" => BinaryOp::Gt,
            "<=" => BinaryOp::LtEq,
            ">=" => BinaryOp::GtEq,
            _ => return None,
        })
    }

    // --- Structures -----------------------------------------------------------

    /// Opens a structure: `op` gets its regions from the caller.
    fn open(&mut self, op: Op, inputs: Vec<NodeId>) -> usize {
        let region = self.a.region.unwrap_or(NOWHERE);
        let of = self.a.add_raw(op, inputs, self.cx.core.void_);
        self.frame.joins.push(Join {
            of,
            region,
            vars: self.frame.vars.clone(),
            exits: Vec::new(),
            label: None,
            tries: self.tries,
        });
        self.frame.joins.len() - 1
    }

    /// Leaves the structure `join` with `values`; nothing when not reached.
    fn leave(&mut self, join: usize, values: Vec<NodeId>) {
        if !self.a.reached() {
            return;
        }
        let of = self.frame.joins[join].of;
        if self.tries > self.frame.joins[join].tries {
            // A `finally` runs on the way.
            self.a.clobber(EVERYTHING);
        }
        let memory = self.a.memory.clone();
        let node = self.a.add_raw(Op::Break(of), values, self.cx.core.void_);
        let vars = self.frame.vars.clone();
        self.frame.joins[join]
            .exits
            .push(Exit { node, vars, memory });
    }

    /// Continues after the last structure: its values and those of the variables
    /// that changed inside it are phis.
    fn close(&mut self, types: &[TypeId]) -> Vec<NodeId> {
        let join = self.frame.joins.pop().expect("a structure is open");
        self.frame.vars = join.vars;
        if join.exits.is_empty() {
            self.a.region = None;
            // Never used: nothing follows.
            return types.iter().map(|_| join.of).collect();
        }
        self.a.region = Some(join.region);
        let memories: Vec<Memory> = join.exits.iter().map(|e| e.memory.clone()).collect();
        self.a.join_memory(&memories);
        let mut out = Vec::new();
        let mut count = 0;
        // Literals that every exit gives: made again after the phis, which are
        // right after the structure.
        let mut literals = Vec::new();
        for (at, &ty) in types.iter().enumerate() {
            // The values before `count` have a phi each.
            let values: Vec<NodeId> = (join.exits.iter())
                .map(|e| self.a.graph.node(e.node).inputs[count as usize])
                .collect();
            if let Some(n) = self.same(join.region, &values) {
                for e in &join.exits {
                    let inputs = &mut self.a.graph.nodes[e.node.index()].inputs;
                    inputs.remove(count as usize);
                }
                out.push(n);
                if !self.a.graph.sees(join.region, n) {
                    literals.push((Place::Value(at), n));
                }
                continue;
            }
            out.push(self.phi(join.of, count, ty, &values));
            count += 1;
        }
        for v in 0..self.frame.vars.len() {
            let before = self.frame.vars[v];
            if before == Slot::None || join.exits.iter().all(|e| e.vars[v] == before) {
                continue;
            }
            let values: Vec<NodeId> = (join.exits.iter())
                .map(|e| match e.vars[v] {
                    Slot::Value(n) => n,
                    _ => unreachable!("declared before the structure"),
                })
                .collect();
            if let Some(n) = self.same(join.region, &values) {
                self.frame.vars[v] = Slot::Value(n);
                if !self.a.graph.sees(join.region, n) {
                    literals.push((Place::Variable(v), n));
                }
                continue;
            }
            for (e, &n) in join.exits.iter().zip(&values) {
                self.a.graph.nodes[e.node.index()].inputs.push(n);
            }
            let ty = self.frame.body.vars[v].ty;
            let n = self.phi(join.of, count, ty, &values);
            count += 1;
            self.name(n, self.frame.body.vars[v].name);
            self.frame.vars[v] = Slot::Value(n);
        }
        for (place, n) in literals {
            let (op, ty) = (self.a.graph.op(n), self.a.graph.node(n).ty);
            let n = self.a.add(op, &[], ty);
            match place {
                Place::Value(at) => out[at] = n,
                Place::Variable(v) => self.frame.vars[v] = Slot::Value(n),
            }
        }
        self.a.keep_visible(join.region);
        // An `if` whose branches do nothing.
        let graph = &mut self.a.graph;
        if let Op::If { then, otherwise } = graph.op(join.of)
            && graph.regions[join.region.index()].last() == Some(&join.of)
            && [then, otherwise]
                .iter()
                .all(|&r| matches!(graph.region(r), [n] if graph.op(*n) == Op::Break(join.of)))
        {
            graph.regions[join.region.index()].pop();
        }
        out
    }

    /// The one value that all of them are, seen from `region` or a literal.
    fn same(&self, region: RegionId, values: &[NodeId]) -> Option<NodeId> {
        let first = values[0];
        if values.iter().all(|&n| n == first) && self.a.graph.sees(region, first) {
            return Some(first);
        }
        let op = self.a.graph.op(first);
        (matches!(op, Op::Bool(_) | Op::Null) && values.iter().all(|&n| self.a.graph.op(n) == op))
            .then_some(first)
    }

    fn phi(&mut self, of: NodeId, index: u32, ty: TypeId, values: &[NodeId]) -> NodeId {
        let n = self.a.add_raw(Op::Phi { of, index }, Vec::new(), ty);
        let classes = self.a.world.classes();
        let v = (values.iter()).fold(Value::EMPTY, |v, &x| {
            classes.union(v, self.a.graph.value(self.a.graph.unchecked(x)))
        });
        self.a.graph.nodes[n.index()].value = v;
        n
    }

    /// `if (c)`, already open: runs `f` in a new region where `c` is `holds`.
    fn branch<T>(
        &mut self,
        region: RegionId,
        c: NodeId,
        holds: bool,
        f: impl FnOnce(&mut Self) -> Built<T>,
    ) -> Built<T> {
        let (vars, memory) = (self.frame.vars.clone(), self.a.memory.clone());
        let mark = self.a.mark();
        self.a.region = Some(region);
        self.a.assume_condition(c, holds);
        let r = f(self);
        self.a.undo(mark);
        self.frame.vars = vars;
        self.a.memory = memory;
        r
    }

    fn open_if(&mut self, c: NodeId) -> (usize, RegionId, RegionId) {
        let (then, otherwise) = (self.a.graph.add_region(), self.a.graph.add_region());
        let join = self.open(Op::If { then, otherwise }, vec![c]);
        (join, then, otherwise)
    }

    /// `c ? then : otherwise`, both of type `ty`.
    fn choose(
        &mut self,
        c: NodeId,
        ty: TypeId,
        then: impl FnOnce(&mut Self) -> Built<NodeId>,
        otherwise: impl FnOnce(&mut Self) -> Built<NodeId>,
    ) -> Built<NodeId> {
        if !self.a.reached() {
            return Ok(c);
        }
        match self.a.decided(c) {
            Some(true) => return then(self),
            Some(false) => return otherwise(self),
            None => {}
        }
        let (join, r1, r2) = self.open_if(c);
        self.branch(r1, c, true, |b| {
            let v = then(b)?;
            b.leave(join, vec![v]);
            Ok(())
        })?;
        self.branch(r2, c, false, |b| {
            let v = otherwise(b)?;
            b.leave(join, vec![v]);
            Ok(())
        })?;
        Ok(self.close(&[ty])[0])
    }

    // --- Statements -----------------------------------------------------------

    fn stmt(&mut self, s: StmtId) -> Built<()> {
        self.stmts(&[s])
    }

    fn stmts(&mut self, list: &[StmtId]) -> Built<()> {
        let body = self.frame.body.clone();
        for (i, &s) in list.iter().enumerate() {
            if !self.a.reached() {
                return Ok(());
            }
            match body.stmt(s) {
                Stmt::Empty => {}
                Stmt::Expression(e) => {
                    self.expr(e)?;
                }
                Stmt::Block(l) => self.stmts(body.list(l))?,
                Stmt::Variable { var, value } => {
                    let n = match value {
                        Some(e) => self.expr(e)?,
                        None => self.null(),
                    };
                    self.declare(var, n)?;
                }
                Stmt::Return(e) => {
                    let v = e.map(|e| self.expr(e)).transpose()?;
                    if !self.a.reached() {
                        return Ok(());
                    }
                    if self.frame.inner {
                        let v = match v {
                            Some(v) => v,
                            None => self.null(),
                        };
                        self.leave(0, vec![v]);
                    } else {
                        let v = v.into_iter().collect();
                        self.a.add_raw(Op::Return, v, self.cx.core.void_);
                    }
                }
                Stmt::If {
                    condition,
                    then,
                    otherwise,
                } => {
                    let c = self.condition(condition)?;
                    if !self.a.reached() {
                        return Ok(());
                    }
                    match self.a.decided(c) {
                        Some(true) => self.stmts(&[then])?,
                        Some(false) => {
                            if let Some(s) = otherwise {
                                self.stmts(&[s])?;
                            }
                        }
                        None => {
                            self.a_choice(c, then, otherwise, &list[i + 1..])?;
                            return Ok(());
                        }
                    }
                }
                Stmt::Assert { .. } => return refuse("ssa: assert"),
                Stmt::Labeled { label, body } => {
                    let region = self.a.graph.add_region();
                    let join = self.open(Op::Block(region), Vec::new());
                    self.frame.joins[join].label = Some(label);
                    self.inside(region, |b| {
                        b.stmts(&[body])?;
                        b.leave(join, Vec::new());
                        Ok(())
                    })?;
                    self.close(&[]);
                }
                Stmt::Break(label) => {
                    let join = (self.frame.joins.iter())
                        .rposition(|j| j.label == Some(label))
                        .ok_or(Refusal("ssa: label"))?;
                    self.leave(join, Vec::new());
                }
                Stmt::While { condition, body } => {
                    self.a_loop(s, Some(condition), body, &[], false)?;
                }
                Stmt::DoWhile { body, condition } => {
                    self.a_loop(s, Some(condition), body, &[], true)?;
                }
                Stmt::For {
                    vars,
                    condition,
                    updates,
                    body: inner,
                } => {
                    self.stmts(body.list(vars))?;
                    if self.a.reached() {
                        self.a_loop(s, condition, inner, body.list(updates), false)?;
                    }
                }
                Stmt::ForIn {
                    var,
                    iterable,
                    body,
                    is_async: false,
                } => self.for_in(s, var, iterable, body)?,
                Stmt::ForIn { .. } => return refuse("ssa: await for"),
                Stmt::Switch(_) | Stmt::ContinueSwitch { .. } => return refuse("ssa: switch"),
                Stmt::Try(t) => self.a_try(body.tries[t.index()])?,
                Stmt::Yield { .. } => return refuse("ssa: yield"),
                Stmt::Function { .. } => return refuse("ssa: closure"),
            }
        }
        Ok(())
    }

    /// An `if` and the statements after it.
    fn a_choice(
        &mut self,
        c: NodeId,
        then: StmtId,
        otherwise: Option<StmtId>,
        rest: &[StmtId],
    ) -> Built<()> {
        let body = self.frame.body.clone();
        let ends = |s: StmtId| !completes(&body, s);
        // The one branch that goes on takes the rest with it.
        let absorb_else = ends(then);
        let absorb_then = !absorb_else && otherwise.is_some_and(ends);
        let (join, r1, r2) = self.open_if(c);
        self.branch(r1, c, true, |b| {
            b.stmts(&[then])?;
            if absorb_then {
                b.stmts(rest)?;
            }
            b.leave(join, Vec::new());
            Ok(())
        })?;
        self.branch(r2, c, false, |b| {
            if let Some(s) = otherwise {
                b.stmts(&[s])?;
            }
            if absorb_else {
                b.stmts(rest)?;
            }
            b.leave(join, Vec::new());
            Ok(())
        })?;
        self.close(&[]);
        if !(absorb_then || absorb_else) {
            self.stmts(rest)?;
        }
        Ok(())
    }

    /// Runs `f` in `region`, of a structure already open.
    fn inside<T>(&mut self, region: RegionId, f: impl FnOnce(&mut Self) -> Built<T>) -> Built<T> {
        let mark = self.a.mark();
        self.a.region = Some(region);
        let r = f(self);
        self.a.undo(mark);
        r
    }

    /// The variables declared so far that `s` assigns.
    fn assigned(&self, s: StmtId) -> Vec<VarId> {
        let body = &self.frame.body;
        let mut out = Vec::new();
        let mut stmts = vec![s];
        let mut exprs = Vec::new();
        loop {
            if let Some(e) = exprs.pop() {
                match body.expr(e) {
                    Expr::VariableSet { var, .. } => out.push(var),
                    Expr::Block { stmts: l, .. } => stmts.extend(body.list(l)),
                    _ => {}
                }
                body.for_each_child(e, &mut |x| exprs.push(x));
            } else if let Some(s) = stmts.pop() {
                body.for_each_in(s, &mut |e| exprs.push(e), &mut |s| stmts.push(s));
            } else {
                break;
            }
        }
        out.retain(|v| matches!(self.frame.vars[v.index()], Slot::Value(_)));
        out.sort_unstable_by_key(|v| v.index());
        out.dedup();
        out
    }

    /// A loop, whose statement is `s`: each variable it assigns is a parameter of
    /// the iteration.
    fn a_loop(
        &mut self,
        s: StmtId,
        condition: Option<ExprId>,
        body: StmtId,
        updates: &[ExprId],
        body_first: bool,
    ) -> Built<()> {
        // `InlineWeederBodyClosure`: the code of a loop is better on its own.
        if self.frame.inner {
            return refuse("ssa: loop written in place");
        }
        self.repeat(s, |b, join, again| {
            let rest = |b: &mut Self| {
                b.stmts(&[body])?;
                for &e in updates {
                    if b.a.reached() {
                        b.expr(e)?;
                    }
                }
                Ok(())
            };
            let leave = |b: &mut Self| {
                b.leave(join, Vec::new());
                Ok(())
            };
            if body_first {
                rest(b)?;
                if !b.a.reached() {
                    return Ok(());
                }
                b.test(condition, again, leave)
            } else {
                let next = |b: &mut Self| {
                    rest(b)?;
                    again(b)
                };
                b.test(condition, next, leave)
            }
        })
    }

    /// `for (var in iterable)`, as the language defines it: `moveNext()` and
    /// `current` of the iterator. The generator writes it without one when what
    /// is walked is a JavaScript array.
    fn for_in(&mut self, s: StmtId, var: VarId, iterable: ExprId, body: StmtId) -> Built<()> {
        if self.frame.inner {
            return refuse("ssa: loop written in place");
        }
        let of = self.static_ty(iterable);
        let x = self.expr(iterable)?;
        if !self.a.reached() {
            return Ok(());
        }
        let (object, bool_) = (self.cx.core.object, self.cx.core.bool_);
        let walk = self.a.add_raw(Op::Iterate(of), vec![x], object);
        self.repeat(s, |b, join, again| {
            let more = b.a.add_raw(Op::MoveNext, vec![walk], bool_);
            let (_, r1, r2) = b.open_if(more);
            b.branch(r1, more, true, |b| {
                let ty = b.frame.body.var(var).ty;
                let x = b.a.add_raw(Op::Current, vec![walk], ty);
                b.declare(var, x)?;
                b.stmts(&[body])?;
                again(b)
            })?;
            b.branch(r2, more, false, |b| {
                b.leave(join, Vec::new());
                Ok(())
            })?;
            // Every exit goes further out.
            b.close(&[]);
            Ok(())
        })
    }

    /// The loop `s`: `f` writes an iteration, given the join of the loop and what
    /// goes on to the next one.
    fn repeat(
        &mut self,
        s: StmtId,
        f: impl FnOnce(&mut Self, usize, &dyn Fn(&mut Self) -> Built<()>) -> Built<()>,
    ) -> Built<()> {
        let vars = self.assigned(s);
        let before = (vars.iter())
            .map(|&v| self.read(v))
            .collect::<Built<Vec<_>>>()?;
        let region = self.a.graph.add_region();
        let join = self.open(Op::Loop(region), before);
        // What the iterations before this one wrote.
        self.a.clobber(EVERYTHING);
        self.loops += 1;
        let of = self.frame.joins[join].of;
        let r = self.inside(region, |b| {
            for (i, &v) in vars.iter().enumerate() {
                let var = *b.frame.body.var(v);
                let index = i as u32;
                let n = b.a.add_raw(Op::LoopParam { of, index }, Vec::new(), var.ty);
                b.name(n, var.name);
                b.frame.vars[v.index()] = Slot::Value(n);
            }
            let again = |b: &mut Self| {
                if !b.a.reached() {
                    return Ok(());
                }
                let next = vars.iter().map(|&v| b.read(v)).collect::<Built<_>>()?;
                let void_ = b.cx.core.void_;
                b.a.add_raw(Op::Continue(of), next, void_);
                Ok(())
            };
            f(b, join, &again)
        });
        self.loops -= 1;
        r?;
        self.close(&[]);
        Ok(())
    }

    /// Both ways of a condition that nothing follows.
    fn test(
        &mut self,
        condition: Option<ExprId>,
        holds: impl FnOnce(&mut Self) -> Built<()>,
        fails: impl FnOnce(&mut Self) -> Built<()>,
    ) -> Built<()> {
        let c = match condition {
            Some(e) => self.condition(e)?,
            None => return holds(self),
        };
        if !self.a.reached() {
            return Ok(());
        }
        match self.a.decided(c) {
            Some(true) => return holds(self),
            Some(false) => return fails(self),
            None => {}
        }
        let (_, r1, r2) = self.open_if(c);
        self.branch(r1, c, true, holds)?;
        self.branch(r2, c, false, fails)?;
        // Every exit goes further out.
        self.close(&[]);
        Ok(())
    }

    /// What the variables are does not depend on where the body stopped: the ones
    /// assigned in a `try` are cells (`declare`). Of the memory nothing is known
    /// where the body may have stopped, nor after the structure.
    fn a_try(&mut self, t: Try) -> Built<()> {
        if self.frame.inner {
            return refuse("ssa: try written in place");
        }
        let source = self.frame.body.clone();
        let clauses = source.list(t.catches);
        if clauses.is_empty() && t.finally.is_none() {
            return self.stmts(&[t.body]);
        }
        let body = self.a.graph.add_region();
        let catch = (!clauses.is_empty()).then(|| self.a.graph.add_region());
        let finally = t.finally.map(|s| (self.a.graph.add_region(), s));
        let join = self.open(
            Op::Try {
                body,
                catch,
                finally: finally.map(|(r, _)| r),
            },
            Vec::new(),
        );
        let of = self.frame.joins[join].of;
        self.tries += 1;
        let r = self.inside(body, |b| {
            b.stmts(&[t.body])?;
            b.leave(join, Vec::new());
            Ok(())
        });
        self.tries -= 1;
        r?;
        if let Some(catch) = catch {
            self.stopped(join);
            self.tries += 1;
            self.catching.push(of);
            let r = self.inside(catch, |b| {
                let object = b.cx.core.object;
                let e = b.a.add_raw(Op::Caught(0), Vec::new(), object);
                let trace = (clauses.iter().any(|c| c.stack_trace.is_some()))
                    .then(|| b.a.add_raw(Op::Caught(1), Vec::new(), object));
                b.clauses(clauses, e, trace)?;
                b.leave(join, Vec::new());
                Ok(())
            });
            self.catching.pop();
            self.tries -= 1;
            r?;
        }
        if let Some((region, last)) = finally {
            self.stopped(join);
            let completes = self.inside(region, |b| {
                b.stmts(&[last])?;
                let completes = b.a.reached();
                if completes {
                    let void_ = b.cx.core.void_;
                    b.a.add_raw(Op::EndFinally, Vec::new(), void_);
                }
                Ok(completes)
            })?;
            if !completes {
                self.frame.joins[join].exits.clear();
            }
        }
        self.close(&[]);
        self.a.clobber(EVERYTHING);
        Ok(())
    }

    /// What is known where a part of the `try` `join` may have stopped.
    fn stopped(&mut self, join: usize) {
        // The body may have stopped anywhere.
        self.a.clobber(EVERYTHING);
        self.frame.vars = self.frame.joins[join].vars.clone();
        let region = self.frame.joins[join].region;
        self.a.keep_visible(region);
    }

    /// The first of the clauses whose type the exception has, or throws it again.
    fn clauses(&mut self, clauses: &[Catch], e: NodeId, trace: Option<NodeId>) -> Built<()> {
        let Some((c, rest)) = clauses.split_first() else {
            let of = *self.catching.last().expect("in a `catch`");
            self.a
                .add_raw(Op::Rethrow(of), Vec::new(), self.cx.core.never);
            return Ok(());
        };
        let clause = |b: &mut Self| {
            if let Some(v) = c.exception {
                b.declare(v, e)?;
            }
            if let Some(v) = c.stack_trace {
                b.declare(v, trace.expect("a clause has it"))?;
            }
            b.stmts(&[c.body])
        };
        if c.guard == self.cx.core.dynamic_ {
            return clause(self);
        }
        let test = self.a.add(Op::Is(c.guard), &[e], self.cx.core.bool_);
        match self.a.decided(test) {
            Some(true) => return clause(self),
            Some(false) => return self.clauses(rest, e, trace),
            None => {}
        }
        let (join, r1, r2) = self.open_if(test);
        self.branch(r1, test, true, |b| {
            clause(b)?;
            b.leave(join, Vec::new());
            Ok(())
        })?;
        self.branch(r2, test, false, |b| {
            b.clauses(rest, e, trace)?;
            b.leave(join, Vec::new());
            Ok(())
        })?;
        self.close(&[]);
        Ok(())
    }

    // --- Expressions ----------------------------------------------------------

    fn condition(&mut self, e: ExprId) -> Built<NodeId> {
        self.expr(e)
    }

    /// The value of `e`. The static type where it is read may say more than the
    /// one it was made with (a promotion).
    fn expr(&mut self, e: ExprId) -> Built<NodeId> {
        let body = self.frame.body.clone();
        let ty = body.ty(e);
        let bool_ = self.cx.core.bool_;
        Ok(match body.expr(e) {
            Expr::This => self.frame.this.ok_or(Refusal("ssa: no this"))?,
            Expr::Constant(c) => match body.constant(c).value {
                ConstValue::Null => self.null(),
                ConstValue::Bool(b) => self.a.bool(b, bool_),
                _ => self.a.add(Op::Constant(c), &[], ty),
            },
            Expr::VariableGet(v) => {
                let n = self.read(v)?;
                if body.var(v).ty != ty {
                    let promoted = self.a.world.declared(ty).value;
                    self.a.assume(n, promoted);
                }
                n
            }
            Expr::VariableSet { var, value } => {
                let n = self.expr(value)?;
                if let Slot::Cell(c) = self.frame.vars[var.index()] {
                    let void_ = self.cx.core.void_;
                    self.a.add_raw(Op::CellSet(c), vec![n], void_);
                } else {
                    self.frame.vars[var.index()] = Slot::Value(n);
                    self.name(n, body.var(var).name);
                }
                n
            }
            Expr::Let {
                var,
                value,
                body: inner,
            } => {
                let n = self.expr(value)?;
                self.declare(var, n)?;
                self.expr(inner)?
            }
            Expr::Block { stmts, value } => {
                self.stmts(body.list(stmts))?;
                self.expr(value)?
            }
            Expr::InstanceGet {
                receiver, target, ..
            } => {
                let r = self.expr(receiver)?;
                self.instance_get(r, self.static_ty(receiver), target, ty)?
            }
            Expr::InstanceSet {
                receiver,
                target,
                value,
            } => {
                let r = self.expr(receiver)?;
                let v = self.expr(value)?;
                let void_ = self.cx.core.void_;
                match target {
                    Member::Field(f)
                        if (self.cx.host).is_plain(
                            f,
                            self.static_ty(receiver),
                            self.this_class(r),
                        ) && self.fits(r, receiver, f) =>
                    {
                        self.a.add(Op::FieldSet(f), &[r, v], void_);
                    }
                    _ => {
                        let f = match target {
                            Member::Function(f) => f,
                            Member::Field(f) => (self.cx.program.variable(f).setter)
                                .ok_or(Refusal("ssa: field without a setter"))?,
                        };
                        let of = self.static_ty(receiver);
                        if let Some(f) = self.cx.host.single_target(f, of)
                            && self.try_inline(f, Some(of), &[r, v], void_)?.is_some()
                        {
                            return Ok(v);
                        }
                        let types = vec![of, self.static_ty(value)];
                        let c = self.call(Callee::Instance(f), &[], Vec::new(), types);
                        self.a.add(Op::Setter(c), &[r, v], void_);
                    }
                }
                v
            }
            Expr::StaticGet { target } => self.static_get(target, ty)?,
            Expr::StaticSet { target, value } => {
                let v = self.expr(value)?;
                match target {
                    // The initializer of a lazy one does not run.
                    Member::Field(f) if !self.cx.host.is_lazy(f) => {
                        self.a.add(Op::StaticSet(f), &[v], self.cx.core.void_);
                    }
                    _ => return refuse("ssa: static setter"),
                }
                v
            }
            Expr::StaticInvocation { target, args } => {
                let (inputs, types, named) = self.args(None, args)?;
                if self.cx.host.is_identical(target) && inputs.len() == 2 {
                    return Ok(self.a.add(Op::Identical, &inputs, bool_));
                }
                if self.cx.host.is_identity(target) && inputs.len() == 1 && named.is_empty() {
                    // `ty` has the type arguments of the call, and the function has `T`.
                    if self.cx.host.adopts(ty) {
                        return refuse("ssa: value of JavaScript");
                    }
                    return Ok(inputs[0]);
                }
                let callee = Callee::Static(target);
                if named.is_empty() {
                    if let Some(v) = self.try_inline(target, None, &inputs, ty)? {
                        return Ok(v);
                    }
                    if let Some((p, q, b)) = self.cx.host.identity_guard(target)
                        && p.max(q) < inputs.len()
                        && self.a.reached()
                    {
                        // `===`, not `identical`: what it leaves out is asked
                        // again by the function.
                        let same = self.a.add(Op::Same, &[inputs[p], inputs[q]], bool_);
                        return self.choose(
                            same,
                            ty,
                            |x| Ok(x.a.bool(b, bool_)),
                            |x| Ok(x.plain_call(callee, args, inputs, types, named, ty)),
                        );
                    }
                }
                let call = self.plain_call(callee, args, inputs, types, named, ty);
                self.after_call(target);
                call
            }
            Expr::InstanceInvocation {
                receiver,
                target,
                args,
                ..
            } => {
                let r = self.expr(receiver)?;
                let (inputs, types, named) =
                    self.args(Some((r, self.static_ty(receiver))), args)?;
                let callee = Callee::Instance(target);
                let single = self.cx.host.single_target(target, types[0]);
                match single {
                    Some(f) => self.invoke(callee, f, args, inputs, types, named, ty)?,
                    None => self.plain_call(callee, args, inputs, types, named, ty),
                }
            }
            Expr::EqualsNull(x) => {
                let x = self.expr(x)?;
                self.a.add(Op::IsNull, &[x], bool_)
            }
            Expr::EqualsCall {
                left,
                right,
                target,
            } => {
                let l = self.expr(left)?;
                let r = self.expr(right)?;
                self.a.add(Op::Equals(target), &[l, r], bool_)
            }
            Expr::Not(x) => {
                let x = self.condition(x)?;
                self.a.add(Op::Not, &[x], bool_)
            }
            Expr::Logical { and, left, right } => {
                let l = self.condition(left)?;
                let short = |b: &mut Self| Ok(b.a.bool(!and, bool_));
                if and {
                    self.choose(l, bool_, |b| b.condition(right), short)?
                } else {
                    self.choose(l, bool_, short, |b| b.condition(right))?
                }
            }
            Expr::Conditional {
                condition,
                then,
                otherwise,
            } => {
                let c = self.condition(condition)?;
                self.choose(c, ty, |b| b.expr(then), |b| b.expr(otherwise))?
            }
            Expr::Is { value, ty: t } => {
                let v = self.expr(value)?;
                self.a.add(Op::Is(t), &[v], bool_)
            }
            Expr::As {
                value,
                ty: t,
                flags,
            } => {
                let v = self.expr(value)?;
                if flags.has(AsFlags::UNCHECKED) {
                    v
                } else if flags.has(AsFlags::TYPE_ERROR) {
                    // A trusted condition is only true for `true`: the `=== true`
                    // that says it has no node yet.
                    if t == bool_ || !self.cx.host.trusts_casts() {
                        return refuse("ssa: implicit cast");
                    }
                    if self.cx.host.adopts(t) {
                        return refuse("ssa: value of JavaScript");
                    }
                    v
                } else if self.cx.host.trusts_explicit_casts() {
                    if self.cx.host.adopts(t) {
                        return refuse("ssa: value of JavaScript");
                    }
                    v
                } else {
                    let types = vec![self.static_ty(value)];
                    let c = self.call(Callee::Concat, &[], Vec::new(), types);
                    self.a.add(Op::As(t, c), &[v], t)
                }
            }
            Expr::NullCheck(x) => {
                let x = self.expr(x)?;
                self.a.add(Op::NullCheck, &[x], ty)
            }
            Expr::Throw(x) => {
                let outer = std::mem::replace(&mut self.thrown, true);
                let x = self.expr(x);
                self.thrown = outer;
                let x = x?;
                self.a.add_raw(Op::Throw, vec![x], ty)
            }
            Expr::Rethrow => {
                let of = self.catching.last().ok_or(Refusal("ssa: rethrow"))?;
                self.a.add_raw(Op::Rethrow(*of), Vec::new(), ty)
            }
            Expr::StringConcatenation(parts) => {
                let (mut inputs, mut types) = (Vec::new(), Vec::new());
                for &x in body.list(parts) {
                    inputs.push(self.expr(x)?);
                    types.push(self.static_ty(x));
                }
                let c = self.call(Callee::Concat, &[], Vec::new(), types);
                self.a.add(Op::Concat(c), &inputs, ty)
            }
            Expr::ConstructorInvocation { target, args } => {
                let (inputs, types, named) = self.args(None, args)?;
                self.plain_call(Callee::Constructor(target), args, inputs, types, named, ty)
            }
            Expr::FunctionInvocation { function, args, .. } => {
                let f = self.expr(function)?;
                let (inputs, types, named) =
                    self.args(Some((f, self.static_ty(function))), args)?;
                self.plain_call(Callee::Value, args, inputs, types, named, ty)
            }
            // The ones that `supported` refuses, by name: a new kind of
            // expression does not compile until it has a node or a refusal.
            e @ (Expr::LocalFunctionInvocation { .. }
            | Expr::DynamicGet { .. }
            | Expr::DynamicSet { .. }
            | Expr::DynamicInvocation { .. }
            | Expr::SuperGet { .. }
            | Expr::SuperSet { .. }
            | Expr::SuperTearOff { .. }
            | Expr::SuperInvocation { .. }
            | Expr::InstanceTearOff { .. }
            | Expr::StaticTearOff { .. }
            | Expr::FunctionTearOff { .. }
            | Expr::ConstructorTearOff { .. }
            | Expr::Instantiation { .. }
            | Expr::InstanceGetterInvocation { .. }
            | Expr::ListLiteral { .. }
            | Expr::SetLiteral { .. }
            | Expr::MapLiteral { .. }
            | Expr::RecordLiteral { .. }
            | Expr::RecordIndexGet { .. }
            | Expr::RecordNameGet { .. }
            | Expr::TypeLiteral(_)
            | Expr::Function(_)
            | Expr::Await(_)
            | Expr::LoadLibrary(_)
            | Expr::CheckLibraryIsLoaded(_)) => {
                supported(e)?;
                return refuse("ssa: expression");
            }
        })
    }

    /// The static type that a member of `e`, an expression of the current body,
    /// is looked up in: of the `this` of an inner frame, that of the receiver.
    fn static_ty(&self, e: ExprId) -> TypeId {
        let body = &self.frame.body;
        match self.frame.this_ty {
            Some(t) if matches!(body.expr(e), Expr::This) => t,
            _ => self.cx.host.promoted(body.ty(e)),
        }
    }

    /// The class of the function, when `r` is its `this`: an object of a class that
    /// extends it.
    fn this_class(&self, r: NodeId) -> Option<ClassId> {
        let class = self.a.graph.sources[0].body.this_class;
        (self.a.graph.op(self.a.graph.unchecked(r)) == Op::This)
            .then_some(class?)
            .filter(|&c| self.cx.host.extends_only(c))
    }

    /// What has the static type of the field `f` in `e`, whose value is `r`, may
    /// be stored in it unchecked: the type of the object is the static one, as
    /// far as its own members see it (`this`) or because it was made here. The
    /// variable of another type that holds `this` is not `this`.
    fn fits(&self, r: NodeId, e: ExprId, f: VariableId) -> bool {
        let graph = &self.a.graph;
        let made = |r: NodeId| match graph.op(r) {
            Op::Call(c) => match graph.calls[c.index()].callee {
                Callee::Constructor(f) => !self.cx.program.function(f).factory,
                _ => false,
            },
            _ => false,
        };
        let r = graph.unchecked(r);
        matches!(self.frame.body.expr(e), Expr::This)
            || !self.cx.host.checks_write(f)
            || made(r) && graph.node(r).ty == self.static_ty(e)
    }

    fn instance_get(
        &mut self,
        r: NodeId,
        receiver: TypeId,
        target: Member,
        ty: TypeId,
    ) -> Built<NodeId> {
        let f = match target {
            Member::Field(f) if self.cx.host.is_plain(f, receiver, self.this_class(r)) => {
                return Ok(self.a.field_get(f, r, receiver, ty));
            }
            Member::Field(f) => (self.cx.program.variable(f).getter)
                .ok_or(Refusal("ssa: field without a getter"))?,
            Member::Function(f) => f,
        };
        // `NaN` is the only number that is not `===` to itself.
        if self.a.value(r).only(kind::NUM) && self.cx.host.is_nan(f) {
            let bool_ = self.cx.core.bool_;
            let same = self.a.add(Op::Identical, &[r, r], bool_);
            return Ok(self.a.add(Op::Not, &[same], bool_));
        }
        if let Some(f) = self.cx.host.single_target(f, receiver)
            && let Some(v) = self.try_inline(f, Some(receiver), &[r], ty)?
        {
            return Ok(v);
        }
        let c = self.call(Callee::Instance(f), &[], Vec::new(), vec![receiver]);
        Ok(self.a.add(Op::Getter(c), &[r], ty))
    }

    fn static_get(&mut self, target: Member, ty: TypeId) -> Built<NodeId> {
        let f = match target {
            Member::Field(f) if !self.cx.host.is_lazy(f) => {
                return Ok(self.a.add(Op::StaticGet(f), &[], ty));
            }
            Member::Field(f) => (self.cx.program.variable(f).getter)
                .ok_or(Refusal("ssa: field without a getter"))?,
            Member::Function(f) => {
                if let Some(v) = self.try_inline(f, None, &[], ty)? {
                    return Ok(v);
                }
                f
            }
        };
        let c = self.call(Callee::Static(f), &[], Vec::new(), Vec::new());
        Ok(self.a.add(Op::Getter(c), &[], ty))
    }

    #[allow(clippy::type_complexity)]
    fn args(
        &mut self,
        receiver: Option<(NodeId, TypeId)>,
        args: ArgsId,
    ) -> Built<(Vec<NodeId>, Vec<TypeId>, Vec<SymbolId>)> {
        let body = self.frame.body.clone();
        let args = *body.arguments(args);
        let (mut inputs, mut types): (Vec<_>, Vec<_>) = receiver.into_iter().unzip();
        for &x in body.list(args.positional) {
            inputs.push(self.expr(x)?);
            types.push(self.static_ty(x));
        }
        let mut named = Vec::new();
        for &(n, x) in body.list(args.named) {
            inputs.push(self.expr(x)?);
            types.push(self.static_ty(x));
            named.push(n);
        }
        Ok((inputs, types, named))
    }

    fn plain_call(
        &mut self,
        callee: Callee,
        args: ArgsId,
        inputs: Vec<NodeId>,
        types: Vec<TypeId>,
        named: Vec<SymbolId>,
        ty: TypeId,
    ) -> NodeId {
        let body = self.frame.body.clone();
        let reified = body.list(body.arguments(args).types);
        let c = self.call(callee, reified, named, types);
        self.a.add(Op::Call(c), &inputs, ty)
    }

    #[allow(clippy::too_many_arguments)]
    fn invoke(
        &mut self,
        callee: Callee,
        target: FunctionElementId,
        args: ArgsId,
        inputs: Vec<NodeId>,
        types: Vec<TypeId>,
        named: Vec<SymbolId>,
        ty: TypeId,
    ) -> Built<NodeId> {
        let receiver = callee.has_receiver().then(|| types[0]);
        if named.is_empty()
            && let Some(v) = self.try_inline(target, receiver, &inputs, ty)?
        {
            return Ok(v);
        }
        let call = self.plain_call(callee, args, inputs, types, named, ty);
        self.after_call(target);
        Ok(call)
    }

    /// Nothing runs after a call of a function that always throws.
    fn after_call(&mut self, target: FunctionElementId) {
        if self.a.reached() && self.cx.host.inline(target).is_some_and(|i| i.throws) {
            (self.a).add_raw(Op::Unreachable, Vec::new(), self.cx.core.never);
        }
    }

    // --- Inlining -------------------------------------------------------------

    /// Writes the body of `f` here, unless it is too large once simplified for
    /// these arguments: everything it added is then taken out again.
    fn try_inline(
        &mut self,
        f: FunctionElementId,
        receiver: Option<TypeId>,
        inputs: &[NodeId],
        ty: TypeId,
    ) -> Built<Option<NodeId>> {
        let has_receiver = receiver.is_some();
        if !self.a.reached() || self.stack.contains(&f) || self.stack.len() > MAX_DEPTH {
            return Ok(None);
        }
        // `null.f()` throws; the body might not.
        if has_receiver && self.a.value(inputs[0]).nullable() {
            return Ok(None);
        }
        let Some(Inline {
            body,
            always,
            nodes,
            throws: false,
            open,
        }) = self.cx.host.inline(f)
        else {
            return Ok(None);
        };
        let function = *body.function(FuncId(0));
        let given = inputs.len() - usize::from(has_receiver);
        let parameters = body.list(function.positional);
        if function.generic
            || function.modifier != AsyncModifier::None
            || body.functions.len() > 1
            || !body.initializers.is_empty()
            || !function.named.is_empty()
            || given > parameters.len()
            || has_receiver != body.this_class.is_some()
        {
            return Ok(None);
        }
        // A type parameter of the class in the body has no value here. `this`
        // has the type of the receiver, which has none of them.
        if (body.this_class).is_some_and(|c| !self.cx.program.class(c).type_params.is_empty())
            && (open || !receiver.is_some_and(|t| self.cx.host.is_object(t)))
        {
            return Ok(None);
        }
        let (any, each) = if self.loops > 0 {
            INSIDE_LOOP
        } else {
            OUTSIDE_LOOP
        };
        let budget = any + each * parameters.len();
        // `reductiveHeuristic`: what makes the value of a `throw` runs rarely.
        if !always && (nodes > budget + 1 || self.thrown) {
            return Ok(None);
        }
        let region = self.a.region.expect("reached");
        let start = self.a.graph.checkpoint(region);
        let (memory, mark, state) = (self.a.memory.clone(), self.a.mark(), self.a.state());
        let source = SourceId(self.a.graph.sources.len() as u32);
        self.a.graph.sources.push(Source {
            unit: body.unit,
            body: body.clone(),
        });
        let outer_source = std::mem::replace(&mut self.a.source, source);
        let mut frame = Frame::new(body.clone());
        frame.inner = true;
        frame.this = has_receiver.then(|| inputs[0]);
        frame.this_ty = receiver;
        let outer = std::mem::replace(&mut self.frame, frame);
        self.stack.push(f);
        let result = self.inner_body(&function, &inputs[usize::from(has_receiver)..], ty);
        self.stack.pop();
        self.frame = outer;
        self.a.source = outer_source;
        if let Ok(v) = result {
            return Ok(Some(v));
        }
        self.a.undo(mark);
        self.a.graph.rollback(start);
        self.a.memory = memory;
        self.a.restore(state);
        self.a.region = Some(region);
        Ok(None)
    }

    fn inner_body(&mut self, function: &Function, args: &[NodeId], ty: TypeId) -> Built<NodeId> {
        let body = self.frame.body.clone();
        let region = self.a.graph.add_region();
        let join = self.open(Op::Block(region), Vec::new());
        debug_assert_eq!(join, 0);
        let mark = self.a.mark();
        self.a.region = Some(region);
        for (i, &p) in body.list(function.positional).iter().enumerate() {
            let n = match (args.get(i), body.var(p).default) {
                (Some(&n), _) => n,
                (None, Some(d)) => self.expr(d)?,
                (None, None) => self.null(),
            };
            let var = body.var(p);
            // It stays the value of the caller: no name.
            if var.flags.has(VarFlags::LATE)
                || var.flags.has(VarFlags::ASSIGNED)
                    && (var.flags.has(VarFlags::IN_TRY) || var.flags.has(VarFlags::CAPTURED))
            {
                return refuse("ssa: variable of a try or closure");
            }
            self.frame.vars[p.index()] = Slot::Value(n);
        }
        let s = function.body.ok_or(Refusal("ssa: no body"))?;
        self.stmt(s)?;
        if self.a.reached() {
            let n = self.null();
            self.leave(0, vec![n]);
        }
        // One exit, at the end: the statements are those of the caller.
        let join = &self.frame.joins[0];
        if let [exit] = &join.exits[..]
            && self.a.graph.node(exit.node).region == region
        {
            let join = self.frame.joins.pop().expect("open");
            let exit = &join.exits[0];
            let graph = &mut self.a.graph;
            let value = graph.node(exit.node).inputs[0];
            let mut nodes = std::mem::take(&mut graph.regions[region.index()]);
            nodes.pop();
            for &n in &nodes {
                graph.nodes[n.index()].region = join.region;
            }
            let outer = &mut graph.regions[join.region.index()];
            outer.pop();
            outer.extend(nodes);
            self.a.move_facts(mark, region, join.region);
            self.a.region = Some(join.region);
            self.a.memory = exit.memory.clone();
            return Ok(value);
        }
        self.a.undo(mark);
        Ok(self.close(&[ty])[0])
    }
}

/// Whether what follows `s` may run (`false`: it surely does not).
pub(crate) fn completes(body: &Body, s: StmtId) -> bool {
    match body.stmt(s) {
        Stmt::Return(_) | Stmt::Break(_) | Stmt::ContinueSwitch { .. } => false,
        Stmt::Expression(e) => !matches!(body.expr(e), Expr::Throw(_) | Expr::Rethrow),
        Stmt::Block(l) => body.list(l).iter().all(|&s| completes(body, s)),
        Stmt::If {
            then,
            otherwise: Some(o),
            ..
        } => completes(body, then) || completes(body, o),
        _ => true,
    }
}
