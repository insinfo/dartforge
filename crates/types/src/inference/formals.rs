//! The type of the constructor parameters `this.x` and `super.x` that have
//! none of their own and take the inferred type of a field
//! (`SourceConstructorBuilder.inferFormalTypes`,
//! `front_end/lib/src/source/source_constructor_builder.dart`):
//!
//! ```dart
//! class K { var x = 1; K(this.x); }      // `K Function(int)`
//! class S extends K { S(super.x); }      // `S Function(int)`
//! ```
//!
//! The outline records them ([`crate::resolve::OutlineTypes::inferred_formals`])
//! and a constructor gets its signature the first time that something asks for
//! it, since the initializer of a field may call a constructor whose parameter
//! writes another field. When it writes the field being inferred, the CFE
//! reports the cycle. The analyzer completes the constructors after the fields
//! and sees no cycle.

use super::{BodyInferrer, VarState};
use crate::table::{Type, TypeId};
use dartforge_elements::model::{ClassId, FunctionElementId, VariableId};
use std::collections::HashMap;

impl BodyInferrer<'_> {
    /// Takes note of the constructors to complete.
    pub(super) fn note_formals(&mut self) {
        self.pending_formals.clear();
        for &(f, i) in &self.outline.inferred_formals {
            self.pending_formals.entry(f).or_default().push(i);
        }
    }

    /// Completes the signature of every constructor noted.
    pub(super) fn complete_formals(&mut self) {
        let mut pending: Vec<FunctionElementId> = self.pending_formals.keys().copied().collect();
        pending.sort_unstable();
        for f in pending {
            self.complete_constructor(f);
        }
    }

    /// Completes the signature of the constructor `f`.
    pub(super) fn complete_constructor(&mut self, f: FunctionElementId) {
        let Some(parameters) = self.pending_formals.remove(&f) else {
            return;
        };
        let mut later = Vec::new();
        for i in parameters {
            match self.formal_type(f, i) {
                Formal::Type(t) => {
                    if let Some(p) = (self.outline.functions.get_mut(f.0 as usize))
                        .and_then(|d| d.parameters.get_mut(i))
                    {
                        p.ty = t;
                    }
                }
                Formal::Later => later.push(i),
                Formal::Unknown => {}
            }
        }
        if !later.is_empty() {
            self.pending_formals.insert(f, later);
        }
        self.redo_signature(f);
    }

    fn formal_type(&mut self, f: FunctionElementId, i: usize) -> Formal {
        let program = self.program;
        let Some(class) = program.function(f).class else {
            return Formal::Unknown;
        };
        let Some(p) =
            crate::super_parameters::declaration(program, f).and_then(|k| k.parameters.get(i))
        else {
            return Formal::Unknown;
        };
        if p.this_ {
            let Some(field) = p.name.and_then(|n| self.field_named(class, n.sym)) else {
                return Formal::Unknown;
            };
            if self.vars_state[field.0 as usize] == VarState::InProgress && !self.table.for_compile
            {
                return Formal::Later;
            }
            return Formal::Type(self.variable_type(field));
        }
        let Some((g, j)) = crate::super_parameters::super_parameter(program, self.interner, f, i)
        else {
            return Formal::Unknown;
        };
        self.complete_constructor(g);
        if (self.pending_formals.get(&g)).is_some_and(|later| later.contains(&j)) {
            return Formal::Later;
        }
        let Some(t) = (self.outline.functions.get(g.0 as usize))
            .and_then(|d| d.parameters.get(j))
            .map(|p| p.ty)
        else {
            return Formal::Unknown;
        };
        Formal::Type(match program.function(g).class {
            Some(owner) => self.seen_from(class, owner, t),
            None => t,
        })
    }

    /// The field `name` of `class`, or the representation of the extension type.
    fn field_named(&self, class: ClassId, name: dartforge_intern::SymbolId) -> Option<VariableId> {
        let c = self.program.class(class);
        (c.fields.iter().copied())
            .chain(c.representation)
            .find(|&v| self.program.variable(v).name == name)
    }

    /// The type `t` of a member of `owner` in terms of the parameters of its
    /// subclass `class`.
    fn seen_from(&mut self, class: ClassId, owner: ClassId, t: TypeId) -> TypeId {
        let this = self.class_this_type(class);
        let Some(s) = (self.outline.hierarchy).supertype_of(this, owner, self.table, self.core)
        else {
            return t;
        };
        let args = match self.table.get(s) {
            Type::Interface { args, .. } => args.clone(),
            _ => return t,
        };
        let params = &self.outline.classes[owner.0 as usize].type_params;
        let subst: HashMap<_, _> = params.iter().copied().zip(args).collect();
        crate::ops::substitute(t, &subst, self.table)
    }
}

/// The type of a parameter to complete.
enum Formal {
    Type(TypeId),
    /// That of a field whose type is being inferred: the parameter waits.
    Later,
    /// A field or a parameter that does not exist.
    Unknown,
}
