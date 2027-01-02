//! The SDK compiled from source in the lowering (P5c/P5d, δ; docs/NATIVO-PLANO.md §7).
//!
//! The seven libraries of
//! `sdk_module::SOURCE_LIBRARIES` are Dart code compiled like that of the
//! program, each one in its own module (an object in the cache), and the program calls them
//! through the stable symbols. Three things change relative to the closed world:
//!
//! 1. **Call by selector.** A public instance member of an SDK
//!    class may be overridden by a program class, which the SDK does not
//!    know when it is compiled. The call goes through the selector (`c:m`, `g:x`,
//!    `s:x`; the private name carries `@<library>`), which the method table of the
//!    dynamic class resolves (`llvm/selectors.rs`, `runtime/selectors.rs`).
//!    A call that only the library of the class can override stays direct (or through the
//!    closed-world `switch` of `members.rs`): a private
//!    member, or a private class whose subtypes in the library are all
//!    private.
//! 2. **Adapters.** Each instance member gets the uniform entries
//!    that the method table points to: `<symbol>$c` (call), `$g` (read: the
//!    getter, the field, or the tear-off of a method) and `$s` (write), with the
//!    closure convention (`i64 (i64 receiver, ptr args, ptr desc)`).
//! 3. **`external`.** The patch member (`patched_by`) is the body; a native
//!    (`vm:external-name`) is the runtime function of the `natives.rs` table; whatever
//!    has no implementation (a pending native, a VM intrinsic) is a
//!    diagnostic — the member that calls it is **rejected** in the SDK module
//!    (`sdk_module`), with the reason, and never emitted wrong.

use super::fn_builder::FnBuilder;
use super::match_cache::Matched;
use super::members::{Evaluated, linearization, subclass_of};
use crate::context::Context;
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{
    ClassId, FunctionElement, FunctionElementId, FunctionKind, LibraryId, UnitId, VariableId,
};
use dartforge_frontend::ast::ParameterKind;
use dartforge_types::override_checks::Forwarder;

/// What the selector does with the member.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccessKind {
    /// `o.m(…)`.
    Call,
    /// `o.x`.
    Read,
    /// `o.x = v`.
    Write,
}

/// The text of the selector: `c:m`, `g:x`, `s:x`; a private name carries
/// `@<library>` (two `_m`s of different libraries are different
/// members). The `_=` of the key of a setter in the element tables is dropped
/// (`==` and `[]=` are operators, not setters).
pub fn selector_string(ctx: &Context, ty: AccessKind, name_str: &str, lib: LibraryId) -> String {
    let p = match ty {
        AccessKind::Call => "c",
        AccessKind::Read => "g",
        AccessKind::Write => "s",
    };
    let name_str = name_str.strip_suffix("_=").unwrap_or(name_str);
    if name_str.starts_with('_') {
        format!("{p}:{name_str}@{}", ctx.library_name(lib))
    } else {
        format!("{p}:{name_str}")
    }
}

/// No class outside the library of `cid` can be a subtype of it: it and
/// all its subtypes in the library are private.
pub fn closed_class(ctx: &Context, cid: ClassId) -> bool {
    let class = &ctx.program.classes[cid.0 as usize];
    if !ctx.symbol_name(class.name).starts_with('_') {
        return false;
    }
    ctx.subtypes(cid).iter().all(|&k| {
        let c = &ctx.program.classes[k.0 as usize];
        c.library != class.library || ctx.symbol_name(c.name).starts_with('_')
    })
}

/// The member `name` of `cid` can only be overridden inside its
/// library (the closed world of `members.rs` holds for it).
pub fn closed_member(ctx: &Context, cid: ClassId, name_str: &str) -> bool {
    let class = &ctx.program.classes[cid.0 as usize];
    if !ctx.program.library(class.library).is_sdk {
        // Program class: the program knows all its subtypes, except those that
        // left it in a reload or that an edit may bring.
        return !ctx.has_strangers(cid);
    }
    name_str.starts_with('_') || closed_class(ctx, cid) || class_closed_by_modifier(ctx, cid)
}

/// The Dart 3 class modifiers close `cid` in its library:
/// it is `final` or `sealed`, and every subtype of it in the program is from the same
/// library and `final`, `sealed` or private — no outside code can
/// extend it, implement it or override a member of it. That is the case of
/// `String`, `int`, `double`, `num` and `bool`: without this, `s.codeUnitAt(i)`
/// with `s` statically a `String` went through the selector and the uniform entry, which
/// checks the arguments in the RTI (writing the headers of `dart:_http`
/// made hundreds of those calls per request).
pub fn class_closed_by_modifier(ctx: &Context, cid: ClassId) -> bool {
    let class = &ctx.program.classes[cid.0 as usize];
    if !(class.modifiers.final_ || class.modifiers.sealed) {
        return false;
    }
    ctx.subtypes(cid).iter().all(|&k| {
        let c = &ctx.program.classes[k.0 as usize];
        c.library == class.library
            && (c.modifiers.final_
                || c.modifiers.sealed
                || ctx.symbol_name(c.name).starts_with('_'))
    })
}

/// The fixed runtime class ids (`layout::cid`, below `FIRST_FREE_CID`) of the
/// instantiable classes that are subtypes of `cid`, sorted, and whether every
/// instantiable subtype has one. `int` is `{SMI, MINT}`, `num` is `{SMI, MINT,
/// DOUBLE}`, `String` is the two string classes, `bool` is `{BOOL}`; `List`
/// has the three core lists among many subtypes without a fixed id
/// (`ListBase`, the typed lists' views, program classes). Abstract and
/// sealed classes, mixins and classes of libraries that are not compiled have
/// no instances, so they do not count.
pub fn fixed_subtype_cids(ctx: &Context, cid: ClassId) -> (Vec<i64>, bool) {
    let mut fixed = Vec::new();
    // A record with a named field has the class of its shape (`records.rs`,
    // `SHAPE_BASE_ID + k`), created while the program is lowered and absent from
    // the class hierarchy: `_Record` alone is not every `Record`.
    let class = &ctx.program.classes[cid.0 as usize];
    let mut all = !(ctx.symbol_name(class.name) == "Record"
        && ctx.program.library(class.library).uri == "dart:core");
    for &k in ctx.subtypes(cid).iter() {
        let class = &ctx.program.classes[k.0 as usize];
        if !ctx.compiled_library(class.library)
            || class.modifiers.is_abstract()
            || super::members::is_mixin(ctx, k)
        {
            continue;
        }
        match ctx.class_id_of(k) {
            Some(id) if i64::from(id) < dartforge_runtime::layout::FIRST_FREE_CID => {
                fixed.push(i64::from(id))
            }
            _ => all = false,
        }
    }
    fixed.sort_unstable();
    fixed.dedup();
    (fixed, all)
}

