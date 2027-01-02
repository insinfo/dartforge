//! The checks of the HIR between two passes.
//!
//! LLVM verifies the module that comes out at the end, and then nobody knows which pass
//! broke it; an exception check that vanished, or a scalar where the collector expects
//! a reference, LLVM does not even see. Here each pass answers for what it leaves:
//!
//! - [`structure`]: one definition per value and per block, targets that exist, each
//!   use dominated by its definition, and the entries of each `phi`. The ARC
//!   preparation asks the same (`arc/ssa.rs`).
//! - [`edges`]: what LLVM also asks of the graph and the ARC preparation does not.
//! - [`Facts::misfits`]: places that want a reference and get something else, or the
//!   opposite. The lowering has some on purpose (a reference passed as a word), so what
//!   counts is one that the same instruction did not have before the pass. Where the
//!   place does not say what it wants (the value of a field), it may not change.
//! - [`Facts::answers`]: an exception that an instruction may leave pending and its check
//!   sent to a block is still sent there after the pass.
//! - a function whose callers stopped asking for its exception does not throw again.
//!
//! What no path reaches only answers to [`structure`]: until the cleanup takes it away, a
//! pass may leave anything there (`mem2reg` gives a vector read there the value `null`).
//!
//! All of it runs only where `derived::verifies` says so: debug builds,
//! `DARTFORGE_HIR_VERIFY=1` and the differential corpus. Otherwise a pass pays for
//! the test of an empty [`Option`].

use super::cfg::{Cfg, NONE, step, successors};
use super::effects::{instruction_throws, is_check};
use super::operands::{function_types, operand_type, operands, terminator_operands};
use crate::hir::*;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Which entries a `phi` must have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Entries {
    /// One for each predecessor, as LLVM asks.
    All,
    /// That of a predecessor which no path reaches, by the graph that [`structure`] builds
    /// itself, may be missing: `mem2reg` only visits the others. The cleanup that follows
    /// removes that block, and its own check is [`Entries::All`].
    Reached,
}

/// The problem of `f` as a graph of definitions and uses, if there is one.
///
/// In a block that no path reaches, a use only needs a definition that exists, as in LLVM.
pub(super) fn structure(f: &Function, entries: Entries) -> Result<(), String> {
    // Where each value is defined: its block and its position. A parameter has no block.
    let mut definitions: HashMap<ValueId, (Option<usize>, usize)> = HashMap::new();
    for (v, _, _) in &f.params {
        if definitions.insert(*v, (None, 0)).is_some() {
            return Err(format!("repeated v{}", v.0));
        }
    }
    let mut blocks = HashMap::new();
    for (bi, b) in f.blocks.iter().enumerate() {
        if blocks.insert(b.id, bi).is_some() {
            return Err(format!("repeated b{}", b.id.0));
        }
        let mut ordinary = false;
        for (i, (v, inst, _)) in b.instructions.iter().enumerate() {
            let phi = matches!(inst, Instruction::Phi { .. });
            if phi && ordinary {
                return Err(format!("Phi v{} after an ordinary instruction", v.0));
            }
            ordinary |= !phi;
            if definitions.insert(*v, (Some(bi), i)).is_some() {
                return Err(format!("repeated v{}", v.0));
            }
        }
    }
    for b in &f.blocks {
        for s in successors(&b.terminator) {
            if !blocks.contains_key(&s) {
                return Err(format!("b{} points to absent b{}", b.id.0, s.0));
            }
        }
    }
    let cfg = Cfg::new(f);
    let spans = spans(&cfg);
    let used = |op: &Operand, bi: usize, pos: usize| -> Result<(), String> {
        let Operand::Val(v) = op else { return Ok(()) };
        let Some(&(origin, i)) = definitions.get(v) else {
            return Err(format!("missing v{}", v.0));
        };
        let Some(origin) = origin else { return Ok(()) };
        let (from, to) = spans[origin];
        let dominates = match origin == bi {
            true => i < pos,
            false => from <= spans[bi].0 && spans[bi].0 < to,
        };
        if dominates || !cfg.reachable(bi) {
            return Ok(());
        }
        let id = f.blocks[bi].id.0;
        Err(format!("v{} does not dominate use in b{id}", v.0))
    };
    for (bi, b) in f.blocks.iter().enumerate() {
        let mut expected: Option<HashSet<usize>> = None;
        for (pos, (v, inst, _)) in b.instructions.iter().enumerate() {
            let Instruction::Phi { incoming, .. } = inst else {
                let mut result = Ok(());
                operands(inst, &mut |op| {
                    if result.is_ok() {
                        result = used(op, bi, pos);
                    }
                });
                result?;
                continue;
            };
            let expected =
                expected.get_or_insert_with(|| cfg.predecessors[bi].iter().copied().collect());
            let mut seen = HashSet::new();
            for (p, op) in incoming {
                let Some(&pi) = blocks.get(p) else {
                    return Err(format!("missing predecessor b{}", p.0));
                };
                if !expected.contains(&pi) || !seen.insert(pi) {
                    let (from, to) = (p.0, b.id.0);
                    return Err(format!("invalid Phi entry from b{from} to b{to}"));
                }
                used(op, pi, f.blocks[pi].instructions.len())?;
            }
            let covered =
                |p: &usize| seen.contains(p) || entries == Entries::Reached && !cfg.reachable(*p);
            if !expected.iter().all(covered) {
                let id = b.id.0;
                return Err(format!(
                    "Phi in b{id} does not cover the predecessors (v{})",
                    v.0
                ));
            }
        }
        let mut result = Ok(());
        terminator_operands(&b.terminator, &mut |op| {
            if result.is_ok() {
                result = used(op, bi, b.instructions.len());
            }
        });
        result?;
    }
    Ok(())
}

