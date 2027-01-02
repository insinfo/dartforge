//! JavaScript from the graph (`ssa/codegen.dart`, `ssa/codegen_helpers.dart`).
//!
//! A value used once is written where it is used when nothing it could affect or
//! be affected by runs in between: the inputs of a node are matched, last to
//! first, against the nodes right before it (`SsaInstructionMerger`). The others
//! are JavaScript variables, declared where they are computed: a node only sees
//! what encloses it, so the block scope of `let` is enough.
//!
//! The text of an operation is the one of the direct emitter ([`FnEmitter`]),
//! given the text of its operands: names, storage forms and helpers have one
//! source.

use super::host::ContextHost;
use crate::body::FnEmitter;
use crate::ctx::{Ctx, MemberKind};
use crate::js::{
    self, Js, P_ADD, P_AND, P_ASSIGN, P_COND, P_EQ, P_MUL, P_OR, P_PRIMARY, P_REL, P_SHIFT, P_UNARY,
};
use crate::ty::Ty;
use dartforge_elements::model::{ClassKind, Element, FunctionElementId, FunctionKind};
use dartforge_frontend::ast::{self, BinaryOp, ExprKind};
use dartforge_js_ir::assemble::{can_throw, effects};
use dartforge_js_ir::build::Host as _;
use dartforge_js_ir::graph::*;
use dartforge_js_ir::kernel::{ConstId, ConstValue, Constant};
use dartforge_js_ir::kinds::number_kinds;
use dartforge_js_ir::lower::Refusal;
use dartforge_js_ir::value::kind;
use dartforge_types::resolved::Resolved;
use dartforge_types::table::TypeId;
use rustc_hash::{FxHashMap, FxHashSet};

type Written<T> = Result<T, Refusal>;

fn refuse<T>(reason: &'static str) -> Written<T> {
    Err(Refusal(reason))
}

pub(super) struct Generator<'e, 'm, 'a> {
    e: &'e mut FnEmitter<'m, 'a>,
    host: &'e ContextHost<'m, 'a>,
    g: &'e Graph,
    uses: Vec<u32>,
    /// Written where it is used.
    inline: Vec<bool>,
    /// The structures that are an expression, the value of their one phi.
    expressions: FxHashSet<NodeId>,
    phis: FxHashMap<NodeId, Vec<NodeId>>,
    /// The regions with an exit to somewhere else in the function.
    escapes: Vec<bool>,
    /// The loops around, innermost last.
    loops: Vec<NodeId>,
    /// The receivers of the calls whose arguments [`Generator::absorb`] is in.
    receivers: Vec<NodeId>,
    /// What was written, in the order in which the text runs it.
    written: Vec<NodeId>,
    names: FxHashMap<NodeId, String>,
    labels: FxHashMap<NodeId, String>,
    walks: FxHashMap<NodeId, Walk>,
    /// [`number_kinds`], once an operator asks.
    kinds: Option<Vec<u32>>,
}

/// How a `for`-`in` is written: the choices of `open_array_walk` of the direct
/// emitter, with the same effects.
#[derive(Clone, Copy, PartialEq)]
enum Walk {
    /// A JavaScript array whose length may change: by index, the length compared
    /// with the first one at every step.
    Array,
    /// An array of a length that nothing changes: by index.
    Fixed,
    /// A `List` that is an array or not: asked once, before the first step.
    Either,
    /// The Dart iterator, which compares.
    Iterator,
}

pub(super) fn generate<'m, 'a>(
    e: &mut FnEmitter<'m, 'a>,
    host: &ContextHost<'m, 'a>,
    g: &Graph,
) -> Written<String> {
    let mut phis: FxHashMap<NodeId, Vec<NodeId>> = FxHashMap::default();
    let mut escapes = vec![false; g.regions.len()];
    for &n in g.regions.iter().flatten() {
        match g.op(n) {
            Op::Phi { of, .. } => phis.entry(of).or_default().push(n),
            Op::Break(of) | Op::Continue(of) => {
                let mut r = g.node(n).region;
                while let Some(owner) = g.owners[r.index()] {
                    escapes[r.index()] = true;
                    if owner == of {
                        break;
                    }
                    r = g.node(owner).region;
                }
            }
            _ => {}
        }
    }
    let mut w = Generator {
        e,
        host,
        uses: g.uses(),
        inline: vec![false; g.nodes.len()],
        expressions: FxHashSet::default(),
        phis,
        escapes,
        loops: Vec::new(),
        receivers: Vec::new(),
        written: Vec::new(),
        names: FxHashMap::default(),
        labels: FxHashMap::default(),
        walks: FxHashMap::default(),
        kinds: None,
        g,
    };
    w.plan(ENTRY);
    let text = w.region(ENTRY, &Falls::default())?;
    if !w.keeps_order() {
        return refuse("ssa: order");
    }
    if !w.e.w.out.is_empty() {
        return refuse("ssa: statement of the emitter");
    }
    // Each is set and read inside the text of one operation.
    let temps = &w.e.temps;
    if !temps.is_empty() {
        return Ok(format!("let {};\n{text}", temps.join(", ")));
    }
    Ok(text)
}