/// The maximal runs of consecutive cids of `cids` (sorted), as `(low, high)`.
fn cid_ranges(cids: &[i64]) -> Vec<(i64, i64)> {
    let mut ranges: Vec<(i64, i64)> = Vec::new();
    for &c in cids {
        match ranges.last_mut() {
            Some((_, high)) if *high + 1 == c => *high = c,
            _ => ranges.push((c, c)),
        }
    }
    ranges
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// `cls` (the class of a value, `dartforge_value_class`) is a subclass of the
    /// class `c` of runtime id `id`, as `I1`.
    ///
    /// The class graph answers through the bitmap of the target
    /// (`dartforge_is_subclass`, the emitter's `df.subclass`: the context, the
    /// width, the table, the map and the word — some fourteen instructions and
    /// four branches). A class whose instantiable subtypes all have fixed cids
    /// ([`fixed_subtype_cids`]) and that no code outside its library can
    /// implement (`final`/`sealed` with closed subtypes, or private) is a
    /// comparison with those cids — `v is int` is `cid - SMI <u 2`, like the
    /// VM's type testing stub for a cid range. When only some subtypes have a
    /// fixed cid (`List`: the three core lists), those are a fast path before
    /// the bitmap, which keeps answering for the rest (`ListBase`, the views,
    /// program classes, and whatever a later generation adds). `null`
    /// (`NULL`) never takes the fast path: the caller decides it.
    pub fn subclass_test(&mut self, cls: Operand, c: ClassId, id: u32) -> Operand {
        let (mut fixed, all) = fixed_subtype_cids(self.ctx, c);
        fixed.retain(|&x| x != i64::from(dartforge_runtime::layout::cid::NULL));
        let ranges = cid_ranges(&fixed);
        let closed = closed_class(self.ctx, c) || class_closed_by_modifier(self.ctx, c);
        if fixed.is_empty() || ranges.len() > 2 {
            return self.subclass_bitmap(cls, id);
        }
        let fast = self.cid_in_ranges(cls.clone(), &ranges);
        if all && closed {
            return fast;
        }
        let b_fast = self.current_block;
        let b_slow = self.new_block();
        let b_join = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: fast,
            then_block: b_join,
            else_block: b_slow,
        });
        self.set_block(b_slow);
        let slow = self.subclass_bitmap(cls, id);
        let b_slow_end = self.current_block;
        self.terminate(Terminator::Branch(b_join));
        self.set_block(b_join);
        self.emit(
            Instruction::Phi {
                incoming: vec![
                    (b_fast, Operand::Constant(Constant::Bool(true))),
                    (b_slow_end, slow),
                ],
                ty: Type::I1,
            },
            Type::I1,
        )
    }

    /// `cls <: id` through the subtype bitmap of the runtime (`dartforge_is_subclass`).
    fn subclass_bitmap(&mut self, cls: Operand, id: u32) -> Operand {
        let sub = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_is_subclass".to_string(),
                args: vec![
                    (cls, Type::I64),
                    (Operand::Constant(Constant::Int(i64::from(id))), Type::I64),
                ],
                ret_ty: Type::I8,
            },
            Type::I8,
        );
        self.emit(
            Instruction::ICmp(ICmpOp::Ne, sub, Operand::Constant(Constant::Int(0))),
            Type::I1,
        )
    }

    /// `cls` is in some of the `ranges` of cids: `cls == low` for a single one,
    /// `cls - low <u high - low + 1` for a run, joined by `or`.
    fn cid_in_ranges(&mut self, cls: Operand, ranges: &[(i64, i64)]) -> Operand {
        let mut result: Option<Operand> = None;
        for &(low, high) in ranges {
            let test = if low == high {
                self.emit(
                    Instruction::ICmp(
                        ICmpOp::Eq,
                        cls.clone(),
                        Operand::Constant(Constant::Int(low)),
                    ),
                    Type::I1,
                )
            } else {
                let shifted = self.emit(
                    Instruction::Sub(cls.clone(), Operand::Constant(Constant::Int(low))),
                    Type::I64,
                );
                self.emit(
                    Instruction::ICmp(
                        ICmpOp::Ult,
                        shifted,
                        Operand::Constant(Constant::Int(high - low + 1)),
                    ),
                    Type::I1,
                )
            };
            result = Some(match result {
                None => test,
                Some(previous) => self.emit(Instruction::Or(previous, test), Type::I1),
            });
        }
        result.unwrap_or(Operand::Constant(Constant::Bool(false)))
    }

    /// `recv.<selector>(evaluated)` through the uniform convention; the result is
    /// `Ref`.
    pub fn call_by_selector(
        &mut self,
        recv: Operand,
        selector: String,
        evaluated: &[Evaluated],
    ) -> Operand {
        self.call_by_selector_with_tuple(
            recv,
            selector,
            evaluated,
            Operand::Constant(Constant::Int(0)),
        )
    }

    pub(super) fn call_by_selector_with_tuple(
        &mut self,
        recv: Operand,
        selector: String,
        evaluated: &[Evaluated],
        tuple_types: Operand,
    ) -> Operand {
        let recv = self.coerce(recv, Type::Ref);
        let mut args = Vec::with_capacity(evaluated.len());
        for (n, v) in evaluated {
            if n.is_none() {
                let v = self.coerce(v.clone(), Type::Ref);
                args.push(v);
            }
        }
        let mut named: Vec<(String, Operand)> = evaluated
            .iter()
            .filter_map(|(n, v)| n.map(|n| (self.ctx.symbol_name(n).to_string(), v.clone())))
            .collect();
        named.sort_by(|a, b| a.0.cmp(&b.0));
        let mut names = Vec::with_capacity(named.len());
        for (n, v) in named {
            let v = self.coerce(v, Type::Ref);
            args.push(v);
            names.push(n);
        }
        self.emit_call_with_check(
            Instruction::CallSelector {
                selector,
                recv,
                args,
                names,
                tuple_types,
            },
            Type::Ref,
        )
    }

    /// `recv.name(evaluated)` through the selector, with the private name of the library
    /// of the current unit.
    pub fn call_by_name(
        &mut self,
        recv: Operand,
        ty: AccessKind,
        name_str: &str,
        evaluated: &[Evaluated],
    ) -> Operand {
        let lib = self.ctx.program.unit(self.unit_id).library;
        let s = selector_string(self.ctx, ty, name_str, lib);
        self.call_by_selector(recv, s, evaluated)
    }

    /// [`Self::call_by_name`] with the receiver `target` of a known static
    /// type: if all the arguments have a guaranteed type, through the typed
    /// selector (`typed_entry.rs`), which only checks the covariant ones.
    pub fn call_by_name_typed(
        &mut self,
        recv: Operand,
        target: dartforge_frontend::ast::ExprId,
        ty: AccessKind,
        name_str: &str,
        evaluated: &[Evaluated],
    ) -> Operand {
        let typed = self
            .ctx
            .get_type(self.unit_id, target)
            .is_some_and(|t| !self.dynamic_type(t));
        self.call_by_name_with_typed_receiver(recv, typed, ty, name_str, evaluated)
    }

    /// [`Self::call_by_name_typed`] with the decision about the receiver already
    /// taken (`typed_receiver`: its static type is known).
    pub fn call_by_name_with_typed_receiver(
        &mut self,
        recv: Operand,
        typed_receiver: bool,
        ty: AccessKind,
        name_str: &str,
        evaluated: &[Evaluated],
    ) -> Operand {
        let lib = self.ctx.program.unit(self.unit_id).library;
        let s = selector_string(self.ctx, ty, name_str, lib);
        let s = if typed_receiver
            && matches!(ty, AccessKind::Call | AccessKind::Write)
            && self.typed_entry_serves(evaluated)
        {
            super::typed_entry::typed_selector(&s)
        } else {
            s
        };
        self.call_by_selector(recv, s, evaluated)
    }

    /// Hook of `call_member` (source SDK): the instance member of an
    /// SDK class goes through the selector, unless only its library
    /// can override it and it has **one** implementation, which is a method
    /// (a direct call). A getter or setter of the program also uses the
    /// selector when some concrete implementation is a field: the dispatch
    /// through functions of `members.rs` cannot represent that implicit accessor,
    /// and would go to the one it overrides. `receiver`: see
    /// [`Self::call_member_on`].
    pub fn call_source_member(
        &mut self,
        recv: Operand,
        receiver: Option<ClassId>,
        decl_fid: usize,
        evaluated: &[Evaluated],
    ) -> Option<Operand> {
        if self.in_adapter {
            return None;
        }
        let f = &self.ctx.program.functions[decl_fid];
        let cid = f.class?;
        if f.static_ {
            return None;
        }
        let name_str = self.ctx.symbol_name(f.name).to_string();
        let key = if f.kind == FunctionKind::Setter {
            format!("{name_str}_=")
        } else {
            name_str.clone()
        };
        if f.kind == FunctionKind::Getter
            && name_str == "length"
            && let Some(ix) = self
                .enclosing_class
                .and_then(|c| super::typed_items::inherited_list(self.ctx, c, cid))
        {
            return Some(self.indexed_length(recv, ix));
        }
        let is_sdk = self
            .ctx
            .program
            .library(self.ctx.program.classes[cid.0 as usize].library)
            .is_sdk;
        // `this` of an extension type is not of a class below it, and a private name
        // may be, seen from another class, a member of another library.
        let seen = receiver
            .filter(|&c| {
                !self.ctx.is_extension_type(c)
                    && super::members::subclass_of(self.ctx, c, cid)
                    && (self.ctx.interner.lookup(&key)).is_some_and(|sym| {
                        private_origin(self.ctx, c, sym) == private_origin(self.ctx, cid, sym)
                    })
            })
            .unwrap_or(cid);
        if !is_sdk
            && (!matches!(
                f.kind,
                FunctionKind::Getter | FunctionKind::Setter | FunctionKind::ImplicitAccessor
            ) || !implementations(self.ctx, seen, &key)
                .iter()
                .any(|i| matches!(i, Implementation::Field(_))))
        {
            return None;
        }
        // A record with named fields is a shape of the program, not a class:
        // `Record`'s members are not closed in the SDK when shapes exist, or when an edit
        // may bring the first one.
        let open_record = (self.ctx.open_text || !self.ctx.record_shapes.is_empty())
            && [
                self.ctx.sdk_class("core", "Record"),
                self.ctx.sdk_class("core", "_Record"),
            ]
            .contains(&Some(cid));
        if is_sdk
            && !open_record
            && closed_member(self.ctx, cid, &name_str)
            && let [Implementation::Function(target)] = implementations(self.ctx, cid, &key)[..]
        {
            // The `this` of an SDK member is always `Ref`: a scalar `int`
            // becomes a `Smi` or a `_Mint` here (the `int` closed by a modifier
            // arrives with the receiver in `i64`; without the box, an even value or
            // one outside the `Smi` range would be read as a handle).
            let recv = self.coerce(recv, Type::Ref);
            let args = self.match_args(target, evaluated);
            let r = self.call_direct(target, Some(recv), args);
            let ret = self.return_repr(decl_fid);
            return Some(if matches!(ret, Type::Void) {
                Operand::Constant(Constant::Null)
            } else {
                self.coerce(r, ret)
            });
        }
        let ty = match f.kind {
            FunctionKind::Getter => AccessKind::Read,
            FunctionKind::Setter => AccessKind::Write,
            FunctionKind::ImplicitAccessor if evaluated.len() == 1 => AccessKind::Write,
            FunctionKind::ImplicitAccessor => AccessKind::Read,
            _ => AccessKind::Call,
        };
        if is_sdk && !open_record && closed_member(self.ctx, cid, &name_str) {
            let ret = match self.return_repr(decl_fid) {
                Type::Void => Type::Ref,
                t => t,
            };
            if let Some(r) = self.class_dispatch(&recv, cid, &key, ty, f.library, evaluated, ret) {
                let void = matches!(self.return_repr(decl_fid), Type::Void);
                return Some(if void {
                    Operand::Constant(Constant::Null)
                } else {
                    r
                });
            }
        }
        let s = selector_string(self.ctx, ty, &name_str, f.library);
        // Typed receiver and guaranteed arguments: the entry that only checks
        // the covariant ones (`typed_entry.rs`).
        let s = if matches!(ty, AccessKind::Call | AccessKind::Write)
            && self.typed_entry_serves(evaluated)
        {
            super::typed_entry::typed_selector(&s)
        } else {
            s
        };
        let tuple = if self.generic_function(decl_fid) {
            self.armed_tuple
                .clone()
                .unwrap_or(Operand::Constant(Constant::Int(0)))
        } else {
            Operand::Constant(Constant::Int(0))
        };
        let r = self.call_by_selector_with_tuple(recv, s, evaluated, tuple);
        if ty != AccessKind::Write {
            self.check_stranger_result(decl_fid, &r);
        }
        let ret = self.return_repr(decl_fid);
        Some(if matches!(ret, Type::Void) {
            Operand::Constant(Constant::Null)
        } else {
            self.coerce(r, ret)
        })
    }

    /// Few-target dispatch (P2) of a closed member (only its library
    /// implements it, and the whole program of that library is compiled) with 2 to
    /// [`FEW_TARGETS`] implementations: a `switch` on the class of the receiver
    /// chooses the direct call or the field access of each one — the same
    /// as the direct call of the single-implementation case, repeated per
    /// class —, and the selector stays in the `default` (a class that the module does not
    /// know). Without this, each access went through the selector and the uniform
    /// entry, which checks the arguments (the `_index`, `_data`,
    /// `_usedData` of maps and sets: two hierarchies in
    /// `compact_hash.dart`). `None`: no dispatch by class (the caller
    /// goes on through the selector).
    #[allow(clippy::too_many_arguments)]
    fn class_dispatch(
        &mut self,
        recv: &Operand,
        cid: ClassId,
        key: &str,
        ty: AccessKind,
        library: dartforge_elements::model::LibraryId,
        evaluated: &[Evaluated],
        ret: Type,
    ) -> Option<Operand> {
        let by_class = implementations_by_class(self.ctx, cid, key)?;
        let mut distinct: Vec<Implementation> = Vec::new();
        for (_, i) in &by_class {
            if !distinct.contains(i) {
                distinct.push(*i);
            }
        }
        // A class that only implements the interface answers through its
        // `noSuchMethod`: the selector reaches its forwarder.
        if distinct.len() < 2
            || distinct.len() > FEW_TARGETS
            || distinct.contains(&Implementation::NoSuchMethod)
        {
            return None;
        }
        // Calling a field (a stored closure) stays with the selector.
        if ty == AccessKind::Call
            && distinct
                .iter()
                .any(|i| matches!(i, Implementation::Field(_)))
        {
            return None;
        }
        let recv = self.coerce(recv.clone(), Type::Ref);
        let cls = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_value_class".to_string(),
                args: vec![(recv.clone(), Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let blocks: Vec<BlockId> = distinct.iter().map(|_| self.new_block()).collect();
        let pattern = self.new_block();
        let join = self.new_block();
        let cases = by_class
            .iter()
            .map(|(id, i)| {
                (
                    *id,
                    blocks[distinct
                        .iter()
                        .position(|d| d == i)
                        .expect("listed implementation")],
                )
            })
            .collect();
        self.terminate(Terminator::Switch {
            val: cls,
            default: pattern,
            cases,
        });
        let span = dartforge_diagnostics::Span { start: 0, end: 0 };
        let mut entries = Vec::new();
        for (i, &b) in distinct.iter().zip(&blocks) {
            self.set_block(b);
            let r = match (*i, ty) {
                (Implementation::Field(vid), AccessKind::Write) => {
                    let v = evaluated
                        .first()
                        .map(|(_, v)| v.clone())
                        .unwrap_or(Operand::Constant(Constant::Null));
                    let v = self.coerce(v, self.field_repr(vid));
                    self.store_field(recv.clone(), vid, v, span);
                    Operand::Constant(Constant::Null)
                }
                (Implementation::Field(vid), _) => {
                    self.read_field_with_late_direct(recv.clone(), vid, span)
                }
                (Implementation::NoSuchMethod, _) => unreachable!("dispatch by selector"),
                (Implementation::Function(target), _)
                | (Implementation::Application(target, _), _) => {
                    let saved = self.application_of;
                    if let Implementation::Application(f, application) = *i {
                        self.application_of = Some((f, application));
                    }
                    let args = self.match_args(target, evaluated);
                    let r = self.call_direct(target, Some(recv.clone()), args);
                    self.application_of = saved;
                    if matches!(self.return_repr(target), Type::Void) {
                        Operand::Constant(Constant::Null)
                    } else {
                        r
                    }
                }
            };
            if self.is_terminated() {
                continue;
            }
            let r = self.coerce(r, ret);
            entries.push((self.current_block, r));
            self.terminate(Terminator::Branch(join));
        }
        self.set_block(pattern);
        let name_str = key.strip_suffix("_=").unwrap_or(key);
        let s = selector_string(self.ctx, ty, name_str, library);
        let s = if matches!(ty, AccessKind::Call | AccessKind::Write)
            && self.typed_entry_serves(evaluated)
        {
            super::typed_entry::typed_selector(&s)
        } else {
            s
        };
        let r = self.call_by_selector(recv, s, evaluated);
        if !self.is_terminated() {
            let r = self.coerce(r, ret);
            entries.push((self.current_block, r));
            self.terminate(Terminator::Branch(join));
        }
        self.set_block(join);
        if entries.is_empty() {
            // Every path throws: the join is unreachable.
            return Some(Self::zero_value(ret));
        }
        Some(self.emit(
            Instruction::Phi {
                incoming: entries,
                ty: ret,
            },
            ret,
        ))
    }

    /// Hook of the field read: a subclass getter may override
    /// even the implicit getter of a field of the base class.
    pub fn read_source_field(&mut self, obj: Operand, vid: VariableId) -> Option<Operand> {
        if self.in_adapter {
            return None;
        }
        let v = &self.ctx.program.variables[vid.0 as usize];
        let cid = v.class?;
        let name_str = self.ctx.symbol_name(v.name).to_string();
        let is_sdk = self
            .ctx
            .program
            .library(self.ctx.program.classes[cid.0 as usize].library)
            .is_sdk;
        if !is_sdk {
            // The direct read of the field only holds if every concrete class of the
            // type has THIS field: a getter that overrides it, or another
            // field with the same name in a class that only implements the interface
            // (`class ScalarToken implements Token { final FileSpan span; }`
            // of `package:yaml`, at another position of the object), go through the selector.
            let only_this_field = implementations(self.ctx, cid, &name_str)
                .iter()
                .all(|i| *i == Implementation::Field(vid));
            if only_this_field {
                return None;
            }
        }
        if is_sdk
            && closed_member(self.ctx, cid, &name_str)
            && implementations(self.ctx, cid, &name_str)
                .iter()
                .all(|i| *i == Implementation::Field(vid))
        {
            return None;
        }
        let repr = self.field_repr(vid);
        if is_sdk
            && closed_member(self.ctx, cid, &name_str)
            && let Some(r) =
                self.class_dispatch(&obj, cid, &name_str, AccessKind::Read, v.library, &[], repr)
        {
            return Some(r);
        }
        let s = selector_string(self.ctx, AccessKind::Read, &name_str, v.library);
        let r = self.call_by_selector(obj, s, &[]);
        let t = super::members::variable_type(self.ctx, vid);
        self.check_stranger_value(Some(cid), t, &r);
        let repr = self.field_repr(vid);
        Some(self.coerce(r, repr))
    }

    /// Hook of the field write by assignment (source SDK): the field of
    /// an SDK class that a setter may override goes through the selector
    /// `s:x`, whose entry checks the value against the parameter of the setter that
    /// the object has (an override may take more than the field). `false`: the usual
    /// direct write holds, and `setter`, the one of the field to check against, is
    /// left to the caller.
    pub fn store_source_field(
        &mut self,
        obj: Operand,
        vid: VariableId,
        value: Operand,
        setter: Option<usize>,
    ) -> bool {
        if self.in_adapter {
            return false;
        }
        let v = &self.ctx.program.variables[vid.0 as usize];
        let Some(cid) = v.class else { return false };
        let is_sdk = self
            .ctx
            .program
            .library(self.ctx.program.classes[cid.0 as usize].library)
            .is_sdk;
        let name_str = self.ctx.symbol_name(v.name).to_string();
        // As in the read: direct only if every concrete class writes THIS
        // field (in the SDK, also if the member is closed).
        let only_this_field = implementations(self.ctx, cid, &format!("{name_str}_="))
            .iter()
            .all(|i| *i == Implementation::Field(vid));
        if only_this_field && (!is_sdk || closed_member(self.ctx, cid, &name_str)) {
            return false;
        }
        if is_sdk && closed_member(self.ctx, cid, &name_str) {
            if let Some(setter) = setter {
                self.check_target_covariants(setter, &obj, &[(None, value.clone())]);
                if self.is_terminated() {
                    return true;
                }
            }
            let written = self.class_dispatch(
                &obj,
                cid,
                &format!("{name_str}_="),
                AccessKind::Write,
                v.library,
                &[(None, value.clone())],
                Type::Ref,
            );
            if written.is_some() {
                return true;
            }
        }
        let s = selector_string(self.ctx, AccessKind::Write, &name_str, v.library);
        self.call_by_selector(obj, s, &[(None, value)]);
        true
    }

    /// `a == b` with the source SDK (§17.26 "Equality"): with a null side,
    /// `identical(a, b)`; otherwise `a.==(b)` by the dynamic class of `a`,
    /// except what `@df.equal_ref` decides inline (a small `int` on the left:
    /// the keys and the elements of most collections). The null tests stay in
    /// the HIR, where the optimizer folds a side known to be null.
    pub fn source_equality(&mut self, a: Operand, b: Operand) -> Operand {
        let zero = Operand::Constant(Constant::Int(0));
        let na = self.emit(
            Instruction::ICmp(ICmpOp::Eq, a.clone(), zero.clone()),
            Type::I1,
        );
        let nb = self.emit(
            Instruction::ICmp(ICmpOp::Eq, b.clone(), zero.clone()),
            Type::I1,
        );
        let any = self.emit(Instruction::Or(na, nb), Type::I1);
        let any = self.emit(Instruction::ICmp(ICmpOp::Ne, any, zero.clone()), Type::I1);
        let same = self.new_block();
        let values = self.new_block();
        let decided = self.new_block();
        let dynamic = self.new_block();
        let join = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: any,
            then_block: same,
            else_block: values,
        });
        self.set_block(same);
        let r0 = self.emit(
            Instruction::ICmp(ICmpOp::Eq, a.clone(), b.clone()),
            Type::I1,
        );
        let end0 = self.current_block;
        self.terminate(Terminator::Branch(join));
        self.set_block(values);
        let known = self.emit(
            Instruction::CallRuntime {
                name: "df.equal_ref".to_string(),
                args: vec![(a.clone(), Type::Ref), (b.clone(), Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let undecided = self.emit(
            Instruction::ICmp(
                ICmpOp::Eq,
                known.clone(),
                Operand::Constant(Constant::Int(2)),
            ),
            Type::I1,
        );
        self.terminate(Terminator::CondBranch {
            cond: undecided,
            then_block: dynamic,
            else_block: decided,
        });
        self.set_block(decided);
        let r1 = self.emit(Instruction::ICmp(ICmpOp::Ne, known, zero), Type::I1);
        let end1 = self.current_block;
        self.terminate(Terminator::Branch(join));
        self.set_block(dynamic);
        let r = self.call_by_selector(a, "c:==".to_string(), &[(None, b)]);
        let r2 = self.coerce(r, Type::I1);
        let mut incoming = vec![(end0, r0), (end1, r1)];
        if !self.is_terminated() {
            incoming.push((self.current_block, r2));
            self.terminate(Terminator::Branch(join));
        }
        self.set_block(join);
        self.emit(
            Instruction::Phi {
                incoming,
                ty: Type::I1,
            },
            Type::I1,
        )
    }

    /// `@df.string_equals_object(a, b)` for a non-null string `a`.
    fn string_equals_object(&mut self, a: Operand, b: Operand) -> Operand {
        self.emit(
            Instruction::CallRuntime {
                name: "df.string_equals_object".to_string(),
                args: vec![(a, Type::Ref), (b, Type::Ref)],
                ret_ty: Type::I1,
            },
            Type::I1,
        )
    }

    /// `a == b` (or `a != b`, with `negate`) when the static type of `a` is
    /// a class whose `==` is closed ([`closed_member`]: `String`, `int`,
    /// `double`, `bool`…): the null rule of [`Self::source_equality`] and,
    /// with both sides non-null, the `==` through the dispatch of
    /// [`Self::call_source_member`] — the direct call, or the `switch` on the
    /// class with the selector in the `default` —, without the uniform entry and the
    /// argument check of the `c:==` selector. It is the `char == " "` of the
    /// `dart:_http` parsers. `None`: the general path.
    pub fn closed_class_equality(
        &mut self,
        type_of_a: Option<dartforge_types::table::TypeId>,
        a: &Operand,
        b: &Operand,
        negate: bool,
    ) -> Option<Operand> {
        if self.in_adapter || self.operand_type(a) != Type::Ref {
            return None;
        }
        let dartforge_types::table::Type::Interface {
            class, nullable, ..
        } = self.ctx.table.get(type_of_a?)
        else {
            return None;
        };
        let nullable = *nullable;
        let fid = self.member_in_class(*class, "==", self.library())?;
        let owner = self.ctx.program.functions[fid].class?;
        if !self
            .ctx
            .program
            .library(self.ctx.program.classes[owner.0 as usize].library)
            .is_sdk
            || !closed_member(self.ctx, owner, "==")
        {
            return None;
        }
        let a = a.clone();
        let b = self.coerce(b.clone(), Type::Ref);
        // `String`: the `==` of the two concrete classes is the same native
        // (`_StringBase._equalsObject`, which already handles `null` and the other side
        // not being a `String`): one call, without the null rule or the `switch`
        // on the class — the VM's `String_equality` intrinsic.
        // `String` compares inline (`@df.string_equals_object`, the body the
        // native's own `_StringBase.==` lowers to, which already answers for a
        // null or non-string `b`): `x == null` is the identity test, and a
        // nullable `a` that is null equals only null.
        if self.ctx.core.string_class == Some(*class) {
            let null_b = matches!(b, Operand::Constant(Constant::Null));
            let e = if null_b {
                self.emit(Instruction::ICmp(ICmpOp::Eq, a, b), Type::I1)
            } else if nullable {
                let null_a = self.emit(
                    Instruction::ICmp(ICmpOp::Eq, a.clone(), Operand::Constant(Constant::Null)),
                    Type::I1,
                );
                let when_null = self.new_block();
                let when_value = self.new_block();
                let join = self.new_block();
                self.terminate(Terminator::CondBranch {
                    cond: null_a,
                    then_block: when_null,
                    else_block: when_value,
                });
                self.set_block(when_null);
                let r1 = self.emit(
                    Instruction::ICmp(ICmpOp::Eq, b.clone(), Operand::Constant(Constant::Null)),
                    Type::I1,
                );
                let end1 = self.current_block;
                self.terminate(Terminator::Branch(join));
                self.set_block(when_value);
                let r2 = self.string_equals_object(a, b);
                let end2 = self.current_block;
                self.terminate(Terminator::Branch(join));
                self.set_block(join);
                self.emit(
                    Instruction::Phi {
                        incoming: vec![(end1, r1), (end2, r2)],
                        ty: Type::I1,
                    },
                    Type::I1,
                )
            } else {
                self.string_equals_object(a, b)
            };
            return Some(if negate {
                self.emit(Instruction::LNot(e), Type::I1)
            } else {
                e
            });
        }
        let zero = Operand::Constant(Constant::Int(0));
        let na = self.emit(
            Instruction::ICmp(ICmpOp::Eq, a.clone(), zero.clone()),
            Type::I1,
        );
        let nb = self.emit(Instruction::ICmp(ICmpOp::Eq, b.clone(), zero), Type::I1);
        let any = self.emit(Instruction::Or(na, nb), Type::I1);
        let any = self.emit(
            Instruction::ICmp(ICmpOp::Ne, any, Operand::Constant(Constant::Int(0))),
            Type::I1,
        );
        let b_id = self.new_block();
        let b_din = self.new_block();
        let join = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: any,
            then_block: b_id,
            else_block: b_din,
        });
        self.set_block(b_id);
        let r1 = self.emit(
            Instruction::ICmp(ICmpOp::Eq, a.clone(), b.clone()),
            Type::I1,
        );
        let end1 = self.current_block;
        self.terminate(Terminator::Branch(join));
        self.set_block(b_din);
        // The conditions of `call_source_member` already hold (an instance
        // member of an SDK class, outside an adapter); the selector stays only
        // as a safeguard, without leaving half-built blocks.
        let r = match self.call_source_member(a.clone(), None, fid, &[(None, b.clone())]) {
            Some(r) => r,
            None => self.call_by_selector(a, "c:==".to_string(), &[(None, b)]),
        };
        let r2 = self.coerce(r, Type::I1);
        let mut entries = vec![(end1, r1)];
        if !self.is_terminated() {
            entries.push((self.current_block, r2));
            self.terminate(Terminator::Branch(join));
        }
        self.set_block(join);
        let e = self.emit(
            Instruction::Phi {
                incoming: entries,
                ty: Type::I1,
            },
            Type::I1,
        );
        Some(if negate {
            self.emit(Instruction::LNot(e), Type::I1)
        } else {
            e
        })
    }

    /// `op is T` with the source SDK (hook of `test_type`): every class
    /// (`int`, `num`, `String`, `Object`…) is a compiled class with an id, and
    /// the answer is that of the subtype graph that the libraries register; null
    /// is only a `T` when `T` is `Null` or nullable (§20.3). Type parameters
    /// are resolved through the RTI of the instance or through the tuple of the method.
    pub fn test_source_type(
        &mut self,
        ast_ty: &dartforge_frontend::ast::TypeAnnotation,
        op: Operand,
    ) -> Option<Operand> {
        // In SDK code, the tests with type arguments (`is List<E>`)
        // choose a fast path equivalent for a correct program
        // (`ListBase.setRange`, `List.from`, `ListQueue.addAll`…): until the RTI,
        // they check the class. In the program, only the cast (`as`) checks the
        // class; `is` with arguments stays a diagnostic.
        let in_sdk = self
            .ctx
            .program
            .library(self.ctx.program.unit(self.unit_id).library)
            .is_sdk;
        let only_class = self.cast_by_class_only || in_sdk;
        // Types without a class that have no resolved recipe stay rejected.
        let without_class = |b: &mut Self| -> Option<Operand> {
            if b.cast_by_class_only {
                Some(Operand::Constant(Constant::Bool(true)))
            } else if in_sdk {
                Some(b.unsupported(
                    "type test without a class in SDK code (RTI through the selector)",
                    ast_ty.span,
                ))
            } else {
                None
            }
        };
        let dartforge_frontend::ast::TypeKind::Named { name, args } = &ast_ty.kind else {
            // `Iterable.generate<E>` tests `_id is E Function(int)` before
            // accepting the implicit generator. The RTI represents the signature and
            // replaces `E` with the tuple of the SDK factory.
            if let Some(recipe) = self.annotation_recipe(ast_ty) {
                let ty = self.recipe_rti(&recipe);
                return Some(self.test_rti(op, ty));
            }
            return without_class(self);
        };
        let unit_ast = &self.ctx.program.unit(self.unit_id).ast;
        let arguments = !args.iter().all(|a| self.is_top_argument(unit_ast.ty(*a)));
        if arguments && !only_class {
            return None;
        }
        // In the SDK, `is C<…>` with arguments checks the whole RTI (the
        // `value is Future<T>` of `_Future._asyncComplete` decides between
        // chaining and completing with the `Future` itself); `as` goes by the
        // class.
        if arguments
            && in_sdk
            && !self.cast_by_class_only
            && let Some(recipe) = self.annotation_recipe(ast_ty)
        {
            let ty = self.recipe_rti(&recipe);
            return Some(self.test_rti(op, ty));
        }
        let last_one = name.last()?;
        // Empty for a type of the program, even if named `num`.
        let name_str = self.core_type_name(name);
        // Class parameters come from the RTI of `this` (`P<i>`). Those of a method
        // come from the hidden tuple passed on by the selector adapter (`M<i>`).
        if in_sdk
            && !self.cast_by_class_only
            && args.is_empty()
            && self.type_variable_recipe(last_one.sym).is_some()
        {
            let recipe = self.annotation_recipe(ast_ty)?;
            let ty = self.recipe_rti(&recipe);
            return Some(self.test_rti(op, ty));
        }
        // A type variable is no class, whatever class has its name (N193).
        if name.len() == 1 && self.type_variable_recipe(last_one.sym).is_some() {
            return without_class(self);
        }
        // `FutureOr<Object?>` accepts every value; the class of that name in the SDK, none.
        if name_str == "FutureOr" && (!arguments || self.cast_by_class_only) {
            return Some(Operand::Constant(Constant::Bool(true)));
        }
        let mut op = op;
        let repr = self.operand_type(&op);
        if repr != Type::Ref {
            // Scalar: known already at compile time for the obvious supertypes;
            // the rest (`_Smi`, `_IntegerImplementation`, `Pattern`…) by the
            // class of the box — an `int` is a `_Smi` or a `_Mint` depending on the value.
            if let Some(r) = Self::scalar_is(repr, name_str) {
                return Some(Operand::Constant(Constant::Bool(r)));
            }
            op = self.coerce(op, Type::Ref);
        }
        if name_str == "dynamic" {
            return Some(Operand::Constant(Constant::Bool(true)));
        }
        let lib = self.ctx.program.unit(self.unit_id).library;
        let binding = match &name[..] {
            [p, t] => self.ctx.program.lookup_prefixed(lib, p.sym, t.sym),
            _ => self.ctx.program.lookup(lib, last_one.sym),
        };
        let cid = binding.and_then(|b| match b.getter {
            Some(dartforge_elements::model::Element::Class(c)) => Some(c),
            _ => None,
        });
        // An extension type (an SDK one has a class id too, `dart:js_interop`'s
        // JS types): the test is that of its erasure, through the RTI.
        if cid.is_some_and(|c| self.ctx.is_extension_type(c)) {
            return None;
        }
        let Some((class, id)) = cid.and_then(|c| Some((c, self.ctx.class_id_of(c)?))) else {
            return without_class(self);
        };
        let _ = only_class;
        let zero = Operand::Constant(Constant::Int(0));
        let null = self.emit(
            Instruction::ICmp(ICmpOp::Eq, op.clone(), zero.clone()),
            Type::I1,
        );
        if name_str == "Null" {
            return Some(null);
        }
        let cls = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_value_class".to_string(),
                args: vec![(op, Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let sub = self.subclass_test(cls, class, id);
        // null is not a non-nullable `T`, even though `Null` is a subclass of
        // `Object` in the class graph.
        let non_null = self.emit(Instruction::LNot(null.clone()), Type::I1);
        let base = self.emit(Instruction::And(sub, non_null), Type::I64);
        let base = self.emit(Instruction::ICmp(ICmpOp::Ne, base, zero), Type::I1);
        if !ast_ty.nullable {
            return Some(base);
        }
        let r = self.emit(Instruction::Or(base, null), Type::I64);
        Some(self.emit(
            Instruction::ICmp(ICmpOp::Ne, r, Operand::Constant(Constant::Int(0))),
            Type::I1,
        ))
    }

    /// `toString()` of a value through the selector (interpolation with the source
    /// SDK): the text of null is `"null"` (the `toString` of `Null`).
    pub fn string_by_selector(&mut self, op: Operand) -> Operand {
        self.call_by_selector(op, "c:toString".to_string(), &[])
    }

    /// Hook of `call_direct`: the call to an `external` of the source SDK.
    /// `None` when the function has a body (the usual direct call).
    pub fn call_external(
        &mut self,
        fid: usize,
        this: Option<Operand>,
        args: &[Operand],
    ) -> Option<Operand> {
        let shape = self
            .call_shape
            .take()
            .filter(|(f, _)| *f == fid)
            .map(|(_, s)| s);
        if super::js_members::create_js_interop_wrapper(self.ctx, fid) {
            let offset = self
                .call_site
                .take()
                .filter(|(f, _)| *f == fid)
                .map(|(_, o)| o);
            let r = self.lower_js_interop_wrapper(args, offset);
            return Some(self.coerce(r, self.return_repr(fid)));
        }
        let f = &self.ctx.program.functions[fid];
        if let Some(member) = super::js_members::interop_member(self.ctx, fid) {
            let span = Span { start: 0, end: 0 };
            let getter_of_variable = member
                .as_ref()
                .is_ok_and(|m| m.shape == super::js_members::Shape::Getter);
            let r = match member {
                Ok(member) => self.call_interop(fid, &member, this, args, shape),
                Err(message) => self.unsupported(&message, span),
            };
            // The getter of an `external` field or variable: its declared type.
            let ret = match self.ctx.program.functions[fid].variable {
                Some(v) if getter_of_variable => {
                    self.repr(super::members::variable_type(self.ctx, v))
                }
                _ => self.return_repr(fid),
            };
            return Some(if ret == Type::Void {
                Operand::Constant(Constant::Null)
            } else {
                self.coerce(r, ret)
            });
        }
        if let Some(v) = f.variable {
            return self.call_external_accessor(fid, v, this.as_ref(), args);
        }
        if !f.external {
            return None;
        }
        if let Some(p) = f.patched_by
            && p.0 as usize != fid
        {
            return Some(self.call_direct(p.0 as usize, this, args.to_vec()));
        }
        if let Some(name) = crate::natives::address_of(self.ctx.program, self.ctx.interner, f) {
            let library = f.library;
            let target = self.ctx.program.functions.iter().position(|g| {
                g.library == library
                    && g.class.is_none()
                    && g.extension.is_none()
                    && self.ctx.symbol_name(g.name) == name
            });
            return Some(match target {
                Some(t) => Operand::Constant(Constant::Function(super::symbol_of(self.ctx, t))),
                None => self.unsupported(
                    &format!("address of `{name}`, which the library does not define"),
                    Span { start: 0, end: 0 },
                ),
            });
        }
        if let Some(code) = crate::natives::js_snippet(self.ctx.program, self.ctx.interner, f) {
            let r = self.call_snippet(fid, &code, args);
            let ret = self.return_repr(fid);
            return Some(if ret == Type::Void {
                Operand::Constant(Constant::Null)
            } else {
                self.coerce(r, ret)
            });
        }
        let (native, recognized) = crate::natives::pragmas(self.ctx.program, self.ctx.interner, f);
        let span = Span { start: 0, end: 0 };
        let owner = f
            .class
            .map(|c| {
                format!(
                    "{}.",
                    self.ctx
                        .symbol_name(self.ctx.program.classes[c.0 as usize].name)
                )
            })
            .unwrap_or_default();
        let member = format!("{owner}{}", self.ctx.symbol_name(f.name));
        // The shared runtime serves both profiles. PRODUCT omits the VM service.
        if self.ctx.product && self.ctx.program.library(f.library).uri == "dart:developer" {
            match native.as_deref() {
                Some("Developer_getServiceMajorVersion" | "Developer_getServiceMinorVersion") => {
                    return Some(Operand::Constant(Constant::Int(0)));
                }
                Some(
                    "Developer_getIsolateIdFromSendPort"
                    | "Developer_lookupExtension"
                    | "Developer_registerExtension",
                ) => return Some(Operand::Constant(Constant::Null)),
                _ => {}
            }
        }
        // The hooks of each package of the unified space
        // (docs/NATIVO-ESPACO-UNIFICADO.md §4.2, step 4): strings, core lists
        // (P3), typed lists and SIMD (P4), boxes, closures and records (P2). They
        // know a member by its name, which a class of the program can have too.
        if self.ctx.program.library(f.library).is_sdk {
            let (native, this) = (native.as_deref(), this.as_ref());
            let inline = self.inline_string(&member, native, this, args);
            let inline = inline.or_else(|| self.inline_list(&member, native, this, args));
            let inline = inline.or_else(|| self.typed_inline(&member, native, this, args));
            let inline = inline.or_else(|| self.inline_box(&member, native, this, args));
            if inline.is_some() {
                return inline;
            }
        }
        let name_str = match native {
            Some(n) => {
                match crate::natives::native(&n).map(|x| x.state) {
                    Some(crate::natives::State::Runtime) => {}
                    Some(crate::natives::State::Builtin) => {
                        return Some(self.embedded_native(&n, fid, this.as_ref(), args));
                    }
                    Some(crate::natives::State::Pending) => {
                        return Some(
                            self.unsupported(&format!("pending native `{n}` ({member})"), span),
                        );
                    }
                    None => {
                        return Some(
                            self.unsupported(&format!("unknown native `{n}` ({member})"), span),
                        );
                    }
                }
                n
            }
            // Keep postEvent's stream checks in the SDK, before it reads this getter.
            None if recognized
                && member == "extensionStreamHasListener"
                && self.ctx.program.library(f.library).uri == "dart:developer" =>
            {
                return Some(Operand::Constant(Constant::Bool(false)));
            }
            None if recognized && let Some(op) = self.typed_factory(&member, args) => {
                return Some(op);
            }
            None if recognized => match crate::natives::intrinsic(&member) {
                Some(n) => n.to_string(),
                None => return Some(self.unsupported(&format!("VM intrinsic `{member}`"), span)),
            },
            None => {
                if let Some(r) = self.call_annotated_native(fid, this.as_ref(), args, span) {
                    return Some(r);
                }
                if let Some(r) = self.ffi_field_accessor(fid, this.as_ref(), args) {
                    return Some(r);
                }
                // An `external` of the program that nothing implements (no
                // native, no interop): the VM throws `NoSuchMethodError` at the
                // call (`external const A.foo(dynamic arg);`).
                if !self.ctx.program.library(f.library).is_sdk {
                    return Some(self.throw_nsm(&member));
                }
                return Some(self.unsupported(
                    &format!("external without an implementation `{member}`"),
                    span,
                ));
            }
        };
        // The signature of the native is the representation of the declared types;
        // `bool` crosses the boundary as `i8` (natives.rs).
        let mut a = Vec::with_capacity(args.len() + 1);
        if let Some(t) = this {
            // The receiver of a native of `int`/`double`/`bool` is the value (the
            // runtime functions receive `i64`/`double`, like the VM, which
            // unboxes the `Smi`); that of any other class, the `Ref`.
            let r = f.class.map_or(Type::Ref, |c| self.receiver_repr(c));
            let t = self.coerce(t, r);
            if r == Type::I1 {
                let b = self.emit(
                    Instruction::ZExt {
                        op: t,
                        from: Type::I1,
                        to: Type::I8,
                    },
                    Type::I8,
                );
                a.push((b, Type::I8));
            } else {
                a.push((t, r));
            }
        }
        // The parameters and the return in the value representation of the declared
        // types: `_Smi`/`_Double` (the implementations of `int`/`double`)
        // also cross as `i64`/`double`.
        let types: Vec<Type> = self
            .ctx
            .outline
            .functions
            .get(fid)
            .map(|d| {
                d.parameters
                    .iter()
                    .map(|p| self.native_repr(p.ty))
                    .collect()
            })
            .unwrap_or_default();
        for (i, v) in args.iter().enumerate() {
            let t = types
                .get(i)
                .copied()
                .unwrap_or_else(|| self.operand_type(v));
            let t = if t == Type::Void { Type::Ref } else { t };
            let v = self.coerce(v.clone(), t);
            if t == Type::I1 {
                let b = self.emit(
                    Instruction::ZExt {
                        op: v,
                        from: Type::I1,
                        to: Type::I8,
                    },
                    Type::I8,
                );
                a.push((b, Type::I8));
            } else {
                a.push((v, t));
            }
        }
        let ret = self.return_repr(fid);
        let ret_value = if super::generative_constructor(self.ctx, fid) {
            Type::Void
        } else {
            self.ctx
                .outline
                .functions
                .get(fid)
                .map_or(ret, |d| self.native_repr(d.return_type))
        };
        // `RETURN_REF`: the runtime returns the box, and the declared value comes out
        // of the coercion (natives.rs).
        let ret_value =
            if crate::natives::RETURN_REF.contains(&name_str.as_str()) && ret_value != Type::Void {
                Type::Ref
            } else {
                ret_value
            };
        let native_ret = if ret_value == Type::I1 {
            Type::I8
        } else {
            ret_value
        };
        let r = self.emit_call_with_check(
            Instruction::CallRuntime {
                name: crate::natives::symbol(&name_str),
                args: a,
                ret_ty: native_ret,
            },
            native_ret,
        );
        let r = match ret_value {
            Type::Void => return Some(Operand::Constant(Constant::Null)),
            Type::I1 => self.emit(
                Instruction::ICmp(ICmpOp::Ne, r, Operand::Constant(Constant::Int(0))),
                Type::I1,
            ),
            _ => r,
        };
        Some(if ret == Type::Void {
            Operand::Constant(Constant::Null)
        } else {
            self.coerce(r, ret)
        })
    }

    /// The `vm:recognized` factories of the VM's `typed_data_patch.dart`: the
    /// public list (`Uint8List(n)`) allocates the internal list of the
    /// corresponding class (`_Uint8List`), and `_XArrayView._(base, shift, n)` the
    /// view (`typed_data.rs` of the runtime). The allocation registers the method
    /// table of the class, like that of a common object (LLVM emitter).
    fn typed_factory(&mut self, member: &str, args: &[Operand]) -> Option<Operand> {
        const LISTS: &[(&str, &str, i64)] = &[
            ("Int8List.", "_Int8List", 0),
            ("Uint8List.", "_Uint8List", 1),
            ("Uint8ClampedList.", "_Uint8ClampedList", 2),
            ("Int16List.", "_Int16List", 3),
            ("Uint16List.", "_Uint16List", 4),
            ("Int32List.", "_Int32List", 5),
            ("Uint32List.", "_Uint32List", 6),
            ("Int64List.", "_Int64List", 7),
            ("Uint64List.", "_Uint64List", 8),
            ("Float32List.", "_Float32List", 9),
            ("Float64List.", "_Float64List", 10),
            ("Float32x4List.", "_Float32x4List", 11),
            ("Int32x4List.", "_Int32x4List", 12),
            ("Float64x2List.", "_Float64x2List", 13),
        ];
        const VIEWS: &[(&str, i64)] = &[
            ("_Int8ArrayView", 0),
            ("_Uint8ArrayView", 1),
            ("_Uint8ClampedArrayView", 2),
            ("_Int16ArrayView", 3),
            ("_Uint16ArrayView", 4),
            ("_Int32ArrayView", 5),
            ("_Uint32ArrayView", 6),
            ("_Int64ArrayView", 7),
            ("_Uint64ArrayView", 8),
            ("_Float32ArrayView", 9),
            ("_Float64ArrayView", 10),
            ("_Float32x4ArrayView", 11),
            ("_Int32x4ArrayView", 12),
            ("_Float64x2ArrayView", 13),
            ("_ByteDataView", 14),
        ];
        let id_of = |b: &Self, name: &str| -> Option<i64> {
            b.ctx
                .sdk_class("typed_data", name)
                .and_then(|c| b.ctx.class_id_of(c))
                .map(i64::from)
        };
        if let Some(&(_, internal, ty)) = LISTS.iter().find(|(m, _, _)| *m == member) {
            let cid = id_of(self, internal)?;
            let n = self.coerce(args.first()?.clone(), Type::I64);
            return Some(self.emit_call_with_check(
                Instruction::CallRuntime {
                    name: "dartforge_typed_new".to_string(),
                    args: vec![
                        (Operand::Constant(Constant::Int(cid)), Type::I64),
                        (Operand::Constant(Constant::Int(ty)), Type::I64),
                        (n, Type::I64),
                    ],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            ));
        }
        // `Pointer<X>.asTypedList(n)` (`_asExternalTypedDataX` of
        // `ffi_patch.dart`): the internal list of the class, over the native memory
        // of the pointer (the VM's `ExternalTypedData`).
        const EXTERNALS: &[(&str, &str, i64)] = &[
            ("_asExternalTypedDataInt8", "_Int8List", 0),
            ("_asExternalTypedDataUint8", "_Uint8List", 1),
            ("_asExternalTypedDataInt16", "_Int16List", 3),
            ("_asExternalTypedDataUint16", "_Uint16List", 4),
            ("_asExternalTypedDataInt32", "_Int32List", 5),
            ("_asExternalTypedDataUint32", "_Uint32List", 6),
            ("_asExternalTypedDataInt64", "_Int64List", 7),
            ("_asExternalTypedDataUint64", "_Uint64List", 8),
            ("_asExternalTypedDataFloat", "_Float32List", 9),
            ("_asExternalTypedDataDouble", "_Float64List", 10),
        ];
        if let Some(&(_, internal, ty)) = EXTERNALS.iter().find(|(m, _, _)| *m == member) {
            let cid = id_of(self, internal)?;
            let pointer = self.coerce(args.first()?.clone(), Type::Ref);
            let n = self.coerce(args.get(1)?.clone(), Type::I64);
            return Some(self.emit_call_with_check(
                Instruction::CallRuntime {
                    name: "dartforge_typed_external".to_string(),
                    args: vec![
                        (Operand::Constant(Constant::Int(cid)), Type::I64),
                        (Operand::Constant(Constant::Int(ty)), Type::I64),
                        (pointer, Type::Ref),
                        (n, Type::I64),
                    ],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            ));
        }
        let (class, factory) = member.split_once('.')?;
        if factory != "_" {
            return None;
        }
        // `_UnmodifiableXArrayView` extends `_XArrayView`: the same type.
        let modifiable = class.strip_prefix("_Unmodifiable").map(|r| format!("_{r}"));
        let searched = modifiable.as_deref().unwrap_or(class);
        let &(_, ty) = VIEWS.iter().find(|(c, _)| *c == searched)?;
        // The `VISAO_IMUTAVEL` bit of the runtime: the unmodifiable view rejects
        // the fast path of `[]=` (its `[]=` throws, as in the VM).
        let ty = if modifiable.is_some() { ty | 0x100 } else { ty };
        let cid = id_of(self, class)?;
        let base = self.coerce(args.first()?.clone(), Type::Ref);
        let shift = self.coerce(args.get(1)?.clone(), Type::I64);
        let n = self.coerce(args.get(2)?.clone(), Type::I64);
        Some(self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_view_new".to_string(),
                args: vec![
                    (Operand::Constant(Constant::Int(cid)), Type::I64),
                    (Operand::Constant(Constant::Int(ty)), Type::I64),
                    (base, Type::Ref),
                    (shift, Type::I64),
                    (n, Type::I64),
                ],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        ))
    }

    /// The representation of a type at the boundary with a native: the value one
    /// (`i64`, `double`, `i1`) for the non-nullable classes of `int`, `double` and `bool`
    /// (including `_Smi`, `_Mint`, `_Double`), otherwise that of the HIR.
    fn native_repr(&self, ty: dartforge_types::table::TypeId) -> Type {
        if self.ctx.is_void(ty) {
            return Type::Void;
        }
        if let dartforge_types::table::Type::Interface {
            class,
            nullable: false,
            ..
        } = self.ctx.table.get(ty)
        {
            let r = self.receiver_repr(*class);
            if r != Type::Ref {
                return r;
            }
        }
        self.repr(ty)
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// The representation of the receiver of a member of `cid`: the value for the
    /// classes of `int`, `double` and `bool` (and their implementations,
    /// `_Smi`, `_Mint`, `_Double`), otherwise `Ref`.
    fn receiver_repr(&self, cid: ClassId) -> Type {
        let core = self.ctx.core;
        let of = |c: Option<ClassId>| c.is_some_and(|c| subclass_of(self.ctx, cid, c));
        if of(core.int_class) {
            Type::I64
        } else if of(core.double_class) {
            Type::F64
        } else if of(core.bool_class) {
            Type::I1
        } else {
            Type::Ref
        }
    }

    /// A native that the lowering generates in place of the call
    /// (`natives::State::Builtin`). `this` is the receiver of an instance
    /// native, in whatever representation it arrived.
    fn embedded_native(
        &mut self,
        name_str: &str,
        fid: usize,
        this: Option<&Operand>,
        args: &[Operand],
    ) -> Operand {
        let ret = self.return_repr(fid);
        if let Some(r) = self.embedded_numeric_native(name_str, this, args) {
            return if ret == Type::Void {
                r
            } else {
                self.coerce(r, ret)
            };
        }
        match name_str {
            // `unsafeCast<T>(v)`: the value itself, without a check.
            "Internal_unsafeCast" => {
                let v = args
                    .first()
                    .cloned()
                    .unwrap_or(Operand::Constant(Constant::Null));
                if ret == Type::Void {
                    v
                } else {
                    self.coerce(v, ret)
                }
            }
            // `ClassID.getID(o)`: the class of the value inline (`@df.class`,
            // docs/NATIVO-ESPACO-UNIFICADO.md §3.8), without calling the runtime.
            "ClassID_getID" => {
                let o = args
                    .first()
                    .cloned()
                    .unwrap_or(Operand::Constant(Constant::Null));
                let o = self.coerce(o, Type::Ref);
                let c = self.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_value_class".to_string(),
                        args: vec![(o, Type::Ref)],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                );
                if ret == Type::Void {
                    c
                } else {
                    self.coerce(c, ret)
                }
            }
            _ => self.unsupported(
                &format!("embedded native `{name_str}`"),
                Span { start: 0, end: 0 },
            ),
        }
    }

    /// The pure natives of `_Double` and `_IntegerImplementation`
    /// (`runtime/src/natives_numbers.rs`, the VM's `runtime/lib/double.cc` and
    /// `integers.cc`) as the HIR operation they compute: IEEE arithmetic and
    /// comparisons on the `f64`, modular `i64` arithmetic. The `*FromInteger`
    /// natives are called with swapped operands, as in the VM (`int operator
    /// -(num other) => other._subFromInteger(this)`: the receiver of the native
    /// is the right operand). Nothing here allocates, throws or runs Dart, so
    /// the call site keeps no roots and no exception check. `None`: not one
    /// of them.
    fn embedded_numeric_native(
        &mut self,
        name_str: &str,
        this: Option<&Operand>,
        args: &[Operand],
    ) -> Option<Operand> {
        let receiver = |b: &mut Self, t: Type| {
            b.coerce(
                this.cloned().unwrap_or(Operand::Constant(Constant::Null)),
                t,
            )
        };
        let argument = |b: &mut Self, i: usize, t: Type| {
            b.coerce(
                args.get(i)
                    .cloned()
                    .unwrap_or(Operand::Constant(Constant::Null)),
                t,
            )
        };
        let bits = |b: &mut Self, x: Operand| {
            b.emit(
                Instruction::Bitcast {
                    op: x,
                    to: Type::I64,
                },
                Type::I64,
            )
        };
        let int = |n: i64| Operand::Constant(Constant::Int(n));
        Some(match name_str {
            "Double_add" | "Double_sub" | "Double_mul" | "Double_div" => {
                let (a, b) = (receiver(self, Type::F64), argument(self, 0, Type::F64));
                match name_str {
                    "Double_add" => self.emit(Instruction::FAdd(a, b), Type::F64),
                    "Double_sub" => self.emit(Instruction::FSub(a, b), Type::F64),
                    "Double_mul" => self.emit(Instruction::FMul(a, b), Type::F64),
                    _ => self.emit(Instruction::FDiv(a, b), Type::F64),
                }
            }
            // `_Double.fromInteger(int)`: a factory, the value is the argument.
            "Double_doubleFromInteger" => {
                let v = argument(self, 0, Type::I64);
                self.emit(Instruction::IntToDouble(v), Type::F64)
            }
            "Double_equal" => {
                let (a, b) = (receiver(self, Type::F64), argument(self, 0, Type::F64));
                self.emit(Instruction::FCmp(FCmpOp::Eq, a, b), Type::I1)
            }
            "Double_equalToInteger" => {
                let (a, i) = (receiver(self, Type::F64), argument(self, 0, Type::I64));
                self.compare_int_double(FCmpOp::Eq, i, a)
            }
            "Double_greaterThan" => {
                let (a, b) = (receiver(self, Type::F64), argument(self, 0, Type::F64));
                self.emit(Instruction::FCmp(FCmpOp::Gt, a, b), Type::I1)
            }
            // `other > this` (swapped, like the `int` ones).
            "Double_greaterThanFromInteger" => {
                let (a, i) = (receiver(self, Type::F64), argument(self, 0, Type::I64));
                self.compare_int_double(FCmpOp::Gt, i, a)
            }
            // `this > other`.
            "Double_greaterThanInteger" => {
                let (a, i) = (receiver(self, Type::F64), argument(self, 0, Type::I64));
                self.compare_int_double(FCmpOp::Lt, i, a)
            }
            // `-this` for every value, NaN included: the sign bit (`fneg`).
            "Double_flipSignBit" => {
                let a = receiver(self, Type::F64);
                self.emit(Instruction::FNeg(a), Type::F64)
            }
            "Double_getIsNaN" => {
                let a = receiver(self, Type::F64);
                let equal = self.emit(Instruction::FCmp(FCmpOp::Eq, a.clone(), a), Type::I1);
                self.emit(Instruction::LNot(equal), Type::I1)
            }
            // Exponent all ones and zero mantissa.
            "Double_getIsInfinite" => {
                let a = receiver(self, Type::F64);
                let b = bits(self, a);
                let m = self.emit(Instruction::And(b, int(i64::MAX)), Type::I64);
                self.emit(
                    Instruction::ICmp(ICmpOp::Eq, m, int(0x7FF0_0000_0000_0000)),
                    Type::I1,
                )
            }
            // The sign bit, except for NaN (`-0.0` is negative).
            "Double_getIsNegative" => {
                let a = receiver(self, Type::F64);
                let b = bits(self, a.clone());
                let sign = self.emit(Instruction::ICmp(ICmpOp::Slt, b, int(0)), Type::I1);
                let not_nan = self.emit(Instruction::FCmp(FCmpOp::Eq, a.clone(), a), Type::I1);
                let s = self.emit(
                    Instruction::ZExt {
                        op: sign,
                        from: Type::I1,
                        to: Type::I64,
                    },
                    Type::I64,
                );
                let n = self.emit(
                    Instruction::ZExt {
                        op: not_nan,
                        from: Type::I1,
                        to: Type::I64,
                    },
                    Type::I64,
                );
                let e = self.emit(Instruction::And(s, n), Type::I64);
                self.emit(Instruction::ICmp(ICmpOp::Ne, e, int(0)), Type::I1)
            }
            // `other op this`, with Dart's 64-bit wraparound.
            "Integer_addFromInteger"
            | "Integer_subFromInteger"
            | "Integer_mulFromInteger"
            | "Integer_bitAndFromInteger"
            | "Integer_bitOrFromInteger"
            | "Integer_bitXorFromInteger" => {
                let (this_value, other) = (receiver(self, Type::I64), argument(self, 0, Type::I64));
                match name_str {
                    "Integer_addFromInteger" => {
                        self.emit(Instruction::Add(other, this_value), Type::I64)
                    }
                    "Integer_subFromInteger" => {
                        self.emit(Instruction::Sub(other, this_value), Type::I64)
                    }
                    "Integer_mulFromInteger" => {
                        self.emit(Instruction::Mul(other, this_value), Type::I64)
                    }
                    "Integer_bitAndFromInteger" => {
                        self.emit(Instruction::And(other, this_value), Type::I64)
                    }
                    "Integer_bitOrFromInteger" => {
                        self.emit(Instruction::Or(other, this_value), Type::I64)
                    }
                    _ => self.emit(Instruction::Xor(other, this_value), Type::I64),
                }
            }
            "Integer_equalToInteger" => {
                let (a, b) = (receiver(self, Type::I64), argument(self, 0, Type::I64));
                self.emit(Instruction::ICmp(ICmpOp::Eq, a, b), Type::I1)
            }
            // `other > this`.
            "Integer_greaterThanFromInteger" => {
                let (this_value, other) = (receiver(self, Type::I64), argument(self, 0, Type::I64));
                self.emit(Instruction::ICmp(ICmpOp::Sgt, other, this_value), Type::I1)
            }
            _ => return None,
        })
    }
}

/// A concrete implementation of an instance member.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Implementation {
    /// Method, getter, setter or operator (with a body, a patch or a native).
    Function(usize),
    /// Copy `.1` (≥ 2) of the mixin member `.0`, the member of that
    /// application (`members::applications_of`).
    Application(usize, usize),
    /// Field (the implicit getter/setter).
    Field(VariableId),
    /// A concrete class without the member (it implements the interface
    /// only): the call goes to its `noSuchMethod` — a forwarder or the
    /// `NoSuchMethodError`. No single function stands for every receiver. Also
    /// what an object of a class that this text does not know runs, in a reload
    /// (`Context::has_strangers`).
    NoSuchMethod,
}

/// The distinct implementations of `key` (the name; `x_=` for the setter)
/// in the compiled concrete classes that are subtypes of `cid`, each one
/// found by the linearization of the class (the first that implements it).
pub fn implementations(ctx: &Context, cid: ClassId, key: &str) -> Vec<Implementation> {
    let Some(sym) = ctx.interner.lookup(key) else {
        return Vec::new();
    };
    if let Some(r) = ctx
        .implementations_memo
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(&(cid, sym))
    {
        return r.as_ref().clone();
    }
    let r = implementations_without_memo(ctx, cid, sym);
    ctx.implementations_memo
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .insert((cid, sym), std::sync::Arc::new(r.clone()));
    r
}

fn implementations_without_memo(
    ctx: &Context,
    cid: ClassId,
    sym: dartforge_intern::SymbolId,
) -> Vec<Implementation> {
    let origin = private_origin(ctx, cid, sym);
    let mut exit = Vec::new();
    for &kid in ctx.subtypes(cid).iter() {
        let class = &ctx.program.classes[kid.0 as usize];
        if !ctx.compiled_library(class.library)
            || class.modifiers.is_abstract()
            || super::members::is_mixin(ctx, kid)
        {
            continue;
        }
        let found = found_implementation(ctx, kid, sym, origin);
        let i = found.unwrap_or(Implementation::NoSuchMethod);
        if !exit.contains(&i) {
            exit.push(i);
        }
    }
    // What a live object of a class that left the program runs is not here: as
    // with a class that has no implementation, the call goes by the selector.
    if ctx.has_strangers(cid) && !exit.contains(&Implementation::NoSuchMethod) {
        exit.push(Implementation::NoSuchMethod);
    }
    exit
}

/// The implementation of `sym` that the chain of the concrete class `kid`
/// finds first (a copy of a mixin member is [`Implementation::Application`]).
fn found_implementation(
    ctx: &Context,
    kid: ClassId,
    sym: dartforge_intern::SymbolId,
    origin: Option<LibraryId>,
) -> Option<Implementation> {
    // The class answers with a member that throws.
    if origin.is_some_and(|o| (ctx.outline.unfit_private_members).contains_key(&(kid, sym, o))) {
        return None;
    }
    let lin = super::members::full_linearization(ctx, kid);
    lin.iter().enumerate().find_map(|(pos, c)| {
        let &f = ctx.program.classes[c.0 as usize]
            .instance_members
            .get(&sym)?;
        let f = f.0 as usize;
        if origin.is_some_and(|o| ctx.program.functions[f].library != o) {
            return None;
        }
        implemented(ctx, f).then(|| match ctx.program.functions[f].variable {
            Some(v) => Implementation::Field(v),
            None => match super::members::application_found(ctx, f, &lin, pos) {
                1 => Implementation::Function(f),
                application => Implementation::Application(f, application),
            },
        })
    })
}

/// For a library-private name, the library whose members it names: that of
/// the member `cid` sees (in its linearization), else that of `cid`. A
/// subclass in another library declaring the same `_name` does not override
/// it. `None` for a public name.
fn private_origin(
    ctx: &Context,
    cid: ClassId,
    sym: dartforge_intern::SymbolId,
) -> Option<LibraryId> {
    if !ctx.symbol_name(sym).starts_with('_') {
        return None;
    }
    let declared = linearization(ctx, cid).into_iter().find_map(|c| {
        let f = ctx.program.classes[c.0 as usize]
            .instance_members
            .get(&sym)?;
        Some(ctx.program.functions[f.0 as usize].library)
    });
    Some(declared.unwrap_or(ctx.program.classes[cid.0 as usize].library))
}

/// Each compiled concrete class, a subtype of `cid`, with the implementation
/// of `key` that its linearization finds (as in [`implementations`]), by the
/// runtime class id; `None` if some of them has no id.
pub fn implementations_by_class(
    ctx: &Context,
    cid: ClassId,
    key: &str,
) -> Option<Vec<(i64, Implementation)>> {
    let sym = ctx.interner.lookup(key)?;
    if let Some(r) = ctx
        .implementations_by_class_memo
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(&(cid, sym))
    {
        return r.as_ref().map(|v| v.as_ref().clone());
    }
    let r = implementations_by_class_without_memo(ctx, cid, sym);
    ctx.implementations_by_class_memo
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .insert((cid, sym), r.clone().map(std::sync::Arc::new));
    r
}

fn implementations_by_class_without_memo(
    ctx: &Context,
    cid: ClassId,
    sym: dartforge_intern::SymbolId,
) -> Option<Vec<(i64, Implementation)>> {
    let origin = private_origin(ctx, cid, sym);
    let mut exit = Vec::new();
    for &kid in ctx.subtypes(cid).iter() {
        let class = &ctx.program.classes[kid.0 as usize];
        if !ctx.compiled_library(class.library)
            || class.modifiers.is_abstract()
            || super::members::is_mixin(ctx, kid)
        {
            continue;
        }
        let found = found_implementation(ctx, kid, sym, origin);
        let i = found.unwrap_or(Implementation::NoSuchMethod);
        exit.push((i64::from(ctx.class_id_of(kid)?), i));
    }
    Some(exit)
}

/// How many distinct implementations the dispatch by class
/// (`class_dispatch`) accepts; above that, the selector.
const FEW_TARGETS: usize = 4;

/// What an entry of the method table does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Adapter {
    /// Calls the method; reads and calls the value of a getter.
    Call,
    /// Reads the getter; takes the tear-off of a method.
    Read,
    /// Calls the setter.
    Write,
}

impl Adapter {
    fn suffix(self) -> &'static str {
        match self {
            Adapter::Call => "$c",
            Adapter::Read => "$g",
            Adapter::Write => "$s",
        }
    }
}

/// The base symbol of an instance field: `df.<lib>.<Class>.<field>`.
pub(super) fn field_symbol(ctx: &Context, vid: VariableId) -> String {
    let v = &ctx.program.variables[vid.0 as usize];
    let owner = v
        .class
        .map(|c| {
            ctx.symbol_name(ctx.program.classes[c.0 as usize].name)
                .to_string()
        })
        .unwrap_or_default();
    format!(
        "df.{}.{}.{}",
        crate::context::escape_str(&ctx.library_name(v.library)),
        crate::context::escape_str(&owner),
        crate::context::escape_str(ctx.symbol_name(v.name))
    )
}

/// The implemented instance member (it has a body, is a field, or is `external`, also
/// without a patch or a native: the call throws `NoSuchMethodError`, and neither the member
/// that it overrides nor a `noSuchMethod` answers).
pub(super) fn implemented(ctx: &Context, fid: usize) -> bool {
    let f = &ctx.program.functions[fid];
    if f.variable.is_some() {
        return !f.abstract_;
    }
    if f.external {
        return true;
    }
    super::members::has_body(ctx, fid)
}

/// The method table of a concrete class: for each selector that it
/// answers (its members and the inherited ones, through the linearization, the first
/// that implements it), the uniform entry.
pub fn method_table(ctx: &Context, cid: ClassId) -> Vec<(String, String)> {
    method_table_and_created(ctx, cid).0
}

/// What the symbols of the entries of the member that the front end makes in `cid`, to
/// check for the inherited one of symbol `base`, begin with
/// (`typed_entry::covariance_stub`).
fn created_symbol(ctx: &Context, cid: ClassId, base: &str) -> String {
    let class = &ctx.program.classes[cid.0 as usize];
    format!(
        "df.{}.{}.$checks.{}",
        crate::context::escape_str(&ctx.library_name(class.library)),
        crate::context::escape_str(ctx.symbol_name(class.name)),
        crate::context::escape_str(base)
    )
}

/// [`method_table`], and the inherited members, with the number of the copy, whose entries
/// `cid` must have ([`created_symbol`]).
fn method_table_and_created(
    ctx: &Context,
    cid: ClassId,
) -> (Vec<(String, String)>, Vec<(usize, usize)>) {
    let mut chain = super::members::full_linearization(ctx, cid);
    // The hierarchy of certain synthetic elements (notably enums) does not
    // include `Object` in `supertype_class`. Their members keep inheriting
    // `Object.==`, `hashCode` and the other accessors in Dart semantics.
    if let Some(object) = ctx.core.object_class
        && !chain.contains(&object)
    {
        chain.push(object);
    }
    let all = 0..chain.len();
    members_of_chain(ctx, cid, &chain, all, true)
}

/// The entries of the mixin at position `applied` of `chain`, the linearization of `cid`,
/// without those of the classes after it.
pub(super) fn applied_members(
    ctx: &Context,
    cid: ClassId,
    chain: &[ClassId],
    applied: usize,
) -> Vec<(String, String)> {
    members_of_chain(ctx, cid, chain, applied..applied + 1, false).0
}

/// The method table of `cid`, a class whose own table this module does not have, with the
/// entries that only this class has added to `module`.
pub(super) fn table_of_superclass(
    ctx: &Context,
    module: &mut Module,
    cid: ClassId,
) -> Vec<(String, String)> {
    let (table, created) = method_table_and_created(ctx, cid);
    for (fid, application) in created {
        adapters_or_reject(ctx, module, |m| {
            lower_function_adapters_at(ctx, m, fid, application, Some(cid));
        });
    }
    table
}

/// The entries of the classes at `positions` of `chain`, the linearization of `cid`, as in
/// [`method_table_and_created`]. Without `checks`, no entry is of `cid` itself.
fn members_of_chain(
    ctx: &Context,
    cid: ClassId,
    chain: &[ClassId],
    positions: std::ops::Range<usize>,
    checks: bool,
) -> (Vec<(String, String)>, Vec<(usize, usize)>) {
    let mut created = Vec::new();
    let mut seen_set = std::collections::HashSet::new();
    let mut exit = Vec::new();
    for pos in positions {
        let class = &ctx.program.classes[chain[pos].0 as usize];
        let mut members: Vec<(&str, usize)> = class
            .instance_members
            .iter()
            .map(|(k, f)| (ctx.symbol_name(*k), f.0 as usize))
            .collect();
        members.sort();
        for (key, fid) in members {
            if !implemented(ctx, fid) || unfit_private_member(ctx, cid, fid).is_some() {
                continue;
            }
            let f = &ctx.program.functions[fid];
            let is_setter = key.ends_with("_=");
            let name_str = key.strip_suffix("_=").unwrap_or(key);
            // The typed entry of the method (`typed_entry.rs`), when it
            // has one, in the `t…` selector — only if its `c:`/`s:` won here.
            let typed = f.variable.is_none()
                && !matches!(f.kind, FunctionKind::Getter)
                && super::typed_entry::needs_typed_entry(ctx, fid);
            // Outside the closed world of the program (C7, `native_world.rs`): the
            // selector stays taken (a superclass does not fill the place with
            // another member), but without an entry or adapter — the dynamic
            // call to it falls into `noSuchMethod`, like the one the world says
            // does not happen.
            let live = !ctx.pruned_member(fid);
            // An inherited implementation that `cid`'s interface makes
            // covariant: the class has its entries, as the VM's forwarding stub.
            let stub = checks && super::typed_entry::covariance_stub(ctx, cid, fid);
            let of_sdk = ctx.program.library(f.library).is_sdk;
            let application = super::members::application_found(ctx, fid, chain, pos);
            let mut by = |ty: AccessKind, a: Adapter, base: &str| {
                let s = selector_string(ctx, ty, name_str, f.library);
                if seen_set.insert(s.clone()) && live {
                    // A function has the type and the identity of the member of the class,
                    // also over an implementation of the SDK.
                    let own = (stub && (!of_sdk || a == Adapter::Read))
                        .then(|| created_symbol(ctx, cid, base));
                    if own.is_some() && !created.contains(&(fid, application)) {
                        created.push((fid, application));
                    }
                    let base = own.as_deref().unwrap_or(base);
                    if (typed || own.is_some()) && a != Adapter::Read {
                        let entry = if stub && own.is_none() {
                            format!("{base}{}", a.suffix())
                        } else {
                            format!("{base}$t{}", &a.suffix()[1..])
                        };
                        exit.push((super::typed_entry::typed_selector(&s), entry));
                    }
                    exit.push((s, format!("{base}{}", a.suffix())));
                }
            };
            if let Some(v) = f.variable {
                let base = field_symbol(ctx, v);
                if is_setter {
                    by(AccessKind::Write, Adapter::Write, &base);
                } else {
                    by(AccessKind::Read, Adapter::Read, &base);
                    by(AccessKind::Call, Adapter::Call, &base);
                }
                continue;
            }
            let base = super::members::application_symbol(ctx, fid, application);
            match f.kind {
                FunctionKind::Setter => by(AccessKind::Write, Adapter::Write, &base),
                FunctionKind::Getter => {
                    by(AccessKind::Read, Adapter::Read, &base);
                    by(AccessKind::Call, Adapter::Call, &base);
                }
                FunctionKind::Constructor | FunctionKind::SyntheticConstructor => {}
                _ => {
                    by(AccessKind::Call, Adapter::Call, &base);
                    by(AccessKind::Read, Adapter::Read, &base);
                    let base = if stub && !of_sdk {
                        created_symbol(ctx, cid, &base)
                    } else {
                        base
                    };
                    let entry = format!("{base}{}", Adapter::Call.suffix());
                    let called = crate::pruning::CALL_OF_OBJECT;
                    if name_str == "call"
                        && exit.iter().any(|(s, e)| s == "c:call" && *e == entry)
                        && exit.iter().all(|(s, _)| s != called)
                    {
                        exit.push((called.to_string(), entry));
                    }
                }
            }
        }
    }
    (exit, created)
}

/// The method `toString` of `Object`.
pub(super) fn object_to_string(ctx: &Context) -> Option<usize> {
    let name = ctx.interner.lookup("toString")?;
    let members = &ctx.program.class(ctx.core.object_class?).instance_members;
    members.get(&name).map(|f| f.0 as usize)
}

/// The `c:` and `g:` entries of a `toString` that no declaration has, with the symbols
/// `<base>$c` and `<base>$g`: `text` makes the string of the object, and `tearoff` its
/// function ([`FnBuilder::text_tearoff`]). Returns the lines of the method table.
pub(super) fn text_entries<'a, 'c>(
    ctx: &'c Context<'a>,
    module: &mut Module,
    unit: UnitId,
    base: &str,
    text: &dyn Fn(&mut FnBuilder<'a, 'c>, Operand) -> Operand,
    tearoff: &dyn Fn(&mut FnBuilder<'a, 'c>, Operand) -> Operand,
) -> [(String, String); 2] {
    [(Adapter::Call, "c:toString"), (Adapter::Read, "g:toString")].map(|(a, selector)| {
        let symbol = format!("{base}{}", a.suffix());
        let name = "toString".to_string();
        let mut b = FnBuilder::new(ctx, unit, symbol.clone(), name.clone(), Type::Ref);
        let this = Operand::Val(b.add_param("this".to_string(), Type::Ref));
        let args = Operand::Val(b.add_param_vector(DartEntryVector::Arguments));
        let desc = Operand::Val(b.add_param_vector(DartEntryVector::Descriptor));
        b.declare_arc_uniform_return();
        if a == Adapter::Call {
            b.nsm_on_mismatch = Some((this.clone(), name, 0));
        }
        let matches = b.unpack_closure(&[], args, desc, 0).is_some();
        b.nsm_on_mismatch = None;
        if matches {
            let make = if a == Adapter::Call { text } else { tearoff };
            let r = make(&mut b, this);
            b.terminate(Terminator::Return(Some(r)));
        }
        b.finish(module);
        (selector.to_string(), symbol)
    })
}

/// The class (or a superclass of the program) declares `noSuchMethod`: that of
/// `Object` does not count.
pub(super) fn has_own_no_such_method(ctx: &Context, cid: ClassId) -> bool {
    let Some(nsm) = ctx.interner.lookup("noSuchMethod") else {
        return false;
    };
    for c in linearization(ctx, cid) {
        if Some(c) == ctx.core.object_class {
            return false;
        }
        if let Some(&f) = ctx.program.classes[c.0 as usize].instance_members.get(&nsm)
            && implemented(ctx, f.0 as usize)
        {
            return true;
        }
    }
    false
}

/// The instance members of the superinterfaces of `cid` (superclasses,
/// mixins, `implements`, `on`, transitively) whose selector the table does not
/// have: (selector, use, what the forwarder is made from).
fn members_to_forward(
    ctx: &Context,
    cid: ClassId,
    table: &[(String, String)],
) -> Vec<(String, AccessKind, Forwarder)> {
    let mut seen_set: std::collections::HashSet<String> =
        table.iter().map(|(s, _)| s.clone()).collect();
    let mut exit = Vec::new();
    let mut stack = vec![cid];
    let mut classes = std::collections::HashSet::new();
    while let Some(c) = stack.pop() {
        if !classes.insert(c) || Some(c) == ctx.core.object_class {
            continue;
        }
        let class = &ctx.program.classes[c.0 as usize];
        stack.extend(class.supertype_class);
        stack.extend(class.mixin_classes.iter().copied());
        stack.extend(class.interface_classes.iter().copied());
        stack.extend(class.on_classes.iter().copied());
        let mut members: Vec<(&str, usize)> = class
            .instance_members
            .iter()
            .map(|(k, f)| (ctx.symbol_name(*k), f.0 as usize))
            .collect();
        members.sort();
        for (key, fid) in members {
            let f = &ctx.program.functions[fid];
            if f.static_
                || matches!(
                    f.kind,
                    FunctionKind::Constructor | FunctionKind::SyntheticConstructor
                )
            {
                continue;
            }
            let name_str = key.strip_suffix("_=").unwrap_or(key);
            let made_from = match unfit_private_member(ctx, cid, fid) {
                Some(required) => Forwarder {
                    class: cid,
                    function: FunctionElementId(required as u32),
                    ty: None,
                },
                None => forwarder(ctx, cid, fid),
            };
            let uses: &[AccessKind] = match f.kind {
                FunctionKind::Setter => &[AccessKind::Write],
                FunctionKind::ImplicitAccessor if key.ends_with("_=") => &[AccessKind::Write],
                // `(o as dynamic).x(1)` reads `x` and calls the value.
                FunctionKind::Getter | FunctionKind::ImplicitAccessor => {
                    &[AccessKind::Read, AccessKind::Call]
                }
                // A method: its call and its tear-off (`(o as dynamic).m`).
                _ => &[AccessKind::Call, AccessKind::Read],
            };
            for &use_site in uses {
                let s = selector_string(ctx, use_site, name_str, f.library);
                if seen_set.insert(s.clone()) {
                    exit.push((s, use_site, made_from));
                }
            }
        }
    }
    exit
}

/// A private member `fid` of another library that `cid` neither implements nor
/// inherits a `noSuchMethod` forwarder for. The class cannot declare the
/// forwarder (the member is not accessible there), so the VM gives it a stub that
/// throws `NoSuchMethodError` without calling `noSuchMethod`
/// (`inference_update_2/no_such_method_restriction`). The forwarder is that of a
/// concrete superclass of the member's library with a member of the name in its
/// interface; a mixin and an abstract class have none. So does the class whose
/// implementation has a type that does not fit
/// (`OutlineTypes::unfit_private_members`).
fn private_member_inaccessible(ctx: &Context, cid: ClassId, fid: usize) -> bool {
    let f = &ctx.program.functions[fid];
    if !ctx.symbol_name(f.name).starts_with('_')
        || ctx.program.classes[cid.0 as usize].library == f.library
    {
        return false;
    }
    if unfit_private_member(ctx, cid, fid).is_some() {
        return true;
    }
    let Some(key) = member_key(ctx, fid) else {
        return false;
    };
    if found_implementation(ctx, cid, key, Some(f.library)).is_some() {
        return false;
    }
    let superclass = |k: &ClassId| ctx.program.classes[k.0 as usize].supertype_class;
    !std::iter::successors(superclass(&cid), superclass)
        // More steps than classes: a cyclic hierarchy, already an error.
        .take(ctx.program.classes.len())
        .any(|k| {
            let class = &ctx.program.classes[k.0 as usize];
            class.library == f.library
                && !class.modifiers.is_abstract()
                && (ctx.declared_for(k, key, f.library).is_some()
                    || ctx.outline.hierarchy.get(k).is_some_and(|d| {
                        (d.supertypes.keys())
                            .any(|&s| ctx.declared_for(s, key, f.library).is_some())
                    }))
        })
}

/// The key of the instance member `fid` in `instance_members` (`x_=` for a setter).
fn member_key(ctx: &Context, fid: usize) -> Option<dartforge_intern::SymbolId> {
    let f = &ctx.program.functions[fid];
    let setter = f.kind == FunctionKind::Setter
        || f.variable.is_some_and(|v| {
            ctx.program.variables[v.0 as usize]
                .setter
                .is_some_and(|s| s.0 as usize == fid)
        });
    if setter {
        (ctx.interner).lookup(&format!("{}_=", ctx.symbol_name(f.name)))
    } else {
        Some(f.name)
    }
}

/// The member of `cid`'s interface that the private member `fid` stands for, when
/// what `cid` inherits as its implementation does not have its type
/// (`OutlineTypes::unfit_private_members`).
pub(super) fn unfit_private_member(ctx: &Context, cid: ClassId, fid: usize) -> Option<usize> {
    let unfit = &ctx.outline.unfit_private_members;
    if unfit.is_empty() {
        return None;
    }
    let library = ctx.program.functions[fid].library;
    (unfit.get(&(cid, member_key(ctx, fid)?, library))).map(|r| r.0 as usize)
}

/// What the method of `cid` that forwards the member `fid` of its interface to
/// `noSuchMethod` is made from (`OutlineTypes::forwarder`).
pub(super) fn forwarder(ctx: &Context, cid: ClassId, fid: usize) -> Forwarder {
    let library = ctx.program.functions[fid].library;
    member_key(ctx, fid)
        .and_then(|key| (ctx.outline).forwarder(ctx.interner, cid, key, library))
        .unwrap_or(Forwarder {
            class: cid,
            function: FunctionElementId(fid as u32),
            ty: None,
        })
}

/// Whether an interface of `cid` has such a member
/// ([`private_member_inaccessible`]): those get their stub in any class.
fn has_inaccessible_members(ctx: &Context, cid: ClassId) -> bool {
    let library = ctx.program.classes[cid.0 as usize].library;
    let Some(supertypes) = ctx.outline.hierarchy.get(cid).map(|d| &d.supertypes) else {
        return false;
    };
    supertypes.keys().any(|k| {
        let class = &ctx.program.classes[k.0 as usize];
        class.library != library
            && (class.instance_members.values())
                .any(|f| private_member_inaccessible(ctx, cid, f.0 as usize))
    })
}

/// The symbol of the method of `cid` that passes the member of `selector` to
/// `noSuchMethod` (uniform entry).
pub(super) fn forwarder_symbol(ctx: &Context, cid: ClassId, selector: &str) -> String {
    let class = &ctx.program.classes[cid.0 as usize];
    format!(
        "df.{}.{}.$nsm.{}",
        crate::context::escape_str(&ctx.library_name(class.library)),
        crate::context::escape_str(ctx.symbol_name(class.name)),
        crate::context::escape_str(selector)
    )
}

/// The `noSuchMethod` forwarder made from `made_from` (uniform entry):
/// unpacks the arguments as the member declares them (the defaults of the
/// omitted optional ones), and the runtime builds the `Invocation` in declaration
/// order and calls the `noSuchMethod` of the receiver.
///
/// With `thrower`, the class where the member is an inaccessible private member
/// (`private_member_inaccessible`), it throws `NoSuchMethodError` instead, after
/// the same checks of the arguments.
fn generate_nsm_forwarder(
    ctx: &Context,
    module: &mut Module,
    unit: UnitId,
    symbol: &str,
    made_from: Forwarder,
    ty: AccessKind,
    thrower: Option<ClassId>,
) {
    let fid = made_from.function.0 as usize;
    let f = &ctx.program.functions[fid];
    let name_str = ctx.symbol_name(f.name).to_string();
    let mut b = FnBuilder::new(ctx, unit, symbol.to_string(), name_str.clone(), Type::Ref);
    b.forwarder = Some(made_from);
    // The error belongs to the generated forwarder in the implementing class,
    // rather than to the private interface member in another library.
    let frame_name = thrower.map(|c| {
        let class = ctx.program.class(c);
        if let Some(declaration) = class.decl {
            let ast = &ctx.program.unit(unit).ast;
            b.mark_position(ast, ast.decl(declaration.decl).span.start);
        }
        format!("{}.{}", ctx.symbol_name(class.name), name_str)
    });
    let this = Operand::Val(b.add_param("this".to_string(), Type::Ref));
    let args = Operand::Val(b.add_param_vector(DartEntryVector::Arguments));
    let desc = Operand::Val(b.add_param_vector(DartEntryVector::Descriptor));
    b.declare_arc_uniform_return();
    // The tear-off of the method itself, as in the VM: a call of it with a wrong number
    // of arguments throws, and does not go to `noSuchMethod`.
    if ty == AccessKind::Read && f.variable.is_none() && f.kind == FunctionKind::Function {
        if b.unpack(&[], args, desc).is_some() {
            let c = b.forwarded_tearoff(this, made_from, thrower);
            b.terminate(Terminator::Return(Some(c)));
        }
        b.finish(module);
        return;
    }
    // The call of a getter or field reads it and calls the value.
    let calls_value = ty == AccessKind::Call && accessor(ctx, fid);
    let ty = if calls_value { AccessKind::Read } else { ty };
    let (values, names, tuple) = match ty {
        AccessKind::Call => {
            // Arguments that do not match (a dynamic call) go to
            // `noSuchMethod` as they are, also for the inaccessible member.
            let member = ctx.symbol_text(&name_str, f.library);
            b.nsm_on_mismatch = Some((this.clone(), member, 0));
            let Some(unpacked) = b.forwarded_arguments(fid, &this, args.clone(), desc.clone())
            else {
                b.finish(module);
                return;
            };
            unpacked
        }
        AccessKind::Read => (Vec::new(), Vec::new(), Operand::Constant(Constant::Int(0))),
        AccessKind::Write => {
            let v = b.emit(
                Instruction::LoadIndexed {
                    base: args.clone(),
                    index: Operand::Constant(Constant::Int(0)),
                },
                Type::Ref,
            );
            b.check_forwarded_value(fid, &this, &v);
            (vec![v], Vec::new(), Operand::Constant(Constant::Int(0)))
        }
    };
    let r = b.pass_to_no_such_method(fid, ty, this, values, names, tuple, thrower.is_some());
    let r = if calls_value && !b.is_terminated() {
        b.emit_call_with_check(
            Instruction::CallClosureForward {
                arc_owned: false,
                closure: r,
                args,
                desc,
            },
            Type::Ref,
        )
    } else {
        r
    };
    if !b.is_terminated() {
        b.terminate(Terminator::Return(Some(r)));
    }
    if let Some(info) = b.func.debug_info.as_mut() {
        info.user_name = frame_name;
    }
    b.finish(module);
}

/// The member `fid` is a getter, or the one of a field.
pub(super) fn accessor(ctx: &Context, fid: usize) -> bool {
    matches!(
        ctx.program.functions[fid].kind,
        FunctionKind::Getter | FunctionKind::ImplicitAccessor
    )
}

/// The arguments that a method passes to `noSuchMethod`: the values in the order of
/// the declaration, the names of the last ones, and the tuple of the type arguments
/// (0 when the method is not generic).
pub(super) type ForwardedArguments = (Vec<Operand>, Vec<String>, Operand);

impl FnBuilder<'_, '_> {
    /// The arguments of the uniform entry of a method made from `fid` that passes the
    /// call to the `noSuchMethod` of `this`, checked. `None` where they never match:
    /// `nsm_on_mismatch`, which ends here, says what the entry does then.
    pub(super) fn forwarded_arguments(
        &mut self,
        fid: usize,
        this: &Operand,
        args: Operand,
        desc: Operand,
    ) -> Option<ForwardedArguments> {
        let infos = self.function_params(fid);
        let n = self.type_parameter_count(fid);
        let unpacked = self.unpack_closure(&infos, args.clone(), desc.clone(), n);
        self.nsm_on_mismatch = None;
        let vals = unpacked?;
        // The member's signature checks the arguments, as the VM's
        // forwarder does (a dynamic call, or a covariant parameter).
        self.with_member_type_context(fid, Some(this.clone()), None, |b| {
            b.check_entry_arguments(fid, &vals);
        });
        let names: Vec<String> = infos
            .iter()
            .filter(|p| p.kind == ParameterKind::Named)
            .map(|p| p.name.clone().unwrap_or_default())
            .collect();
        // The tuple of the generic method comes after the arguments.
        let tuple = if self.generic_function(fid) {
            let own = self.slot_tuple(&args, &desc);
            let tuple = self.tuple_or_bounds_of(fid, own.clone(), this);
            // The passed type arguments against their bounds, as the VM's
            // forwarder entry (`(a.m as dynamic)<String>(…)` with `m<T
            // extends num>`).
            let recv = Some(this.clone());
            self.check_method_type_arguments(fid, &vals, recv, tuple.clone(), Some(own), false);
            tuple
        } else {
            Operand::Constant(Constant::Int(0))
        };
        Some((vals, names, tuple))
    }

    /// Checks the value `v` of a setter made from `fid` against the type of its
    /// parameter, with its name (`value` in the one of a field).
    pub(super) fn check_forwarded_value(&mut self, fid: usize, this: &Operand, v: &Operand) {
        let ctx = self.ctx;
        let variable = ctx.program.functions[fid].variable;
        let parameter = ctx.outline.functions[fid].parameters.first();
        let value_type = (self.combined_parameter(fid, 0)).or_else(|| match variable {
            Some(var) => Some(super::members::variable_type(ctx, var)),
            None => parameter.map(|p| p.ty),
        });
        let value_name = (parameter.and_then(|p| p.name)).filter(|_| variable.is_none());
        let value_name = value_name.map_or("value", |n| ctx.symbol_name(n));
        if let Some(t) = value_type.filter(|t| !super::typed_entry::is_top(ctx, *t)) {
            self.with_member_type_context(fid, Some(this.clone()), None, |b| {
                let rti = b.type_rti(t);
                b.cast_rti_in(
                    v.clone(),
                    rti,
                    super::rti::CastContext::Parameter(value_name.to_string()),
                );
            });
        }
    }

    /// Passes the use `ty` of the member `fid` to the `noSuchMethod` of `this`, or
    /// `throws` the error without calling it, and checks what it returns.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn pass_to_no_such_method(
        &mut self,
        fid: usize,
        ty: AccessKind,
        this: Operand,
        values: Vec<Operand>,
        names: Vec<String>,
        tuple: Operand,
        throws: bool,
    ) -> Operand {
        let ctx = self.ctx;
        let f = &ctx.program.functions[fid];
        let code = match ty {
            AccessKind::Call => 0,
            AccessKind::Read => 1,
            AccessKind::Write => 2,
        };
        // `_dartforgeNoSuchMethod`: 4 throws without calling `noSuchMethod`.
        let code = if throws { code | 4 } else { code };
        let npos = values.len() - names.len();
        let n_named = names.len();
        // `dartforge_forward_nsm` reads all the captures as `Ref`: the values
        // go boxed (docs/NATIVO-ESPACO-UNIFICADO.md §4.10, item 48).
        let mut fields: Vec<Operand> = (values.into_iter())
            .map(|v| self.coerce(v, Type::Ref))
            .collect();
        for n in names {
            fields.push(self.emit(Instruction::Const(Constant::String(n)), Type::Ref));
        }
        let env = self.emit(Instruction::AllocEnv { values: fields }, Type::Ref);
        // What the `Invocation` names.
        let member = ctx.symbol_text(ctx.symbol_name(f.name), f.library);
        let text = self.emit(Instruction::Const(Constant::String(member)), Type::Ref);
        let r = self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_forward_nsm".to_string(),
                args: vec![
                    (this.clone(), Type::Ref),
                    (Operand::Constant(Constant::Int(code)), Type::I64),
                    (text, Type::Ref),
                    (env, Type::Ref),
                    (Operand::Constant(Constant::Int(npos as i64)), Type::I64),
                    (Operand::Constant(Constant::Int(n_named as i64)), Type::I64),
                    (tuple.clone(), Type::I64),
                ],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        );
        // What `noSuchMethod` returns must be of the member's type: the VM's
        // forwarder casts it (a `bool` where a `String` is declared is a
        // `TypeError`, never a `String`).
        let returned = match (ty, f.variable) {
            (AccessKind::Write, _) => None,
            (AccessKind::Read, Some(var)) => Some(super::members::variable_type(ctx, var)),
            _ => Some(ctx.outline.functions[fid].return_type),
        };
        let returned = returned.map(|t| self.combined_return(fid).unwrap_or(t));
        if let Some(t) =
            returned.filter(|t| !super::typed_entry::is_top(ctx, *t) && !ctx.is_void(*t))
            && !self.is_terminated()
        {
            let tuple = (ty == AccessKind::Call && self.generic_function(fid)).then_some(tuple);
            self.with_member_type_context(fid, Some(this), tuple, |b| {
                let rti = b.type_rti(t);
                b.cast_rti(r.clone(), rti);
            });
        }
        r
    }
}

