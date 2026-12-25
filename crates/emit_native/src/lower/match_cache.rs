//! What a construct with patterns has already read of the value it matches.
//!
//! A `switch`, an `if`-`case`, a declaration or an assignment by pattern reads
//! each member of the matched value once (`MatchingCache` of the CFE): the next
//! cases, the other side of `&&` and `||` and what comes after a guard use the
//! value that was read. Two reads are the same when they have the same path from
//! the matched value: `[0].x` is the `x` of the first element, whatever the
//! types that the two patterns ask for are.
//!
//! A path read in a single place costs nothing. From the second place on, the
//! first one also writes its value and a flag to locals, which the constructs
//! clear when they start and the optimizer turns into SSA values.

use super::fn_builder::FnBuilder;
use crate::hir::*;
use dartforge_frontend::ast::{self, BinaryOp, ExprId, PatternId, PatternKind};
use std::collections::HashMap;

/// A path from the matched value, by number. `None`: a value that no other
/// pattern reads by the same path.
pub(crate) type MatchKey = Option<u32>;

/// A value that a pattern matches.
#[derive(Clone)]
pub(crate) struct Matched {
    pub value: Operand,
    /// The expression of the construct: resolves SDK members by name.
    pub origin: ExprId,
    pub key: MatchKey,
}

/// A place in the code already lowered: after an instruction of a block, or at
/// its start.
#[derive(Clone, Copy)]
struct Mark(BlockId, Option<ValueId>);

/// The reads of one path.
#[derive(Default)]
struct Reads {
    /// The local that says that the path was read.
    flag: Option<Operand>,
    /// Each value read and where it is available.
    values: Vec<(Mark, Operand)>,
    /// The local with the value, by representation; that of `Ref` serves reads
    /// with different ones.
    slots: Vec<(Type, Operand)>,
}

/// The paths of the construct being lowered.
pub(crate) struct MatchCache {
    start: Mark,
    paths: HashMap<(u32, String), u32>,
    reads: HashMap<u32, Reads>,
    /// The variables of an assignment pattern and what each one receives, where
    /// they are written after the whole pattern has matched, in this order.
    pub(super) writes: Vec<(ast::Name, Operand)>,
}

/// The path of the matched value itself.
const ROOT: u32 = 0;

impl FnBuilder<'_, '_> {
    /// Starts a construct that matches `value`; `close_match` with the result
    /// ends it, after the last pattern and guard.
    pub(crate) fn open_match(
        &mut self,
        value: Operand,
        origin: ExprId,
    ) -> (Matched, Option<Box<MatchCache>>) {
        let cache = MatchCache {
            start: self.mark(),
            paths: HashMap::new(),
            reads: HashMap::new(),
            writes: Vec::new(),
        };
        let outer = self.match_cache.replace(Box::new(cache));
        let key = Some(ROOT);
        let matched = Matched { value, origin, key };
        (matched, outer)
    }

    pub(crate) fn close_match(&mut self, outer: Option<Box<MatchCache>>) {
        self.match_cache = outer;
    }

    /// The path `step` from the path `of`.
    pub(crate) fn match_path(&mut self, of: MatchKey, step: Option<String>) -> MatchKey {
        let paths = &mut self.match_cache.as_mut()?.paths;
        let next = ROOT + 1 + u32::try_from(paths.len()).ok()?;
        Some(*paths.entry((of?, step?)).or_insert(next))
    }

    /// The value of the path `key`: that of an earlier read, if one ran, or that
    /// of `read`.
    pub(crate) fn read_once(
        &mut self,
        key: MatchKey,
        read: impl FnOnce(&mut Self) -> Operand,
    ) -> Operand {
        let earlier = key.and_then(|k| {
            let cache = self.match_cache.as_mut()?;
            Some((k, cache.start, cache.reads.remove(&k)))
        });
        let Some((key, start, earlier)) = earlier else {
            return read(self);
        };
        let mut reads = earlier.unwrap_or_default();
        if reads.values.is_empty() {
            let value = read(self);
            if !self.is_terminated() {
                reads.values.push((self.mark(), value.clone()));
                self.keep_reads(key, reads);
            }
            return value;
        }
        let flag = match &reads.flag {
            Some(flag) => flag.clone(),
            None => {
                let flag = self.entry_alloca(Type::I1);
                for (at, _) in &reads.values {
                    self.write_at(*at, &flag, &Operand::Constant(Constant::Bool(true)));
                }
                // The last one: with the same place as a read, it comes before it.
                self.write_at(start, &flag, &Operand::Constant(Constant::Bool(false)));
                reads.flag = Some(flag.clone());
                flag
            }
        };
        let load = |ptr: &Operand, ty| Instruction::Load {
            ptr: ptr.clone(),
            ty,
        };
        let seen = self.emit(load(&flag, Type::I1), Type::I1);
        let (hit, miss, join) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate(Terminator::CondBranch {
            cond: seen,
            then_block: hit,
            else_block: miss,
        });
        self.set_block(miss);
        let value = read(self);
        let missed = !self.is_terminated();
        let mut ty = self.operand_type(&reads.values[0].1);
        let one_type = |b: &Self, v: &Operand| b.operand_type(v) == ty;
        if !(reads.values.iter().all(|(_, v)| one_type(self, v))
            && (!missed || one_type(self, &value)))
        {
            ty = Type::Ref;
        }
        let slot = match reads.slots.iter().find(|(t, _)| *t == ty) {
            Some((_, slot)) => slot.clone(),
            None => {
                let slot = self.entry_alloca(ty);
                for (at, v) in &reads.values {
                    self.write_at(*at, &slot, v);
                }
                reads.slots.push((ty, slot.clone()));
                slot
            }
        };
        let mut incoming = Vec::with_capacity(2);
        if missed {
            let read = self.coerce(value.clone(), ty);
            for (ptr, val) in [
                (&flag, Operand::Constant(Constant::Bool(true))),
                (&slot, read.clone()),
            ] {
                let ptr = ptr.clone();
                self.emit(Instruction::Store { ptr, val }, Type::Void);
            }
            reads.values.push((self.mark(), value));
            incoming.push((self.current_block, read));
            self.terminate(Terminator::Branch(join));
        }
        self.set_block(hit);
        let earlier = self.emit(load(&slot, ty), ty);
        incoming.push((hit, earlier));
        self.terminate(Terminator::Branch(join));
        self.set_block(join);
        self.keep_reads(key, reads);
        self.emit(Instruction::Phi { incoming, ty }, ty)
    }

