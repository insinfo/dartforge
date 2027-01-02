//! Where the value of a constant expression is written.
//!
//! `const [...a]` with `const a = b; const b = [1, 2];` is the same object as `const [1, 2]`:
//! both have the key and the getter of `constants.rs`. The key and the code of that getter
//! take the elements of the spread from the place that [`FnBuilder::written_constant`] finds.
//! Reading `a` in the code instead would call the getter that is running.

use super::fn_builder::FnBuilder;
use super::locals::LocalConsts;
use dartforge_elements::model::{ClassId, Element, UnitId, VariableRef};
use dartforge_frontend::ast::{ExprId, ExprKind};
use dartforge_types::resolved::{MemberRef, Resolved};

/// The expression that gives the value of a constant, and the names it sees.
pub(super) struct Written {
    pub unit: UnitId,
    pub scope: Scope,
    pub e: ExprId,
}

pub(super) enum Scope {
    /// Those of the place that reads it.
    Here,
    /// Those of a local constant: the ones declared before it.
    Local(LocalConsts),
    /// Those of a constant of a library, or a static one of the class.
    Library(Option<ClassId>),
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// Follows `e` through parentheses, casts (the front end checked them) and the names of
    /// constants; `None` for a name that is not of a constant with an initializer.
    pub(super) fn written_constant(&self, e: ExprId) -> Option<Written> {
        let program = self.ctx.program;
        let mut at = Written {
            unit: self.unit_id,
            scope: Scope::Here,
            e,
        };
        loop {
            let local = |name| match &at.scope {
                Scope::Here => self.local_consts.get(name),
                Scope::Local(consts) => consts.get(name),
                Scope::Library(_) => None,
            };
            let kind = &program.unit(at.unit).ast.expr(at.e).kind;
            at = match kind {
                ExprKind::Parenthesized(x) | ExprKind::As { value: x, .. } => {
                    Written { e: *x, ..at }
                }
                ExprKind::Identifier(n) if local(n.sym).is_some() => {
                    let c = local(n.sym)?;
                    Written {
                        unit: at.unit,
                        scope: Scope::Local(c.outer.clone()),
                        e: c.initializer(),
                    }
                }
                ExprKind::Identifier(_)
                | ExprKind::Property { .. }
                | ExprKind::DotShorthand { .. } => {
                    let variable = match self.ctx.get_resolved(at.unit, at.e)? {
                        Resolved::Element(Element::Variable(v))
                        | Resolved::Member {
                            member: MemberRef::Variable(v),
                            ..
                        } => *v,
                        Resolved::Element(Element::Function(f))
                        | Resolved::Member {
                            member: MemberRef::Function(f),
                            ..
                        } => program.function(*f).variable?,
                        _ => return None,
                    };
                    let v = program.variable(variable);
                    let unit = match v.node {
                        VariableRef::Field { unit, .. } | VariableRef::TopLevel { unit, .. }
                            if v.const_ =>
                        {
                            unit
                        }
                        _ => return None,
                    };
                    Written {
                        unit,
                        scope: Scope::Library(v.class),
                        e: self.variable_initializer_in(variable)?,
                    }
                }
                _ => return Some(at),
            };
        }
    }

    /// The builder that reads the keys of `at`, of the same kind as this one.
    pub(super) fn reader_of(&self, at: &Written) -> FnBuilder<'a, 'c> {
        let consts = match &at.scope {
            Scope::Here => self.local_consts.clone(),
            Scope::Local(consts) => consts.clone(),
            Scope::Library(_) => LocalConsts::default(),
        };
        let mut reader = self.constant_reader(at.unit, consts);
        reader.keys_by_value = self.keys_by_value.clone();
        reader
    }

    /// `run` with the names that `at` sees in place of those of this body.
    pub(super) fn at_written<R>(&mut self, at: &Written, run: impl FnOnce(&mut Self) -> R) -> R {
        let saved = std::mem::replace(&mut self.unit_id, at.unit);
        let r = match &at.scope {
            Scope::Here => run(self),
            Scope::Local(consts) => {
                let consts = consts.clone();
                self.outside_the_body(|b| b.with_local_consts(consts, run))
            }
            Scope::Library(class) => self.in_another_declaration(*class, run),
        };
        self.unit_id = saved;
        r
    }
}
