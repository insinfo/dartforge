//! The forms that only a reader of bodies sees ([`Facts::only_read`]): patterns,
//! a `switch` on objects or as an expression, type literals, and what a
//! collection has besides plain elements.
//!
//! These bodies are never written. What runs, and in which order, is not kept:
//! only which value goes where, and with which types. What a pattern takes out of
//! a value is an unknown constant of the matched type.

use super::*;
use crate::kernel::{Access, AsFlags};
use dartforge_frontend::ast::{ListPatternElement, PatternId, PatternKind};

impl<'a> Lower<'a> {
    /// Some value of type `ty`.
    pub(super) fn unknown(&mut self, ty: TypeId) -> ExprId {
        self.constant(ConstValue::Opaque, None, ty)
    }

    fn run(&mut self, value: ExprId, out: &mut Vec<StmtId>) {
        out.push(self.body.add_stmt(Stmt::Expression(value)));
    }

    /// `value` goes to a place of type `ty`.
    fn goes(&mut self, value: ExprId, ty: TypeId, out: &mut Vec<StmtId>) {
        let (flags, offset) = (AsFlags::UNCHECKED, self.body.offsets[value.index()]);
        let to = self
            .body
            .add_expr(Expr::As { value, ty, flags }, ty, offset);
        self.run(to, out);
    }

    fn block(&mut self, list: &[StmtId]) -> StmtId {
        let list = self.body.add_list(list);
        self.body.add_stmt(Stmt::Block(list))
    }

    // --- Patterns -----------------------------------------------------------

    fn matched(&self, p: PatternId) -> Lowered<TypeId> {
        (self.types.matched_types.get(&p).copied()).ok_or(Refusal("pattern without type"))
    }

    /// The variables of `p`, declared in this scope, or written by a pattern
    /// assignment, and where the parts of the matched value go.
    pub(super) fn pattern(
        &mut self,
        p: PatternId,
        assigns: bool,
        out: &mut Vec<StmtId>,
    ) -> Lowered<()> {
        let matched = self.matched(p)?;
        let dynamic = self.input.core.dynamic_;
        let required = self.types.pattern_types.get(&p).copied();
        let from = self.unknown(matched);
        match &self.ast.pattern(p).kind {
            PatternKind::Wildcard { .. } => {}
            // `case limit:`, whose `==` gets the value.
            PatternKind::Variable { .. } if self.types.pattern_names.contains_key(&p) => {
                self.goes(from, dynamic, out);
            }
            PatternKind::Variable { name, .. } if assigns => {
                let var = self.lookup(name.sym)?;
                self.body.vars[var.index()].flags.set(VarFlags::ASSIGNED);
                let set = Expr::VariableSet { var, value: from };
                let set = self.body.add_expr(set, matched, name.span.start as u32);
                self.run(set, out);
            }
            PatternKind::Variable { name, .. } => {
                let ty = required.or_else(|| self.types.local_type(name.span.start));
                let ty = ty.ok_or(Refusal("local without type"))?;
                let var = self.declare(*name, ty, VarKind::Local, VarFlags::default());
                let value = Some(from);
                out.push(self.body.add_stmt(Stmt::Variable { var, value }));
            }
            PatternKind::Constant(e) | PatternKind::Relational { value: e, .. } => {
                let value = self.expr(*e)?;
                self.goes(value, dynamic, out);
                self.goes(from, dynamic, out);
            }
            PatternKind::Or(a, b) | PatternKind::And(a, b) => {
                self.pattern(*a, assigns, out)?;
                self.pattern(*b, assigns, out)?;
            }
            PatternKind::NullCheck(q)
            | PatternKind::NullAssert(q)
            | PatternKind::Parenthesized(q) => self.pattern(*q, assigns, out)?,
            PatternKind::Cast { pattern, ty } => {
                let ty = self.annotation(*ty)?;
                self.goes(from, ty, out);
                self.pattern(*pattern, assigns, out)?;
            }
            PatternKind::List { elements, .. } => {
                self.goes(from, required.unwrap_or(dynamic), out);
                for x in elements {
                    if let ListPatternElement::Pattern(q) | ListPatternElement::Rest(Some(q)) = x {
                        self.pattern(*q, assigns, out)?;
                    }
                }
            }
            PatternKind::Map { entries, .. } => {
                self.goes(from, required.unwrap_or(dynamic), out);
                for x in entries {
                    let key = self.expr(x.key)?;
                    self.goes(key, dynamic, out);
                    self.pattern(x.value, assigns, out)?;
                }
            }
            PatternKind::Record { fields } => {
                for f in fields {
                    self.pattern(f.pattern, assigns, out)?;
                }
            }
            PatternKind::Object { ty, fields } => {
                let ty = self.annotation(*ty)?;
                self.goes(from, ty, out);
                for f in fields {
                    self.property_of(ty, f, out)?;
                    self.pattern(f.pattern, assigns, out)?;
                }
            }
        }
        Ok(())
    }

