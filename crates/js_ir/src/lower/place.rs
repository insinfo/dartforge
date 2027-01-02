//! Assignments, compound assignments and increments, with every kind of target.

use super::*;

/// What becomes of the value of an assignment.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Use {
    /// The value written.
    New,
    /// The value before the write (`x++`).
    Old,
    Nobody,
}

/// The right side of a compound assignment.
#[derive(Clone, Copy)]
pub(super) enum Operand {
    /// `++` and `--`.
    One,
    Value(ast::ExprId),
}

/// An operator applied to a receiver.
#[derive(Clone, Copy)]
pub(super) enum Operator {
    Member(FunctionElementId),
    Super(FunctionElementId),
    /// With the node that has the type arguments of the extension.
    Extension(FunctionElementId, ast::ExprId),
    Dynamic(SymbolId),
}

/// The target of an assignment. The expressions are evaluated in this order,
/// before the right side.
enum Place {
    Local(VarId),
    Static(Member),
    Instance {
        receiver: ExprId,
        target: Member,
    },
    Super(Member),
    Extension {
        receiver: ExprId,
        setter: FunctionElementId,
        node: ast::ExprId,
    },
    Index {
        receiver: ExprId,
        index: ExprId,
        write: Operator,
        /// Of a compound assignment whose index is `dynamic`: the types of the
        /// index that `[]` and `[]=` take. Each use converts it.
        takes: Option<[TypeId; 2]>,
    },
    Dynamic {
        receiver: ExprId,
        name: SymbolId,
    },
}

impl Place {
    /// The write gives the value written.
    fn has_value(&self) -> bool {
        !matches!(self, Place::Extension { .. } | Place::Index { .. })
    }
}

impl<'a> Lower<'a> {
    // --- Operators ----------------------------------------------------------

    /// The operator the inference recorded at `node`, called `text`, on a
    /// receiver of type `receiver`.
    pub(super) fn operator(
        &self,
        node: ast::ExprId,
        receiver: TypeId,
        text: &str,
    ) -> Lowered<Operator> {
        match self.resolved(node) {
            Some(&Resolved::Member {
                member: MemberRef::Function(f),
                via_super,
                ..
            }) => {
                self.supported(Member::Function(f))?;
                if self.input.program.function(f).name != self.symbol(text)? {
                    return refuse("operator not recorded");
                }
                if via_super {
                    self.super_allowed()?;
                    return Ok(Operator::Super(f));
                }
                Ok(Operator::Member(f))
            }
            Some(&Resolved::ExtensionMember { member, .. }) => {
                if self.input.program.function(member).name != self.symbol(text)? {
                    return refuse("operator not recorded");
                }
                Ok(Operator::Extension(member, node))
            }
            // An unknown type is `dynamic` in the table: the dynamic call is
            // right for any receiver that has the operator as a member.
            Some(Resolved::Dynamic) | None if self.is_dynamic(receiver) => {
                Ok(Operator::Dynamic(self.symbol(text)?))
            }
            _ => refuse("operator not recorded"),
        }
    }

    pub(super) fn apply(
        &mut self,
        operator: Operator,
        receiver: ExprId,
        args: &[ExprId],
        ty: TypeId,
        offset: u32,
    ) -> Lowered<ExprId> {
        let positional = |args: &[ExprId]| args.iter().map(|&a| (None, a)).collect::<Vec<_>>();
        let function = self.function;
        let call = match operator {
            Operator::Member(f) => return self.invoke(receiver, f, args, ty, offset),
            Operator::Extension(f, node) => {
                return self.call_extension(f, node, receiver, &[], &positional(args), ty, offset);
            }
            Operator::Super(target) => Expr::SuperInvocation {
                target,
                args: self
                    .body
                    .add_call_args(function, None, &[], &positional(args))
                    .args,
            },
            Operator::Dynamic(name) => Expr::DynamicInvocation {
                receiver,
                name,
                args: self
                    .body
                    .add_call_args(function, None, &[], &positional(args))
                    .args,
                kind: DynamicKind::Dynamic,
            },
        };
        Ok(self.body.add_expr(call, ty, offset))
    }

