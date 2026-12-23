//! The kinds of the results of the operators of numbers.
//!
//! `dart2js` gives an `int` operation the type `int`, or `JSPositiveInt` and its
//! subclasses by a few rules (`handleIntrinsifiedSelector`,
//! `inferrer/type_graph_nodes.dart:1328-1429`; `ssa/invoke_dynamic_specializers.dart`).
//! Its classes put `-0.0` and the infinities with the other integers. Here they
//! are kinds of their own, so each operator has the exact set of kinds it can
//! give: rounding, overflow, `-0.0` and `NaN` included. The operators are those
//! of `js_number.dart` of the DDC runtime.

use crate::value::kind::{
    BIG, FRACTION, INFINITE, INT, MAY_BE_NAN, MINUS_ZERO, NEGATIVE, NUM, POSITIVE_INT, UINT31,
    UINT32, UINT32_HIGH,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    /// `~/`: throws when the quotient is not finite.
    TruncatingDivide,
    /// `%`: never negative, never `-0.0`.
    Modulo,
    /// `remainder`: the `%` of JavaScript.
    Remainder,
    And,
    Or,
    Xor,
    /// The shifts throw when the count is negative.
    ShiftLeft,
    ShiftRight,
    ShiftRightUnsigned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    Negate,
    /// `~`.
    Not,
    Abs,
}

/// Finite integers but `-0.0`.
const FINITE: u32 = POSITIVE_INT | NEGATIVE;
/// The kinds whose bits, taken as an `int32`, are all in the lower 31.
const LOW31: u32 = UINT31 | MINUS_ZERO | INFINITE;

/// The kinds of `a op b` for operands of the kinds `a` and `b`. Kinds that are
/// not numbers do not count: the operator throws on them. A `NaN` it gives is a
/// [`FRACTION`]; [`int_binary`] is for operands of the static type `int`.
///
/// The result is empty only when the operator never completes.
pub fn binary(op: BinaryOp, a: u32, b: u32) -> u32 {
    let (a, b) = (a & NUM, b & NUM);
    if a == 0 || b == 0 {
        return 0;
    }
    // Of the whole operands.
    match op {
        BinaryOp::And if a & !LOW31 == 0 || b & !LOW31 == 0 => return UINT31,
        BinaryOp::Or | BinaryOp::Xor if (a | b) & !LOW31 == 0 => return UINT31,
        BinaryOp::ShiftRight | BinaryOp::ShiftRightUnsigned if a & !LOW31 == 0 => return UINT31,
        BinaryOp::And
        | BinaryOp::Or
        | BinaryOp::Xor
        | BinaryOp::ShiftLeft
        | BinaryOp::ShiftRight
        | BinaryOp::ShiftRightUnsigned => return UINT32,
        _ => {}
    }
    let of = match op {
        BinaryOp::Add => add,
        BinaryOp::Subtract => subtract,
        BinaryOp::Multiply => multiply,
        BinaryOp::Divide => divide,
        BinaryOp::TruncatingDivide => truncating_divide,
        BinaryOp::Modulo => modulo,
        _ => remainder,
    };
    // A `NaN` operand: `INFINITE` may be one, which the tables below, of the
    // infinities, do not count. `~/` throws on it.
    let mut out = if (a | b) & MAY_BE_NAN != 0 && op != BinaryOp::TruncatingDivide {
        FRACTION
    } else {
        0
    };
    for x in each(a) {
        for y in each(b) {
            out |= of(x, y);
        }
    }
    out
}

pub fn unary(op: UnaryOp, a: u32) -> u32 {
    let one = |k: u32| match (op, k) {
        (UnaryOp::Not, _) => UINT32,
        (_, INFINITE | FRACTION) => k,
        // `-0` is `-0.0`.
        (UnaryOp::Negate, UINT31) => NEGATIVE | MINUS_ZERO,
        (UnaryOp::Negate, UINT32_HIGH | BIG) => NEGATIVE,
        (UnaryOp::Abs, UINT31 | UINT32_HIGH | BIG) => k,
        (_, MINUS_ZERO) => UINT31,
        (_, _) => POSITIVE_INT,
    };
    each(a & NUM).fold(0, |out, k| out | one(k))
}

fn each(mut kinds: u32) -> impl Iterator<Item = u32> {
    std::iter::from_fn(move || {
        let k = kinds.isolate_lowest_one();
        kinds &= !k;
        (k != 0).then_some(k)
    })
}

