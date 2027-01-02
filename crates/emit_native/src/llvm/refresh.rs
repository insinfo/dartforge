//! The constants of the program on a JIT reload.
//!
//! The slots of the globals area go from a generation to the next one, and so does
//! the value of a constant that was already read. Its text may have changed in the
//! edit: `@df.prepare_constants`, which the publication of a generation calls at the end,
//! gives the runtime the slots that the live generation already had, each one with its
//! new getter (`dartforge_refresh_constants`). Before them, the variables that changed
//! their types move (`lower/reload_variables.rs`).

use super::{LlvmEmitter, slot_hash};
use crate::hir::{ConstantKind, ConstantSlot};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

const ENUM: &str = "; df.enum ";
const DELETED: &str = "; df.enum.deleted ";
const LEFT: &str = "; df.enum.left ";
const OBJECT: &str = "; df.constant ";

/// The constants with an object that the IR of a generation declares, and the values that
/// its enums or those of an earlier one lost.
pub(crate) fn ir_enum_values(ir: &str) -> Vec<ConstantSlot> {
    ir.lines()
        .filter_map(|l| {
            let (start, rest) = [ENUM, DELETED, LEFT, OBJECT]
                .into_iter()
                .find_map(|start| Some((start, l.strip_prefix(start)?)))?;
            let mut p = rest.split(' ');
            let class = p.next()?.parse().ok()?;
            let value = p.next()?.to_string();
            let name = crate::context::unescape(p.next()?)?;
            Some(ConstantSlot {
                value,
                getter: String::new(),
                kind: match start {
                    ENUM => ConstantKind::Enum { class, name },
                    DELETED => ConstantKind::DeletedEnum { class, name },
                    OBJECT => ConstantKind::Object,
                    _ => ConstantKind::LeftEnum { class, name },
                },
            })
        })
        .collect()
}

/// The numbers of the enum values of the earlier generations (`lower::variable_path`): a
/// value that comes back to its enum is another object, and the old code still reads the
/// old one.
#[derive(Default)]
pub struct EnumNames {
    /// The last number of each path, and whether its value was not deleted: one of an enum
    /// that left the program is the same object when the enum comes back.
    last: HashMap<String, (u32, bool)>,
}

impl EnumNames {
    /// From the values of the previous generation ([`ir_enum_values`]).
    pub(crate) fn new(previous: &[ConstantSlot]) -> Self {
        let mut last = HashMap::new();
        for slot in previous {
            let path = slot.value.strip_prefix("dfg.").unwrap_or(&slot.value);
            let Some((path, Ok(number))) =
                path.rsplit_once('.').map(|(p, n)| (p, n.parse::<u32>()))
            else {
                continue;
            };
            let live = !matches!(slot.kind, ConstantKind::DeletedEnum { .. });
            let entry = last.entry(path.to_string()).or_insert((number, live));
            *entry = (*entry).max((number, live));
        }
        Self { last }
    }

    /// The number of the enum value of path `path`: 0 for the first of that name.
    pub(crate) fn number(&self, path: &str) -> u32 {
        match self.last.get(path) {
            Some(&(n, live)) => n + u32::from(!live),
            None => 0,
        }
    }
}

/// Adds to the constants `slots` of a generation those that the `previous` one had and
/// this one does not, and the enum values that an earlier one lost. `is_enum`: the
/// program still has an enum of that class id.
pub(crate) fn add_deleted_values(
    slots: &mut Vec<ConstantSlot>,
    previous: Vec<ConstantSlot>,
    is_enum: &dyn Fn(u32) -> bool,
) {
    let present: HashSet<String> = slots.iter().map(|s| s.value.clone()).collect();
    for mut slot in previous {
        if slot.kind == ConstantKind::Object {
            if present.contains(&slot.value) {
                continue;
            }
            slot.kind = ConstantKind::Replaced;
        } else if let ConstantKind::Enum { class, name } | ConstantKind::LeftEnum { class, name } =
            &slot.kind
        {
            if present.contains(&slot.value) {
                continue;
            }
            let (class, name) = (*class, name.clone());
            slot.kind = if is_enum(class) {
                ConstantKind::DeletedEnum { class, name }
            } else {
                ConstantKind::LeftEnum { class, name }
            };
        }
        slots.push(slot);
    }
}

