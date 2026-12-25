//! What is written and never read.
//!
//! * A static variable that no function of the program reads keeps nothing the
//!   program can see: its writes go away ([`remove_unread_globals`]), as in the
//!   tree shaking of the Dart AOT. Only the write goes: what computes the value,
//!   with its effects and its type checks, are other instructions. The value and
//!   the flag of its initialization are judged apart: the second write to a
//!   `late final` reads the flag, whose writes then stay.
//! * An object whose only uses are the writes that fill it in is not observable:
//!   it goes away with them ([`remove_unread_objects`]).
//!
//! `sink = [i]` in a loop, with `sink` never read, then costs nothing.

use super::operands::{operands, terminator_operands};
use super::simplify;
use crate::hir::*;
use std::collections::{HashMap, HashSet};

/// Removes the writes to those of `candidates` that the program never reads.
/// `candidates` are the static variables of the libraries the module has whole,
/// without the ones something else may read (`@pragma('vm:entry-point')`): a
/// variable of the SDK, compiled apart, is not one. Only for a whole program
/// with no later generation: every function that can name the variable is in the
/// module, and any instruction with its name that is not a plain write counts as
/// a read. What the variable alone kept alive may then be collected (seen by a
/// `WeakReference` or a `Finalizer`), as in the Dart AOT.
pub(crate) fn remove_unread_globals(module: &mut Module, candidates: &HashSet<String>) -> bool {
    let mut read: HashSet<&str> = HashSet::new();
    for (_, inst, _) in (module.functions.iter())
        .flat_map(|f| &f.blocks)
        .flat_map(|b| &b.instructions)
    {
        match inst {
            Instruction::LoadGlobal { symbol, .. }
            | Instruction::ArcLoadStrong {
                slot: StrongSlot::Global { symbol },
            }
            | Instruction::ArcStoreStrong {
                slot: StrongSlot::Global { symbol },
                ..
            } => {
                read.insert(symbol);
            }
            // The storage by address: any variable may be read through it.
            Instruction::CallRuntime { name, .. }
            | Instruction::CallStatic { symbol: name, .. }
                if name.starts_with("dartforge_globals_area") =>
            {
                return false;
            }
            _ => {}
        }
    }
    let unread: HashSet<String> = (candidates.iter())
        .flat_map(|symbol| [symbol.clone(), format!("{symbol}$ok")])
        .filter(|s| !read.contains(s.as_str()))
        .collect();
    let mut changed = false;
    for block in module.functions.iter_mut().flat_map(|f| &mut f.blocks) {
        block.instructions.retain(|(_, inst, _)| {
            let remove =
                matches!(inst, Instruction::StoreGlobal { symbol, .. } if unread.contains(symbol));
            changed |= remove;
            !remove
        });
    }
    changed
}

/// Whether `inst` makes an object and does nothing else.
fn makes(inst: &Instruction) -> bool {
    match inst {
        Instruction::AllocObject { class_id, .. } => {
            *class_id != crate::lower::async_sm::ASYNC_FRAME_ID
        }
        Instruction::AllocList { .. }
        | Instruction::AllocRecord { .. }
        | Instruction::AllocCell { .. }
        | Instruction::AllocEnv { .. }
        | Instruction::AllocClosure { .. }
        | Instruction::AllocClosureTyped { .. } => true,
        Instruction::CallRuntime { name, .. } | Instruction::DeclaredFieldCall { name, .. } => {
            name == "dartforge_object_new"
        }
        _ => false,
    }
}

/// The object that `inst` writes into, when a write into it is all it does.
fn fills(inst: &Instruction) -> Option<ValueId> {
    let object = match inst {
        Instruction::SetField { object, .. } => object,
        Instruction::CallRuntime { name, args, .. }
        | Instruction::DeclaredFieldCall { name, args, .. }
            if matches!(name.as_str(), "dartforge_object_set" | "dartforge_rti_set") =>
        {
            &args.first()?.0
        }
        _ => return None,
    };
    match object {
        Operand::Val(v) => Some(*v),
        Operand::Constant(_) => None,
    }
}

/// Whether the result of `inst`, if nobody uses it, is all there is to it: the
/// type of an object, read from a cache that is filled in on the first use.
fn only_a_type(inst: &Instruction) -> bool {
    match inst {
        Instruction::LoadGlobal { .. } => true,
        Instruction::CallStatic { symbol, args, .. } => {
            args.is_empty() && symbol.starts_with("df.rti.")
        }
        _ => false,
    }
}

