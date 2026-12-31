//! What the closed world does not reach is lowered only when something cites it
//! (docs/NATIVO-PROJETOS-REAIS.md, cause C7).
//!
//! The world says which functions of the program `main` reaches. The others
//! used to be lowered anyway — a body that throws for a function, the whole body
//! for a constructor, a getter and a setter for a global —, because a symbol may
//! still be cited: by the direct call of a dead branch the world skipped, by the
//! default value of an abstract member… In a large server that was six functions
//! out of seven, made to be removed by `pruning::prune_hir` right after. Here
//! they wait: the live functions are lowered, the symbols they cite are looked
//! up among the waiting ones, and these are lowered in turn until nothing new is
//! cited. A symbol nobody cites never exists.
//!
//! The list of what is cited only has to be complete, never minimal: a missing
//! citation is an undefined symbol for the linker, not a wrong program.

use crate::context::Context;
use crate::hir::{Constant, Function, Instruction, Module, Operand, StrongSlot};
use dartforge_elements::model::{FunctionElementId, VariableId};
use std::collections::{HashMap, HashSet};

/// A declaration waiting for a citation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Item {
    Function(usize),
    /// The getter of a `late` instance field with an initializer.
    LateGetter(VariableId),
    /// The getter, the setter and the storage of a global.
    Global(VariableId),
}

/// The declarations not lowered yet, by each symbol they define.
#[derive(Default)]
pub struct Waiting(HashMap<String, Item>);

/// Function `f` waits for a citation: the world does not reach it.
pub fn function_waits(ctx: &Context, f: usize) -> bool {
    let Some(world) = &ctx.world else {
        return false;
    };
    let function = &ctx.program.functions[f];
    // An implicit accessor has no function of its own (its adapters are those of
    // the field).
    function.variable.is_none()
        && !ctx.program.library(function.library).is_sdk
        && ctx.entry_main != Some(f)
        && !world.is_live_function(FunctionElementId(f as u32))
}

/// Global `v` waits for a citation: the world does not reach it.
pub fn global_waits(ctx: &Context, v: VariableId) -> bool {
    ctx.world.as_ref().is_some_and(|world| {
        let variable = &ctx.program.variables[v.0 as usize];
        !ctx.program.library(variable.library).is_sdk && !world.is_live_variable(v)
    })
}

impl Waiting {
    pub fn function(&mut self, ctx: &Context, f: usize) {
        for application in 1..=super::members::applications_of(ctx, f) {
            let symbol = super::members::application_symbol(ctx, f, application);
            self.0.insert(symbol, Item::Function(f));
        }
    }

    pub fn global(&mut self, ctx: &Context, v: VariableId) {
        let getter = super::global_symbol(ctx, v);
        self.0.insert(format!("{getter}$set"), Item::Global(v));
        self.0.insert(getter, Item::Global(v));
        self.0
            .insert(super::global_value_symbol(ctx, v), Item::Global(v));
    }

    pub fn late_getter(&mut self, ctx: &Context, v: VariableId, application: Option<usize>) {
        let symbol = super::late_field_getter_symbol(ctx, v, application);
        self.0.insert(symbol, Item::LateGetter(v));
    }

    /// The declaration that defines `symbol`, or the one `symbol` was derived
    /// from (`<function>$ent`, a copy of a mixin member).
    fn owner(&self, symbol: &str) -> Option<Item> {
        let mut name = symbol;
        loop {
            if let Some(&item) = self.0.get(name) {
                return Some(item);
            }
            name = &name[..name.rfind('$')?];
        }
    }