/// The positive kinds of the integers up to one of the kind `k` in magnitude.
fn up_to(k: u32) -> u32 {
    match k {
        UINT31 | MINUS_ZERO => UINT31,
        UINT32_HIGH => UINT32,
        _ => POSITIVE_INT,
    }
}

fn add(x: u32, y: u32) -> u32 {
    let (x, y) = (x.min(y), x.max(y));
    match (x, y) {
        // `inf - inf` is `NaN`, and a fraction may be `NaN`.
        (INFINITE, INFINITE | FRACTION) => INFINITE | FRACTION,
        (_, INFINITE) => INFINITE,
        (MINUS_ZERO, _) => y,
        (_, MINUS_ZERO) => x,
        // The sum of a fraction may round to an integer.
        (FRACTION, _) | (_, FRACTION) => FINITE | FRACTION,
        (UINT31, UINT31) => UINT32,
        (UINT31, UINT32_HIGH) => UINT32_HIGH | BIG,
        (UINT32_HIGH, UINT32_HIGH) => BIG,
        (UINT31 | UINT32_HIGH, BIG) => BIG,
        (BIG, BIG) => BIG | INFINITE,
        (NEGATIVE, NEGATIVE) => NEGATIVE | INFINITE,
        (UINT31, NEGATIVE) => UINT31 | NEGATIVE,
        (UINT32_HIGH, NEGATIVE) => UINT32 | NEGATIVE,
        _ => FINITE,
    }
}

fn subtract(x: u32, y: u32) -> u32 {
    match (x, y) {
        (UINT31, UINT31) => UINT31 | NEGATIVE,
        (UINT31, UINT32_HIGH | BIG) | (UINT32_HIGH, BIG) => NEGATIVE,
        (UINT32_HIGH, UINT31) => UINT32,
        (UINT32_HIGH, UINT32_HIGH) => UINT31 | NEGATIVE,
        (BIG, UINT31) => UINT32_HIGH | BIG,
        (BIG, UINT32_HIGH) => POSITIVE_INT,
        (NEGATIVE, UINT31 | UINT32_HIGH) => NEGATIVE,
        // `0.0 - -0.0` and `-0.0 - -0.0` are `0.0`.
        (MINUS_ZERO, MINUS_ZERO) => UINT31,
        (_, MINUS_ZERO) if x != FRACTION => x,
        _ => each(unary(UnaryOp::Negate, y)).fold(0, |out, k| out | add(x, k)),
    }
}

fn multiply(x: u32, y: u32) -> u32 {
    let (x, y) = (x.min(y), x.max(y));
    match (x, y) {
        (UINT31, UINT31) => POSITIVE_INT,
        (UINT31, UINT32_HIGH) => POSITIVE_INT,
        (UINT31, BIG) => UINT31 | BIG | INFINITE,
        (UINT32_HIGH, UINT32_HIGH) => BIG,
        (UINT32_HIGH | BIG, BIG) => BIG | INFINITE,
        (UINT31, NEGATIVE) => NEGATIVE | MINUS_ZERO | INFINITE,
        (UINT32_HIGH | BIG, NEGATIVE) => NEGATIVE | INFINITE,
        (NEGATIVE, NEGATIVE) => POSITIVE_INT | INFINITE,
        (UINT31 | UINT32_HIGH | BIG, MINUS_ZERO) => MINUS_ZERO,
        (NEGATIVE | MINUS_ZERO, MINUS_ZERO) => UINT31,
        // `0 * inf` is `NaN`.
        (UINT31, INFINITE) | (INFINITE, FRACTION) => INFINITE | FRACTION,
        (MINUS_ZERO, INFINITE) => FRACTION,
        (_, INFINITE) => INFINITE,
        (MINUS_ZERO, FRACTION) => UINT31 | MINUS_ZERO | FRACTION,
        (UINT31, FRACTION) => FINITE | MINUS_ZERO | FRACTION,
        // Two small fractions underflow to zero.
        (FRACTION, FRACTION) => FINITE | MINUS_ZERO | FRACTION,
        _ => FINITE | FRACTION | INFINITE,
    }
}

