//! The safepoint of a counted loop (`FnBuilder::emit_counted_safepoint`).
//!
//! A loop that ends by itself needs no interruption, but one that allocates may
//! exceed the ceiling of the heap, and the round trip is where the program gets
//! the `OutOfMemoryError` (the runtime's `Heap::exceed_ceiling`). The lowering
//! gives every counted loop that check; here it goes away from the loops whose
//! iterations take no memory, before the inliner, the exception summary and LLVM's
//! vectorizer see it.

use super::cfg::Cfg;
use super::in_parallel;
use super::operands::replace;
use crate::hir::*;
use crate::llvm::externs::effects_of;
use std::collections::{HashMap, HashSet};

/// The read of the request in a counted loop.
const REQUEST: &str = "dartforge_pending_out_of_memory";

/// The runtime functions that allocate only the error they throw: the iteration
/// that calls one does not go on.
fn allocates_only_its_error(name: &str) -> bool {
    matches!(
        name,
        "dartforge_unbox_int"
            | "dartforge_unbox_double"
            | "dartforge_unbox_bool"
            | "dartforge_rti_as_with_context"
            | "dartforge_string_check_room"
    )
}

fn is_request(inst: &Instruction) -> bool {
    matches!(inst, Instruction::CallRuntime { name, .. } if name == REQUEST)
}

/// Whether the instruction may take memory and go on. `idle`: the functions of
/// the module that do not. A conversion the emission adds by itself (the box of a
/// scalar argument) is not seen here: the check only decides how soon the error
/// comes, never whether an allocation is served.
fn takes_memory(inst: &Instruction, idle: &HashSet<String>) -> bool {
    match inst {
        Instruction::CallStatic { symbol, .. } => !idle.contains(symbol),
        Instruction::CallRuntime { name, .. } | Instruction::DeclaredFieldCall { name, .. } => {
            let e = effects_of(name);
            (e.allocates || e.calls_dart)
                && name != "dartforge_safepoint"
                && !allocates_only_its_error(name)
        }
        Instruction::Box { from, .. } => !matches!(from, Type::I1 | Type::I8 | Type::Ref),
        Instruction::AllocObject { .. }
        | Instruction::AllocList { .. }
        | Instruction::AllocRecord { .. }
        | Instruction::AllocCell { .. }
        | Instruction::AllocEnv { .. }
        | Instruction::AllocClosure { .. }
        | Instruction::AllocClosureTyped { .. }
        | Instruction::ConcatStrings { .. }
        | Instruction::TearOff { .. }
        | Instruction::TypedCall { .. }
        | Instruction::CallInterface { .. }
        | Instruction::CallDynamic { .. }
        | Instruction::CallClosure { .. }
        | Instruction::CallClosureForward { .. }
        | Instruction::CallSelector { .. }
        | Instruction::CallSelectorForward { .. }
        | Instruction::NativeCall { .. }
        | Instruction::CompositeNativeCall { .. } => true,
        _ => false,
    }
}

/// The functions of the module that take no memory, directly or through those
/// they call: the greatest fixpoint, with a worklist (as `effects::do_not_throw`).
fn idle_functions(module: &Module) -> HashSet<String> {
    let all: HashSet<String> = module.functions.iter().map(|f| f.symbol.clone()).collect();
    let mut callers: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut queue: Vec<&str> = Vec::new();
    for f in &module.functions {
        for (_, inst, _) in f.blocks.iter().flat_map(|b| &b.instructions) {
            if let Instruction::CallStatic { symbol, .. } = inst {
                callers.entry(symbol).or_default().push(&f.symbol);
            }
        }
        if (f.blocks.iter().flat_map(|b| &b.instructions)).any(|(_, i, _)| takes_memory(i, &all)) {
            queue.push(&f.symbol);
        }
    }
    let mut busy: HashSet<&str> = HashSet::new();
    while let Some(s) = queue.pop() {
        if busy.insert(s)
            && let Some(cs) = callers.get(s)
        {
            queue.extend(cs.iter().copied());
        }
    }
    all.iter()
        .filter(|s| !busy.contains(s.as_str()))
        .cloned()
        .collect()
}

/// Removes the check from the counted loops that take no memory. Returns whether
/// one went away.
pub(super) fn remove_idle(module: &mut Module) -> bool {
    let present = |f: &Function| {
        (f.blocks.iter().flat_map(|b| &b.instructions)).any(|(_, i, _)| is_request(i))
    };
    if !module.functions.iter().any(present) {
        return false;
    }
    let idle = idle_functions(module);
    in_parallel(&mut module.functions, &|f| remove_from(f, &idle))
}

fn remove_from(func: &mut Function, idle: &HashSet<String>) -> bool {
    let requests: Vec<(usize, ValueId)> = func
        .blocks
        .iter()
        .enumerate()
        .flat_map(|(b, block)| {
            (block.instructions.iter())
                .filter(|(_, i, _)| is_request(i))
                .map(move |(v, _, _)| (b, *v))
        })
        .collect();
    if requests.is_empty() {
        return false;
    }
    let cfg = Cfg::new(func);
    let busy: Vec<bool> = func
        .blocks
        .iter()
        .map(|b| (b.instructions.iter()).any(|(_, i, _)| takes_memory(i, idle)))
        .collect();
    let gone: HashSet<ValueId> = requests
        .into_iter()
        .filter(|&(b, _)| !innermost_loop(&cfg, b).into_iter().any(|b| busy[b]))
        .map(|(_, v)| v)
        .collect();
    if gone.is_empty() {
        return false;
    }
    for b in &mut func.blocks {
        b.instructions.retain(|(v, _, _)| !gone.contains(v));
    }
    replace(func, &|v| {
        gone.contains(&v)
            .then_some(Operand::Constant(Constant::Int(0)))
    });
    true
}

