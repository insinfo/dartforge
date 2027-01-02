//! The variables of the program when an edit changes their types (JIT reload).
//!
//! The slot of a top-level variable or static field has the type in its name, so the code
//! of each generation reads the representation that it was compiled for. Only one of the
//! slots has the value, the one whose flag is 1. Code that finds another number in the
//! flag of its slot asks the getter, or the setter, of the type it knows. The next
//! generation defines both again ([`lower`]): they convert the value of the variable that
//! the program has now, and throw a `TypeError` when it is not of the type of the code.
//!
//! At the publication `df.move_variables` takes the value to the slot of the new type. One
//! that is not of that type stays where it was: the code of the earlier generations goes
//! on with it, and the new code starts from the initializer. A later text whose type fits
//! finds it there.

use super::fn_builder::FnBuilder;
use super::rti::{CastContext, Recipe};
use crate::context::{Context, escape_str, unescape};
use crate::hir::{Constant, ICmpOp, InlinePolicy, Instruction, Module, Operand, Terminator, Type};
use dartforge_diagnostics::Span;
use dartforge_elements::model::{UnitId, VariableId, VariableRef};
use std::collections::HashMap;
use std::fmt::Write;

/// The function that the publication calls before any other code of the generation.
pub const MOVE: &str = "df.move_variables";

const LINE: &str = "; df.variable ";
const SPAN: Span = Span { start: 0, end: 0 };

/// A variable of the program with one of the types that it had in the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariableSlot {
    /// The stable path of the variable, and what the type adds to it.
    path: String,
    suffix: String,
    repr: Type,
    /// The recipe of the type.
    recipe: String,
    /// It has a value from the start: neither `late` nor with an initializer.
    started: bool,
    /// The type it had in the last generation; none of them if the variable left.
    last: bool,
}

impl VariableSlot {
    fn getter(&self) -> String {
        format!("df.{}{}", self.path, self.suffix)
    }

    fn value(&self) -> String {
        format!("dfg.{}{}", self.path, self.suffix)
    }

    fn flag(&self) -> String {
        format!("{}$ok", self.value())
    }

    fn recipe(&self) -> Recipe {
        Recipe {
            text: self.recipe.clone(),
            variables: false,
        }
    }
}

/// The representations of a variable, by the letter of the IR line.
const LETTERS: [(Type, &str); 8] = [
    (Type::I64, "i"),
    (Type::F64, "d"),
    (Type::I1, "b"),
    (Type::I8, "y"),
    (Type::Ref, "r"),
    (Type::V4F32, "f"),
    (Type::V4I32, "n"),
    (Type::V2F64, "e"),
];

/// The letter of `repr`.
pub(super) fn letter_of(repr: Type) -> Option<&'static str> {
    LETTERS.iter().find(|(t, _)| *t == repr).map(|(_, l)| *l)
}

/// The representation with the letter `letter`.
pub(super) fn type_of(letter: &str) -> Option<Type> {
    LETTERS.iter().find(|(_, l)| *l == letter).map(|(t, _)| *t)
}

/// The variables written in the IR of a generation.
pub(crate) fn of_ir(ir: &str) -> Vec<VariableSlot> {
    ir.lines()
        .filter_map(|l| {
            let mut parts = l.strip_prefix(LINE)?.split(' ');
            let path = parts.next()?.to_string();
            let suffix = parts.next()?.to_string();
            let letter = parts.next()?;
            let state = parts.next()?;
            Some(VariableSlot {
                path,
                suffix,
                repr: type_of(letter)?,
                recipe: unescape(parts.next()?)?,
                started: state.contains('s'),
                last: state.contains('l'),
            })
        })
        .collect()
}