    /// The operand of an operator.
    pub(super) fn operand(&mut self, e: ast::ExprId, operator: Operator) -> Lowered<ExprId> {
        let value = self.expr(e)?;
        if !self.is_dynamic(self.body.ty(value)) {
            return Ok(value);
        }
        let to = match self.types.parameter_types.get(&e) {
            Some(&to) if !matches!(operator, Operator::Dynamic(_)) => to,
            _ => self.operand_type(operator)?,
        };
        Ok(self.coerce(value, to))
    }

    /// The type of the first parameter of an operator.
    fn operand_type(&self, operator: Operator) -> Lowered<TypeId> {
        let f = match operator {
            Operator::Member(f) | Operator::Super(f) | Operator::Extension(f, _) => f,
            Operator::Dynamic(_) => return Ok(self.input.core.dynamic_),
        };
        match self.input.outline.functions[f.0 as usize]
            .parameters
            .first()
        {
            Some(p) if !self.input.table.has_parameters(p.ty) => Ok(p.ty),
            _ => refuse("argument without parameter type"),
        }
    }

    /// The receiver of an operator: `super` has no value.
    pub(super) fn operand_receiver(&mut self, e: ast::ExprId, null_aware: bool) -> Lowered<ExprId> {
        if self.is_super(e) {
            let offset = self.at(e);
            return self.implicit_this(offset);
        }
        self.receiver(e, null_aware)
    }

    pub(super) fn index(
        &mut self,
        e: ast::ExprId,
        target: ast::ExprId,
        index: ast::ExprId,
        null_aware: bool,
    ) -> Lowered<ExprId> {
        let receiver = self.operand_receiver(target, null_aware)?;
        let operator = self.operator(e, self.body.ty(receiver), "[]")?;
        let index = self.operand(index, operator)?;
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        self.apply(operator, receiver, &[index], ty, offset)
    }

    // --- Targets ------------------------------------------------------------

