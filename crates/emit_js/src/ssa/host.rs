//! What the optimizer asks of the program (`js_ir::build::Host`).

use crate::checks::{Checks, Pragma};
use crate::ctx::Ctx;
use crate::module::FieldForm;
use dartforge_elements::model::{
    ClassId, ClassKind, FunctionElementId, FunctionKind, FunctionRef, VariableId, VariableRef,
};
use dartforge_frontend::ast::{self, ExprKind};
use dartforge_js_ir::assemble::World;
use dartforge_js_ir::build::Host;
use dartforge_js_ir::declared::{Declared, DeclaredTypes};
use dartforge_js_ir::effects::SideEffects;
use dartforge_js_ir::graph::Callee;
use dartforge_js_ir::inline::Inline;
use dartforge_js_ir::value::{Classes, RuntimeClasses, Value, kind};
use dartforge_types::table::TypeId;
use rustc_hash::FxHashMap;
use std::sync::{Arc, Mutex};

type Inlined = Option<Inline>;

/// What is computed once for the program.
pub(crate) struct Program {
    classes: Classes,
    /// `identical` and `num.isNaN`, with the members that patch them.
    identical: Vec<FunctionElementId>,
    is_nan: Vec<FunctionElementId>,
    /// What the private fields of a top type may hold (`super::fields`).
    fields: FxHashMap<VariableId, Value>,
    /// The answers of [`Host::inline`].
    bodies: Mutex<FxHashMap<FunctionElementId, Inlined>>,
}

impl Program {
    /// `None` without a `dart:core` that has `Object`.
    pub(crate) fn new(ctx: &Ctx) -> Option<Program> {
        let interop = ctx.js_classes.keys().copied().collect();
        let runtime = RuntimeClasses::find(ctx.program, ctx.interner, interop)?;
        // Every class may have instances: what the pruning knows of the ones
        // that JavaScript creates is not asked here.
        let classes = Classes::new(ctx.program, &runtime, &|_| true);
        let of_core = |name: &str, class: Option<ClassId>| {
            let name = ctx.sym(name);
            (ctx.program.functions.iter().enumerate())
                .filter(|(_, f)| {
                    Some(f.name) == name
                        && f.class == class
                        && f.extension.is_none()
                        && ctx.program.library(f.library).uri == "dart:core"
                })
                .map(|(i, _)| FunctionElementId(i as u32))
                .collect()
        };
        let fields = super::fields::values(ctx, &classes, &|t| declared(ctx, &classes, t).value);
        Some(Program {
            classes,
            fields,
            identical: of_core("identical", None),
            is_nan: ctx
                .num_
                .map_or_else(Vec::new, |c| of_core("isNaN", Some(c))),
            bodies: Mutex::default(),
        })
    }
}

pub(crate) struct ContextHost<'c, 'a> {
    pub ctx: &'c Ctx<'a>,
    pub program: &'c Program,
    /// The ones of the function being compiled.
    pub checks: Checks,
}

/// A function that the pipeline may read or call as the source has it: of the
/// program, not of the SDK, nor of JavaScript, nor of an extension (whose
/// members have names and receivers of their own).
pub(crate) fn ordinary(ctx: &Ctx, f: FunctionElementId) -> bool {
    let e = ctx.program.function(f);
    !ctx.program.library(e.library).is_sdk
        && e.extension.is_none()
        && e.class
            .is_none_or(|c| ctx.program.class(c).kind != ClassKind::ExtensionType)
        && !e.external
        && e.patched_by.is_none()
        && !ctx.is_js_member(f)
        && e.class.is_none_or(|c| !ctx.is_js_class(c))
}

fn declared(ctx: &Ctx, classes: &Classes, t: TypeId) -> Declared {
    let representation = |c: ClassId| {
        let v = ctx.program.class(c).representation?;
        let data = &ctx.outline.variables[v.0 as usize];
        data.declared_type.or(data.inferred)
    };
    DeclaredTypes {
        classes,
        table: ctx.table,
        core: ctx.core,
        representation: &representation,
    }
    .of(t)
}

impl World for ContextHost<'_, '_> {
    fn classes(&self) -> &Classes {
        &self.program.classes
    }
    fn declared(&self, t: TypeId) -> Declared {
        declared(self.ctx, &self.program.classes, t)
    }
    fn field(&self, v: VariableId) -> Option<Value> {
        self.program.fields.get(&v).copied()
    }
    fn is_final(&self, v: VariableId) -> bool {
        let v = self.ctx.program.variable(v);
        (v.final_ || v.const_) && !v.late && !v.external
    }
    fn has_field(&self, f: VariableId, v: Value) -> bool {
        let program = self.ctx.program;
        let field = program.variable(f);
        let Some(owner) = field.class else {
            return false;
        };
        let classes = &self.program.classes;
        // No mixin declares the name (`accessor_inline::single_target`): an
        // object gets it from the first class of its chain that does. The same
        // private name in another library is another member.
        let library = self.ctx.lib_of_class(owner);
        let other = |k: ClassId| {
            let member = self.ctx.declared_for(k, field.name, library);
            k != owner && member.is_some_and(|m| !program.function(m).abstract_)
        };
        v.kinds & !kind::SPECIAL == 0
            && classes.classes_of(&v).all(|k| {
                classes.is_subtype(k, owner)
                    && !std::iter::successors(Some(k), |&k| {
                        (k != owner).then(|| self.ctx.superclass_of(k)).flatten()
                    })
                    .any(other)
            })
    }
    fn effects(&self, _: Callee) -> SideEffects {
        SideEffects::ALL
    }
}