    /// The member that a field of an object pattern reads of a value of type
    /// `ty`: the matched type of the field is the one of the member.
    fn property_of(
        &mut self,
        ty: TypeId,
        f: &ast::PatternField,
        out: &mut Vec<StmtId>,
    ) -> Lowered<()> {
        let of = self.matched(f.pattern)?;
        let receiver = self.unknown(ty);
        let offset = f.span.start as u32;
        match self.types.field_elements.get(&f.pattern) {
            Some(Resolved::Member { member, .. }) => {
                if let Member::Function(target) = self.member(*member)
                    && self.kind_of(target) == ElementKind::Function
                {
                    let kind = Access::Instance;
                    let tear = Expr::InstanceTearOff {
                        receiver,
                        target,
                        kind,
                    };
                    let tear = self.body.add_expr(tear, of, offset);
                    self.run(tear, out);
                }
                Ok(())
            }
            Some(&Resolved::ExtensionMember { member, .. }) => {
                if self.kind_of(member) != ElementKind::Getter {
                    return refuse("extension tear-off");
                }
                self.goes(receiver, self.input.core.dynamic_, out);
                Ok(())
            }
            _ => {
                let name = f.name.or_else(|| self.inferred_name(f.pattern));
                let name = name.ok_or(Refusal("no name"))?.sym;
                let kind = DynamicKind::Dynamic;
                let get = Expr::DynamicGet {
                    receiver,
                    name,
                    kind,
                };
                let get = self.body.add_expr(get, of, offset);
                self.run(get, out);
                Ok(())
            }
        }
    }

    /// The name of the field `:x`, `:x?`, `:x!`, `:x as T`.
    fn inferred_name(&self, p: PatternId) -> Option<ast::Name> {
        match &self.ast.pattern(p).kind {
            PatternKind::Variable { name, .. } => Some(*name),
            PatternKind::NullCheck(q)
            | PatternKind::NullAssert(q)
            | PatternKind::Parenthesized(q)
            | PatternKind::Cast { pattern: q, .. } => self.inferred_name(*q),
            _ => None,
        }
    }

    fn guard(&mut self, guard: Option<ast::ExprId>, out: &mut Vec<StmtId>) -> Lowered<()> {
        if let Some(e) = guard {
            let value = self.condition(e)?;
            self.run(value, out);
        }
        Ok(())
    }

    /// `var (a, b) = value;`
    pub(super) fn pattern_variables(
        &mut self,
        p: PatternId,
        value: ast::ExprId,
        out: &mut Vec<StmtId>,
    ) -> Lowered<()> {
        let value = self.expr(value)?;
        self.run(value, out);
        self.pattern(p, false, out)
    }

    /// `(a, b) = value`
    pub(super) fn pattern_assignment(
        &mut self,
        e: ast::ExprId,
        p: PatternId,
        value: ast::ExprId,
    ) -> Lowered<ExprId> {
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let value = self.expr(value)?;
        let mut stmts = Vec::new();
        self.pattern(p, true, &mut stmts)?;
        let stmts = self.body.add_list(&stmts);
        Ok(self.body.add_expr(Expr::Block { stmts, value }, ty, offset))
    }

    /// `if (value case p when guard) then else otherwise`
    pub(super) fn if_case(
        &mut self,
        (value, p, guard): (ast::ExprId, PatternId, Option<ast::ExprId>),
        then: ast::StmtId,
        otherwise: Option<ast::StmtId>,
    ) -> Lowered<Stmt> {
        let value = self.expr(value)?;
        // It does not see the variables of the pattern.
        let otherwise = otherwise.map(|s| self.inner(s)).transpose()?;
        let mut out = Vec::new();
        self.run(value, &mut out);
        self.scoped(|l| {
            l.pattern(p, false, &mut out)?;
            l.guard(guard, &mut out)?;
            out.push(l.inner(then)?);
            Ok(())
        })?;
        out.extend(otherwise);
        Ok(Stmt::Block(self.body.add_list(&out)))
    }

