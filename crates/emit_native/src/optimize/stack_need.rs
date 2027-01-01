//! How much stack the calls that check nothing may take.
//!
//! The prologue of a function that runs Dart code compares the stack pointer with
//! a limit [`STACK_SLACK`] above the end of the stack (`llvm/mod.rs`,
//! `emit_stack_check`). Below a check that passed, that slack has to hold
//! everything that runs before the next one:
//!
//! * the frame of the function itself, which the check may not count;
//! * the functions with a check that LLVM copies into it: their check comes after
//!   the frame of the caller, which now holds theirs, is on the stack;
//! * a chain of functions that cannot throw. They check nothing, since their
//!   callers would not see a failure (`effects::do_not_throw`). No cycle of calls
//!   goes through them: a function in a cycle of direct calls throws, and so does
//!   one that calls through a selector, a closure, a dynamic or a native call, or
//!   a runtime function that may run Dart code (`effects.tsv`: `runs_dart`
//!   requires `throws`), so what they call is all in the module;
//! * the runtime, which builds the `StackOverflowError` there.
//!
//! No rule of the language limits the locals of a function, or how long a chain
//! is, so this pass does. A function over [`UNCHECKED_CHAIN`] with what it calls
//! counts as one that throws ([`mark`]): it checks the stack, and its callers
//! check it. One with a frame over [`OWN_FRAME`] gets an entry that checks the
//! room for all of it before the body takes it ([`frame`],
//! `LlvmEmitter::emit_large_frame_entry`).
//!
//! The marks are made once, before any pass drops the check after a call, and after
//! the last one that turns an indirect call into a direct one: until then the caller
//! throws, and its chain does not count the callee. The inliner then moves frames of
//! a chain into one another, which adds nothing to the chain: the bodies copied side
//! by side are never live together.

use super::operands::operands;
use crate::hir::*;
use dartforge_runtime::layout::STACK_SLACK;
use std::collections::{HashMap, HashSet};

/// The most that a chain of calls without a check may take, in bytes.
pub(super) const UNCHECKED_CHAIN: usize = 48 * 1024;
/// The largest frame that a check may leave out, in bytes.
pub(crate) const OWN_FRAME: usize = 48 * 1024;
/// The most that LLVM adds to a frame with the bodies it copies into it, in bytes.
/// It takes one, with all that was copied into that one before, up to a cost of
/// 15 000 (`LastCallToStaticBonus`, for the only call of a function) and 325 (the
/// largest threshold), at 5 for each instruction: 3 065 values of up to 24 bytes.
/// Bodies side by side share their places.
const INLINED: usize = 72 * 1024;
// What is left is for the runtime.
const _: () = assert!(UNCHECKED_CHAIN + OWN_FRAME + INLINED + 88 * 1024 <= STACK_SLACK);

/// An estimate, from above, of the frame of `func`: a place on the stack for every
/// value (LLVM may split one instruction in several), one in the frame of roots
/// for a reference, and one for each argument that a call passes in memory.
/// `DARTFORGE_STACK_REPORT=1` writes it for every function. Half of the real frames
/// measured take less than a third of it. The ones that take more than all of it
/// have [`INLINED`] bodies.
pub(crate) fn frame(func: &Function) -> usize {
    let parameters: usize = func.params.iter().map(|(_, _, ty)| value(ty)).sum();
    256 + parameters + values(func.blocks.iter().flat_map(|b| &b.instructions))
}

/// What a value of the type takes in a frame.
fn value(ty: &Type) -> usize {
    match ty {
        Type::Void => 0,
        Type::Ref => 24,
        t if t.is_vector() => 32,
        _ => 16,
    }
}

/// What the values of these instructions take in the frame of a function ([`frame`]).
pub(super) fn values<'a>(
    instructions: impl Iterator<Item = &'a (ValueId, Instruction, Type)>,
) -> usize {
    let mut bytes = 0;
    for (_, inst, ty) in instructions {
        bytes += value(ty);
        let mut arguments = 0;
        operands(inst, &mut |_| arguments += 1);
        if arguments > 2 && !matches!(inst, Instruction::Phi { .. }) {
            bytes += 8 * arguments;
        }
    }
    bytes
}

/// Marks the functions (`Module::checks_deep_stack`) that need too much stack to
/// be called without a check, themselves and what they call directly.
pub(super) fn mark(module: &mut Module) {
    let (marked, _) = measure(module, None);
    if std::env::var_os("DARTFORGE_STACK_REPORT").is_some() {
        for f in &module.functions {
            let mark = if marked.contains(&f.symbol) {
                "deep"
            } else {
                ""
            };
            eprintln!("dartforge: stack {} {} {mark}", f.symbol, frame(f));
        }
    }
    module.checks_deep_stack = marked;
}

/// The stack that each function takes, with what it calls, down to the next check,
/// after the passes that follow [`mark`]. The bodies copied into a function may take
/// its estimate over the limit, and it checks nothing for that: what counts is the
/// mark it has, and without one it takes no more than it did then, the limit.
pub(super) fn chains(module: &Module) -> HashMap<String, usize> {
    let (_, chain) = measure(module, Some(&module.checks_deep_stack));
    let symbols = module.functions.iter().map(|f| f.symbol.clone());
    symbols.zip(chain).collect()
}