    /// Lowers into `module` everything it cites, directly or not, and removes it
    /// from the waiting declarations.
    pub fn lower_cited(&mut self, ctx: &Context, module: &mut Module) {
        if self.0.is_empty() {
            return;
        }
        let mut taken: HashSet<Item> = HashSet::new();
        let mut found: Vec<Item> = Vec::new();
        cited_by_module(module, &mut |symbol| {
            found.extend(self.owner(symbol).filter(|item| taken.insert(*item)));
        });
        for f in &module.functions {
            cited_by_function(f, &mut |symbol| {
                found.extend(self.owner(symbol).filter(|item| taken.insert(*item)));
            });
        }
        let mut defined: HashSet<String> = HashSet::new();
        if !found.is_empty() {
            defined.extend(module.functions.iter().map(|f| f.symbol.clone()));
        }
        while !found.is_empty() {
            // The order of the elements, not that of the citations.
            found.sort_unstable();
            let first = module.functions.len();
            let functions: Vec<usize> = found
                .iter()
                .filter_map(|item| match item {
                    Item::Function(f) => Some(*f),
                    _ => None,
                })
                .collect();
            super::lower_functions(ctx, module, &functions);
            for item in std::mem::take(&mut found) {
                match item {
                    Item::Function(_) => {}
                    Item::LateGetter(v) => super::lower_late_field_getters(ctx, module, v),
                    Item::Global(v) => super::lower_one_global(ctx, module, v),
                }
            }
            // Two functions that take the same tear-off generate the same entry.
            let mut position = 0;
            module.functions.retain(|f| {
                position += 1;
                position <= first || defined.insert(f.symbol.clone())
            });
            for f in &module.functions[first..] {
                cited_by_function(f, &mut |symbol| {
                    found.extend(self.owner(symbol).filter(|item| taken.insert(*item)));
                });
            }
        }
        self.0.retain(|_, item| !taken.contains(item));
    }
}

/// The symbols the tables of the module cite, outside the functions.
fn cited_by_module(module: &Module, cite: &mut dyn FnMut(&str)) {
    for class in &module.classes {
        class.to_string_symbol.iter().for_each(|s| cite(s));
        class.vtable.iter().for_each(|(_, s)| cite(s));
    }
    for (_, _, entries) in &module.method_tables {
        entries.iter().for_each(|(_, s)| cite(s));
    }
    module.ffi_trampolines.iter().for_each(|(_, s)| cite(s));
    module.ffi_callbacks.iter().for_each(|c| cite(&c.body));
    module.helpers.iter().for_each(|(_, s)| cite(s));
    module.guarded_helpers.iter().for_each(|(_, s, _)| cite(s));
    module.source_roots.iter().for_each(|s| cite(s));
    module
        .stack_trace_tearoffs
        .iter()
        .for_each(|(s, _)| cite(s));
    module.simple_enum_constants.values().for_each(|c| {
        cite(&c.getter);
        cite(&c.global);
    });
    for symbol in [&module.entry_symbol, &module.call_dart, &module.start_rti] {
        symbol.iter().for_each(|s| cite(s));
    }
}