/// Writes `slots` into the IR `out`, for the next generation ([`of_ir`]).
pub(crate) fn write(out: &mut String, slots: &[VariableSlot]) {
    for s in slots {
        let Some(letter) = letter_of(s.repr) else {
            continue;
        };
        writeln!(
            out,
            "{LINE}{} {} {letter} -{}{} {}",
            s.path,
            s.suffix,
            if s.started { "s" } else { "" },
            if s.last { "l" } else { "" },
            escape_str(&s.recipe)
        )
        .unwrap();
    }
}

/// What the type of each variable of the program adds to its path, in reloadable code. It
/// has a number first, as no name of Dart.
pub(crate) fn suffixes(ctx: &Context) -> HashMap<VariableId, String> {
    let mut all = HashMap::new();
    for (i, v) in ctx.program.variables.iter().enumerate() {
        let id = VariableId(i as u32);
        if v.const_
            || v.external
            || matches!(v.node, VariableRef::EnumConstant { .. })
            || !super::value_keys::of_program(ctx, v.library)
            || !super::is_global(ctx, id)
        {
            continue;
        }
        let ty = super::members::variable_type(ctx, id);
        let text = ctx
            .layout_type_identity(ty)
            .unwrap_or_else(|| ctx.table.format(ty, ctx.interner, ctx.program));
        all.insert(id, format!(".0t{:x}", super::closures::hash_name(&text)));
    }
    all
}

/// Whether the accesses of the function `symbol` to the variable `id` ask its flag first:
/// those of reloadable code, except the setter itself.
pub(super) fn asks(ctx: &Context, id: VariableId, symbol: &str) -> bool {
    ctx.variable_suffix(id).is_some()
        && symbol.strip_suffix("$set") != Some(super::global_symbol(ctx, id).as_str())
}

/// A variable of this generation.
struct Current {
    id: VariableId,
    unit: UnitId,
    slot: VariableSlot,
}

/// The variables of the program for the next generation, the accessors of the types that
/// they had in the earlier ones, and the function that moves the values.
pub(super) fn lower(ctx: &Context, module: &mut Module) {
    if !ctx.reloadable {
        return;
    }
    let mut current: HashMap<String, Current> = HashMap::new();
    let mut order = Vec::new();
    for i in 0..ctx.program.variables.len() {
        let id = VariableId(i as u32);
        let Some(suffix) = ctx.variable_suffix(id) else {
            continue;
        };
        let Some(unit) = ctx.program.variable(id).node.unit() else {
            continue;
        };
        let getter = super::global_symbol(ctx, id);
        let setter = format!("{getter}$set");
        let path = getter
            .strip_prefix("df.")
            .and_then(|p| p.strip_suffix(suffix));
        let Some(path) = path.map(str::to_string) else {
            continue;
        };
        let b = FnBuilder::new(ctx, unit, MOVE.to_string(), String::new(), Type::Void);
        let ty = super::members::variable_type(ctx, id);
        let slot = VariableSlot {
            path: path.clone(),
            suffix: suffix.to_string(),
            repr: b.repr(ty),
            recipe: b.type_recipe(ty).text,
            started: !ctx.program.variable(id).late && b.variable_initializer_in(id).is_none(),
            last: true,
        };
        // The next generation may define them again, with other bodies: their callers
        // keep the call and the check after it.
        for symbol in [getter, setter] {
            module
                .inline_policies
                .insert(symbol.clone(), InlinePolicy::Never);
            module.replaceable.insert(symbol);
        }
        module.variable_slots.push(slot.clone());
        if current
            .insert(slot.path.clone(), Current { id, unit, slot })
            .is_none()
        {
            order.push(path);
        }
    }

    let mut earlier: HashMap<&str, Vec<&VariableSlot>> = HashMap::new();
    for old in &ctx.previous_variables {
        earlier.entry(&old.path).or_default().push(old);
        let now = current.get(&old.path);
        if now.is_some_and(|now| now.slot.suffix == old.suffix) {
            continue;
        }
        module.variable_slots.push(VariableSlot {
            last: false,
            ..old.clone()
        });
        if let Some(now) = now {
            accessors(ctx, module, old, now);
        }
    }
    let changed: Vec<(&Current, &Vec<&VariableSlot>)> = order
        .iter()
        .filter_map(|path| Some((&current[path], earlier.get(path.as_str())?)))
        .filter(|(now, old)| {
            let same = |o: &&VariableSlot| {
                o.last && o.suffix == now.slot.suffix && (!o.started || now.slot.started)
            };
            !old.iter().any(same)
        })
        .collect();
    let Some((first, _)) = changed.first() else {
        return;
    };
    let mut b = FnBuilder::new(
        ctx,
        first.unit,
        MOVE.to_string(),
        "move".to_string(),
        Type::Void,
    );
    for (now, old) in &changed {
        b.move_variable(now, old);
    }
    b.terminate(Terminator::Return(None));
    b.finish(module);
    module.moves_variables = true;
}