/// The functions to mark, and the chain without a check from each one down. With
/// `marks`, those are the functions marked.
fn measure(module: &Module, marks: Option<&HashSet<String>>) -> (HashSet<String>, Vec<usize>) {
    let index: HashMap<&str, usize> = (module.functions.iter().enumerate())
        .map(|(k, f)| (f.symbol.as_str(), k))
        .collect();
    let edges: Vec<Vec<usize>> = (module.functions.iter())
        .map(|f| {
            (f.blocks.iter().flat_map(|b| &b.instructions))
                .filter_map(|(_, i, _)| match i {
                    Instruction::CallStatic { symbol, .. } => index.get(symbol.as_str()).copied(),
                    _ => None,
                })
                .collect()
        })
        .collect();
    // What runs without a check from each function down. A component comes after
    // those it calls; its functions, in a cycle now, are one after the other in
    // the chain that is left if a pass removes the cycle.
    let mut chain = vec![0usize; edges.len()];
    let mut marked = HashSet::new();
    for component in super::scc::components(&edges) {
        let own: usize = component.iter().map(|&k| frame(&module.functions[k])).sum();
        let below = (component.iter().flat_map(|&k| &edges[k]))
            .map(|&k| chain[k])
            .max()
            .unwrap_or(0);
        if let Some(marks) = marks {
            for k in component {
                if !marks.contains(&module.functions[k].symbol) {
                    chain[k] = (own + below).min(UNCHECKED_CHAIN);
                }
            }
        } else if own + below > UNCHECKED_CHAIN {
            // They check the stack: nothing is left for the callers to hold.
            marked.extend(
                component
                    .iter()
                    .map(|&k| module.functions[k].symbol.clone()),
            );
        } else {
            for k in component {
                chain[k] = own + below;
            }
        }
    }
    (marked, chain)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `symbol`, with `values` additions, that calls `callees`.
    fn function(symbol: &str, values: u32, callees: &[&str]) -> Function {
        let mut instructions: Vec<_> = (0..values)
            .map(|k| {
                let one = || Operand::Constant(Constant::Int(1));
                (ValueId(k), Instruction::Add(one(), one()), Type::I64)
            })
            .collect();
        for (k, callee) in callees.iter().enumerate() {
            instructions.push((
                ValueId(values + k as u32),
                Instruction::CallStatic {
                    symbol: callee.to_string(),
                    args: vec![],
                    ret_ty: Type::I64,
                },
                Type::I64,
            ));
        }
        Function {
            symbol: symbol.into(),
            name: symbol.into(),
            debug_info: None,
            params: vec![],
            return_ty: Type::I64,
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions,
                terminator: Terminator::Return(Some(Operand::Constant(Constant::Int(0)))),
            }],
        }
    }

    fn marked(functions: Vec<Function>) -> Vec<String> {
        let mut m = Module::new();
        m.functions = functions;
        mark(&mut m);
        let mut marked: Vec<_> = m.checks_deep_stack.iter().cloned().collect();
        marked.sort();
        // A marked function counts as one that throws, and so do its callers.
        let quiet = super::super::effects::do_not_throw(&m);
        assert!(marked.iter().all(|s| !quiet.contains(s)));
        marked
    }

    #[test]
    fn a_large_frame_is_marked_and_a_small_one_is_not() {
        let m = marked(vec![
            function("small", 100, &[]),
            function("large", 5000, &[]),
            function("caller", 10, &["large", "small"]),
        ]);
        assert_eq!(m, ["large"]);
    }

    #[test]
    fn a_long_chain_is_cut_where_it_gets_too_deep() {
        let names: Vec<String> = (0..100).map(|k| format!("f{k:02}")).collect();
        let functions: Vec<_> = (0..100)
            .map(|k| {
                let next: Vec<&str> = names.get(k + 1).map(String::as_str).into_iter().collect();
                function(&names[k], 100, &next)
            })
            .collect();
        let frame = frame(&functions[0]);
        let each = UNCHECKED_CHAIN / frame + 1;
        let m = marked(functions);
        assert_eq!(m.len(), 100 / each);
        // From the last function up, one in `each`.
        assert_eq!(m.last().unwrap(), &format!("f{:02}", 100 - each));
    }

    #[test]
    fn functions_side_by_side_do_not_add_up() {
        let callees: Vec<String> = (0..50).map(|k| format!("g{k:02}")).collect();
        let mut functions: Vec<_> = callees.iter().map(|g| function(g, 1000, &[])).collect();
        let names: Vec<&str> = callees.iter().map(String::as_str).collect();
        functions.push(function("caller", 10, &names));
        assert_eq!(marked(functions), [""; 0]);
    }

    #[test]
    fn a_function_that_grew_after_the_marks_still_checks_nothing() {
        let mut m = Module::new();
        m.functions = vec![
            function("large", 5000, &[]),
            function("copies", 10, &["large"]),
            function("caller", 10, &["copies"]),
        ];
        mark(&mut m);
        let before = chains(&m);
        assert_eq!(before["large"], 0);
        assert!(before["copies"] < before["caller"] && before["caller"] < 2048);
        // The inliner copies bodies into `copies`, side by side.
        m.functions[1] = function("copies", 5000, &["large"]);
        let after = chains(&m);
        assert_eq!([after["copies"], after["caller"]], [UNCHECKED_CHAIN; 2]);
    }

    #[test]
    fn a_cycle_counts_with_all_its_functions() {
        let m = marked(vec![
            function("a", 3000, &["b"]),
            function("b", 3000, &["a"]),
            function("alone", 3000, &[]),
        ]);
        assert_eq!(m, ["a", "b"]);
    }
}
