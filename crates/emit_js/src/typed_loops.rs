//! Version pure, canonical typed-list read loops with a checked fallback.
//!
//! The guard excludes wrappers, custom lists, shared/resizable buffers and
//! shorter secondary arrays. The original loop remains responsible for their
//! observable access order and errors; a failed guard never throws early.

use crate::body::FnEmitter;
use crate::ty::Ty;
use dartforge_diagnostics::Span;
use dartforge_frontend::ast::{
    self, AssignOp, BinaryOp, ExprId, ExprKind, StmtId, StmtKind, UnaryOp,
};
use dartforge_intern::SymbolId;
use rustc_hash::FxHashMap as HashMap;

pub(crate) struct ReadLoop {
    pub guard: String,
    pub raw: HashMap<ExprId, Ty>,
}

impl FnEmitter<'_, '_> {
    fn loop_identifier(&self, e: ExprId) -> Option<SymbolId> {
        match self.expr(e).kind {
            ExprKind::Identifier(n) if self.checked_read(e).is_none() => Some(n.sym),
            _ => None,
        }
    }

    fn loop_array(&self, s: SymbolId) -> Option<(&'static str, Ty)> {
        let local = self.lookup_local(s)?;
        if local.lazy_init.is_some() || local.late_check || local.late_final {
            return None;
        }
        self.typed_array(&local.ty)
    }

    /// The JavaScript class of a list of `dart:typed_data`, and its elements.
    fn typed_array(&self, ty: &Ty) -> Option<(&'static str, Ty)> {
        let Ty::Iface {
            class,
            nullable: false,
            ..
        } = ty
        else {
            return None;
        };
        let c = self.ctx.program.class(*class);
        if self.ctx.program.library(c.library).uri != "dart:typed_data" {
            return None;
        }
        let brand = match self.ctx.class_name(*class) {
            "Float32List" => "Float32Array",
            "Float64List" => "Float64Array",
            "Int8List" => "Int8Array",
            "Uint8List" => "Uint8Array",
            "Uint8ClampedList" => "Uint8ClampedArray",
            "Int16List" => "Int16Array",
            "Uint16List" => "Uint16Array",
            "Int32List" => "Int32Array",
            "Uint32List" => "Uint32Array",
            _ => return None,
        };
        Some((
            brand,
            if matches!(brand, "Float32Array" | "Float64Array") {
                self.ctx.t_double()
            } else {
                self.ctx.t_int()
            },
        ))
    }

    /// Whether the body inside `span` has a loop like the ones that
    /// [`Self::typed_read_loop`] versions: over the length of a typed list, with
    /// nothing but expressions in it. What they do is not looked at.
    pub(crate) fn may_version_a_loop(&self, span: Span) -> bool {
        if !self.ctx.production()
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_TYPED_LOOPS")
                .is_some_and(|v| v == "0")
        {
            return false;
        }
        let ast = self.ast();
        let only_expressions = |s: StmtId| match &ast.stmt(s).kind {
            StmtKind::Block(l) => (l.iter()).all(|&s| {
                matches!(
                    ast.stmt(s).kind,
                    StmtKind::Expression(_) | StmtKind::Block(_)
                )
            }),
            kind => matches!(kind, StmtKind::Expression(_)),
        };
        (ast.stmts.iter())
            .filter(|s| s.span.start >= span.start && s.span.end <= span.end)
            .any(|s| {
                let StmtKind::For {
                    condition: Some(condition),
                    body,
                    ..
                } = &s.kind
                else {
                    return false;
                };
                let ExprKind::Binary {
                    op: BinaryOp::Lt,
                    right,
                    ..
                } = self.expr(*condition).kind
                else {
                    return false;
                };
                let ExprKind::Property { target, name, .. } = self.expr(right).kind else {
                    return false;
                };
                self.name(name.sym) == "length"
                    && matches!(self.expr(target).kind, ExprKind::Identifier(_))
                    && (self.common_type(target))
                        .is_some_and(|t| self.typed_array(&t.non_null()).is_some())
                    && only_expressions(*body)
            })
    }

    /// The member that `e` reads or writes, or its operator, is that of an
    /// extension or of an extension type: a call, whatever the type that the
    /// receiver erases to has under that name.
    fn calls_extension(&self, e: ExprId) -> bool {
        self.common_resolution(e)
            .is_some_and(|r| r.is_extension_member(self.ctx.program))
    }

    fn numeric_loop_value(
        &self,
        e: ExprId,
        index: SymbolId,
        arrays: &mut Vec<SymbolId>,
        raw: &mut HashMap<ExprId, Ty>,
    ) -> bool {
        if self.calls_extension(e) {
            return false;
        }
        match &self.expr(e).kind {
            ExprKind::Int(_) | ExprKind::Double(_) => true,
            ExprKind::Identifier(n) => self.lookup_local(n.sym).is_some_and(|l| {
                self.ctx.is_num_like(&l.ty)
                    && !l.ty.is_nullable()
                    && self.checked_read(e).is_none()
                    && l.lazy_init.is_none()
                    && !l.late_check
                    && !l.late_final
            }),
            ExprKind::Parenthesized(v) => self.numeric_loop_value(*v, index, arrays, raw),
            ExprKind::Unary {
                op: UnaryOp::Neg | UnaryOp::BitNot,
                operand,
            } => self.numeric_loop_value(*operand, index, arrays, raw),
            ExprKind::Binary {
                op:
                    BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Mul
                    | BinaryOp::Div
                    | BinaryOp::TruncDiv
                    | BinaryOp::Rem
                    | BinaryOp::BitAnd
                    | BinaryOp::BitOr
                    | BinaryOp::BitXor
                    | BinaryOp::Shl
                    | BinaryOp::Shr
                    | BinaryOp::UShr,
                left,
                right,
            } => {
                self.numeric_loop_value(*left, index, arrays, raw)
                    && self.numeric_loop_value(*right, index, arrays, raw)
            }
            ExprKind::Index {
                target,
                index: i,
                null_aware: false,
            } if self.loop_identifier(*i) == Some(index) => {
                let Some(s) = self.loop_identifier(*target) else {
                    return false;
                };
                let Some((_, ty)) = self.loop_array(s) else {
                    return false;
                };
                if !arrays.contains(&s) {
                    arrays.push(s);
                }
                raw.insert(e, ty);
                true
            }
            _ => false,
        }
    }

