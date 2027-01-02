//! Operands that a later one may change, and reads that may run code.
//!
//! JavaScript reads a name where it is written. The indexed reads and writes of a
//! list write their receiver and their index a second time, or after the value: a
//! literal, `this` and a local that nobody assigns after its declaration read the
//! same there. A local assigned somewhere may not, and goes through a temporary. A
//! property read may run a getter, so it is neither moved nor written twice. The
//! arguments of a call have `FnEmitter::keeps_value`.

use crate::body::FnEmitter;
use crate::expr::{is_pure_operand, is_simple};
use dartforge_frontend::ast::{ExprId, ExprKind};

/// A text whose evaluation has no effect: a name, a number or a string literal
/// without interpolation.
pub(crate) fn inert(code: &str) -> bool {
    if is_simple(code) || code == "void 0" {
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
    let digits = code.strip_prefix('-').unwrap_or(code);
    digits.starts_with(|c: char| c.is_ascii_digit())
        && digits.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

/// Before the `[` of a read that may run a getter: the dot is what
/// [`reads_no_property`] looks for. The minifier removes comments. Not after the `[`,
/// whose next character [`is_pure_operand`] and the verifier look at.
pub(crate) const GETTER: &str = "/*.*/";

/// A text that computes with names, numbers and elements of arrays only: it runs
/// no code of the program, not even a getter.
pub(crate) fn reads_no_property(code: &str) -> bool {
    inert(code) || (is_pure_operand(code) && !code.contains('.'))
}

impl FnEmitter<'_, '_> {
    /// `code` can be evaluated after other code of the program: a text without
    /// effects that is not the name of a local (or a parameter) that something
    /// assigns after its declaration. By name: a local that shares its name with an
    /// assigned one of the same file counts as assigned.
    pub(crate) fn settled(&self, code: &str) -> bool {
        let facts = self.ctx.unit_facts(self.unit);
        inert(code)
            && !self
                .scopes
                .iter()
                .flatten()
                .any(|(sym, l)| l.js == code && facts.writes_name(self.ast(), *sym))
    }

    /// Evaluating `e` only reads names, `this` and fields that are plain data of
    /// every object that the receiver can be.
    pub(crate) fn reads_plain_data(&self, e: ExprId) -> bool {
        match &self.expr(e).kind {
            ExprKind::Property { .. } if self.checked_read(e).is_some() => false,
            ExprKind::This => true,
            ExprKind::Parenthesized(x) => self.reads_plain_data(*x),
            ExprKind::Identifier(n) => match self.lookup_local(n.sym) {
                Some(l) => l.late.is_none() && self.checked_read(e).is_none(),
                None => self.this_field_read_expr(e),
            },
            ExprKind::Property {
                target,
                name,
                null_aware: false,
                ..
            } => {
                self.this_field_read_expr(e)
                    || self.reads_plain_data(*target)
                        && self.common_type(*target).is_some_and(|t| {
                            !t.is_nullable()
                                && self.effect_free_field(&t, self.name(name.sym)).is_some()
                        })
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{inert, reads_no_property};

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
            ".",
        ] {
            assert!(!inert(x), "{x}");
        }
    }

    #[test]
    fn a_property_may_be_a_getter() {
        for x in ["x", "x + 1", "(x & 3) * 2", "x[i]", "1.5"] {
            assert!(reads_no_property(x), "{x}");
        }
        for x in [
            "x/*.*/[i]",
            "x.y",
            "x + this.y",
            "x[this.y]",
            "f(x)",
            "x = 1",
        ] {
            assert!(!reads_no_property(x), "{x}");
        }
        // The mark changes nothing else.
        for (index, pure) in [("i", true), ("$this", false)] {
            let marked = format!("x{}[{index}]", super::GETTER);
            assert_eq!(crate::expr::is_pure_operand(&marked), pure);
            assert_eq!(crate::expr::is_pure_operand(&format!("x[{index}]")), pure);
        }
    }
}