/// The place of each block in a walk of the dominator tree, and the first place after
/// what it dominates: one block dominates another if the place of the other is between them.
/// A block that no path reaches dominates nothing.
fn spans(cfg: &Cfg) -> Vec<(usize, usize)> {
    let children = cfg.children();
    let mut spans = vec![(NONE, 0); children.len()];
    let mut next = 0;
    let mut way = Vec::new();
    if let Some(entry) = spans.first_mut() {
        entry.0 = next;
        next += 1;
        way.push((0, 0));
    }
    while let Some((b, k)) = way.last_mut() {
        step(1);
        if let Some(&child) = children[*b].get(*k) {
            *k += 1;
            spans[child].0 = next;
            next += 1;
            way.push((child, 0));
        } else {
            spans[*b].1 = next;
            way.pop();
        }
    }
    spans
}

/// The edges that LLVM does not accept: into the entry, and two from the same block to one
/// that has a `phi`, which here has a single entry for both.
fn edges(f: &Function) -> Result<(), String> {
    let joins: HashSet<BlockId> = f
        .blocks
        .iter()
        .filter(|b| {
            matches!(
                b.instructions.first(),
                Some((_, Instruction::Phi { .. }, _))
            )
        })
        .map(|b| b.id)
        .collect();
    for b in &f.blocks {
        let mut seen = HashSet::new();
        for s in successors(&b.terminator) {
            if s == f.blocks[0].id {
                return Err(format!("b{} branches to the entry", b.id.0));
            }
            if joins.contains(&s) && !seen.insert(s) {
                let (from, to) = (b.id.0, s.0);
                return Err(format!("two edges from b{from} to the Phi of b{to}"));
            }
        }
    }
    Ok(())
}

/// What an instruction is, whatever its operands: the symbol of a direct call, the name of
/// a runtime function. A copy of it in another function is of the same kind.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Kind {
    Call(String),
    Extern(String),
    Other(std::mem::Discriminant<Instruction>),
}

impl Kind {
    fn of(inst: &Instruction) -> Kind {
        match inst {
            Instruction::CallStatic { symbol, .. } => Kind::Call(symbol.clone()),
            Instruction::CallRuntime { name, .. } | Instruction::DeclaredFieldCall { name, .. } => {
                Kind::Extern(name.clone())
            }
            _ => Kind::Other(std::mem::discriminant(inst)),
        }
    }
}

/// The place of a misfit that is the recorded type of the value, and not an operand.
const RESULT: usize = usize::MAX;

