//! The position the VM gives each call in a stack trace: the `fileOffset` that
//! front_end puts in the node, which here goes to the line tables and to the
//! symbolic stack trace (`FnBuilder::mark_position`).

use super::fn_builder::FnBuilder;
use crate::hir::Operand;
use dartforge_elements::model::{Element, FunctionElementId, FunctionKind};
use dartforge_frontend::ast::{
    self, AssignOp, BinaryOp, ExprId, ExprKind, ForInTarget, ForInit, PatternKind, StmtKind,
    UnaryOp,
};
use dartforge_types::resolved::{MemberRef, Resolved};
use std::collections::HashSet;

/// The first byte of `source` from `start` on that is not in a blank nor in a
/// comment.
fn after_trivia(source: &str, start: usize) -> usize {
    let s = source.as_bytes();
    let mut i = start;
    loop {
        match s.get(i..) {
            Some([b, ..]) if b.is_ascii_whitespace() => i += 1,
            Some([b'/', b'/', rest @ ..]) => {
                i += 2 + rest.iter().take_while(|&&b| b != b'\n').count();
            }
            Some([b'/', b'*', ..]) => {
                let mut depth = 0;
                while i < s.len() {
                    match &s[i..] {
                        [b'/', b'*', ..] => (depth, i) = (depth + 1, i + 2),
                        [b'*', b'/', ..] => (depth, i) = (depth - 1, i + 2),
                        _ => i += 1,
                    }
                    if depth == 0 {
                        break;
                    }
                }
            }
            _ => return i,
        }
    }
}