/// The uniform entries of an instance member (or field) of the module.
pub fn lower_function_adapters(ctx: &Context, module: &mut Module, fid: usize) {
    for application in 1..=super::members::applications_of(ctx, fid) {
        lower_function_adapters_at(ctx, module, fid, application, None);
    }
}

/// The entries of copy `application` of `fid` (`members::applications_of`): those of the
/// member itself, or the ones of class `created_in`, which checks for it
/// ([`created_symbol`]).
fn lower_function_adapters_at(
    ctx: &Context,
    module: &mut Module,
    fid: usize,
    application: usize,
    created_in: Option<ClassId>,
) {
    let f = &ctx.program.functions[fid];
    if f.static_ || f.class.is_none() || !implemented(ctx, fid) {
        return;
    }
    if matches!(
        f.kind,
        FunctionKind::Constructor | FunctionKind::SyntheticConstructor
    ) || f.factory
    {
        return;
    }
    if f.variable.is_some() {
        return;
    }
    let base = super::members::application_symbol(ctx, fid, application);
    let base = match created_in {
        Some(c) => created_symbol(ctx, c, &base),
        None => base,
    };
    let made_over = created_in.map(|c| super::typed_entry::MadeOver::find(ctx, c, &[c], fid));
    let adapters: &[Adapter] = match f.kind {
        FunctionKind::Setter => &[Adapter::Write],
        // `method_table_and_created` has the line `c:` of the SDK's own entry.
        _ if created_in.is_some() && ctx.program.library(f.library).is_sdk => &[Adapter::Read],
        FunctionKind::Getter => &[Adapter::Read, Adapter::Call],
        _ => &[Adapter::Call, Adapter::Read],
    };
    // The typed entry (`$tc`, `$ts`): only checks the covariant ones
    // (`typed_entry.rs`), and only exists when it skips some check.
    let mut list: Vec<(Adapter, bool)> = adapters.iter().map(|&a| (a, false)).collect();
    if created_in.is_some()
        || !matches!(f.kind, FunctionKind::Getter)
            && super::typed_entry::needs_typed_entry(ctx, fid)
    {
        list.extend(
            adapters
                .iter()
                .filter(|a| **a != Adapter::Read)
                .map(|&a| (a, true)),
        );
    }
    for (a, typed) in list {
        let symbol = if typed {
            format!("{base}$t{}", &a.suffix()[1..])
        } else {
            format!("{base}{}", a.suffix())
        };
        let unit = unit_of(ctx, f.class.expect("class member"));
        let Some(unit) = unit else { continue };
        let mut b = FnBuilder::new(
            ctx,
            unit,
            symbol,
            ctx.symbol_name(f.name).to_string(),
            Type::Ref,
        );
        b.in_adapter = true;
        b.made_over = made_over.clone();
        b.guaranteed_arity = typed;
        // A member with copies: each entry is that of its copy (the first
        // included, so that its `g:` entry tears it off exactly).
        if super::members::applications_of(ctx, fid) > 1 {
            b.application_of = Some((fid, application));
        }
        let recv = Operand::Val(b.add_param("this".to_string(), Type::Ref));
        // All member adapters receive the same nominal instance as the source
        // body. Preserve that origin when a getter is inlined into its adapter.
        b.this_param = Some(recv.clone());
        b.enclosing_class = f.class;
        let args = Operand::Val(b.add_param_vector(DartEntryVector::Arguments));
        let desc = Operand::Val(b.add_param_vector(DartEntryVector::Descriptor));
        b.declare_arc_uniform_return();
        let span = Span { start: 0, end: 0 };
        let r = match (a, f.kind) {
            (Adapter::Read, FunctionKind::Getter) => {
                if b.unpack(&[], args, desc).is_none() {
                    b.finish(module);
                    continue;
                }
                b.call_direct(fid, Some(recv), Vec::new())
            }
            (Adapter::Call, FunctionKind::Getter) => {
                let v = b.call_direct(fid, Some(recv), Vec::new());
                let v = b.coerce(v, Type::Ref);
                b.emit_call_with_check(
                    Instruction::CallClosureForward {
                        arc_owned: false,
                        closure: v,
                        args,
                        desc,
                    },
                    Type::Ref,
                )
            }
            (Adapter::Read, _) => {
                if b.unpack(&[], args, desc).is_none() {
                    b.finish(module);
                    continue;
                }
                match b.interop_tearoff(fid, span) {
                    Some(error) => error,
                    None => b.member_tearoff(recv, fid, made_over.as_ref()),
                }
            }
            _ => {
                let infos = b.function_params(fid);
                let member = ctx.symbol_text(ctx.symbol_name(f.name), f.library);
                b.nsm_on_mismatch = Some((recv.clone(), member.clone(), 0));
                // The type arguments too, before any value is checked. The caller of
                // the typed entry passed those that the static type requires.
                if !typed {
                    b.check_type_argument_count(&args, &desc, b.type_parameter_count(fid));
                }
                let unpacked = b.unpack(&infos, args.clone(), desc.clone());
                b.nsm_on_mismatch = None;
                let Some(vals) = unpacked else {
                    b.finish(module);
                    continue;
                };
                // The VM checks the arguments at the entry of the method, before the
                // body (and the native, in the SDK: `String.+(String)` cannot
                // receive a Smi as a String handle via `dynamic`): the
                // class covariant ones and those of a nominal type, with the message
                // " of 'name'" — before converting each one to the representation.
                b.finalizable_this = ctx.classify_this(fid);
                // A generic method: the tuple of the call (the slot after the
                // arguments) — it reaches the body and types the checks of the
                // parameters that mention the method's type variables.
                let mut passed = None;
                let tuple = b.generic_function(fid).then(|| {
                    let npos = b.emit(
                        Instruction::LoadIndexed {
                            base: desc.clone(),
                            index: Operand::Constant(Constant::Int(0)),
                        },
                        Type::I64,
                    );
                    let n_named = b.emit(
                        Instruction::LoadIndexed {
                            base: desc.clone(),
                            index: Operand::Constant(Constant::Int(1)),
                        },
                        Type::I64,
                    );
                    let index = b.emit(Instruction::Add(npos, n_named), Type::I64);
                    let own = b.emit(
                        Instruction::LoadIndexed {
                            base: args.clone(),
                            index,
                        },
                        Type::I64,
                    );
                    passed = Some(own.clone());
                    b.tuple_or_bounds_of(fid, own, &recv)
                });
                b.check_entry_arguments_with(fid, &vals, typed);
                if let Some(t) = &tuple {
                    let recv = Some(recv.clone());
                    b.check_method_type_arguments(fid, &vals, recv, t.clone(), passed, typed);
                }
                let reprs: Vec<Type> = ctx.outline.functions[fid]
                    .parameters
                    .iter()
                    .map(|p| b.repr(p.ty))
                    .collect();
                let vals: Vec<Operand> = vals
                    .into_iter()
                    .zip(reprs)
                    .map(|(v, r)| b.coerce(v, r))
                    .collect();
                if let Some(t) = tuple {
                    b.armed_tuple = Some(t);
                }
                b.call_direct(fid, Some(recv), vals)
            }
        };
        let r = if matches!(b.operand_type(&r), Type::Void) {
            Operand::Constant(Constant::Null)
        } else {
            b.coerce(r, Type::Ref)
        };
        b.terminate(Terminator::Return(Some(r)));
        b.finish(module);
    }
}