impl Generator<'_, '_, '_> {
    /// Everything that somebody can tell runs once and in the order of the graph.
    /// Always asked: a text that does not is a defect of [`Self::plan`], and the
    /// function goes to the direct emitter.
    fn keeps_order(&self) -> bool {
        let mut written = (self.written.iter().copied()).filter(|&n| !self.is_movable(n));
        let kept = self.follows(ENTRY, &mut written) && written.next().is_none();
        assert!(
            kept || !super::verifies(),
            "ssa: the text runs {:?}\n{:#?}",
            self.written,
            self.g
        );
        kept
    }

    fn follows(&self, r: RegionId, written: &mut impl Iterator<Item = NodeId>) -> bool {
        for &n in self.g.region(r) {
            let op = self.g.op(n);
            for r in op.regions() {
                if !self.follows(r, written) {
                    return false;
                }
            }
            if !op.is_exit()
                && !op.is_structure()
                && !op.is_free()
                && !matches!(op, Op::Phi { .. } | Op::LoopParam { .. } | Op::CellNew(_))
                && !self.is_movable(n)
                && written.next() != Some(n)
            {
                return false;
            }
        }
        true
    }

    // --- Where each value is written --------------------------------------------

    /// No code of its own.
    fn is_silent(&self, n: NodeId) -> bool {
        let op = self.g.op(n);
        op.is_free() || self.inline[n.index()] || matches!(op, Op::LoopParam { .. })
    }

    /// Nobody can tell where it runs.
    fn is_movable(&self, n: NodeId) -> bool {
        let node = self.g.node(n);
        let value = |x: NodeId| self.g.value(x);
        !node.op.is_exit()
            && !node.op.is_structure()
            && !matches!(
                node.op,
                Op::Phi { .. }
                    | Op::LoopParam { .. }
                    | Op::Caught(_)
                    | Op::CellNew(_)
                    | Op::CellGet(_)
                    | Op::CellSet(_)
            )
            && {
                let e = effects(self.g, self.host, node.op, &node.inputs, &value);
                !e.has_side_effects() && !e.depends_on_something()
            }
            && !can_throw(self.g, node.op, &node.inputs, &value)
    }

    /// Whether the text of `n` has input `i` more than once.
    fn repeats(&self, n: NodeId) -> bool {
        match self.g.op(n) {
            Op::Identical => true,
            Op::Is(t) => {
                let t = self.host.ctx.ty_of(t);
                t.non_null().is_class(self.host.ctx.int_)
            }
            _ => false,
        }
    }

    /// Whether input `k` of `n` has to be a name, or what costs as little: the
    /// direct emitter has a better text for `n` then.
    fn needs_name(&self, n: NodeId, k: usize) -> bool {
        let ctx = self.host.ctx;
        let node = self.g.node(n);
        let ty = |k: usize, at: TypeId| self.ty(node.inputs[k], Some(TypeOf(at)));
        match node.op {
            Op::Call(c) => {
                let call = &self.g.calls[c.index()];
                let Callee::Instance(f) = call.callee else {
                    return false;
                };
                if self.name_of(f) != "[]" {
                    return k == 0
                        && node.inputs.len() == 1
                        && crate::accessor_inline::needs_name(ctx, f);
                }
                // `emit_index_get`: `r[i] ?? r[$_get](i)`.
                let array =
                    (self.array(node.inputs[0])).unwrap_or_else(|| ty(0, call.input_types[0]));
                self.e.checks.index_bounds
                    && self.e.indexable_receiver(&array).is_some()
                    && !self.is_pure(node.inputs[k])
            }
            Op::Getter(c) => match self.g.calls[c.index()].callee {
                Callee::Instance(f) => crate::accessor_inline::needs_name(ctx, f),
                _ => false,
            },
            // `emit_equals`: `a === b || a == null && b == null`.
            Op::Equals(_) => {
                let of = |k: usize| self.ty(node.inputs[k], None);
                let (l, r) = (of(0), of(1));
                let kind = |t: &Ty| crate::expr::js_equality_kind(ctx, t);
                ctx.is_potentially_nullable(&l)
                    && ctx.is_potentially_nullable(&r)
                    && kind(&l).is_some()
                    && kind(&l) != kind(&r)
            }
            _ => false,
        }
    }

    /// The text of `n` has no effect and no call (`is_pure_operand`).
    fn is_pure(&self, n: NodeId) -> bool {
        let node = self.g.node(n);
        if node.op.is_free() || self.uses[n.index()] != 1 {
            return !matches!(node.op, Op::Constant(_)) || node.value.only(kind::NUM);
        }
        match node.op {
            Op::LoopParam { .. } | Op::Caught(_) | Op::StaticGet(_) => true,
            Op::FieldGet(_) => self.is_pure(node.inputs[0]),
            Op::Call(c) => {
                use BinaryOp::*;
                let op = self.g.calls[c.index()].operator;
                matches!(op, Some(Add | Sub | Mul | BitAnd | BitOr | BitXor))
                    && node.value.only(kind::NUM)
                    && (node.inputs.iter())
                        .all(|&i| self.g.value(i).only(kind::NUM) && self.is_pure(i))
            }
            _ => false,
        }
    }

    fn name_of(&self, f: FunctionElementId) -> &str {
        self.host.ctx.name(self.host.ctx.program.function(f).name)
    }

    fn plan(&mut self, r: RegionId) {
        let nodes = self.g.region(r);
        for &n in nodes {
            for r in self.g.op(n).regions() {
                self.plan(r);
            }
            if self.g.op(n).is_structure()
                && self.phis.get(&n).is_some_and(|p| p.len() == 1)
                && self.g.op(n).regions().all(|r| self.is_expression(r, n))
                && !matches!(self.g.op(n), Op::Loop(_) | Op::Try { .. })
            {
                self.expressions.insert(n);
            }
        }
        let mut at = nodes.len();
        while at > 0 {
            at -= 1;
            let n = nodes[at];
            // A structure that is an expression comes with its phi, which is
            // before it here: it is already in the text of what uses it.
            if self.is_silent(n) || self.expressions.contains(&n) {
                continue;
            }
            let mut before = at;
            // The variable of a phi whose structure is an expression is
            // initialized with it.
            if let Op::Phi { of, .. } = self.g.op(n)
                && self.expressions.contains(&of)
            {
                before -= 1;
                self.absorb(r, of, &mut before);
                at = before;
                continue;
            }
            if let Op::Continue(_) = self.g.op(n) {
                // The variables are assigned in any order.
                self.float(n);
                continue;
            }
            self.absorb(r, n, &mut before);
            // What it took is marked: the loop goes over it.
        }
    }

    /// Marks the inputs of `n` that can be written in its text; the nodes of
    /// `r` before `at` come before it.
    fn absorb(&mut self, r: RegionId, n: NodeId, at: &mut usize) {
        if self.repeats(n) {
            return;
        }
        let nodes = self.g.region(r);
        // JavaScript looks a method up before it evaluates the arguments.
        let receiver = match self.g.op(n) {
            Op::Call(c) if matches!(self.g.calls[c.index()].callee, Callee::Instance(_)) => {
                Some(self.g.unchecked(self.g.node(n).inputs[0]))
            }
            _ => None,
        };
        self.receivers.extend(receiver);
        for k in (0..self.g.node(n).inputs.len()).rev() {
            let i = self.g.node(n).inputs[k];
            if k == 0 && receiver.is_some() {
                self.receivers.pop();
            }
            if self.g.op(i).is_free()
                || self.uses[i.index()] != 1
                || self.inline[i.index()]
                || self.needs_name(n, k)
            {
                continue;
            }
            while *at > 0 && self.is_silent(nodes[*at - 1]) {
                *at -= 1;
            }
            if *at > 0 && nodes[*at - 1] == i {
                match self.g.op(i) {
                    Op::Phi { of, .. } => {
                        if self.expressions.contains(&of) {
                            self.inline[i.index()] = true;
                            *at -= 2;
                            self.absorb(r, of, at);
                        }
                    }
                    Op::LoopParam { .. } | Op::Caught(_) => {}
                    // What lets the receiver have the method stays before the call.
                    op if op.is_check() && self.receivers.contains(&self.g.unchecked(i)) => {}
                    _ => {
                        self.inline[i.index()] = true;
                        *at -= 1;
                        self.absorb(r, i, at);
                    }
                }
            } else if self.g.node(i).region == r && self.is_movable(i) {
                self.inline[i.index()] = true;
                self.float(i);
            }
        }
    }

    /// `n` moved: only what may move as freely goes with it.
    fn float(&mut self, n: NodeId) {
        if self.repeats(n) {
            return;
        }
        for k in 0..self.g.node(n).inputs.len() {
            let i = self.g.node(n).inputs[k];
            if self.uses[i.index()] == 1
                && !self.inline[i.index()]
                && self.g.node(i).region == self.g.node(n).region
                && !self.g.op(i).is_free()
                && self.is_movable(i)
                && !self.needs_name(n, k)
            {
                self.inline[i.index()] = true;
                self.float(i);
            }
        }
    }

    /// The region only computes the value of its exit: it leaves `s`, or ends
    /// with a choice between two that do.
    fn is_expression(&self, r: RegionId, s: NodeId) -> bool {
        let Some((&last, before)) = self.g.region(r).split_last() else {
            return false;
        };
        before.iter().all(|&n| {
            self.is_silent(n)
                || matches!(self.g.op(n), Op::If { .. } | Op::Block(_))
                    && self.expressions.contains(&n)
                    && self.inline[self.phis[&n][0].index()]
        }) && match self.g.op(last) {
            Op::Break(t) => t == s && self.g.node(last).inputs.len() == 1,
            Op::If { then, otherwise } => {
                !self.phis.contains_key(&last)
                    && self.is_expression(then, s)
                    && self.is_expression(otherwise, s)
            }
            _ => false,
        }
    }

    // --- Statements -----------------------------------------------------------------

    /// The statements of a region. Its end is right before the end of each of
    /// `falls`: leaving one of them there needs no `break`.
    fn region(&mut self, r: RegionId, falls: &Falls) -> Written<String> {
        let mut out = String::new();
        let nodes = self.g.region(r);
        for (at, &n) in nodes.iter().enumerate() {
            if self.is_silent(n) {
                continue;
            }
            let op = self.g.op(n);
            if self.expressions.contains(&n) {
                // Written by its phi.
                continue;
            }
            match op {
                Op::Phi { of, .. } => {
                    if self.expressions.contains(&of) {
                        let v = self.structure(of)?;
                        let name = self.name(n);
                        out += &format!("let {name} = {};\n", v.at(P_ASSIGN));
                    }
                }
                Op::Break(of) => {
                    let values = self.g.node(n).inputs.clone();
                    let phis = self.phis.get(&of).cloned().unwrap_or_default();
                    for (v, p) in values.into_iter().zip(phis) {
                        let (v, p) = (self.value(v)?, self.name(p));
                        out += &format!("{p} = {};\n", v.at(P_ASSIGN));
                    }
                    if falls.after.contains(&of) {
                        // The end of this text.
                    } else if self.loops.last() == Some(&of) {
                        out += "break;\n";
                    } else {
                        out += &format!("break {};\n", self.label(of));
                    }
                }
                Op::Continue(of) => {
                    out += &self.next_iteration(n, of)?;
                    if falls.again == Some(of) {
                        // The end of the body.
                    } else if self.loops.last() == Some(&of) {
                        out += "continue;\n";
                    } else {
                        out += &format!("continue {};\n", self.label(of));
                    }
                }
                Op::EndFinally | Op::Unreachable => {}
                Op::Return => match self.g.node(n).inputs.first() {
                    Some(&v) => {
                        let v = self.value(v)?;
                        out += &format!("return {};\n", v.at(P_ASSIGN));
                    }
                    None if r == ENTRY => {}
                    None => out += "return;\n",
                },
                Op::If { then, otherwise } => {
                    self.declare_phis(n, &mut out);
                    let c = self.value(self.g.node(n).inputs[0])?;
                    let falls = falls.of(n, at + 1 == nodes.len());
                    // Nothing leaves the first branch: the other one follows it.
                    let flat = !self.escapes[then.index()];
                    let a = self.region(then, &falls)?;
                    let b = self.region(otherwise, &falls)?;
                    let label = match self.labels.get(&n) {
                        Some(l) => format!("{l}: "),
                        None => String::new(),
                    };
                    out += &label;
                    if a.is_empty() {
                        out += &format!("if ({}) {{\n{b}}}\n", negation(&c).code);
                    } else if b.is_empty() {
                        out += &format!("if ({}) {{\n{a}}}\n", c.code);
                    } else if flat && !self.labels.contains_key(&n) {
                        // The names are of the function: `b` needs no block.
                        out += &format!("if ({}) {{\n{a}}}\n{b}", c.code);
                    } else {
                        out += &format!("if ({}) {{\n{a}}} else {{\n{b}}}\n", c.code);
                    }
                }
                Op::Block(body) => {
                    self.declare_phis(n, &mut out);
                    let falls = falls.of(n, at + 1 == nodes.len());
                    let text = self.region(body, &falls)?;
                    match self.labels.get(&n) {
                        Some(l) => out += &format!("{l}: {{\n{text}}}\n"),
                        None => out += &format!("{{\n{text}}}\n"),
                    }
                }
                Op::Loop(body) => {
                    self.declare_phis(n, &mut out);
                    out += &self.a_loop(n, body)?;
                }
                Op::Try {
                    body,
                    catch,
                    finally,
                } => {
                    self.declare_phis(n, &mut out);
                    let inner = falls.of(n, at + 1 == nodes.len());
                    let a = self.region(body, &inner)?;
                    let mut text = format!("try {{\n{a}}}");
                    if let Some(r) = catch {
                        let b = self.region(r, &inner)?;
                        text += &format!(" catch ({}) {{\n{b}}}", thrown(n));
                    }
                    if let Some(r) = finally {
                        // Its end goes on with what it interrupted.
                        let b = self.region(r, &Falls::default())?;
                        text += &format!(" finally {{\n{b}}}");
                    }
                    if let Some(l) = self.labels.get(&n) {
                        out += &format!("{l}: ");
                    }
                    out += &text;
                    out += "\n";
                }
                Op::Iterate(of) => out += &self.walk(n, of)?,
                Op::Rethrow(of) => out += &format!("throw {};\n", thrown(of)),
                Op::Throw => {
                    let v = self.value(self.g.node(n).inputs[0])?;
                    out += &format!("dart.throw({});\n", v.code);
                }
                Op::CellNew(c) => {
                    let v = self.value(self.g.node(n).inputs[0])?;
                    out += &format!("let {} = {};\n", self.cell(c), v.at(P_ASSIGN));
                }
                Op::FieldSet(_) | Op::StaticSet(_) | Op::Setter(_) | Op::CellSet(_) => {
                    let text = self.operation(n)?;
                    out += &format!("{};\n", text.code);
                }
                _ => {
                    let text = self.operation(n)?;
                    if self.uses[n.index()] == 0 {
                        out += &format!("{};\n", text.code);
                    } else {
                        let name = self.name(n);
                        out += &format!("let {name} = {};\n", text.at(P_ASSIGN));
                    }
                }
            }
        }
        Ok(out)
    }

    fn a_loop(&mut self, n: NodeId, body: RegionId) -> Written<String> {
        let mut out = String::new();
        let inputs = self.g.node(n).inputs.clone();
        let params = self.params(n, body);
        for (v, &p) in inputs.into_iter().zip(&params) {
            let (v, p) = (self.value(v)?, self.name(p));
            out += &format!("let {p} = {};\n", v.at(P_ASSIGN));
        }
        let falls = Falls {
            after: Vec::new(),
            again: Some(n),
        };
        self.loops.push(n);
        // `while (c)`: a test comes first and only leaves.
        let mut nodes = self.g.region(body).iter().filter(|&&x| !self.is_silent(x));
        let test = match (nodes.next(), nodes.next()) {
            (Some(&t), None) => match self.g.op(t) {
                Op::If { then, otherwise }
                    if matches!(
                        self.g.region(otherwise),
                        [b] if self.g.op(*b) == Op::Break(n) && self.g.node(*b).inputs.is_empty()
                    ) =>
                {
                    Some((t, then))
                }
                _ => None,
            },
            _ => None,
        };
        let (condition, text) = match test {
            Some((t, then)) => {
                let c = self.value(self.g.node(t).inputs[0])?;
                (c.code, self.region(then, &falls)?)
            }
            None => ("true".to_string(), self.region(body, &falls)?),
        };
        self.loops.pop();
        if let Some(l) = self.labels.get(&n) {
            out += &format!("{l}: ");
        }
        out += &format!("while ({condition}) {{\n{text}}}\n");
        Ok(out)
    }

    /// What a `for`-`in` declares before its loop.
    fn walk(&mut self, n: NodeId, of: TypeId) -> Written<String> {
        let input = self.g.node(n).inputs[0];
        let source = self.g.unchecked(input);
        let value = self.value(input)?;
        self.written.push(n);
        let ctx = self.host.ctx;
        let ty = ctx.ty_of(of);
        let iterable = ctx
            .iterable_
            .and_then(|c| ctx.as_super(&ty, c))
            .ok_or(Refusal("ssa: for-in of another type"))?;
        let walk = match self.g.op(source) {
            Op::Constant(c) if self.constant_list(source, c) => Walk::Fixed,
            _ => match self.e.indexable_receiver(&ty) {
                Some(c) if ctx.filter.is_some_and(|f| f.typed_array_class(c)) => Walk::Fixed,
                Some(_) => Walk::Array,
                _ if self.array(source).is_some() => Walk::Array,
                _ if ctx.list_.is_some_and(|l| ctx.as_super(&ty, l).is_some()) => Walk::Either,
                _ => Walk::Iterator,
            },
        };
        let name = self.name(n);
        let key = self.e.member_key_string(&iterable, "iterator");
        let get = match key.strip_prefix('"').and_then(|k| k.strip_suffix('"')) {
            Some(k) if js::is_js_ident(k) => format!(".{k}"),
            _ => format!("[{key}]"),
        };
        let text = match walk {
            Walk::Iterator => format!("let {name} = {}{get};\n", object(&value)),
            Walk::Fixed => format!("let {name} = {}, {name}$i = -1;\n", value.at(P_ASSIGN)),
            Walk::Array => format!(
                "let {name} = {}, {name}$n = {name}.length, {name}$i = -1;\n",
                value.at(P_ASSIGN)
            ),
            Walk::Either => format!(
                "let {name} = {}, {name}$a = Array.isArray({name}), {name}$n = {name}$a ? {name}.length : ({name} = {name}{get}, 0), {name}$i = -1;\n",
                value.at(P_ASSIGN)
            ),
        };
        self.walks.insert(n, walk);
        Ok(text)
    }

    /// The constant `c` of the node `n` is a list, not another iterable.
    fn constant_list(&self, n: NodeId, c: ConstId) -> bool {
        let constant = self.g.sources[self.g.node(n).source.index()]
            .body
            .constant(c);
        (constant.source).is_some_and(|(unit, e)| unit == self.e.unit && self.e.fixed_list(e))
    }

    /// `moveNext()` or `current` of the `for`-`in` `of`.
    fn step(&mut self, op: Op, of: NodeId) -> Written<Js> {
        let walk = *self.walks.get(&of).ok_or(Refusal("ssa: for-in"))?;
        let x = self.name(of);
        Ok(match (walk, op == Op::MoveNext) {
            // The first step compares the length with itself.
            (Walk::Array | Walk::Either, true) => {
                self.e.m.use_sdk("_js_helper");
                let step = format!(
                    "({x}.length === {x}$n || _js_helper.throwConcurrentModificationError({x}), ++{x}$i < {x}$n)"
                );
                match walk {
                    Walk::Array => Js::prim(step),
                    _ => Js::prim(format!("({x}$a ? {step} : {x}.moveNext())")),
                }
            }
            (Walk::Either, false) => Js::prim(format!("({x}$a ? {x}[{x}$i] : {x}.current)")),
            (Walk::Fixed, true) => Js::new(format!("++{x}$i < {x}.length"), P_REL),
            (Walk::Array | Walk::Fixed, false) => Js::prim(format!("{x}[{x}$i]")),
            (Walk::Iterator, true) => Js::prim(format!("{x}.moveNext()")),
            (Walk::Iterator, false) => Js::prim(format!("{x}.current")),
        })
    }

    fn params(&self, of: NodeId, body: RegionId) -> Vec<NodeId> {
        let nodes = self.g.region(body).iter().copied();
        nodes
            .filter(|&n| matches!(self.g.op(n), Op::LoopParam { of: o, .. } if o == of))
            .collect()
    }

    /// The assignments to the variables of the loop, as if made at once.
    fn next_iteration(&mut self, n: NodeId, of: NodeId) -> Written<String> {
        let Op::Loop(body) = self.g.op(of) else {
            return refuse("ssa: structure");
        };
        let params = self.params(of, body);
        let mut left: Vec<(NodeId, NodeId)> = (params.into_iter())
            .zip(self.g.node(n).inputs.iter().copied())
            .filter(|&(p, v)| p != self.g.unchecked(v))
            .collect();
        let mut out = String::new();
        while !left.is_empty() {
            let free = left
                .iter()
                .position(|&(p, _)| !(left.iter()).any(|&(q, v)| q != p && self.reads(v, p)));
            match free {
                Some(i) => {
                    let (p, v) = left.remove(i);
                    let (v, p) = (self.value(v)?, self.name(p));
                    out += &format!("{p} = {};\n", v.at(P_ASSIGN));
                }
                // A cycle: the values first.
                None => {
                    let mut names = Vec::new();
                    for &(p, v) in &left {
                        let v = self.value(v)?;
                        let next = format!("{}$n", self.name(p));
                        out += &format!("let {next} = {};\n", v.at(P_ASSIGN));
                        names.push((self.name(p), next));
                    }
                    for (p, next) in names {
                        out += &format!("{p} = {next};\n");
                    }
                    // In a block of its own: another `continue` may be next to it.
                    return Ok(format!("{{\n{out}}}\n"));
                }
            }
        }
        Ok(out)
    }

    /// Whether the text of the value `v` has the variable of `p`.
    fn reads(&self, v: NodeId, p: NodeId) -> bool {
        v == p || self.inline[v.index()] && self.g.node(v).inputs.iter().any(|&i| self.reads(i, p))
    }

    fn declare_phis(&mut self, n: NodeId, out: &mut String) {
        let phis = self.phis.get(&n).cloned().unwrap_or_default();
        if !phis.is_empty() {
            let names: Vec<String> = phis.into_iter().map(|p| self.name(p)).collect();
            *out += &format!("let {};\n", names.join(", "));
        }
    }

    /// The JavaScript variable of the cell.
    fn cell(&self, c: CellId) -> String {
        let cell = self.g.cells[c.index()];
        let var = self.g.sources[cell.source.index()].body.var(cell.var);
        let name = var.name.map(|s| self.e.name(s));
        let base = name.filter(|s| js::is_js_ident(s)).unwrap_or("t");
        format!("{base}$v{}", c.index())
    }

    fn label(&mut self, n: NodeId) -> String {
        let next = self.labels.len();
        let l = self.labels.entry(n).or_insert_with(|| format!("L$s{next}"));
        l.clone()
    }

    /// The JavaScript variable of the value: the name of the source, when there
    /// is one, with a mark that no name of the direct emitter has.
    fn name(&mut self, n: NodeId) -> String {
        if let Some(name) = self.names.get(&n) {
            return name.clone();
        }
        let source = self.g.node(n).name.map(|s| self.e.name(s));
        let base = source.filter(|s| js::is_js_ident(s)).unwrap_or("t");
        let name = format!("{base}$s{}", self.names.len());
        self.names.insert(n, name.clone());
        name
    }

    // --- Expressions ----------------------------------------------------------------

    /// The text that gives the value of `n` where it is used.
    fn value(&mut self, n: NodeId) -> Written<Js> {
        if !self.g.op(n).is_free() && !self.inline[n.index()] {
            return Ok(Js::prim(self.name(n)));
        }
        if let Op::Phi { of, .. } = self.g.op(n) {
            return self.structure(of);
        }
        self.operation(n)
    }

    /// The value of the phi of `s`, an expression.
    fn structure(&mut self, s: NodeId) -> Written<Js> {
        match self.g.op(s) {
            Op::If { then, otherwise } => self.choice(s, then, otherwise),
            Op::Block(r) => self.region_value(r),
            _ => refuse("ssa: structure"),
        }
    }

    fn region_value(&mut self, r: RegionId) -> Written<Js> {
        let last = *self.g.region(r).last().expect("a region ends with an exit");
        match self.g.op(last) {
            Op::If { then, otherwise } => self.choice(last, then, otherwise),
            _ => self.value(self.g.node(last).inputs[0]),
        }
    }

    fn choice(&mut self, s: NodeId, then: RegionId, otherwise: RegionId) -> Written<Js> {
        let c = self.value(self.g.node(s).inputs[0])?;
        let a = self.region_value(then)?;
        let b = self.region_value(otherwise)?;
        Ok(match (&*a.code, &*b.code) {
            ("true", "false") => c,
            ("false", "true") => negation(&c),
            (_, "false") => Js::new(format!("{} && {}", c.at(P_AND), a.at(P_AND + 1)), P_AND),
            ("true", _) => Js::new(format!("{} || {}", c.at(P_OR), b.at(P_OR + 1)), P_OR),
            ("false", _) => Js::new(format!("!{} && {}", c.at(P_UNARY), b.at(P_AND + 1)), P_AND),
            (_, "true") => Js::new(format!("!{} || {}", c.at(P_UNARY), a.at(P_OR + 1)), P_OR),
            _ => Js::new(
                format!(
                    "{} ? {} : {}",
                    c.at(P_COND + 1),
                    a.at(P_ASSIGN),
                    b.at(P_ASSIGN)
                ),
                P_COND,
            ),
        })
    }

    /// The type to write an operation of `n` with: what is known of the value,
    /// or the static type `at` of the use.
    fn ty(&self, n: NodeId, at: Option<TypeOf>) -> Ty {
        let ctx = self.host.ctx;
        let v = self.g.value(self.g.unchecked(n));
        if v.only(kind::STRING) {
            ctx.t_string()
        } else if v.only(kind::BOOL) {
            ctx.t_bool()
        } else if v.only(kind::INT) {
            ctx.t_int()
        } else if v.only(kind::NUM) {
            ctx.t_num()
        } else if v.only(kind::NULL) {
            Ty::Null
        } else {
            ctx.ty_of(at.map_or(self.g.node(n).ty, |t| t.0))
        }
    }

    fn operation(&mut self, n: NodeId) -> Written<Js> {
        let source = &self.g.sources[self.g.node(n).source.index()];
        // The names of the function the node comes from.
        let program = self.host.ctx.program;
        let library = program.unit(source.unit).library;
        let outer = (self.e.unit, self.e.lib);
        // The operands first: they have sources of their own.
        let inputs = self.g.node(n).inputs.clone();
        let mut texts = Vec::with_capacity(inputs.len());
        for i in inputs {
            texts.push(self.value(i)?);
        }
        (self.e.unit, self.e.lib) = (source.unit, library);
        let r = self.write(n, texts);
        self.written.push(n);
        (self.e.unit, self.e.lib) = outer;
        r
    }

    fn write(&mut self, n: NodeId, mut texts: Vec<Js>) -> Written<Js> {
        let node = self.g.node(n);
        let ctx = self.host.ctx;
        let program = ctx.program;
        let input = |i: usize| node.inputs[i];
        Ok(match node.op {
            Op::This => Js::prim("this"),
            Op::Param(v) => {
                let body = &self.g.sources[0].body;
                let name = body.var(v).name.ok_or(Refusal("ssa: parameter"))?;
                let local = self.e.lookup_local(name);
                Js::prim(local.ok_or(Refusal("ssa: parameter"))?.js.clone())
            }
            Op::Null => Js::prim("null"),
            Op::Bool(b) => Js::prim(b.to_string()),
            Op::Constant(c) => {
                let body = &self.g.sources[node.source.index()].body;
                let constant = body.constant(c);
                if let ConstValue::String(s) = &constant.value {
                    return Ok(Js::prim(js::string_literal_units(s.code_units())));
                }
                // `i++` adds a `1` that the source does not write.
                if let ConstValue::Int(i @ 0..=0x1F_FFFF_FFFF_FFFF) = constant.value {
                    return Ok(Js::prim(i.to_string()));
                }
                let (unit, e) = match constant.source {
                    Some(s) if writes(ctx, constant) => s,
                    _ => return refuse("ssa: constant"),
                };
                let literal = matches!(constant.value, ConstValue::Int(_) | ConstValue::Double(_));
                let named = is_name(&program.unit(unit).ast, e);
                let list = is_plain_list(&program.unit(unit).ast, e);
                if unit != self.e.unit || !(literal || named || list) || named && self.is_local(e) {
                    return refuse("ssa: constant");
                }
                let ty = ctx.ty_of(node.ty);
                self.e.emit_expr(e, Some(&ty)).0
            }
            Op::FieldGet(f) => {
                let access = self.field(f)?;
                Js::prim(format!("{}{access}", object(&texts[0])))
            }
            Op::FieldSet(f) => {
                let access = self.field(f)?;
                Js::new(
                    format!("{}{access} = {}", object(&texts[0]), texts[1].at(P_ASSIGN)),
                    P_ASSIGN,
                )
            }
            Op::StaticGet(f) => Js::prim(self.static_(f)?),
            Op::StaticSet(f) => Js::new(
                format!("{} = {}", self.static_(f)?, texts[0].at(P_ASSIGN)),
                P_ASSIGN,
            ),
            Op::Getter(c) | Op::Setter(c) => {
                let call = &self.g.calls[c.index()];
                let f = call.callee.function().ok_or(Refusal("ssa: callee"))?;
                let element = program.function(f);
                let name = self.e.name(element.name);
                if matches!(call.callee, Callee::Static(_)) {
                    if element.external
                        || ctx.is_js_member(f)
                        || element.class.is_some_and(|c| ctx.is_js_class(c))
                    {
                        return refuse("ssa: static accessor");
                    }
                    if let Some(v) = element.variable {
                        return Ok(Js::prim(self.static_(v)?));
                    }
                    if !super::host::ordinary(ctx, f) {
                        return refuse("ssa: static accessor");
                    }
                    return Ok(match element.class {
                        Some(c) => self.e.emit_static_get(c, name, MemberKind::Getter(f)).0,
                        None => self.e.emit_element_get(Element::Function(f), name).0,
                    });
                }
                let mut ty = self.ty(input(0), Some(TypeOf(call.input_types[0])));
                // A list that can only be an array (`crate::proven_array`).
                if matches!(name, "length" | "isEmpty" | "isNotEmpty")
                    && let Some(array) = self.array(input(0))
                {
                    ty = array;
                }
                if matches!(node.op, Op::Getter(_)) {
                    self.e.emit_member_get(&texts[0], &ty, name, None).0
                } else {
                    let member = ctx.lookup_member(&ty.non_null(), name, true, self.e.lib);
                    if !super::host::ordinary(ctx, f) && element.variable.is_none()
                        || member.is_none_or(|m| ctx.is_js_member_kind(&m.kind))
                        || program.library(element.library).is_sdk
                    {
                        return refuse("ssa: setter");
                    }
                    let to = ty.non_null();
                    if let Some(js) = self.e.inline_setter(&texts[0], &to, name, &texts[1]) {
                        return Ok(js);
                    }
                    // What the accessor of the field does not check.
                    let own = self.g.unchecked(input(0));
                    let own =
                        self.g.op(own) == Op::This && self.g.node(own).ty == call.input_types[0];
                    if let Some(v) = element.variable
                        && !own
                        && self.host.checks_write(v)
                        && !crate::module::checks_in_setter(ctx, v)
                    {
                        let key = self.e.checked_setter(&ty.non_null(), name);
                        let key = key.ok_or(Refusal("ssa: checked field"))?;
                        let receiver = object(&texts[0]);
                        return Ok(Js::prim(format!("{receiver}[{key}]({})", texts[1].code)));
                    }
                    let to = ty.non_null();
                    let access = self.e.member_access(&to, name, true);
                    let recv = self.e.native_receiver(&texts[0], &to, name, true);
                    Js::new(
                        format!("{}{access} = {}", object(&recv), texts[1].at(P_ASSIGN)),
                        P_ASSIGN,
                    )
                }
            }
            Op::Call(c) => self.call(n, &self.g.calls[c.index()], texts)?,
            Op::Identical => {
                let (l, r) = (texts[0].at(P_EQ), texts[1].at(P_EQ + 1));
                // `null` and `undefined` are the same value.
                Js::new(format!("{l} === {r} || {l} == null && {r} == null"), P_OR)
            }
            Op::Same => Js::new(
                format!("{} === {}", texts[0].at(P_EQ), texts[1].at(P_EQ + 1)),
                P_EQ,
            ),
            Op::IsNull => Js::new(format!("{} == null", texts[0].at(P_EQ)), P_EQ),
            Op::Equals(_) => {
                let (lt, rt) = (self.ty(input(0), None), self.ty(input(1), None));
                self.e.emit_equals(&texts[0], &lt, &texts[1], &rt)
            }
            Op::Not => negation(&texts[0]),
            Op::Is(t) => self.e.is_test(&texts[0], &ctx.ty_of(t)),
            Op::NullCheck => Js::prim(format!("dart.nullCheck({})", texts[0].code)),
            Op::Concat(c) => {
                let types = &self.g.calls[c.index()].input_types;
                let alone = texts.len() == 1;
                let mut parts: Vec<String> = Vec::with_capacity(texts.len() + 1);
                let mut starts_as_string = true;
                for (i, text) in texts.into_iter().enumerate() {
                    let ty = self.ty(input(i), Some(TypeOf(types[i])));
                    let (part, is_string) = self.e.interpolation_part(text, &ty, alone);
                    if i == 0 {
                        starts_as_string = is_string;
                    }
                    parts.push(part);
                }
                if alone {
                    return Ok(Js::new(parts.remove(0), P_ASSIGN));
                }
                // The first operand makes it a concatenation.
                if !starts_as_string {
                    parts.insert(0, "\"\"".into());
                }
                Js::new(parts.join(" + "), P_ADD)
            }
            Op::As(t, c) => {
                let from = Some(TypeOf(self.g.calls[c.index()].input_types[0]));
                let (from, to) = (self.ty(input(0), from), ctx.ty_of(t));
                if ctx.proves_subtype(&from, &to) && !from.is_dynamic() {
                    return Ok(texts.swap_remove(0));
                }
                match self.e.non_null_cast(&texts[0], &from, &to) {
                    Some(cast) => cast,
                    None => self.e.as_cast(&texts[0], &to),
                }
            }
            Op::CellGet(c) => Js::prim(self.cell(c)),
            Op::CellSet(c) => Js::new(
                format!("{} = {}", self.cell(c), texts[0].at(P_ASSIGN)),
                P_ASSIGN,
            ),
            Op::MoveNext | Op::Current => return self.step(node.op, node.inputs[0]),
            // `emit_try` of the direct emitter.
            Op::Caught(i) => {
                let of = self.g.owners[node.region.index()].ok_or(Refusal("ssa: catch"))?;
                let f = if i == 0 { "getThrown" } else { "stackTrace" };
                Js::prim(format!("dart.{f}({})", thrown(of)))
            }
            Op::CellNew(_) => return refuse("ssa: operation"),
            Op::Phi { .. }
            | Op::LoopParam { .. }
            | Op::If { .. }
            | Op::Block(_)
            | Op::Loop(_)
            | Op::Try { .. }
            | Op::EndFinally
            | Op::Iterate(_)
            | Op::Break(_)
            | Op::Continue(_)
            | Op::Return
            | Op::Throw
            | Op::Rethrow(_)
            | Op::Unreachable
            | Op::Known(_) => return refuse("ssa: operation"),
        })
    }

    /// The name of a constant starts with one that is, or that the direct emitter
    /// would take for, a variable of the function.
    fn is_local(&self, mut e: ast::ExprId) -> bool {
        let ast = &self.host.ctx.program.unit(self.e.unit).ast;
        loop {
            match &ast.expr(e).kind {
                ExprKind::Property { target, .. } => e = *target,
                ExprKind::Identifier(name) => {
                    return self.e.lookup_local(name.sym).is_some()
                        || matches!(
                            self.e.common_resolution(e),
                            Some(Resolved::Local(_) | Resolved::Parameter { .. })
                        );
                }
                _ => return true,
            }
        }
    }

    /// The access to a plain field of the program.
    fn field(&self, f: dartforge_elements::model::VariableId) -> Written<String> {
        let v = self.host.ctx.program.variable(f);
        let c = v.class.ok_or(Refusal("ssa: field"))?;
        let access = self.e.decl_member_key(c, self.e.name(v.name));
        Ok(if access.starts_with('[') {
            access
        } else {
            self.e
                .member_access(&Ty::iface(c), self.e.name(v.name), false)
        })
    }

    /// Whether the element type of the array `n` ([`Self::array`]) is the
    /// array's reified one where `add` is called on it with the static
    /// receiver type `lt` (`FnEmitter::array_element_exact`). The variable
    /// read must hold only arrays of its declared type
    /// (`proven_array::variable_exact`), and then either the declared element
    /// type has no type parameters and is the element type of `lt`, or the
    /// variable is a field of the function's own `this`, read directly or by
    /// a getter that returns it from its own `this`, whose type for `this` is
    /// `lt`. The node alone does not say it: a local of a wider type holds
    /// the node it is given (`final List<Object> alias = xs;`, `final
    /// Node<Object> me = this;`), an inlined getter of a wider type gives the
    /// field's node, and an earlier read of the field is reused for a read
    /// through a cast of `this` (`Assembler::field_get` looks the place up
    /// through `unchecked`). Through another receiver the type arguments may
    /// be wider than the object's (JS311).
    fn array_element_exact(&self, n: NodeId, lt: &Ty) -> bool {
        let ctx = self.host.ctx;
        let Some(array) = self.array(n) else {
            return false;
        };
        let get = self.g.unchecked(n);
        // Only read for an instance field or getter, which has the receiver.
        let this = || self.g.op(self.g.unchecked(self.g.node(get).inputs[0])) == Op::This;
        let (variable, name, own) = match self.g.op(get) {
            Op::FieldGet(v) => (Some(v), ctx.program.variable(v).name, this()),
            Op::StaticGet(v) => (Some(v), ctx.program.variable(v).name, false),
            Op::Getter(c) => match self.g.calls[c.index()].callee {
                Callee::Static(f) => (
                    ctx.program.function(f).variable,
                    ctx.program.function(f).name,
                    false,
                ),
                Callee::Instance(f) => (
                    crate::proven_array::getter_variable(ctx, f),
                    ctx.program.function(f).name,
                    this() && crate::proven_array::getter_reads_own_field(ctx, f),
                ),
                _ => return false,
            },
            _ => return false,
        };
        if !variable.is_some_and(|v| crate::proven_array::variable_exact(ctx, v)) {
            return false;
        }
        if array.has_no_params() {
            let element = match &array {
                Ty::Iface { args, .. } => args.first(),
                _ => None,
            };
            return crate::proven_array::list_element(ctx, &lt.non_null())
                .is_some_and(|at_add| element == Some(&at_add));
        }
        own && ctx
            .lookup_member(
                &ctx.ty_of(self.g.node(self.g.unchecked(self.g.node(get).inputs[0])).ty),
                self.e.name(name),
                false,
                self.e.lib,
            )
            .is_some_and(|m| ctx.member_ty(&m).non_null() == lt.non_null())
    }

    /// The type of `n` as an array, when it reads a variable that only ever has
    /// one (`crate::proven_array`). A lazy variable is read through its getter.
    fn array(&self, n: NodeId) -> Option<Ty> {
        let v = match self.g.op(self.g.unchecked(n)) {
            Op::FieldGet(v) | Op::StaticGet(v) => v,
            Op::Getter(c) => {
                let call = &self.g.calls[c.index()];
                match call.callee {
                    Callee::Static(f) => self.host.ctx.program.function(f).variable?,
                    Callee::Instance(f) => {
                        let r = self.g.unchecked(self.g.node(self.g.unchecked(n)).inputs[0]);
                        let recv = self.host.ctx.ty_of(call.input_types[0]);
                        return (self.e).proven_array_getter(f, &recv, self.g.op(r) == Op::This);
                    }
                    _ => return None,
                }
            }
            _ => return None,
        };
        self.e.proven_array_variable(v, true)
    }

    fn static_(&mut self, f: dartforge_elements::model::VariableId) -> Written<String> {
        let ctx = self.host.ctx;
        let v = ctx.program.variable(f);
        if v.external || ctx.is_js_var(f) || v.class.is_some_and(|c| ctx.is_js_class(c)) {
            return refuse("ssa: static of JavaScript");
        }
        if let Some(extension) = v.extension {
            return Ok(self.e.extension_field_ref(extension, f));
        }
        Ok(match v.class {
            Some(c) => self
                .e
                .static_ref(c, self.e.name(v.name), MemberKind::Field(f)),
            None => {
                self.e
                    .element_ref(Element::Variable(f))
                    .ok_or(Refusal("ssa: static"))?
                    .0
            }
        })
    }

    fn call(&mut self, n: NodeId, call: &Call, texts: Vec<Js>) -> Written<Js> {
        let ctx = self.host.ctx;
        let node = self.g.node(n);
        if let Callee::Value = call.callee {
            let f = ctx.ty_of(call.input_types[0]);
            if !matches!(
                f,
                Ty::Fn {
                    nullable: false,
                    ..
                }
            ) {
                return refuse("ssa: call of a value");
            }
            // `o.f(x)` of an object of JavaScript calls `f` on `o`, which the
            // graph does not tell from `(o.f)(x)`.
            if let Op::Getter(c) = self.g.op(node.inputs[0])
                && let Some(getter) = self.g.calls[c.index()].callee.function()
                && (ctx.is_js_member(getter)
                    || (ctx.program.function(getter).class).is_some_and(|c| ctx.is_js_class(c)))
            {
                return refuse("ssa: call of a member of JavaScript");
            }
            let mut texts = texts.into_iter();
            let f = texts.next().ok_or(Refusal("ssa: callee"))?;
            let args = self.arguments(call, texts);
            let f = self.e.called_value(f);
            return Ok(Js::prim(format!("{}({args})", f.at(P_PRIMARY))));
        }
        let f = call.callee.function().ok_or(Refusal("ssa: callee"))?;
        let element = ctx.program.function(f);
        let name = self.e.name(element.name);
        if let Callee::Constructor(_) = call.callee {
            let class = element.class.ok_or(Refusal("ssa: constructor"))?;
            let created = ctx.ty_of(node.ty);
            if element.factory
                || !super::host::written_in_dart(ctx, f)
                || created.class() != Some(class)
                || created.is_nullable()
                || ctx.program.class(class).kind != ClassKind::Class
            {
                if super::why() {
                    eprintln!("ssa: object of {created:?}");
                }
                return refuse("ssa: object creation");
            }
            let key = match name {
                "" | "new" => "new".to_string(),
                name => crate::body::static_member_name(name),
            };
            let mut args = self.arguments(call, texts.into_iter());
            if ctx.requires_rti(class) {
                let rti = self.e.constructor_rti(&created);
                args = if args.is_empty() {
                    rti
                } else {
                    format!("{rti}, {args}")
                };
            }
            self.e.m.note_class(class);
            return Ok(Js::prim(format!(
                "new {}.{key}({args})",
                self.e.class_ref(class)
            )));
        }
        let ty = |s: &Self, i: usize| s.ty(node.inputs[i], Some(TypeOf(call.input_types[i])));
        if let Some(op) = call.operator {
            let (lt, rt) = (ty(self, 0), ty(self, 1));
            let text = |t: &Ty| ctx.is_string(t) && !t.is_nullable();
            // `a + b` and `a * n` of a `String`.
            let string = text(&lt)
                && match op {
                    BinaryOp::Add => text(&rt),
                    BinaryOp::Mul => ctx.is_int(&rt) && !rt.is_nullable(),
                    _ => false,
                };
            // `&`, `|` and `^` of a `bool`, which evaluate both sides.
            let boolean = |t: &Ty| ctx.is_bool(t) && !t.is_nullable();
            let logical = matches!(op, BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor)
                && boolean(&lt)
                && boolean(&rt);
            if !string
                && !logical
                && (lt.is_nullable() || !ctx.is_num_like(&lt) || !ctx.is_num_like(&rt))
            {
                if super::why() {
                    eprintln!("ssa: {op:?} of {lt:?}, {rt:?}");
                }
                return refuse("ssa: operator of an object");
            }
            let [l, r]: [Js; 2] = texts.try_into().map_err(|_| Refusal("ssa: operator"))?;
            if let Some(js) = self.never_negative(op, node.inputs[0], [&l, &r], [&lt, &rt]) {
                return Ok(js);
            }
            return Ok(self.e.emit_binop_values(op, l, &lt, r, &rt, None).0);
        }
        let is_static = matches!(call.callee, Callee::Static(_));
        if !is_static && call.input_types.len() == 1 && call.types.is_empty() {
            // The helpers of the members of `Object`.
            let lt = ty(self, 0);
            if element.kind != FunctionKind::Function {
                if !lt.is_nullable() && ctx.is_num_like(&lt) {
                    match name {
                        "unary-" => {
                            return Ok(Js::new(crate::expr::negation(&texts[0]), P_UNARY));
                        }
                        "~" => {
                            // `~(-x)`, as it was always written.
                            let x = texts[0].at(P_UNARY);
                            let x = if x.starts_with('-') {
                                format!("({x})").into()
                            } else {
                                x
                            };
                            return Ok(Js::new(format!("~{x} >>> 0"), P_SHIFT));
                        }
                        _ => {}
                    }
                }
                return refuse("ssa: operator of an object");
            }
            let none = ast::Arguments {
                span: dartforge_diagnostics::Span { start: 0, end: 0 },
                type_args: Box::default(),
                args: Box::default(),
            };
            let js = self
                .e
                .emit_method_call(&texts[0], &lt, name, &none, None, false, None);
            return Ok(js.0);
        }
        if !is_static && ctx.program.library(element.library).is_sdk {
            let array = self.array(node.inputs[0]);
            let argument = (texts.len() == 2 && call.named.is_empty()).then(|| ty(self, 1));
            let lt = ty(self, 0);
            let exact = array.is_some() && self.array_element_exact(node.inputs[0], &lt);
            return self.sdk_call(call, name, f, texts, lt, (array, exact), argument);
        }
        if !super::host::ordinary(ctx, f) || element.kind != FunctionKind::Function {
            if super::why() {
                eprintln!("ssa: call of {name}");
            }
            return refuse("ssa: call of the SDK");
        }
        let mut texts = texts.into_iter();
        let callee = if is_static {
            match element.class {
                Some(c) => format!(
                    "{}{}",
                    self.e.class_ref(c),
                    js::prop_access(&crate::body::static_member_name(name))
                ),
                None => {
                    self.e
                        .element_ref(Element::Function(f))
                        .ok_or(Refusal("ssa: callee"))?
                        .0
                }
            }
        } else {
            let lt = ty(self, 0);
            let receiver = texts.next().ok_or(Refusal("ssa: receiver"))?;
            if !matches!(
                lt,
                Ty::Iface {
                    nullable: false,
                    ..
                }
            ) || ctx.lookup_member(&lt, name, false, self.e.lib).is_none()
            {
                return refuse("ssa: receiver");
            }
            let access = self.e.member_access(&lt, name, false);
            format!("{}{access}", object(&receiver))
        };
        let args = self.arguments(call, texts);
        Ok(Js::prim(format!("{callee}({args})")))
    }

    /// `x >> k` and `x % y` of an `x` that is never negative, which are the
    /// operators of JavaScript (`crate::nonnegative`). There the names of the
    /// source are followed; here the values are, through the loops too.
    fn never_negative(
        &mut self,
        op: BinaryOp,
        x: NodeId,
        [l, r]: [&Js; 2],
        [lt, rt]: [&Ty; 2],
    ) -> Option<Js> {
        let ctx = self.host.ctx;
        let int = |t: &Ty| ctx.is_int(t) && !t.is_nullable();
        if !matches!(op, BinaryOp::Shr | BinaryOp::Rem)
            || !int(lt)
            || !int(rt)
            || !crate::nonnegative::enabled()
        {
            return None;
        }
        let g = self.g;
        let kinds = self.kinds.get_or_insert_with(|| number_kinds(g))[x.index()];
        // `NaN` and the infinities give the same with both texts.
        if kinds == 0 || kinds & !kind::INT != 0 || kinds & kind::NEGATIVE != 0 {
            return None;
        }
        match op {
            BinaryOp::Shr => {
                let k = crate::expr::literal_shift(&r.code).filter(|&k| k <= 31)?;
                Some(Js::new(format!("{} >>> {k}", l.at(P_SHIFT)), P_SHIFT))
            }
            // `-0.0 % 5` is `-0` in JavaScript and `0` in Dart.
            _ if kinds & kind::MINUS_ZERO != 0 || !crate::own_sdk::certified_number_modulo(ctx) => {
                None
            }
            _ => {
                // A literal that is not positive keeps the call.
                let literal = r.code.trim_start_matches(['(', '-', ' ']);
                if literal.starts_with(|c: char| c.is_ascii_digit())
                    && crate::expr::literal_modulus(&r.code).is_none()
                {
                    return None;
                }
                Some(Js::new(
                    format!("{} % {}", l.at(P_MUL), r.at(P_MUL + 1)),
                    P_MUL,
                ))
            }
        }
    }

    /// The type arguments and the arguments of a call.
    fn arguments(&self, call: &Call, mut texts: std::vec::IntoIter<Js>) -> String {
        let ctx = self.host.ctx;
        // An object gets the type arguments of its class as its type.
        let types = match call.callee {
            Callee::Constructor(_) => &[][..],
            _ => &call.types[..],
        };
        let types = types.iter().map(|&t| self.e.rti(&ctx.ty_of(t)));
        let mut args: Vec<String> = types.collect();
        let positional = texts.len() - call.named.len();
        args.extend(texts.by_ref().take(positional).map(|t| t.into_at(P_ASSIGN)));
        let named: Vec<String> = (call.named.iter().zip(texts))
            .map(|(&n, t)| {
                let key = js::prop_key(&ctx.named_key(self.e.name(n)));
                format!("{key}: {}", t.at(P_ASSIGN))
            })
            .collect();
        if !named.is_empty() {
            args.push(format!("{{{}}}", named.join(", ")));
        }
        args.join(", ")
    }

    /// A method of a class of the SDK, with what the direct emitter writes in
    /// place of some (`emit_method_call`). `array`: the type of the receiver when
    /// it can only be a growable array, and whether its element type is the
    /// array's ([`Self::array_element_exact`]); `argument`: the type of a lone
    /// argument.
    #[allow(clippy::too_many_arguments)]
    fn sdk_call(
        &mut self,
        call: &Call,
        name: &str,
        f: FunctionElementId,
        texts: Vec<Js>,
        lt: Ty,
        (array, exact): (Option<Ty>, bool),
        argument: Option<Ty>,
    ) -> Written<Js> {
        let ctx = self.host.ctx;
        let recv = &texts[0];
        let member = ctx.lookup_member(&lt, name, false, self.e.lib);
        if !matches!(
            lt,
            Ty::Iface {
                nullable: false,
                ..
            }
        ) || !member.is_some_and(|m| {
            matches!(m.kind, MemberKind::Method(_)) && !ctx.is_js_member_kind(&m.kind)
        }) || !call.types.is_empty() && crate::own_sdk::no_reify_generic_fn(ctx, f)
            || matches!(name, "noSuchMethod" | "==")
        {
            if super::why() {
                eprintln!("ssa: call of {name}");
            }
            return refuse("ssa: call of the SDK");
        }
        let is_array = array.is_some();
        let view = array.unwrap_or_else(|| lt.clone());
        match (name, &texts[1..]) {
            ("[]", [i]) => return Ok(self.e.emit_index_get(recv, &view, i, None).0),
            ("[]=", [i, v]) => return Ok(self.e.emit_index_set_with(recv, &view, i, v, true)),
            // With parameter checks on, only into an array whose element type
            // is its own; else `JSArray.add` checks the element (JS311).
            ("add", [v]) if is_array && (exact || !self.e.checks.parameters) => {
                let (recv, v) = (object(recv), v.at(P_ASSIGN));
                return Ok(Js::prim(format!("(void {recv}.push({v}))")));
            }
            ("startsWith" | "endsWith" | "contains" | "indexOf" | "lastIndexOf", [v])
                if ctx.is_string(&lt) && argument.as_ref().is_some_and(|t| ctx.is_string(t)) =>
            {
                let method = if name == "contains" { "includes" } else { name };
                return Ok(Js::prim(format!("{}.{method}({})", object(recv), v.code)));
            }
            ("codeUnitAt", [i]) if ctx.is_string(&lt) && !self.e.checks.index_bounds => {
                return Ok(Js::prim(format!("{}.charCodeAt({})", object(recv), i.code)));
            }
            _ => {}
        }
        // A native method, by its name in JavaScript.
        let host = ctx.host_member(&lt, name, false, self.e.lib);
        let callee = match &host {
            Some((_, js)) => format!("{}{}", object(recv), js::prop_access(js)),
            None => {
                let access = self.e.member_access(&lt, name, false);
                let recv = self.e.native_receiver(recv, &lt, name, false);
                format!("{}{access}", object(&recv))
            }
        };
        let args = self.arguments(
            call,
            texts.into_iter().skip(1).collect::<Vec<_>>().into_iter(),
        );
        let value = format!("{callee}({args})");
        Ok(Js::prim(match host {
            Some((f, _)) => crate::own_sdk::native_value(ctx, f, value),
            None => value,
        }))
    }
}

