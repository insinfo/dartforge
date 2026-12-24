//! The optimizing half of the production JavaScript compiler, ported from
//! `dart2js` (`pkg/compiler/lib/src/ssa`, SDK 3.14.5): the Kernel-shaped tree
//! of a member body ([`kernel`]), what the global inference says of the program
//! ([`value`], [`effects`], [`global`]) and the SSA graph with its phases.
//! `docs/JS-IR-E-INFERENCIA.md` maps each part to its source.
//!
//! Nothing here knows about the emitter: names, storage forms and class
//! references are asked through traits that `crates/emit_js` implements.

pub mod assemble;
pub mod build;
pub mod declared;
pub mod dump;
pub mod effects;
pub mod global;
pub mod graph;
pub mod inline;
pub mod kernel;
pub mod kinds;
pub mod lower;
pub mod numbers;
pub mod opt;
pub mod value;
pub mod verify;
pub mod verify_graph;