fn divide(x: u32, y: u32) -> u32 {
    match (x, y) {
        // `NaN`.
        (INFINITE, INFINITE) | (MINUS_ZERO, MINUS_ZERO) => FRACTION,
        (INFINITE, FRACTION) => INFINITE | FRACTION,
        (INFINITE, _) => INFINITE,
        (_, INFINITE) => UINT31 | MINUS_ZERO,
        (UINT31, MINUS_ZERO) => FRACTION | INFINITE,
        (UINT32_HIGH | BIG | NEGATIVE, MINUS_ZERO) => INFINITE,
        (MINUS_ZERO, UINT31) => MINUS_ZERO | FRACTION,
        (MINUS_ZERO, UINT32_HIGH | BIG) => MINUS_ZERO,
        (MINUS_ZERO, NEGATIVE) => UINT31,
        // Zero is one of the smallest.
        (UINT31 | UINT32_HIGH | BIG, UINT31) => up_to(x) | FRACTION | INFINITE,
        (NEGATIVE, UINT31) => NEGATIVE | FRACTION | INFINITE,
        (UINT31, UINT32_HIGH | BIG) => UINT31 | FRACTION,
        (UINT32_HIGH, UINT32_HIGH) => UINT31 | FRACTION,
        (UINT32_HIGH, BIG) => FRACTION,
        (BIG, UINT32_HIGH | BIG) | (NEGATIVE, NEGATIVE) => POSITIVE_INT | FRACTION,
        (UINT31, NEGATIVE) => NEGATIVE | MINUS_ZERO | FRACTION,
        (UINT32_HIGH | BIG, NEGATIVE) | (NEGATIVE, UINT32_HIGH | BIG) => NEGATIVE | FRACTION,
        _ => NUM,
    }
}

fn truncating_divide(x: u32, y: u32) -> u32 {
    match (x, y) {
        (INFINITE, _) => 0,
        // The division by zero is not finite.
        (_, MINUS_ZERO) => 0,
        (MINUS_ZERO, _) | (_, INFINITE) => UINT31,
        (UINT32_HIGH, UINT32_HIGH | BIG) => UINT31,
        (UINT31 | UINT32_HIGH | BIG, UINT31 | UINT32_HIGH | BIG) => up_to(x),
        (UINT31 | UINT32_HIGH | BIG, NEGATIVE) => UINT31 | NEGATIVE,
        (NEGATIVE, UINT31 | UINT32_HIGH | BIG) => UINT31 | NEGATIVE,
        (NEGATIVE, NEGATIVE) => POSITIVE_INT,
        _ => FINITE,
    }
}

fn remainder(x: u32, y: u32) -> u32 {
    match (x, y) {
        // `NaN`.
        (INFINITE, _) | (_, MINUS_ZERO) => FRACTION,
        // `NaN` keeps being one.
        (_, INFINITE) => x,
        (FRACTION, UINT32_HIGH | BIG | NEGATIVE | UINT31) => FRACTION,
        (FRACTION, FRACTION) => FINITE | MINUS_ZERO | FRACTION,
        (MINUS_ZERO, UINT31 | FRACTION) => MINUS_ZERO | FRACTION,
        (MINUS_ZERO, _) => MINUS_ZERO,
        (NEGATIVE, UINT31 | FRACTION) => NEGATIVE | MINUS_ZERO | FRACTION,
        (NEGATIVE, _) => NEGATIVE | MINUS_ZERO,
        (_, UINT31) => UINT31 | FRACTION,
        (_, FRACTION) => up_to(x) | FRACTION,
        // Less than the divisor and up to the dividend.
        (_, UINT32_HIGH) => up_to(x.min(y)),
        (UINT32_HIGH, BIG) => UINT32_HIGH,
        (_, _) => up_to(x),
    }
}

fn modulo(x: u32, y: u32) -> u32 {
    let r = remainder(x, y);
    let mut out = r & !(NEGATIVE | MINUS_ZERO);
    if r & MINUS_ZERO != 0 {
        out |= UINT31;
    }
    // A negative remainder has the magnitude of the divisor added to it, which
    // rounds up to the divisor itself.
    let negative_fraction = x == FRACTION && r & FRACTION != 0;
    if r & NEGATIVE != 0 || negative_fraction {
        out |= match y {
            INFINITE => INFINITE,
            FRACTION => POSITIVE_INT | FRACTION,
            _ => up_to(y),
        };
    }
    out
}

