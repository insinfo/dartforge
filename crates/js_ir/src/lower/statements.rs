//! Statements, closures and local functions.

use super::*;

impl<'a> Lower<'a> {
    // --- Statements ---------------------------------------------------------

    pub(super) fn stmts(&mut self, list: &'a [ast::StmtId]) -> Lowered<List<StmtId>> {
        let mut out = Vec::with_capacity(list.len());
        for &s in list {
            match &self.ast.stmt(s).kind {
                // One declaration may have several variables, all in this scope.
                StmtKind::Variables(v) => self.variables(v, &mut out)?,
                _ => out.push(self.stmt(s)?),
            }
        }
        Ok(self.body.add_list(&out))
    }

    pub(super) fn variables(
        &mut self,
        list: &'a ast::VariableList,
        out: &mut Vec<StmtId>,
    ) -> Lowered<()> {
        for v in list.variables.iter() {
            let ty = self
                .types
                .local_type(v.name.span.start)
                .ok_or(Refusal("local without type"))?;
            let value = match v.initializer {
                // Only the emitter evaluates a constant context.
                Some(e) if list.const_ => Some(self.constant_context(e, ty)?),
                Some(e) => Some(self.coerced(e, ty)?),
                None => None,
            };
            let mut flags = VarFlags::default();
            if list.final_ || list.const_ {
                flags.set(VarFlags::FINAL);
            }
            if list.late {
                flags.set(VarFlags::LATE);
            }
            let var = self.declare(v.name, ty, VarKind::Local, flags);
            out.push(self.body.add_stmt(Stmt::Variable { var, value }));
        }
        Ok(())
    }

    /// A statement that is not in a block has a scope of its own.
    pub(super) fn inner(&mut self, s: ast::StmtId) -> Lowered<StmtId> {
        self.scoped(|l| l.stmt(s))
    }