/// Visits the operands whose place holds a value, with what the place wants: a reference,
/// no reference, or `None` where the instruction does not say, and the emitter asks the
/// type of the value. Shifts, `and` and comparisons read the word of a reference, and a part
/// of `ConcatStrings` may be a text or an `int`. `locals` are the types of the `Alloca`s,
/// `parameters` which parameters of each function of the module are references.
fn places(
    inst: &Instruction,
    locals: &HashMap<ValueId, Type>,
    parameters: &HashMap<String, Vec<bool>>,
    visit: &mut dyn FnMut(&Operand, Option<bool>),
) {
    use Instruction as I;
    let mut each = |list: &[Operand], wanted| list.iter().for_each(|o| visit(o, wanted));
    let typed = |ty: &Type| Some(*ty == Type::Ref);
    match inst {
        I::Phi { incoming, ty } => incoming.iter().for_each(|(_, o)| visit(o, typed(ty))),
        I::CallRuntime { args, .. }
        | I::DeclaredFieldCall { args, .. }
        | I::TypedCall { args, .. } => args.iter().for_each(|(o, ty)| visit(o, typed(ty))),
        I::CallStatic { symbol, args, .. } => {
            let wanted = parameters.get(symbol).into_iter().flatten();
            args.iter()
                .zip(wanted)
                .for_each(|(o, r)| visit(o, Some(*r)));
        }
        I::CallSelector { recv, args, .. } => {
            each(args, Some(true));
            visit(recv, Some(true));
        }
        I::CallClosure { closure, args, .. } => {
            each(args, Some(true));
            visit(closure, Some(true));
        }
        I::CallClosureForward { closure: o, .. }
        | I::CallSelectorForward { recv: o, .. }
        | I::AllocClosure { env: o, .. }
        | I::AllocClosureTyped { env: o, .. }
        | I::EnvGet { env: o, .. }
        | I::CellGet { cell: o }
        | I::GetField { object: o, .. }
        | I::Unbox { op: o, .. }
        | I::ArcCopy { value: o }
        | I::ArcMove { value: o }
        | I::ArcDrop { value: o }
        | I::ArcStoreStrong { value: o, .. } => visit(o, Some(true)),
        I::SetField { object, value, .. }
        | I::CellSet {
            cell: object,
            value,
        } => {
            visit(object, Some(true));
            visit(value, None);
        }
        I::SetListElement { list, value, .. } => {
            visit(list, Some(true));
            visit(value, None);
        }
        I::AllocObject { fields: list, .. } | I::AllocEnv { values: list } => each(list, None),
        I::AllocList { elements } | I::AllocRecord { elements } => {
            elements.iter().for_each(|(o, _)| visit(o, None));
        }
        I::AllocCell { value } => visit(value, None),
        I::StoreGlobal { val: o, ty, .. } | I::Box { op: o, from: ty } => visit(o, typed(ty)),
        I::Store {
            ptr: Operand::Val(p),
            val,
        } => {
            if let Some(ty) = locals.get(p) {
                visit(val, typed(ty));
            }
        }
        I::Add(..)
        | I::Sub(..)
        | I::Mul(..)
        | I::SDiv(..)
        | I::SRem(..)
        | I::Neg(_)
        | I::FAdd(..)
        | I::FSub(..)
        | I::FMul(..)
        | I::FDiv(..)
        | I::FNeg(_)
        | I::FCmp(..)
        | I::IntToDouble(_)
        | I::DoubleToInt(_) => operands(inst, &mut |o| visit(o, Some(false))),
        _ => {}
    }
}

/// Who answers for the exception that an instruction may leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    /// Its check comes next, and sends the exception to this block. `None`: the branch
    /// does not have the shape that the lowering gives.
    Check(Option<BlockId>),
    /// The function ends there, and its caller asks.
    End,
    /// Nobody, right after it: the SDK externals, whose check is at the end of the statement.
    Nobody,
}

