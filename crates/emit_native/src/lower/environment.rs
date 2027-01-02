//! Native compilation environment. This is independent of the process environment
//! and of analyzer constant evaluation, which intentionally keeps queries unknown.

use super::fn_builder::FnBuilder;
use crate::context::Context;
use crate::hir::{Constant, Instruction, Operand, Terminator, Type};
use dartforge_diagnostics::Span;
use dartforge_elements::environment::{CompilationEnvironment, EnvironmentTarget};
use dartforge_elements::model::{FunctionElementId, UnitId};
use dartforge_frontend::ast;

impl Context<'_> {
    /// The public core environment factory, including its SDK patch implementation.
    pub(crate) fn environment_factory(
        &self,
        fid: FunctionElementId,
    ) -> Option<(&'static str, bool)> {
        let f = self.program.function(self.program.public(fid));
        if !f.const_ || Some(f.library) != self.core.core_library {
            return None;
        }
        let class = f.class?;
        let name = self.symbol_name(f.name);
        let kind = if Some(class) == self.core.bool_class {
            "bool"
        } else if Some(class) == self.core.int_class {
            "int"
        } else if Some(class) == self.core.string_class {
            "String"
        } else {
            return None;
        };
        match name {
            "fromEnvironment" => Some((kind, false)),
            "hasEnvironment" if kind == "bool" => Some((kind, true)),
            _ => None,
        }
    }

    /// The declarations that the queries see. A program without any is that of a
    /// WebAssembly compilation, which takes no definitions: it has `dartforge.compiler`
    /// (true); `dart.library.<name>` of the destination's SDK layout, when supported
    /// (`dart:mirrors` only outside the product profile, as the VM's AOT does not have
    /// it); and `dart.vm.product` (`Context::product`: true in `DartFlags::PRODUCTION`, as
    /// in `dart compile exe`; false in development, as in `dart run`). `dart.isVM` is of
    /// the VM, and dart2wasm does not define it; `dart.vm.profile` is absent.
    pub(crate) fn environment(&self) -> &CompilationEnvironment {
        if let Some(environment) = &self.program.compilation_environment {
            return environment;
        }
        self.environment.get_or_init(|| {
            let supported = |(name, supported): (&String, &bool)| {
                let declared = *supported && !(name == "mirrors" && self.product);
                declared.then(|| (format!("dart.library.{name}"), "true".to_string()))
            };
            let mut values: std::collections::BTreeMap<_, _> =
                self.library_support.iter().filter_map(supported).collect();
            values.insert("dartforge.compiler".into(), "true".into());
            values.insert("dart.vm.product".into(), self.product.to_string());
            if !crate::target::is_wasm() {
                values.insert("dart.isVM".into(), "true".into());
            }
            CompilationEnvironment::of_values(EnvironmentTarget::NativeAot, values)
        })
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// What the query `kind.fromEnvironment`, or `bool.hasEnvironment` (`has`), of the name
    /// `key` gives; `None` when its default value does, or when only the execution knows.
    pub(super) fn environment_value(
        &self,
        unit: UnitId,
        key: ast::ExprId,
        in_const: bool,
        (kind, has): (&str, bool),
    ) -> Option<Constant> {
        let name = self.ctx.environment_name(unit, key, in_const)?;
        let environment = self.ctx.environment();
        if has {
            return Some(Constant::Bool(environment.get(&name).is_some()));
        }
        match kind {
            "bool" => environment.boolean(&name).map(Constant::Bool),
            "int" => environment
                .integer(&name)
                .and_then(|value| value.exact_integer())
                .map(Constant::Int),
            _ => environment
                .get(&name)
                .map(|value| Constant::String(value.into())),
        }
    }

    /// Lowers native constant queries and ordinary lookups from one immutable
    /// context. Lookup tables live in generated code, not process-global state.
    pub(super) fn native_environment_constructor(
        &mut self,
        ast: &ast::Ast,
        fid: FunctionElementId,
        args: &[ast::Argument],
        span: Span,
    ) -> Option<Operand> {
        let (kind, has) = self.ctx.environment_factory(fid)?;
        let environment = self.ctx.program.compilation_environment.as_ref()?.clone();
        let key_expression = args.iter().find(|argument| argument.name.is_none())?.value;
        let known = self
            .ctx
            .environment_name(self.unit_id, key_expression, self.in_const_context);
        // CFE hoists a named value preceding the positional name, but applies
        // its parameter cast at the call, after evaluating/checking that name.
        let positional_index = args.iter().position(|argument| argument.name.is_none())?;
        let mut evaluated = Vec::new();
        let mut pending = Vec::new();
        for (index, argument) in args.iter().enumerate() {
            let value = self.lower_expr(ast, argument.value);
            let name = argument.name.map(|name| name.sym);
            if name.is_some() && index < positional_index {
                pending.push((argument.value, value.clone()));
            } else {
                self.implicit_argument_cast(argument.value, &value);
                if name.is_none() {
                    for (expression, value) in pending.drain(..) {
                        self.implicit_argument_cast(expression, &value);
                    }
                }
            }
            evaluated.push((name, value));
        }
        let ty = match kind {
            "bool" => Type::I1,
            "int" => Type::I64,
            _ => Type::Ref,
        };
        let default = if has {
            self.emit(Instruction::Const(Constant::Bool(false)), Type::I1)
        } else if let Some((_, value)) = evaluated.iter().find(|(name, _)| name.is_some()) {
            self.coerce(value.clone(), ty)
        } else {
            self.emit(
                Instruction::Const(match kind {
                    "bool" => Constant::Bool(false),
                    "int" => Constant::Int(0),
                    _ => Constant::String(String::new()),
                }),
                ty,
            )
        };
        let lookup = |name: &str| -> Option<Constant> {
            let value = if self.in_const_context {
                environment.get(name)
            } else {
                environment.runtime_get(name)
            };
            if has {
                return Some(Constant::Bool(value.is_some()));
            }
            match kind {
                "bool" => match value? {
                    "true" => Some(Constant::Bool(true)),
                    "false" => Some(Constant::Bool(false)),
                    _ => None,
                },
                "int" => (if self.in_const_context {
                    environment.integer(name)
                } else {
                    environment.runtime_integer(name)
                })
                .and_then(|value| value.exact_integer())
                .map(Constant::Int),
                _ => value.map(|value| Constant::String(value.into())),
            }
        };
        if let Some(known) = known {
            return Some(match lookup(&known) {
                Some(constant) => self.emit(Instruction::Const(constant), ty),
                None => default,
            });
        }
        let names: Vec<_> = if self.in_const_context {
            environment.entries().map(|(name, _)| name).collect()
        } else {
            environment
                .runtime_entries()
                .map(|(name, _)| name)
                .collect()
        };
        let entries: Vec<_> = names
            .into_iter()
            .filter_map(|name| lookup(name).map(|value| (name.to_string(), value)))
            .collect();
        let key = self.coerce(
            evaluated.iter().find(|(name, _)| name.is_none())?.1.clone(),
            Type::Ref,
        );
        Some(self.emit_environment_lookup(key, default, entries, ty))
    }

    /// Constructor tear-offs carry already checked values rather than an AST.
    pub(super) fn evaluated_environment_constructor(
        &mut self,
        fid: FunctionElementId,
        evaluated: &[super::members::Evaluated],
    ) -> Option<Operand> {
        let (kind, has) = self.ctx.environment_factory(fid)?;
        let environment = self.ctx.program.compilation_environment.as_ref()?.clone();
        let ty = match kind {
            "bool" => Type::I1,
            "int" => Type::I64,
            _ => Type::Ref,
        };
        let key = self.coerce(
            evaluated.iter().find(|(name, _)| name.is_none())?.1.clone(),
            Type::Ref,
        );
        let default =
            if !has && let Some((_, value)) = evaluated.iter().find(|(name, _)| name.is_some()) {
                self.coerce(value.clone(), ty)
            } else {
                self.emit(
                    Instruction::Const(match kind {
                        "bool" => Constant::Bool(false),
                        "int" => Constant::Int(0),
                        _ => Constant::String(String::new()),
                    }),
                    ty,
                )
            };
        let declarations: Vec<_> = if self.in_const_context {
            environment.entries().collect()
        } else {
            environment.runtime_entries().collect()
        };
        let entries = declarations
            .into_iter()
            .filter_map(|(name, raw)| {
                let value = if has {
                    Some(Constant::Bool(true))
                } else {
                    match kind {
                        "bool" => match raw {
                            "true" => Some(Constant::Bool(true)),
                            "false" => Some(Constant::Bool(false)),
                            _ => None,
                        },
                        "int" => (if self.in_const_context {
                            environment.integer(name)
                        } else {
                            environment.runtime_integer(name)
                        })
                        .and_then(|value| value.exact_integer())
                        .map(Constant::Int),
                        _ => Some(Constant::String(raw.into())),
                    }
                };
                value.map(|value| (name.to_string(), value))
            })
            .collect();
        Some(self.emit_environment_lookup(key, default, entries, ty))
    }

    fn emit_environment_lookup(
        &mut self,
        key: Operand,
        default: Operand,
        entries: Vec<(String, Constant)>,
        ty: Type,
    ) -> Operand {
        let end = self.new_block();
        let mut incoming = Vec::new();
        for (name, value) in entries {
            let found = self.new_block();
            let next = self.new_block();
            let name = self.emit(Instruction::Const(Constant::String(name)), Type::Ref);
            let condition = self.string_equality(key.clone(), name);
            self.terminate(Terminator::CondBranch {
                cond: condition,
                then_block: found,
                else_block: next,
            });
            self.set_block(found);
            let value = self.emit(Instruction::Const(value), ty);
            incoming.push((self.current_block, value));
            self.terminate(Terminator::Branch(end));
            self.set_block(next);
        }
        incoming.push((self.current_block, default));
        self.terminate(Terminator::Branch(end));
        self.set_block(end);
        self.emit(Instruction::Phi { incoming, ty }, ty)
    }
}