/// The entry `symbol` that reads the method `fid`, of copy `application`, as the function of
/// the member `made_over` that the front end makes over it.
pub(super) fn lower_made_tearoff(
    ctx: &Context,
    module: &mut Module,
    fid: usize,
    application: usize,
    made_over: &super::typed_entry::MadeOver,
    symbol: String,
) {
    let f = &ctx.program.functions[fid];
    let unit = unit_of(ctx, f.class.expect("class member")).expect("a class has a unit");
    let name = ctx.symbol_name(f.name).to_string();
    let mut b = FnBuilder::new(ctx, unit, symbol, name, Type::Ref);
    b.in_adapter = true;
    b.made_over = Some(made_over.clone());
    if super::members::applications_of(ctx, fid) > 1 {
        b.application_of = Some((fid, application));
    }
    let recv = Operand::Val(b.add_param("this".to_string(), Type::Ref));
    b.this_param = Some(recv.clone());
    b.enclosing_class = f.class;
    let args = Operand::Val(b.add_param_vector(DartEntryVector::Arguments));
    let desc = Operand::Val(b.add_param_vector(DartEntryVector::Descriptor));
    b.declare_arc_uniform_return();
    if b.unpack(&[], args, desc).is_some() {
        let r = b.member_tearoff(recv, fid, Some(made_over));
        b.terminate(Terminator::Return(Some(r)));
    }
    b.finish(module);
}