/// The getter and the setter that the code compiled for `old` calls, over the variable that
/// the program has now.
fn accessors(ctx: &Context, module: &mut Module, old: &VariableSlot, now: &Current) {
    module.globals.push((now.id.0, old.repr, old.value()));
    let scalar = matches!(old.repr, Type::I64 | Type::F64 | Type::I1 | Type::I8);
    if ctx.arc_memory && scalar {
        module.dart_scalar_globals.insert(old.value());
    }
    let name = ctx
        .symbol_name(ctx.program.variable(now.id).name)
        .to_string();
    let getter = old.getter();

    let mut b = FnBuilder::new(ctx, now.unit, getter.clone(), name.clone(), old.repr);
    if ctx.arc_memory && old.repr == Type::Ref {
        b.dart_ref_returns.insert(getter.clone());
    }
    let (own, moved) = b.branch_on_flag(&old.flag());
    b.set_block(own);
    let value = b.load_slot(old);
    b.terminate(Terminator::Return(Some(value)));
    b.set_block(moved);
    let value = b.read_global(now.id, SPAN);
    if !b.is_terminated() {
        let value = b.coerce(value, Type::Ref);
        let ty = b.recipe_rti(&old.recipe());
        b.cast_rti_in(value.clone(), ty, CastContext::Implicit);
        let value = b.coerce(value, old.repr);
        b.terminate(Terminator::Return(Some(value)));
    }
    b.finish(module);

    let setter = format!("{getter}$set");
    let mut b = FnBuilder::new(ctx, now.unit, setter.clone(), name, Type::Void);
    let value = b.add_param("v".to_string(), old.repr);
    if ctx.arc_memory && scalar {
        b.dart_scalar_parameters
            .entry(setter.clone())
            .or_default()
            .insert(value);
    }
    let (own, moved) = b.branch_on_flag(&old.flag());
    b.set_block(own);
    b.store_slot(now.id, old, Operand::Val(value));
    b.terminate(Terminator::Return(None));
    b.set_block(moved);
    let value = b.coerce(Operand::Val(value), Type::Ref);
    let ty = b.recipe_rti(&now.slot.recipe());
    b.cast_rti_in(value.clone(), ty, CastContext::Implicit);
    let value = b.coerce(value, now.slot.repr);
    b.store_global(now.id, value, SPAN);
    if !b.is_terminated() {
        b.terminate(Terminator::Return(None));
    }
    b.finish(module);

    for symbol in [getter, setter] {
        module
            .inline_policies
            .insert(symbol.clone(), InlinePolicy::Never);
        module.replaceable.insert(symbol);
    }
}

impl FnBuilder<'_, '_> {
    /// Branches on the flag `symbol`: the block for 1, and the one for any other number.
    fn branch_on_flag(&mut self, symbol: &str) -> (crate::hir::BlockId, crate::hir::BlockId) {
        let flag = self.emit(
            Instruction::LoadGlobal {
                symbol: symbol.to_string(),
                ty: Type::I8,
            },
            Type::I8,
        );
        let ready = self.emit(
            Instruction::ICmp(ICmpOp::Eq, flag, Operand::Constant(Constant::Int(1))),
            Type::I1,
        );
        let (own, other) = (self.new_block(), self.new_block());
        self.terminate(Terminator::CondBranch {
            cond: ready,
            then_block: own,
            else_block: other,
        });
        (own, other)
    }

