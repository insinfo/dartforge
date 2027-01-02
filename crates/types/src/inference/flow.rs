//! Flow model (`flow-analysis.md`): promotion chains, types of interest,
//! definite assignment and reachability.
//!
//! A [`Flow`] is the specification's `FlowModel`; each local variable has a
//! [`VarModel`] (`PromotionModel`). Joins follow `join`/`joinPM`; assignment
//! follows `demote` + `toi_promote`; promotion by a test follows `promote`.

use super::BodyInferrer;
use super::body::{Base, Body};
use crate::field_promotion::WhyNotPromoted;
use crate::ops::{contains_type, same_type};
use crate::resolved::LocalId;
use crate::table::{Type, TypeId, TypeTable};
use dartforge_diagnostics::Span;
use dartforge_elements::model::FunctionElementId;
use dartforge_intern::SymbolId;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// `NonPromotionReason`: why a type is not (or no longer) promoted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NonPromotionReason {
    /// `DemoteViaExplicitWrite`: the variable's name and the write's node (the
    /// assignment, the `++`/`--`, the `for-in` identifier, the pattern).
    Write { name: SymbolId, span: Span },
    /// `PropertyNotPromotedForInherentReason` (with the reason) or
    /// `PropertyNotPromotedForNonInherentReason` (without): the name, the member
    /// (`propertyMember`) and whether field promotion applies in the body's
    /// library (`fieldPromotionEnabled`).
    Property {
        name: SymbolId,
        member: FunctionElementId,
        inherent: Option<WhyNotPromoted>,
        enabled: bool,
    },
    /// `ThisNotPromoted`.
    This,
    /// `DemoteViaSuspension`: the variable's name and the `await` or the `yield`.
    Suspension { name: SymbolId, span: Span },
}

/// `NonPromotionHistory`: the linked list (most recent first) of the types
/// that a write undid.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct History {
    pub ty: TypeId,
    pub reason: NonPromotionReason,
    pub previous: Option<Rc<History>>,
}

/// Write versions (the SSA of `flow-analysis.md`): each write and each join
/// of different versions gets a new number; only equality matters.
static NEXT_VERSION: AtomicU32 = AtomicU32::new(1);

fn new_version() -> u32 {
    NEXT_VERSION.fetch_add(1, Ordering::Relaxed)
}

/// State of a variable at a program point (`PromotionModel`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VarModel {
    /// Promotion chain: the last one is the current type.
    pub chain: Vec<TypeId>,
    /// Types of interest (tested on some path).
    pub tested: Vec<TypeId>,
    pub assigned: bool,
    pub unassigned: bool,
    /// Written by a closure: no longer promotes.
    pub captured: bool,
    /// Version of the last write (0: declared and never written).
    pub version: u32,
    /// `nonPromotionHistory`.
    pub history: Option<Rc<History>>,
}

/// The order of the split points and of the events that make a flow
/// unreachable.
static NEXT_TICK: AtomicU64 = AtomicU64::new(1);

/// Flow state at a point (`FlowModel`).
#[derive(Debug, Clone)]
pub(crate) struct Flow {
    pub reachable: bool,
    /// When the flow became unreachable (0 while it is reachable).
    pub dead_at: u64,
    /// The innermost split point where the flow was already unreachable (0:
    /// none), which the deaths after it exceed ([`Flow::split`]).
    pub split: u64,
    /// How many splits the path to this point went through, and temporaries of
    /// cascades. Each gives a new `FlowModel` in Dart, even with nothing else
    /// changed, and the end of a `finally` looks at that
    /// ([`BodyInferrer::attach_finally`]).
    pub splits: u32,
    pub vars: Vec<Option<VarModel>>,
}

/// What is known is the same. The number of splits does not count.
impl PartialEq for Flow {
    fn eq(&self, o: &Self) -> bool {
        (self.reachable, self.dead_at, self.split) == (o.reachable, o.dead_at, o.split)
            && self.vars == o.vars
    }
}

impl Flow {
    pub fn reachable() -> Self {
        Flow {
            reachable: true,
            dead_at: 0,
            split: 0,
            splits: 0,
            vars: Vec::new(),
        }
    }

    /// `FlowModel.split`: the paths from here on are compared with this point,
    /// where dead code is still locally reachable. Gives the split around, for
    /// [`Flow::unsplit`]. A flow that is reachable here only dies after it, and
    /// so after the split around: it needs no mark.
    pub fn split(&mut self) -> u64 {
        let around = self.split;
        self.splits += 1;
        if !self.reachable {
            self.split = NEXT_TICK.fetch_add(1, Ordering::Relaxed);
        }
        around
    }