/// The uniform entries of an instance field: `$g`, `$c` and, if it has a
/// setter, `$s`.
pub fn lower_field_adapters(ctx: &Context, module: &mut Module, vid: VariableId) {
    lower_field_adapters_at(ctx, module, vid, None);
}

/// What the symbols of the entries of the mixin field `vid` in the `application`-th
/// application of the mixin, counted from the base, begin with. Without a number, they are
/// those of the outermost one ([`field_symbol`]).
pub(super) fn application_field_symbol(
    ctx: &Context,
    vid: VariableId,
    application: Option<usize>,
) -> String {
    let base = field_symbol(ctx, vid);
    match application {
        Some(application) => format!("{base}$app{application}"),
        None => base,
    }
}

/// [`lower_field_adapters`], for the slot of one application of a mixin
/// ([`application_field_symbol`]).
pub(super) fn lower_field_adapters_at(
    ctx: &Context,
    module: &mut Module,
    vid: VariableId,
    application: Option<usize>,
) {
    let v = &ctx.program.variables[vid.0 as usize];
    let Some(cid) = v.class else { return };
    if v.static_ {
        return;
    }
    let Some(unit) = unit_of(ctx, cid) else {
        return;
    };
    let base = application_field_symbol(ctx, vid, application);
    let span = Span { start: 0, end: 0 };
    let mut types = vec![Adapter::Read, Adapter::Call];
    if v.setter.is_some() {
        types.push(Adapter::Write);
    }
    for a in types {
        let mut b = FnBuilder::new(
            ctx,
            unit,
            format!("{base}{}", a.suffix()),
            ctx.symbol_name(v.name).to_string(),
            Type::Ref,
        );
        b.in_adapter = true;
        b.field_application = application.map(|n| (cid, n));
        let recv = Operand::Val(b.add_param("this".to_string(), Type::Ref));
        let args = Operand::Val(b.add_param_vector(DartEntryVector::Arguments));
        let desc = Operand::Val(b.add_param_vector(DartEntryVector::Descriptor));
        b.declare_arc_uniform_return();
        let r = match a {
            Adapter::Read => {
                if b.unpack(&[], args, desc).is_none() {
                    b.finish(module);
                    continue;
                }
                b.read_field_with_late(recv, vid, span)
            }
            Adapter::Call => {
                let x = b.read_field_with_late(recv, vid, span);
                let x = b.coerce(x, Type::Ref);
                b.emit_call_with_check(
                    Instruction::CallClosureForward {
                        arc_owned: false,
                        closure: x,
                        args,
                        desc,
                    },
                    Type::Ref,
                )
            }
            Adapter::Write => {
                let one = [super::closures::EntryParam {
                    name: None,
                    kind: ParameterKind::Required,
                    required: true,
                    pattern: super::closures::DefaultValue::Absent,
                }];
                let Some(vals) = b.unpack(&one, args, desc) else {
                    b.finish(module);
                    continue;
                };
                // The implicit setter checks the value against the field's
                // type, as the VM's (`… of 'value'`): a dynamic write or a
                // covariant one through a supertype.
                let field_type = super::members::variable_type(ctx, vid);
                if !super::typed_entry::is_top(ctx, field_type) {
                    let saved = (b.this_param.replace(recv.clone()), b.enclosing_class);
                    b.enclosing_class = Some(cid);
                    let rti = b.type_rti(field_type);
                    b.cast_rti_in(
                        vals[0].clone(),
                        rti,
                        super::rti::CastContext::Parameter("value".to_string()),
                    );
                    (b.this_param, b.enclosing_class) = saved;
                }
                b.store_field(recv, vid, vals[0].clone(), span);
                Operand::Constant(Constant::Null)
            }
        };
        let r = b.coerce(r, Type::Ref);
        b.terminate(Terminator::Return(Some(r)));
        b.finish(module);
    }
}

