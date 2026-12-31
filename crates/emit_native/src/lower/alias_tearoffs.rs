//! Constructor tear-offs through a type alias (`Alias.new`, `Alias<int>.name`),
//! as the CFE writes them (`front_end/lib/src/kernel/expression_generator.dart`):
//!
//! * with written type arguments, it is the tear-off of the class with the
//!   arguments that the alias gives it: `U<int>.new` is `A.new` for
//!   `typedef U<T> = A;`;
//! * instantiated by the context, it is an instantiation of the tear-off of the
//!   class, whatever the alias;
//! * otherwise it is the generic tear-off of the class when the alias is just
//!   another name of it (`dartforge_types::alias_rename`), and a function of the
//!   alias's own when it is not: two such aliases never give equal tear-offs.

use super::fn_builder::FnBuilder;
use super::rti::Recipe;
use crate::context::escape_str;
use crate::hir::Operand;
use dartforge_diagnostics::Span;
use dartforge_elements::model::TypedefId;
use dartforge_frontend::ast::ExprId;
use dartforge_intern::SymbolId;
use dartforge_types::table::Type as T;

impl FnBuilder<'_, '_> {
    /// Whether the alias `td` is just another name of its class.
    pub(super) fn is_proper_rename(&self, td: TypedefId) -> bool {
        let ctx = self.ctx;
        dartforge_types::alias_rename::is_proper_rename(td, ctx.outline, ctx.table, ctx.core)
    }

    /// What the symbol of the tear-off entries of the alias `td` adds to that of the
    /// constructor.
    pub(super) fn alias_suffix(&self, td: TypedefId) -> String {
        let alias = &self.ctx.program.typedefs[td.0 as usize];
        let path = format!(
            "{}.{}",
            escape_str(&self.ctx.library_name(alias.library)),
            escape_str(self.ctx.symbol_name(alias.name))
        );
        format!("a{:08x}", super::closures::hash_name(&path) as u64 as u32)
    }

    /// The name that the VM gives the tear-off of the constructor `name` that
    /// belongs to the alias `td`.
    pub(super) fn alias_tearoff_name(&self, td: TypedefId, name: SymbolId) -> String {
        let alias = self
            .ctx
            .symbol_name(self.ctx.program.typedefs[td.0 as usize].name);
        let name = match self.ctx.symbol_name(name) {
            "" => "new",
            name => name,
        };
        format!("_#{alias}#{name}#tearOff")
    }

    /// The tear-off `e` of the constructor `name` of the class that the alias `td`
    /// names. `written`: the alias has written type arguments. `None` when the
    /// alias is not of a compiled class with that constructor.
    pub(super) fn alias_constructor_tearoff(
        &mut self,
        e: ExprId,
        td: TypedefId,
        written: bool,
        name: SymbolId,
        span: Span,
    ) -> Option<Operand> {
        let target = self.ctx.outline.typedefs.get(td.0 as usize)?.target_type;
        let T::Interface { class: c, .. } = *self.ctx.table.get(target) else {
            return None;
        };
        let library = self.ctx.program.classes[c.0 as usize].library;
        if !self.ctx.compiled_library(library) {
            return None;
        }
        let (f, concrete) = self.forwarded_constructor(c, name)?;
        let f = f.0 as usize;
        let typ = self.ctx.get_type(self.unit_id, e);
        // `C<int> Function(int)`: the arguments are those of the static type.
        if let Some((object, tuple)) = typ.and_then(|t| self.tearoff_instantiation(c, t)) {
            let t = self.instantiated_constructor_tearoff(f, concrete, &object, &tuple, typ, span);
            return Some(t);
        }
        let instantiation = self.ctx.bodies.units[self.unit_id.0 as usize]
            .tearoff_instantiation(e)
            .map(<[_]>::to_vec);
        let the_class = if self.generic_class(c) {
            !written && instantiation.is_none() && self.is_proper_rename(td)
        } else {
            written || instantiation.is_some() || self.is_proper_rename(td)
        };
        if the_class {
            let t = self.constructor_tearoff(f, concrete, span);
            let generic = typ.is_some_and(|t| {
                matches!(self.ctx.table.get(t), T::Function { type_params, .. } if !type_params.is_empty())
            });
            // The type of the tear-off is the class's, not the generic one of an
            // alias `typedef U<T> = A;`.
            if self.generic_class(c) || !generic {
                self.tearoff_generic_signature(&t, f, concrete, e);
            }
            return Some(t);
        }
        let T::Function {
            type_params, ret, ..
        } = self.ctx.table.get(typ?).clone()
        else {
            return None;
        };
        let T::Interface { class, args, .. } = self.ctx.table.get(ret).clone() else {
            return None;
        };
        if class != c || type_params.is_empty() {
            return None;
        }
        if let Some(inst) = instantiation.filter(|i| i.len() == type_params.len()) {
            let given: Vec<Recipe> = inst.iter().map(|&t| self.type_recipe(t)).collect();
            let variables = given.iter().any(|r| r.variables);
            let given: Vec<String> = given.into_iter().map(|r| r.text).collect();
            let args: Vec<String> = args
                .iter()
                .map(|&a| self.type_recipe_with(a, &type_params, &given).text)
                .collect();
            let args = args.join(",");
            let object = Recipe {
                text: format!("C{}<{args}>", self.ctx.id_rti(c)),
                variables,
            };
            let tuple = Recipe {
                text: format!("L<{args}>"),
                variables,
            };
            let t = self.instantiated_constructor_tearoff(f, concrete, &object, &tuple, None, span);
            return Some(t);
        }
        Some(self.generic_constructor_tearoff(f, c, td, &type_params, &args, typ?, span))
    }
}