    /// `FlowModel.unsplit`, or `unsplitTo` for a jump: `around` is what
    /// [`Flow::split`] gave. A death since then is one of the split around too.
    pub fn unsplit(&mut self, around: u64) {
        self.split = around;
    }

    /// `locallyReachable`: reachable, or unreachable since before the split.
    pub fn locally_reachable(&self) -> bool {
        self.reachable || self.dead_at < self.split
    }

    /// A copy made unreachable by a new event (`setUnreachable` after a split:
    /// the "did not match" state of a pattern, a branch that cannot run).
    pub fn unreachable(&self) -> Self {
        let mut f = self.clone();
        f.set_unreachable();
        f
    }

    /// Marks the flow unreachable from this point.
    pub fn set_unreachable(&mut self) {
        self.reachable = false;
        self.dead_at = NEXT_TICK.fetch_add(1, Ordering::Relaxed);
    }

    fn slot(&mut self, id: LocalId) -> &mut Option<VarModel> {
        let i = id.0 as usize;
        if self.vars.len() <= i {
            self.vars.resize(i + 1, None);
        }
        &mut self.vars[i]
    }

    pub fn declare(&mut self, id: LocalId) {
        *self.slot(id) = Some(VarModel {
            chain: Vec::new(),
            tested: Vec::new(),
            assigned: false,
            unassigned: true,
            captured: false,
            version: 0,
            history: None,
        });
    }

    /// Declaration with a value (initializer, parameter, loop variable).
    pub fn initialize(&mut self, id: LocalId) {
        if let Some(m) = self.slot(id) {
            m.assigned = true;
            m.unassigned = false;
            m.version = new_version();
        }
    }

    /// Current write version of a variable.
    pub fn version(&self, id: LocalId) -> Option<u32> {
        self.model(id).map(|m| m.version)
    }

    pub fn model(&self, id: LocalId) -> Option<&VarModel> {
        self.vars.get(id.0 as usize).and_then(|m| m.as_ref())
    }

    pub fn assigned(&self, id: LocalId) -> bool {
        self.model(id).is_some_and(|m| m.assigned)
    }

    pub fn unassigned(&self, id: LocalId) -> bool {
        self.model(id).is_some_and(|m| m.unassigned)
    }

    /// Current (promoted) type of a variable.
    pub fn current_type(&self, id: LocalId, declared: TypeId) -> TypeId {
        self.model(id)
            .and_then(|m| m.chain.last().copied())
            .unwrap_or(declared)
    }

    /// A write in a closure: no promotion and, as in the `conservativeJoin` of
    /// `functionExpression_begin`/`_end`, never definitely unassigned again.
    pub fn capture(&mut self, id: LocalId) {
        if let Some(m) = self.slot(id) {
            // `writeCapture`: no promotions, no tested types and no history.
            m.captured = true;
            m.chain.clear();
            m.tested.clear();
            m.unassigned = false;
            m.version = new_version();
            m.history = None;
        }
    }

    /// `discardPromotionsAndMarkNotUnassigned` with a reason: each lost type goes into
    /// the history, and the first of the chain ends up in front.
    pub fn lose_promotions(&mut self, id: LocalId, reason: &NonPromotionReason) {
        if let Some(m) = self.slot(id) {
            for ty in std::mem::take(&mut m.chain).into_iter().rev() {
                m.history = Some(Rc::new(History {
                    ty,
                    reason: reason.clone(),
                    previous: m.history.take(),
                }));
            }
            m.unassigned = false;
            m.version = new_version();
        }
    }

    /// Forgets the promotions of the given variables (conservative join of
    /// loops).
    pub fn conservative_join(&mut self, writes: &[LocalId], captured: &[LocalId]) {
        // `discardPromotionsAndMarkNotUnassigned` (the new model does not carry
        // the history).
        for &id in captured {
            if let Some(m) = self.slot(id) {
                m.chain.clear();
                m.unassigned = false;
                m.captured = true;
                m.version = new_version();
                m.history = None;
            }
        }
        for &id in writes {
            if let Some(m) = self.slot(id) {
                m.chain.clear();
                m.unassigned = false;
                m.version = new_version();
                m.history = None;
            }
        }
    }
}