/// The unit that declares the class (where its adapters are lowered).
pub(super) fn unit_of(ctx: &Context, cid: ClassId) -> Option<dartforge_elements::model::UnitId> {
    let c = &ctx.program.classes[cid.0 as usize];
    c.decl
        .map(|d| d.unit)
        .or_else(|| ctx.program.library(c.library).units.first().copied())
}

/// The function in place of a rejected SDK member: the same signature, and the
/// body warns at runtime which member and why
/// (`dartforge_member_rejected`) — never a wrong output.
pub fn rejected_function(ctx: &Context, fid: usize, reason: &str) -> Function {
    let f = &ctx.program.functions[fid];
    let unit = match f.node {
        dartforge_elements::model::FunctionRef::Function { unit, .. }
        | dartforge_elements::model::FunctionRef::Constructor { unit, .. } => Some(unit),
        dartforge_elements::model::FunctionRef::None => f.class.and_then(|c| unit_of(ctx, c)),
    }
    .or_else(|| ctx.program.library(f.library).units.first().copied())
    .expect("library with a unit");
    let generative = super::generative_constructor(ctx, fid);
    let ret = if generative {
        Type::Void
    } else {
        ctx.hir_return(fid)
    };
    let symbol = super::symbol_of(ctx, fid);
    let mut b = FnBuilder::new(
        ctx,
        unit,
        symbol.clone(),
        ctx.symbol_name(f.name).to_string(),
        ret,
    );
    let with_this = (f.class.is_some() && !f.static_ && !f.factory) || generative;
    if with_this {
        b.add_param("this".to_string(), Type::Ref);
    }
    if let Some(d) = ctx.outline.functions.get(fid) {
        for p in &d.parameters {
            let t = b.repr(p.ty);
            b.add_param("p".to_string(), t);
        }
    }
    let text = format!("{symbol} ({reason})");
    let t = b.emit(Instruction::Const(Constant::String(text)), Type::Ref);
    b.emit(
        Instruction::CallRuntime {
            name: "dartforge_member_rejected".to_string(),
            args: vec![(t, Type::Ref)],
            ret_ty: Type::Void,
        },
        Type::Void,
    );
    b.terminate(Terminator::Unreachable);
    b.func
}

/// The ARC facts of a rejection body (which never returns, but keeps the
/// signature of the member): the Ref return follows the Owned convention and the
/// non-Ref parameters, in the representation of the Dart type, are scalars.
fn register_rejection_facts(ctx: &Context, module: &mut Module, f: &Function) {
    if !ctx.arc_memory {
        return;
    }
    if f.return_ty == Type::Ref {
        module.dart_ref_returns.insert(f.symbol.clone());
    }
    let scalars: std::collections::HashSet<ValueId> = f
        .params
        .iter()
        .filter(|(_, _, t)| matches!(t, Type::I64 | Type::F64 | Type::I1 | Type::I8))
        .map(|(v, _, _)| *v)
        .collect();
    if !scalars.is_empty() {
        module
            .dart_scalar_parameters
            .entry(f.symbol.clone())
            .or_default()
            .extend(scalars);
    }
}

/// Lowers a source SDK function in a separate module; if it does not lower
/// (a construct diagnostic, a pending native, an intrinsic, a panic of the
/// lowering, a verifier problem), the module receives in its place the
/// rejected function (`rejected_function`), and the reason goes to
/// `Module::rejected`.
pub fn lower_function_or_reject(ctx: &Context, module: &mut Module, fid: usize) {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Module::new();
        m.sdk_mode = true;
        super::lower_function(ctx, &mut m, fid);
        if m.errors.is_empty() {
            let problems = super::verifier::verify(&m);
            m.errors.extend(problems);
        }
        m
    }));
    let reason = match &r {
        Ok(m) if m.errors.is_empty() => None,
        Ok(m) => Some(
            m.errors[0]
                .strip_prefix(crate::UNSUPPORTED_PREFIX)
                .unwrap_or(&m.errors[0])
                .to_string(),
        ),
        Err(p) => Some(format!(
            "lowering panic: {}",
            p.downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default()
        )),
    };
    match (r, reason) {
        (Ok(mut m), None) => {
            module.functions.extend(std::mem::take(&mut m.functions));
            super::join_arc_facts(module, &mut m);
            module.globals.extend(m.globals);
        }
        (_, Some(reason)) => {
            if !super::members::has_body(ctx, fid) {
                return;
            }
            let short = reason
                .rsplit_once(" (")
                .map_or(reason.as_str(), |(a, _)| a)
                .to_string();
            let symbol = super::symbol_of(ctx, fid);
            let f = rejected_function(ctx, fid, &short);
            register_rejection_facts(ctx, module, &f);
            module.functions.push(f);
            // The whole diagnostic goes into the summary, with the position.
            module.rejected.push((symbol, reason));
        }
        (Err(_), None) => unreachable!(),
    }
}

/// The functions that return the non-literal default values of the parameters
/// of the functions of the module (`members::pattern_symbol`): a caller from outside
/// the module (the program) does not have the resolutions of the SDK units and calls
/// this function instead of lowering the expression.
pub fn lower_sdk_patterns(ctx: &Context, module: &mut Module) {
    for (fid, f) in ctx.program.functions.iter().enumerate() {
        if !ctx.library_in_module(f.library) {
            continue;
        }
        let unit = match f.node {
            dartforge_elements::model::FunctionRef::Function { unit, .. }
            | dartforge_elements::model::FunctionRef::Constructor { unit, .. } => unit,
            dartforge_elements::model::FunctionRef::None => continue,
        };
        let base_symbol = super::symbol_of(ctx, fid);
        let b = FnBuilder::new(ctx, unit, String::new(), String::new(), Type::Ref);
        let Some((unit_ref, params)) = b.parameters_of(fid) else {
            continue;
        };
        let exported: Vec<usize> = params
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.default_value.is_some_and(|e| {
                    !super::members::literal_pattern(&ctx.program.unit(unit_ref).ast, e)
                })
            })
            .map(|(i, _)| i)
            .collect();
        drop(b);
        for i in exported {
            let symbol = format!("{base_symbol}.padrao.{i}");
            let mut b = FnBuilder::new(ctx, unit, symbol.clone(), symbol.clone(), Type::Ref);
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let v = b
                    .default_value(fid, i)
                    .unwrap_or(Operand::Constant(Constant::Null));
                let v = b.coerce(v, Type::Ref);
                b.terminate(Terminator::Return(Some(v)));
                b
            }));
            match r {
                Ok(mut b) if b.errors.is_empty() => {
                    // Dart body called by the module of the parameter: the Ref
                    // return is Owned.
                    if ctx.arc_memory {
                        b.dart_ref_returns.insert(symbol.clone());
                    }
                    b.finish(module);
                }
                Ok(b) => {
                    let reason = b.errors[0].clone();
                    module
                        .functions
                        .push(rejected_pattern(ctx, unit, &symbol, &reason));
                    module.rejected.push((symbol, reason));
                }
                Err(_) => {
                    let reason = "panic while lowering the default value".to_string();
                    module
                        .functions
                        .push(rejected_pattern(ctx, unit, &symbol, &reason));
                    module.rejected.push((symbol, reason));
                }
            }
        }
    }
}

/// The default function that does not lower: warns at runtime, like the
/// rejected functions.
fn rejected_pattern(
    ctx: &Context,
    unit: dartforge_elements::model::UnitId,
    symbol: &str,
    reason: &str,
) -> Function {
    let mut b = FnBuilder::new(ctx, unit, symbol.to_string(), symbol.to_string(), Type::Ref);
    let short = reason
        .strip_prefix(crate::UNSUPPORTED_PREFIX)
        .unwrap_or(reason);
    let t = b.emit(
        Instruction::Const(Constant::String(format!("{symbol} ({short})"))),
        Type::Ref,
    );
    b.emit(
        Instruction::CallRuntime {
            name: "dartforge_member_rejected".to_string(),
            args: vec![(t, Type::Ref)],
            ret_ty: Type::Void,
        },
        Type::Void,
    );
    b.terminate(Terminator::Unreachable);
    b.func
}

/// The `_dartforge*` helpers of the source SDK that the runtime looks up by
/// name (`natives_lists.rs`, `helper`), the only ones registered at startup.
/// The others are called directly by generated code: registering them would
/// only keep them, and what they reach, alive in every program (a hello world
/// carried `_dartforgeLoadLibrary` and the `Future` machinery). The test
/// `runtime_helpers_match_the_runtime_lookups` keeps the list equal to the
/// names the runtime sources mention.
pub const RUNTIME_HELPERS: &[&str] = &[
    "_dartforgeArgumentError",
    "_dartforgeArgumentErrorValue",
    "_dartforgeAssertionError",
    "_dartforgeCallError",
    "_dartforgeDatagram",
    "_dartforgeFormatError",
    "_dartforgeIndexError",
    "_dartforgeJavaScriptError",
    "_dartforgeLateError",
    "_dartforgeListingEntry",
    "_dartforgeListingError",
    "_dartforgeMessageResources",
    "_dartforgeNoSuchMethod",
    "_dartforgeOSError",
    "_dartforgeOutOfMemoryError",
    "_dartforgePointer",
    "_dartforgePortAndCapabilities",
    "_dartforgeRangeError",
    "_dartforgeReadyMessage",
    "_dartforgeRebuildCopiedIndex",
    "_dartforgeResourceDescriptor",
    "_dartforgeResourceFile",
    "_dartforgeResourcesMessage",
    "_dartforgeSendPort",
    "_dartforgeSetBaseUri",
    "_dartforgeStackOverflowError",
    "_dartforgeStartFailure",
    "_dartforgeStartIo",
    "_dartforgeStartIsolate",
    "_dartforgeStateError",
    "_dartforgeTypeError",
    "_dartforgeUnsupportedError",
    EXPANDO_HELPER,
];

/// The function of the SDK itself that makes the tables of copied `Expando`s again
/// (`expando_patch.dart`). `dart:_compact_hash` has another one with this name, for its own
/// tables.
pub(super) const EXPANDO_HELPER: &str = "_rehashObjects";

/// Whether function `f` is the one that the runtime finds as `name`. The runtime looks it up
/// by the name alone, so a function of the program with the same name must not take its place.
fn is_runtime_helper(ctx: &Context, f: &FunctionElement, name: &str) -> bool {
    let library = ctx.program.library(f.library);
    f.class.is_none()
        && RUNTIME_HELPERS.contains(&name)
        && library.is_sdk
        && (name != EXPANDO_HELPER || library.uri == "dart:core")
}

/// The adapters of the instance members of the classes of the module and the
/// method tables of its concrete classes (source SDK).
pub fn lower_adapters_and_tables(ctx: &Context, module: &mut Module) {
    lower_sdk_patterns(ctx, module);
    for (fid, f) in ctx.program.functions.iter().enumerate() {
        let name_str = ctx.symbol_name(f.name);
        if !is_runtime_helper(ctx, f, name_str) {
            continue;
        }
        // A helper the closed world may leave out: the program registers it,
        // under the guard of its producers (`dynamic_invocation.rs`).
        if let Some(producers) = super::dynamic_invocation::guarded_helper(ctx, name_str) {
            if !ctx.sdk_library {
                module.guarded_helpers.push((
                    name_str.to_string(),
                    super::symbol_of(ctx, fid),
                    producers,
                ));
            }
            continue;
        }
        if ctx.library_in_module(f.library) {
            module
                .helpers
                .push((name_str.to_string(), super::symbol_of(ctx, fid)));
        }
    }
    for (k, class) in ctx.program.classes.iter().enumerate() {
        let cid = ClassId(k as u32);
        if !ctx.library_in_module(class.library) {
            continue;
        }
        let mut fids: Vec<usize> = class
            .instance_members
            .values()
            .map(|f| f.0 as usize)
            .collect();
        fids.sort_unstable();
        fids.dedup();
        for fid in fids {
            // Outside the closed world (C7): no entry in the table, no adapter.
            if ctx.program.functions[fid].class != Some(cid) || ctx.pruned_member(fid) {
                continue;
            }
            adapters_or_reject(ctx, module, |m| lower_function_adapters(ctx, m, fid));
        }
        for &vid in &class.fields {
            if ctx.program.variables[vid.0 as usize].static_ || ctx.pruned_field(vid) {
                continue;
            }
            adapters_or_reject(ctx, module, |m| lower_field_adapters(ctx, m, vid));
        }
        let concrete = !class.modifiers.is_abstract() && !super::members::is_mixin(ctx, cid);
        if concrete && let Some(id) = ctx.class_id_of(cid) {
            let (mut table, created) = method_table_and_created(ctx, cid);
            for (fid, application) in created {
                adapters_or_reject(ctx, module, |m| {
                    lower_function_adapters_at(ctx, m, fid, application, Some(cid));
                });
            }
            // The VM implements `_StackTrace.toString` in C++, without a Dart
            // declaration in the class. Our object keeps the string in field zero, or
            // the addresses of the `throw` that the runtime symbolizes on the first
            // request (the symbolic stack trace, §13.14).
            if ctx.symbol_name(class.name) == "_StackTrace"
                && ctx.program.library(class.library).uri == "dart:core"
                && let Some(u) = unit_of(ctx, cid)
            {
                let base = "df.$stackTrace.toString";
                let text = |b: &mut FnBuilder<'_, '_>, this: Operand| {
                    b.emit(
                        Instruction::CallRuntime {
                            name: "dartforge_stack_trace_string".to_string(),
                            args: vec![(this, Type::Ref)],
                            ret_ty: Type::Ref,
                        },
                        Type::Ref,
                    )
                };
                let entries = text_entries(ctx, module, u, base, &text, &|b, this| {
                    b.text_tearoff(this, base, &text)
                });
                table.retain(|(s, _)| !entries.iter().any(|(e, _)| e == s));
                table.extend(entries);
            }
            // The layout generated for enums keeps `_Enum._name` in field 1.
            // SDK extensions (byName/asNameMap) read that field through the
            // private selector of dart:core, including in user enums.
            if super::enums::is_enum(ctx, cid)
                && let Some(decl) = class.decl
            {
                let symbol = format!(
                    "df.{}.{}.$enumName$g",
                    crate::context::escape_str(&ctx.library_name(class.library)),
                    crate::context::escape_str(ctx.symbol_name(class.name))
                );
                let mut b = FnBuilder::new(
                    ctx,
                    decl.unit,
                    symbol.clone(),
                    "_name".to_string(),
                    Type::Ref,
                );
                let this = Operand::Val(b.add_param("this".to_string(), Type::Ref));
                b.add_param_vector(DartEntryVector::Arguments);
                b.add_param_vector(DartEntryVector::Descriptor);
                b.declare_arc_uniform_return();
                let name_str = b.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_object_get".to_string(),
                        args: vec![
                            (this, Type::Ref),
                            (Operand::Constant(Constant::Int(1)), Type::I64),
                        ],
                        ret_ty: Type::Ref,
                    },
                    Type::Ref,
                );
                b.terminate(Terminator::Return(Some(name_str)));
                b.finish(module);
                table.retain(|(s, _)| s != "g:_name@dart:core");
                table.push(("g:_name@dart:core".to_string(), symbol));
                // `index` (field 0) through the selector: `x.index` with `x` of type
                // `Enum` or `T extends Enum` (the analyzer's `EnumSet.updated`)
                // arrives through the table, not through the static type.
                let symbol = format!(
                    "df.{}.{}.$enumIndex$g",
                    crate::context::escape_str(&ctx.library_name(class.library)),
                    crate::context::escape_str(ctx.symbol_name(class.name))
                );
                let mut b = FnBuilder::new(
                    ctx,
                    decl.unit,
                    symbol.clone(),
                    "index".to_string(),
                    Type::Ref,
                );
                let this = Operand::Val(b.add_param("this".to_string(), Type::Ref));
                b.add_param_vector(DartEntryVector::Arguments);
                b.add_param_vector(DartEntryVector::Descriptor);
                b.declare_arc_uniform_return();
                let index = b.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_object_get".to_string(),
                        args: vec![
                            (this, Type::Ref),
                            (Operand::Constant(Constant::Int(0)), Type::I64),
                        ],
                        ret_ty: Type::I64,
                    },
                    Type::I64,
                );
                let index = b.coerce(index, Type::Ref);
                b.terminate(Terminator::Return(Some(index)));
                b.finish(module);
                table.retain(|(s, _)| s != "g:index");
                table.push(("g:index".to_string(), symbol));
            }
            // An enum without an override gets `Enum.name` from the emitter. The
            // selector table must use that same body, including when the
            // value is printed by the source `List.toString`.
            if super::enums::is_enum(ctx, cid)
                && !super::enums::overrides_to_string(ctx, cid)
                && let Some(decl) = class.decl
            {
                let base = format!(
                    "df.{}.{}.toString",
                    crate::context::escape_str(&ctx.library_name(class.library)),
                    crate::context::escape_str(ctx.symbol_name(class.name))
                );
                let text = |b: &mut FnBuilder<'_, '_>, this: Operand| {
                    b.emit_call_with_check(
                        Instruction::CallStatic {
                            symbol: base.clone(),
                            args: vec![this],
                            ret_ty: Type::Ref,
                        },
                        Type::Ref,
                    )
                };
                let entries = text_entries(ctx, module, decl.unit, &base, &text, &|b, this| {
                    b.enum_text_tearoff(cid, this)
                });
                table.retain(|(s, _)| !entries.iter().any(|(e, _)| e == s));
                table.extend(entries);
            }
            // `noSuchMethod` forwarders: the class with its own `noSuchMethod`
            // answers every member of its interfaces that it does not
            // implement (the VM generates the forwarder in the kernel). Without
            // one, only those that it cannot implement.
            let forwards = has_own_no_such_method(ctx, cid);
            if let Some(decl) = class.decl
                && (forwards || has_inaccessible_members(ctx, cid))
            {
                for (selector, ty, made_from) in members_to_forward(ctx, cid, &table) {
                    let fid = made_from.function.0 as usize;
                    let thrower = private_member_inaccessible(ctx, cid, fid).then_some(cid);
                    if !forwards && thrower.is_none() {
                        continue;
                    }
                    let symbol = forwarder_symbol(ctx, cid, &selector);
                    generate_nsm_forwarder(ctx, module, decl.unit, &symbol, made_from, ty, thrower);
                    let kind = &ctx.program.functions[fid].kind;
                    if selector == "c:call"
                        && !matches!(kind, FunctionKind::Getter | FunctionKind::ImplicitAccessor)
                    {
                        let called = crate::pruning::CALL_OF_OBJECT.to_string();
                        table.push((called, symbol.clone()));
                    }
                    table.push((selector, symbol));
                }
            }
            module
                .method_tables
                .push((id, table_symbol(ctx, cid), table));
        }
    }
    // The table function of every compiled concrete class (the allocation, in
    // any module, registers the table of the class).
    for (k, class) in ctx.program.classes.iter().enumerate() {
        let cid = ClassId(k as u32);
        if !ctx.compiled_library(class.library)
            || class.modifiers.is_abstract()
            || super::members::is_mixin(ctx, cid)
        {
            continue;
        }
        if let Some(id) = ctx.class_id_of(cid) {
            module.table_functions.insert(id, table_symbol(ctx, cid));
        }
    }
    // The same for the record shapes of the compiled SDK: nothing registers
    // them at startup, unlike those of the program.
    for k in 0..ctx.sdk_shapes {
        module.table_functions.insert(
            crate::context::SHAPE_BASE_ID + k as u32,
            shape_table_symbol(k),
        );
    }
}

