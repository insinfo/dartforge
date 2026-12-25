//! The key of a constant by its value, for the comparisons of patterns.
//!
//! Two cases that compare the matched value with the same constant call its
//! `==` once, whatever the names of the constant are (`ConstantKey` of the CFE,
//! by the evaluated constant): with `const one = V(1); const alsoOne = one;`,
//! the cases `one`, `alsoOne` and `const V(1)` have one key.
//!
//! The key of `constants.rs` keeps the name of a constant that is not a
//! primitive nor a `String`: there it names the lazy global of an expression,
//! and the run time unifies the objects of equal contents.

use super::fn_builder::FnBuilder;
use crate::hir::Type;
use dartforge_elements::model::{Element, UnitId, VariableId, VariableRef};
use dartforge_frontend::ast::{self, ExprId};
use dartforge_intern::SymbolId;
use dartforge_types::TypeId;
use dartforge_types::resolved::{MemberRef, Resolved};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The keys by value of the global constants already read; `None` for one
/// without a key, and for one whose key is being made.
pub type ValueKeys = Rc<RefCell<HashMap<VariableId, Option<String>>>>;

/// A longer key is replaced by its hash: a constant with many copies of another
/// one in it does not multiply the text.
const LONGEST: usize = 1024;

pub(super) fn shortened(key: String) -> String {
    if key.len() <= LONGEST || key.starts_with("s:") {
        return key;
    }
    let hash = super::closures::hash_name(&key) as u64;
    format!("h:{hash:016x}:{}", key.len())
}

impl FnBuilder<'_, '_> {
    /// The key by value of the constant expression `e`.
    pub(crate) fn value_key(&self, ast: &ast::Ast, e: ExprId) -> Option<String> {
        self.reader_by_value(self.unit_id)
            .constant_key(ast, e, true)
    }

    /// The key by value and the type of the constant that the bare name `sym`
    /// of a matching pattern denotes.
    pub(crate) fn named_constant(&self, sym: SymbolId) -> Option<(String, TypeId)> {
        if self.lookup_local(sym).is_some() {
            let (key, init) = self.local_const_keys.get(&sym)?;
            let key = self.local_value_keys.get(&sym).unwrap_or(key).clone();
            return Some((shortened(key), self.ctx.get_type(self.unit_id, *init)?));
        }
        let vid = match self.resolve_by_name(sym)? {
            Resolved::Element(Element::Variable(v))
            | Resolved::Member {
                member: MemberRef::Variable(v),
                ..
            } => v,
            Resolved::Element(Element::Function(f))
            | Resolved::Member {
                member: MemberRef::Function(f),
                ..
            } => self.ctx.program.functions[f.0 as usize].variable?,
            _ => return None,
        };
        let key = self
            .reader_by_value(self.unit_id)
            .constant_variable_key(vid, false)?;
        Some((key, super::members::variable_type(self.ctx, vid)))
    }

    /// Notes the key by value of the local constant `sym`, whose initializer
    /// `init` has the key `key`, when they differ.
    pub(crate) fn note_local_value_key(
        &mut self,
        ast: &ast::Ast,
        sym: SymbolId,
        init: ExprId,
        key: &str,
    ) {
        let by_value = self.value_key(ast, init).filter(|v| v != key);
        match by_value {
            Some(v) => self.local_value_keys.insert(sym, v),
            None => self.local_value_keys.remove(&sym),
        };
    }

    /// The key by value of the initializer of the global constant `vid`, read
    /// in the unit that declares it. This builder reads by value.
    pub(super) fn initializer_key(&self, vid: VariableId) -> Option<String> {
        let keys = self.keys_by_value.as_ref()?;
        if let Some(key) = keys.borrow().get(&vid) {
            return key.clone();
        }
        keys.borrow_mut().insert(vid, None);
        let unit = match self.ctx.program.variables[vid.0 as usize].node {
            VariableRef::Field { unit, .. } | VariableRef::TopLevel { unit, .. } => unit,
            _ => return None,
        };
        let init = self.variable_initializer_in(vid)?;
        let mut other = self.reader_by_value(unit);
        if unit == self.unit_id {
            // The initializer of a global constant sees no local.
            other.local_const_keys.clear();
            other.local_value_keys.clear();
        }
        let key = other.constant_key(&self.ctx.program.unit(unit).ast, init, true);
        keys.borrow_mut().insert(vid, key.clone());
        key
    }

    /// A builder that only reads the constants of `unit`, by value.
    fn reader_by_value(&self, unit: UnitId) -> Self {
        let mut b = FnBuilder::new(self.ctx, unit, String::new(), String::new(), Type::Ref);
        b.keys_by_value = Some(self.keys_by_value.clone().unwrap_or_default());
        if unit == self.unit_id {
            b.local_const_keys = self.local_const_keys.clone();
            b.local_value_keys = self.local_value_keys.clone();
        }
        b
    }
}
