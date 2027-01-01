//! `import … deferred as p`: the compiled program has the library from the
//! start, but, as in the VM (the front end's `CheckLibraryIsLoaded`), an access
//! through `p` before the future of `p.loadLibrary()` completes throws
//! `_DeferredNotLoadedError` ("Deferred library p was not loaded."). Each prefix
//! of each library has a flag global (per isolate, like the Dart statics) that
//! the completion of `loadLibrary` sets (`_dartforgeLoadLibrary`,
//! `native_sdk/async/async_patch.dart`).

use super::fn_builder::FnBuilder;
use crate::hir::{Constant, DartEntryVector, ICmpOp, Instruction, Operand, Terminator, Type};
use dartforge_diagnostics::Span;
use dartforge_frontend::ast::{self, ExprId, ExprKind};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::Resolved;

impl FnBuilder<'_, '_> {
    /// `sym` names the prefix of an `import … deferred as` of the current
    /// library, not shadowed by a local.
    pub(super) fn deferred_import(&self, sym: SymbolId) -> bool {
        if self.lookup_local(sym).is_some() {
            return false;
        }
        let lib = self.ctx.program.unit(self.unit_id).library;
        self.ctx
            .program
            .library(lib)
            .imports
            .iter()
            .any(|i| i.deferred && i.prefix == Some(sym))
    }

    /// The deferred prefix `target` is, when it is one.
    fn deferred_prefix_of(&self, ast: &ast::Ast, target: ExprId) -> Option<SymbolId> {
        let ExprKind::Identifier(p) = &ast.expr(target).kind else {
            return None;
        };
        if !matches!(
            self.ctx.get_resolved(self.unit_id, target),
            Some(Resolved::Prefix(_)) | None
        ) {
            return None;
        }
        self.deferred_import(p.sym).then_some(p.sym)
    }

    /// The deferred prefix the expression `e` goes through (`p.x`, `p.f()`,
    /// `p.x = v`, `p.x++`, `p.C.x`, `p.C<int>.named()`, `new p.C()`), with the
    /// inner expression that is lowered on its own and so must not check again;
    /// `p.loadLibrary()` is not an access.
    pub(super) fn deferred_access(
        &self,
        ast: &ast::Ast,
        e: ExprId,
    ) -> Option<(SymbolId, Option<ExprId>)> {
        match &ast.expr(e).kind {
            ExprKind::Property { target, name, .. } => {
                if let Some(p) = self.deferred_prefix_of(ast, *target) {
                    return (self.ctx.symbol_name(name.sym) != "loadLibrary").then_some((p, None));
                }
                self.deferred_access(ast, *target)
                    .map(|(p, _)| (p, Some(*target)))
            }
            ExprKind::Call { target, .. } | ExprKind::TypeArguments { target, .. } => self
                .deferred_access(ast, *target)
                .map(|(p, _)| (p, Some(*target))),
            ExprKind::Assign { target, .. } => self
                .deferred_access(ast, *target)
                .map(|(p, _)| (p, Some(*target))),
            ExprKind::Unary { operand, .. } => self
                .deferred_access(ast, *operand)
                .map(|(p, _)| (p, Some(*operand))),
            ExprKind::InstanceCreation { ty, .. } => match &ast.ty(*ty).kind {
                ast::TypeKind::Named { name, .. } if name.len() == 2 => self
                    .deferred_import(name[0].sym)
                    .then_some((name[0].sym, None)),
                _ => None,
            },
            _ => None,
        }
    }

    /// The flag global of the deferred prefix `p` of the current library: 0
    /// until the future of `p.loadLibrary()` completes.
    fn deferred_flag(&mut self, p: SymbolId) -> String {
        let lib = self.ctx.program.unit(self.unit_id).library;
        let symbol = format!(
            "dfd.{}.{}",
            crate::context::escape_str(&self.ctx.library_name(lib)),
            crate::context::escape_str(self.ctx.symbol_name(p))
        );
        if self.done_entries.insert(symbol.clone()) {
            self.extra_globals.push((0, Type::I64, symbol.clone()));
            if self.ctx.arc_memory {
                // A 0/1 flag, never a handle: ARC classifies its reads Trivial.
                self.dart_scalar_globals.insert(symbol.clone());
            }
        }
        symbol
    }

