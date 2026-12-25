//! List, set and map literals that are not constant.
//!
//! A literal with only plain elements is a literal node; from the first `if` or
//! spread on, the elements are added to it by statements in a block expression
//! (`collection_transformer`, `pkg/front_end/lib/src/type_inference`).

use super::*;

fn is_plain(x: &CollectionElement) -> bool {
    matches!(
        x,
        CollectionElement::Expression(_)
            | CollectionElement::MapEntry {
                null_aware_key: false,
                null_aware_value: false,
                ..
            }
    )
}

impl<'a> Lower<'a> {
    pub(super) fn set_or_map(
        &mut self,
        e: ast::ExprId,
        elements: &'a [CollectionElement],
    ) -> Lowered<ExprId> {
        let ty = self.type_of(e)?;
        let Type::Interface { class, args, .. } = self.get(ty) else {
            return refuse("set or map literal type");
        };
        let core = self.input.core;
        match args[..] {
            [element] if Some(*class) == core.set_class => {
                self.collection(elements, ty, element, false, self.at(e))
            }
            [key, value] if Some(*class) == core.map_class => {
                self.map(elements, ty, key, value, self.at(e))
            }
            _ => refuse("set or map literal type"),
        }
    }

    /// An element, key or value of a literal whose type argument is `ty`: the
    /// type recorded for it is the one that the context of a pattern gives in
    /// part, and then `ty` is `dynamic`.
    fn item(&mut self, e: ast::ExprId, ty: TypeId) -> Lowered<ExprId> {
        let to = self.types.parameter_types.get(&e).copied().unwrap_or(ty);
        self.coerced(e, to)
    }

    /// A list, or a set.
    pub(super) fn collection(
        &mut self,
        elements: &'a [CollectionElement],
        ty: TypeId,
        element: TypeId,
        list: bool,
        offset: u32,
    ) -> Lowered<ExprId> {
        if self.input.facts.only_read() && !elements.iter().all(is_plain) {
            return self.elements(elements, ty, element, None, offset);
        }
        let mut items = Vec::with_capacity(elements.len());
        let mut rest = elements;
        while let Some((CollectionElement::Expression(x), tail)) = rest.split_first() {
            items.push(self.item(*x, element)?);
            rest = tail;
        }
        let items = self.body.add_list(&items);
        let literal = if list {
            Expr::ListLiteral { element, items }
        } else {
            Expr::SetLiteral { element, items }
        };
        let literal = self.body.add_expr(literal, ty, offset);
        self.with_rest(literal, rest, |l, var, x| {
            l.add_element(x, var, ty, element, offset)
        })
    }

    fn map(
        &mut self,
        elements: &'a [CollectionElement],
        ty: TypeId,
        key: TypeId,
        value: TypeId,
        offset: u32,
    ) -> Lowered<ExprId> {
        if self.input.facts.only_read() && !elements.iter().all(is_plain) {
            return self.elements(elements, ty, key, Some(value), offset);
        }
        let mut entries = Vec::with_capacity(elements.len());
        for x in elements {
            let CollectionElement::MapEntry {
                key: k,
                value: v,
                null_aware_key: false,
                null_aware_value: false,
            } = x
            else {
                return refuse("map element");
            };
            let k = self.item(*k, key)?;
            entries.push((k, self.item(*v, value)?));
        }
        let entries = self.body.add_list(&entries);
        let literal = Expr::MapLiteral {
            key,
            value,
            entries,
        };
        Ok(self.body.add_expr(literal, ty, offset))
    }

    /// `let c = literal in { add(rest)…; c }`.
    fn with_rest(
        &mut self,
        literal: ExprId,
        rest: &'a [CollectionElement],
        mut add: impl FnMut(&mut Self, VarId, &'a CollectionElement) -> Lowered<StmtId>,
    ) -> Lowered<ExprId> {
        if rest.is_empty() {
            return Ok(literal);
        }
        let (ty, offset) = (self.body.ty(literal), self.body.offsets[literal.index()]);
        let var = self.synthetic(literal);
        let mut stmts = Vec::with_capacity(rest.len());
        for x in rest {
            stmts.push(add(self, var, x)?);
        }
        let stmts = self.body.add_list(&stmts);
        let value = self.read(var, ty, offset);
        let body = self.body.add_expr(Expr::Block { stmts, value }, ty, offset);
        let bound = Expr::Let {
            var,
            value: literal,
            body,
        };
        Ok(self.body.add_expr(bound, ty, offset))
    }

    fn add_element(
        &mut self,
        x: &'a CollectionElement,
        var: VarId,
        ty: TypeId,
        element: TypeId,
        offset: u32,
    ) -> Lowered<StmtId> {
        let (method, value) = match x {
            CollectionElement::Expression(x) => ("add", self.item(*x, element)?),
            CollectionElement::Spread { value, null_aware } => {
                let value = self.expr(*value)?;
                match self.element_type(self.body.ty(value)) {
                    // Each element of a `dynamic` one is checked.
                    Some(ElementType::Is(t)) if self.is_dynamic(t) && !self.is_top(element) => {
                        return refuse("spread of dynamic");
                    }
                    Some(_) => {}
                    None => return refuse("spread of dynamic"),
                }
                if *null_aware {
                    // `var s = value; if (s != null) c.addAll(s);`
                    let from = self.body.ty(value);
                    let s = self.synthetic(value);
                    let value = Some(value);
                    let declared = self.body.add_stmt(Stmt::Variable { var: s, value });
                    let read = self.read(s, from, offset);
                    let bool_ = self.input.core.bool_;
                    let null = self.body.add_expr(Expr::EqualsNull(read), bool_, offset);
                    let condition = self.body.add_expr(Expr::Not(null), bool_, offset);
                    let kept = self.read(s, self.non_null(from), offset);
                    let then = self.add_to(var, ty, "addAll", kept, offset)?;
                    let test = self.body.add_stmt(Stmt::If {
                        condition,
                        then,
                        otherwise: None,
                    });
                    let both = self.body.add_list(&[declared, test]);
                    return Ok(self.body.add_stmt(Stmt::Block(both)));
                }
                ("addAll", value)
            }
            CollectionElement::If {
                condition,
                case_pattern: None,
                then,
                else_,
                ..
            } => {
                let branch = |l: &mut Self, x: &'a CollectionElement| {
                    l.add_element(x, var, ty, element, offset)
                };
                let stmt = match self.input.facts.condition(self.unit, *condition) {
                    Some(true) => return branch(self, then),
                    Some(false) => match else_ {
                        Some(x) => return branch(self, x),
                        None => Stmt::Empty,
                    },
                    None => Stmt::If {
                        condition: self.condition(*condition)?,
                        then: branch(self, then)?,
                        otherwise: match else_ {
                            Some(x) => Some(branch(self, x)?),
                            None => None,
                        },
                    },
                };
                return Ok(self.body.add_stmt(stmt));
            }
            _ => return refuse("collection element"),
        };
        self.add_to(var, ty, method, value, offset)
    }

    fn add_to(
        &mut self,
        var: VarId,
        ty: TypeId,
        method: &str,
        value: ExprId,
        offset: u32,
    ) -> Lowered<StmtId> {
        let target = self.find_function(ty, self.symbol(method)?)?;
        let receiver = self.read(var, ty, offset);
        let void = self.input.core.void_;
        let call = self.invoke(receiver, target, &[value], void, offset)?;
        Ok(self.body.add_stmt(Stmt::Expression(call)))
    }
}