impl<'a> BodyInferrer<'a> {
    /// `join(M1, M2)`. A variable whose two write versions differ gets a new
    /// version, and the promotable properties read on both paths carry over to
    /// it with their joined models (`SsaNode._join`, 3.6.2
    /// `flow_analysis.dart:3932-4016`). A path that is not locally reachable
    /// gives way to one that is; two such paths are joined like two reachable
    /// ones, and the result is unreachable (`FlowModel.join`: neither is
    /// favored).
    pub(crate) fn join(&mut self, cx: &mut Body, a: &Flow, b: &Flow) -> Flow {
        debug_assert_eq!(a.split, b.split, "paths of different splits");
        let one = match (a.locally_reachable(), b.locally_reachable()) {
            (false, true) => Some(b),
            (true, false) => Some(a),
            _ => (a == b).then_some(a),
        };
        if let Some(one) = one {
            let mut r = one.clone();
            r.splits = a.splits.max(b.splits);
            return r;
        }
        let n = a.vars.len().min(b.vars.len());
        let mut vars = Vec::with_capacity(n);
        let mut rejoined = Vec::new();
        for i in 0..n {
            vars.push(match (&a.vars[i], &b.vars[i]) {
                (Some(x), Some(y)) => {
                    let m = join_model(x, y, self.table);
                    if x.version != y.version {
                        rejoined.push((LocalId(i as u32), x.version, y.version, m.version));
                    }
                    Some(m)
                }
                _ => None,
            });
        }
        let mut r = Flow {
            reachable: a.reachable || b.reachable,
            dead_at: if a.reachable || b.reachable {
                0
            } else {
                a.dead_at.min(b.dead_at)
            },
            split: a.split,
            splits: a.splits.max(b.splits),
            vars,
        };
        if !rejoined.is_empty() && !cx.fields.is_empty() {
            let properties: HashSet<LocalId> = cx.fields.values().copied().collect();
            for (id, va, vb, v) in rejoined {
                if properties.contains(&id) {
                    continue;
                }
                let base = Base::Local(id);
                join_properties(
                    cx,
                    self.table,
                    a,
                    b,
                    &mut r,
                    [(base, va), (base, vb), (base, v)],
                );
            }
        }
        r
    }

    /// Joins a list of models (empty → unreachable starting from `base`).
    pub(crate) fn join_all(&mut self, cx: &mut Body, base: &Flow, list: &[Flow]) -> Flow {
        let mut it = list.iter();
        let Some(p) = it.next() else {
            return base.unreachable();
        };
        let mut acc = p.clone();
        for f in it {
            acc = self.join(cx, &acc, f);
        }
        acc
    }

    /// `attachFinally` (3.6.2 `flow_analysis.dart:2090-2234`): the state after a
    /// `try`/`finally`. `after_try` is the state after the `try` and its
    /// `catch`es, `before_try` the one before the statement, and
    /// `before_finally`/`after_finally` those around the `finally` block. A
    /// variable the `finally` does not write keeps the `try`'s promotions with
    /// the `finally`'s rebased onto them (before Dart 3.9, the other way around,
    /// dart-lang/language#4382); one it writes takes the `finally`'s.
    /// Only a `finally` with no effect at all, not even a split, is skipped:
    /// after any other one a variable that the `try` writes is not definitely
    /// unassigned.
    pub(crate) fn attach_finally(
        &mut self,
        cx: &mut Body,
        before_try: &Flow,
        after_try: &Flow,
        before_finally: &Flow,
        after_finally: &Flow,
    ) -> Flow {
        if cx.same_model(before_finally, after_finally) {
            return after_try.clone();
        }
        if before_finally == before_try && before_try == after_try {
            return after_finally.clone();
        }
        let mut result = after_try.clone();
        if result.locally_reachable() && !after_finally.locally_reachable() {
            result.reachable = false;
            result.dead_at = after_finally.dead_at;
        }
        let mut reapply = Vec::new();
        let n = after_try.vars.len().max(after_finally.vars.len());
        for i in 0..n {
            let id = LocalId(i as u32);
            let (v1, v3) = (after_try.model(id), after_finally.model(id));
            if v1 == v3 {
                continue;
            }
            let (v1, v3) = match (v1, v3) {
                (Some(v1), Some(v3)) => (v1, v3),
                (None, Some(v3)) => {
                    *flow_slot(&mut result, id) = Some(v3.clone());
                    continue;
                }
                _ => continue,
            };
            let v2 = before_finally.model(id);
            let (chain, version) = if !v3.captured && v2.is_none_or(|v2| v2.version == v3.version) {
                if v1.version != v3.version {
                    reapply.push((id, v1.version, v3.version));
                }
                let chain = if self.sound_flow() {
                    self.rebase_promotions(&v3.chain, &v1.chain)
                } else {
                    self.rebase_promotions(&v1.chain, &v3.chain)
                };
                (chain, v1.version)
            } else {
                (v3.chain.clone(), v3.version)
            };
            let mut m = VarModel {
                chain,
                tested: v3.tested.clone(),
                assigned: v1.assigned || v3.assigned,
                unassigned: v3.unassigned,
                captured: v3.captured,
                version,
                history: None,
            };
            m.history = history_of(&m, v1, v3);
            *flow_slot(&mut result, id) = Some(m);
        }
        for (id, to, from) in reapply {
            if after_finally.model(id).is_some_and(|m| m.captured) {
                continue;
            }
            let base = Base::Local(id);
            self.apply_property_promotions(
                cx,
                (base, to),
                (base, from),
                after_finally,
                &mut result,
            );
        }
        result
    }