/// The symbols function `f` cites.
fn cited_by_function(f: &Function, cite: &mut dyn FnMut(&str)) {
    let constants = |o: &Operand, cite: &mut dyn FnMut(&str)| {
        if let Operand::Constant(Constant::Function(s)) = o {
            cite(s);
        }
    };
    for block in &f.blocks {
        for (_, instruction, _) in &block.instructions {
            match instruction {
                Instruction::Const(Constant::Function(symbol))
                | Instruction::CallStatic { symbol, .. }
                | Instruction::LoadGlobal { symbol, .. }
                | Instruction::StoreGlobal { symbol, .. }
                | Instruction::AllocClosure {
                    code_symbol: symbol,
                    ..
                }
                | Instruction::TearOff {
                    code_symbol: symbol,
                }
                | Instruction::ArcLoadStrong {
                    slot: StrongSlot::Global { symbol },
                    ..
                }
                | Instruction::ArcStoreStrong {
                    slot: StrongSlot::Global { symbol },
                    ..
                }
                | Instruction::CallRuntime { name: symbol, .. } => cite(symbol),
                Instruction::AllocClosureTyped {
                    code_symbol, typed, ..
                } => {
                    cite(code_symbol);
                    cite(typed);
                }
                Instruction::FunctionTable(symbols) => symbols.iter().for_each(|s| cite(s)),
                _ => {}
            }
            crate::optimize::operands::operands(instruction, &mut |o| constants(o, cite));
        }
        crate::optimize::operands::terminator_operands(&block.terminator, &mut |o| {
            constants(o, cite);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_derived_symbol_finds_the_declaration() {
        let mut waiting = Waiting::default();
        waiting.0.insert("df.a.f".into(), Item::Function(7));
        waiting.0.insert("df.a.g$app2".into(), Item::Function(8));
        assert_eq!(waiting.owner("df.a.f"), Some(Item::Function(7)));
        assert_eq!(waiting.owner("df.a.f$q01$ent"), Some(Item::Function(7)));
        assert_eq!(waiting.owner("df.a.g$app2"), Some(Item::Function(8)));
        assert_eq!(waiting.owner("df.a.g"), None);
        assert_eq!(waiting.owner("df.a.ff"), None);
    }

    /// `main` reaches nothing else: the module has none of it, and a citation
    /// brings the constructor whole and what its body cites, which only throws.
    #[test]
    fn only_what_is_cited_exists() {
        const SOURCE: &str = "\
int counter = 0;
int unused = counter + 1;
int helper(int x) => x + unused;
int other(int x) => helper(x);
class Never { final int a; late final int b = other(a); Never(this.a) { helper(a); } int twice() => a * 2; }
void main() {}
";
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(|| {
                let dir = tempfile::tempdir().unwrap();
                let entry = dir.path().join("main.dart");
                std::fs::write(&entry, SOURCE).unwrap();
                let sdk = crate::sdk_module::load_native_sdk(crate::sdk_tests()).unwrap();
                let mut interner = dartforge_intern::Interner::new();
                let (program, diagnostics) =
                    dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut interner);
                assert!(diagnostics.is_empty(), "{diagnostics:?}");
                let mut table = dartforge_types::table::TypeTable::new();
                let core = dartforge_types::table::CoreTypes::init(&mut table, &program, &interner);
                let (mut outline, _) =
                    dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
                let (bodies, _) = dartforge_types::infer_program_bodies(
                    &program,
                    &interner,
                    &mut table,
                    &core,
                    &mut outline,
                );
                let erasure = crate::erasure::compute(&program, &outline, &mut table);
                let mut context =
                    Context::new(&program, &interner, &table, &core, &outline, &bodies)
                        .with_source_sdk();
                context.te = erasure;
                context.world =
                    crate::native_world::compute(&program, &interner, &table, &outline, &bodies);
                let module = crate::lower::lower_program(&context);
                assert!(module.errors.is_empty(), "{:?}", module.errors);
                let names = |module: &Module| -> Vec<String> {
                    let mut names: Vec<_> =
                        module.functions.iter().map(|f| f.name.clone()).collect();
                    names.retain(|n| {
                        [
                            "counter", "unused", "helper", "other", "twice", "Never", "b", "main",
                            "",
                        ]
                        .contains(&n.as_str())
                    });
                    names.sort();
                    names
                };
                assert_eq!(names(&module), ["main"]);
                assert!(module.globals.is_empty(), "{:?}", module.globals);

                let find = |name: &str, class: bool| {
                    (0..program.functions.len())
                        .find(|&f| {
                            let function = &program.functions[f];
                            !program.library(function.library).is_sdk
                                && function.class.is_some() == class
                                && interner.resolve(function.name) == name
                        })
                        .unwrap()
                };
                let constructor = find("", true);
                let mut waiting = Waiting::default();
                for f in [
                    constructor,
                    find("helper", false),
                    find("other", false),
                    find("twice", true),
                ] {
                    assert!(function_waits(&context, f));
                    waiting.function(&context, f);
                }
                let mut module = Module::new();
                module.sdk_mode = true;
                module
                    .source_roots
                    .push(super::super::symbol_of(&context, constructor));
                waiting.lower_cited(&context, &mut module);
                assert!(module.errors.is_empty(), "{:?}", module.errors);
                assert_eq!(names(&module), ["", "helper"]);
                // Lowered once: a second look finds nothing new.
                waiting.lower_cited(&context, &mut module);
                assert_eq!(names(&module), ["", "helper"]);
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
