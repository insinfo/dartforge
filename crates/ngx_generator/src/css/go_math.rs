//! The functions of Go's `math` package that the colors need (from FreeBSD's msun
//! and the Cephes library; BSD license, The Go Authors). Those of the platform
//! differ in the last bit of some results, which is enough to write another color.

// The constants are written as in the original.
#![allow(clippy::excessive_precision)]

use std::f64::consts::{LN_2, LOG2_E, PI, SQRT_2};

pub(crate) fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

pub(crate) fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

pub(crate) fn cbrt(mut x: f64) -> f64 {
    const B1: u64 = 715094163;
    const B2: u64 = 696219795;
    const C: f64 = 5.42857142857142815906e-01;
    const D: f64 = -7.05306122448979611050e-01;
    const E: f64 = 1.41428571428571436819e+00;
    const F: f64 = 1.60714285714285720630e+00;
    const G: f64 = 3.57142857142857150787e-01;
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let is_negative = x < 0.0;
    x = x.abs();
    let third = |x: f64, b: u64| f64::from_bits(x.to_bits() / 3 + (b << 32));
    let mut t = if x < f64::MIN_POSITIVE {
        third((1_u64 << 54) as f64 * x, B2)
    } else {
        third(x, B1)
    };
    let mut r = t * t / x;
    let mut s = C + r * t;
    t *= G + F / (s + E + D / s);
    t = f64::from_bits((t.to_bits() & 0x7FFF_FFFF_C000_0000) + (1 << 30));
    s = t * t;
    r = x / s;
    let w = t + t;
    r = (r - t) / (w + r);
    t += t * r;
    if is_negative { -t } else { t }
}

/// The fraction, in [0.5, 1), and the exponent.
fn frexp(mut f: f64) -> (f64, i64) {
    if f == 0.0 || !f.is_finite() {
        return (f, 0);
    }
    let mut exponent = 0;
    if f.abs() < f64::MIN_POSITIVE {
        f *= (1_u64 << 52) as f64;
        exponent = -52;
    }
    let bits = f.to_bits();
    exponent += (bits >> 52 & 0x7ff) as i64 - 1022;
    (f64::from_bits(bits & !(0x7ff << 52) | 1022 << 52), exponent)
}

fn ldexp(f: f64, exponent: i64) -> f64 {
    let power = |e: i64| 2_f64.powi(e.clamp(-100_000, 100_000) as i32);
    // In two steps: the power alone may be too large or too small.
    let half = exponent / 2;
    f * power(half) * power(exponent - half)
}

const LN2_HI: f64 = 6.93147180369123816490e-01;
const LN2_LO: f64 = 1.90821492927058770002e-10;

fn log(x: f64) -> f64 {
    if x.is_nan() || x == f64::INFINITY {
        return x;
    }
    if x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    let (mut f1, mut ki) = frexp(x);
    if f1 < SQRT_2 / 2.0 {
        f1 *= 2.0;
        ki -= 1;
    }
    let f = f1 - 1.0;
    let k = ki as f64;
    let s = f / (2.0 + f);
    let s2 = s * s;
    let s4 = s2 * s2;
    let t1 = s2
        * (6.666666666666735130e-01
            + s4 * (2.857142874366239149e-01
                + s4 * (1.818357216161805012e-01 + s4 * 1.479819860511658591e-01)));
    let t2 = s4
        * (3.999999999940941908e-01
            + s4 * (2.222219843214978396e-01 + s4 * 1.531383769920937332e-01));
    let r = t1 + t2;
    let hfsq = 0.5 * f * f;
    k * LN2_HI - ((hfsq - (s * (hfsq + r) + k * LN2_LO)) - f)
}

pub(crate) fn log2(x: f64) -> f64 {
    let (fraction, exponent) = frexp(x);
    if fraction == 0.5 {
        return (exponent - 1) as f64;
    }
    log(fraction) * (1.0 / LN_2) + exponent as f64
}

fn exp(x: f64) -> f64 {
    if x.is_nan() || x == f64::INFINITY {
        return x;
    }
    if x == f64::NEG_INFINITY {
        return 0.0;
    }
    if x > 7.09782712893383973096e+02 {
        return f64::INFINITY;
    }
    if x < -7.45133219101941108420e+02 {
        return 0.0;
    }
    if -3.725290298461914e-9 < x && x < 3.725290298461914e-9 {
        return 1.0 + x;
    }
    let k = if x < 0.0 {
        (LOG2_E * x - 0.5).trunc()
    } else {
        (LOG2_E * x + 0.5).trunc()
    };
    let hi = x - k * LN2_HI;
    let lo = k * LN2_LO;
    let r = hi - lo;
    let t = r * r;
    let c = r - t
        * (1.66666666666666657415e-01
            + t * (-2.77777777770155933842e-03
                + t * (6.61375632143793436117e-05
                    + t * (-1.65339022054652515390e-06 + t * 4.13813679705723846039e-08))));
    let y = 1.0 - ((lo - (r * c) / (2.0 - c)) - hi);
    ldexp(y, k as i64)
}