    /// `_applyPropertyPromotions` (3.6.2 `flow_analysis.dart:3860-3922`): the
    /// promotions of the properties of `from` (the base's version in the
    /// `finally`) at the end of the `finally`, rebased onto those of the same
    /// properties of `to` (its version after the `try`).
    fn apply_property_promotions(
        &mut self,
        cx: &mut Body,
        to: (Base, u32),
        from: (Base, u32),
        after_finally: &Flow,
        result: &mut Flow,
    ) {
        let mut names: Vec<(SymbolId, LocalId)> = cx
            .fields
            .iter()
            .filter(|((b, v, _), _)| (*b, *v) == from)
            .map(|((_, _, name), &id)| (*name, id))
            .collect();
        names.sort_by_key(|&(_, id)| id.0);
        for (name, finally_property) in names {
            let after_try_property = match cx.fields.get(&(to.0, to.1, name)) {
                Some(&id) => id,
                None => {
                    let local = cx.local(finally_property).clone();
                    let id = LocalId(cx.locals.len() as u32);
                    cx.locals.push(local);
                    cx.fields.insert((to.0, to.1, name), id);
                    id
                }
            };
            self.apply_property_promotions(
                cx,
                (Base::Local(after_try_property), 0),
                (Base::Local(finally_property), 0),
                after_finally,
                result,
            );
            let Some(after_finally_model) = after_finally.model(finally_property) else {
                continue;
            };
            let new_model = match result.model(after_try_property) {
                Some(m) => m.clone(),
                None => {
                    result.declare(after_try_property);
                    result.initialize(after_try_property);
                    result.model(after_try_property).cloned().unwrap()
                }
            };
            let rebased = self.rebase_promotions(&after_finally_model.chain, &new_model.chain);
            if rebased != new_model.chain {
                *flow_slot(result, after_try_property) = Some(VarModel {
                    chain: rebased,
                    tested: new_model.tested,
                    assigned: true,
                    unassigned: false,
                    captured: new_model.captured,
                    version: new_model.version,
                    history: None,
                });
            }
        }
    }

    /// `rebasePromotedTypes(this, base)`: `base` followed by the first suffix of
    /// `this` that starts strictly below the last type of `base`.
    fn rebase_promotions(&mut self, this: &[TypeId], base: &[TypeId]) -> Vec<TypeId> {
        let Some(&other) = base.last() else {
            return this.to_vec();
        };
        for (i, &t) in this.iter().enumerate() {
            if self.sub(t, other) && self.valid_step(other, t) {
                let mut r = base.to_vec();
                r.extend_from_slice(&this[i..]);
                return r;
            }
        }
        base.to_vec()
    }

    /// `promote(x, T)`: promotion by a type test (`is`, `as`).
    pub(crate) fn promote(&mut self, flow: &mut Flow, id: LocalId, declared: TypeId, t: TypeId) {
        let s = flow.current_type(id, declared);
        self.promote_from(flow, id, s, t);
    }

