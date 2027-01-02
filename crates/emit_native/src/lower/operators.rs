//! Binary operators over operands already in the representation of their type (R5).
//!
//! The choice of the operation comes from the representations: `I64` with `I64` is integer
//! arithmetic; an `F64` promotes the other side (`IntToDouble`, never `bitcast`);
//! equality involving a `Ref` goes to Dart's `==` through the dynamic class (the
//! inline null rule, `source_equality`); `identical` of a `Ref` is the
//! inline `@df.identical` (docs/NATIVO-ESPACO-UNIFICADO.md §2.10). Before,
//! "some side is a `Ref`" meant "concatenate strings", which only held
//! because everything that was not an `int` was a `Ref`.

use super::fn_builder::FnBuilder;
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_frontend::ast::BinaryOp;

/// Which numbers the values of a static type may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Numbers {
    pub int: bool,
    pub double: bool,
}

impl Numbers {
    pub(super) const ANY: Numbers = Numbers {
        int: true,
        double: true,
    };
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    pub(super) fn is_numeric_scalar(t: Type) -> bool {
        matches!(t, Type::I64 | Type::F64)
    }

    /// `identical(a, b)`: scalars by value (bits, for `double`); if
    /// some side is a `Ref`, through the inline `@df.identical` (equal handle, or
    /// `_Mint`/`_Double` of the same value — the VM's `Instance::IsIdenticalTo`;
    /// the helper is from P2, `llvm/ir_boxes.rs`).
    pub fn identical(&mut self, a: Operand, b: Operand) -> Operand {
        let (ta, tb) = (self.operand_type(&a), self.operand_type(&b));
        match (ta, tb) {
            (Type::I64, Type::I64) | (Type::I1, Type::I1) => {
                self.emit(Instruction::ICmp(ICmpOp::Eq, a, b), Type::I1)
            }
            (Type::F64, Type::F64) => {
                let x = self.emit(
                    Instruction::Bitcast {
                        op: a,
                        to: Type::I64,
                    },
                    Type::I64,
                );
                let y = self.emit(
                    Instruction::Bitcast {
                        op: b,
                        to: Type::I64,
                    },
                    Type::I64,
                );
                self.emit(Instruction::ICmp(ICmpOp::Eq, x, y), Type::I1)
            }
            _ if ta != Type::Ref && tb != Type::Ref => Operand::Constant(Constant::Bool(false)),
            _ => {
                let a = self.coerce(a, Type::Ref);
                let b = self.coerce(b, Type::Ref);
                self.emit(
                    Instruction::CallRuntime {
                        name: "df.identical".to_string(),
                        args: vec![(a, Type::Ref), (b, Type::Ref)],
                        ret_ty: Type::I1,
                    },
                    Type::I1,
                )
            }
        }
    }

    /// `a == b` with `a` of non-nullable static type `String` (the `==` of
    /// `String` cannot be overridden): the inline `@df.string_equals_object` — the
    /// identity, the class of `b`, the length and the hash, and the code units in the
    /// runtime only when needed (P1, `llvm/ir_strings.rs`).
    pub fn string_equality(&mut self, a: Operand, b: Operand) -> Operand {
        let a = self.coerce(a, Type::Ref);
        let b = self.coerce(b, Type::Ref);
        self.emit(
            Instruction::CallRuntime {
                name: "df.string_equals_object".to_string(),
                args: vec![(a, Type::Ref), (b, Type::Ref)],
                ret_ty: Type::I1,
            },
            Type::I1,
        )
    }

    /// A `Ref` operand whose static type is `int?`/`double?` (or `int`,
    /// `double`) goes back to the scalar through `Unbox` — the operator requires the value, and
    /// in a valid Dart program it is not null here (it was promoted).
    pub fn denullify_numeric(
        &mut self,
        e: dartforge_frontend::ast::ExprId,
        op: Operand,
    ) -> Operand {
        if self.operand_type(&op) != Type::Ref {
            return op;
        }
        let Some(t) = self.ctx.get_type(self.unit_id, e) else {
            return op;
        };
        let dartforge_types::table::Type::Interface { class, .. } = self.ctx.table.get(t) else {
            return op;
        };
        let cls = &self.ctx.program.classes[class.0 as usize];
        if self.ctx.compiled_library(cls.library) {
            return op;
        }
        match self.ctx.symbol_name(cls.name) {
            "int" => self.coerce(op, Type::I64),
            "double" => self.coerce(op, Type::F64),
            _ => op,
        }
    }

