//! Proven interpolation values, preserving Dart UTF-16 units and unknowns.

use super::Context;
use dartforge_elements::environment::CompilationEnvironment;
use dartforge_elements::model::{LibraryId, UnitId};
use dartforge_frontend::ast::{ExprId, ExprKind};
use dartforge_frontend::text::DartStrBuilder;
use dartforge_types::const_eval::evaluation::{Constant, Ctx, Engine};
use dartforge_types::const_eval::value::InstanceState;
use dartforge_types::resolved::Resolved;
use std::collections::{HashMap, HashSet};

/// The names of the compilation environment that a unit asks for, by the argument that
/// gives each one, and whether the argument has to be in a constant context.
pub(crate) type UnitNames = HashMap<ExprId, (String, bool)>;

impl Context<'_> {
    /// Evaluates only language constants; getters, unknown environment values and
    /// double interpolation keep their ordinary runtime lowering.
    pub(crate) fn constant_string(&self, unit: UnitId, expression: ExprId) -> Option<&[u8]> {
        self.constant_strings
            .get_or_init(|| {
                let declared = self.program.compilation_environment.as_deref();
                self.with_evaluator(declared, |engine| {
                    engine.conservative_string_interpolation = true;
                    let mut values = HashMap::new();
                    for (i, source) in self.program.units.iter().enumerate() {
                        if !self.library_in_module(source.library) {
                            continue;
                        }
                        let unit = UnitId(i as u32);
                        let context = Ctx::simple(unit, source.library);
                        for (i, expression) in source.ast.exprs.iter().enumerate() {
                            let ExprKind::String(literal) = &expression.kind else {
                                continue;
                            };
                            if literal.constant_value().is_some() {
                                continue;
                            }
                            let id = ExprId(i as u32);
                            let before = engine.unknown_values;
                            let Constant::Value(value) = engine.evaluate(&context, id, false)
                            else {
                                continue;
                            };
                            if engine.unknown_values != before {
                                continue;
                            }
                            let InstanceState::Str(Some(units)) = value.state else {
                                continue;
                            };
                            let mut text = DartStrBuilder::with_capacity(units.len());
                            for &unit in units.iter() {
                                text.push_unit(unit);
                            }
                            values.insert((unit, id), text.finish().as_bytes().to_vec());
                        }
                    }
                    values
                })
            })
            .get(&(unit, expression))
            .map(Vec::as_slice)
    }

    /// The name that `e`, the argument of a constructor of the compilation environment,
    /// gives; `None` when only the execution knows it. A unit has the names that are not
    /// literals evaluated together, the first time that one is asked. Outside a constant
    /// context (`!in_const`) only a literal and the name of a constant are known: in
    /// `identical(a + 'b', 'ab') ? 'x' : 'y'` the execution makes another text.
    pub(crate) fn environment_name(
        &self,
        unit: UnitId,
        e: ExprId,
        in_const: bool,
    ) -> Option<String> {
        if let ExprKind::String(s) = &self.program.unit(unit).ast.expr(e).kind
            && let Some(name) = s.constant_value()
        {
            return name.as_str().map(str::to_string);
        }
        let known = |names: &UnitNames| {
            let (name, only_in_const) = names.get(&e)?;
            (in_const || !only_in_const).then(|| name.clone())
        };
        let noted = &self.environment_names;
        if let Some(names) = noted.read().unwrap_or_else(|e| e.into_inner()).get(&unit) {
            return known(names);
        }
        let names = self.names_of_unit(unit);
        let name = known(&names);
        (noted.write().unwrap_or_else(|e| e.into_inner())).insert(unit, names);
        name
    }

    fn names_of_unit(&self, unit: UnitId) -> UnitNames {
        let source = self.program.unit(unit);
        let context = Ctx::simple(unit, source.library);
        self.with_evaluator(Some(self.environment()), |engine| {
            let mut names = UnitNames::new();
            for (i, expression) in source.ast.exprs.iter().enumerate() {
                let (ExprKind::Call { arguments, .. }
                | ExprKind::InstanceCreation { arguments, .. }) = &expression.kind
                else {
                    continue;
                };
                let Some(Resolved::Constructor(f)) = self.get_resolved(unit, ExprId(i as u32))
                else {
                    continue;
                };
                if self.environment_factory(*f).is_none() {
                    continue;
                }
                let Some(argument) = arguments.args.iter().find(|a| a.name.is_none()) else {
                    continue;
                };
                let only_in_const = !matches!(
                    source.ast.expr(argument.value).kind,
                    ExprKind::Identifier(_)
                        | ExprKind::Property { .. }
                        | ExprKind::DotShorthand { .. }
                );
                let value = engine.evaluate(&context, argument.value, only_in_const);
                // A name with half of a surrogate pair has no definition.
                if let Some(text) = value.value().and_then(|v| v.as_text())
                    && let Ok(name) = String::from_utf16(text)
                {
                    names.insert(argument.value, (name, only_in_const));
                }
            }
            names
        })
    }

    /// `run` with an evaluator of the constants of the libraries compiled here, which sees
    /// the declarations `environment`.
    fn with_evaluator<R>(
        &self,
        environment: Option<&CompilationEnvironment>,
        run: impl FnOnce(&mut Engine<'_>) -> R,
    ) -> R {
        let inferred: HashSet<_> = self
            .compiled
            .iter()
            .enumerate()
            .filter_map(|(i, compiled)| compiled.then_some(LibraryId(i as u32)))
            .collect();
        let mut table = self.table.clone();
        let mut engine = Engine::new(
            self.program,
            self.interner,
            &mut table,
            self.core,
            self.outline,
            self.bodies,
            &inferred,
        );
        engine.environment = environment;
        run(&mut engine)
    }
}