    /// [`Self::promote`] of a reference whose type (`_Reference._type`) is `s`,
    /// which is not always the variable's current one: the true branch of
    /// `tryPromoteForTypeCheck`, or `tryPromoteForTypeCast`.
    pub(crate) fn promote_from(&mut self, flow: &mut Flow, id: LocalId, s: TypeId, t: TypeId) {
        // Also in unreachable code: the model's `tryPromoteForTypeCheck` does
        // not look at reachability (`flow_analysis.dart`), and dead code stays
        // resolved with the promotions.
        if flow.model(id).is_none_or(|m| m.captured) {
            return;
        }
        // `tryPromoteForTypeCheck` (3.6.2 `flow_analysis.dart:2534-2542`):
        // `tryPromoteToType` gives `T` when `T <: S`, and [`Self::valid_step`]
        // tells whether the result promotes. Before Dart 3.9 mutual and different
        // subtypes (`dynamic Function()` and `void Function()`) do.
        // A test that does not promote records no type of interest.
        let t1 = if self.sub(t, s) {
            Some(t)
        } else {
            // S is X (bound R) or X & R: promotes to X & T if T <: R.
            match self.table.get(s).clone() {
                // `X?` too (`_promotedTypeParameterTypeNullability`, 6.11
                // `type_system.dart:2104-2121`): the result is only nullable when both
                // are, so that `X? & int` without the promotion is `X` (`dynamic` and `void` are nullable).
                Type::TypeParameter { param, nullable } if param != self.core.unknown_param => {
                    let b = self.table.param(param).bound;
                    if self.sub(t, b) {
                        let nullable = nullable && self.sub(self.core.null, t);
                        Some(self.table.intern(Type::Intersection {
                            param,
                            bound: t,
                            nullable,
                        }))
                    } else {
                        None
                    }
                }
                Type::Intersection {
                    param,
                    bound,
                    nullable,
                } => {
                    if self.sub(t, bound) {
                        let nullable = nullable && self.sub(self.core.null, t);
                        Some(self.table.intern(Type::Intersection {
                            param,
                            bound: t,
                            nullable,
                        }))
                    } else {
                        None
                    }
                }
                _ => None,
            }
        };
        let Some(t1) = t1.filter(|&t1| self.valid_step(s, t1)) else {
            return;
        };
        if let Some(Some(mm)) = flow.vars.get_mut(id.0 as usize) {
            if !contains_type(&mm.tested, t, self.table) {
                mm.tested.push(t);
            }
            mm.chain.push(t1);
        }
        if matches!(self.table.get(t1), Type::Never) {
            flow.set_unreachable();
        }
    }

    /// The false branch of `x is T` (`tryPromoteForTypeCheck`, 3.6.2
    /// `flow_analysis.dart:2544-2557`, with the `_finishTypeTest` of `:2633-2664`):
    /// the factored type goes straight into the chain, without the true branch's
    /// `tryPromoteToType` (`FutureOr<void>` minus `Future` is `void`, which is a
    /// supertype), and `T` is recorded as tested.
    pub(crate) fn promote_factored(
        &mut self,
        flow: &mut Flow,
        id: LocalId,
        previous: TypeId,
        factored: TypeId,
        the_tested: TypeId,
    ) {
        let Some(m) = flow.model(id) else { return };
        if m.captured {
            return;
        }
        let nothing_left = self.is_bottom(factored);
        let promotes = !nothing_left && self.valid_step(previous, factored);
        if let Some(Some(mm)) = flow.vars.get_mut(id.0 as usize) {
            if !contains_type(&mm.tested, the_tested, self.table) {
                mm.tested.push(the_tested);
            }
            if promotes {
                mm.chain.push(factored);
            }
        }
        if nothing_left && self.sound_flow() {
            flow.set_unreachable();
        }
    }

    /// `tryMarkNonNullable` of a variable: a check for `null` records no type of
    /// interest. What is known to be `null` does not go on.
    pub(crate) fn promote_non_null(&mut self, flow: &mut Flow, id: LocalId, declared: TypeId) {
        let current = flow.current_type(id, declared);
        self.mark_non_nullable(flow, id, current);
        if matches!(self.table.get(current), Type::Null)
            && flow.model(id).is_some_and(|m| !m.captured)
        {
            flow.set_unreachable();
        }
    }