/// The offsets of the names of the `final` locals of a unit, except the `late` ones:
/// the variables whose read front_end takes for a pure expression.
pub(crate) fn final_locals(ast: &ast::Ast) -> HashSet<usize> {
    let mut names = HashSet::new();
    let mut patterns = Vec::new();
    for s in &ast.stmts {
        match &s.kind {
            StmtKind::Variables(l)
            | StmtKind::For {
                init: Some(ForInit::Variables(l)),
                ..
            } if l.final_ && !l.late => {
                names.extend(l.variables.iter().map(|v| v.name.span.start));
            }
            StmtKind::PatternVariables {
                final_: true,
                pattern,
                ..
            }
            | StmtKind::For {
                init:
                    Some(ForInit::Pattern {
                        final_: true,
                        pattern,
                        ..
                    }),
                ..
            }
            | StmtKind::ForIn {
                target:
                    ForInTarget::Pattern {
                        final_: true,
                        pattern,
                    },
                ..
            } => patterns.push(ast.pattern(*pattern).span),
            StmtKind::ForIn {
                target:
                    ForInTarget::Declared {
                        final_: true, name, ..
                    },
                ..
            } => {
                names.insert(name.span.start);
            }
            StmtKind::Try { catches, .. } => names.extend(
                (catches.iter().flat_map(|c| [&c.exception, &c.stack_trace]))
                    .flatten()
                    .map(|n| n.span.start),
            ),
            _ => {}
        }
    }
    // The patterns of a declaration are not nested in one another.
    patterns.sort_by_key(|p| p.start);
    for p in &ast.patterns {
        if let PatternKind::Variable { final_, name, .. } = &p.kind {
            let at = name.span.start;
            let before = patterns.partition_point(|p| p.start <= at);
            if *final_ || before > 0 && at < patterns[before - 1].end {
                names.insert(at);
            }
        }
    }
    let parameters = ast
        .functions
        .iter()
        .flat_map(|f| f.parameters.iter().flatten());
    names.extend(
        (parameters.filter(|p| p.final_))
            .filter_map(|p| p.name.as_ref())
            .map(|n| n.span.start),
    );
    names
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// `f` with the current position at byte `offset` of the current unit.
    pub(super) fn positioned<R>(&mut self, offset: usize, f: impl FnOnce(&mut Self) -> R) -> R {
        let previous = self.position;
        let ast = &self.ctx.program.unit(self.unit_id).ast;
        self.mark_position(ast, offset);
        let r = f(self);
        self.position = previous;
        r
    }

    /// `f`, which checks or converts the value of `e`, at the position of `e`
    /// ([`Self::value_position`]).
    pub(super) fn at_value<R>(&mut self, e: ExprId, f: impl FnOnce(&mut Self) -> R) -> R {
        if self.ctx.debug_info.is_none() {
            return f(self);
        }
        let ast = &self.ctx.program.unit(self.unit_id).ast;
        let offset = self.value_position(ast, e);
        self.positioned(offset, f)
    }

    /// The value of `e` as a condition: the check that a `dynamic` one is a `bool`
    /// has the position of `e`.
    pub(super) fn lower_condition(&mut self, ast: &ast::Ast, e: ExprId) -> Operand {
        let value = self.lower_expr(ast, e);
        self.at_value(e, |s| s.to_bool(value))
    }

    /// `f`, the call of the operator of the assignment in progress (`x op= e`,
    /// `x++`), at the position of the operator. From then on the position is that
    /// of the write.
    pub(super) fn at_assignment_operator<R>(
        &mut self,
        ast: &ast::Ast,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let Some(e) = self
            .active_compound
            .filter(|_| self.ctx.debug_info.is_some())
        else {
            return f(self);
        };
        let (target, operator, postfix) = match &ast.expr(e).kind {
            ExprKind::Assign { target, .. } => {
                (*target, self.after_expression(ast, *target), false)
            }
            ExprKind::Unary {
                op: UnaryOp::PostfixInc | UnaryOp::PostfixDec,
                operand,
            } => (*operand, self.after_expression(ast, *operand), true),
            ExprKind::Unary { operand, .. } => (*operand, ast.expr(e).span.start, false),
            _ => return f(self),
        };
        let r = self.positioned(operator, f);
        // The write has the position of the read, except that of `static++` and that
        // of `..field op= e` and `x.field op= e` with `x` a `final` local
        // (`StaticAccessGenerator.buildPostfixIncrement`, `buildCascadeExpression` and
        // `isPureExpression` of front_end).
        let cascade = matches!(&ast.expr(target).kind, ExprKind::Property { target, .. }
            if matches!(ast.expr(*target).kind, ExprKind::CascadeTarget));
        if if postfix {
            self.is_static_place(target)
        } else {
            matches!(ast.expr(e).kind, ExprKind::Assign { .. })
                && (cascade || self.has_pure_receiver(ast, target))
        } {
            self.mark_position(ast, operator);
        }
        r
    }

    /// `target` is a member, not of an extension, of a `final` local that is not
    /// `late`, or of `(this)`.
    fn has_pure_receiver(&self, ast: &ast::Ast, target: ExprId) -> bool {
        let ExprKind::Property {
            target: receiver,
            null_aware: false,
            ..
        } = &ast.expr(target).kind
        else {
            return false;
        };
        let extension = match self.ctx.get_resolved(self.unit_id, target) {
            Some(Resolved::ExtensionMember { .. }) => true,
            Some(Resolved::Member { class, .. }) => self.ctx.is_extension_type(*class),
            _ => false,
        };
        let mut inner = *receiver;
        while let ExprKind::Parenthesized(e) = &ast.expr(inner).kind {
            inner = *e;
        }
        !extension
            && match &ast.expr(inner).kind {
                ExprKind::This => inner != *receiver,
                ExprKind::Identifier(name) => (self.lookup_local(name.sym))
                    .and_then(|l| self.declared_at(name.sym, &l))
                    .is_some_and(|at| self.ctx.final_locals(self.unit_id).contains(&at)),
                _ => false,
            }
    }

    /// `target` names a top-level or a static variable, or its accessors.
    fn is_static_place(&self, target: ExprId) -> bool {
        let program = self.ctx.program;
        let function = |f: &FunctionElementId| program.functions[f.0 as usize].static_;
        match self.ctx.get_resolved(self.unit_id, target) {
            Some(Resolved::Element(_)) => true,
            Some(Resolved::Member { member, .. }) => match member {
                MemberRef::Variable(v) => program.variables[v.0 as usize].static_,
                MemberRef::Function(f) => function(f),
            },
            Some(Resolved::ExtensionMember { member, .. }) => function(member),
            _ => false,
        }
    }

    /// `f`, which converts the value `e` of `target ??= e`: at the position of `e`
    /// for an instance member, at that of the operator for a static or top-level
    /// one, and at that of the write for a local.
    pub(super) fn at_if_null_value<R>(
        &mut self,
        ast: &ast::Ast,
        e: ExprId,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let target = self.active_compound.and_then(|a| match &ast.expr(a).kind {
            ExprKind::Assign { target, .. } => Some(*target),
            _ => None,
        });
        match target.filter(|_| self.ctx.debug_info.is_some()) {
            Some(t) if self.is_static_place(t) => {
                let operator = self.after_expression(ast, t);
                self.positioned(operator, f)
            }
            Some(t)
                if matches!(&ast.expr(t).kind, ExprKind::Identifier(name)
                    if self.lookup_local(name.sym).is_some()) =>
            {
                f(self)
            }
            _ => self.at_value(e, f),
        }
    }

    /// `f`, which converts the value of the initializer `name = e` of a constructor,
    /// at the position of the `=`.
    pub(super) fn at_field_initializer<R>(
        &mut self,
        name: &ast::Name,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let source = &self.ctx.program.unit(self.unit_id).source;
        let equals = after_trivia(source, name.span.end);
        self.positioned(equals, f)
    }

    /// The offset the VM gives the expression in the stack trace (the `fileOffset` of
    /// front_end, `offsetForToken(selector.token)`): that of [`Self::call_position`]
    /// in a call; that of [`Self::place_position`] in a read and in a write; the
    /// operator in `a + b` and `e as T`; the name of the class in an instance
    /// creation; the start in `throw`, `await` and a unary operator. `None`: the
    /// expression calls nothing by itself, and the outer position stays. The source
    /// is that of the current unit (`mark_position` discards the position of another
    /// tree).
    pub(super) fn expression_position(&self, ast: &ast::Ast, expr_id: ExprId) -> Option<usize> {
        let e = ast.expr(expr_id);
        match &e.kind {
            ExprKind::Call { target, .. } => Some(self.call_position(ast, *target)),
            ExprKind::Property { .. } | ExprKind::Index { .. } | ExprKind::Identifier(_) => {
                Some(self.place_position(ast, expr_id))
            }
            ExprKind::Assign { target, .. } => Some(self.place_position(ast, *target)),
            ExprKind::Unary {
                op:
                    UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec,
                operand,
            } => Some(self.place_position(ast, *operand)),
            ExprKind::Binary { left, .. } | ExprKind::As { value: left, .. } => {
                Some(self.after_expression(ast, *left))
            }
            ExprKind::InstanceCreation { ty, .. } => Some(ast.ty(*ty).span.start),
            ExprKind::Throw(_)
            | ExprKind::Rethrow
            | ExprKind::Await(_)
            | ExprKind::Unary { .. } => Some(e.span.start),
            _ => None,
        }
    }

    /// The offset of the value of `e`, where its conversion to the type of its
    /// context fails: the position of the call or of the read that gives it; the `?`
    /// in `c ? a : b`; the operator in `x ??= a`, `o.x += a`, `x++` and `x!`; that of
    /// the receiver of the first `?.` in a chain that has one.
    fn value_position(&self, ast: &ast::Ast, e: ExprId) -> usize {
        let identifier = |e: ExprId| matches!(ast.expr(e).kind, ExprKind::Identifier(_));
        match &ast.expr(e).kind {
            ExprKind::Parenthesized(inner) => return self.value_position(ast, *inner),
            ExprKind::Conditional { condition, .. } => {
                return self.after_expression(ast, *condition);
            }
            ExprKind::Assign {
                op: AssignOp::Compound(op),
                target,
                ..
            } if *op == BinaryOp::IfNull || !identifier(*target) => {
                return self.after_expression(ast, *target);
            }
            ExprKind::Unary {
                op: UnaryOp::PostfixInc | UnaryOp::PostfixDec,
                operand,
            } => return self.after_expression(ast, *operand),
            ExprKind::Unary {
                op: UnaryOp::PrefixInc | UnaryOp::PrefixDec,
                operand,
            } if !identifier(*operand) => return ast.expr(e).span.start,
            _ => {}
        }
        if let Some(receiver) = Self::null_aware_receiver(ast, e) {
            return self.value_position(ast, receiver);
        }
        if let ExprKind::Unary {
            op: UnaryOp::NullAssert,
            operand,
        } = &ast.expr(e).kind
        {
            return self.after_expression(ast, *operand);
        }
        self.expression_position(ast, e)
            .unwrap_or(ast.expr(e).span.start)
    }

    /// The receiver of the first `?.` or `?[` of the chain that ends in `e`.
    fn null_aware_receiver(ast: &ast::Ast, e: ExprId) -> Option<ExprId> {
        let (mut link, mut receiver) = (e, None);
        loop {
            link = match &ast.expr(link).kind {
                ExprKind::Property {
                    target, null_aware, ..
                }
                | ExprKind::Index {
                    target, null_aware, ..
                } => {
                    if *null_aware {
                        receiver = Some(*target);
                    }
                    *target
                }
                ExprKind::Call { target, .. } => *target,
                ExprKind::Unary {
                    op: UnaryOp::NullAssert,
                    operand,
                } => *operand,
                _ => return receiver,
            }
        }
    }

    /// The offset of a read of `target`, or of a write to it: the name, or the `[`.
    fn place_position(&self, ast: &ast::Ast, target: ExprId) -> usize {
        match &ast.expr(target).kind {
            ExprKind::Property { name, .. } => name.span.start,
            ExprKind::Index {
                target, null_aware, ..
            } => self.after_expression(ast, *target) + usize::from(*null_aware),
            _ => ast.expr(target).span.start,
        }
    }

    /// The first token after `e`: the operator, or the `(`.
    fn after_expression(&self, ast: &ast::Ast, e: ExprId) -> usize {
        after_trivia(
            &self.ctx.program.unit(self.unit_id).source,
            ast.expr(e).span.end,
        )
    }

    /// The offset of the call of `target`: the name in `f()` and `o.m()`; what
    /// follows the name (the `(`, or the `<`) when it names a value that the call
    /// reads (`doInvocation` of front_end with `arguments.fileOffset`); the start of
    /// `this`; in `f()()`, the start of the selectors after `f()`, the `beginToken`
    /// of `parseArgumentOrIndexStar`.
    fn call_position(&self, ast: &ast::Ast, target: ExprId) -> usize {
        let e = ast.expr(target);
        match &e.kind {
            ExprKind::This => e.span.start,
            ExprKind::Identifier(name) | ExprKind::Property { name, .. }
                if !self.reads_called_value(ast, target) =>
            {
                name.span.start
            }
            ExprKind::Call { .. } => {
                let mut e = target;
                loop {
                    match &ast.expr(e).kind {
                        ExprKind::Call { target, .. }
                            if !matches!(
                                ast.expr(*target).kind,
                                ExprKind::Identifier(_) | ExprKind::Property { .. }
                            ) =>
                        {
                            e = *target;
                        }
                        ExprKind::Index { target, .. } => e = *target,
                        _ => return self.after_expression(ast, e),
                    }
                }
            }
            _ => self.after_expression(ast, target),
        }
    }

    /// `target`, a name that a call calls, is a variable, a getter or a field, and
    /// not a function. The getter of an extension or of an extension type is called
    /// by its name.
    fn reads_called_value(&self, ast: &ast::Ast, target: ExprId) -> bool {
        let getter = |f: FunctionElementId| {
            matches!(
                self.ctx.program.functions[f.0 as usize].kind,
                FunctionKind::Getter | FunctionKind::ImplicitAccessor
            )
        };
        if let ExprKind::Property { target, .. } = &ast.expr(target).kind
            && let Some(t) = self.ctx.get_type_raw(self.unit_id, *target)
            && matches!(
                self.ctx.table.get(t),
                dartforge_types::table::Type::Record { .. }
            )
        {
            return true;
        }
        match (
            self.ctx.get_resolved(self.unit_id, target),
            &ast.expr(target).kind,
        ) {
            (Some(Resolved::Parameter { .. }), _) => true,
            (None | Some(Resolved::Local(_)), ExprKind::Identifier(name)) => {
                self.lookup_local(name.sym).is_some_and(|l| !l.function)
            }
            (Some(Resolved::Element(Element::Variable(_))), _) => true,
            (Some(Resolved::Element(Element::Function(f))), _) => getter(*f),
            (Some(Resolved::Member { class, member, .. }), _) => match member {
                MemberRef::Variable(_) => true,
                MemberRef::Function(f) => getter(*f) && !self.ctx.is_extension_type(*class),
            },
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::after_trivia;

    #[test]
    fn the_operator_comes_after_blanks_and_comments() {
        for (source, rest) in [
            ("a + b", "+ b"),
            ("a/* + */+ b", "+ b"),
            ("a /* x /* y */ + */ // +\n  + b", "+ b"),
            ("a / b", "/ b"),
            ("a /**/ / b", "/ b"),
            ("a", ""),
            ("a // end", ""),
            ("a /* open", ""),
        ] {
            assert_eq!(&source[after_trivia(source, 1)..], rest, "{source}");
        }
    }
}