    // --- switch -------------------------------------------------------------

    pub(super) fn switch_expression(
        &mut self,
        e: ast::ExprId,
        value: ast::ExprId,
        cases: &'a [ast::SwitchExprCase],
    ) -> Lowered<ExprId> {
        let (ty, offset) = (self.type_of(e)?, self.at(e));
        let value = self.expr(value)?;
        let mut stmts = Vec::with_capacity(cases.len() + 1);
        self.run(value, &mut stmts);
        for c in cases {
            let mut out = Vec::new();
            self.scoped(|l| {
                l.pattern(c.pattern, false, &mut out)?;
                l.guard(c.guard, &mut out)?;
                let body = l.coerced(c.body, ty)?;
                l.goes(body, ty, &mut out);
                Ok(())
            })?;
            stmts.push(self.block(&out));
        }
        let stmts = self.body.add_list(&stmts);
        let value = self.unknown(ty);
        Ok(self.body.add_expr(Expr::Block { stmts, value }, ty, offset))
    }

    /// Any `switch`.
    pub(super) fn switch_statement(
        &mut self,
        value: ast::ExprId,
        cases: &'a [ast::SwitchCase],
        names: Vec<SymbolId>,
    ) -> Lowered<StmtId> {
        let value = self.expr(value)?;
        let mut stmts = Vec::new();
        self.run(value, &mut stmts);
        // `continue name;` goes to a case.
        let label = (self.body.add_label(), false);
        self.targets.push(Target {
            names: cases
                .iter()
                .flat_map(|c| &c.labels)
                .map(|n| n.sym)
                .collect(),
            breakable: false,
            leave: label,
            next: Some(label),
        });
        let leave = (self.body.add_label(), false);
        self.targets.push(Target {
            names,
            breakable: true,
            leave,
            next: None,
        });
        let mut rest = cases;
        while !rest.is_empty() {
            // `case a: case b: …` share the body of the last one.
            let last = rest.iter().position(|c| !c.body.is_empty());
            let (group, tail) = rest.split_at(last.map_or(rest.len(), |n| n + 1));
            rest = tail;
            let mut out = Vec::new();
            self.scoped(|l| {
                for c in group {
                    if let Some(p) = c.pattern {
                        l.pattern(p, false, &mut out)?;
                    }
                    l.guard(c.guard, &mut out)?;
                }
                let body = l.stmts(&group[group.len() - 1].body)?;
                out.push(l.body.add_stmt(Stmt::Block(body)));
                Ok(())
            })?;
            stmts.push(self.block(&out));
        }
        self.targets.truncate(self.targets.len() - 2);
        Ok(self.block(&stmts))
    }

    // --- Types --------------------------------------------------------------

    /// `C<int>` as a value, or `f<int>` of a generic function `f`.
    pub(super) fn type_arguments_of(
        &mut self,
        e: ast::ExprId,
        target: ast::ExprId,
        types: &[ast::TypeId],
    ) -> Lowered<ExprId> {
        let ty = self.type_of(e)?;
        if let Some(Resolved::Element(Element::Class(_) | Element::Typedef(_))) =
            self.resolved(target)
        {
            return Ok(self.unknown(ty));
        }
        let function = self.expr(target)?;
        let types = (types.iter().map(|&t| self.annotation(t))).collect::<Lowered<Vec<_>>>()?;
        let types = self.body.add_list(&types);
        let offset = self.at(e);
        let instantiation = Expr::Instantiation { function, types };
        Ok(self.body.add_expr(instantiation, ty, offset))
    }

    // --- Collections --------------------------------------------------------

    /// Any literal of type `ty`: a list or a set of `item`, a map of `item` to
    /// `value`.
    pub(super) fn elements(
        &mut self,
        elements: &'a [CollectionElement],
        ty: TypeId,
        item: TypeId,
        value: Option<TypeId>,
        offset: u32,
    ) -> Lowered<ExprId> {
        let mut out = Vec::new();
        for x in elements {
            self.element_of(x, (ty, item, value), &mut out)?;
        }
        let stmts = self.body.add_list(&out);
        let value = self.unknown(ty);
        Ok(self.body.add_expr(Expr::Block { stmts, value }, ty, offset))
    }

