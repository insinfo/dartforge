//! The constants of the program on a JIT reload.
//!
//! The slots of the globals area go from a generation to the next one, and so does
//! the value of a constant that was already read. Its text may have changed in the
//! edit: `@df.prepare_constants`, which the publication of a generation calls at the end,
//! gives the runtime the slots that the live generation already had, each one with its
//! new getter (`dartforge_refresh_constants`).

use super::{LlvmEmitter, slot_hash};
use crate::hir::{ConstantKind, ConstantSlot};
use std::fmt::Write;

const ENUM: &str = "; df.enum ";
const DELETED: &str = "; df.enum.deleted ";

/// The values of the enums that the IR of a generation declares, and those that it or
/// an earlier one deleted.
pub(crate) fn ir_enum_values(ir: &str) -> Vec<ConstantSlot> {
    ir.lines()
        .filter_map(|l| {
            let (rest, deleted) = match l.strip_prefix(DELETED) {
                Some(rest) => (rest, true),
                None => (l.strip_prefix(ENUM)?, false),
            };
            let mut p = rest.split(' ');
            let class = p.next()?.parse().ok()?;
            let value = p.next()?.to_string();
            let name = crate::context::unescape(p.next()?)?;
            Some(ConstantSlot {
                value,
                getter: String::new(),
                kind: if deleted {
                    ConstantKind::DeletedEnum { class, name }
                } else {
                    ConstantKind::Enum { class, name }
                },
            })
        })
        .collect()
}

/// Adds to the constants `slots` of a generation the enum values that the `previous`
/// one had and this one does not, and those that were already deleted.
pub(crate) fn add_deleted_values(slots: &mut Vec<ConstantSlot>, previous: Vec<ConstantSlot>) {
    for mut slot in previous {
        if let ConstantKind::Enum { class, name } = &slot.kind {
            if slots.iter().any(|s| s.value == slot.value) {
                continue;
            }
            slot.kind = ConstantKind::DeletedEnum {
                class: *class,
                name: name.clone(),
            };
        }
        if !slots.contains(&slot) {
            slots.push(slot);
        }
    }
}

impl LlvmEmitter<'_> {
    /// The enum values, for the next generation ([`ir_enum_values`]).
    pub(super) fn emit_enum_lines(&mut self) {
        for s in &self.module.constant_slots {
            let (start, class, name) = match &s.kind {
                ConstantKind::Enum { class, name } => (ENUM, class, name),
                ConstantKind::DeletedEnum { class, name } => (DELETED, class, name),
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
        let slots = &self.module.constant_slots;
        for s in slots {
            // A value that came back is a new object, in the slot of the deleted one.
            let deleted = matches!(s.kind, ConstantKind::DeletedEnum { .. });
            if deleted && slots.iter().any(|t| t.value == s.value && t != s) {
                continue;
            }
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
            };
            let getter = match &s.kind {
                ConstantKind::Scalar => "null".to_string(),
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
        self.externals.insert(
            name.to_string(),
            format!("declare void @{name}(ptr, ptr, i64)"),
        );
        writeln!(
            self.out,
            "@df.constants = private constant [{n} x {{ i64, i64, i64, ptr }}] [{}]\n\
             define void @df.prepare_constants() {{\n  %area = call ptr @df.get_area()\n  \
             call void @{name}(ptr %area, ptr @df.constants, i64 {n})\n  ret void\n}}",
            rows.join(", "),
            n = rows.len(),
        )
        .unwrap();
    }
}