impl Host for ContextHost<'_, '_> {
    fn is_plain(&self, v: VariableId, receiver: TypeId) -> bool {
        let e = self.ctx.program.variable(v);
        let Some(c) = e.class else { return false };
        !e.static_
            && !e.external
            && !self.ctx.program.library(e.library).is_sdk
            && self.ctx.program.class(c).kind == ClassKind::Class
            && !self.ctx.is_js_class(c)
            && !self.ctx.is_mixed_in(c)
            && crate::module::field_form(self.ctx, c, v) == FieldForm::Plain
            && crate::accessor_inline::single_target(
                self.ctx,
                &self.ctx.ty_of(receiver).non_null(),
                c,
                &[e.name],
            )
    }
    fn is_lazy(&self, v: VariableId) -> bool {
        let e = self.ctx.program.variable(v);
        if e.const_ {
            return false;
        }
        let program = self.ctx.program;
        let (unit, list, index) = match e.node {
            VariableRef::TopLevel { unit, decl, index } => {
                match &program.unit(unit).ast.decl(decl).kind {
                    ast::DeclKind::Variables(l) => (unit, l, index),
                    _ => return true,
                }
            }
            VariableRef::Field {
                unit,
                member,
                index,
            } => match &program.unit(unit).ast.member(member).kind {
                ast::MemberKind::Field(l) => (unit, l, index),
                _ => return true,
            },
            _ => return true,
        };
        e.late
            || e.external
            || list.variables[index].initializer.is_some_and(|x| {
                let ast = &program.unit(unit).ast;
                // A literal: when it is made is not seen.
                !match &ast.expr(x).kind {
                    ExprKind::Unary {
                        op: ast::UnaryOp::Neg,
                        operand,
                    } => matches!(
                        ast.expr(*operand).kind,
                        ExprKind::Int(_) | ExprKind::Double(_)
                    ),
                    ExprKind::String(s) => s.constant_value().is_some(),
                    kind => matches!(
                        kind,
                        ExprKind::Null | ExprKind::Bool(_) | ExprKind::Int(_) | ExprKind::Double(_)
                    ),
                }
            })
    }
    fn inline(&self, f: FunctionElementId) -> Inlined {
        // What it writes in place gets the checks of the function.
        if self.checks != Checks::level_default(self.ctx) {
            return None;
        }
        let lock = || {
            self.program
                .bodies
                .lock()
                .unwrap_or_else(|e| e.into_inner())
        };
        if let Some(known) = lock().get(&f) {
            return known.clone();
        }
        let body = self.inlinable(f);
        lock().insert(f, body.clone());
        body
    }
    fn single_target(&self, f: FunctionElementId, receiver: TypeId) -> Option<FunctionElementId> {
        let e = self.ctx.program.function(f);
        if e.abstract_ || !ordinary(self.ctx, f) {
            return None;
        }
        let receiver = self.ctx.ty_of(receiver);
        // The names that the direct emitter asks for: they share the answers.
        let mut names = vec![e.name];
        if e.kind == FunctionKind::Setter {
            names.push(self.ctx.sym(self.ctx.name(e.name).strip_suffix("_=")?)?);
        }
        crate::accessor_inline::single_target(self.ctx, &receiver, e.class?, &names).then_some(f)
    }
    fn is_identical(&self, f: FunctionElementId) -> bool {
        self.program.identical.contains(&f)
    }
    fn is_nan(&self, f: FunctionElementId) -> bool {
        self.program.is_nan.contains(&f)
    }
    fn trusts_casts(&self) -> bool {
        !self.checks.downcasts
    }
    fn trusts_explicit_casts(&self) -> bool {
        !self.checks.explicit_casts
    }
}

impl ContextHost<'_, '_> {
    fn inlinable(&self, f: FunctionElementId) -> Inlined {
        let ctx = self.ctx;
        let e = ctx.program.function(f);
        if !ordinary(ctx, f)
            || !matches!(e.node, FunctionRef::Function { .. })
            || !matches!(
                e.kind,
                FunctionKind::Function
                    | FunctionKind::Getter
                    | FunctionKind::Setter
                    | FunctionKind::Operator
            )
            || ctx
                .filter
                .is_none_or(|x| x.function(f) != crate::filter::State::Live)
            || Checks::of_function(ctx, f) != Checks::level_default(ctx)
        {
            return None;
        }
        let pragmas = crate::checks::function_pragmas(ctx, f);
        if pragmas.contains(&Pragma::NeverInline) {
            return None;
        }
        let body = super::lower(ctx, f).ok()?;
        dartforge_js_ir::build::covers(&body).ok()?;
        if !body
            .constants
            .iter()
            .all(|c| super::generate::writes(ctx, c))
        {
            return None;
        }
        Some(Inline {
            nodes: dartforge_js_ir::inline::nodes(&body, ctx.table)?,
            body: Arc::new(body),
            always: pragmas.contains(&Pragma::PreferInline),
        })
    }
}