/// Removes the objects of `func` that are only filled in, and what was computed
/// for them. Returns whether anything changed.
pub(super) fn remove_unread_objects(func: &mut Function) -> bool {
    let made = |f: &Function| -> HashSet<ValueId> {
        (f.blocks.iter().flat_map(|b| &b.instructions))
            .filter(|(_, i, _)| makes(i))
            .map(|(v, _, _)| *v)
            .collect()
    };
    let mut changed = false;
    loop {
        let mut unread = made(func);
        if unread.is_empty() {
            return changed;
        }
        // An object in a field of another one goes when that one goes: the next
        // round.
        let mut used: HashMap<ValueId, usize> = HashMap::new();
        for block in &func.blocks {
            for (v, inst, _) in &block.instructions {
                let filled = fills(inst);
                let mut first = true;
                operands(inst, &mut |o| {
                    if let Operand::Val(x) = o
                        && x != v
                    {
                        if filled == Some(*x) && std::mem::take(&mut first) {
                            return;
                        }
                        *used.entry(*x).or_default() += 1;
                    }
                });
            }
            terminator_operands(&block.terminator, &mut |o| {
                if let Operand::Val(x) = o {
                    *used.entry(*x).or_default() += 1;
                }
            });
        }
        unread.retain(|v| !used.contains_key(v));
        let mut removed = false;
        for block in &mut func.blocks {
            block.instructions.retain(|(v, inst, _)| {
                let remove = unread.contains(v)
                    || fills(inst).is_some_and(|o| unread.contains(&o))
                    || only_a_type(inst) && changed && !used.contains_key(v);
                removed |= remove;
                !remove
            });
        }
        if !removed {
            return changed;
        }
        changed = true;
        simplify::remove_dead(func);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(name: &str, args: Vec<Operand>, ret_ty: Type) -> Instruction {
        let args = args.into_iter().map(|a| (a, Type::Ref)).collect();
        let name = name.into();
        Instruction::CallRuntime { name, args, ret_ty }
    }

    fn val(v: u32) -> Operand {
        Operand::Val(ValueId(v))
    }

    fn function(instructions: Vec<Instruction>, result: Option<Operand>) -> Function {
        Function {
            symbol: "f".into(),
            name: "f".into(),
            debug_info: None,
            params: vec![(ValueId(0), "x".into(), Type::Ref)],
            return_ty: Type::Ref,
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: (instructions.into_iter().enumerate())
                    .map(|(k, i)| (ValueId(k as u32 + 1), i, Type::Ref))
                    .collect(),
                terminator: Terminator::Return(result),
            }],
        }
    }

    fn list(element: Operand) -> Instruction {
        Instruction::AllocList {
            elements: vec![(element, 0)],
        }
    }

    fn left(mut f: Function) -> Vec<u32> {
        remove_unread_objects(&mut f);
        (f.blocks[0].instructions.iter()).map(|i| i.0.0).collect()
    }

    #[test]
    fn an_object_only_filled_in_goes_away_with_what_fills_it() {
        let rti = Instruction::CallStatic {
            symbol: "df.rti.0.m".into(),
            args: Vec::new(),
            ret_ty: Type::I64,
        };
        let set = |o: u32, x: u32| call("dartforge_rti_set", vec![val(o), val(x)], Type::Void);
        let all = |last: Option<Operand>| {
            // A list inside another one.
            let body = vec![
                rti.clone(),
                list(val(0)),
                set(2, 1),
                list(val(2)),
                set(4, 1),
            ];
            left(function(body, last))
        };
        assert_eq!(all(None), Vec::<u32>::new());
        assert_eq!(all(Some(val(4))), [1, 2, 3, 4, 5]);
        assert_eq!(all(Some(val(2))), [1, 2, 3]);
    }

    #[test]
    fn an_object_written_into_another_or_read_stays() {
        let set = |o: u32, x: u32| Instruction::SetField {
            object: val(o),
            index: 0,
            value: val(x),
        };
        assert_eq!(left(function(vec![list(val(0)), set(0, 1)], None)), [1, 2]);
        // Into itself: a use of the value.
        assert_eq!(left(function(vec![list(val(0)), set(1, 1)], None)), [1, 2]);
        // Its length, a `throw`, a call, a closure somebody looks at.
        for read in ["dartforge_list_length", "dartforge_throw"] {
            let read = call(read, vec![val(1)], Type::I64);
            assert_eq!(left(function(vec![list(val(0)), read], None)), [1, 2]);
        }
        let called = Instruction::CallStatic {
            symbol: "g".into(),
            args: vec![val(1)],
            ret_ty: Type::Void,
        };
        assert_eq!(left(function(vec![list(val(0)), called], None)), [1, 2]);
        let cell = Instruction::AllocCell { value: val(1) };
        let body = vec![list(val(0)), cell];
        assert_eq!(left(function(body.clone(), Some(val(2)))), [1, 2]);
        assert_eq!(left(function(body, None)), Vec::<u32>::new());
    }

    #[test]
    fn only_a_global_that_is_never_read_loses_its_writes() {
        let store = |symbol: &str| Instruction::StoreGlobal {
            symbol: symbol.into(),
            val: val(0),
            ty: Type::Ref,
            root: Some(1),
        };
        let load = |symbol: &str| Instruction::LoadGlobal {
            symbol: symbol.into(),
            ty: Type::Ref,
        };
        let mut module = Module {
            functions: vec![
                function(
                    vec![
                        store("a"),
                        store("a$ok"),
                        store("b"),
                        store("b$ok"),
                        store("c"),
                        store("e"),
                        store("late"),
                        store("late$ok"),
                    ],
                    None,
                ),
                // The second write to a `late final` looks at the flag.
                function(vec![load("b"), load("late$ok")], None),
            ],
            ..Default::default()
        };
        // `c` and `e` are of the SDK or read from outside.
        let candidates = HashSet::from(["a", "b", "late"].map(str::to_string));
        assert!(remove_unread_globals(&mut module, &candidates));
        let left: Vec<u32> = (module.functions[0].blocks[0].instructions.iter())
            .map(|i| i.0.0)
            .collect();
        assert_eq!(left, [3, 5, 6, 8]);
        assert!(!remove_unread_globals(&mut module, &candidates));
    }
}