    /// `reads`: the target of a compound assignment, whose element was recorded
    /// with the operator that reads it.
    fn place(&mut self, target: ast::ExprId, reads: bool) -> Lowered<Place> {
        let offset = self.at(target);
        // `x`, `r.x`, `r?.x`.
        let selector = match &self.ast.expr(target).kind {
            ExprKind::Index {
                target: list,
                index,
                null_aware,
            } => {
                let receiver = self.operand_receiver(*list, *null_aware)?;
                let ty = self.body.ty(receiver);
                let recorded = self.operator(target, ty, if reads { "[]" } else { "[]=" })?;
                let write = match recorded {
                    w if !reads => w,
                    Operator::Dynamic(_) => Operator::Dynamic(self.symbol("[]=")?),
                    Operator::Member(_) => {
                        let f = self.find_function(ty, self.symbol("[]=")?)?;
                        self.supported(Member::Function(f))?;
                        Operator::Member(f)
                    }
                    _ => return refuse("compound assignment of an element"),
                };
                if !reads {
                    let index = self.operand(*index, recorded)?;
                    return Ok(Place::Index {
                        receiver,
                        index,
                        write,
                        takes: None,
                    });
                }
                // `writeIndex` and `readIndex` of `visitCompoundIndexSet`.
                if self.types.index_functions.contains_key(index) {
                    return refuse("implicit call tear-off");
                }
                let value = self.expr(*index)?;
                let takes = if self.is_dynamic(self.body.ty(value)) {
                    let read = match self.types.parameter_types.get(index) {
                        Some(&t) if !matches!(recorded, Operator::Dynamic(_)) => t,
                        _ => self.operand_type(recorded)?,
                    };
                    Some([read, self.operand_type(write)?])
                } else {
                    None
                };
                return Ok(Place::Index {
                    receiver,
                    index: value,
                    write,
                    takes,
                });
            }
            ExprKind::Identifier(name) => {
                if let Some(Resolved::Local(_) | Resolved::Parameter { .. }) = self.resolved(target)
                {
                    return Ok(Place::Local(self.lookup(name.sym)?));
                }
                None
            }
            ExprKind::Property {
                target,
                name,
                null_aware,
            } => Some((*target, *name, *null_aware)),
            ExprKind::Parenthesized(x) => return self.place(*x, reads),
            _ => return refuse("assignment target"),
        };
        let member = match self.resolved(target) {
            Some(Resolved::Element(Element::Variable(v))) => {
                let m = Member::Field(*v);
                self.supported(m)?;
                return Ok(Place::Static(m));
            }
            Some(Resolved::Element(Element::Function(f))) => {
                let m = self.function_member(*f);
                self.writable(m)?;
                return Ok(Place::Static(m));
            }
            Some(&Resolved::Member {
                member, via_super, ..
            }) => {
                let m = self.member(member);
                self.writable(m)?;
                if via_super {
                    self.super_allowed()?;
                    self.uses_this = true;
                    return Ok(Place::Super(m));
                }
                if self.is_static(m) {
                    return Ok(Place::Static(m));
                }
                Some(m)
            }
            Some(&Resolved::ExtensionMember { member: f, .. }) => {
                let element = self.input.program.function(f);
                if element.static_ {
                    let m = self.function_member(f);
                    self.writable(m)?;
                    return Ok(Place::Static(m));
                }
                if element.kind != ElementKind::Setter {
                    return refuse("setter not recorded");
                }
                let receiver = self.selected(selector, offset)?;
                return Ok(Place::Extension {
                    receiver,
                    setter: f,
                    node: target,
                });
            }
            Some(Resolved::Dynamic) => None,
            _ => return refuse("assignment target"),
        };
        if selector.is_some_and(|(r, ..)| self.is_super(r)) {
            return refuse("super member");
        }
        match (member, selector) {
            (Some(target), _) => {
                let receiver = self.selected(selector, offset)?;
                Ok(Place::Instance { receiver, target })
            }
            (None, Some((_, name, _))) => {
                let receiver = self.selected(selector, offset)?;
                Ok(Place::Dynamic {
                    receiver,
                    name: name.sym,
                })
            }
            (None, None) => refuse("assignment target"),
        }
    }

    /// The receiver written before a member, or the implicit `this`.
    pub(super) fn selected(
        &mut self,
        selector: Option<(ast::ExprId, ast::Name, bool)>,
        offset: u32,
    ) -> Lowered<ExprId> {
        match selector {
            None => self.implicit_this(offset),
            Some((r, _, null_aware)) => self.receiver(r, null_aware),
        }
    }

    /// The table may hold the getter of a pair: the write is another member.
    fn writable(&self, m: Member) -> Lowered<()> {
        self.supported(m)?;
        if let Member::Function(f) = m
            && self.kind_of(f) != ElementKind::Setter
        {
            return refuse("setter not recorded");
        }
        Ok(())
    }

    /// Makes `e` readable more than once.
    fn pin(&mut self, e: &mut ExprId, lets: &mut Vec<(VarId, ExprId)>) {
        if self.body.is_stable(*e) {
            return;
        }
        let var = self.synthetic(*e);
        lets.push((var, *e));
        *e = self.read(var, self.body.ty(*e), self.body.offsets[e.index()]);
    }

    fn pin_place(&mut self, place: &mut Place) -> Vec<(VarId, ExprId)> {
        let mut lets = Vec::new();
        match place {
            Place::Local(_) | Place::Static(_) | Place::Super(_) => {}
            Place::Instance { receiver, .. }
            | Place::Extension { receiver, .. }
            | Place::Dynamic { receiver, .. } => self.pin(receiver, &mut lets),
            Place::Index {
                receiver, index, ..
            } => {
                self.pin(receiver, &mut lets);
                self.pin(index, &mut lets);
            }
        }
        lets
    }