/// The function that returns the method table of the record shape `k`.
fn shape_table_symbol(k: usize) -> String {
    format!("df.mt.$record.{k}")
}

/// The function that returns the method table of a class:
/// `df.mt.<library>.<Class>`.
pub fn table_symbol(ctx: &Context, cid: ClassId) -> String {
    let c = &ctx.program.classes[cid.0 as usize];
    format!(
        "df.mt.{}.{}",
        crate::context::escape_str(&ctx.library_name(c.library)),
        crate::context::escape_str(ctx.symbol_name(c.name))
    )
}

/// The adapters generated by `generate`; those that do not lower become entries that
/// warn at runtime.
fn adapters_or_reject(ctx: &Context, module: &mut Module, generate: impl FnOnce(&mut Module)) {
    let mut m = Module::new();
    m.sdk_mode = true;
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| generate(&mut m)));
    if r.is_ok() && m.errors.is_empty() {
        module.functions.extend(std::mem::take(&mut m.functions));
        super::join_arc_facts(module, &mut m);
        module.globals.extend(m.globals);
        return;
    }
    let reason = m
        .errors
        .first()
        .map(|e| {
            e.strip_prefix(crate::UNSUPPORTED_PREFIX)
                .unwrap_or(e)
                .to_string()
        })
        .unwrap_or_else(|| "lowering panic".to_string());
    let reason = reason
        .rsplit_once(" (")
        .map_or(reason.as_str(), |(a, _)| a)
        .to_string();
    // Each built uniform entry and the corresponding typed one
    // (`$tc`/`$ts`, `typed_entry.rs`), which the table may cite even without
    // having been built before the error.
    let mut entries: Vec<(String, String)> = Vec::new();
    for f in &m.functions {
        let s = &f.symbol;
        if !(s.ends_with("$c")
            || s.ends_with("$g")
            || s.ends_with("$s")
            || s.ends_with("$tc")
            || s.ends_with("$ts"))
        {
            continue;
        }
        let typed =
            (s.ends_with("$c") || s.ends_with("$s")) && !s.ends_with("$tc") && !s.ends_with("$ts");
        for symbol in [
            Some(s.clone()),
            typed.then(|| format!("{}$t{}", &s[..s.len() - 2], &s[s.len() - 1..])),
        ]
        .into_iter()
        .flatten()
        {
            if !entries.iter().any(|(x, _)| *x == symbol) {
                entries.push((symbol, f.name.clone()));
            }
        }
    }
    for (symbol, name_str) in entries {
        let unit = ctx
            .program
            .units
            .iter()
            .position(|_| true)
            .map(|u| dartforge_elements::model::UnitId(u as u32));
        let Some(unit) = unit else { continue };
        let mut b = FnBuilder::new(ctx, unit, symbol.clone(), name_str, Type::Ref);
        b.add_param("this".to_string(), Type::Ref);
        b.add_param_vector(DartEntryVector::Arguments);
        b.add_param_vector(DartEntryVector::Descriptor);
        b.declare_arc_uniform_return();
        let t = b.emit(
            Instruction::Const(Constant::String(format!("{symbol} ({reason})"))),
            Type::Ref,
        );
        b.emit(
            Instruction::CallRuntime {
                name: "dartforge_member_rejected".to_string(),
                args: vec![(t, Type::Ref)],
                ret_ty: Type::Void,
            },
            Type::Void,
        );
        b.terminate(Terminator::Unreachable);
        module.rejected.push((symbol, reason.clone()));
        // With the facts of the uniform ABI (vectors and return) declared above.
        b.finish(module);
    }
}
/// The getter of a `late` field with an initializer of the source SDK, or its
/// rejection: `build` lowers the getter in a separate module; if it has a
/// diagnostic (or the lowering panics), the function that
/// warns at runtime takes its place.
pub fn lower_late_getter_or_reject(
    ctx: &Context,
    module: &mut Module,
    vid: VariableId,
    unit: dartforge_elements::model::UnitId,
    application: Option<usize>,
    build: impl Fn(&mut Module),
) {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Module::new();
        m.sdk_mode = true;
        build(&mut m);
        if m.errors.is_empty() {
            let problems = super::verifier::verify(&m);
            m.errors.extend(problems);
        }
        m
    }));
    let symbol = super::late_field_getter_symbol(ctx, vid, application);
    let reason = match r {
        Ok(mut m) if m.errors.is_empty() => {
            module.functions.extend(std::mem::take(&mut m.functions));
            super::join_arc_facts(module, &mut m);
            module.globals.extend(m.globals);
            return;
        }
        Ok(m) => m.errors[0]
            .strip_prefix(crate::UNSUPPORTED_PREFIX)
            .unwrap_or(&m.errors[0])
            .to_string(),
        Err(_) => "lowering panic".to_string(),
    };
    let reason = reason
        .rsplit_once(" (")
        .map_or(reason.as_str(), |(a, _)| a)
        .to_string();
    let name_str = ctx
        .symbol_name(ctx.program.variables[vid.0 as usize].name)
        .to_string();
    let mut b = FnBuilder::new(ctx, unit, symbol.clone(), name_str, Type::Ref);
    b.add_param("this".to_string(), Type::Ref);
    let t = b.emit(
        Instruction::Const(Constant::String(format!("{symbol} ({reason})"))),
        Type::Ref,
    );
    b.emit(
        Instruction::CallRuntime {
            name: "dartforge_member_rejected".to_string(),
            args: vec![(t, Type::Ref)],
            ret_ty: Type::Void,
        },
        Type::Void,
    );
    b.terminate(Terminator::Unreachable);
    register_rejection_facts(ctx, module, &b.func);
    module.functions.push(b.func);
    module.rejected.push((symbol, reason));
}

/// The lazy getter of a source SDK global (or its rejection) and the
/// setter `<getter>$set`, which another module calls to write the global.
/// The program global outside the closed world (C7, `native_world.rs`): the
/// getter throws (`FnBuilder::pruned_body`); the setter is the usual one.
pub fn lower_pruned_global(
    ctx: &Context,
    module: &mut Module,
    vid: VariableId,
    unit: dartforge_elements::model::UnitId,
    repr: Type,
) {
    let name_str = ctx
        .symbol_name(ctx.program.variables[vid.0 as usize].name)
        .to_string();
    let getter = super::global_symbol(ctx, vid);
    let mut b = FnBuilder::new(ctx, unit, getter.clone(), name_str.clone(), repr);
    b.pruned_body();
    // The existing throw-only stub keeps the declared Dart getter ABI. Ref
    // means the managed Dart value, not a native handle stored inside it.
    register_rejection_facts(ctx, module, &b.func);
    b.finish(module);
    let mut s = FnBuilder::new(ctx, unit, format!("{getter}$set"), name_str, Type::Void);
    let v = s.add_param("v".to_string(), repr);
    // The value arrives in the representation of the Dart type of the global: scalar if not Ref.
    if ctx.arc_memory && matches!(repr, Type::I64 | Type::F64 | Type::I1 | Type::I8) {
        s.dart_scalar_parameters
            .entry(s.func.symbol.clone())
            .or_default()
            .insert(v);
    }
    s.store_global(vid, Operand::Val(v), Span { start: 0, end: 0 });
    s.terminate(Terminator::Return(None));
    s.finish(module);
}

