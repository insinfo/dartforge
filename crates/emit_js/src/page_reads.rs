//! Loops over a list of the browser whose body only reads the page.
//!
//! A `NodeList` is live: a loop over it reads the length again at each step, and a
//! `for`-`in` compares it. dart2js leaves the length out of the loop when nothing in it
//! has an effect (`GlobalValueNumberer` of `ssa/optimize.dart`): there a native getter
//! has none, and a native method, a native setter and any Dart member have. The list
//! here is closed: what it does not name keeps the length in the loop.
//!
//! None of these runs code of the program: a local, a literal, an operator of numbers,
//! strings or booleans, a type test and a native getter of the web libraries. A callback
//! of a custom element runs at the end of an operation that changes the document, and
//! no getter is one; one of a `MutationObserver` waits for the end of the script. A
//! script may put its own getter in a prototype of the browser; then the loop reads
//! past the end of the list, as the one of dart2js does.

use crate::body::FnEmitter;
use crate::ty::Ty;
use dartforge_elements::model::FunctionKind;
use dartforge_frontend::ast::{
    self, AssignOp, BinaryOp, ExprId, ExprKind, StmtId, StmtKind, UnaryOp,
};
use dartforge_intern::SymbolId;
use dartforge_types::resolved::Resolved;

impl FnEmitter<'_, '_> {
    /// The list and the counter of `for (var i = 0; i < nodes.length; i++)`, where
    /// `nodes` is a final local with a list of the browser, `body` only reads the page
    /// and nothing but the update writes `i`: the length is read once, and `nodes[i]`
    /// is in range.
    pub(crate) fn page_walk(
        &self,
        init: &Option<ast::ForInit>,
        condition: Option<ExprId>,
        updates: &[ExprId],
        body: StmtId,
    ) -> Option<(SymbolId, SymbolId)> {
        if !self.ctx.finds_native_classes() {
            return None;
        }
        let Some(ast::ForInit::Variables(list)) = init else {
            return None;
        };
        let [variable] = list.variables.as_ref() else {
            return None;
        };
        let index = variable.name.sym;
        let counts = |e: ExprId| self.counter_decimal(e, Some(0)) || self.counter_decimal(e, None);
        if list.late
            || !self
                .lookup_local(index)
                .is_some_and(|l| self.ctx.is_int(&l.ty))
            || !variable.initializer.is_some_and(counts)
        {
            return None;
        }
        let ExprKind::Binary {
            op: BinaryOp::Lt,
            left,
            right,
        } = self.expr(condition?).kind
        else {
            return None;
        };
        let ExprKind::Property {
            target,
            name,
            null_aware: false,
        } = self.expr(right).kind
        else {
            return None;
        };
        let ExprKind::Identifier(nodes) = self.expr(target).kind else {
            return None;
        };
        if !self.counter_name(left, index)
            || !self.plain_local(target, nodes.sym)
            || self.name(name.sym) != "length"
            || self.host_list_value(target).is_none()
        {
            return None;
        }
        let [update] = updates else { return None };
        let steps = match self.expr(*update).kind {
            ExprKind::Unary {
                op: UnaryOp::PrefixInc | UnaryOp::PostfixInc,
                operand,
            } => self.counter_name(operand, index),
            ExprKind::Assign {
                op: AssignOp::Compound(BinaryOp::Add),
                target,
                value,
            } => self.counter_name(target, index) && counts(value),
            _ => false,
        };
        (steps && self.page_reads(body, &[index, nodes.sym])).then_some((nodes.sym, index))
    }

    /// Whether the statement `s` only reads the page, and declares and writes none of
    /// `kept`. It is asked before the names that `s` declares are in scope, so one that
    /// hides a local of the function is refused: the answers below would be about that
    /// local.
    pub(crate) fn page_reads(&self, s: StmtId, kept: &[SymbolId]) -> bool {
        let expr = |e: ExprId| self.page_read(e, kept);
        let optional = |e: &Option<ExprId>| e.is_none_or(expr);
        let new_name = |name: SymbolId| !kept.contains(&name) && self.lookup_local(name).is_none();
        let declares = |list: &ast::VariableList| {
            !list.late
                && (list.variables.iter()).all(|v| new_name(v.name.sym) && optional(&v.initializer))
        };
        match &self.ast().stmt(s).kind {
            StmtKind::Empty | StmtKind::Break(_) | StmtKind::Continue(_) => true,
            StmtKind::Block(all) => all.iter().all(|s| self.page_reads(*s, kept)),
            StmtKind::Labeled { body, .. } => self.page_reads(*body, kept),
            StmtKind::Expression(e) => expr(*e),
            StmtKind::Return(e) => optional(e),
            StmtKind::Variables(list) => declares(list),
            StmtKind::If {
                condition,
                case_pattern: None,
                then,
                else_,
                ..
            } => {
                expr(*condition)
                    && self.page_reads(*then, kept)
                    && else_.is_none_or(|s| self.page_reads(s, kept))
            }
            StmtKind::While { condition, body } | StmtKind::DoWhile { body, condition } => {
                expr(*condition) && self.page_reads(*body, kept)
            }
            StmtKind::For {
                await_: false,
                init,
                condition,
                updates,
                body,
            } => {
                let begins = match init {
                    None => true,
                    Some(ast::ForInit::Variables(list)) => declares(list),
                    Some(ast::ForInit::Expression(e)) => expr(*e),
                    Some(ast::ForInit::Pattern { .. }) => false,
                };
                begins
                    && optional(condition)
                    && updates.iter().all(|e| expr(*e))
                    && self.page_reads(*body, kept)
            }
            StmtKind::ForIn {
                await_: false,
                target: ast::ForInTarget::Declared { name, .. },
                iterable,
                body,
            } => {
                new_name(name.sym)
                    && self.host_list_value(*iterable).is_some()
                    && expr(*iterable)
                    && self.page_reads(*body, kept)
            }
            _ => false,
        }
    }