    /// `toString()` of a value in any representation.
    pub fn text_of(&mut self, op: Operand) -> Operand {
        let (name, ty) = match self.operand_type(&op) {
            Type::I64 => ("dartforge_to_string_i64", Type::I64),
            Type::F64 => ("dartforge_to_string_f64", Type::F64),
            Type::I1 | Type::I8 => ("dartforge_to_string_bool", Type::I8),
            _ => return self.string_by_selector(op),
        };
        self.emit(
            Instruction::CallRuntime {
                name: name.to_string(),
                args: vec![(op, ty)],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        )
    }

    /// `i op d`, by the numerical values: the `int` may have no equal `double`, so
    /// the comparison after its conversion is enough only when one side is a
    /// constant that the rounding of the other cannot reach.
    pub(super) fn compare_int_double(&mut self, op: FCmpOp, i: Operand, d: Operand) -> Operand {
        const EXACT: f64 = 9_007_199_254_740_992.0; // 2^53
        let converted = match (&i, &d) {
            (Operand::Constant(Constant::Int(n)), _) => n.unsigned_abs() <= EXACT as u64,
            (_, Operand::Constant(Constant::Double(x))) => !x.is_finite() || x.abs() < EXACT,
            _ => false,
        };
        let name = match op {
            FCmpOp::Eq => "df.int_eq_double",
            FCmpOp::Lt => "df.int_lt_double",
            FCmpOp::Le => "df.int_le_double",
            FCmpOp::Gt => "df.int_gt_double",
            FCmpOp::Ge => "df.int_ge_double",
            FCmpOp::Ne => unreachable!("`!=` is the negation of `==`"),
        };
        if converted {
            let x = self.coerce(i, Type::F64);
            return self.emit(Instruction::FCmp(op, x, d), Type::I1);
        }
        self.emit(
            Instruction::CallRuntime {
                name: name.to_string(),
                args: vec![(i, Type::I64), (d, Type::F64)],
                ret_ty: Type::I1,
            },
            Type::I1,
        )
    }

    /// `a == b`.
    pub(super) fn equal(&mut self, a: Operand, b: Operand) -> Operand {
        let (ta, tb) = (self.operand_type(&a), self.operand_type(&b));
        if Self::is_numeric_scalar(ta) && Self::is_numeric_scalar(tb) {
            if ta == Type::I64 && tb == Type::I64 {
                return self.emit(Instruction::ICmp(ICmpOp::Eq, a, b), Type::I1);
            }
            return match (ta, tb) {
                (Type::I64, _) => self.compare_int_double(FCmpOp::Eq, a, b),
                (_, Type::I64) => self.compare_int_double(FCmpOp::Eq, b, a),
                _ => self.emit(Instruction::FCmp(FCmpOp::Eq, a, b), Type::I1),
            };
        }
        if matches!(ta, Type::I1 | Type::I8) && matches!(tb, Type::I1 | Type::I8) {
            let x = self.coerce(a, Type::I1);
            let y = self.coerce(b, Type::I1);
            return self.emit(Instruction::ICmp(ICmpOp::Eq, x, y), Type::I1);
        }
        if ta != Type::Ref && tb != Type::Ref {
            // Scalars of different types (`1 == true`): never equal.
            return Operand::Constant(Constant::Bool(false));
        }
        // An unboxed number on the left: its `==` is known and cannot call
        // program code, so the answer comes inline, without boxing it.
        let scalar_left = match ta {
            Type::I64 => Some("df.equal_int"),
            Type::F64 => Some("df.equal_double"),
            _ => None,
        };
        if let Some(name) = scalar_left {
            return self.emit(
                Instruction::CallRuntime {
                    name: name.to_string(),
                    args: vec![(a, ta), (b, Type::Ref)],
                    ret_ty: Type::I1,
                },
                Type::I1,
            );
        }
        let a = self.coerce(a, Type::Ref);
        let b = self.coerce(b, Type::Ref);
        // §17.26: with one side null it is `identical`; otherwise, `a.==(b)` through the
        // dynamic class of `a` (the `==` of the SDK source or of the program).
        self.source_equality(a, b)
    }

    /// The `int` operators that come inline under ARC.
    fn arc_smi_op(op: BinaryOp) -> bool {
        matches!(
            op,
            BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Lt
                | BinaryOp::LtEq
                | BinaryOp::Gt
                | BinaryOp::GtEq
                | BinaryOp::BitAnd
                | BinaryOp::BitOr
                | BinaryOp::BitXor
        )
    }

    /// Which numbers a value of type `ty` may be: one that no subtype of `ty` can be is
    /// left out, and that includes the interfaces of the subtypes of `int` and `double`.
    /// Both, without a type or if the family of the number is not closed.
    pub(super) fn numbers_of(&self, ty: Option<dartforge_types::table::TypeId>) -> Numbers {
        let Some(dartforge_types::table::Type::Interface { class, .. }) =
            ty.map(|ty| self.ctx.table.get(ty))
        else {
            return Numbers::ANY;
        };
        let may_be = |number: Option<dartforge_elements::model::ClassId>| {
            number.is_none_or(|number| {
                !super::sdk_source::class_closed_by_modifier(self.ctx, number)
                    || (self.ctx.subtypes(number).iter())
                        .any(|&c| super::members::subclass_of(self.ctx, c, *class))
            })
        };
        Numbers {
            int: may_be(self.ctx.core.int_class),
            double: may_be(self.ctx.core.double_class),
        }
    }

    pub(super) fn type_admits_smi(&self, ty: Option<dartforge_types::table::TypeId>) -> bool {
        self.numbers_of(ty).int
    }

    /// `a op b` with some `Ref` side (`num`, `dynamic`, `Object`…), or `a op b` whose
    /// static type is not that of its numbers, with the result as a `result`: two small
    /// `int`s or two `double`s inline ([`Self::for_numbers`]), with the same meaning and
    /// the same errors as two operands of these static types, since no other class has
    /// them. It is the `this < other` of the SDK's `int.compareTo(num other)`, and the
    /// `a[i] += 1` of a `List<dynamic>`.
    pub(super) fn operate_number(
        &mut self,
        op: BinaryOp,
        sides: [(Operand, Numbers); 2],
        result: Type,
        span: Span,
        other: &mut dyn FnMut(&mut Self) -> Operand,
    ) -> Operand {
        let small = !self.ctx.arc_memory || Self::arc_smi_op(op);
        // The product of two `double`s has a proof of its own.
        let double = match op {
            BinaryOp::Mul => super::primitive_multiply::certified(self.ctx),
            _ => !Self::int_operator(op),
        };
        let mut compute = |s: &mut Self, sides: &[Operand]| {
            s.operate(op, sides[0].clone(), sides[1].clone(), false, span)
        };
        self.for_numbers(&sides, (small, double), result, &mut compute, other)
    }

    /// `compute` with the numbers of `sides` outside their boxes, in two cases: each side
    /// is an `int`, in a box only if small (`small`), or each `Ref` is a `double`
    /// (`double`; an unboxed `int` stays one). Only an `int` can be a `Smi` (R10), and
    /// only a `double` has the class `_Double`, so the static types do not matter. What is
    /// left goes to `other`, the dispatch, in a block of its own.
    ///
    /// Under ARC only the small `int`s: the tag bit and the value come through helpers
    /// with the borrowed `Ref`, since a Dart word does not become a scalar operand.
    pub(super) fn for_numbers(
        &mut self,
        sides: &[(Operand, Numbers)],
        (small, double): (bool, bool),
        result: Type,
        compute: &mut dyn FnMut(&mut Self, &[Operand]) -> Operand,
        other: &mut dyn FnMut(&mut Self) -> Operand,
    ) -> Operand {
        let one = Operand::Constant(Constant::Int(1));
        let arc = self.ctx.arc_memory;
        let types: Vec<Type> = (sides.iter()).map(|(x, _)| self.operand_type(x)).collect();
        let each = |scalar: fn(Type) -> bool, boxed: fn(Numbers) -> bool| {
            (sides.iter().zip(&types)).all(|((_, n), t)| scalar(*t) || *t == Type::Ref && boxed(*n))
        };
        let small = small && each(|t| t == Type::I64, |n| n.int);
        let double = double && !arc && each(Self::is_numeric_scalar, |n| n.double);
        if !(small || double) || !types.contains(&Type::Ref) {
            let r = match small || double {
                true => {
                    let sides: Vec<Operand> = sides.iter().map(|(x, _)| x.clone()).collect();
                    compute(self, &sides)
                }
                false => other(self),
            };
            return self.coerce(r, result);
        }
        let boxes: Vec<&Operand> = (sides.iter().zip(&types))
            .filter(|(_, t)| **t == Type::Ref)
            .map(|((x, _), _)| x)
            .collect();
        let mut join = None;
        let mut results = Vec::new();
        if small {
            let mut bits = Vec::new();
            for x in &boxes {
                bits.push(match arc {
                    true => self.number_helper("df.bit_smi", x, Type::I64),
                    false => self.emit(Instruction::And((*x).clone(), one.clone()), Type::I64),
                });
            }
            let bits = self.all_of(bits, Type::I64);
            let zero = Operand::Constant(Constant::Int(0));
            let all = self.emit(Instruction::ICmp(ICmpOp::Ne, bits, zero), Type::I1);
            let next = self.branch_numbers(all, &mut join);
            let mut numbers = Vec::new();
            for (x, t) in sides.iter().map(|(x, _)| x).zip(&types) {
                numbers.push(match (*t, arc) {
                    (Type::Ref, true) => self.number_helper("df.smi_value", x, Type::I64),
                    (Type::Ref, false) => {
                        self.emit(Instruction::AShr(x.clone(), one.clone()), Type::I64)
                    }
                    _ => x.clone(),
                });
            }
            let r = compute(self, &numbers);
            self.end_numbers(r, result, join, &mut results);
            self.set_block(next);
        }
        if double {
            let mut tests = Vec::new();
            for x in &boxes {
                let class = self.number_helper("dartforge_value_class", x, Type::I64);
                let wanted = i64::from(dartforge_runtime::layout::cid::DOUBLE);
                let wanted = Operand::Constant(Constant::Int(wanted));
                tests.push(self.emit(Instruction::ICmp(ICmpOp::Eq, class, wanted), Type::I1));
            }
            let all = self.all_of(tests, Type::I1);
            let next = self.branch_numbers(all, &mut join);
            let mut numbers = Vec::new();
            for (x, t) in sides.iter().map(|(x, _)| x).zip(&types) {
                numbers.push(match t {
                    Type::Ref => self.number_helper("df.double_value", x, Type::F64),
                    _ => x.clone(),
                });
            }
            let r = compute(self, &numbers);
            self.end_numbers(r, result, join, &mut results);
            self.set_block(next);
        }
        let r = other(self);
        self.end_numbers(r, result, join, &mut results);
        self.set_block(join.expect("one of the two cases"));
        match results.len() {
            0 => {
                self.terminate(Terminator::Unreachable);
                Operand::Constant(Constant::Null)
            }
            1 => results.pop().expect("one result").1,
            _ => self.emit(
                Instruction::Phi {
                    incoming: results,
                    ty: result,
                },
                result,
            ),
        }
    }

    fn number_helper(&mut self, name: &str, value: &Operand, ret_ty: Type) -> Operand {
        self.emit(
            Instruction::CallRuntime {
                name: name.to_string(),
                args: vec![(value.clone(), Type::Ref)],
                ret_ty,
            },
            ret_ty,
        )
    }

    /// The `and` of the tests, each one a `ty`.
    fn all_of(&mut self, tests: Vec<Operand>, ty: Type) -> Operand {
        let mut tests = tests.into_iter();
        let first = tests.next().expect("a test");
        tests.fold(first, |a, b| self.emit(Instruction::And(a, b), ty))
    }

    /// Goes on in a new block if `all`; the result is the block for the rest. The first
    /// time, creates the block where the ways meet.
    fn branch_numbers(&mut self, all: Operand, join: &mut Option<BlockId>) -> BlockId {
        let (fast, next) = (self.new_block(), self.new_block());
        if join.is_none() {
            *join = Some(self.new_block());
        }
        self.terminate(Terminator::CondBranch {
            cond: all,
            then_block: fast,
            else_block: next,
        });
        self.set_block(fast);
        next
    }

    /// Ends one of the ways of [`Self::for_numbers`], unless it threw.
    fn end_numbers(
        &mut self,
        r: Operand,
        result: Type,
        join: Option<BlockId>,
        results: &mut Vec<(BlockId, Operand)>,
    ) {
        if self.is_terminated() {
            return;
        }
        let r = self.coerce(r, result);
        if self.is_terminated() {
            return;
        }
        results.push((self.current_block, r));
        self.terminate(Terminator::Branch(join.expect("the join of a branch")));
    }

    /// Binary operator (not short-circuit). `text`: some side is a
    /// `String` by its static type — `+` concatenates, `*` repeats.
    pub fn operate(
        &mut self,
        op: BinaryOp,
        lop: Operand,
        rop: Operand,
        text: bool,
        span: dartforge_diagnostics::Span,
    ) -> Operand {
        self.operate_with(op, lop, rop, text, [Numbers::ANY; 2], span)
    }

    /// [`Self::operate`] with the numbers that the static type of each side admits: a way
    /// that they exclude is not emitted. Callers without that fact use `operate`.
    pub(super) fn operate_with(
        &mut self,
        op: BinaryOp,
        lop: Operand,
        rop: Operand,
        text: bool,
        numbers: [Numbers; 2],
        span: dartforge_diagnostics::Span,
    ) -> Operand {
        if text && matches!(op, BinaryOp::Add) {
            let a = self.coerce(lop, Type::Ref);
            let b = self.coerce(rop, Type::Ref);
            return self.emit(
                Instruction::CallRuntime {
                    name: "dartforge_string_concat".to_string(),
                    args: vec![(a, Type::Ref), (b, Type::Ref)],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            );
        }
        if text && matches!(op, BinaryOp::Mul) {
            // `String.*` from the SDK source (`_StringBase.operator *`).
            let a = self.coerce(lop, Type::Ref);
            let n = self.coerce(rop, Type::Ref);
            let r = self.call_by_name(a, super::sdk_source::AccessKind::Call, "*", &[(None, n)]);
            return self.coerce(r, Type::Ref);
        }
        match op {
            BinaryOp::Eq => return self.equal(lop, rop),
            BinaryOp::NotEq => {
                let e = self.equal(lop, rop);
                let e = self.to_bool(e);
                return self.emit(Instruction::LNot(e), Type::I1);
            }
            _ => {}
        }
        let (ta, mut tb) = (self.operand_type(&lop), self.operand_type(&rop));
        let mut rop = rop;
        if ta == Type::I64 && tb == Type::F64 && Self::int_operator(op) {
            // `x & (1.5 as dynamic)`: the conversion of the argument to `int` throws.
            rop = self.coerce(rop, Type::I64);
            tb = Type::I64;
        }
        if !Self::is_numeric_scalar(ta) || !Self::is_numeric_scalar(tb) {
            // The result of the dispatch is a `Ref` (the sum of `num`s may be a
            // `double`); the comparison, a `bool`.
            let result = match op {
                BinaryOp::Lt | BinaryOp::LtEq | BinaryOp::Gt | BinaryOp::GtEq => Type::I1,
                _ => Type::Ref,
            };
            let sides = [(lop.clone(), numbers[0]), (rop.clone(), numbers[1])];
            return self.operate_number(op, sides, result, span, &mut |s| {
                s.certified_primitive_multiply(op, lop.clone(), rop.clone(), span)
                    .unwrap_or_else(|| s.operate_dynamic(op, lop.clone(), rop.clone(), span))
            });
        }
        let in_double = ta == Type::F64 || tb == Type::F64 || matches!(op, BinaryOp::Div);
        if in_double {
            // `a op b` is `b swapped a`.
            let order = match op {
                BinaryOp::Lt => Some((FCmpOp::Lt, FCmpOp::Gt)),
                BinaryOp::LtEq => Some((FCmpOp::Le, FCmpOp::Ge)),
                BinaryOp::Gt => Some((FCmpOp::Gt, FCmpOp::Lt)),
                BinaryOp::GtEq => Some((FCmpOp::Ge, FCmpOp::Le)),
                _ => None,
            };
            if let Some((direct, swapped)) = order
                && ta != tb
            {
                return if ta == Type::I64 {
                    self.compare_int_double(direct, lop, rop)
                } else {
                    self.compare_int_double(swapped, rop, lop)
                };
            }
            let a = self.coerce(lop, Type::F64);
            let b = self.coerce(rop, Type::F64);
            let cmp = |b_: &mut Self, c: FCmpOp, x: Operand, y: Operand| {
                b_.emit(Instruction::FCmp(c, x, y), Type::I1)
            };
            return match op {
                BinaryOp::Add => self.emit(Instruction::FAdd(a, b), Type::F64),
                BinaryOp::Sub => self.emit(Instruction::FSub(a, b), Type::F64),
                BinaryOp::Mul => self.emit(Instruction::FMul(a, b), Type::F64),
                BinaryOp::Div => self.emit(Instruction::FDiv(a, b), Type::F64),
                BinaryOp::Rem => self.emit(
                    Instruction::CallRuntime {
                        name: "dartforge_native_DartForge_double_modulo".to_string(),
                        args: vec![(a, Type::F64), (b, Type::F64)],
                        ret_ty: Type::F64,
                    },
                    Type::F64,
                ),
                BinaryOp::TruncDiv => {
                    // `(a / b).truncate()`, as in the SDK: a quotient that is not
                    // finite throws, and one out of the range of `int` saturates.
                    let q = self.emit(Instruction::FDiv(a, b), Type::F64);
                    self.double_intrinsic(q, "truncate")
                }
                BinaryOp::Lt => cmp(self, FCmpOp::Lt, a, b),
                BinaryOp::LtEq => cmp(self, FCmpOp::Le, a, b),
                BinaryOp::Gt => cmp(self, FCmpOp::Gt, a, b),
                BinaryOp::GtEq => cmp(self, FCmpOp::Ge, a, b),
                _ => self.unsupported("bitwise or remainder operator on double", span),
            };
        }
        let icmp = |b_: &mut Self, c: ICmpOp, x: Operand, y: Operand| {
            b_.emit(Instruction::ICmp(c, x, y), Type::I1)
        };
        match op {
            BinaryOp::Add => self.emit(Instruction::Add(lop, rop), Type::I64),
            BinaryOp::Sub => self.emit(Instruction::Sub(lop, rop), Type::I64),
            BinaryOp::Mul => self.emit(Instruction::Mul(lop, rop), Type::I64),
            BinaryOp::TruncDiv => self.emit_trunc_div(lop, rop),
            // `a % c` with a constant `c`: inline. Dart's `%` returns a
            // value in `[0, |c|)`: the truncated remainder plus `|c|` when it is
            // negative (`(r >> 63) & |c|`, without a branch). `c = ±1` always gives 0
            // (and avoids the `srem` of `i64::MIN` by `-1`, undefined in LLVM);
            // `c = 0` throws and `c = i64::MIN` has no `|c|`: they stay with the runtime.
            BinaryOp::Rem if matches!(rop, Operand::Constant(Constant::Int(c)) if c != 0 && c != i64::MIN) =>
            {
                let Operand::Constant(Constant::Int(c)) = rop else {
                    unreachable!()
                };
                if c == 1 || c == -1 {
                    return Operand::Constant(Constant::Int(0));
                }
                let r = self.emit(
                    Instruction::SRem(lop, Operand::Constant(Constant::Int(c))),
                    Type::I64,
                );
                let sign = self.emit(
                    Instruction::AShr(r.clone(), Operand::Constant(Constant::Int(63))),
                    Type::I64,
                );
                let adjustment = self.emit(
                    Instruction::And(sign, Operand::Constant(Constant::Int(c.abs()))),
                    Type::I64,
                );
                self.emit(Instruction::Add(r, adjustment), Type::I64)
            }
            BinaryOp::Rem => self.emit_module(lop, rop),
            BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr => self.emit_shift(op, lop, rop),
            BinaryOp::BitAnd => self.emit(Instruction::And(lop, rop), Type::I64),
            BinaryOp::BitOr => self.emit(Instruction::Or(lop, rop), Type::I64),
            BinaryOp::BitXor => self.emit(Instruction::Xor(lop, rop), Type::I64),
            BinaryOp::Lt => icmp(self, ICmpOp::Slt, lop, rop),
            BinaryOp::LtEq => icmp(self, ICmpOp::Sle, lop, rop),
            BinaryOp::Gt => icmp(self, ICmpOp::Sgt, lop, rop),
            BinaryOp::GtEq => icmp(self, ICmpOp::Sge, lop, rop),
            BinaryOp::Div | BinaryOp::Eq | BinaryOp::NotEq => unreachable!("tratados acima"),
            BinaryOp::And | BinaryOp::Or | BinaryOp::IfNull => {
                unreachable!("short-circuit has its own lowering")
            }
            // `a ~ b` is a compile error (`not_binary_operator`).
            BinaryOp::NotBinary => unreachable!("non-binary operator"),
        }
    }
}

impl FnBuilder<'_, '_> {
    /// `x << n`, `x >> n` and `x >>> n` of `int` with the VM's semantics: a
    /// count of 64 or more gives 0 (the sign for `>>`), where the machine
    /// instruction would use the count modulo 64; a negative count throws
    /// `ArgumentError(n)`.
    fn emit_shift(&mut self, op: BinaryOp, x: Operand, n: Operand) -> Operand {
        let int = |c| Operand::Constant(Constant::Int(c));
        let shift = |s: &mut Self, x: Operand, n: Operand| match op {
            BinaryOp::Shl => s.emit(Instruction::Shl(x, n), Type::I64),
            BinaryOp::Shr => s.emit(Instruction::AShr(x, n), Type::I64),
            _ => s.emit(Instruction::LShr(x, n), Type::I64),
        };
        match n {
            Operand::Constant(Constant::Int(c)) if (0..64).contains(&c) => {
                return shift(self, x, n);
            }
            Operand::Constant(Constant::Int(c)) if c >= 64 => {
                return match op {
                    BinaryOp::Shr => shift(self, x, int(63)),
                    _ => int(0),
                };
            }
            _ => {}
        }
        let negative = self.emit(Instruction::ICmp(ICmpOp::Slt, n.clone(), int(0)), Type::I1);
        let b_error = self.new_block();
        let b_ok = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: negative,
            then_block: b_error,
            else_block: b_ok,
        });
        self.set_block(b_error);
        let value = self.coerce(n.clone(), Type::Ref);
        let err = self.new_runtime_error(
            "dartforge_argument_error_new",
            vec![
                (value, Type::Ref),
                (Operand::Constant(Constant::Null), Type::Ref),
            ],
        );
        self.emit_throw_op(err);
        self.set_block(b_ok);
        if op == BinaryOp::Shr {
            // min(n, 63), the sign filling every bit from 63 on: `d >> 63` is
            // -1 below 63 and 0 from 63 on (`n` is not negative here).
            let d = self.emit(Instruction::Sub(n.clone(), int(63)), Type::I64);
            let below = self.emit(Instruction::AShr(d.clone(), int(63)), Type::I64);
            let excess = self.emit(Instruction::And(d, below), Type::I64);
            let count = self.emit(Instruction::Add(excess, int(63)), Type::I64);
            return shift(self, x, count);
        }
        // From 64 on the result is 0: `(63 - n) >> 63` is -1 exactly then.
        let count = self.emit(Instruction::And(n.clone(), int(63)), Type::I64);
        let shifted = shift(self, x, count);
        let e = self.emit(Instruction::Sub(int(63), n), Type::I64);
        let beyond = self.emit(Instruction::AShr(e, int(63)), Type::I64);
        let keep = self.emit(Instruction::Xor(beyond, int(-1)), Type::I64);
        self.emit(Instruction::And(shifted, keep), Type::I64)
    }
}