pub fn lower_global_or_reject(
    ctx: &Context,
    module: &mut Module,
    vid: VariableId,
    unit: dartforge_elements::model::UnitId,
    repr: Type,
) {
    let name_str = ctx
        .symbol_name(ctx.program.variables[vid.0 as usize].name)
        .to_string();
    let getter = super::global_symbol(ctx, vid);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = Module::new();
        m.sdk_mode = true;
        let mut b = FnBuilder::new(ctx, unit, getter.clone(), name_str.clone(), repr);
        b.lower_global_getter(vid, repr);
        b.finish(&mut m);
        if m.errors.is_empty() {
            let problems = super::verifier::verify(&m);
            m.errors.extend(problems);
        }
        m
    }));
    match r {
        Ok(mut m) if m.errors.is_empty() => {
            module.functions.extend(std::mem::take(&mut m.functions));
            super::join_arc_facts(module, &mut m);
            module.globals.extend(m.globals);
        }
        r => {
            let reason = match r {
                Ok(m) => m.errors[0]
                    .strip_prefix(crate::UNSUPPORTED_PREFIX)
                    .unwrap_or(&m.errors[0])
                    .to_string(),
                Err(_) => "lowering panic".to_string(),
            };
            let reason = reason
                .rsplit_once(" (")
                .map_or(reason.as_str(), |(a, _)| a)
                .to_string();
            let mut b = FnBuilder::new(ctx, unit, getter.clone(), name_str.clone(), repr);
            let t = b.emit(
                Instruction::Const(Constant::String(format!("{getter} ({reason})"))),
                Type::Ref,
            );
            b.emit(
                Instruction::CallRuntime {
                    name: "dartforge_member_rejected".to_string(),
                    args: vec![(t, Type::Ref)],
                    ret_ty: Type::Void,
                },
                Type::Void,
            );
            b.terminate(Terminator::Unreachable);
            register_rejection_facts(ctx, module, &b.func);
            module.functions.push(b.func);
            module.rejected.push((getter.clone(), reason));
        }
    }
    let mut s = FnBuilder::new(ctx, unit, format!("{getter}$set"), name_str, Type::Void);
    let v = s.add_param("v".to_string(), repr);
    // The value arrives in the representation of the Dart type of the global: scalar if not Ref.
    if ctx.arc_memory && matches!(repr, Type::I64 | Type::F64 | Type::I1 | Type::I8) {
        s.dart_scalar_parameters
            .entry(s.func.symbol.clone())
            .or_default()
            .insert(v);
    }
    s.store_global(vid, Operand::Val(v), Span { start: 0, end: 0 });
    s.terminate(Terminator::Return(None));
    s.finish(module);
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// `{}` with the source SDK: a new source `_Map` (or `_Set`), the
    /// default `LinkedHashMap`/`LinkedHashSet` that the literal builds.
    pub fn source_empty_collection(&mut self, map: bool) -> Operand {
        let name_str = if map { "_Map" } else { "_Set" };
        let span = Span { start: 0, end: 0 };
        let Some(cid) = self.ctx.sdk_class("_compact_hash", name_str) else {
            return self.unsupported(&format!("collection literal without `{name_str}`"), span);
        };
        let empty = self.ctx.interner.lookup("");
        let Some(ctor) = empty.and_then(|v| {
            self.ctx.program.classes[cid.0 as usize]
                .constructors
                .get(&v)
                .copied()
        }) else {
            return self.unsupported(&format!("missing `{name_str}()`"), span);
        };
        self.instantiate_evaluated(ctor, &[], span)
    }

    /// `for (x in source) f(x)` through the `Iterator` protocol (§17.7.3):
    /// `iterator`, `moveNext()` and `current`, through the selectors.
    /// The implicit downcast the CFE puts on the source of a `for-in` whose
    /// static type is `dynamic`: `Iterable<dynamic>` (`Stream<dynamic>` for an
    /// `await for`), so that a value that is not one throws the `TypeError` of
    /// the cast rather than a `NoSuchMethodError` from `iterator`.
    pub fn cast_dynamic_for_in_source(
        &mut self,
        iterable: dartforge_frontend::ast::ExprId,
        source: &Operand,
        stream: bool,
    ) {
        let class = if stream {
            self.ctx.core.stream_class
        } else {
            self.ctx.core.iterable_class
        };
        let Some(class) = class else { return };
        let dynamic =
            (self.ctx.get_type(self.unit_id, iterable)).is_some_and(|t| self.dynamic_type(t));
        if self.is_terminated() || !dynamic {
            return;
        }
        let rti = self.recipe_rti(&super::rti::Recipe {
            text: format!("C{}<D>", self.ctx.id_rti(class)),
            variables: false,
        });
        let v = self.coerce(source.clone(), Type::Ref);
        self.cast_rti_in(v, rti, super::rti::CastContext::Implicit);
    }

    /// The cast of the source of a `dynamic` spread (`...d`, `...?d`):
    /// `Iterable<dynamic>`, or `Map<dynamic, dynamic>` in a map literal; nullable
    /// under `...?`, which only the text of the error shows.
    pub fn cast_dynamic_spread_source(&mut self, source: &Operand, map: bool, null_aware: bool) {
        let class = if map {
            self.ctx.core.map_class
        } else {
            self.ctx.core.iterable_class
        };
        let Some(class) = class else { return };
        if self.is_terminated() {
            return;
        }
        let args = if map { "D,D" } else { "D" };
        let nullable = if null_aware { "?" } else { "" };
        let rti = self.recipe_rti(&super::rti::Recipe {
            text: format!("C{}<{args}>{nullable}", self.ctx.id_rti(class)),
            variables: false,
        });
        self.cast_rti_in(source.clone(), rti, super::rti::CastContext::Implicit);
    }

    pub fn iterate_source(&mut self, source: Operand, f: &mut dyn FnMut(&mut Self, Operand)) {
        let it = self.call_by_selector(source, "g:iterator".to_string(), &[]);
        let head = self.new_block();
        let fn_body = self.new_block();
        let end = self.new_block();
        self.terminate(Terminator::Branch(head));
        self.set_block(head);
        let ok = self.call_by_selector(it.clone(), "c:moveNext".to_string(), &[]);
        let ok = self.coerce(ok, Type::I1);
        self.terminate(Terminator::CondBranch {
            cond: ok,
            then_block: fn_body,
            else_block: end,
        });
        self.set_block(fn_body);
        self.emit_safepoint();
        let x = self.call_by_selector(it, "g:current".to_string(), &[]);
        f(self, x);
        self.terminate(Terminator::Branch(head));
        self.set_block(end);
    }

    /// Binds the current element of a `for-in` to its target (a declared
    /// variable, an existing local or a pattern), in the representation of the target.
    pub fn bind_for_in_target(
        &mut self,
        ast: &dartforge_frontend::ast::Ast,
        target: &dartforge_frontend::ast::ForInTarget,
        x: Operand,
        iterable: dartforge_frontend::ast::ExprId,
        stream: bool,
        span: Span,
    ) {
        use dartforge_frontend::ast::{ExprKind, ForInTarget};
        // An object or a generic function in a variable of a function type.
        let x = self.written_function(iterable, &x, span).unwrap_or(x);
        if self.is_terminated() {
            return;
        }
        // A `dynamic` element in a typed target: the implicit cast of each
        // element (the CFE puts it in the assignment to the loop variable), with the
        // message of the cast, before converting to the representation.
        let dynamic_element = (self.ctx.get_type_raw(self.unit_id, iterable))
            .is_some_and(|t| self.iterates_dynamic(t, stream));
        match target {
            ForInTarget::Declared {
                name,
                ty: annotated,
                ..
            } => {
                if dynamic_element && let Some(tid) = annotated {
                    self.check_type_or_throw(
                        ast.ty(*tid),
                        x.clone(),
                        super::rti::CastContext::Implicit,
                    );
                    if self.is_terminated() {
                        return;
                    }
                }
                let ty = self.local_repr_of(name.span.start);
                let x = self.coerce(x, ty);
                self.declare_variable(name.sym, name.span.start, ty, x);
            }
            ForInTarget::Expression(e) => {
                // The declared type of the variable, which inference recorded.
                if dynamic_element
                    && let Some(&t) = self.ctx.bodies.units[self.unit_id.0 as usize]
                        .write_types
                        .get(e)
                {
                    self.downcast_dynamic(&x, t);
                    if self.is_terminated() {
                        return;
                    }
                }
                if let ExprKind::Identifier(id) = &ast.expr(*e).kind
                    && let Some(local) = self.lookup_local(id.sym)
                {
                    let x = self.coerce(x, local.ty);
                    self.store_local(id.sym, x);
                    return;
                }
                // A field, a static or top-level variable, a setter or an
                // index (`for (field in e)`, `for (o.p in e)`): the assignment.
                let x = self.coerce(x, Type::Ref);
                let Operand::Val(v) = x else {
                    self.unsupported("for-in target", span);
                    return;
                };
                self.lower_assignment(
                    ast,
                    dartforge_frontend::ast::AssignOp::Assign,
                    *e,
                    super::assignment::Rhs::Value(v),
                    span,
                );
            }
            ForInTarget::Pattern { pattern, .. } => {
                self.match_irrefutable(
                    ast,
                    *pattern,
                    x,
                    super::patterns::Linkage::Declare,
                    iterable,
                );
            }
        }
    }

    /// `for (target in iterable) body` with the source SDK: the `Iterator`
    /// protocol, with `break`/`continue` (and the labels) like the usual
    /// `for-in`.
    pub fn lower_source_for_in(
        &mut self,
        ast: &dartforge_frontend::ast::Ast,
        target: &dartforge_frontend::ast::ForInTarget,
        iterable: dartforge_frontend::ast::ExprId,
        body: dartforge_frontend::ast::StmtId,
        span: Span,
    ) {
        let source = self.lower_expr(ast, iterable);
        self.cast_dynamic_for_in_source(iterable, &source, false);
        self.level += 1;
        // The labels of this loop (both paths below use them; a loop
        // nested in the body cannot see them as its own).
        let labels = std::mem::take(&mut self.pending_labels);
        // `List<E>`: the runtime list walked by index, with the
        // length check of `ListIterator`; another class that
        // implements `List` goes through its `Iterator` (below).
        let mut direct_end = None;
        if let Some(super::typed_items::Indexable::Core { write_op }) =
            self.indexable(self.ctx.get_type(self.unit_id, iterable))
        {
            let source = self.coerce(source.clone(), Type::Ref);
            if let Some(end) = self.list_for_in(
                ast,
                target,
                iterable,
                body,
                span,
                source,
                write_op.unwrap_or(Type::Ref),
                &labels,
            ) {
                direct_end = Some(end);
            }
        }
        let it = self.call_by_selector(source, "g:iterator".to_string(), &[]);
        let head = self.new_block();
        let fn_body = self.new_block();
        let end = self.new_block();
        for &r in &labels {
            self.labeled_break_targets.insert(r, end);
            self.labeled_continue_targets.insert(r, head);
        }
        self.terminate(Terminator::Branch(head));
        self.set_block(head);
        let ok = self.call_by_selector(it.clone(), "c:moveNext".to_string(), &[]);
        let ok = self.coerce(ok, Type::I1);
        self.terminate(Terminator::CondBranch {
            cond: ok,
            then_block: fn_body,
            else_block: end,
        });
        self.set_block(fn_body);
        self.emit_safepoint();
        self.break_targets.push(end);
        self.continue_targets.push(head);
        self.open_scope();
        let x = self.call_by_selector(it, "g:current".to_string(), &[]);
        self.bind_for_in_target(ast, target, x, iterable, false, span);
        self.lower_body(ast, body);
        self.close_scope();
        self.terminate(Terminator::Branch(head));
        self.break_targets.pop();
        self.continue_targets.pop();
        for &r in &labels {
            self.labeled_break_targets.remove(&r);
            self.labeled_continue_targets.remove(&r);
        }
        self.set_block(end);
        // The exit of the loop through the `Iterator` meets that of the direct loop.
        if let Some(after) = direct_end {
            self.terminate(Terminator::Branch(after));
            self.set_block(after);
        }
        self.level -= 1;
    }

    /// The `for-in` over a runtime list by index. Leaves the current
    /// block on the path of the `Iterator` (a list of another class) and returns the
    /// block after the loop, where both paths arrive.
    ///
    /// It is what `ListIterator` (and `_FixedSizeArrayIterator`, which never sees
    /// the length change) does: on each round trip, a length different from the
    /// initial one throws `ConcurrentModificationError(list)`; an index at the end
    /// terminates; otherwise the element `list[i]`.
    #[allow(clippy::too_many_arguments)]
    fn list_for_in(
        &mut self,
        ast: &dartforge_frontend::ast::Ast,
        target: &dartforge_frontend::ast::ForInTarget,
        iterable: dartforge_frontend::ast::ExprId,
        body: dartforge_frontend::ast::StmtId,
        span: Span,
        list: Operand,
        repr: Type,
        labels: &[dartforge_intern::SymbolId],
    ) -> Option<BlockId> {
        let class = self.ctx.sdk_class("core", "ConcurrentModificationError")?;
        let empty = self.ctx.interner.lookup("")?;
        let ctor = *self.ctx.program.classes[class.0 as usize]
            .constructors
            .get(&empty)?;
        // A core list by class (`@df.class`, fixed cids 8–10,
        // docs/NATIVO-ESPACO-UNIFICADO.md §2.4): `_List`, `_ImmutableList` or
        // `_GrowableList`; the length inline (`@df.list_len`).
        let cid = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_value_class".to_string(),
                args: vec![(list.clone(), Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let since = self.emit(
            Instruction::Sub(
                cid,
                Operand::Constant(Constant::Int(i64::from(
                    dartforge_runtime::layout::cid::LIST,
                ))),
            ),
            Type::I64,
        );
        let is_list = self.emit(
            Instruction::ICmp(ICmpOp::Ult, since, Operand::Constant(Constant::Int(3))),
            Type::I1,
        );
        let direct = self.new_block();
        let iterator = self.new_block();
        let after = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: is_list,
            then_block: direct,
            else_block: iterator,
        });

        self.set_block(direct);
        let n0 = self.list_len_inline(list.clone());
        let index = self.emit(Instruction::Alloca(Type::I64), Type::Ptr);
        self.emit(
            Instruction::Store {
                ptr: index.clone(),
                val: Operand::Constant(Constant::Int(0)),
            },
            Type::Void,
        );
        let head = self.new_block();
        let changed = self.new_block();
        let checks = self.new_block();
        let fn_body = self.new_block();
        self.terminate(Terminator::Branch(head));

        self.set_block(head);
        // Inside the loop, the length read from the block on each round trip
        // (`@df.list_len`, the same offset in the three classes).
        let n = self.list_len_inline(list.clone());
        let equal = self.emit(Instruction::ICmp(ICmpOp::Eq, n.clone(), n0), Type::I1);
        self.terminate(Terminator::CondBranch {
            cond: equal,
            then_block: checks,
            else_block: changed,
        });

        self.set_block(changed);
        let error = self.instantiate_evaluated(ctor, &[(None, list.clone())], span);
        if !self.is_terminated() {
            self.emit_throw_op(error);
        }
        if !self.is_terminated() {
            self.terminate(Terminator::Unreachable);
        }

        self.set_block(checks);
        let i = self.emit(
            Instruction::Load {
                ptr: index.clone(),
                ty: Type::I64,
            },
            Type::I64,
        );
        let inside = self.emit(Instruction::ICmp(ICmpOp::Slt, i.clone(), n), Type::I1);
        self.terminate(Terminator::CondBranch {
            cond: inside,
            then_block: fn_body,
            else_block: after,
        });

        self.set_block(fn_body);
        self.emit_safepoint();
        let x = self.read_list_element(&list, &i, repr);
        let next = self.emit(
            Instruction::Add(i, Operand::Constant(Constant::Int(1))),
            Type::I64,
        );
        self.emit(
            Instruction::Store {
                ptr: index,
                val: next,
            },
            Type::Void,
        );
        for &r in labels {
            self.labeled_break_targets.insert(r, after);
            self.labeled_continue_targets.insert(r, head);
        }
        self.break_targets.push(after);
        self.continue_targets.push(head);
        self.open_scope();
        self.bind_for_in_target(ast, target, x, iterable, false, span);
        self.lower_body(ast, body);
        self.close_scope();
        if !self.is_terminated() {
            self.terminate(Terminator::Branch(head));
        }
        self.break_targets.pop();
        self.continue_targets.pop();
        for r in labels {
            self.labeled_break_targets.remove(r);
            self.labeled_continue_targets.remove(r);
        }
        self.set_block(iterator);
        Some(after)
    }
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// `v is <name>` for a class of `dart:core` (`List`, `Map`,
    /// `Record`), through the class graph of the source SDK; null is not.
    pub fn is_core_instance(&mut self, v: Operand, name_str: &str) -> Operand {
        let zero = Operand::Constant(Constant::Int(0));
        let Some((c, id)) = self
            .ctx
            .sdk_class("core", name_str)
            .and_then(|c| Some((c, self.ctx.class_id_of(c)?)))
        else {
            return Operand::Constant(Constant::Bool(false));
        };
        let cls = self.emit(
            Instruction::CallRuntime {
                name: "dartforge_value_class".to_string(),
                args: vec![(v.clone(), Type::Ref)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let sub = self.subclass_test(cls, c, id);
        let non_null = self.emit(Instruction::ICmp(ICmpOp::Ne, v, zero.clone()), Type::I1);
        let r = self.emit(Instruction::And(sub, non_null), Type::I64);
        self.emit(Instruction::ICmp(ICmpOp::Ne, r, zero), Type::I1)
    }

    /// Continues if `cond`, otherwise branches to `failure`.
    fn require_source(&mut self, cond: Operand, failure: BlockId) {
        let cond = self.to_bool(cond);
        let ok = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond,
            then_block: ok,
            else_block: failure,
        });
        self.set_block(ok);
    }

    /// List pattern with the source SDK (§19.4.6 "List pattern"): the value is
    /// a `List`, and `length`, `[]` and `sublist` go through the selector.
    /// Nothing is read that does not decide the match: not the length of
    /// `[...]`, not an element that a wildcard matches.
    pub(super) fn match_source_list(
        &mut self,
        ast: &dartforge_frontend::ast::Ast,
        elements: &[dartforge_frontend::ast::ListPatternElement],
        value: Matched,
        failure: BlockId,
        linkage: super::patterns::Linkage,
        linked: &mut std::collections::HashSet<dartforge_intern::SymbolId>,
    ) {
        use dartforge_frontend::ast::ListPatternElement;
        let Matched { value, origin, key } = value;
        let int = |n: usize| Operand::Constant(Constant::Int(n as i64));
        let v = self.coerce(value, Type::Ref);
        let e = self.is_core_instance(v.clone(), "List");
        self.require_source(e, failure);
        let rest = elements
            .iter()
            .position(|e| matches!(e, ListPatternElement::Rest(_)));
        let n_fixed = elements.len() - usize::from(rest.is_some());
        let mut len = int(0);
        if rest.is_none() || n_fixed > 0 {
            let key = self.match_path(key, Some(".length".to_string()));
            len = self.read_once(key, |b| {
                let len = b.call_by_selector(v.clone(), "g:length".to_string(), &[]);
                b.coerce(len, Type::I64)
            });
            len = self.coerce(len, Type::I64);
            // `[]` is `length <= 0`, as in the CFE: a class may say that its length
            // is negative.
            let op = match rest {
                Some(_) => ICmpOp::Sge,
                None if n_fixed == 0 => ICmpOp::Sle,
                None => ICmpOp::Eq,
            };
            let ok = self.emit(Instruction::ICmp(op, len.clone(), int(n_fixed)), Type::I1);
            self.require_source(ok, failure);
        }
        for (i, el) in elements.iter().enumerate() {
            let (ListPatternElement::Pattern(sp) | ListPatternElement::Rest(Some(sp))) = el else {
                continue;
            };
            if !Self::pattern_reads(ast, *sp) {
                continue;
            }
            // How many elements come after this one, from the end of the list.
            let after = elements.len() - i - 1;
            let (step, method) = match (el, rest) {
                (ListPatternElement::Rest(_), _) => (format!("[{i}..{after}]"), "c:sublist"),
                (_, Some(r)) if i > r => (format!("[-{}]", after + 1), "c:[]"),
                _ => (format!("[{i}]"), "c:[]"),
            };
            let key = self.match_path(key, Some(step));
            let x = self.read_once(key, |b| {
                let mut from_end =
                    |n: usize| b.emit(Instruction::Sub(len.clone(), int(n)), Type::I64);
                let args = match (el, rest) {
                    (ListPatternElement::Rest(_), _) if after > 0 => {
                        vec![(None, int(i)), (None, from_end(after))]
                    }
                    (ListPatternElement::Pattern(_), Some(r)) if i > r => {
                        vec![(None, from_end(after + 1))]
                    }
                    _ => vec![(None, int(i))],
                };
                b.call_by_selector(v.clone(), method.to_string(), &args)
            });
            let x = Matched {
                value: x,
                origin,
                key,
            };
            self.match_pattern(ast, *sp, x, failure, linkage, linked);
        }
    }

    /// Map pattern with the source SDK (§19.4.7 "Map pattern"): the value is
    /// a `Map`, and the value of each key (`[]`) is not null or, where it may be
    /// (`nullable`), the key exists (`containsKey`); then it matches.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn match_source_map(
        &mut self,
        ast: &dartforge_frontend::ast::Ast,
        entries: &[dartforge_frontend::ast::MapPatternEntry],
        nullable: bool,
        value: Matched,
        failure: BlockId,
        linkage: super::patterns::Linkage,
        linked: &mut std::collections::HashSet<dartforge_intern::SymbolId>,
    ) {
        let Matched { value, origin, key } = value;
        let v = self.coerce(value, Type::Ref);
        let e = self.is_core_instance(v.clone(), "Map");
        self.require_source(e, failure);
        for en in entries {
            let k = self.lower_in_const_context(ast, en.key);
            let constant = self.value_key(ast, en.key);
            let read = self.match_path(key, constant.as_ref().map(|k| format!("[{k}]")));
            let x = self.read_once(read, |b| {
                b.call_by_selector(v.clone(), "c:[]".to_string(), &[(None, k.clone())])
            });
            let x = self.coerce(x, Type::Ref);
            let found = self.emit(
                Instruction::ICmp(ICmpOp::Ne, x.clone(), Operand::Constant(Constant::Int(0))),
                Type::I1,
            );
            if nullable {
                let absent = self.new_block();
                let present = self.new_block();
                self.terminate(Terminator::CondBranch {
                    cond: found,
                    then_block: present,
                    else_block: absent,
                });
                self.set_block(absent);
                let contains = self.match_path(key, constant.map(|k| format!("has {k}")));
                let has = self.read_once(contains, |b| {
                    b.call_by_selector(v.clone(), "c:containsKey".to_string(), &[(None, k)])
                });
                let has = self.coerce(has, Type::I1);
                self.require_source(has, failure);
                self.terminate(Terminator::Branch(present));
                self.set_block(present);
            } else {
                self.require_source(found, failure);
            }
            let x = Matched {
                value: x,
                origin,
                key: read,
            };
            self.match_pattern(ast, en.value, x, failure, linkage, linked);
        }
    }
}
/// The record shapes with a named field that this module defines (`records.rs`,
/// [`Context::defined_shapes`]) with the source SDK: each one gets the method table — `toString` and `==`
/// (the generated ones), and the members of `Object` — with the adapters.
pub fn record_shape_tables(ctx: &Context, module: &mut Module) {
    let Some(u) = ctx.shape_unit() else {
        return;
    };
    let object = ctx
        .core
        .object_class
        .map(|c| method_table(ctx, c))
        .unwrap_or_default();
    for k in ctx.defined_shapes() {
        let id = crate::context::SHAPE_BASE_ID + k as u32;
        let base = format!("df.$record.{k}");
        let text = format!("{base}.toString");
        let call = |b: &mut FnBuilder<'_, '_>, this: Operand| {
            b.emit_call_with_check(
                Instruction::CallStatic {
                    symbol: text.clone(),
                    args: vec![this],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            )
        };
        let entries = text_entries(ctx, module, u, &text, &call, &|b, this| {
            b.text_tearoff(this, &text, &call)
        });
        // ==$c
        let mut b = FnBuilder::new(
            ctx,
            u,
            format!("{base}.$3d$3d$c"),
            "==".to_string(),
            Type::Ref,
        );
        let recv = Operand::Val(b.add_param("this".to_string(), Type::Ref));
        let args = Operand::Val(b.add_param_vector(DartEntryVector::Arguments));
        b.add_param_vector(DartEntryVector::Descriptor);
        b.declare_arc_uniform_return();
        let other = b.emit(
            Instruction::LoadIndexed {
                base: args,
                index: Operand::Constant(Constant::Int(0)),
            },
            Type::Ref,
        );
        let r = b.emit_call_with_check(
            Instruction::CallStatic {
                symbol: super::records::equal_symbol(ctx).to_string(),
                args: vec![recv, other],
                ret_ty: Type::I1,
            },
            Type::I1,
        );
        let r = b.coerce(r, Type::Ref);
        b.terminate(Terminator::Return(Some(r)));
        b.finish(module);
        // hashCode$g: the hash follows the structural equality of the record.
        let mut b = FnBuilder::new(
            ctx,
            u,
            format!("{base}.hashCode$g"),
            "hashCode".to_string(),
            Type::Ref,
        );
        let recv = Operand::Val(b.add_param("this".to_string(), Type::Ref));
        b.add_param_vector(DartEntryVector::Arguments);
        b.add_param_vector(DartEntryVector::Descriptor);
        b.declare_arc_uniform_return();
        let r = b.emit_call_with_check(
            Instruction::CallStatic {
                symbol: format!("{base}.hashCode"),
                args: vec![recv],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        let r = b.coerce(r, Type::Ref);
        b.terminate(Terminator::Return(Some(r)));
        b.finish(module);
        let mut table: Vec<(String, String)> = vec![
            ("c:==".to_string(), format!("{base}.$3d$3d$c")),
            // The typed entries (a receiver of static type `Record` or a
            // record type) have the same convention and check nothing here.
            ("tc:toString".to_string(), format!("{base}.toString$c")),
            ("tc:==".to_string(), format!("{base}.$3d$3d$c")),
            ("g:hashCode".to_string(), format!("{base}.hashCode$g")),
        ];
        table.extend(entries);
        // The program reads a field by the shapes that have it (`records.rs`).
        // The compiled SDK knows none of the shapes of the program: an untyped
        // access in it (`object.toJson()` in `jsonEncode`) asks the table.
        let (positional, names) = &ctx.record_shapes[k];
        for (i, name) in names.iter().enumerate() {
            let field = format!("{base}.{}", crate::context::escape_str(name));
            for a in [Adapter::Read, Adapter::Call] {
                let symbol = format!("{field}{}", a.suffix());
                let mut b = FnBuilder::new(ctx, u, symbol.clone(), name.clone(), Type::Ref);
                b.in_adapter = true;
                let recv = Operand::Val(b.add_param("this".to_string(), Type::Ref));
                let args = Operand::Val(b.add_param_vector(DartEntryVector::Arguments));
                let desc = Operand::Val(b.add_param_vector(DartEntryVector::Descriptor));
                b.declare_arc_uniform_return();
                let mut r = b.shape_field(recv, positional + i);
                if a == Adapter::Call {
                    r = b.emit_call_with_check(
                        Instruction::CallClosureForward {
                            arc_owned: false,
                            closure: r,
                            args,
                            desc,
                        },
                        Type::Ref,
                    );
                }
                b.terminate(Terminator::Return(Some(r)));
                b.finish(module);
                let access = if a == Adapter::Call { "c" } else { "g" };
                table.push((format!("{access}:{name}"), symbol));
            }
        }
        for (s, f) in &object {
            if !table.iter().any(|(x, _)| x == s) {
                table.push((s.clone(), f.clone()));
            }
        }
        module
            .method_tables
            .push((id, shape_table_symbol(k), table));
    }
}

#[cfg(test)]
mod arc_tests {
    use super::*;
    use dartforge_intern::Interner;
    use dartforge_types::table::{CoreTypes, TypeTable};

    #[test]
    fn unreachable_and_literal_returns_keep_strict_dart_ownership_conventions() {
        use crate::optimize::arc::{
            ScopePlan, TokenPlan, TokenReturn, produce_and_verify_dart_tokens,
        };
        for (return_type, expected) in [
            (Type::Ref, TokenReturn::Owned),
            (Type::I64, TokenReturn::Trivial),
            (Type::Void, TokenReturn::Trivial),
        ] {
            for unreachable in [false, true] {
                let value = match return_type {
                    Type::Ref => Some(Operand::Constant(Constant::Null)),
                    Type::I64 => Some(Operand::Constant(Constant::Int(7))),
                    _ => None,
                };
                let function = Function {
                    symbol: "getter".into(),
                    name: "getter".into(),
                    debug_info: None,
                    params: vec![],
                    return_ty: return_type,
                    blocks: vec![BasicBlock {
                        id: BlockId(0),
                        instructions: vec![],
                        terminator: if unreachable {
                            Terminator::Unreachable
                        } else {
                            Terminator::Return(value)
                        },
                    }],
                };
                for convention in [
                    TokenReturn::Owned,
                    TokenReturn::Trivial,
                    TokenReturn::Borrowed,
                ] {
                    let mut classes = std::collections::HashMap::new();
                    let mut plan = TokenPlan {
                        ret: convention,
                        ..Default::default()
                    };
                    let before = plan.clone();
                    let result = produce_and_verify_dart_tokens(
                        &function,
                        &mut classes,
                        &mut plan,
                        &FunctionTables::default(),
                        &ScopePlan::default(),
                    );
                    if convention == expected {
                        result.unwrap();
                    } else {
                        assert!(result.unwrap_err().contains("Dart convention"));
                        assert_eq!(plan, before, "An invalid ABI cannot publish metadata");
                        assert!(classes.is_empty());
                    }
                }
            }
        }
    }

    #[test]
    fn ordinary_static_getters_preserve_managed_and_scalar_return_abis() {
        std::thread::Builder::new().stack_size(64 << 20).spawn(|| {
            let entry = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/arc_global_getters.dart");
            let sdk = crate::sdk_module::load_native_sdk(crate::sdk_tests()).unwrap();
            let mut interner = Interner::new();
            let (program, diagnostics) = dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut interner);
            assert!(diagnostics.is_empty(), "{diagnostics:?}");
            let mut table = TypeTable::new();
            let core = CoreTypes::init(&mut table, &program, &interner);
            let (mut outline, diagnostics) = dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
            let (bodies, body_diagnostics) = dartforge_types::infer_program_bodies(
                &program, &interner, &mut table, &core, &mut outline);
            for diagnostic in diagnostics.iter().chain(&body_diagnostics) {
                assert!(!dartforge_types::codes::is_compile_error(&diagnostic.message), "{diagnostic:?}");
            }
            let erasure = crate::erasure::compute(&program, &outline, &mut table);
            let mut context = Context::new(&program, &interner, &table, &core, &outline, &bodies).with_source_sdk();
            context.te = erasure;
            context.world = crate::native_world::compute(&program, &interner, &table, &outline, &bodies);
            for arc in [false, true] {
                context.arc_memory = arc;
                let module = crate::lower::lower_program(&context);
                assert!(module.errors.is_empty(), "{:?}", module.errors);
                for (name, expected_type, pruned) in [
                    ("unusedLibrary", Type::Ref, true), ("unusedObject", Type::Ref, true),
                    ("unusedScalar", Type::I64, true), ("liveLibrary", Type::Ref, false),
                    ("liveObject", Type::Ref, false),
                ] {
                    let variable = program.variables.iter().position(|v| interner.resolve(v.name) == name).unwrap();
                    let variable = VariableId(variable as u32);
                    assert_eq!(context.pruned_global(variable), pruned, "{name}");
                    let symbol = super::super::global_symbol(&context, variable);
                    let getter = module.functions.iter().find(|f| f.symbol == symbol).unwrap();
                    assert_eq!(getter.return_ty, expected_type, "{name}");
                    assert_eq!(module.dart_ref_returns.contains(&symbol), arc && expected_type == Type::Ref,
                        "Dart getter must declare its own nominal return ABI: {name}");
                    if pruned {
                        assert!(!getter.blocks.iter().flat_map(|b| &b.instructions).any(|(_, instruction, _)|
                            matches!(instruction, Instruction::CallRuntime { name, .. } if name.starts_with("dartforge_native_Ffi_dl_"))),
                            "The rejection stub must not retain or execute an OS handle factory");
                    }
                }
            }
        }).unwrap().join().unwrap();
    }

    #[test]
    fn separately_lowered_function_keeps_arc_facts() {
        std::thread::Builder::new().stack_size(64 << 20).spawn(|| {
            let dir = tempfile::tempdir().unwrap();
            let entry = dir.path().join("main.dart");
            std::fs::write(&entry, "class C { final String s; C(this.s); }\nString de(C c, int n) => n > 0 ? c.s : 'x';\nvoid main() { print(de(C('a'), 1)); }\n").unwrap();
            let sdk = crate::sdk_module::load_native_sdk(crate::sdk_tests()).unwrap();
            let mut interner = Interner::new();
            let (program, diags) = dartforge_elements::load::load_lenient(&entry, &sdk, None, &mut interner);
            assert!(diags.is_empty(), "{diags:?}");
            let mut table = TypeTable::new();
            let core = CoreTypes::init(&mut table, &program, &interner);
            let (mut outline, diags) = dartforge_types::resolve_outline(&program, &interner, &mut table, &core);
            let (bodies, body_diags) = dartforge_types::infer_program_bodies(&program, &interner, &mut table, &core, &mut outline);
            for d in diags.iter().chain(&body_diags) {
                assert!(!dartforge_types::codes::is_compile_error(&d.message), "{d:?}");
            }
            let te = crate::erasure::compute(&program, &outline, &mut table);
            let mut ctx = Context::new(&program, &interner, &table, &core, &outline, &bodies);
            ctx.te = te;
            let fid = program.functions.iter().position(|f| interner.resolve(f.name) == "de").unwrap();
            for arc in [false, true] {
                ctx.arc_memory = arc;
                let mut m = Module::new();
                lower_function_or_reject(&ctx, &mut m, fid);
                assert!(m.rejected.is_empty(), "{:?}", m.rejected);
                let symbol = super::super::symbol_of(&ctx, fid);
                assert_eq!(m.dart_ref_returns.contains(&symbol), arc);
                assert_eq!(m.dart_scalar_parameters.get(&symbol).is_some_and(|s| s.len() == 1), arc);
            }
        }).unwrap().join().unwrap();
    }
}

#[cfg(test)]
mod helper_tests {
    /// Every `_dartforge*` name the runtime sources mention (the lookups of
    /// `helper`, `isolate_helper`, `io_helper`, the error builders and the
    /// helpers the runtime swaps itself) is in [`super::RUNTIME_HELPERS`], and
    /// nothing else is: a helper the runtime looks up but the SDK does not
    /// register would be missing at run time.
    #[test]
    fn runtime_helpers_match_the_runtime_lookups() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../runtime/src");
        let mut found = std::collections::BTreeSet::new();
        let mut pending = vec![dir];
        while let Some(d) = pending.pop() {
            for entry in std::fs::read_dir(&d).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                let ours = text.match_indices("\"_dartforge");
                for (i, _) in ours.chain(text.match_indices("\"_rehashObjects")) {
                    let name: String = text[i + 1..]
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    found.insert(name);
                }
            }
        }
        let listed: std::collections::BTreeSet<String> = super::RUNTIME_HELPERS
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(found, listed);
    }
}

#[cfg(test)]
mod accessor_tests;