    /// The same for an expression.
    fn page_read(&self, e: ExprId, kept: &[SymbolId]) -> bool {
        let read = |e: ExprId| self.page_read(e, kept);
        // The operator, or the `length`, is the one of a number, a string or a boolean.
        // The type of the value does not tell: the one of an extension type is the type
        // that it represents.
        let primitive = || {
            matches!(self.common_resolution(e), Some(Resolved::Member { class, .. })
                if self.ctx.is_js_primitive(&Ty::iface(*class)))
        };
        match &self.expr(e).kind {
            ExprKind::Identifier(n) => self.plain_local(e, n.sym),
            ExprKind::Parenthesized(x)
            | ExprKind::Is { value: x, .. }
            | ExprKind::As { value: x, .. }
            | ExprKind::Unary {
                op: UnaryOp::Not | UnaryOp::NullAssert,
                operand: x,
            } => read(*x),
            ExprKind::Unary { op, operand } => match op {
                UnaryOp::Neg | UnaryOp::BitNot => read(*operand) && primitive(),
                UnaryOp::PrefixInc
                | UnaryOp::PostfixInc
                | UnaryOp::PrefixDec
                | UnaryOp::PostfixDec => self.writes_local(*operand, kept) && primitive(),
                _ => false,
            },
            ExprKind::Binary { op, left, right } => {
                read(*left)
                    && read(*right)
                    && match op {
                        BinaryOp::And | BinaryOp::Or | BinaryOp::IfNull => true,
                        BinaryOp::Eq | BinaryOp::NotEq => self.equals_runs_nothing(*left, *right),
                        BinaryOp::NotBinary => false,
                        _ => primitive(),
                    }
            }
            ExprKind::Conditional {
                condition,
                then,
                else_,
            } => read(*condition) && read(*then) && read(*else_),
            ExprKind::Assign { op, target, value } => {
                self.writes_local(*target, kept)
                    && read(*value)
                    && match op {
                        AssignOp::Assign => true,
                        AssignOp::Compound(BinaryOp::IfNull | BinaryOp::NotBinary) => false,
                        AssignOp::Compound(_) => primitive(),
                    }
            }
            ExprKind::Property {
                target,
                name,
                null_aware: false,
            } => {
                let name = self.name(name.sym);
                read(*target)
                    && (name == "length"
                        && (primitive() || self.host_list_value(*target).is_some())
                        || self.member_of_class(e)
                            && self.common_type(*target).is_some_and(|t| {
                                self.ctx.host_member(&t, name, false, self.lib).is_some_and(
                                    |(f, _)| {
                                        self.ctx.program.function(f).kind == FunctionKind::Getter
                                    },
                                )
                            }))
            }
            ExprKind::Index {
                target,
                index,
                null_aware: false,
            } => self.host_list_value(*target).is_some() && read(*target) && read(*index),
            _ => self.literal(e),
        }
    }

    /// Whether `e`, the name `sym`, is a local or a parameter, and not a `late` one: the
    /// first read of that one may run its initializer.
    fn plain_local(&self, e: ExprId, sym: SymbolId) -> bool {
        matches!(
            self.common_resolution(e),
            Some(Resolved::Local(_) | Resolved::Parameter { .. })
        ) && self
            .lookup_local(sym)
            .is_none_or(|l| l.lazy_init.is_none() && !l.late_check && l.late.is_none())
            && self.checked_read(e).is_none()
    }

    fn writes_local(&self, e: ExprId, kept: &[SymbolId]) -> bool {
        matches!(self.expr(e).kind, ExprKind::Identifier(n)
            if !kept.contains(&n.sym) && self.plain_local(e, n.sym))
    }

    /// `left == right` asks no class of the program: `left` is `null`, a primitive value
    /// or an object of the browser without an operator of its own, or `right` is `null`.
    fn equals_runs_nothing(&self, left: ExprId, right: ExprId) -> bool {
        matches!(self.expr(right).kind, ExprKind::Null)
            || self.common_type(left).is_some_and(|t| {
                let t = t.non_null();
                self.ctx.is_js_primitive(&t)
                    || matches!(&t, Ty::Iface { class, .. } if self.ctx.browser_identity(*class))
            })
    }
}
