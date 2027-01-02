//! Assignment to an identifier, a property and an index.
//!
//! Before, only the identifier wrote; `a.b = v` and `a[i] = v` evaluated the value
//! and discarded it — the next read saw the zeroed field (H4 of the plan,
//! `docs/NATIVO-PLANO.md` §6).

use super::fn_builder::FnBuilder;
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{Element, FunctionKind};
use dartforge_frontend::ast::{self, ExprId};
use dartforge_types::resolved::ExtensionSite;
use dartforge_types::resolved::{MemberRef, Resolved};

/// The right-hand side of an assignment: an expression, the `1` of
/// `++`/`--`, or a value already computed (the element of `for (x in e)`).
#[derive(Clone, Copy)]
pub enum Rhs {
    Expr(ExprId),
    One,
    Value(ValueId),
}

/// When the index of `a[i] op= v` is converted to what `[]=` takes: it is an
/// argument of that call (`writeIndex` of `visitCompoundIndexSet`, in the CFE).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IndexWrite {
    /// Nobody reads the value of the assignment, and the value written, an argument
    /// too, reads `[]`.
    BeforeRead,
    /// `a[i]++`, whose value is the one read, kept before the call; and `a[i] ??= v`
    /// that nobody reads, where `[]=` is called only after the test.
    BeforeValue,
    /// The value written is that of the assignment, computed before the call. Also of
    /// `a[i] = v`, whose index is converted once.
    AfterValue,
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    fn lower_rhs(&mut self, ast: &ast::Ast, rhs: Rhs, as_type: Type) -> Operand {
        match rhs {
            Rhs::Expr(e) => self.lower_expr(ast, e),
            Rhs::One if as_type == Type::F64 || self.double_increment() => {
                Operand::Constant(Constant::Double(1.0))
            }
            Rhs::One => Operand::Constant(Constant::Int(1)),
            Rhs::Value(v) => Operand::Val(v),
        }
    }

    /// The `1` of the `++`/`--` in progress is a `double`: the operator is not
    /// `double`'s, but one with a `double` parameter.
    fn double_increment(&self) -> bool {
        self.active_compound.is_some_and(|e| {
            self.ctx
                .bodies
                .units
                .get(self.unit_id.0 as usize)
                .is_some_and(|u| u.double_increments.contains(&e))
        })
    }

    /// `cur == null`; a scalar (a non-nullable `int`, `double` or `bool`) is
    /// never null, whatever its bits.
    pub(super) fn is_null_value(&mut self, cur: &Operand) -> Operand {
        if self.operand_type(cur) != Type::Ref {
            return self.emit(Instruction::Const(Constant::Bool(false)), Type::I1);
        }
        self.emit(
            Instruction::ICmp(ICmpOp::Eq, cur.clone(), Operand::Constant(Constant::Int(0))),
            Type::I1,
        )
    }

    /// The target of the compound assignment, `++` or `--` in progress.
    pub(super) fn compound_target(&self, ast: &ast::Ast) -> Option<ExprId> {
        match &ast.expr(self.active_compound?).kind {
            ast::ExprKind::Assign { target, .. } => Some(*target),
            ast::ExprKind::Unary { operand, .. } => Some(*operand),
            _ => None,
        }
    }

    /// The value to write: `v`, `cur op v`, or `cur ?? v` (`??=`). The current
    /// value stays in `old_value` for the postfix `x++`.
    fn combine(
        &mut self,
        ast: &ast::Ast,
        op: ast::AssignOp,
        cur: Option<Operand>,
        value: Rhs,
    ) -> Operand {
        if let Some(cur) = &cur {
            self.check_compound_read(ast, cur);
        }
        self.old_value = cur.clone();
        if op != ast::AssignOp::Compound(ast::BinaryOp::IfNull)
            && let Some((index, i)) = self.index_before_value.take()
        {
            self.convert_written_index(index, &i);
        }
        match (op, cur) {
            (ast::AssignOp::Compound(ast::BinaryOp::IfNull), Some(cur))
                if std::mem::take(&mut self.defer_if_null) =>
            {
                // `a ??= e` is `a == null ? a = e : a`: the caller writes in
                // the branch where `a` was null, and `lower_assignment` joins.
                let is_null = self.is_null_value(&cur);
                let b_new = self.new_block();
                let b_end = self.new_block();
                let origin = self.current_block;
                self.terminate(Terminator::CondBranch {
                    cond: is_null,
                    then_block: b_new,
                    else_block: b_end,
                });
                self.set_block(b_new);
                let ty = self.operand_type(&cur);
                self.if_null_joins.push((origin, cur, b_end, ty));
                if let Some((index, i)) = self.index_before_value.take() {
                    self.convert_written_index(index, &i);
                }
                let v = self.lower_rhs(ast, value, ty);
                self.downcast_written(op, value, &v);
                self.coerce(v, ty)
            }
            (ast::AssignOp::Compound(ast::BinaryOp::IfNull), Some(cur)) => {
                let is_null = self.is_null_value(&cur);
                let b_new = self.new_block();
                let b_end = self.new_block();
                let origin = self.current_block;
                self.terminate(Terminator::CondBranch {
                    cond: is_null,
                    then_block: b_new,
                    else_block: b_end,
                });
                self.set_block(b_new);
                let ty = self.operand_type(&cur);
                let v = self.lower_rhs(ast, value, ty);
                self.downcast_written(op, value, &v);
                let v = self.coerce(v, ty);
                let new_end = self.current_block;
                self.terminate(Terminator::Branch(b_end));
                self.set_block(b_end);
                self.emit(
                    Instruction::Phi {
                        incoming: vec![(origin, cur), (new_end, v)],
                        ty,
                    },
                    ty,
                )
            }
            (ast::AssignOp::Compound(_), Some(cur))
                if let Some(fid) = self
                    .active_compound
                    .and_then(|e| self.extension_operator(e)) =>
            {
                // An extension operator (`a.field += b` with `+` of an
                // extension on the read type).
                let rhs = self.lower_rhs(ast, value, Type::Ref);
                self.cast_operand(value, &rhs);
                let cur = self.coerce(cur, Type::Ref);
                // The type arguments of a generic extension: those inference
                // solved, or matched with the type read from the target.
                let read = self.compound_target(ast);
                let unit = &self.ctx.bodies.units[self.unit_id.0 as usize];
                let receiver = self
                    .active_compound
                    .and_then(|e| unit.compound_receivers.get(&e).copied())
                    .or_else(|| read.and_then(|t| self.ctx.get_type_raw(self.unit_id, t)));
                self.extension_access = self.active_compound.map(ExtensionSite::Expression);
                let v = self.call_extension(
                    cur,
                    fid,
                    &[(None, rhs)],
                    receiver,
                    None,
                    Span { start: 0, end: 0 },
                );
                self.extension_access = None;
                self.written_result(op, value, v)
            }
            (ast::AssignOp::Compound(b), Some(cur)) => {
                let ty = self.operand_type(&cur);
                let (numbers, int) = match value {
                    Rhs::Expr(e) => {
                        let t = self.ctx.get_type(self.unit_id, e);
                        let int = t.is_some_and(|t| self.ctx.is_int(self.bound_of(t)));
                        (self.numbers_of(t), int)
                    }
                    Rhs::One | Rhs::Value(_) => (super::operators::Numbers::ANY, true),
                };
                let rhs = self.lower_rhs(ast, value, ty);
                self.cast_operand(value, &rhs);
                let v = self.lower_binary_op_helper(b, cur, rhs, numbers, int);
                self.check_compound_operator(&v);
                self.written_result(op, value, v)
            }
            _ => {
                let v = self.lower_rhs(ast, value, Type::Ref);
                self.downcast_written(op, value, &v);
                v
            }
        }
    }

    /// `v`, the result of the operator of the assignment in progress, as the
    /// target takes it: converted to a function, or cast when it is `dynamic`.
    fn written_result(&mut self, op: ast::AssignOp, value: Rhs, v: Operand) -> Operand {
        let span = Span { start: 0, end: 0 };
        if let Some(e) = self.active_compound
            && let Some(function) = self.written_function(e, &v, span)
        {
            return function;
        }
        self.downcast_written(op, value, &v);
        v
    }

    /// The operand of `x op= e` against the parameter of the operator.
    fn cast_operand(&mut self, value: Rhs, v: &Operand) {
        if let Rhs::Expr(e) = value {
            self.implicit_argument_cast(e, v);
        }
    }

    /// Assignment to an explicit top-level getter/setter pair. `f` is the resolved
    /// element (getter or setter); the setter comes from the scope of the library
    /// that declares it, and the current (compound) read from the getter.
    #[allow(clippy::too_many_arguments)]
    fn assign_top_level_accessor(
        &mut self,
        f: dartforge_elements::model::FunctionElementId,
        sym: dartforge_intern::SymbolId,
        ast: &ast::Ast,
        op: ast::AssignOp,
        value: Rhs,
        span: Span,
        scope: Option<dartforge_elements::model::Binding>,
    ) -> Operand {
        let func = &self.ctx.program.functions[f.0 as usize];
        // The other side of the name in the scope of the assignment (`scope`:
        // the unit's, or the import prefix's): the getter and the setter may
        // come from different imports.
        let binding = scope.or_else(|| self.ctx.program.lookup(func.library, sym));
        let setter = if func.kind == FunctionKind::Setter {
            Some(f)
        } else {
            binding.and_then(|b| b.setter).and_then(|el| match el {
                Element::Function(s) => Some(s),
                _ => None,
            })
        };
        let getter = if func.kind == FunctionKind::Setter {
            binding.and_then(|b| b.getter)
        } else {
            Some(Element::Function(f))
        };
        let Some(setter) = setter.filter(|s| super::user_function(self.ctx, s.0 as usize)) else {
            let n = self.ctx.symbol_name(sym).to_string();
            return self.unsupported(&format!("assignment to `{n}` without a setter"), span);
        };
        let cur = match (matches!(op, ast::AssignOp::Compound(_)), getter) {
            // A `final` variable of another library.
            (true, Some(Element::Variable(v))) => Some(self.read_global(v, span)),
            (true, Some(Element::Function(g))) => {
                Some(match self.ctx.program.functions[g.0 as usize].variable {
                    Some(v) => self.read_global(v, span),
                    None => self.call_direct(g.0 as usize, None, Vec::new()),
                })
            }
            (true, _) => {
                let n = self.ctx.symbol_name(sym).to_string();
                return self.unsupported(&format!("read of `{n}` without a getter"), span);
            }
            _ => None,
        };
        let v = self.combine(ast, op, cur, value);
        let args = self.match_args(setter.0 as usize, &[(None, v.clone())]);
        self.call_direct(setter.0 as usize, None, args);
        v
    }

    /// `x op= v` with `x` a static member of an extension (`member`, the
    /// field's accessor, the setter or the getter): the static field, or the
    /// extension's static setter `x=` and, in the compound case, getter `x`.
    fn assign_extension_static(
        &mut self,
        member: dartforge_elements::model::FunctionElementId,
        sym: dartforge_intern::SymbolId,
        ast: &ast::Ast,
        op: ast::AssignOp,
        value: Rhs,
        span: Span,
    ) -> Operand {
        let composite = matches!(op, ast::AssignOp::Compound(_));
        let ctx = self.ctx;
        let f = &ctx.program.functions[member.0 as usize];
        if let Some(vid) = f.variable {
            let cur = composite.then(|| self.read_global(vid, span));
            let v = self.combine(ast, op, cur, value);
            return self.store_global(vid, v, span);
        }
        let name = self.ctx.symbol_name(sym).to_string();
        let Some(ext) = f.extension else {
            return self.unsupported(&format!("assignment to `{name}`"), span);
        };
        let statics = &ctx.program.extensions[ext.0 as usize].static_members;
        let setter = ctx
            .interner
            .lookup(&format!("{name}_="))
            .and_then(|k| statics.get(&k).copied());
        let getter = statics
            .get(&sym)
            .copied()
            .filter(|g| ctx.program.functions[g.0 as usize].kind == FunctionKind::Getter);
        let Some(setter) = setter else {
            return self.unsupported(&format!("assignment to `{name}` without a setter"), span);
        };
        // A `final` field may have a declared setter of its name.
        let fields = &ctx.program.extensions[ext.0 as usize].fields;
        let field = fields.iter().copied().find(|v| {
            let v = &ctx.program.variables[v.0 as usize];
            v.static_ && v.name == sym
        });
        let cur = match (composite, field, getter) {
            (true, Some(v), _) => Some(self.read_global(v, span)),
            (true, None, Some(g)) => Some(self.call_direct(g.0 as usize, None, Vec::new())),
            (true, None, None) => {
                return self.unsupported(&format!("read of `{name}` without a getter"), span);
            }
            _ => None,
        };
        let v = self.combine(ast, op, cur, value);
        let args = self.match_args(setter.0 as usize, &[(None, v.clone())]);
        self.call_direct(setter.0 as usize, None, args);
        v
    }

    /// The other accessor of the compound target `target`, when an extension or
    /// an extension type declares one of the two.
    pub(super) fn other_accessor(&self, target: ExprId) -> Option<Resolved> {
        self.ctx.bodies.units[self.unit_id.0 as usize]
            .compound_extension_members
            .get(&target)
            .map(|(r, _)| r.clone())
    }

    /// The instance member of an extension or of an extension type that `r` is.
    fn extension_accessor(&self, r: &Resolved) -> Option<MemberRef> {
        match r {
            Resolved::ExtensionMember { member, .. } => {
                (!self.ctx.program.functions[member.0 as usize].static_)
                    .then_some(MemberRef::Function(*member))
            }
            _ => self.resolved_member_te(Some(r)),
        }
    }

    /// The compound target `target` reads through an accessor of an extension
    /// type, whatever it writes through.
    fn reads_extension_accessor(&self, target: ExprId) -> bool {
        self.other_accessor(target)
            .is_some_and(|r| self.extension_accessor(&r).is_some())
    }

    /// `r.x op= v` with `x` an instance member of an extension (`member`
    /// is the setter, or the getter when the resolution kept the read): the
    /// setter `x=` and, in the compound case, the getter `x` of the same extension, both
    /// with the receiver evaluated once. An extension type may declare one of the
    /// two and take the other from the type it implements, which is called on the
    /// object: `member` is `None` when that is the setter.
    #[allow(clippy::too_many_arguments)]
    fn assign_extension(
        &mut self,
        ast: &ast::Ast,
        access: ExprId,
        op: ast::AssignOp,
        recv: Option<ExprId>,
        member: Option<dartforge_elements::model::FunctionElementId>,
        sym: dartforge_intern::SymbolId,
        value: Rhs,
        span: Span,
    ) -> Operand {
        use super::sdk_source::AccessKind;
        // The setter and the getter of the same owner: the extension, or the extension
        // type (`extension_types.rs`).
        let name = self.ctx.symbol_name(sym).to_string();
        let setter_key = self.ctx.interner.lookup(&format!("{name}_="));
        let setter = member.and_then(|m| self.accessor_of_same_owner(m.0 as usize, setter_key?));
        if member.is_some() && setter.is_none() {
            return self.unsupported(&format!("assignment to `{name}` without a setter"), span);
        }
        let (recv_op, receiver) = match recv {
            Some(r) => (
                self.lower_target(ast, r),
                self.ctx.get_type_raw(self.unit_id, r),
            ),
            None => (
                self.this_param
                    .clone()
                    .unwrap_or(Operand::Constant(Constant::Null)),
                self.implicit_receiver(),
            ),
        };
        let cur = if matches!(op, ast::AssignOp::Compound(_)) {
            let other = self.other_accessor(access);
            let getter = match &other {
                Some(r) => self.extension_accessor(r),
                None => member
                    .and_then(|m| self.accessor_of_same_owner(m.0 as usize, sym))
                    .map(MemberRef::Function),
            };
            if let Some(getter) = getter {
                self.extension_access = Some(ExtensionSite::Compound(access));
                let read = self.read_member_te(recv_op.clone(), getter, receiver, span);
                self.extension_access = None;
                Some(read)
            } else if other.is_some() {
                let object = recv_op.clone();
                Some(self.call_by_name(object, AccessKind::Read, &name, &[]))
            } else {
                return self.unsupported(&format!("read of `{name}` without a getter"), span);
            }
        } else {
            None
        };
        let v = self.combine(ast, op, cur, value);
        let Some(setter) = setter else {
            self.call_by_name(recv_op, AccessKind::Write, &name, &[(None, v.clone())]);
            return v;
        };
        self.extension_access = Some(ExtensionSite::Expression(access));
        self.call_extension(
            recv_op,
            setter.0 as usize,
            &[(None, v.clone())],
            receiver,
            None,
            span,
        );
        v
    }

    /// `a?.b op= v` / `a?[i] op= v` (§17.23): `a` is evaluated once; if it is
    /// null, nothing else is evaluated and the value is null; otherwise, the ordinary
    /// assignment over the value of `a`. The `?.` chain of `a` (`x?.y?.b = v`)
    /// branches to the same null. A `?.` before the last link also short-circuits
    /// the whole assignment (`a?.b.c = v`, `a?.b[i] = v`: with a null `a`, not even
    /// `v` is evaluated); there only the receiver chain branches (`last_null`
    /// false: the last link is ordinary).
    #[allow(clippy::too_many_arguments)]
    fn assign_with_null_aware(
        &mut self,
        ast: &ast::Ast,
        op: ast::AssignOp,
        target: ExprId,
        recv: ExprId,
        last_null: bool,
        value: Rhs,
        span: Span,
    ) -> Operand {
        let exit = self.new_block();
        let saved_chain = self.null_chain.replace((exit, Vec::new()));
        let recv_op = self.lower_target(ast, recv);
        if last_null {
            self.branch_if_null(&recv_op);
        }
        self.receiver_ready = Some((recv, recv_op));
        self.handled_null_aware = Some(target);
        self.pending_compound = self.active_compound;
        let mut v = self.lower_assignment(ast, op, target, value, span);
        self.receiver_ready = None;
        // The old value (`a?.x++`) also goes through the join: null when the
        // chain branched.
        let mut old = self.old_value.take();
        let (exit, mut entries) =
            std::mem::replace(&mut self.null_chain, saved_chain).expect("cadeia aberta");
        let mut old_entries: Vec<(BlockId, Operand)> = entries
            .iter()
            .map(|(b, _)| (*b, Operand::Constant(Constant::Null)))
            .collect();
        if !self.is_terminated() {
            v = self.coerce(v, Type::Ref);
            if let Some(a) = old.take() {
                let a = self.coerce(a, Type::Ref);
                old_entries.push((self.current_block, a));
            }
            entries.push((self.current_block, v));
            self.terminate(Terminator::Branch(exit));
        }
        self.set_block(exit);
        if entries.is_empty() {
            return Operand::Constant(Constant::Null);
        }
        if old_entries.len() == entries.len() {
            self.old_value = Some(self.emit(
                Instruction::Phi {
                    incoming: old_entries,
                    ty: Type::Ref,
                },
                Type::Ref,
            ));
        }
        self.emit(
            Instruction::Phi {
                incoming: entries,
                ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// `v = e` and `v op= e` on an unboxed SIMD local: the value and the operation
    /// as vectors; an operator without a vector form goes through the box.
    fn assign_simd_local(
        &mut self,
        ast: &ast::Ast,
        sym: dartforge_intern::SymbolId,
        op: ast::AssignOp,
        value: Rhs,
        span: Span,
    ) -> Operand {
        let k = self.lookup_local(sym).map(|l| l.ty).expect("local SIMD");
        let v = match (op, value) {
            (ast::AssignOp::Assign, Rhs::Expr(e)) if !self.dynamic_expression(e) => {
                self.lower_simd(ast, e, k)
            }
            (ast::AssignOp::Compound(b), Rhs::Expr(e)) => {
                let cur = self.read_local_by_name(sym).expect("local SIMD");
                let own = self
                    .active_compound
                    .and_then(|e| self.extension_operator(e));
                let simd_op = match (b, k) {
                    // The operator of an extension or of an extension type.
                    _ if own.is_some() => None,
                    (ast::BinaryOp::Add, _) => Some(OpSimd::Add),
                    (ast::BinaryOp::Sub, _) => Some(OpSimd::Sub),
                    (ast::BinaryOp::Mul, Type::V4F32 | Type::V2F64) => Some(OpSimd::Mul),
                    (ast::BinaryOp::Div, Type::V4F32 | Type::V2F64) => Some(OpSimd::Div),
                    (ast::BinaryOp::BitAnd, Type::V4I32) => Some(OpSimd::And),
                    (ast::BinaryOp::BitOr, Type::V4I32) => Some(OpSimd::Or),
                    (ast::BinaryOp::BitXor, Type::V4I32) => Some(OpSimd::Xor),
                    _ => None,
                };
                match simd_op {
                    Some(o) => {
                        let rhs = self.lower_simd(ast, e, k);
                        self.emit(
                            Instruction::Simd {
                                op: o,
                                args: vec![cur, rhs],
                            },
                            k,
                        )
                    }
                    None => {
                        let boxed = self.coerce(cur, Type::Ref);
                        let v = self.combine(ast, op, Some(boxed), Rhs::Expr(e));
                        self.coerce(v, k)
                    }
                }
            }
            (op, value) => {
                let cur = matches!(op, ast::AssignOp::Compound(_))
                    .then(|| {
                        self.read_local_by_name(sym)
                            .map(|c| self.coerce(c, Type::Ref))
                    })
                    .flatten();
                let v = self.combine(ast, op, cur, value);
                self.coerce(v, k)
            }
        };
        match self.store_local(sym, v) {
            Some(v) => v,
            None => self.unsupported("assignment to an unknown local", span),
        }
    }

    /// Assignment. Dart evaluation order: receiver, index, current read
    /// (if compound), value, write.
    pub fn lower_assignment(
        &mut self,
        ast: &ast::Ast,
        op: ast::AssignOp,
        target: ExprId,
        value: Rhs,
        span: Span,
    ) -> Operand {
        let compound = self.pending_compound.take();
        let saved = std::mem::replace(&mut self.active_compound, compound);
        // `??=` on anything but a local writes only when the value read is
        // null: a setter, an `operator []=` or a `late final` field observe the
        // write. A local keeps the join of `combine` (writing it back is not
        // observable).
        let defer = op == ast::AssignOp::Compound(ast::BinaryOp::IfNull)
            && !matches!(
                &ast.expr(target).kind,
                ast::ExprKind::Identifier(name) if self.lookup_local(name.sym).is_some()
            );
        let saved_defer = std::mem::replace(&mut self.defer_if_null, defer);
        let depth = self.if_null_joins.len();
        let v = self.lower_assignment_inner(ast, op, target, value, span);
        self.defer_if_null = saved_defer;
        self.active_compound = saved;
        if self.if_null_joins.len() > depth {
            let (origin, cur, b_end, ty) = self.if_null_joins.pop().expect("an open join");
            if self.is_terminated() {
                self.set_block(b_end);
                return cur;
            }
            let v = self.coerce(v, ty);
            let tail = self.current_block;
            self.terminate(Terminator::Branch(b_end));
            self.set_block(b_end);
            return self.emit(
                Instruction::Phi {
                    incoming: vec![(origin, cur), (tail, v)],
                    ty,
                },
                ty,
            );
        }
        v
    }

    /// `recv.name = v` through the dynamic class. Even a nonexistent setter goes through the
    /// selector: the runtime produces the `NoSuchMethodError`.
    fn assign_by_selector(
        &mut self,
        ast: &ast::Ast,
        recv: Operand,
        name: &str,
        op: ast::AssignOp,
        value: Rhs,
    ) -> Operand {
        use super::sdk_source::AccessKind;
        let cur = matches!(op, ast::AssignOp::Compound(_))
            .then(|| self.call_by_name(recv.clone(), AccessKind::Read, name, &[]));
        let v = self.combine(ast, op, cur, value);
        self.call_by_name(recv, AccessKind::Write, name, &[(None, v.clone())]);
        v
    }

    fn lower_assignment_inner(
        &mut self,
        ast: &ast::Ast,
        op: ast::AssignOp,
        target: ExprId,
        value: Rhs,
        span: Span,
    ) -> Operand {
        let composite = matches!(op, ast::AssignOp::Compound(_));
        match &ast.expr(target).kind {
            ast::ExprKind::Identifier(name) => {
                let sym = name.sym;
                let resolved = match self.ctx.get_resolved(self.unit_id, target).cloned() {
                    // No resolution (closure body) and no local: through the
                    // lexical scope (class member, library top level).
                    None if self.lookup_local(sym).is_none() => self.resolve_by_name(sym),
                    r => r,
                };
                match resolved {
                    // Extension type setter with the implicit `this`.
                    r @ Some(Resolved::Member { .. })
                        if self.resolved_member_te(r.as_ref()).is_some() =>
                    {
                        match self.resolved_member_te(r.as_ref()) {
                            Some(MemberRef::Function(f))
                                if !self.is_representation(MemberRef::Function(f)) =>
                            {
                                let setter = Some(f);
                                self.assign_extension(
                                    ast, target, op, None, setter, sym, value, span,
                                )
                            }
                            _ => self.unsupported(
                                "assignment to the representation of an extension type",
                                span,
                            ),
                        }
                    }
                    // The getter of the extension type and the setter of a type
                    // it implements.
                    Some(Resolved::Member { .. }) if self.reads_extension_accessor(target) => {
                        self.assign_extension(ast, target, op, None, None, sym, value, span)
                    }
                    Some(Resolved::Member { member, .. }) => {
                        self.assign_member(None, member, ast, op, value, span)
                    }
                    Some(Resolved::ExtensionMember { member, .. })
                        if !self.ctx.program.functions[member.0 as usize].static_ =>
                    {
                        let setter = Some(member);
                        self.assign_extension(ast, target, op, None, setter, sym, value, span)
                    }
                    // A static member of the enclosing extension named without
                    // the extension: its field, or its setter (with its getter
                    // for a compound assignment).
                    Some(Resolved::ExtensionMember { member, .. }) => {
                        self.assign_extension_static(member, sym, ast, op, value, span)
                    }
                    Some(Resolved::Element(Element::Variable(vid))) => {
                        let cur = if composite {
                            Some(self.read_global(vid, span))
                        } else {
                            None
                        };
                        let v = self.combine(ast, op, cur, value);
                        self.store_global(vid, v, span)
                    }
                    Some(Resolved::Element(Element::Function(f)))
                        if self.ctx.program.functions[f.0 as usize].variable.is_some() =>
                    {
                        let vid = self.ctx.program.functions[f.0 as usize]
                            .variable
                            .expect("acessor");
                        let cur = if composite {
                            Some(self.read_global(vid, span))
                        } else {
                            None
                        };
                        let v = self.combine(ast, op, cur, value);
                        self.store_global(vid, v, span)
                    }
                    // Explicit top-level getter/setter (`set exitCode(int)`):
                    // the resolved element may be the getter; the setter is the
                    // other side of the same name in the scope.
                    Some(Resolved::Element(Element::Function(f))) => {
                        let scope = self.ctx.program.lookup_in_unit(self.unit_id, sym);
                        self.assign_top_level_accessor(f, sym, ast, op, value, span, scope)
                    }
                    // `this.x = v` with a setter that only the object has.
                    Some(Resolved::Dynamic) if let Some(this) = self.this_param.clone() => {
                        let n = self.ctx.symbol_name(sym).to_string();
                        self.assign_by_selector(ast, this, &n, op, value)
                    }
                    _ if self.lookup_local(sym).is_some_and(|l| l.ty.is_vector()) => {
                        // Unboxed SIMD local (`simd.rs`): the value comes as a vector.
                        self.assign_simd_local(ast, sym, op, value, span)
                    }
                    _ => {
                        let cur = if composite {
                            self.read_local_by_name(sym)
                        } else {
                            None
                        };
                        if composite && cur.is_none() {
                            return self
                                .unsupported("compound assignment to an unknown local", span);
                        }
                        let v = self.combine(ast, op, cur, value);
                        match self.store_local(sym, v) {
                            Some(v) => v,
                            None => self.unsupported("assignment to an unknown local", span),
                        }
                    }
                }
            }
            ast::ExprKind::Property {
                target: recv,
                name,
                null_aware,
            } => {
                if (*null_aware || Self::chain_has_null_aware(ast, *recv))
                    && self.handled_null_aware != Some(target)
                {
                    return self.assign_with_null_aware(
                        ast,
                        op,
                        target,
                        *recv,
                        *null_aware,
                        value,
                        span,
                    );
                }
                self.handled_null_aware = None;
                // `prefix.x = v`: a top-level variable imported with a prefix.
                if let Some(el) = self.prefixed_element(ast, *recv, name.sym) {
                    let scope = match &ast.expr(*recv).kind {
                        ast::ExprKind::Identifier(p) => {
                            self.ctx
                                .program
                                .lookup_prefixed_in_unit(self.unit_id, p.sym, name.sym)
                        }
                        _ => None,
                    };
                    // The setter may come from another library than the
                    // variable that the name reads.
                    let el = match scope.and_then(|b| b.setter) {
                        Some(Element::Function(s))
                            if self.ctx.program.functions[s.0 as usize].variable.is_none() =>
                        {
                            Element::Function(s)
                        }
                        _ => el,
                    };
                    let vid = match el {
                        Element::Variable(v) => Some(v),
                        Element::Function(f) => self.ctx.program.functions[f.0 as usize].variable,
                        _ => None,
                    };
                    if let Some(vid) = vid {
                        let cur = if composite {
                            Some(self.read_global(vid, span))
                        } else {
                            None
                        };
                        let v = self.combine(ast, op, cur, value);
                        return self.store_global(vid, v, span);
                    }
                    // Explicit top-level getter/setter of the library of the
                    // prefix (`intl.defaultLocale = l`).
                    if let Element::Function(f) = el {
                        return self
                            .assign_top_level_accessor(f, name.sym, ast, op, value, span, scope);
                    }
                }
                // `super.x = v` (P4).
                if matches!(ast.expr(*recv).kind, ast::ExprKind::Super) {
                    let cur = if composite {
                        Some(self.read_super(name.sym, span))
                    } else {
                        None
                    };
                    let v = self.combine(ast, op, cur, value);
                    return self.store_super(name.sym, v, span);
                }
                // `E.x = v`: a static extension field (or a static setter).
                if matches!(
                    self.ctx.get_resolved(self.unit_id, *recv),
                    Some(Resolved::Element(Element::Extension(_)))
                ) {
                    match self.ctx.get_resolved(self.unit_id, target).cloned() {
                        Some(Resolved::Element(Element::Variable(vid))) => {
                            let cur = composite.then(|| self.read_global(vid, span));
                            let v = self.combine(ast, op, cur, value);
                            return self.store_global(vid, v, span);
                        }
                        Some(Resolved::ExtensionMember { member, .. }) => {
                            return self
                                .assign_extension_static(member, name.sym, ast, op, value, span);
                        }
                        _ => {
                            let n = self.ctx.symbol_name(name.sym).to_string();
                            return self
                                .unsupported(&format!("assignment to extension `{n}`"), span);
                        }
                    }
                }
                // Extension type setter: like the extension one.
                if let Some(m) = self.member_te(target) {
                    return match m {
                        MemberRef::Function(f) if !self.is_representation(m) => self
                            .assign_extension(
                                ast,
                                target,
                                op,
                                Some(*recv),
                                Some(f),
                                name.sym,
                                value,
                                span,
                            ),
                        _ => self.unsupported(
                            "assignment to the representation of an extension type",
                            span,
                        ),
                    };
                }
                // Extension setter (P4): a direct call with the receiver.
                if let Some(Resolved::ExtensionMember { member, .. }) =
                    self.ctx.get_resolved(self.unit_id, target).cloned()
                    && !self.ctx.program.functions[member.0 as usize].static_
                    && super::user_function(self.ctx, member.0 as usize)
                {
                    return self.assign_extension(
                        ast,
                        target,
                        op,
                        Some(*recv),
                        Some(member),
                        name.sym,
                        value,
                        span,
                    );
                }
                // The getter of the extension type and the setter of a type it
                // implements.
                if self.reads_extension_accessor(target) {
                    return self.assign_extension(
                        ast,
                        target,
                        op,
                        Some(*recv),
                        None,
                        name.sym,
                        value,
                        span,
                    );
                }
                // `C.x = v` (or `A.x = v` with `typedef A = C<…>`).
                let target_is_class = self.static_target_class(*recv).is_some();
                if target_is_class {
                    let Some(Resolved::Member { class, member, .. }) =
                        self.ctx.get_resolved(self.unit_id, target).cloned()
                    else {
                        let n = self.ctx.symbol_name(name.sym).to_string();
                        return self.unsupported(&format!("assignment to `{n}`"), span);
                    };
                    let member = if matches!(member, MemberRef::Function(f)
                        if self.ctx.program.functions[f.0 as usize].kind != FunctionKind::Setter
                            && self.ctx.program.functions[f.0 as usize].variable.is_none())
                    {
                        let key = format!("{}_=", self.ctx.symbol_name(name.sym));
                        self.ctx
                            .interner
                            .lookup(&key)
                            .and_then(|s| {
                                self.ctx.program.classes[class.0 as usize]
                                    .static_members
                                    .get(&s)
                                    .copied()
                            })
                            .map(MemberRef::Function)
                            .unwrap_or(member)
                    } else {
                        member
                    };
                    return self.assign_member(None, member, ast, op, value, span);
                }
                let Some((_, member)) = self.user_member(target, *recv, name.sym, true) else {
                    let n = self.ctx.symbol_name(name.sym).to_string();
                    if self.dynamic_receiver(*recv) || self.never_receiver(*recv) {
                        // The RHS is evaluated after the receiver, as in Dart.
                        let recv_op = self.lower_expr(ast, *recv);
                        return self.assign_by_selector(ast, recv_op, &n, op, value);
                    }
                    return self.unsupported(&format!("assignment to `{n}`"), span);
                };
                // `this.x = v` writes like `x = v` (the receiver is `this`:
                // no covariance check).
                if matches!(ast.expr(*recv).kind, ast::ExprKind::This) && self.this_param.is_some()
                {
                    return self.assign_member(None, member, ast, op, value, span);
                }
                let class = self.user_class_of_values(*recv);
                let recv_op = self.lower_expr(ast, *recv);
                self.assign_member(Some((recv_op, class)), member, ast, op, value, span)
            }
            ast::ExprKind::Index {
                target: t,
                index,
                null_aware,
            } => {
                if (*null_aware || Self::chain_has_null_aware(ast, *t))
                    && self.handled_null_aware != Some(target)
                {
                    return self.assign_with_null_aware(
                        ast,
                        op,
                        target,
                        *t,
                        *null_aware,
                        value,
                        span,
                    );
                }
                self.handled_null_aware = None;
                let postfix = self.active_compound.is_some_and(|e| {
                    matches!(
                        ast.expr(e).kind,
                        ast::ExprKind::Unary {
                            op: ast::UnaryOp::PostfixInc | ast::UnaryOp::PostfixDec,
                            ..
                        }
                    )
                });
                let discarded = self.discarded_target == Some((self.unit_id, target));
                let if_null = op == ast::AssignOp::Compound(ast::BinaryOp::IfNull);
                let write = if !composite || !(discarded || postfix) {
                    IndexWrite::AfterValue
                } else if if_null || !discarded {
                    IndexWrite::BeforeValue
                } else {
                    IndexWrite::BeforeRead
                };
                let late = composite && write == IndexWrite::AfterValue;
                // `super[i] op= v`: the `[]`/`[]=` operators of the superclass.
                if matches!(ast.expr(*t).kind, ast::ExprKind::Super) {
                    let i_op = self.lower_expr(ast, *index);
                    self.compound_index_casts(*index, &i_op, write);
                    let (Some(get), Some(set)) = (
                        self.ctx.interner.lookup("[]"),
                        self.ctx.interner.lookup("[]="),
                    ) else {
                        return self.unsupported("`super[]=` without an operator", span);
                    };
                    let cur = composite.then(|| {
                        let at = self.index_for_read(*index, &i_op, span);
                        self.call_super_method(get, &[(None, at)], None, span)
                    });
                    let v = self.combine(ast, op, cur, value);
                    if late {
                        self.implicit_index_write_cast(*index, &i_op);
                    }
                    let set_at = self.index_for_write(*index, i_op, span);
                    self.call_super_method(set, &[(None, set_at), (None, v.clone())], None, span);
                    return v;
                }
                let t_op = self.lower_expr(ast, *t);
                let i_op = self.lower_expr(ast, *index);
                self.compound_index_casts(*index, &i_op, write);
                // `[]` or `[]=` of an extension or of an extension type: the target
                // resolves to the read, or to the write of `x[i] = v`. An extension
                // type may declare one of the two and take the other from the type
                // it implements, which is called on the object.
                let reads = self.extension_operator(target);
                let other = self.other_accessor(target);
                let writes = match &other {
                    Some(r) => self.extension_accessor(r),
                    None => reads
                        .and_then(|f| {
                            let key = self.ctx.interner.lookup("[]=")?;
                            self.accessor_of_same_owner(f, key)
                        })
                        .map(MemberRef::Function),
                };
                if reads.is_some() || writes.is_some() {
                    use super::sdk_source::AccessKind;
                    if other.is_none() && writes.is_none() {
                        return self.unsupported("missing extension operator []=", span);
                    }
                    let receiver = self.ctx.get_type_raw(self.unit_id, *t);
                    // The accessor of a list, below, is not a call here either.
                    let list = self.indexable(self.ctx.get_type(self.unit_id, *t));
                    let get_at = if composite {
                        self.index_for_read(*index, &i_op, span)
                    } else {
                        i_op.clone()
                    };
                    let read_list = list.filter(|_| self.operand_type(&get_at) == Type::I64);
                    let cur = match reads {
                        _ if !composite => None,
                        Some(f) => {
                            let key = self.ctx.interner.lookup("[]");
                            let Some(get) = key.and_then(|k| self.accessor_of_same_owner(f, k))
                            else {
                                return self.unsupported("missing extension operator []", span);
                            };
                            self.extension_access = Some(ExtensionSite::Expression(target));
                            Some(self.call_extension(
                                t_op.clone(),
                                get.0 as usize,
                                &[(None, get_at)],
                                receiver,
                                None,
                                span,
                            ))
                        }
                        None => {
                            let repr = self.expression_repr(target).unwrap_or(Type::Ref);
                            self.access_proven = self.proven_of(ast, *t, Some(*index));
                            let direct = read_list.and_then(|l| {
                                self.read_indexed(t_op.clone(), get_at.clone(), l, repr)
                            });
                            self.access_proven = None;
                            Some(match direct {
                                Some(v) => v,
                                None => self.call_by_name_typed(
                                    t_op.clone(),
                                    *t,
                                    AccessKind::Call,
                                    "[]",
                                    &[(None, get_at)],
                                ),
                            })
                        }
                    };
                    let v = self.combine(ast, op, cur, value);
                    if late {
                        self.implicit_index_write_cast(*index, &i_op);
                    }
                    let set_at = self.index_for_write(*index, i_op, span);
                    let list = list.filter(|_| self.operand_type(&set_at) == Type::I64);
                    let args = [(None, set_at.clone()), (None, v.clone())];
                    if let Some(MemberRef::Function(set)) = writes {
                        self.extension_access = Some(if other.is_some() {
                            ExtensionSite::Compound(target)
                        } else {
                            ExtensionSite::Expression(target)
                        });
                        self.call_extension(t_op, set.0 as usize, &args, receiver, None, span);
                    } else {
                        self.access_proven = self.proven_of(ast, *t, Some(*index));
                        let stored = list.is_some_and(|l| {
                            self.stores_directly(*t, None, &v, l)
                                && self.store_indexed(t_op.clone(), set_at, v.clone(), l, None)
                        });
                        self.access_proven = None;
                        if !stored {
                            self.call_by_name_typed(t_op, *t, AccessKind::Call, "[]=", &args);
                        }
                    }
                    return v;
                }
                if let Some(l) = self.indexable(self.ctx.get_type(self.unit_id, *t))
                    && self.operand_type(&i_op) == Type::I64
                {
                    // Numeric typed list or `List<E>`: direct read and
                    // write (`typed_items.rs`).
                    let repr = self.expression_repr(target).unwrap_or(Type::Ref);
                    let fixed = self.fixed_list_of(ast, *t);
                    self.access_fixed = fixed.clone();
                    let proven = self.proven_of(ast, *t, Some(*index));
                    self.access_proven = proven.clone();
                    let cur = if composite {
                        self.read_indexed(t_op.clone(), i_op.clone(), l, repr)
                    } else {
                        None
                    };
                    self.access_proven = None;
                    self.access_fixed = None;
                    // SIMD list with a SIMD value of the same type: the value goes
                    // as a vector, and only the slow path (the SDK `[]=`) puts it
                    // in the box — before, `v4[i] = a + b` allocated a box
                    // per write (docs/SIMD-NATIVO.md).
                    let simd = match (l, value) {
                        (super::typed_items::Indexable::Simd { k, .. }, Rhs::Expr(e))
                            if !composite && self.expr_simd(e) == Some(k) =>
                        {
                            Some((e, k))
                        }
                        _ => None,
                    };
                    let v = match simd {
                        Some((e, k)) => self.lower_simd(ast, e, k),
                        None => self.combine(ast, op, cur, value),
                    };
                    if !composite
                        && simd.is_none()
                        && let Rhs::Expr(e) = value
                    {
                        self.mark_if_typed(e, &v);
                    }
                    self.access_fixed = fixed;
                    self.access_proven = proven;
                    // In a compound write, the type that `[]` gives is the one that
                    // `[]=` takes.
                    let written = match value {
                        Rhs::Value(_) => None,
                        Rhs::Expr(e) if !composite => self.ctx.get_type(self.unit_id, e),
                        _ => self.ctx.get_type(self.unit_id, target),
                    };
                    let values = match value {
                        Rhs::Expr(e) if !composite => self.values_written(*t, e),
                        _ => None,
                    };
                    let stored = self.stores_directly(*t, written, &v, l)
                        && self.store_indexed(t_op.clone(), i_op.clone(), v.clone(), l, values);
                    self.access_proven = None;
                    self.access_fixed = None;
                    if stored {
                        return v;
                    }
                    let v = if simd.is_some() {
                        self.coerce(v, Type::Ref)
                    } else {
                        v
                    };
                    self.call_by_name_typed(
                        t_op,
                        *t,
                        super::sdk_source::AccessKind::Call,
                        "[]=",
                        &[(None, i_op), (None, v.clone())],
                    );
                    return v;
                }
                // `[]=` (and the `[]` of the compound case) of a program class: through the
                // members.
                if let Some(set) = self.program_operator(*t, "[]=") {
                    let cur = if composite {
                        let args = [(None, self.index_for_read(*index, &i_op, span))];
                        // `[]` may come from another interface than `[]=`.
                        Some(match self.program_operator(*t, "[]") {
                            Some(get) => self.call_member(t_op.clone(), get, &args, span),
                            None => self.call_by_name_typed(
                                t_op.clone(),
                                *t,
                                super::sdk_source::AccessKind::Call,
                                "[]",
                                &args,
                            ),
                        })
                    } else {
                        None
                    };
                    let v = self.combine(ast, op, cur, value);
                    if late {
                        self.implicit_index_write_cast(*index, &i_op);
                    }
                    let set_at = self.index_for_write(*index, i_op, span);
                    self.call_member(t_op, set, &[(None, set_at), (None, v.clone())], span);
                    return v;
                }
                // SDK `[]`/`[]=` through the dynamic class.
                use super::sdk_source::AccessKind;
                let cur = composite.then(|| {
                    let at = self.index_for_read(*index, &i_op, span);
                    self.call_by_name_typed(t_op.clone(), *t, AccessKind::Call, "[]", &[(None, at)])
                });
                let v = self.combine(ast, op, cur, value);
                if late {
                    self.implicit_index_write_cast(*index, &i_op);
                }
                if !composite && let Rhs::Expr(e) = value {
                    self.mark_if_typed(e, &v);
                }
                let set_at = self.index_for_write(*index, i_op, span);
                self.call_by_name_typed(
                    t_op,
                    *t,
                    AccessKind::Call,
                    "[]=",
                    &[(None, set_at), (None, v.clone())],
                );
                v
            }
            _ => self.unsupported("assignment target", span),
        }
    }

    /// The accessor `name` (`x`, or `x_=` for the setter), written in the library
    /// `from`, that an object of class `c` has: what the superclass chain declares
    /// first, or else what the interface of `c` has.
    fn accessor_of(
        &self,
        c: dartforge_elements::model::ClassId,
        name: &str,
        from: dartforge_elements::model::LibraryId,
    ) -> Option<dartforge_elements::model::FunctionElementId> {
        self.member_in_class(c, name, from)
            .map(|f| dartforge_elements::model::FunctionElementId(f as u32))
            .or_else(|| interface_accessor(self.ctx, c, name, from))
    }

    /// Writes into a member: a field (of `recv`, or of `this` when `recv` is
    /// None), a static global, or a setter. The class that comes with `recv` is
    /// that of its static type.
    fn assign_member(
        &mut self,
        recv: Option<(Operand, Option<dartforge_elements::model::ClassId>)>,
        member: MemberRef,
        ast: &ast::Ast,
        op: ast::AssignOp,
        value: Rhs,
        span: Span,
    ) -> Operand {
        let composite = matches!(op, ast::AssignOp::Compound(_));
        let (recv, receiver_class) = match recv {
            Some((r, class)) => (Some(r), class),
            None => (None, self.enclosing_class),
        };
        // The resolution kept the getter (`v += 1` in the class that declares the
        // getter and inherits the setter): the write is of the setter, which a mixin
        // has from its `on` types and an abstract class also from its interfaces.
        let member = match member {
            MemberRef::Function(f) => {
                let function = &self.ctx.program.functions[f.0 as usize];
                let setter = (function.kind == FunctionKind::Getter && !function.static_)
                    .then(|| format!("{}_=", self.ctx.symbol_name(function.name)))
                    .and_then(|key| self.accessor_of(receiver_class?, &key, function.library));
                MemberRef::Function(setter.unwrap_or(f))
            }
            member => member,
        };
        let vid = match member {
            MemberRef::Variable(v) => Some(v),
            MemberRef::Function(f) => self.ctx.program.functions[f.0 as usize].variable,
        };
        if let Some(vid) = vid {
            if super::is_global(self.ctx, vid) {
                let cur = if composite {
                    Some(self.read_global(vid, span))
                } else {
                    None
                };
                let v = self.combine(ast, op, cur, value);
                return self.store_global(vid, v, span);
            }
            let other_receiver = recv.is_some() || self.this_of_extension();
            let Some(obj) = recv.or_else(|| self.this_param.clone()) else {
                return self.unsupported("instance field outside an instance member", span);
            };
            let cur = if composite {
                Some(self.read_field_with_late(obj.clone(), vid, span))
            } else {
                None
            };
            let v = self.combine(ast, op, cur, value);
            if self.is_terminated() {
                return v;
            }
            // Through another receiver than the `this` of a class, the implicit setter of a
            // covariant field checks the value against the receiver's type
            // arguments (`Fields<Object> c = Fields<int>(); c.x = 's'`).
            let setter = other_receiver.then(|| self.implicit_setter(vid)).flatten();
            if !self.store_source_field(obj.clone(), vid, v.clone(), setter) {
                if let Some(setter) = setter {
                    self.check_target_covariants(setter, &obj, &[(None, v.clone())]);
                }
                if !self.is_terminated() {
                    self.store_field(obj, vid, v.clone(), span);
                }
            }
            return v;
        }
        let MemberRef::Function(f) = member else {
            unreachable!()
        };
        let fid = f.0 as usize;
        let func = &self.ctx.program.functions[fid];
        if func.kind != FunctionKind::Setter || !super::user_function(self.ctx, fid) {
            return self.unsupported(
                "assignment to a member that is neither a field nor a setter",
                span,
            );
        }
        let static_ty = func.static_;
        let name = self.ctx.symbol_name(func.name).to_string();
        let cid = func.class;
        let obj = if static_ty {
            None
        } else {
            recv.or_else(|| self.this_param.clone())
        };
        let cur = if composite {
            let getter = cid.and_then(|cid| {
                if static_ty {
                    let sym = self.ctx.interner.lookup(&name)?;
                    self.ctx.program.classes[cid.0 as usize]
                        .static_members
                        .get(&sym)
                        .copied()
                } else {
                    // The getter may come from a superinterface (`List.last=`
                    // with the `last` of `Iterable`): the lookup is that of the interface
                    // of the type, not only that of the superclass chain. And
                    // from a class below the setter's (`class B extends A`
                    // with the setter in `A` and the getter in `B`): then it
                    // starts at the class of the receiver.
                    let of = |c| self.accessor_of(c, &name, func.library);
                    of(cid).or_else(|| of(receiver_class?))
                }
            });
            match (getter, obj.clone()) {
                (Some(getter), _) if static_ty => {
                    Some(self.read_static_member(MemberRef::Function(getter), span))
                }
                (None, _) if static_ty => {
                    return self.unsupported("missing getter for compound assignment", span);
                }
                (_, None) => {
                    return self.unsupported("setter outside an instance member", span);
                }
                (Some(getter), Some(receiver)) => {
                    let getter_fid = getter.0 as usize;
                    Some(match self.ctx.program.functions[getter_fid].variable {
                        Some(vid) => self.read_field_with_late(receiver, vid, span),
                        None => self.call_member(receiver, getter_fid, &[], span),
                    })
                }
                // No class to look it up in: what the object has.
                (None, Some(receiver)) => Some(self.call_by_name(
                    receiver,
                    super::sdk_source::AccessKind::Read,
                    &name,
                    &[],
                )),
            }
        } else {
            None
        };
        let v = self.combine(ast, op, cur, value);
        if self.is_terminated() {
            return v;
        }
        if static_ty {
            let args = self.match_args(fid, &[(None, v.clone())]);
            self.call_direct(fid, None, args);
            return v;
        }
        let Some(obj) = obj else {
            return self.unsupported("setter outside an instance member", span);
        };
        self.call_member_on(obj, receiver_class, fid, &[(None, v.clone())], span);
        v
    }
}

impl FnBuilder<'_, '_> {
    /// The value `v` that the assignment in progress writes: when it is
    /// `dynamic` — the value of `x = e` or `x ??= e`, the result of the
    /// operator of `x op= e` or `x++` —, the implicit downcast to the type of
    /// the target, which inference recorded (`UnitBodyTypes::write_types`).
    fn downcast_written(&mut self, op: ast::AssignOp, value: Rhs, v: &Operand) {
        let Some(assignment) = self.active_compound else {
            return;
        };
        let dynamic = match (op, value) {
            (
                ast::AssignOp::Assign | ast::AssignOp::Compound(ast::BinaryOp::IfNull),
                Rhs::Expr(e),
            ) => self.dynamic_expression(e),
            (ast::AssignOp::Compound(_), Rhs::Expr(_)) => self.dynamic_expression(assignment),
            // `++` and `--` are only recorded with a `dynamic` result.
            (_, Rhs::One) => true,
            (_, Rhs::Value(_)) => false,
        };
        if dynamic
            && let Some(&t) = self
                .ctx
                .bodies
                .units
                .get(self.unit_id.0 as usize)
                .and_then(|u| u.write_types.get(&assignment))
        {
            self.downcast_dynamic(v, t);
        }
    }

    /// The implicit setter of the instance field `vid` (`x=`), if the field
    /// has one.
    pub(super) fn implicit_setter(
        &self,
        vid: dartforge_elements::model::VariableId,
    ) -> Option<usize> {
        let var = &self.ctx.program.variables[vid.0 as usize];
        let class = var.class?;
        let name = self.ctx.symbol_name(var.name);
        let key = self.ctx.interner.lookup(&format!("{name}_="))?;
        let f = self.ctx.program.classes[class.0 as usize]
            .instance_members
            .get(&key)?;
        (self.ctx.program.functions[f.0 as usize].variable == Some(vid)).then_some(f.0 as usize)
    }
}

/// The accessor `name` (`x`, or `x_=` for the setter) of the interface of class
/// `cid`: the class itself, the superclasses, the mixins and the superinterfaces,
/// breadth-first (the first declaration found; in a well-formed interface the
/// others have the same signature).
fn interface_accessor(
    ctx: &crate::context::Context,
    cid: dartforge_elements::model::ClassId,
    name: &str,
    from: dartforge_elements::model::LibraryId,
) -> Option<dartforge_elements::model::FunctionElementId> {
    let sym = ctx.interner.lookup(name)?;
    let mut queue = std::collections::VecDeque::from([cid]);
    let mut seen_set = std::collections::HashSet::new();
    while let Some(c) = queue.pop_front() {
        if !seen_set.insert(c) {
            continue;
        }
        let class = &ctx.program.classes[c.0 as usize];
        if let Some(f) = ctx.declared_for(c, sym, from) {
            return Some(f);
        }
        queue.extend(class.supertype_class);
        queue.extend(class.mixin_classes.iter().copied());
        queue.extend(class.interface_classes.iter().copied());
        queue.extend(class.on_classes.iter().copied());
    }
    None
}