    fn store_flag(&mut self, slot: &VariableSlot, flag: i64) {
        self.emit(
            Instruction::StoreGlobal {
                symbol: slot.flag(),
                val: Operand::Constant(Constant::Int(flag)),
                ty: Type::I8,
                root: None,
            },
            Type::Void,
        );
    }

    fn load_slot(&mut self, slot: &VariableSlot) -> Operand {
        self.emit(
            Instruction::LoadGlobal {
                symbol: slot.value(),
                ty: slot.repr,
            },
            slot.repr,
        )
    }

    fn store_slot(&mut self, id: VariableId, slot: &VariableSlot, val: Operand) {
        self.emit(
            Instruction::StoreGlobal {
                symbol: slot.value(),
                val,
                ty: slot.repr,
                root: (slot.repr == Type::Ref).then_some(id.0),
            },
            Type::Void,
        );
    }

    /// The slot has no value from now on.
    fn empty_slot(&mut self, id: VariableId, slot: &VariableSlot) {
        self.store_flag(slot, 0);
        if slot.repr == Type::Ref {
            self.store_slot(id, slot, Operand::Constant(Constant::Null));
        }
    }

    /// The value of the variable goes from the slot of the type that it had in the last
    /// generation to that of `now`. A variable that was not in the last generation starts
    /// again, also for the code of the earlier ones.
    fn move_variable(&mut self, now: &Current, old: &[&VariableSlot]) {
        let Some(last) = old.iter().find(|o| o.last) else {
            for slot in old {
                if slot.suffix != now.slot.suffix {
                    self.store_flag(slot, 0);
                }
            }
            self.empty_slot(now.id, &now.slot);
            return;
        };
        if last.suffix == now.slot.suffix {
            // Without an initializer it had a value already; it has one now.
            self.store_flag(&now.slot, 1);
            return;
        }
        // The last text first. When it has no value, or one that does not fit, the value may
        // have stayed with the code of an earlier text, the most recent one first.
        let end = self.new_block();
        for slot in std::iter::once(last).chain(old.iter().filter(|o| !o.last)) {
            let (has, next) = self.branch_on_flag(&slot.flag());
            self.set_block(has);
            if slot.suffix == now.slot.suffix {
                self.terminate(Terminator::Branch(end));
            } else {
                self.move_if_it_fits(now, slot, end, next);
            }
            self.set_block(next);
        }
        // Without an initializer and never written, the value is `null`.
        if last.started {
            let stays = self.new_block();
            self.move_if_it_fits(now, last, end, stays);
            self.set_block(stays);
            self.store_flag(last, 1);
        }
        self.terminate(Terminator::Branch(end));
        self.set_block(end);
    }

    /// Takes the value of `from` to the slot of `now` and goes to `moved`, or to `stays`,
    /// without changes, when it is not of the type of `now`.
    fn move_if_it_fits(
        &mut self,
        now: &Current,
        from: &VariableSlot,
        moved: crate::hir::BlockId,
        stays: crate::hir::BlockId,
    ) {
        let value = self.load_slot(from);
        let value = self.coerce(value, Type::Ref);
        let ty = self.recipe_rti(&now.slot.recipe());
        let fits = self.test_rti(value.clone(), ty);
        let moves = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: fits,
            then_block: moves,
            else_block: stays,
        });
        self.set_block(moves);
        let value = self.coerce(value, now.slot.repr);
        self.store_slot(now.id, &now.slot, value);
        self.store_flag(&now.slot, 1);
        self.empty_slot(now.id, from);
        self.terminate(Terminator::Branch(moved));
    }
}