/// The kind of one number.
pub fn kind_of(x: f64) -> u32 {
    if x.is_infinite() {
        INFINITE
    } else if x.is_nan() || x.trunc() != x {
        FRACTION
    } else if x == 0.0 {
        if x.is_sign_negative() {
            MINUS_ZERO
        } else {
            UINT31
        }
    } else if x < 0.0 {
        NEGATIVE
    } else if x < 2_147_483_648.0 {
        UINT31
    } else if x < 4_294_967_296.0 {
        UINT32_HIGH
    } else {
        BIG
    }
}

/// [`binary`] of two operands of the static type `int`. The operators but `/`
/// give an `int`: no fraction comes of them, only `NaN`, which stays with the
/// infinities ([`INFINITE`]). It is never lost: an operator that completes with a
/// `NaN` has a value.
pub fn int_binary(op: BinaryOp, a: u32, b: u32) -> u32 {
    let r = binary(op, as_int(a), as_int(b));
    if op == BinaryOp::Divide { r } else { as_int(r) }
}

/// The kinds of a number that has the static type `int`: a `FRACTION` can only be
/// `NaN`.
fn as_int(kinds: u32) -> u32 {
    if kinds & FRACTION != 0 {
        kinds & INT | INFINITE
    } else {
        kinds & INT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPS: [BinaryOp; 13] = [
        BinaryOp::Add,
        BinaryOp::Subtract,
        BinaryOp::Multiply,
        BinaryOp::Divide,
        BinaryOp::TruncatingDivide,
        BinaryOp::Modulo,
        BinaryOp::Remainder,
        BinaryOp::And,
        BinaryOp::Or,
        BinaryOp::Xor,
        BinaryOp::ShiftLeft,
        BinaryOp::ShiftRight,
        BinaryOp::ShiftRightUnsigned,
    ];

    fn to_uint32(x: f64) -> u32 {
        if !x.is_finite() {
            return 0;
        }
        (x.trunc() % 4_294_967_296.0) as i64 as u32
    }

    /// What `js_number.dart` computes; `None` when it throws.
    fn run(op: BinaryOp, a: f64, b: f64) -> Option<f64> {
        let shift = |f: &dyn Fn(u32) -> f64| {
            if b < 0.0 {
                None
            } else if b > 31.0 {
                Some(f(32))
            } else {
                Some(f(to_uint32(b)))
            }
        };
        let (x, y) = (to_uint32(a), to_uint32(b));
        let unsigned = |n: u32| x.checked_shr(n).unwrap_or(0) as f64;
        match op {
            BinaryOp::Add => Some(a + b),
            BinaryOp::Subtract => Some(a - b),
            BinaryOp::Multiply => Some(a * b),
            BinaryOp::Divide => Some(a / b),
            BinaryOp::TruncatingDivide => {
                let q = (a / b).trunc() + 0.0;
                q.is_finite().then_some(q)
            }
            BinaryOp::Remainder => Some(a % b),
            BinaryOp::Modulo => {
                let r = a % b;
                Some(if r == 0.0 {
                    0.0
                } else if r > 0.0 {
                    r
                } else if b < 0.0 {
                    r - b
                } else {
                    r + b
                })
            }
            BinaryOp::And => Some((x & y) as f64),
            BinaryOp::Or => Some((x | y) as f64),
            BinaryOp::Xor => Some((x ^ y) as f64),
            BinaryOp::ShiftLeft => shift(&|n| x.checked_shl(n).unwrap_or(0) as f64),
            BinaryOp::ShiftRightUnsigned => shift(&unsigned),
            BinaryOp::ShiftRight if a > 0.0 => shift(&unsigned),
            BinaryOp::ShiftRight => shift(&|n| ((x as i32) >> n.min(31)) as u32 as f64),
        }
    }

    fn samples() -> Vec<f64> {
        let mut l = vec![
            0.0,
            f64::INFINITY,
            f64::NAN,
            f64::MAX,
            f64::MIN_POSITIVE,
            5e-324,
        ];
        for e in [
            0, 1, 2, 5, 29, 30, 31, 32, 33, 51, 52, 53, 54, 63, 64, 500, 1022, 1023,
        ] {
            let p = 2f64.powi(e);
            for d in [-1.0, -0.5, 0.0, 0.5, 1.0, 1.5] {
                l.push(p + d);
            }
            l.push(1.0 / p);
            l.push(p.next_down());
            l.push(p.next_up());
        }
        l.extend([3.0, 5.5, 7.0, 10.0, 0.1, 1e-200, 1e200, 4_294_967_295.0]);
        let negative: Vec<f64> = l.iter().map(|x| -x).collect();
        l.extend(negative);
        l
    }

    /// The kinds a sample may have as an operand.
    fn kinds_of(x: f64) -> Vec<u32> {
        if x.is_nan() {
            vec![FRACTION, INFINITE]
        } else {
            vec![kind_of(x)]
        }
    }

    /// Every result is of a kind the table gives; and, of integers, the table has
    /// no kind that no operands give. The samples have not every rounding of a
    /// fraction, and the rules of the operators of bits are those of `dart2js`,
    /// which only know 31 bits from 32.
    #[test]
    fn the_kinds_of_the_results() {
        let samples = samples();
        for op in OPS {
            let mut seen = std::collections::BTreeMap::new();
            for &a in &samples {
                for &b in &samples {
                    let Some(r) = run(op, a, b) else { continue };
                    let k = kind_of(r);
                    for x in kinds_of(a) {
                        for y in kinds_of(b) {
                            assert!(binary(op, x, y) & k != 0, "{a} {op:?} {b} = {r}");
                            *seen.entry((x, y)).or_insert(0) |= k;
                        }
                    }
                }
            }
            for ((x, y), kinds) in seen {
                if (x | y) & FRACTION == 0 && op < BinaryOp::And {
                    assert_eq!(binary(op, x, y), kinds, "{op:?} of {x:#x} and {y:#x}");
                }
            }
        }
    }

    /// An operator of two `int`s that completes has a value, `NaN` included.
    #[test]
    fn int_operators_keep_nan() {
        let samples = samples();
        let ints = |x: &&f64| x.is_nan() || kind_of(**x) & INT != 0;
        for op in OPS {
            for &a in samples.iter().filter(ints) {
                for &b in samples.iter().filter(ints) {
                    let Some(r) = run(op, a, b) else { continue };
                    let k = if r.is_nan() && op != BinaryOp::Divide {
                        INFINITE
                    } else {
                        kind_of(r)
                    };
                    let of = |x: f64| if x.is_nan() { INFINITE } else { kind_of(x) };
                    assert!(
                        int_binary(op, of(a), of(b)) & k != 0,
                        "{a} {op:?} {b} = {r}"
                    );
                    // The caller may have the operand as a plain `NaN`.
                    assert!(int_binary(op, kind_of(a), kind_of(b)) & k != 0);
                }
            }
        }
        // `inf - inf`, `inf % 5` and `-0.0 * inf`.
        assert_eq!(int_binary(BinaryOp::Remainder, INFINITE, UINT31), INFINITE);
        assert_eq!(
            int_binary(BinaryOp::Multiply, MINUS_ZERO, INFINITE),
            INFINITE
        );
        assert!(int_binary(BinaryOp::Subtract, INFINITE, INFINITE) & INFINITE != 0);
    }

    #[test]
    fn unary_operators() {
        for a in samples() {
            for (op, r) in [
                (UnaryOp::Negate, -a),
                (UnaryOp::Abs, a.abs()),
                (UnaryOp::Not, !to_uint32(a) as f64),
            ] {
                assert!(unary(op, kind_of(a)) & kind_of(r) != 0, "{op:?} {a} = {r}");
            }
        }
    }

    /// The rules of `handleIntrinsifiedSelector` that the loops of a program live
    /// from.
    #[test]
    fn the_rules_of_dart2js() {
        use BinaryOp::*;
        assert_eq!(int_binary(Add, UINT31, UINT31), UINT32);
        assert_eq!(int_binary(Add, POSITIVE_INT, UINT31), POSITIVE_INT);
        assert_eq!(int_binary(Modulo, UINT31, UINT32_HIGH), UINT31);
        assert_eq!(int_binary(ShiftRight, UINT31, INT), UINT31);
        assert_eq!(int_binary(And, INT, UINT31), UINT31);
        assert_eq!(int_binary(TruncatingDivide, UINT31, UINT31), UINT31);
        for op in OPS.into_iter().filter(|&op| op != Divide) {
            assert_eq!(int_binary(op, INT, INT) & !INT, 0);
        }
    }
}