    /// Before the expression `e`: when it goes through a deferred prefix that
    /// has not loaded yet, throws `_DeferredNotLoadedError`.
    pub(super) fn check_deferred_access(&mut self, ast: &ast::Ast, e: ExprId) {
        if self.deferred_checked.remove(&e) {
            return;
        }
        let lib = self.ctx.program.unit(self.unit_id).library;
        if !self
            .ctx
            .program
            .library(lib)
            .imports
            .iter()
            .any(|i| i.deferred)
        {
            return;
        }
        let Some((p, inner)) = self.deferred_access(ast, e) else {
            return;
        };
        if let Some(inner) = inner {
            self.deferred_checked.insert(inner);
        }
        self.check_deferred_prefix(p, ast.expr(e).span);
    }

    /// Throws `_DeferredNotLoadedError` when the deferred prefix `p` of the
    /// current library has not loaded yet.
    pub(super) fn check_deferred_prefix(&mut self, p: SymbolId, span: Span) {
        let flag = self.deferred_flag(p);
        let loaded = self.emit(
            Instruction::LoadGlobal {
                symbol: flag,
                ty: Type::I64,
            },
            Type::I64,
        );
        let ok = self.emit(
            Instruction::ICmp(ICmpOp::Ne, loaded, Operand::Constant(Constant::Int(0))),
            Type::I1,
        );
        let b_fail = self.new_block();
        let b_ok = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: ok,
            then_block: b_ok,
            else_block: b_fail,
        });
        self.set_block(b_fail);
        let name = self.emit(
            Instruction::Const(Constant::String(self.ctx.symbol_name(p).to_string())),
            Type::Ref,
        );
        self.call_support("_dartforgeDeferredNotLoaded", vec![name], span);
        if !self.is_terminated() {
            self.terminate(Terminator::Branch(b_ok));
        }
        self.set_block(b_ok);
    }

    /// `p.loadLibrary()`: a future that completes, on a later turn of the event
    /// loop, after marking the prefix loaded (`_dartforgeLoadLibrary`).
    pub(super) fn lower_load_library(
        &mut self,
        ast: &ast::Ast,
        target: ExprId,
        span: Span,
    ) -> Operand {
        let ExprKind::Identifier(p) = &ast.expr(target).kind else {
            return self.unsupported("loadLibrary without its prefix", span);
        };
        self.load_library_of(p.sym, span)
    }

    /// `p.loadLibrary` as a value (`var x = lib.loadLibrary; x().then(…)`): a
    /// closure without parameters whose call is `p.loadLibrary()`.
    pub(super) fn load_library_tearoff(
        &mut self,
        ast: &ast::Ast,
        target: ExprId,
        span: Span,
    ) -> Option<Operand> {
        let p = self.deferred_prefix_of(ast, target)?;
        let flag = self.deferred_flag(p);
        let symbol = format!("{flag}.tear");
        if self.done_entries.insert(symbol.clone()) {
            let mut e = FnBuilder::new(
                self.ctx,
                self.unit_id,
                symbol.clone(),
                "loadLibrary".to_string(),
                Type::Ref,
            );
            e.add_param("closure".to_string(), Type::Ref);
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            // The flag and the `.mark` entry are already this function's.
            e.done_entries = self.done_entries.clone();
            if e.unpack_closure(&[], args, desc, 0).is_some() {
                let future = e.load_library_of(p, span);
                if !e.is_terminated() {
                    e.terminate(Terminator::Return(Some(future)));
                }
            }
            self.done_entries
                .extend(std::mem::take(&mut e.done_entries));
            self.extra_globals
                .extend(std::mem::take(&mut e.extra_globals));
            self.absorb(e);
        }
        let env = self.emit(Instruction::AllocEnv { values: Vec::new() }, Type::Ref);
        Some(self.emit(
            Instruction::AllocClosure {
                code_symbol: symbol,
                env,
            },
            Type::Ref,
        ))
    }

    /// `p.loadLibrary()` of the deferred prefix `p`.
    fn load_library_of(&mut self, p: SymbolId, span: Span) -> Operand {
        let flag = self.deferred_flag(p);
        let symbol = format!("{flag}.mark");
        if self.done_entries.insert(symbol.clone()) {
            let mut e = FnBuilder::new(
                self.ctx,
                self.unit_id,
                symbol.clone(),
                "loadLibrary".to_string(),
                Type::Ref,
            );
            e.add_param("closure".to_string(), Type::Ref);
            let args = Operand::Val(e.add_param_vector(DartEntryVector::Arguments));
            let desc = Operand::Val(e.add_param_vector(DartEntryVector::Descriptor));
            e.declare_arc_uniform_return();
            if e.unpack_closure(&[], args, desc, 0).is_some() {
                e.emit(
                    Instruction::StoreGlobal {
                        symbol: flag,
                        val: Operand::Constant(Constant::Int(1)),
                        ty: Type::I64,
                        root: None,
                    },
                    Type::Void,
                );
                e.terminate(Terminator::Return(Some(Operand::Constant(Constant::Null))));
            }
            self.extra_globals
                .extend(std::mem::take(&mut e.extra_globals));
            self.absorb(e);
        }
        let env = self.emit(Instruction::AllocEnv { values: Vec::new() }, Type::Ref);
        let mark = self.emit(
            Instruction::AllocClosure {
                code_symbol: symbol,
                env,
            },
            Type::Ref,
        );
        self.call_support("_dartforgeLoadLibrary", vec![mark], span)
    }
}