/// Where control goes at the end of the text being written.
#[derive(Default)]
struct Falls {
    /// Right after each of these.
    after: Vec<NodeId>,
    /// To the next iteration of this loop.
    again: Option<NodeId>,
}

impl Falls {
    /// At the end of a region of `n`, the last node or not of a text whose end
    /// goes where `self` says.
    fn of(&self, n: NodeId, last: bool) -> Falls {
        let mut after = vec![n];
        if last {
            after.extend(&self.after);
        }
        Falls {
            after,
            again: self.again.filter(|_| last),
        }
    }
}

/// The text of `x` before `.` or `[`: a number needs parentheses (`7.k` is not
/// JavaScript).
fn object(x: &Js) -> std::borrow::Cow<'_, str> {
    if x.code.starts_with(|c: char| c.is_ascii_digit()) {
        return format!("({})", x.code).into();
    }
    x.at(P_PRIMARY)
}

fn negation(c: &Js) -> Js {
    Js::new(format!("!{}", c.at(P_UNARY)), P_UNARY)
}

/// The static type where a value is used.
#[derive(Clone, Copy)]
struct TypeOf(TypeId);

/// The variable of the `catch` of `n`: what JavaScript threw.
fn thrown(n: NodeId) -> String {
    format!("t$c{}", n.index())
}