    fn keep_reads(&mut self, key: u32, reads: Reads) {
        if let Some(cache) = self.match_cache.as_mut() {
            cache.reads.insert(key, reads);
        }
    }

    /// The end of what is lowered.
    fn mark(&self) -> Mark {
        let block = self.func.blocks.iter().find(|b| b.id == self.current_block);
        let last = block.and_then(|b| b.instructions.last());
        Mark(self.current_block, last.map(|i| i.0))
    }

    /// Writes `value` to the local `ptr` (in the representation of the local)
    /// at `at`.
    fn write_at(&mut self, at: Mark, ptr: &Operand, value: &Operand) {
        let ty = match ptr {
            Operand::Val(p) => self.func.blocks.iter().find_map(|b| {
                b.instructions.iter().find_map(|i| match &i.1 {
                    Instruction::Alloca(t) if i.0 == *p => Some(*t),
                    _ => None,
                })
            }),
            Operand::Constant(_) => None,
        }
        .expect("a local of the match");
        let resume = self.current_block;
        let end = self.func.blocks.iter().position(|b| b.id == at.0);
        let end = end.expect("a block already lowered");
        self.set_block(at.0);
        // Emitted at the end of the block, then moved to the place.
        let from = self.func.blocks[end].instructions.len();
        let terminated = self.terminated_blocks.remove(&at.0);
        let val = self.coerce(value.clone(), ty);
        let ptr = ptr.clone();
        self.emit(Instruction::Store { ptr, val }, Type::Void);
        if terminated {
            self.terminated_blocks.insert(at.0);
        }
        self.set_block(resume);
        let first = if at.0 == BlockId(0) {
            self.n_allocas
        } else {
            0
        };
        let code = &mut self.func.blocks[end].instructions;
        let place = match at.1 {
            Some(last) => 1 + code.iter().position(|i| i.0 == last).expect("a mark"),
            None => 0,
        };
        let new: Vec<_> = code.drain(from..).collect();
        let place = place.max(first);
        code.splice(place..place, new);
    }

    /// Matching pattern `p` evaluates its value: a wildcard leaves an element of
    /// a list or a record unread.
    pub(crate) fn pattern_reads(ast: &ast::Ast, p: PatternId) -> bool {
        match &ast.pattern(p).kind {
            PatternKind::Wildcard { ty: None } => false,
            PatternKind::Parenthesized(x) => Self::pattern_reads(ast, *x),
            PatternKind::And(a, b) | PatternKind::Or(a, b) => {
                Self::pattern_reads(ast, *a) || Self::pattern_reads(ast, *b)
            }
            _ => true,
        }
    }

    /// The step of a read of the static member `fid` (of an extension or an
    /// extension type) at `site`, on a value of type `receiver`: the member and
    /// the type arguments that its owner receives.
    pub(crate) fn static_member_step(
        &self,
        fid: usize,
        receiver: Option<dartforge_types::TypeId>,
        site: dartforge_types::resolved::ExtensionSite,
    ) -> String {
        let params = self.type_params_of(fid);
        let mut args = vec![None; params.len()];
        let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
        if let Some(solved) = unit.extension_arguments_at(site) {
            args = solved.iter().map(|&t| Some(t)).collect();
        } else if let (Some((_, on)), Some(receiver)) = (self.receiver_pattern(fid), receiver) {
            self.unify(on, receiver, &params, &mut args);
        }
        let args = args.iter().map(|a| a.map(|t| self.type_recipe(t).text));
        format!("static {fid} {:?}", args.collect::<Vec<_>>())
    }

    /// The step of a comparison with the constant of key `constant`, if a
    /// program can see that it ran: `receiver` (the type whose operator runs) is
    /// not a number, a `String`, a `bool` or an enum.
    pub(crate) fn comparison_step(
        &self,
        op: BinaryOp,
        constant: impl FnOnce(&Self) -> Option<String>,
        receiver: Option<dartforge_types::TypeId>,
        constant_first: bool,
    ) -> Option<String> {
        use dartforge_types::table::Type as T;
        if let Some(T::Interface { class, .. }) = receiver.map(|t| self.ctx.table.get(t)) {
            let core = &self.ctx.core;
            let is =
                |t| matches!(self.ctx.table.get(t), T::Interface { class: c, .. } if c == class);
            if [core.int, core.double, core.num, core.string, core.bool_]
                .into_iter()
                .any(is)
                || super::enums::enum_identity_operator(self.ctx, *class)
            {
                return None;
            }
        }
        let constant = constant(self)?;
        Some(if constant_first {
            format!("{constant} {op:?}")
        } else {
            format!("{op:?} {constant}")
        })
    }
}