    fn numeric_loop_body(
        &self,
        s: StmtId,
        index: SymbolId,
        arrays: &mut Vec<SymbolId>,
        raw: &mut HashMap<ExprId, Ty>,
    ) -> bool {
        match &self.ast().stmt(s).kind {
            StmtKind::Block(stmts) => stmts
                .iter()
                .all(|s| self.numeric_loop_body(*s, index, arrays, raw)),
            StmtKind::Expression(e) => match &self.expr(*e).kind {
                ExprKind::Assign {
                    op:
                        AssignOp::Assign
                        | AssignOp::Compound(
                            BinaryOp::Add
                            | BinaryOp::Sub
                            | BinaryOp::Mul
                            | BinaryOp::Div
                            | BinaryOp::TruncDiv
                            | BinaryOp::Rem
                            | BinaryOp::BitAnd
                            | BinaryOp::BitOr
                            | BinaryOp::BitXor
                            | BinaryOp::Shl
                            | BinaryOp::Shr
                            | BinaryOp::UShr,
                        ),
                    target,
                    value,
                } => {
                    let Some(s) = self.loop_identifier(*target) else {
                        return false;
                    };
                    s != index
                        && !self.calls_extension(*e)
                        && self.lookup_local(s).is_some_and(|l| {
                            self.ctx.is_num_like(&l.ty)
                                && !l.ty.is_nullable()
                                && l.lazy_init.is_none()
                                && !l.late_check
                                && !l.late_final
                        })
                        && self.numeric_loop_value(*value, index, arrays, raw)
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub(crate) fn typed_read_loop(
        &mut self,
        init: &Option<ast::ForInit>,
        condition: Option<ExprId>,
        updates: &[ExprId],
        body: StmtId,
    ) -> Option<ReadLoop> {
        if !self.ctx.production()
            || dartforge_elements::env_switch!("DARTFORGE_JSPROD_TYPED_LOOPS")
                .is_some_and(|v| v == "0")
        {
            return None;
        }
        let Some(ast::ForInit::Variables(list)) = init else {
            return None;
        };
        if list.variables.len() != 1 || list.late || list.final_ || list.const_ {
            return None;
        }
        let v = &list.variables[0];
        let ExprKind::Int(span) = self.expr(v.initializer?).kind else {
            return None;
        };
        if self.text(span) != "0" || !self.ctx.is_int(&self.lookup_local(v.name.sym)?.ty) {
            return None;
        }
        let index = v.name.sym;
        let [update] = updates else { return None };
        match &self.expr(*update).kind {
            ExprKind::Unary {
                op: UnaryOp::PrefixInc | UnaryOp::PostfixInc,
                operand,
            } if self.loop_identifier(*operand) == Some(index) => {}
            _ => return None,
        }
        let ExprKind::Binary {
            op: BinaryOp::Lt,
            left,
            right,
        } = self.expr(condition?).kind
        else {
            return None;
        };
        if self.loop_identifier(left) != Some(index) {
            return None;
        }
        let ExprKind::Property {
            target,
            name,
            null_aware: false,
        } = self.expr(right).kind
        else {
            return None;
        };
        if self.name(name.sym) != "length" || self.calls_extension(right) {
            return None;
        }
        let bound = self.loop_identifier(target)?;
        self.loop_array(bound)?;
        let mut arrays = vec![bound];
        let mut raw = HashMap::default();
        if !self.numeric_loop_body(body, index, &mut arrays, &mut raw) || raw.is_empty() {
            return None;
        }
        raw.insert(right, self.ctx.t_int());
        self.m
            .typed_read_guard_libraries
            .borrow_mut()
            .insert(self.m.lib.0);
        let helper = crate::typed_read_guards::name(self.m.lib.0);
        let mut guards = Vec::new();
        let mut lengths = Vec::new();
        for s in &arrays {
            let js = self.lookup_local(*s)?.js.clone();
            let (brand, _) = self.loop_array(*s)?;
            let brand = match brand {
                "Float32Array" => 0,
                "Float64Array" => 1,
                "Int8Array" => 2,
                "Uint8Array" => 3,
                "Uint8ClampedArray" => 4,
                "Int16Array" => 5,
                "Uint16Array" => 6,
                "Int32Array" => 7,
                "Uint32Array" => 8,
                _ => return None,
            };
            let length = self.temp();
            guards.push(format!("({length} = {helper}({js}, {brand})) >= 0"));
            lengths.push(length);
        }
        guards.push(format!("{} <= 4294967296", lengths[0]));
        for length in lengths.iter().skip(1) {
            guards.push(format!("{} <= {length}", lengths[0]));
        }
        Some(ReadLoop {
            guard: guards.join(" && "),
            raw,
        })
    }
}
