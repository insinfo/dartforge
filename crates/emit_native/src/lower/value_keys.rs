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
use super::locals::{LocalConst, LocalConsts};
use dartforge_elements::model::{Element, UnitId, VariableId, VariableRef};
use dartforge_frontend::ast::{self, ExprId};
use dartforge_intern::SymbolId;
use dartforge_types::TypeId;
use dartforge_types::resolved::{MemberRef, Resolved};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// A constant that has a name.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Named {
    Global(VariableId),
    /// A local one of the function that is lowered, by its initializer.
    Local(ExprId),
}

/// The keys by value of the constants already read; `None` for one without a key,
/// and for one whose key is being made.
pub type ValueKeys = Rc<RefCell<HashMap<Named, Option<String>>>>;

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
        self.reader_by_value(self.unit_id, self.local_consts.clone())
            .constant_key(ast, e, true)
    }

    /// The key by value and the type of the constant that the bare name `sym`
    /// of a matching pattern denotes.
    pub(crate) fn named_constant(&self, sym: SymbolId) -> Option<(String, TypeId)> {
        if self.lookup_local(sym).is_some() {
            let c = self.local_consts.get(sym)?;
            let reader = self.reader_by_value(self.unit_id, LocalConsts::default());
            let key = shortened(reader.local_value_key(c)?);
            return Some((key, self.ctx.get_type(self.unit_id, c.initializer())?));
        }
        let vid = self.named_variable(sym)?;
        let key = self
            .reader_by_value(self.unit_id, LocalConsts::default())
            .constant_variable_key(vid, false)?;
        Some((key, super::members::variable_type(self.ctx, vid)))
    }

    /// The variable that the name `sym`, not a local, reads.
    pub(super) fn named_variable(&self, sym: SymbolId) -> Option<VariableId> {
        match self.resolve_by_name(sym)? {
            Resolved::Element(Element::Variable(v))
            | Resolved::Member {
                member: MemberRef::Variable(v),
                ..
            } => Some(v),
            Resolved::Element(Element::Function(f))
            | Resolved::Member {
                member: MemberRef::Function(f),
                ..
            } => self.ctx.program.functions[f.0 as usize].variable,
            _ => None,
        }
    }

    /// The key by value of the local constant `c`, whose initializer sees the
    /// constants declared before it. This builder reads by value.
    pub(super) fn local_value_key(&self, c: &LocalConst) -> Option<String> {
        let named = Named::Local(c.initializer());
        self.noted_key(named, || {
            let ast = &self.ctx.program.unit(self.unit_id).ast;
            self.reader_by_value(self.unit_id, c.outer.clone())
                .constant_key(ast, c.initializer(), true)
        })
    }

    /// The noted key of `named`, or the one that `read` gives.
    fn noted_key(&self, named: Named, read: impl FnOnce() -> Option<String>) -> Option<String> {
        let keys = self.keys_by_value.as_ref()?;
        if let Some(key) = keys.borrow().get(&named) {
            return key.clone();
        }
        keys.borrow_mut().insert(named, None);
        let key = read();
        keys.borrow_mut().insert(named, key.clone());
        key
    }

    /// The key by value of the initializer of the global constant `vid`, read
    /// in the unit that declares it. This builder reads by value.
    pub(super) fn initializer_key(&self, vid: VariableId) -> Option<String> {
        self.noted_key(Named::Global(vid), || {
            let unit = match self.ctx.program.variables[vid.0 as usize].node {
                VariableRef::Field { unit, .. } | VariableRef::TopLevel { unit, .. } => unit,
                _ => return None,
            };
            let init = self.variable_initializer_in(vid)?;
            // The initializer of a global constant sees no local.
            self.reader_by_value(unit, LocalConsts::default())
                .constant_key(&self.ctx.program.unit(unit).ast, init, true)
        })
    }

    /// A builder that only reads constants, by value, in the unit `unit` and with
    /// the local constants `consts`.
    fn reader_by_value(&self, unit: UnitId, consts: LocalConsts) -> Self {
        let mut b = self.constant_reader(unit, consts);
        b.keys_by_value = Some(self.keys_by_value.clone().unwrap_or_default());
        b
    }
}