    /// Another node for a pinned expression: a node has one parent.
    fn again(&mut self, e: ExprId) -> ExprId {
        let (ty, offset) = (self.body.ty(e), self.body.offsets[e.index()]);
        self.body.add_expr(self.body.expr(e), ty, offset)
    }

    // --- Writes -------------------------------------------------------------

    fn write(&mut self, place: &Place, value: ExprId, offset: u32) -> Lowered<ExprId> {
        let ty = self.body.ty(value);
        let set = match *place {
            Place::Local(var) => {
                self.body.vars[var.index()].flags.set(VarFlags::ASSIGNED);
                Expr::VariableSet { var, value }
            }
            Place::Static(target) => Expr::StaticSet { target, value },
            Place::Instance { receiver, target } => Expr::InstanceSet {
                receiver,
                target,
                value,
            },
            Place::Super(target) => Expr::SuperSet { target, value },
            Place::Dynamic { receiver, name } => Expr::DynamicSet {
                receiver,
                name,
                value,
                kind: DynamicKind::Dynamic,
            },
            Place::Extension {
                receiver,
                setter,
                node,
            } => {
                let void = self.input.core.void_;
                return self.call_extension(
                    setter,
                    node,
                    receiver,
                    &[],
                    &[(None, value)],
                    void,
                    offset,
                );
            }
            Place::Index {
                receiver,
                index,
                write,
                takes,
            } => {
                let void = self.input.core.void_;
                let index = match takes {
                    Some([_, to]) => self.coerce(index, to),
                    None => index,
                };
                return self.apply(write, receiver, &[index, value], void, offset);
            }
        };
        Ok(self.body.add_expr(set, ty, offset))
    }

    /// `write`, with the value written as its value.
    fn write_for_value(&mut self, place: &Place, value: ExprId, offset: u32) -> Lowered<ExprId> {
        if place.has_value() {
            return self.write(place, value, offset);
        }
        let mut lets = Vec::new();
        let mut kept = value;
        self.pin(&mut kept, &mut lets);
        let set = self.write(place, kept, offset)?;
        let result = self.again(kept);
        let block = self.after(set, result, offset);
        Ok(self.body.wrap_lets(&lets, block))
    }

    /// `{ first; value }`.
    fn after(&mut self, first: ExprId, value: ExprId, offset: u32) -> ExprId {
        let first = self.body.add_stmt(Stmt::Expression(first));
        let stmts = self.body.add_list(&[first]);
        let ty = self.body.ty(value);
        self.body.add_expr(Expr::Block { stmts, value }, ty, offset)
    }

    /// `target = value`.
    pub(super) fn assign(
        &mut self,
        e: ast::ExprId,
        target: ast::ExprId,
        value: ast::ExprId,
        used: Use,
    ) -> Lowered<ExprId> {
        let offset = self.at(e);
        let to = *self
            .types
            .write_types
            .get(&e)
            .ok_or(Refusal("assignment without type"))?;
        let mut place = self.place(target, false)?;
        if used == Use::Nobody || place.has_value() {
            let value = self.coerced(value, to)?;
            return self.write(&place, value, offset);
        }
        let lets = self.pin_place(&mut place);
        let value = self.coerced(value, to)?;
        let set = self.write_for_value(&place, value, offset)?;
        Ok(self.body.wrap_lets(&lets, set))
    }

    // --- Compound assignments -----------------------------------------------