    /// `tryMarkNonNullable` of a reference whose type is `previous` (a
    /// property's or `this`'s unpromoted type): appends **NonNull**(`previous`)
    /// to the chain without comparing it with the current promotion, records no
    /// tested type and does not change reachability (`_finishTypeTest`).
    pub(crate) fn mark_non_nullable(&mut self, flow: &mut Flow, id: LocalId, previous: TypeId) {
        let nn = self.non_null_promotion(previous);
        if !self.valid_step(previous, nn) {
            return;
        }
        let Some(Some(m)) = flow.vars.get_mut(id.0 as usize) else {
            return;
        };
        if !m.captured && m.chain.last() != Some(&nn) {
            m.chain.push(nn);
        }
    }

    /// `soundFlowAnalysisEnabled`: from Dart 3.9 on, the language of the library
    /// trusts null safety, and a test that the types decide has one way out.
    pub(crate) fn sound_flow(&self) -> bool {
        self.current_unit.is_some_and(|unit| {
            let library = self.program.unit(unit).library;
            let features = &self.program.library(library).features;
            features.has(dartforge_frontend::Feature::SoundFlowAnalysis)
        })
    }

    /// `isValidPromotionStep` (3.14.5 `flow_analysis.dart:7229-7247`) from
    /// `previous` to its subtype `new`. With sound flow analysis a type that
    /// is also a supertype of the previous one (`List<dynamic>` of
    /// `List<Object?>`) does not promote.
    fn valid_step(&mut self, previous: TypeId, new: TypeId) -> bool {
        if same_type(previous, new, self.table) {
            return false;
        }
        !self.sound_flow() || !self.sub(previous, new)
    }

    /// `_isTypeCheckGuaranteedToFailWithSoundNullSafety`, also of `==`: one of
    /// the types is `Null` and the other has no `null`.
    pub(crate) fn disjoint_by_null(&mut self, a: TypeId, b: TypeId) -> bool {
        self.sound_flow()
            && ((self.is_null_type(a) && self.is_non_nullable(b))
                || (self.is_null_type(b) && self.is_non_nullable(a)))
    }

    /// `_isGuaranteedNonNullWithSoundNullSafety`.
    pub(crate) fn never_null(&mut self, t: TypeId) -> bool {
        self.sound_flow() && self.is_non_nullable(t)
    }

    /// `_isNullType`: a value of type `t` is certainly `null`.
    pub(crate) fn is_null_type(&mut self, t: TypeId) -> bool {
        !self.table.is_invalid(t) && !self.is_non_nullable(t) && self.sub(t, self.core.null)
    }

    /// **NonNull**(`T`) for promotion (`T?` of a type variable becomes `T`).
    pub(crate) fn non_null_promotion(&mut self, t: TypeId) -> TypeId {
        match self.table.get(t).clone() {
            Type::Null => self.core.never,
            Type::FutureOr {
                arg,
                nullable: true,
            } => self.table.intern(Type::FutureOr {
                arg,
                nullable: false,
            }),
            // NonNull(X) = X & NonNull(B) when the bound B is nullable (the
            // analyzer's promoteToNonNull): T? becomes T & Object.
            Type::TypeParameter { param, .. } if param != self.core.unknown_param => {
                let b = self.table.param(param).bound;
                let nb = self.non_null_promotion(b);
                if nb != b && !matches!(self.table.get(b), Type::Dynamic) {
                    self.table.intern(Type::Intersection {
                        param,
                        bound: nb,
                        nullable: false,
                    })
                } else {
                    self.table.intern(Type::TypeParameter {
                        param,
                        nullable: false,
                    })
                }
            }
            _ => self.non_null(t),
        }
    }

    /// `rebaseForward` (§7.10): what a condition variable stored holds again over
    /// the current state. The promotions only do for a variable not written since
    /// then (same version); what was tested, assigned or captured there stays so.
    pub(crate) fn reapply(&mut self, current: &Flow, stored: &Flow) -> Flow {
        let mut r = current.clone();
        // Of two paths of the same dead code, the stored one is not an exit.
        if !stored.reachable
            && current.locally_reachable()
            && (current.reachable || stored.dead_at != current.dead_at)
        {
            r.set_unreachable();
        }
        for (i, g) in stored.vars.iter().enumerate() {
            let Some(g) = g else { continue };
            let id = LocalId(i as u32);
            let Some(c) = r.model(id) else {
                // A property first read in the stored state.
                *flow_slot(&mut r, id) = Some(g.clone());
                continue;
            };
            if same_model(c, g) {
                continue;
            }
            let c = c.clone();
            let captured = g.captured || c.captured;
            let chain = if captured {
                Vec::new()
            } else if g.version == c.version {
                self.rebase_promotions(&g.chain, &c.chain)
            } else {
                c.chain.clone()
            };
            let mut m = VarModel {
                chain,
                tested: join_tested(&g.tested, &c.tested, self.table),
                assigned: g.assigned || c.assigned,
                unassigned: g.unassigned && c.unassigned,
                captured,
                version: c.version,
                history: None,
            };
            m.history = history_of(&m, g, &c);
            r.vars[i] = Some(m);
        }
        r
    }

