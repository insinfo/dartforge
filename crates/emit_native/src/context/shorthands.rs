//! Members named by dot shorthands (Dart 3.10, `docs/VERSOES-LINGUAGEM.md` §4.4).
//!
//! Inference records in the node `.id` the declaration `D` of its context. The
//! back end reads instead the member of `D`, resolved as in `D.id`, so an access,
//! a call and a constant take the paths of `D.id`. Shorthands of constructors keep
//! the class: a call has its constructor in the node of the call.

use dartforge_elements::model::{Element, FunctionKind, Program, UnitId};
use dartforge_frontend::ast::{ExprId, ExprKind};
use dartforge_frontend::features::Feature;
use dartforge_types::resolved::{BodyTypes, MemberRef, Resolved};
use std::collections::HashMap;

/// The member of each shorthand of the program. Only the libraries whose
/// language has the feature are read: a program without them pays nothing.
pub(super) fn members(
    program: &Program,
    bodies: &BodyTypes,
) -> HashMap<(UnitId, ExprId), Resolved> {
    let mut members = HashMap::new();
    for library in &program.libraries {
        if !library.features.has(Feature::DotShorthands) {
            continue;
        }
        for &unit in &library.units {
            let Some(types) = bodies.units.get(unit.0 as usize) else {
                continue;
            };
            for (i, e) in program.unit(unit).ast.exprs.iter().enumerate() {
                let ExprKind::DotShorthand { name, .. } = &e.kind else {
                    continue;
                };
                let id = ExprId(i as u32);
                let Some(Resolved::Element(Element::Class(c))) = types.get_resolved(id) else {
                    continue;
                };
                let class = program.class(*c);
                let constant = (class.enum_constants.iter())
                    .find(|&&v| program.variable(v).name == name.sym)
                    .map(|&v| MemberRef::Variable(v));
                let member = constant.or_else(|| {
                    let &f = class.static_members.get(&name.sym)?;
                    let function = program.function(f);
                    Some(match (function.kind, function.variable) {
                        (FunctionKind::ImplicitAccessor, Some(v)) => MemberRef::Variable(v),
                        _ => MemberRef::Function(f),
                    })
                });
                if let Some(member) = member {
                    let member = Resolved::Member {
                        class: *c,
                        member,
                        via_super: false,
                    };
                    members.insert((unit, id), member);
                }
            }
        }
    }
    members
}