    pub(super) fn stmt(&mut self, s: ast::StmtId) -> Lowered<StmtId> {
        let stmt = match &self.ast.stmt(s).kind {
            StmtKind::Block(list) => Stmt::Block(self.scoped(|l| l.stmts(list))?),
            StmtKind::Variables(list) => {
                let mut out = Vec::new();
                self.variables(list, &mut out)?;
                Stmt::Block(self.body.add_list(&out))
            }
            StmtKind::Expression(e) => Stmt::Expression(self.effect(*e)?),
            StmtKind::If {
                condition,
                case_pattern: Some(p),
                guard,
                then,
                else_,
            } => {
                if !self.input.facts.only_read() {
                    return refuse("pattern");
                }
                self.if_case((*condition, *p, *guard), *then, *else_)?
            }
            StmtKind::If {
                condition,
                then,
                else_,
                ..
            } => match self.input.facts.condition(self.unit, *condition) {
                // The dead branch may use what the world does not keep.
                Some(true) => return self.inner(*then),
                Some(false) => match else_ {
                    Some(s) => return self.inner(*s),
                    None => Stmt::Empty,
                },
                None => Stmt::If {
                    condition: self.condition(*condition)?,
                    then: self.inner(*then)?,
                    otherwise: match else_ {
                        Some(s) => Some(self.inner(*s)?),
                        None => None,
                    },
                },
            },
            StmtKind::For { await_: true, .. } => return refuse("await for"),
            StmtKind::ForIn { await_: true, .. } if !self.input.facts.only_read() => {
                return refuse("await for");
            }
            StmtKind::For { .. }
            | StmtKind::ForIn { .. }
            | StmtKind::While { .. }
            | StmtKind::DoWhile { .. } => return self.a_loop(s, Vec::new()),
            StmtKind::Switch { value, cases } => {
                return self.a_switch(*value, cases, Vec::new());
            }
            StmtKind::Labeled { labels, body } => {
                let names = labels.iter().map(|n| n.sym).collect();
                return match &self.ast.stmt(*body).kind {
                    StmtKind::For { await_: false, .. }
                    | StmtKind::ForIn { await_: false, .. }
                    | StmtKind::While { .. }
                    | StmtKind::DoWhile { .. } => self.a_loop(*body, names),
                    StmtKind::ForIn { .. } if self.input.facts.only_read() => {
                        self.a_loop(*body, names)
                    }
                    StmtKind::ForIn { .. } | StmtKind::For { .. } => refuse("await for"),
                    StmtKind::Switch { value, cases } => self.a_switch(*value, cases, names),
                    _ => {
                        let leave = (self.body.add_label(), false);
                        self.targets.push(Target {
                            names,
                            breakable: false,
                            leave,
                            next: None,
                        });
                        let body = self.inner(*body)?;
                        let target = self.targets.pop().expect("pushed above");
                        Ok(self.labeled(target.leave, body))
                    }
                };
            }
            StmtKind::Break(name) => {
                let name = name.map(|n| n.sym);
                let target = self
                    .targets
                    .iter_mut()
                    .rev()
                    .find(|t| match name {
                        Some(n) => t.names.contains(&n),
                        None => t.breakable,
                    })
                    .ok_or(Refusal("break target"))?;
                target.leave.1 = true;
                Stmt::Break(target.leave.0)
            }
            StmtKind::Continue(name) => {
                let name = name.map(|n| n.sym);
                let next = self
                    .targets
                    .iter_mut()
                    .rev()
                    .filter(|t| name.is_none_or(|n| t.names.contains(&n)))
                    .find_map(|t| t.next.as_mut())
                    .ok_or(Refusal("continue target"))?;
                next.1 = true;
                Stmt::Break(next.0)
            }
            StmtKind::Return(None) => Stmt::Return(None),
            StmtKind::Return(Some(e)) => Stmt::Return(Some(self.coerced(*e, self.return_type)?)),
            StmtKind::Assert { .. } if !self.input.facts.asserts() => Stmt::Empty,
            StmtKind::Assert { condition, message } => Stmt::Assert {
                condition: self.condition(*condition)?,
                message: match message {
                    Some(e) => Some(self.expr(*e)?),
                    None => None,
                },
            },
            StmtKind::Empty => Stmt::Empty,
            StmtKind::PatternVariables { pattern, value, .. } => {
                if !self.input.facts.only_read() {
                    return refuse("pattern");
                }
                let mut out = Vec::new();
                self.pattern_variables(*pattern, *value, &mut out)?;
                Stmt::Block(self.body.add_list(&out))
            }
            StmtKind::Function(f) => self.local_function(*f)?,
            StmtKind::Yield { value, star } if self.input.facts.only_read() => Stmt::Yield {
                value: self.expr(*value)?,
                star: *star,
            },
            StmtKind::Yield { .. } => return refuse("async or generator"),
            StmtKind::Try {
                body,
                catches,
                finally_,
            } => {
                self.tries += 1;
                let t = self.a_try(*body, catches, *finally_);
                self.tries -= 1;
                Stmt::Try(t?)
            }
        };
        Ok(self.body.add_stmt(stmt))
    }

    fn labeled(&mut self, (label, used): (LabelId, bool), body: StmtId) -> StmtId {
        if used {
            self.body.add_stmt(Stmt::Labeled { label, body })
        } else {
            body
        }
    }

    fn a_loop(&mut self, s: ast::StmtId, names: Vec<SymbolId>) -> Lowered<StmtId> {
        // It runs before the loop, outside its scope.
        let source = match &self.ast.stmt(s).kind {
            StmtKind::ForIn { iterable, .. } => Some(self.iterable(*iterable)?),
            _ => None,
        };
        let leave = (self.body.add_label(), false);
        let next = Some((self.body.add_label(), false));
        self.targets.push(Target {
            names,
            breakable: true,
            leave,
            next,
        });
        self.loops += 1;
        let stmt = self.scoped(|l| match source {
            Some((iterable, dynamic)) => l.for_in(s, iterable, dynamic),
            None => l.loop_stmt(s),
        });
        // A refusal ends the whole body: the state is not restored on the way out.
        let stmt = self.body.add_stmt(stmt?);
        self.loops -= 1;
        let target = self.targets.pop().expect("pushed above");
        Ok(self.labeled(target.leave, stmt))
    }

    /// The body of the innermost loop, which `continue` leaves.
    fn loop_body(&mut self, s: ast::StmtId) -> Lowered<StmtId> {
        let body = self.inner(s)?;
        let next = self.targets.last().and_then(|t| t.next);
        Ok(match next {
            Some(next) => self.labeled(next, body),
            None => body,
        })
    }