/// The [`Answer`] for instruction `i` of block `b`. The check may be in the block that
/// follows, if nothing comes before it, and the end of a statement inside a `try` asks twice
/// in a row (`lower/statements.rs`).
fn answer(f: &Function, index: &HashMap<BlockId, usize>, b: usize, i: usize) -> Answer {
    let (mut b, mut from) = (b, i + 1);
    let mut seen = HashSet::new();
    loop {
        let block = &f.blocks[b];
        let mut rest = (block.instructions[from..].iter())
            .skip_while(|(_, inst, _)| matches!(inst, Instruction::Phi { .. }))
            .peekable();
        let mut reads = Vec::new();
        while let Some((read, _, _)) = rest.next_if(|(_, inst, _)| is_check(inst)) {
            reads.push(*read);
        }
        if reads.is_empty() && rest.peek().is_some() {
            return Answer::Nobody;
        }
        if !reads.is_empty() {
            let tests = |inst: &Instruction| {
                matches!(
                    inst,
                    Instruction::ICmp(
                        ICmpOp::Ne,
                        Operand::Val(v),
                        Operand::Constant(Constant::Int(0))
                    ) if reads.contains(v)
                )
            };
            let test = rest.find(|(_, inst, _)| tests(inst)).map(|(v, _, _)| *v);
            return Answer::Check(match &block.terminator {
                Terminator::CondBranch {
                    cond: Operand::Val(v),
                    then_block,
                    else_block,
                } if Some(*v) == test && then_block != else_block => Some(*then_block),
                _ => None,
            });
        }
        match &block.terminator {
            Terminator::Return(_) | Terminator::Throw(_) | Terminator::Unreachable => {
                return Answer::End;
            }
            Terminator::CondBranch { .. } | Terminator::Switch { .. } => return Answer::Nobody,
            Terminator::Branch(next) => match index.get(next) {
                Some(&next) if seen.insert(next) => (b, from) = (next, 0),
                _ => return Answer::Nobody,
            },
        }
    }
}

/// A place that gets a reference and wants something else, or the opposite.
#[derive(Default)]
struct Misfit {
    /// The kind of the instruction; `None` for a `return`.
    kind: Option<Kind>,
    /// What the place gets; empty for [`RESULT`].
    values: Vec<Operand>,
}

/// What the rules about values compare before and after a pass, in one function. In the
/// order of the values: a defect has the same message each time. Only the blocks that a
/// path reaches, and the entries of a `phi` that come from them.
#[derive(Default)]
struct Facts {
    /// The misfits: the value of the instruction (`None`: a `return`), the operand
    /// ([`RESULT`]: the recorded type of the value), and whether a reference is what it
    /// wants. The entries of a `phi` are all operand 0.
    misfits: BTreeMap<(Option<ValueId>, usize, bool), Misfit>,
    /// The operands whose place does not say what it wants: is each one a reference?
    loose: BTreeMap<ValueId, Vec<bool>>,
    /// The instructions that may leave an exception.
    answers: BTreeMap<ValueId, (Kind, Answer)>,
    /// Does a block end by throwing?
    throws: bool,
    /// The values of the function, in every block.
    values: HashSet<ValueId>,
}