#[cfg(test)]
mod tests {
    use crate::hir::{Instruction, Type};

    /// The loaded flag of a deferred prefix is an I64 global the lowering
    /// declares for itself. ARC preparation classifies an I64 read only with a
    /// proof that it holds no handle; without the scalar fact, the read of the
    /// flag in a function that touches the prefix had no classification.
    #[test]
    fn deferred_flag_reads_are_scalar_for_arc_preparation() {
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(|| {
                let dir = tempfile::tempdir().unwrap();
                std::fs::write(dir.path().join("library.dart"), "int counter = 0;\n").unwrap();
                let entry = dir.path().join("main.dart");
                std::fs::write(
                    &entry,
                    "import 'library.dart' deferred as d;\n\
                     bool loaded() { try { d.counter; return true; } catch (_) { return false; } }\n\
                     void main() async { print(loaded()); await d.loadLibrary(); print(loaded()); }\n",
                )
                .unwrap();
                let sdk = crate::sdk_module::load_native_sdk(crate::sdk_tests()).unwrap();
                let mut interner = dartforge_intern::Interner::new();
                let program =
                    dartforge_elements::load::load(&entry, &sdk, None, &mut interner).unwrap();
                let mut table = dartforge_types::TypeTable::new();
                let core = dartforge_types::CoreTypes::init(&mut table, &program, &interner);
                let (mut outline, _) =
                    dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
                let libraries: Vec<_> = program
                    .libraries
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| !l.is_sdk)
                    .map(|(i, _)| dartforge_elements::model::LibraryId(i as u32))
                    .collect();
                let (bodies, _) = dartforge_types::infer_library_bodies_with_locals(
                    &program,
                    &interner,
                    &mut table,
                    &core,
                    &mut outline,
                    &libraries,
                );
                let mut context = crate::context::Context::new(
                    &program, &interner, &table, &core, &outline, &bodies,
                )
                .with_source_sdk();
                context.arc_memory = true;
                let mut module = crate::lower::lower_program(&context);
                assert!(module.errors.is_empty(), "{:?}", module.errors);
                let flags: Vec<String> = module
                    .globals
                    .iter()
                    .filter(|g| g.1 == Type::I64 && g.2.starts_with("dfd."))
                    .map(|g| g.2.clone())
                    .collect();
                assert_eq!(flags.len(), 1, "{:?}", module.globals);
                assert!(module.dart_scalar_globals.contains(&flags[0]));
                assert!(
                    module
                        .functions
                        .iter()
                        .flat_map(|f| &f.blocks)
                        .flat_map(|b| &b.instructions)
                        .any(|(_, i, _)| matches!(i, Instruction::LoadGlobal { symbol, .. } if *symbol == flags[0]))
                );
                crate::optimize::prepare_for_emission(&mut module, true, false);
                module.arc_external_callees = true;
                module.arc_external_layouts = crate::lower::sdk_arc_layouts(&context);
                let mut plans = module
                    .functions
                    .iter()
                    .map(|f| {
                        (
                            f.symbol.clone(),
                            crate::optimize::arc::DartFunctionPlan::default(),
                        )
                    })
                    .collect();
                crate::optimize::arc::prepare_arc_dart_module(&mut module, &mut plans).unwrap();
                assert!(module.arc_prepared);
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