    /// The value of a pinned place.
    fn read_place(
        &mut self,
        place: &Place,
        target: ast::ExprId,
        e: ast::ExprId,
    ) -> Lowered<ExprId> {
        let offset = self.at(target);
        if let Place::Local(var) = *place {
            // The inference does not record the promoted type of the target. An
            // operator that is not of `Object` had a receiver without null.
            let declared = self.body.var(var).ty;
            let ty = match self.resolved(e) {
                Some(&Resolved::Member { member, .. })
                    if self.class_of(self.member(member)) != self.input.core.object_class =>
                {
                    self.non_null(declared)
                }
                _ => declared,
            };
            return Ok(self.read(var, ty, offset));
        }
        let recorded = self.type_of(target)?;
        let typed = |l: &Self, m: Member| -> Lowered<TypeId> {
            let ty = l.result_type(m)?;
            Ok(
                if l.is_dynamic(recorded) && !l.input.table.has_parameters(ty) {
                    ty
                } else {
                    recorded
                },
            )
        };
        match *place {
            Place::Local(_) => unreachable!("returned above"),
            Place::Static(m) => {
                let getter = match m {
                    Member::Field(_) => m,
                    Member::Function(f) => {
                        let element = self.input.program.function(f);
                        let class = element.class.ok_or(Refusal("getter of a setter"))?;
                        let name = self.target_name(target)?;
                        let &getter = self
                            .input
                            .program
                            .class(class)
                            .static_members
                            .get(&name)
                            .ok_or(Refusal("getter of a setter"))?;
                        self.function_member(getter)
                    }
                };
                let ty = typed(self, getter)?;
                Ok(self
                    .body
                    .add_expr(Expr::StaticGet { target: getter }, ty, offset))
            }
            Place::Instance { receiver, .. } => {
                let name = self.target_name(target)?;
                let getter = self.find_member(self.body.ty(receiver), name)?;
                self.supported(getter)?;
                if let Member::Function(f) = getter
                    && self.kind_of(f) != ElementKind::Getter
                {
                    return refuse("getter of a setter");
                }
                let ty = typed(self, getter)?;
                let receiver = self.again(receiver);
                let kind = self.access(receiver, getter);
                let on_this = matches!(self.body.expr(receiver), Expr::This);
                let get = Expr::InstanceGet {
                    receiver,
                    target: getter,
                    kind,
                };
                let value = self.body.add_expr(get, ty, offset);
                self.covariance_check(value, getter, on_this)
            }
            Place::Index {
                receiver,
                index,
                takes,
                ..
            } => {
                let operator = self.operator(target, self.body.ty(receiver), "[]")?;
                let (receiver, index) = (self.again(receiver), self.again(index));
                let index = match takes {
                    Some([to, _]) => self.coerce(index, to),
                    None => index,
                };
                self.apply(operator, receiver, &[index], recorded, offset)
            }
            Place::Dynamic { receiver, name } => {
                let receiver = self.again(receiver);
                let get = Expr::DynamicGet {
                    receiver,
                    name,
                    kind: DynamicKind::Dynamic,
                };
                Ok(self.body.add_expr(get, self.input.core.dynamic_, offset))
            }
            Place::Super(_) => refuse("compound assignment of a super member"),
            Place::Extension { .. } => refuse("compound assignment of an extension member"),
        }
    }

    fn target_name(&self, target: ast::ExprId) -> Lowered<SymbolId> {
        match &self.ast.expr(target).kind {
            ExprKind::Identifier(n) => Ok(n.sym),
            ExprKind::Property { name, .. } => Ok(name.sym),
            ExprKind::Parenthesized(x) => self.target_name(*x),
            _ => refuse("assignment target"),
        }
    }

    /// The type a value has to have to be written, when it is `dynamic`. The
    /// inference records it for `++` and `--` only then.
    fn write_type(&self, e: ast::ExprId) -> Lowered<TypeId> {
        self.types
            .write_types
            .get(&e)
            .copied()
            .ok_or(Refusal("assignment without type"))
    }