impl Facts {
    fn of(f: &Function, parameters: &HashMap<String, Vec<bool>>, quiet: &HashSet<String>) -> Facts {
        let types = function_types(f);
        let mut facts = Facts {
            values: types.keys().copied().collect(),
            ..Default::default()
        };
        let mut locals = HashMap::new();
        for (v, inst, _) in f.blocks.iter().flat_map(|b| &b.instructions) {
            if let Instruction::Alloca(ty) = inst {
                locals.insert(*v, *ty);
            }
        }
        let index = (f.blocks.iter().enumerate())
            .map(|(k, b)| (b.id, k))
            .collect();
        let reference = |o: &Operand| operand_type(o, &types) == Some(Type::Ref);
        let cfg = Cfg::new(f);
        let dead: HashSet<BlockId> = (f.blocks.iter().enumerate())
            .filter(|(k, _)| !cfg.reachable(*k))
            .map(|(_, b)| b.id)
            .collect();
        for (bi, b) in f.blocks.iter().enumerate() {
            if dead.contains(&b.id) {
                continue;
            }
            facts.throws |= matches!(b.terminator, Terminator::Throw(_));
            for (i, (v, inst, ty)) in b.instructions.iter().enumerate() {
                let phi = match inst {
                    Instruction::Phi { incoming, .. } => Some(incoming),
                    _ => None,
                };
                let mut misfit = |place, wanted, value: Option<&Operand>| {
                    let known = facts.misfits.entry((Some(*v), place, wanted)).or_default();
                    known.kind = Some(Kind::of(inst));
                    known.values.extend(value.cloned());
                };
                let mut place = 0;
                let mut loose = Vec::new();
                places(inst, &locals, parameters, &mut |o, wanted| {
                    let is = reference(o);
                    let ignored = phi.is_some_and(|entries| dead.contains(&entries[place].0));
                    match wanted {
                        Some(wanted) if wanted != is && !ignored => {
                            misfit(if phi.is_some() { 0 } else { place }, wanted, Some(o));
                        }
                        Some(_) => {}
                        None => loose.push(is),
                    }
                    place += 1;
                });
                let wanted = *ty == Type::Ref;
                let result = crate::llvm::LlvmEmitter::result_type(inst, *ty);
                if (result == Type::Ref) != wanted {
                    misfit(RESULT, wanted, None);
                }
                if !loose.is_empty() {
                    facts.loose.insert(*v, loose);
                }
                if instruction_throws(inst, quiet) {
                    let answer = answer(f, &index, bi, i);
                    facts.answers.insert(*v, (Kind::of(inst), answer));
                }
            }
            let wanted = f.return_ty == Type::Ref;
            if let Terminator::Return(Some(o)) = &b.terminator
                && f.return_ty != Type::Void
                && reference(o) != wanted
            {
                let known = facts.misfits.entry((None, 0, wanted)).or_default();
                known.values.push(o.clone());
            }
        }
        facts
    }

    /// Does an instruction of this kind have this misfit?
    fn has(&self, place: usize, wanted: bool, kind: &Option<Kind>) -> bool {
        (self.misfits.iter()).any(|((_, p, w), m)| (*p, *w, &m.kind) == (place, wanted, kind))
    }

    /// Did each of these values already go into a `phi` that wanted the same and is not in
    /// the function any more (`left`)? Without it (`simplify::join_blocks`), they go
    /// straight to where it was read.
    fn through_phi(&self, values: &[Operand], wanted: bool, left: &HashSet<ValueId>) -> bool {
        let phi = Some(Kind::Other(std::mem::discriminant(&Instruction::Phi {
            incoming: Vec::new(),
            ty: Type::Void,
        })));
        let gone = (self.misfits.iter()).filter(|((v, _, w), m)| {
            *w == wanted && m.kind == phi && v.is_some_and(|v| !left.contains(&v))
        });
        let entries: Vec<&Operand> = gone.flat_map(|(_, m)| &m.values).collect();
        !values.is_empty() && values.iter().all(|v| entries.contains(&v))
    }
}

/// What the inlining copied into a function.
#[derive(Default)]
struct Copied<'a> {
    /// The bodies.
    bodies: Vec<&'a Facts>,
    /// The calls that they replaced: a later copy may give the number of one of them to
    /// another instruction.
    calls: HashSet<ValueId>,
}

/// What the passes need to know of the module to be checked. `None` where nothing is.
pub(super) struct Watch {
    parameters: HashMap<String, Vec<bool>>,
}

/// What the copies of a round may bring to a function: the instructions of each body
/// that is copied, as it was before the round.
pub(super) struct Bodies(HashMap<String, Facts>);

fn parameters(module: &Module) -> HashMap<String, Vec<bool>> {
    (module.functions.iter())
        .map(|f| {
            let references = f.params.iter().map(|(_, _, ty)| *ty == Type::Ref);
            (f.symbol.clone(), references.collect())
        })
        .collect()
}

/// A defect of the compiler: the pass that made it, the function, the instruction that
/// defines `v`, and the problem.
fn defect(name: &str, f: &Function, v: Option<ValueId>, problem: &str) -> ! {
    let mut all = f.blocks.iter().flat_map(|b| &b.instructions);
    let at = match all.find(|(w, _, _)| Some(*w) == v) {
        Some((v, inst, ty)) => format!("v{} = {inst:?} ({ty:?}): ", v.0),
        None => String::new(),
    };
    panic!("compiler bug after {name}: {}: {at}{problem}", f.symbol)
}