    fn loop_stmt(&mut self, s: ast::StmtId) -> Lowered<Stmt> {
        Ok(match &self.ast.stmt(s).kind {
            StmtKind::While { condition, body } => Stmt::While {
                condition: self.condition(*condition)?,
                body: self.loop_body(*body)?,
            },
            StmtKind::DoWhile { body, condition } => {
                let body = self.loop_body(*body)?;
                Stmt::DoWhile {
                    body,
                    condition: self.condition(*condition)?,
                }
            }
            StmtKind::For {
                init,
                condition,
                updates,
                body,
                ..
            } => {
                let mut vars = Vec::new();
                match init {
                    None => {}
                    // As the CFE: a variable that nobody reads.
                    Some(ForInit::Expression(e)) => {
                        let value = self.effect(*e)?;
                        let var = self.synthetic(value);
                        let value = Some(value);
                        vars.push(self.body.add_stmt(Stmt::Variable { var, value }));
                    }
                    Some(ForInit::Variables(list)) => self.variables(list, &mut vars)?,
                    Some(ForInit::Pattern { pattern, value, .. })
                        if self.input.facts.only_read() =>
                    {
                        self.pattern_variables(*pattern, *value, &mut vars)?;
                    }
                    Some(ForInit::Pattern { .. }) => return refuse("pattern"),
                }
                let vars = self.body.add_list(&vars);
                let condition = match condition {
                    Some(e) => Some(self.condition(*e)?),
                    None => None,
                };
                // As the source: the body before the updates.
                let body = self.loop_body(*body)?;
                let mut out = Vec::with_capacity(updates.len());
                for &u in updates.iter() {
                    out.push(self.effect(u)?);
                }
                Stmt::For {
                    vars,
                    condition,
                    updates: self.body.add_list(&out),
                    body,
                }
            }
            _ => return refuse("loop"),
        })
    }

    /// The iterable of a `for`-in, and whether its elements are `dynamic`.
    fn iterable(&mut self, e: ast::ExprId) -> Lowered<(ExprId, bool)> {
        let value = self.expr(e)?;
        if self.input.facts.only_read() {
            return Ok((value, false));
        }
        let ty = self.body.ty(value);
        if self.is_dynamic(ty) {
            let class = self
                .input
                .core
                .iterable_class
                .ok_or(Refusal("name not in the program"))?;
            let iterable = self
                .input
                .table
                .intern_lookup(Type::Interface {
                    class,
                    args: Box::new([self.input.core.dynamic_]),
                    nullable: false,
                })
                .ok_or(Refusal("type of a dynamic iterable"))?;
            return Ok((self.coerce(value, iterable), true));
        }
        match self.element_type(ty) {
            Some(ElementType::Is(t)) => Ok((value, self.is_dynamic(t))),
            Some(ElementType::Composite) => Ok((value, false)),
            None => refuse("for-in over something else"),
        }
    }

