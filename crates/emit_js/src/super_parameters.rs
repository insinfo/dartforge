//! The default value that an optional `super.x` without one of its own takes
//! from a constructor above ([`dartforge_types::super_parameters`]): the
//! parameter has it as if it were written there, for the constructor itself and
//! for what it passes on.

use crate::body::FnEmitter;
use crate::ctx::Ctx;
use dartforge_elements::model::{FunctionElementId, FunctionRef};
use dartforge_frontend::ast::MemberKind;
use dartforge_types::super_parameters::{inherited_default, written_default};
use dartforge_types::table::TypeTable;
use std::sync::{Mutex, OnceLock};

/// The table that the subtype tests may add types to: that of the emission is
/// shared. Copied only for a program that has a default value to take.
pub(crate) type OwnTable = OnceLock<Mutex<TypeTable>>;

/// The constructor, and the index in it, that writes the default value of the
/// parameter `i` of the constructor `f`, which has none of its own.
fn source(ctx: &Ctx, f: FunctionElementId, i: usize) -> Option<(FunctionElementId, usize)> {
    written_default(ctx.program, ctx.interner, f, i)?;
    let table = (ctx.super_parameter_table()).get_or_init(|| Mutex::new(ctx.table.clone()));
    let mut table = table.lock().unwrap_or_else(|e| e.into_inner());
    inherited_default(
        ctx.program,
        ctx.interner,
        &mut table,
        Some(ctx.core),
        ctx.outline,
        Some(ctx.bodies),
        f,
        i,
    )
}

impl FnEmitter<'_, '_> {
    /// The default value of the parameter of index `i` of the constructor being
    /// written, which has none of its own, to be read at the level `minimum`.
    /// `None` is `null`.
    pub(crate) fn inherited_default(&self, i: usize, minimum: u8) -> Option<String> {
        let ctx = self.ctx;
        let (owner, j) = source(ctx, self.constructor?, i)?;
        let element = ctx.program.function(owner);
        let FunctionRef::Constructor { unit, member } = element.node else {
            return None;
        };
        let MemberKind::Constructor(k) = &ctx.program.unit(unit).ast.member(member).kind else {
            return None;
        };
        let value = k.parameters.get(j)?.default_value?;
        let ty = ctx.ty_of(
            ctx.outline.functions[owner.0 as usize]
                .parameters
                .get(j)?
                .ty,
        );
        // In the library that wrote it, whose private names it may have.
        let mut e = FnEmitter::new(ctx, self.m, unit, element.class, false);
        e.default_code(minimum, |e| Some(e.emit_expr(value, Some(&ty)).0))
    }
}