impl Watch {
    /// The watch over the passes that come, if something is to be checked. `name` is what
    /// gave the module, and answers for its graphs.
    pub(super) fn start(module: &Module, name: &str) -> Option<Watch> {
        crate::derived::verifies().then(|| Watch::new(module, name))
    }

    fn new(module: &Module, name: &str) -> Watch {
        for f in module.functions.iter().filter(|f| super::valid(f)) {
            graph(f, name, Entries::All);
        }
        let parameters = parameters(module);
        Watch { parameters }
    }

    fn facts(&self, f: &Function, quiet: &HashSet<String>) -> Facts {
        Facts::of(f, &self.parameters, quiet)
    }

    /// The bodies that the inlining may copy.
    pub(super) fn bodies(
        &self,
        copies: &HashMap<String, (Function, bool)>,
        quiet: &HashSet<String>,
    ) -> Bodies {
        let facts = |(s, (f, _)): (&String, &(Function, bool))| (s.clone(), self.facts(f, quiet));
        Bodies(copies.iter().map(facts).collect())
    }

    /// Checks what a pass left in `f`, which was `before`.
    fn check(
        &self,
        f: &Function,
        (name, entries): (&str, Entries),
        before: &Facts,
        copied: &Copied,
        quiet: &HashSet<String>,
    ) -> Facts {
        graph(f, name, entries);
        let now = self.facts(f, quiet);
        let new = |v: &ValueId| !before.values.contains(v) || copied.calls.contains(v);
        for (key @ &(v, place, wanted), Misfit { kind, values }) in &now.misfits {
            // A new value may be a copy of another of the function (the turns of a loop).
            let known = match v.is_some_and(|v| new(&v)) {
                true => {
                    before.has(place, wanted, kind)
                        || (copied.bodies.iter()).any(|b| b.has(place, wanted, kind))
                }
                false => before.misfits.contains_key(key),
            };
            if !known && !before.through_phi(values, wanted, &now.values) {
                defect(name, f, v, &misfit(v, place, wanted));
            }
        }
        for (v, now) in now.loose.iter().filter(|(v, _)| !new(v)) {
            let Some(was) = before.loose.get(v).filter(|was| was.len() == now.len()) else {
                continue;
            };
            if let Some(k) = was.iter().zip(now).position(|(was, now)| was != now) {
                let problem = match was[k] {
                    true => "was a reference",
                    false => "was no reference",
                };
                defect(name, f, Some(*v), &format!("value {k} {problem}"));
            }
        }
        for (v, (_, now)) in now.answers.iter().filter(|(v, _)| !new(v)) {
            let Some((_, was)) = before.answers.get(v) else {
                continue;
            };
            let problem = match (*was, *now) {
                (Answer::Nobody, _) => continue,
                (was, now) if was == now => continue,
                (Answer::Check(None) | Answer::End, Answer::Check(_)) => continue,
                (Answer::Check(_), Answer::Check(_)) => "its exception goes to another block",
                _ => "its exception check is gone",
            };
            defect(name, f, Some(*v), problem);
        }
        if quiet.contains(&f.symbol) {
            let throws = now.answers.keys().next().copied();
            if throws.is_some() || now.throws {
                let problem = "it throws, and its callers do not ask";
                defect(name, f, throws, problem);
            }
        }
        now
    }
}

fn misfit(v: Option<ValueId>, place: usize, wanted: bool) -> String {
    let place = match (v, place) {
        (None, _) => "a return".to_string(),
        (_, RESULT) => "the result".to_string(),
        _ => format!("operand {place}"),
    };
    match wanted {
        true => format!("{place} wants a reference"),
        false => format!("{place} wants no reference"),
    }
}

fn graph(f: &Function, name: &str, entries: Entries) {
    if let Err(problem) = structure(f, entries).and_then(|()| edges(f)) {
        defect(name, f, None, &problem);
    }
}