    fn element_of(
        &mut self,
        x: &'a CollectionElement,
        of: (TypeId, TypeId, Option<TypeId>),
        out: &mut Vec<StmtId>,
    ) -> Lowered<()> {
        let (ty, item, value) = of;
        match x {
            CollectionElement::Expression(e) | CollectionElement::NullAwareExpression(e) => {
                let e = self.expr(*e)?;
                self.goes(e, item, out);
            }
            CollectionElement::MapEntry { key, value: v, .. } => {
                let key = self.expr(*key)?;
                self.goes(key, item, out);
                let v = self.expr(*v)?;
                self.goes(v, value.unwrap_or(item), out);
            }
            CollectionElement::Spread { value: e, .. } => {
                let e = self.expr(*e)?;
                if value.is_some() {
                    self.goes(e, ty, out);
                } else {
                    let each = self.unknown(item);
                    let var = self.synthetic(each);
                    let body = self.body.add_stmt(Stmt::Empty);
                    out.push(self.body.add_stmt(Stmt::ForIn {
                        var,
                        iterable: e,
                        body,
                        is_async: false,
                    }));
                }
            }
            CollectionElement::If {
                condition,
                case_pattern,
                guard,
                then,
                else_,
            } => {
                let condition = self.expr(*condition)?;
                self.run(condition, out);
                if let Some(x) = else_ {
                    self.element_of(x, of, out)?;
                }
                self.scoped(|l| {
                    if let Some(p) = case_pattern {
                        l.pattern(*p, false, out)?;
                    }
                    l.guard(*guard, out)?;
                    l.element_of(then, of, out)
                })?;
            }
            CollectionElement::For {
                init,
                condition,
                updates,
                body,
                ..
            } => self.scoped(|l| {
                match init {
                    None => {}
                    Some(ForInit::Expression(e)) => {
                        let value = l.effect(*e)?;
                        l.run(value, out);
                    }
                    Some(ForInit::Variables(list)) => l.variables(list, out)?,
                    Some(ForInit::Pattern { pattern, value, .. }) => {
                        l.pattern_variables(*pattern, *value, out)?;
                    }
                }
                l.guard(*condition, out)?;
                for &u in updates {
                    let value = l.effect(u)?;
                    l.run(value, out);
                }
                l.element_of(body, of, out)
            })?,
            CollectionElement::ForIn {
                await_,
                target,
                iterable,
                body,
            } => {
                let iterable = self.expr(*iterable)?;
                self.scoped(|l| {
                    let mut inner = Vec::new();
                    let var = l.for_target(target, &mut inner)?;
                    l.element_of(body, of, &mut inner)?;
                    let body = l.block(&inner);
                    out.push(l.body.add_stmt(Stmt::ForIn {
                        var,
                        iterable,
                        body,
                        is_async: *await_,
                    }));
                    Ok(())
                })?;
            }
        }
        Ok(())
    }

    /// The variable that a `for`-in gives each element to.
    pub(super) fn for_target(
        &mut self,
        target: &'a ForInTarget,
        out: &mut Vec<StmtId>,
    ) -> Lowered<VarId> {
        match target {
            ForInTarget::Declared { name, .. } => {
                let ty = self.types.local_type(name.span.start);
                let ty = ty.ok_or(Refusal("local without type"))?;
                Ok(self.declare(*name, ty, VarKind::Local, VarFlags::default()))
            }
            ForInTarget::Pattern { pattern, .. } => {
                let ty = self.matched(*pattern)?;
                let each = self.unknown(ty);
                let var = self.synthetic(each);
                self.pattern(*pattern, false, out)?;
                Ok(var)
            }
            ForInTarget::Expression(e) => match (&self.ast.expr(*e).kind, self.resolved(*e)) {
                (
                    ExprKind::Identifier(name),
                    Some(Resolved::Local(_) | Resolved::Parameter { .. }),
                ) => {
                    let var = self.lookup(name.sym)?;
                    self.body.vars[var.index()].flags.set(VarFlags::ASSIGNED);
                    Ok(var)
                }
                _ => refuse("for-in over a member"),
            },
        }
    }
}