impl LlvmEmitter<'_> {
    /// The enum values, for the next generation ([`ir_enum_values`]).
    pub(super) fn emit_enum_lines(&mut self) {
        let object = String::from("-");
        for s in &self.module.constant_slots {
            let (start, class, name) = match &s.kind {
                ConstantKind::Enum { class, name } => (ENUM, class, name),
                ConstantKind::DeletedEnum { class, name } => (DELETED, class, name),
                ConstantKind::LeftEnum { class, name } => (LEFT, class, name),
                ConstantKind::Object => (OBJECT, &0, &object),
                _ => continue,
            };
            let name = crate::context::escape_str(name);
            writeln!(self.out, "{start}{class} {} {name}", s.value).unwrap();
        }
    }

    /// `@df.prepare_constants`, in a new generation.
    pub(super) fn emit_constant_refresh(&mut self) {
        if self.previous_area.is_none() {
            return;
        }
        let mut rows = Vec::new();
        if self.module.moves_variables {
            rows.push(format!(
                "{{ i64, i64, i64, ptr }} {{ i64 0, i64 0, i64 {}, ptr @{} }}",
                dartforge_runtime::abi::CONSTANT_VARIABLES,
                crate::lower::reload_variables::MOVE
            ));
        }
        let slots = &self.module.constant_slots;
        for s in slots {
            let slot = |name: &str| self.slot_index.get(&slot_hash(name));
            let flag = format!("{}$ok", s.value);
            // One that the live generation does not have was never read.
            let (Some(value), Some(ready)) = (slot(&s.value), slot(&flag)) else {
                continue;
            };
            let kind = match &s.kind {
                ConstantKind::Scalar => dartforge_runtime::abi::CONSTANT_SCALAR,
                ConstantKind::Object => dartforge_runtime::abi::CONSTANT_OBJECT,
                ConstantKind::Enum { .. } => dartforge_runtime::abi::CONSTANT_ENUM,
                ConstantKind::DeletedEnum { .. } => dartforge_runtime::abi::CONSTANT_DELETED,
                ConstantKind::LeftEnum { .. } => continue,
                ConstantKind::Replaced => dartforge_runtime::abi::CONSTANT_REPLACED,
            };
            let getter = match &s.kind {
                ConstantKind::Scalar | ConstantKind::Replaced => "null".to_string(),
                ConstantKind::DeletedEnum { name, .. } => {
                    // The name that the VM gives it.
                    let text = format!("Deleted enum value from {name}\0");
                    let symbol = format!("@df.deleted.{}", rows.len());
                    writeln!(
                        self.out,
                        "{symbol} = private unnamed_addr constant [{} x i8] c\"{}\"",
                        text.len(),
                        super::selectors::llvm_bytes(&text)
                    )
                    .unwrap();
                    symbol
                }
                _ => format!("@{}", s.getter),
            };
            rows.push(format!(
                "{{ i64, i64, i64, ptr }} {{ i64 {value}, i64 {ready}, i64 {kind}, ptr {getter} }}"
            ));
        }
        if rows.is_empty() {
            return;
        }
        let name = "dartforge_refresh_constants";
        writeln!(
            self.out,
            "declare void @{name}(ptr, ptr, i64)\n\
             @df.constants = private constant [{n} x {{ i64, i64, i64, ptr }}] [{}]\n\
             define void @df.prepare_constants() {{\n  %area = call ptr @df.get_area()\n  \
             call void @{name}(ptr %area, ptr @df.constants, i64 {n})\n  ret void\n}}",
            rows.join(", "),
            n = rows.len(),
        )
        .unwrap();
    }
}