/// The blocks of the innermost loop with `block`: the natural loops (one for each
/// header) are nested or apart, so it is the smallest. The block of an error that
/// leaves the loop is not one of them, and a loop around it has its own check.
/// Empty when `block` is in no loop any more.
fn innermost_loop(cfg: &Cfg, block: usize) -> Vec<usize> {
    let dominates = |h: usize, mut b: usize| {
        while b != h && b != cfg.idom[b] {
            b = cfg.idom[b];
        }
        b == h
    };
    let mut best: Option<Vec<usize>> = None;
    // The headers of the loops with `block` dominate it.
    let mut header = block;
    loop {
        let mut inside = vec![false; cfg.successors.len()];
        inside[header] = true;
        let mut stack: Vec<usize> = (cfg.predecessors[header].iter().copied())
            .filter(|&p| cfg.reachable(p) && dominates(header, p))
            .collect();
        let is_header = !stack.is_empty();
        while let Some(b) = stack.pop() {
            if !std::mem::replace(&mut inside[b], true) {
                let predecessors = cfg.predecessors[b].iter().copied();
                stack.extend(predecessors.filter(|&p| cfg.reachable(p)));
            }
        }
        if is_header && inside[block] {
            let blocks: Vec<usize> = (0..inside.len()).filter(|&b| inside[b]).collect();
            if best.as_ref().is_none_or(|b| blocks.len() < b.len()) {
                best = Some(blocks);
            }
        }
        if header == cfg.idom[header] {
            return best.unwrap_or_default();
        }
        header = cfg.idom[header];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(id: u32, instructions: Vec<Instruction>, terminator: Terminator) -> BasicBlock {
        BasicBlock {
            id: BlockId(id),
            instructions: (instructions.into_iter().enumerate())
                .map(|(i, inst)| {
                    let ty = match &inst {
                        Instruction::CallRuntime { ret_ty, .. } => *ret_ty,
                        _ => Type::Ref,
                    };
                    (ValueId(id * 10 + i as u32 + 1), inst, ty)
                })
                .collect(),
            terminator,
        }
    }

    fn request() -> Instruction {
        Instruction::CallRuntime {
            name: REQUEST.into(),
            args: vec![],
            ret_ty: Type::I8,
        }
    }

    fn object() -> Instruction {
        Instruction::AllocObject {
            class_id: 1024,
            fields: vec![],
        }
    }

    /// Two nested loops, 1 around 2, each with its request; `outer` and `inner` are
    /// what else their bodies do, and `after` what block 4 does once out of both.
    fn nested(
        outer: Option<Instruction>,
        inner: Option<Instruction>,
        after: Option<Instruction>,
    ) -> Module {
        let branch = |a: u32, b: u32| Terminator::CondBranch {
            cond: Operand::Val(ValueId(0)),
            then_block: BlockId(a),
            else_block: BlockId(b),
        };
        let body = |i: Option<Instruction>| std::iter::once(request()).chain(i).collect();
        let mut m = Module::new();
        m.functions.push(Function {
            symbol: "f".into(),
            name: "f".into(),
            debug_info: None,
            params: vec![(ValueId(0), "c".into(), Type::I1)],
            return_ty: Type::Void,
            blocks: vec![
                block(0, vec![], Terminator::Branch(BlockId(1))),
                block(1, body(outer), Terminator::Branch(BlockId(2))),
                block(2, body(inner), branch(2, 3)),
                block(3, vec![], branch(1, 4)),
                block(4, after.into_iter().collect(), Terminator::Return(None)),
            ],
        });
        m
    }

    fn requests(m: &Module) -> Vec<u32> {
        (m.functions[0].blocks.iter())
            .filter(|b| b.instructions.iter().any(|(_, i, _)| is_request(i)))
            .map(|b| b.id.0)
            .collect()
    }

    #[test]
    fn only_a_loop_that_allocates_keeps_its_request() {
        for (outer, inner, after, kept) in [
            (None, None, None, vec![]),
            (None, None, Some(object()), vec![]),
            (Some(object()), None, None, vec![1]),
            (None, Some(object()), None, vec![1, 2]),
        ] {
            let mut m = nested(outer, inner, after);
            assert_eq!(remove_idle(&mut m), kept.len() < 2);
            assert_eq!(requests(&m), kept);
        }
    }

    #[test]
    fn a_call_counts_by_what_the_callee_does() {
        let call = |symbol: &str| Instruction::CallStatic {
            symbol: symbol.into(),
            args: vec![],
            ret_ty: Type::Ref,
        };
        for (body, kept) in [
            (vec![], vec![]),
            (vec![object()], vec![1, 2]),
            (vec![call("elsewhere")], vec![1, 2]),
        ] {
            let mut m = nested(None, Some(call("g")), None);
            m.functions.push(Function {
                symbol: "g".into(),
                name: "g".into(),
                debug_info: None,
                params: vec![],
                return_ty: Type::Ref,
                blocks: vec![block(
                    0,
                    body,
                    Terminator::Return(Some(Operand::Constant(Constant::Null))),
                )],
            });
            remove_idle(&mut m);
            assert_eq!(requests(&m), kept);
        }
    }
}