    fn for_in(&mut self, s: ast::StmtId, iterable: ExprId, dynamic: bool) -> Lowered<Stmt> {
        let StmtKind::ForIn {
            target,
            body,
            await_,
            ..
        } = &self.ast.stmt(s).kind
        else {
            return refuse("loop");
        };
        if self.input.facts.only_read() {
            let mut out = Vec::new();
            let var = self.for_target(target, &mut out)?;
            out.push(self.loop_body(*body)?);
            let body = self.body.add_list(&out);
            return Ok(Stmt::ForIn {
                var,
                iterable,
                body: self.body.add_stmt(Stmt::Block(body)),
                is_async: *await_,
            });
        }
        // The variable written, its type, and the one the source declares.
        let (written, ty, declared) = match target {
            ForInTarget::Declared {
                name,
                final_,
                const_: None,
                ..
            } => {
                let ty = self
                    .types
                    .local_type(name.span.start)
                    .ok_or(Refusal("local without type"))?;
                let mut flags = VarFlags::default();
                if *final_ {
                    flags.set(VarFlags::FINAL);
                }
                let var = self.declare(*name, ty, VarKind::Local, flags);
                if !dynamic || self.is_top(ty) {
                    let body = self.loop_body(*body)?;
                    return Ok(Stmt::ForIn {
                        var,
                        iterable,
                        body,
                        is_async: false,
                    });
                }
                (var, ty, true)
            }
            ForInTarget::Expression(e) => match (&self.ast.expr(*e).kind, self.resolved(*e)) {
                (
                    ExprKind::Identifier(name),
                    Some(Resolved::Local(_) | Resolved::Parameter { .. }),
                ) => {
                    let var = self.lookup(name.sym)?;
                    self.body.vars[var.index()].flags.set(VarFlags::ASSIGNED);
                    (var, self.body.var(var).ty, false)
                }
                _ => return refuse("for-in over a member"),
            },
            ForInTarget::Pattern { .. } => return refuse("pattern"),
            ForInTarget::Declared { .. } => return refuse("for-in variable"),
        };
        // The element goes to a variable of its own, and from it, checked when
        // it is `dynamic`, to the one of the source.
        let from = if dynamic {
            self.input.core.dynamic_
        } else {
            ty
        };
        let offset = self.body.offsets[iterable.index()];
        let mut flags = VarFlags::FINAL;
        flags.set(VarFlags::IN_LOOP);
        let element = self.body.add_var(Var {
            name: None,
            ty: from,
            kind: VarKind::Synthetic,
            flags,
            function: self.function,
            default: None,
            offset,
        });
        let value = self.read(element, from, offset);
        let value = self.coerce(value, ty);
        let first = if declared {
            Stmt::Variable {
                var: written,
                value: Some(value),
            }
        } else {
            let set = Expr::VariableSet {
                var: written,
                value,
            };
            let ty = self.body.ty(value);
            Stmt::Expression(self.body.add_expr(set, ty, offset))
        };
        let first = self.body.add_stmt(first);
        let body = self.loop_body(*body)?;
        let both = self.body.add_list(&[first, body]);
        Ok(Stmt::ForIn {
            var: element,
            iterable,
            body: self.body.add_stmt(Stmt::Block(both)),
            is_async: false,
        })
    }

    // --- Functions ----------------------------------------------------------

    fn local_function(&mut self, f: ast::FunctionId) -> Lowered<Stmt> {
        let name = self
            .ast
            .function(f)
            .name
            .ok_or(Refusal("local function without name"))?;
        let ty = self
            .types
            .local_type(name.span.start)
            .ok_or(Refusal("local without type"))?;
        // It may call itself.
        let var = self.declare(name, ty, VarKind::LocalFunction, VarFlags::FINAL);
        let function = self.closure(f, ty)?;
        Ok(Stmt::Function { var, function })
    }

    /// A closure or local function of static type `ty`.
    pub(super) fn closure(&mut self, f: ast::FunctionId, ty: TypeId) -> Lowered<FuncId> {
        let source = self.ast.function(f);
        let is_plain = source.modifier == ast::AsyncModifier::None;
        if !is_plain && !self.input.facts.only_read() {
            return refuse("async or generator");
        }
        let Type::Function {
            ret, type_params, ..
        } = self.get(ty)
        else {
            return refuse("closure without type");
        };
        let id = FuncId(self.body.functions.len() as u32);
        self.body.functions.push(Function {
            parent: Some(self.function),
            source: Some(f),
            modifier: source.modifier,
            positional: List::EMPTY,
            required: 0,
            named: List::EMPTY,
            generic: !type_params.is_empty(),
            return_type: *ret,
            emitted_type: if is_plain { *ret } else { self.emitted(*ret) },
            body: None,
            uses_this: false,
        });
        let outer = (
            std::mem::replace(&mut self.function, id),
            std::mem::replace(
                &mut self.return_type,
                if is_plain {
                    *ret
                } else {
                    self.input.core.dynamic_
                },
            ),
            std::mem::replace(&mut self.uses_this, false),
            std::mem::replace(&mut self.loops, 0),
            std::mem::replace(&mut self.catches, 0),
        );
        let targets = std::mem::take(&mut self.targets);
        let guards = std::mem::take(&mut self.guards);
        let body = self.scoped(|l| {
            l.closure_parameters(source.parameters.as_deref().unwrap_or(&[]))?;
            l.function_body(&source.body)
        })?;
        self.targets = targets;
        self.guards = guards;
        let uses_this = self.uses_this;
        let function = &mut self.body.functions[id.index()];
        function.body = Some(body);
        function.uses_this = uses_this;
        (
            self.function,
            self.return_type,
            self.uses_this,
            self.loops,
            self.catches,
        ) = outer;
        self.uses_this |= uses_this;
        Ok(id)
    }

