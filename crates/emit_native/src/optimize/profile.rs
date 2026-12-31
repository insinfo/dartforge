//! What the measurements of docs/ROTEIRO-OTIMIZACAO-AVANCADA.md (stage 1) need from
//! the compiler. Off unless asked for: the code of a timed run is that of the product.
//!
//! - `DARTFORGE_ESCAPE_REPORT=1`: for each object of a program class that `escape`
//!   keeps, what stops it, on stderr at compile time;
//! - `DARTFORGE_COUNT_SITES=1`: a counter at each allocation, box, call by selector or
//!   closure, and type test, which the program writes at its end (`dartforge_count_site`).

use super::operands::{largest_ids, operands, terminator_operands};
use crate::hir::*;
use std::collections::{BTreeMap, HashMap};

pub(super) fn asked(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v == "1")
}

/// The name of what `inst` is, as a reason for an object to escape through it.
fn use_of(inst: &Instruction, v: ValueId) -> String {
    let is = |o: &Operand| *o == Operand::Val(v);
    match inst {
        Instruction::CallStatic { symbol, .. } => format!("argument of {symbol}"),
        Instruction::CallSelector { selector, recv, .. } if is(recv) => {
            format!("receiver of {selector}")
        }
        Instruction::CallSelector { selector, .. } => format!("argument of selector {selector}"),
        Instruction::CallClosure { .. } | Instruction::TypedCall { .. } => "closure call".into(),
        Instruction::CallRuntime { name, args, .. }
        | Instruction::DeclaredFieldCall { name, args, .. } => {
            match (name.as_str(), args.first()) {
                ("dartforge_object_set", Some((o, _))) if !is(o) => "stored in an object".into(),
                ("dartforge_object_set" | "dartforge_object_get", _) => "unknown field".into(),
                _ => format!("runtime {name}"),
            }
        }
        Instruction::SetField { .. } => "stored in an object".into(),
        Instruction::StoreGlobal { .. } => "stored in a global".into(),
        Instruction::Phi { .. } => "phi".into(),
        Instruction::ICmp(..) => "identity".into(),
        Instruction::AllocCell { .. } | Instruction::CellSet { .. } => "captured cell".into(),
        Instruction::AllocEnv { .. }
        | Instruction::AllocClosure { .. }
        | Instruction::AllocClosureTyped { .. } => "captured".into(),
        Instruction::AllocList { .. } | Instruction::SetListElement { .. } => {
            "stored in a list".into()
        }
        Instruction::AllocRecord { .. } => "stored in a record".into(),
        Instruction::AllocObject { .. } => "stored in a new object".into(),
        _ => format!("{inst:?}").chars().take(24).collect(),
    }
}

/// Writes why each candidate of [`super::escape`] stays an object.
pub(super) fn report_escapes(module: &Module) {
    if !asked("DARTFORGE_ESCAPE_REPORT") {
        return;
    }
    let classes: HashMap<i64, &str> = (module.method_tables.iter())
        .map(|(id, name, _)| (i64::from(*id), name.as_str()))
        .collect();
    for f in &module.functions {
        let mut objects = BTreeMap::new();
        for (v, inst, _) in f.blocks.iter().flat_map(|b| &b.instructions) {
            if let Some(class) = super::escape::allocated_class(inst) {
                objects.insert(v.0, (class, Vec::new()));
            }
        }
        for b in &f.blocks {
            for (_, inst, _) in &b.instructions {
                if super::escape::access(inst).is_some_and(|o| objects.contains_key(&o.0)) {
                    // Only the value it writes may escape.
                    let mut first = true;
                    operands(inst, &mut |o| {
                        if !std::mem::take(&mut first)
                            && let Operand::Val(x) = o
                            && let Some((_, why)) = objects.get_mut(&x.0)
                        {
                            why.push("stored in an object".into());
                        }
                    });
                    continue;
                }
                operands(inst, &mut |o| {
                    if let Operand::Val(x) = o
                        && let Some((_, why)) = objects.get_mut(&x.0)
                    {
                        why.push(use_of(inst, *x));
                    }
                });
            }
            terminator_operands(&b.terminator, &mut |o| {
                if let Operand::Val(x) = o
                    && let Some((_, why)) = objects.get_mut(&x.0)
                {
                    why.push("returned".into());
                }
            });
        }
        for (v, (class, mut why)) in objects {
            why.sort();
            why.dedup();
            let name = classes.get(&class).copied().unwrap_or("?");
            let why = if why.is_empty() {
                "replaced".into()
            } else {
                why.join(" | ")
            };
            eprintln!("[escape] {} v{v} {name} ({class}): {why}", f.symbol);
        }
    }
}

/// The kind of a counted site; `None` for the others.
fn kind(inst: &Instruction) -> Option<i64> {
    Some(match inst {
        Instruction::AllocObject { .. } => 1,
        Instruction::AllocList { .. } => 2,
        Instruction::AllocRecord { .. } => 3,
        Instruction::AllocClosure { .. } | Instruction::AllocClosureTyped { .. } => 4,
        Instruction::AllocCell { .. } | Instruction::AllocEnv { .. } => 5,
        Instruction::Box {
            from: Type::I64, ..
        } => 6,
        Instruction::Box { .. } => 7,
        Instruction::Unbox { .. } => 8,
        Instruction::ConcatStrings { .. } => 9,
        Instruction::CallSelector { .. } | Instruction::CallSelectorForward { .. } => 10,
        Instruction::CallClosure { .. }
        | Instruction::CallClosureForward { .. }
        | Instruction::TypedCall { .. } => 11,
        Instruction::CallRuntime { name, .. } | Instruction::DeclaredFieldCall { name, .. } => {
            match name.as_str() {
                n if n.starts_with("dartforge_object_new") => 1,
                n if n.starts_with("dartforge_rti_e") || n.starts_with("dartforge_rti_as") => 12,
                n if n.starts_with("dartforge_rti_set") => 13,
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// Puts a counter before each site, with `DARTFORGE_COUNT_SITES=1`.
pub(super) fn count_sites(module: &mut Module) {
    if !asked("DARTFORGE_COUNT_SITES") {
        return;
    }
    for f in &mut module.functions {
        let (mut next, _) = largest_ids(f);
        for b in &mut f.blocks {
            let mut counted = Vec::with_capacity(b.instructions.len());
            for (v, inst, ty) in std::mem::take(&mut b.instructions) {
                if let Some(kind) = kind(&inst) {
                    next += 1;
                    let site = i64::from(v.0) << 8 | kind;
                    let count = Instruction::CallRuntime {
                        name: "dartforge_count_site".into(),
                        args: vec![
                            (
                                Operand::Constant(Constant::Function(f.symbol.clone())),
                                Type::I64,
                            ),
                            (Operand::Constant(Constant::Int(site)), Type::I64),
                        ],
                        ret_ty: Type::Void,
                    };
                    counted.push((ValueId(next), count, Type::Void));
                }
                counted.push((v, inst, ty));
            }
            b.instructions = counted;
        }
    }
}
