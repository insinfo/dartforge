//! What the lowering reads once of each constant that has a name, and the keys that
//! do not repeat the text of their parts.
//!
//! A constant may hold another one twice, which holds a third one twice: a program of
//! `n` lines has `2^n` paths to the first one. Its key (`constants.rs`) is then made of
//! the keys of its parts, a long one replaced by its digest, and each part is read once.

use super::primitive_const::Primitive;
use dartforge_elements::model::{UnitId, VariableId};
use dartforge_frontend::ast::ExprId;
use dartforge_types::table::TypeId;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::RwLock;

/// Of the whole program: the initializer of a global constant sees no local, and gives
/// the same wherever it is read. The functions are lowered in several threads; two of
/// them may read one constant at the same time, with one result.
#[derive(Default)]
pub(crate) struct KnownConstants {
    /// The key of a variable, and whether the expression that names it is a `String`. The
    /// keys by value are in `value_keys::Reading`.
    pub(super) keys: RwLock<HashMap<(VariableId, bool), Option<String>>>,
    /// The identity of a type without variables.
    pub(super) types: RwLock<HashMap<TypeId, Option<String>>>,
    /// The value of a primitive constant read at a depth.
    pub(super) primitives: RwLock<HashMap<(VariableId, u32), Option<Primitive>>>,
    /// Whether the collection written in a place has no element, and how the conditions in
    /// it were read: by value, and with the operations.
    pub(super) empty: RwLock<HashMap<(UnitId, ExprId, bool, bool), bool>>,
}

/// What `map` has for `name`, or what `read` gives, which is then noted.
pub(super) fn noted<K: Copy + Eq + Hash, V: Clone>(
    map: &RwLock<HashMap<K, V>>,
    name: K,
    read: impl FnOnce() -> V,
) -> V {
    if let Some(known) = map.read().unwrap_or_else(|e| e.into_inner()).get(&name) {
        return known.clone();
    }
    let value = read();
    let mut map = map.write().unwrap_or_else(|e| e.into_inner());
    map.insert(name, value.clone());
    value
}

/// The longest key that is part of another one as it is.
const LONGEST: usize = 1024;

/// `key`, or the digest of a longer one. The key of a `String` is its text, which
/// others read.
pub(super) fn shortened(key: String) -> String {
    if key.starts_with("s:") {
        return key;
    }
    part(key)
}

/// `key` as it enters the key of the constant that holds it.
pub(super) fn part(key: String) -> String {
    if key.len() <= LONGEST {
        return key;
    }
    let digest = blake3::hash(key.as_bytes()).to_hex();
    format!("h:{}:{}", &digest[..32], key.len())
}