    // --- try ----------------------------------------------------------------

    fn a_try(
        &mut self,
        body: ast::StmtId,
        catches: &'a [ast::CatchClause],
        finally: Option<ast::StmtId>,
    ) -> Lowered<TryId> {
        let body = self.inner(body)?;
        let mut list = Vec::with_capacity(catches.len());
        for c in catches {
            let guard = match c.on_type {
                Some(t) => self.annotation(t)?,
                None => self.input.core.dynamic_,
            };
            self.catches += 1;
            let clause = self.scoped(|l| {
                let mut variable = |name: Option<ast::Name>| {
                    let Some(name) = name else { return Ok(None) };
                    let ty = l
                        .types
                        .local_type(name.span.start)
                        .ok_or(Refusal("local without type"))?;
                    let var = l.declare(name, ty, VarKind::Catch, VarFlags::FINAL);
                    Ok(Some(var))
                };
                let exception = variable(c.exception)?;
                let stack_trace = variable(c.stack_trace)?;
                Ok(Catch {
                    guard,
                    exception,
                    stack_trace,
                    body: l.inner(c.body)?,
                })
            });
            self.catches -= 1;
            list.push(clause?);
        }
        let finally = match finally {
            Some(s) => Some(self.inner(s)?),
            None => None,
        };
        let catches = self.body.add_list(&list);
        Ok(self.body.add_try(Try {
            body,
            catches,
            finally,
        }))
    }

    // --- switch -------------------------------------------------------------

    /// A `switch` over constants whose `==` is that of the primitives: the
    /// others are chains of tests in the CFE.
    fn a_switch(
        &mut self,
        value: ast::ExprId,
        source: &'a [ast::SwitchCase],
        names: Vec<SymbolId>,
    ) -> Lowered<StmtId> {
        if self.input.facts.only_read() {
            return self.switch_statement(value, source, names);
        }
        let value = self.expr(value)?;
        let core = self.input.core;
        let primitive = match self.get(self.body.ty(value)) {
            Type::Interface { class, .. } => {
                [core.int_class, core.string_class, core.bool_class].contains(&Some(*class))
                    || self.input.program.class(*class).kind == ClassKind::Enum
            }
            _ => false,
        };
        if !primitive {
            return refuse("switch on objects");
        }
        self.targets.push(Target {
            names,
            breakable: true,
            leave: (self.body.add_label(), false),
            next: None,
        });
        let mut cases = Vec::with_capacity(source.len());
        let (mut values, mut is_default) = (Vec::new(), false);
        for (i, c) in source.iter().enumerate() {
            if !c.labels.is_empty() {
                return refuse("switch with labels");
            }
            match (c.pattern, c.guard) {
                (None, None) => is_default = true,
                (Some(p), None) => match &self.ast.pattern(p).kind {
                    ast::PatternKind::Constant(e) => {
                        let e = *e;
                        let ty = self.type_of(e)?;
                        values.push(self.constant(ConstValue::Opaque, Some(e), ty));
                    }
                    _ => return refuse("pattern"),
                },
                (_, Some(_)) => return refuse("pattern"),
            }
            // `case a: case b: …` share the body of the last one.
            if c.body.is_empty() && i + 1 < source.len() {
                continue;
            }
            let body = self.scoped(|l| l.stmts(&c.body))?;
            let body = self.body.add_stmt(Stmt::Block(body));
            cases.push(Case {
                values: self.body.add_list(&values),
                is_default,
                body,
            });
            values.clear();
            is_default = false;
        }
        let target = self.targets.pop().expect("pushed above");
        let cases = self.body.add_list(&cases);
        let switch = self.body.add_switch(Switch {
            value,
            cases,
            exhaustive: false,
        });
        let stmt = self.body.add_stmt(Stmt::Switch(switch));
        Ok(self.labeled(target.leave, stmt))
    }
}