    /// `target op= operand`, `target++` and the like. The target is evaluated
    /// once, read, and then the operand runs.
    pub(super) fn compound(
        &mut self,
        e: ast::ExprId,
        op: BinaryOp,
        target: ast::ExprId,
        operand: Operand,
        used: Use,
    ) -> Lowered<ExprId> {
        // The result of the operator becomes a function before the write.
        if self.types.written_functions.contains_key(&e) {
            return refuse("converted result of an operator");
        }
        // The accessor that the target does not resolve to may be the only one of
        // an extension type.
        if let Some((Resolved::Member { class, .. }, _)) =
            self.types.compound_extension_members.get(&target)
        {
            self.supported_class(*class)?;
        }
        let mut place = self.place(target, true)?;
        // The CFE takes the value of `++a[i]` as used wherever it stands
        // (`handleUnaryPrefixAssignmentOperator` passes no `voidContext`), so
        // `a[i]` is read before the index is converted for `[]=`.
        let prefix = matches!(
            &self.ast.expr(e).kind,
            ExprKind::Unary {
                op: UnaryOp::PrefixInc | UnaryOp::PrefixDec,
                ..
            }
        );
        let used = match place {
            Place::Index { takes: Some(_), .. } if prefix => Use::New,
            _ => used,
        };
        let lets = self.pin_place(&mut place);
        let read = self.read_place(&place, target, e)?;
        let result = match (op, operand) {
            (BinaryOp::IfNull, Operand::Value(value)) => {
                self.if_null_assign(e, &place, read, value, used)?
            }
            (BinaryOp::IfNull, Operand::One) => return refuse("invalid operator"),
            _ => self.operate(e, op, &place, read, operand, used)?,
        };
        Ok(self.body.wrap_lets(&lets, result))
    }

    fn operate(
        &mut self,
        e: ast::ExprId,
        op: BinaryOp,
        place: &Place,
        read: ExprId,
        operand: Operand,
        used: Use,
    ) -> Lowered<ExprId> {
        let offset = self.at(e);
        let from = self.body.ty(read);
        let text = operator_text(op).ok_or(Refusal("invalid operator"))?;
        let operator = self.operator(e, from, text)?;
        // `let old = read in { target = old + 1; old }`.
        let mut lets = Vec::new();
        let mut left = read;
        let old = (used == Use::Old).then(|| {
            self.pin(&mut left, &mut lets);
            left
        });
        let left = match old {
            Some(old) => self.again(old),
            None => left,
        };
        let core = self.input.core;
        let right = match operand {
            Operand::Value(value) => self.operand(value, operator)?,
            // In the CFE the `1` is a literal in the context of the operand.
            Operand::One if self.non_null(from) == core.double => {
                self.constant(ConstValue::Double(1.0), None, core.double)
            }
            Operand::One => self.constant(ConstValue::Int(1), None, core.int),
        };
        let postfix = matches!(
            &self.ast.expr(e).kind,
            ExprKind::Unary {
                op: UnaryOp::PostfixInc | UnaryOp::PostfixDec,
                ..
            }
        );
        let ty = if postfix {
            self.type_of_step(from, operator)?
        } else {
            self.type_of(e)?
        };
        let result = self.apply(operator, left, &[right], ty, offset)?;
        let result = if self.is_dynamic(ty) {
            let to = self.write_type(e)?;
            self.coerce(result, to)
        } else {
            result
        };
        Ok(match old {
            Some(old) => {
                let set = self.write(place, result, offset)?;
                let value = self.again(old);
                let block = self.after(set, value, offset);
                self.body.wrap_lets(&lets, block)
            }
            None if used == Use::Nobody => self.write(place, result, offset)?,
            None => self.write_for_value(place, result, offset)?,
        })
    }