pub(crate) fn pow(x: f64, y: f64) -> f64 {
    if y == 0.0 || x == 1.0 {
        return 1.0;
    }
    if y == 1.0 {
        return x;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 || x.is_infinite() || y.is_infinite() {
        return x.powf(y);
    }
    if y == 0.5 {
        return x.sqrt();
    }
    if y == -0.5 {
        return 1.0 / x.sqrt();
    }
    let mut yi = y.abs().trunc();
    let mut yf = y.abs() - yi;
    if yf != 0.0 && x < 0.0 {
        return f64::NAN;
    }
    if yi >= 9.223372036854775808e18 {
        return x.powf(y);
    }
    // The answer is a1 * 2**ae.
    let mut a1 = 1.0;
    let mut ae = 0;
    if yf != 0.0 {
        if yf > 0.5 {
            yf -= 1.0;
            yi += 1.0;
        }
        a1 = exp(yf * log(x));
    }
    let (mut x1, mut xe) = frexp(x);
    let mut i = yi as i64;
    while i != 0 {
        if !(-4096..=4096).contains(&xe) {
            ae += xe;
            break;
        }
        if i & 1 == 1 {
            a1 *= x1;
            ae += xe;
        }
        x1 *= x1;
        xe <<= 1;
        if x1 < 0.5 {
            x1 += x1;
            xe -= 1;
        }
        i >>= 1;
    }
    if y < 0.0 {
        a1 = 1.0 / a1;
        ae = -ae;
    }
    ldexp(a1, ae)
}

/// The octant of `x`, which is positive, and its offset in it.
fn octant(x: f64) -> (u64, f64) {
    const PI4A: f64 = 7.85398125648498535156e-1;
    const PI4B: f64 = 3.77489470793079817668e-8;
    const PI4C: f64 = 2.69515142907905952645e-15;
    let mut j = (x * (4.0 / PI)).trunc() as u64;
    j += j & 1;
    let y = j as f64;
    (j & 7, ((x - y * PI4A) - y * PI4B) - y * PI4C)
}

/// From this value on, Go reduces the arguments in another way. No color has such a
/// hue.
const REDUCE_THRESHOLD: f64 = 536870912.0;

fn sin_series(z: f64) -> f64 {
    let zz = z * z;
    z + z
        * zz
        * ((((((1.58962301576546568060e-10 * zz) + -2.50507477628578072866e-8) * zz
            + 2.75573136213857245213e-6)
            * zz
            + -1.98412698295895385996e-4)
            * zz
            + 8.33333333332211858878e-3)
            * zz
            + -1.66666666666666307295e-1)
}

fn cos_series(z: f64) -> f64 {
    let zz = z * z;
    1.0 - 0.5 * zz
        + zz * zz
            * ((((((-1.13585365213876817300e-11 * zz) + 2.08757008419747316778e-9) * zz
                + -2.75573141792967388112e-7)
                * zz
                + 2.48015872888517045348e-5)
                * zz
                + -1.38888888888730564116e-3)
                * zz
                + 4.16666666666665929218e-2)
}

pub(crate) fn cos(x: f64) -> f64 {
    let x = x.abs();
    if !x.is_finite() {
        return f64::NAN;
    }
    if x >= REDUCE_THRESHOLD {
        return x.cos();
    }
    let (mut j, z) = octant(x);
    let mut is_negative = false;
    if j > 3 {
        j -= 4;
        is_negative = true;
    }
    is_negative ^= j > 1;
    let y = if j == 1 || j == 2 {
        sin_series(z)
    } else {
        cos_series(z)
    };
    if is_negative { -y } else { y }
}

pub(crate) fn sin(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return f64::NAN;
    }
    if x.abs() >= REDUCE_THRESHOLD {
        return x.sin();
    }
    let (mut j, z) = octant(x.abs());
    let mut is_negative = x < 0.0;
    if j > 3 {
        j -= 4;
        is_negative = !is_negative;
    }
    let y = if j == 1 || j == 2 {
        cos_series(z)
    } else {
        sin_series(z)
    };
    if is_negative { -y } else { y }
}

fn xatan(x: f64) -> f64 {
    let z = x * x;
    let z = z
        * ((((-8.750608600031904122785e-01 * z + -1.615753718733365076637e+01) * z
            + -7.500855792314704667340e+01)
            * z
            + -1.228866684490136173410e+02)
            * z
            + -6.485021904942025371773e+01)
        / (((((z + 2.485846490142306297962e+01) * z + 1.650270098316988542046e+02) * z
            + 4.328810604912902668951e+02)
            * z
            + 4.853903996359136964868e+02)
            * z
            + 1.945506571482613964425e+02);
    x * z + x
}

fn satan(x: f64) -> f64 {
    const MORE_BITS: f64 = 6.123233995736765886130e-17;
    const TAN_3_PI_8: f64 = 2.41421356237309504880;
    if x <= 0.66 {
        return xatan(x);
    }
    if x > TAN_3_PI_8 {
        return PI / 2.0 - xatan(1.0 / x) + MORE_BITS;
    }
    PI / 4.0 + xatan((x - 1.0) / (x + 1.0)) + 0.5 * MORE_BITS
}

pub(crate) fn atan2(y: f64, x: f64) -> f64 {
    if y == 0.0 || x == 0.0 || !y.is_finite() || !x.is_finite() {
        return y.atan2(x);
    }
    let t = y / x;
    let q = if t == 0.0 {
        t
    } else if t > 0.0 {
        satan(t)
    } else {
        -satan(-t)
    };
    if x < 0.0 {
        return if q <= 0.0 { q + PI } else { q - PI };
    }
    q
}

/// Writes a number with some decimals, as Go does.
pub(crate) fn fixed(x: f64, decimals: usize) -> String {
    if x.is_infinite() {
        return if x > 0.0 { "+Inf" } else { "-Inf" }.to_string();
    }
    format!("{x:.decimals$}")
}
