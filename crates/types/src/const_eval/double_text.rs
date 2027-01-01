//! The digits of `double.toString`, by the same code as in the runtime of the programs: a
//! tie goes to the even digit, and the formatting of Rust rounds it up.
#![allow(clippy::all)]

include!("../../../runtime/src/double_shortest.rs");

/// The shortest digits of the finite `d > 0` that read back as it, and the decimal
/// exponent of the first one.
pub(super) fn shortest(d: f64) -> (String, i32) {
    let mut digits = [0; 17];
    let (n, exponent) = shortest_digits(d, &mut digits);
    (
        digits[..n].iter().map(|&c| char::from(c)).collect(),
        exponent,
    )
}