    /// `inheritTested`: the types tested up to the end of a loop's body are of
    /// interest after the loop, however it was left.
    pub(crate) fn inherit_tested(&mut self, flow: &mut Flow, body_end: &Flow) {
        for (m, o) in flow.vars.iter_mut().zip(&body_end.vars) {
            let (Some(m), Some(o)) = (m, o) else { continue };
            let before = m.tested.len();
            add_tested(&mut m.tested, &o.tested, self.table);
            if m.tested.len() != before {
                m.history = None;
            }
        }
    }

    /// `assign(x, T)`: demotes and applies promotion by type of interest.
    /// `reason`: the write's `DemoteViaExplicitWrite`, which goes into the
    /// history of each undone type.
    pub(crate) fn assign_flow(
        &mut self,
        flow: &mut Flow,
        id: LocalId,
        declared: TypeId,
        written: TypeId,
        reason: Option<NonPromotionReason>,
    ) {
        self.write_flow(flow, id, declared, written, true, reason);
    }

    /// A write with or without promotion by type of interest (the
    /// initialization of a `final` variable or one without a written type does
    /// not promote, `_initialize`).
    pub(crate) fn write_flow(
        &mut self,
        flow: &mut Flow,
        id: LocalId,
        declared: TypeId,
        written: TypeId,
        toi: bool,
        reason: Option<NonPromotionReason>,
    ) {
        let Some(m) = flow.model(id).cloned() else {
            return;
        };
        let mut m = m;
        let assigned_before = m.assigned;
        m.assigned = true;
        m.unassigned = false;
        m.version = new_version();
        if m.captured {
            m.history = None;
        } else {
            let chain_before = m.chain.clone();
            // A written `InvalidType` is a subtype of everything (it promotes to the
            // non-nullable of the declared type like a `Never`); writing `dynamic`
            // to a typed local is an implicit cast: the effective written type is
            // the declared one.
            let written = if self.table.is_invalid(written) && !self.is_dynamic(declared) {
                self.core.never
            } else if self.is_dynamic(written) && !self.is_dynamic(declared) {
                declared
            } else {
                written
            };
            // demote (`_demoteViaAssignment`): the chain is decreasing, so what
            // remains is a prefix; each undone type goes into the history, from
            // the last to the first (the first undone ends up in front).
            let mut chain: Vec<TypeId> = Vec::new();
            for &t in &m.chain {
                if self.sub(written, t) {
                    chain.push(t);
                }
            }
            let mut history = m.history.clone();
            if let Some(reason) = &reason {
                for &t in m.chain[chain.len()..].iter().rev() {
                    history = Some(Rc::new(History {
                        ty: t,
                        reason: reason.clone(),
                        previous: history,
                    }));
                }
            }
            // toi_promote
            if !toi {
                if !self.sub(written, declared) {
                    chain.clear();
                }
            } else if self.sub(written, declared) {
                let provisional = chain.last().copied().unwrap_or(declared);
                if !same_type(written, provisional, self.table) {
                    let mut interesting: Vec<TypeId> = Vec::new();
                    let nn = self.non_null_promotion(declared);
                    if nn != declared {
                        interesting.push(nn);
                    }
                    for &t in &m.tested {
                        interesting.push(t);
                        let nt = self.non_null_promotion(t);
                        interesting.push(nt);
                    }
                    interesting.retain(|&t| self.valid_step(provisional, t));
                    interesting.dedup();
                    if contains_type(&interesting, written, self.table) {
                        chain.push(written);
                    } else {
                        let mut p3: Vec<TypeId> = Vec::new();
                        for &t in &interesting {
                            if self.sub(written, t)
                                && self.sub(t, provisional)
                                && !contains_type(&p3, t, self.table)
                            {
                                p3.push(t);
                            }
                        }
                        let mut best = None;
                        for &t in &p3 {
                            if p3.iter().all(|&u| self.sub(t, u)) {
                                best = Some(t);
                                break;
                            }
                        }
                        if let Some(t) = best {
                            chain.push(t);
                        }
                    }
                }
            } else {
                chain.clear();
            }
            // `PromotionModel.write`: with no change in the chain of an already
            // assigned variable, the new model does not carry history; otherwise it
            // carries the demotion's. Before Dart 3.9 the tested types are dropped
            // when the promotion goes away entirely (dart-lang/language#4380).
            if chain == chain_before && assigned_before {
                m.history = None;
            } else {
                if chain.is_empty() && !chain_before.is_empty() && !self.sound_flow() {
                    m.tested.clear();
                }
                m.history = history;
            }
            m.chain = chain;
        }
        *flow_slot(flow, id) = Some(m);
    }
}