/// Runs a pass over `f` and checks what it left. The calls to `quiet` need no check.
pub(super) fn pass<T>(
    watch: Option<&Watch>,
    f: &mut Function,
    name: (&str, Entries),
    quiet: &HashSet<String>,
    run: impl FnOnce(&mut Function) -> T,
) -> T {
    let Some(watch) = watch else { return run(f) };
    let before = watch.facts(f, quiet);
    let result = run(f);
    watch.check(f, name, &before, &Copied::default(), quiet);
    result
}

/// Runs the inlining over `f`, which says which calls it replaced, each with the function
/// that it called, and checks what it left. An
/// instruction that a copy brought has the misfits of one of the bodies, and nobody
/// answers for its exception only if that was so in the body, or if the body ended there
/// and nobody answered for the call that the copy replaced.
pub(super) fn inlining(
    watch: Option<(&Watch, &Bodies)>,
    f: &mut Function,
    quiet: &HashSet<String>,
    run: impl FnOnce(&mut Function) -> Vec<(ValueId, String)>,
) -> Vec<(ValueId, String)> {
    let Some((watch, Bodies(bodies))) = watch else {
        return run(f);
    };
    let before = watch.facts(f, quiet);
    let replaced = run(f);
    let of: HashMap<&String, &Facts> = (replaced.iter())
        .filter_map(|(_, s)| bodies.get_key_value(s))
        .collect();
    let copied = Copied {
        bodies: of.values().copied().collect(),
        calls: replaced.iter().map(|(v, _)| *v).collect(),
    };
    let name = ("inlining", Entries::All);
    let now = watch.check(f, name, &before, &copied, quiet);
    // The kinds that nobody answers for: those of the function and of the bodies, and, for
    // as long as one of them is a call that was copied, what ended that body.
    let kinds = |facts: &Facts, which: Answer| -> Vec<Kind> {
        let chosen = facts.answers.values().filter(|(_, a)| *a == which);
        chosen.map(|(kind, _)| kind.clone()).collect()
    };
    let mut open: HashSet<Kind> = HashSet::new();
    let mut more = kinds(&before, Answer::Nobody);
    for body in &copied.bodies {
        more.extend(kinds(body, Answer::Nobody));
    }
    while let Some(kind) = more.pop() {
        if let Kind::Call(s) = &kind
            && !open.contains(&kind)
            && let Some(body) = of.get(s)
        {
            more.extend(kinds(body, Answer::End));
        }
        open.insert(kind);
    }
    for (v, (kind, answer)) in &now.answers {
        let new = !before.values.contains(v) || copied.calls.contains(v);
        if new && *answer == Answer::Nobody && !open.contains(kind) {
            defect(name.0, f, Some(*v), "a copy without an exception check");
        }
    }
    replaced
}

/// Runs a pass over the module and checks what it left in each function.
pub(super) fn module_pass<T>(
    watch: &mut Option<Watch>,
    module: &mut Module,
    name: (&str, Entries),
    quiet: &HashSet<String>,
    run: impl FnOnce(&mut Module) -> T,
) -> T {
    let Some(watch) = watch else {
        return run(module);
    };
    let before: HashMap<String, Facts> = (module.functions.iter())
        .map(|f| (f.symbol.clone(), watch.facts(f, quiet)))
        .collect();
    let result = run(module);
    watch.parameters = parameters(module);
    for f in module.functions.iter().filter(|f| super::valid(f)) {
        match before.get(&f.symbol) {
            Some(before) => {
                watch.check(f, name, before, &Copied::default(), quiet);
            }
            // A specialized copy is new: its graph alone.
            None => graph(f, name.0, name.1),
        }
    }
    result
}

/// Runs a step outside the passes of this folder that changes the functions of the
/// module, and checks it as one.
pub(crate) fn around<T>(module: &mut Module, name: &str, run: impl FnOnce(&mut Module) -> T) -> T {
    let mut watch = Watch::start(module, &format!("what comes before {name}"));
    let none = HashSet::new();
    module_pass(&mut watch, module, (name, Entries::All), &none, run)
}

/// Checks the graph of every function after a step outside the passes of this folder.
pub(crate) fn after(module: &Module, name: &str) {
    if crate::derived::verifies() {
        for f in module.functions.iter().filter(|f| super::valid(f)) {
            graph(f, name, Entries::All);
        }
    }
}

#[cfg(test)]
mod tests;
