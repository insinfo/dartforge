//! Values that a later operand may change before they are read.
//!
//! JavaScript reads a name where it is written. The emitter moves a text when it
//! writes the named arguments after the positional ones, or the call of a getter's
//! value after its arguments: a literal, `this` and a local that nobody assigns
//! after its declaration read the same there. A local assigned somewhere may not,
//! and goes through a temporary, unless nothing between the two places has an
//! effect.

use crate::body::FnEmitter;
use dartforge_diagnostics::Span;
use dartforge_frontend::ast::{
    Ast, CollectionElement, ExprId, ExprKind, ForInTarget, PatternKind, StmtKind, UnaryOp,
};
use dartforge_intern::SymbolId;
use rustc_hash::FxHashSet as HashSet;

/// The simple names that `ast` assigns outside a declaration: `x = v`, `x op= v`,
/// `++x`, `x--`, `(x, y) = v`, `for (x in v)`. By name: a local that shares its
/// name with an assigned one counts as assigned.
pub(crate) fn reassigned_names(ast: &Ast) -> HashSet<SymbolId> {
    let mut names = HashSet::default();
    for e in &ast.exprs {
        match &e.kind {
            ExprKind::Assign { target, .. } => written(ast, *target, &mut names),
            ExprKind::Unary {
                op:
                    UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec,
                operand,
            } => written(ast, *operand, &mut names),
            ExprKind::PatternAssign { pattern, .. } => {
                let whole = ast.patterns[pattern.0 as usize].span;
                for p in ast.patterns.iter().filter(|p| inside(p.span, whole)) {
                    match &p.kind {
                        PatternKind::Variable { name, .. } => {
                            names.insert(name.sym);
                        }
                        PatternKind::Constant(e) => written(ast, *e, &mut names),
                        _ => {}
                    }
                }
            }
            ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } => {
                elements.iter().for_each(|x| element(ast, x, &mut names));
            }
            _ => {}
        }
    }
    for s in &ast.stmts {
        if let StmtKind::ForIn {
            target: ForInTarget::Expression(e),
            ..
        } = &s.kind
        {
            written(ast, *e, &mut names);
        }
    }
    names
}

fn inside(s: Span, whole: Span) -> bool {
    s.start >= whole.start && s.end <= whole.end
}

fn written(ast: &Ast, e: ExprId, names: &mut HashSet<SymbolId>) {
    match &ast.expr(e).kind {
        ExprKind::Identifier(n) => {
            names.insert(n.sym);
        }
        ExprKind::Parenthesized(x) => written(ast, *x, names),
        _ => {}
    }
}

fn element(ast: &Ast, e: &CollectionElement, names: &mut HashSet<SymbolId>) {
    match e {
        CollectionElement::If { then, else_, .. } => {
            element(ast, then, names);
            if let Some(e) = else_ {
                element(ast, e, names);
            }
        }
        CollectionElement::For { body, .. } => element(ast, body, names),
        CollectionElement::ForIn { target, body, .. } => {
            if let ForInTarget::Expression(e) = target {
                written(ast, *e, names);
            }
            element(ast, body, names);
        }
        _ => {}
    }
}

/// A text whose evaluation has no effect: a name, a number or a string literal
/// without interpolation.
pub(crate) fn inert(code: &str) -> bool {
    if crate::expr::is_simple(code) || code == "void 0" {
        return true;
    }
    if let Some(text) = code.strip_prefix('"').and_then(|c| c.strip_suffix('"')) {
        let mut escaped = false;
        return text.chars().all(|c| {
            let plain = escaped || c != '"';
            escaped = !escaped && c == '\\';
            plain
        });
    }
    code.strip_prefix('-')
        .unwrap_or(code)
        .bytes()
        .all(|b| b.is_ascii_digit() || b == b'.')
}

impl FnEmitter<'_, '_> {
    /// `code` is a local (or a parameter) that something assigns after its
    /// declaration.
    pub(crate) fn reassigned_local(&self, code: &str) -> bool {
        self.scopes
            .iter()
            .flat_map(|s| s.iter())
            .any(|(sym, l)| l.js == code && self.ctx.reassigned(self.unit, *sym))
    }

    /// `code` reads the same after the texts of `later` were evaluated.
    pub(crate) fn settled<'t>(
        &self,
        code: &str,
        later: impl IntoIterator<Item = &'t String>,
    ) -> bool {
        crate::expr::is_simple(code)
            && (later.into_iter().all(|x| inert(x)) || !self.reassigned_local(code))
    }

    /// No property that `e` reads is a getter or a `late` field: with a text
    /// without calls, evaluating `e` has no effect.
    pub(crate) fn reads_only_plain_fields(&self, e: ExprId) -> bool {
        let ast = self.ast();
        let span = ast.expr(e).span;
        (0..=e.0)
            .rev()
            .map(ExprId)
            .take_while(|&x| inside(ast.expr(x).span, span))
            .all(|x| match &ast.expr(x).kind {
                ExprKind::Identifier(n) => {
                    self.lookup_local(n.sym).is_some() || self.reads_plain_field(x)
                }
                ExprKind::Property { .. } => self.reads_plain_field(x),
                _ => true,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::inert;

    #[test]
    fn a_text_without_effects() {
        for x in ["x", "this", "12", "-1.5", "\"a\"", "\"a\\\"b\"", "void 0"] {
            assert!(inert(x), "{x}");
        }
        for x in [
            "f()",
            "x.y",
            "\"a\" + f() + \"b\"",
            "`${f()}`",
            "-x",
            "x = 1",
        ] {
            assert!(!inert(x), "{x}");
        }
    }
}