fn flow_slot(f: &mut Flow, id: LocalId) -> &mut Option<VarModel> {
    let i = id.0 as usize;
    if f.vars.len() <= i {
        f.vars.resize(i + 1, None);
    }
    &mut f.vars[i]
}

/// The joined properties of a base (`_joinProperties`): each promotable
/// property read on both paths (under `first` in `a`, `second` in `b`) gets a
/// new synthetic under `joined`, with the join of the two models when both
/// paths have one, and the same for its own properties.
fn join_properties(
    cx: &mut Body,
    table: &TypeTable,
    a: &Flow,
    b: &Flow,
    r: &mut Flow,
    [first, second, joined]: [(Base, u32); 3],
) {
    let mut names: Vec<(SymbolId, LocalId, LocalId)> = Vec::new();
    for (&(base, version, name), &x) in cx.fields.iter() {
        if (base, version) == first
            && let Some(&y) = cx.fields.get(&(second.0, second.1, name))
        {
            names.push((name, x, y));
        }
    }
    names.sort_by_key(|&(_, x, _)| x.0);
    for (name, x, y) in names {
        let local = cx.local(x).clone();
        let id = LocalId(cx.locals.len() as u32);
        cx.locals.push(local);
        cx.fields.insert((joined.0, joined.1, name), id);
        if let (Some(mx), Some(my)) = (a.model(x), b.model(y)) {
            *flow_slot(r, id) = Some(join_model(mx, my, table));
        }
        let bases = [x, y, id].map(|l| (Base::Local(l), 0));
        join_properties(cx, table, a, b, r, bases);
    }
}

/// The same model, apart from the history.
fn same_model(x: &VarModel, r: &VarModel) -> bool {
    x.chain == r.chain
        && x.tested == r.tested
        && x.assigned == r.assigned
        && x.unassigned == r.unassigned
        && x.captured == r.captured
        && x.version == r.version
}

/// `_identicalOrNew`: a new model has no history, and one equal to one of the
/// two it came from is that one.
fn history_of(m: &VarModel, first: &VarModel, second: &VarModel) -> Option<Rc<History>> {
    [first, second]
        .into_iter()
        .find(|x| same_model(x, m))
        .and_then(|x| x.history.clone())
}

/// Adds the types of `more` that are not in `tested` yet.
fn add_tested(tested: &mut Vec<TypeId>, more: &[TypeId], table: &TypeTable) {
    for &t in more {
        if !contains_type(tested, t, table) {
            tested.push(t);
        }
    }
}

/// `joinTested`: the union.
fn join_tested(a: &[TypeId], b: &[TypeId], table: &TypeTable) -> Vec<TypeId> {
    let mut r = a.to_vec();
    add_tested(&mut r, b, table);
    r
}

/// `joinPM`: chains by the longest common subsequence, tested types by the
/// union. The history is only kept when the result is one of the two models
/// (`PromotionModel.join` returns `first` or `second` unchanged).
fn join_model(a: &VarModel, b: &VarModel, table: &TypeTable) -> VarModel {
    let mut r = join_model_without_history(a, b, table);
    r.history = history_of(&r, a, b);
    r
}

fn join_model_without_history(a: &VarModel, b: &VarModel, table: &TypeTable) -> VarModel {
    let chain: Vec<TypeId> = a
        .chain
        .iter()
        .copied()
        .filter(|&t| contains_type(&b.chain, t, table))
        .collect();
    VarModel {
        chain,
        tested: join_tested(&a.tested, &b.tested, table),
        assigned: a.assigned && b.assigned,
        unassigned: a.unassigned && b.unassigned,
        captured: a.captured || b.captured,
        version: if a.version == b.version {
            a.version
        } else {
            new_version()
        },
        history: None,
    }
}