    /// The type of `x + 1`, which the inference does not record for `x++`.
    fn type_of_step(&self, from: TypeId, operator: Operator) -> Lowered<TypeId> {
        let core = self.input.core;
        let from = self.input.table.canonical(self.non_null(from));
        if from == core.int || from == core.double || from == core.num {
            return Ok(from);
        }
        match operator {
            Operator::Dynamic(_) => Ok(core.dynamic_),
            Operator::Member(f) | Operator::Super(f) | Operator::Extension(f, _) => {
                let ty = self.input.outline.functions[f.0 as usize].return_type;
                if self.input.table.has_parameters(ty) {
                    return refuse("increment of a generic value");
                }
                Ok(ty)
            }
        }
    }

    /// `let old = read in old == null ? target = value : old`; without a reader,
    /// `read == null ? target = value : null`.
    fn if_null_assign(
        &mut self,
        e: ast::ExprId,
        place: &Place,
        read: ExprId,
        value: ast::ExprId,
        used: Use,
    ) -> Lowered<ExprId> {
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let bool_ = self.input.core.bool_;
        let to = self.write_type(e)?;
        let from = self.body.ty(read);
        let mut lets = Vec::new();
        let mut kept = read;
        if used != Use::Nobody {
            self.pin(&mut kept, &mut lets);
        }
        let condition = self.body.add_expr(Expr::EqualsNull(kept), bool_, offset);
        let value = self.coerced(value, to)?;
        let (then, otherwise) = if used == Use::Nobody {
            (self.write(place, value, offset)?, self.null())
        } else {
            let then = self.write_for_value(place, value, offset)?;
            let old = self.again(kept);
            self.body.types[old.index()] = self.non_null(from);
            (self.coerce(then, ty), self.coerce(old, ty))
        };
        let result = Expr::Conditional {
            condition,
            then,
            otherwise,
        };
        let result = self.body.add_expr(result, ty, offset);
        Ok(self.body.wrap_lets(&lets, result))
    }

    /// An expression whose value nobody reads.
    pub(super) fn effect(&mut self, e: ast::ExprId) -> Lowered<ExprId> {
        let outer = std::mem::take(&mut self.guards);
        let set = match &self.ast.expr(e).kind {
            ExprKind::Assign {
                op: AssignOp::Assign,
                target,
                value,
            } => self.assign(e, *target, *value, Use::Nobody),
            ExprKind::Assign {
                op: AssignOp::Compound(op),
                target,
                value,
            } => self.compound(e, *op, *target, Operand::Value(*value), Use::Nobody),
            ExprKind::Unary {
                op: UnaryOp::PrefixInc | UnaryOp::PostfixInc,
                operand,
            } => self.compound(e, BinaryOp::Add, *operand, Operand::One, Use::Nobody),
            ExprKind::Unary {
                op: UnaryOp::PrefixDec | UnaryOp::PostfixDec,
                operand,
            } => self.compound(e, BinaryOp::Sub, *operand, Operand::One, Use::Nobody),
            _ => {
                self.guards = outer;
                return self.expr(e);
            }
        };
        let guards = std::mem::replace(&mut self.guards, outer);
        let set = set?;
        let ty = self.body.ty(set);
        Ok(self.close(&guards, set, ty, e))
    }
}

pub(super) fn operator_text(op: BinaryOp) -> Option<&'static str> {
    Some(match op {
        BinaryOp::Add => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::TruncDiv => "~/",
        BinaryOp::Rem => "%",
        BinaryOp::Shl => "<<",
        BinaryOp::Shr => ">>",
        BinaryOp::UShr => ">>>",
        BinaryOp::BitAnd => "&",
        BinaryOp::BitOr => "|",
        BinaryOp::BitXor => "^",
        BinaryOp::Lt => "<",
        BinaryOp::Gt => ">",
        BinaryOp::LtEq => "<=",
        BinaryOp::GtEq => ">=",
        BinaryOp::Eq | BinaryOp::NotEq => "==",
        BinaryOp::And | BinaryOp::Or | BinaryOp::IfNull | BinaryOp::NotBinary => return None,
    })
}