/// Whether [`Generator::write`] has a text for the constant, wherever it is: a
/// string, a number or the name of a constant. An object is only written as its
/// declaration has it.
pub(super) fn writes(ctx: &Ctx, c: &Constant) -> bool {
    match (&c.value, c.source) {
        (
            ConstValue::Null
            | ConstValue::Bool(_)
            | ConstValue::String(_)
            | ConstValue::Int(_)
            | ConstValue::Double(_),
            _,
        ) => true,
        (_, Some((unit, e))) => {
            let ast = &ctx.program.unit(unit).ast;
            is_name(ast, e) || is_plain_list(ast, e)
        }
        (_, None) => false,
    }
}

fn is_name(ast: &ast::Ast, e: ast::ExprId) -> bool {
    matches!(
        ast.expr(e).kind,
        ExprKind::Identifier(_) | ExprKind::Property { .. }
    )
}

/// `const [...]` of literals: its text is the constant of the direct emitter and
/// names nothing of the function. Without the `const` of its own it would be a
/// new list outside the constant that it was in.
fn is_plain_list(ast: &ast::Ast, e: ast::ExprId) -> bool {
    let ExprKind::List {
        const_: true,
        elements,
        ..
    } = &ast.expr(e).kind
    else {
        return false;
    };
    elements.iter().all(|x| {
        let ast::CollectionElement::Expression(x) = x else {
            return false;
        };
        match &ast.expr(*x).kind {
            ExprKind::Int(_) | ExprKind::Double(_) | ExprKind::Bool(_) | ExprKind::Null => true,
            ExprKind::String(s) => (s.parts.iter()).all(|p| matches!(p, ast::StringPart::Text(_))),
            _ => false,
        }
    })
}
