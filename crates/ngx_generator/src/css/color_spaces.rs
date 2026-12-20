//! Conversions between color spaces (`internal/css_parser/css_color_spaces.go`).
//! The order of the operations is the one of the official compiler: another one
//! changes the last bit of some results.

// The constants are written as in the original.
#![allow(clippy::excessive_precision)]

use std::f64::consts::PI;

use super::go_math::{atan2, cbrt, cos, max, min, pow, sin};

pub(crate) type Color = (f64, f64, f64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ColorSpace {
    A98Rgb,
    DisplayP3,
    Hsl,
    Hwb,
    Lab,
    Lch,
    Oklab,
    Oklch,
    ProphotoRgb,
    Rec2020,
    Srgb,
    SrgbLinear,
    XyzD50,
    XyzD65,
}

impl ColorSpace {
    /// The space with a name in lower case.
    pub fn of(name: &str) -> Option<Self> {
        Some(match name {
            "a98-rgb" => ColorSpace::A98Rgb,
            "display-p3" => ColorSpace::DisplayP3,
            "hsl" => ColorSpace::Hsl,
            "hwb" => ColorSpace::Hwb,
            "lab" => ColorSpace::Lab,
            "lch" => ColorSpace::Lch,
            "oklab" => ColorSpace::Oklab,
            "oklch" => ColorSpace::Oklch,
            "prophoto-rgb" => ColorSpace::ProphotoRgb,
            "rec2020" => ColorSpace::Rec2020,
            "srgb" => ColorSpace::Srgb,
            "srgb-linear" => ColorSpace::SrgbLinear,
            "xyz-d50" => ColorSpace::XyzD50,
            "xyz" | "xyz-d65" => ColorSpace::XyzD65,
            _ => return None,
        })
    }

    pub fn is_polar(self) -> bool {
        matches!(
            self,
            ColorSpace::Hsl | ColorSpace::Hwb | ColorSpace::Lch | ColorSpace::Oklch
        )
    }
}

fn each((r, g, b): Color, f: impl Fn(f64) -> f64) -> Color {
    (f(r), f(g), f(b))
}

fn multiply(a: &[f64; 9], (b0, b1, b2): Color) -> Color {
    (
        b0 * a[0] + b1 * a[1] + b2 * a[2],
        b0 * a[3] + b1 * a[4] + b2 * a[5],
        b0 * a[6] + b1 * a[7] + b2 * a[8],
    )
}

pub(crate) fn lin_srgb(c: Color) -> Color {
    each(c, |v| {
        let abs = v.abs();
        if abs < 0.04045 {
            return v / 12.92;
        }
        pow((abs + 0.055) / 1.055, 2.4).copysign(v)
    })
}

pub(crate) fn gam_srgb(c: Color) -> Color {
    each(c, |v| {
        let abs = v.abs();
        if abs > 0.0031308 {
            return (pow(abs, 1.0 / 2.4) * 1.055 - 0.055).copysign(v);
        }
        v * 12.92
    })
}

pub(crate) fn lin_srgb_to_xyz(c: Color) -> Color {
    const M: [f64; 9] = [
        506752.0 / 1228815.0,
        87881.0 / 245763.0,
        12673.0 / 70218.0,
        87098.0 / 409605.0,
        175762.0 / 245763.0,
        12673.0 / 175545.0,
        7918.0 / 409605.0,
        87881.0 / 737289.0,
        1001167.0 / 1053270.0,
    ];
    multiply(&M, c)
}

pub(crate) fn xyz_to_lin_srgb(c: Color) -> Color {
    const M: [f64; 9] = [
        12831.0 / 3959.0,
        -329.0 / 214.0,
        -1974.0 / 3959.0,
        -851781.0 / 878810.0,
        1648619.0 / 878810.0,
        36519.0 / 878810.0,
        705.0 / 12673.0,
        -2585.0 / 12673.0,
        705.0 / 667.0,
    ];
    multiply(&M, c)
}

fn lin_p3_to_xyz(c: Color) -> Color {
    const M: [f64; 9] = [
        608311.0 / 1250200.0,
        189793.0 / 714400.0,
        198249.0 / 1000160.0,
        35783.0 / 156275.0,
        247089.0 / 357200.0,
        198249.0 / 2500400.0,
        0.0 / 1.0,
        32229.0 / 714400.0,
        5220557.0 / 5000800.0,
    ];
    multiply(&M, c)
}

fn xyz_to_lin_p3(c: Color) -> Color {
    const M: [f64; 9] = [
        446124.0 / 178915.0,
        -333277.0 / 357830.0,
        -72051.0 / 178915.0,
        -14852.0 / 17905.0,
        63121.0 / 35810.0,
        423.0 / 17905.0,
        11844.0 / 330415.0,
        -50337.0 / 660830.0,
        316169.0 / 330415.0,
    ];
    multiply(&M, c)
}

fn lin_prophoto(c: Color) -> Color {
    each(c, |v| {
        let abs = v.abs();
        if abs <= 16.0 / 512.0 {
            return v / 16.0;
        }
        pow(abs, 1.8).copysign(v)
    })
}

fn gam_prophoto(c: Color) -> Color {
    each(c, |v| {
        let abs = v.abs();
        if abs >= 1.0 / 512.0 {
            return pow(abs, 1.0 / 1.8).copysign(v);
        }
        v * 16.0
    })
}

fn lin_prophoto_to_xyz(c: Color) -> Color {
    const M: [f64; 9] = [
        0.7977604896723027,
        0.13518583717574031,
        0.0313493495815248,
        0.2880711282292934,
        0.7118432178101014,
        0.00008565396060525902,
        0.0,
        0.0,
        0.8251046025104601,
    ];
    multiply(&M, c)
}

fn xyz_to_lin_prophoto(c: Color) -> Color {
    const M: [f64; 9] = [
        1.3457989731028281,
        -0.25558010007997534,
        -0.05110628506753401,
        -0.5446224939028347,
        1.5082327413132781,
        0.02053603239147973,
        0.0,
        0.0,
        1.2119675456389454,
    ];
    multiply(&M, c)
}

fn lin_a98_rgb(c: Color) -> Color {
    each(c, |v| pow(v.abs(), 563.0 / 256.0).copysign(v))
}

fn gam_a98_rgb(c: Color) -> Color {
    each(c, |v| pow(v.abs(), 256.0 / 563.0).copysign(v))
}

fn lin_a98_rgb_to_xyz(c: Color) -> Color {
    const M: [f64; 9] = [
        573536.0 / 994567.0,
        263643.0 / 1420810.0,
        187206.0 / 994567.0,
        591459.0 / 1989134.0,
        6239551.0 / 9945670.0,
        374412.0 / 4972835.0,
        53769.0 / 1989134.0,
        351524.0 / 4972835.0,
        4929758.0 / 4972835.0,
    ];
    multiply(&M, c)
}

fn xyz_to_lin_a98_rgb(c: Color) -> Color {
    const M: [f64; 9] = [
        1829569.0 / 896150.0,
        -506331.0 / 896150.0,
        -308931.0 / 896150.0,
        -851781.0 / 878810.0,
        1648619.0 / 878810.0,
        36519.0 / 878810.0,
        16779.0 / 1248040.0,
        -147721.0 / 1248040.0,
        1266979.0 / 1248040.0,
    ];
    multiply(&M, c)
}

const ALPHA_2020: f64 = 1.09929682680944;
const BETA_2020: f64 = 0.018053968510807;
const ALPHA_2020_MINUS_1: f64 = 0.09929682680944;
const BETA_2020_TIMES_4_5: f64 = 0.0812428582986315;

fn lin_2020(c: Color) -> Color {
    each(c, |v| {
        let abs = v.abs();
        if abs < BETA_2020_TIMES_4_5 {
            return v / 4.5;
        }
        pow((abs + ALPHA_2020_MINUS_1) / ALPHA_2020, 1.0 / 0.45).copysign(v)
    })
}

fn gam_2020(c: Color) -> Color {
    each(c, |v| {
        let abs = v.abs();
        if abs > BETA_2020 {
            return (pow(abs, 0.45) * ALPHA_2020 - ALPHA_2020_MINUS_1).copysign(v);
        }
        v * 4.5
    })
}

fn lin_2020_to_xyz(c: Color) -> Color {
    const M: [f64; 9] = [
        63426534.0 / 99577255.0,
        20160776.0 / 139408157.0,
        47086771.0 / 278816314.0,
        26158966.0 / 99577255.0,
        472592308.0 / 697040785.0,
        8267143.0 / 139408157.0,
        0.0 / 1.0,
        19567812.0 / 697040785.0,
        295819943.0 / 278816314.0,
    ];
    multiply(&M, c)
}

fn xyz_to_lin_2020(c: Color) -> Color {
    const M: [f64; 9] = [
        30757411.0 / 17917100.0,
        -6372589.0 / 17917100.0,
        -4539589.0 / 17917100.0,
        -19765991.0 / 29648200.0,
        47925759.0 / 29648200.0,
        467509.0 / 29648200.0,
        792561.0 / 44930125.0,
        -1921689.0 / 44930125.0,
        42328811.0 / 44930125.0,
    ];
    multiply(&M, c)
}

fn d65_to_d50(c: Color) -> Color {
    const M: [f64; 9] = [
        1.0479297925449969,
        0.022946870601609652,
        -0.05019226628920524,
        0.02962780877005599,
        0.9904344267538799,
        -0.017073799063418826,
        -0.009243040646204504,
        0.015055191490298152,
        0.7518742814281371,
    ];
    multiply(&M, c)
}

fn d50_to_d65(c: Color) -> Color {
    const M: [f64; 9] = [
        0.955473421488075,
        -0.02309845494876471,
        0.06325924320057072,
        -0.0283697093338637,
        1.0099953980813041,
        0.021041441191917323,
        0.012314014864481998,
        -0.020507649298898964,
        1.330365926242124,
    ];
    multiply(&M, c)
}

const D50_X: f64 = 0.9642956764295676;
const D50_Z: f64 = 0.8251046025104602;
const EPSILON: f64 = 216.0 / 24389.0;
const KAPPA: f64 = 24389.0 / 27.0;

fn xyz_to_lab((x, y, z): Color) -> Color {
    let f = |v: f64| {
        if v > EPSILON {
            cbrt(v)
        } else {
            (v * KAPPA + 16.0) / 116.0
        }
    };
    let (f0, f1, f2) = (f(x / D50_X), f(y), f(z / D50_Z));
    (f1 * 116.0 - 16.0, (f0 - f1) * 500.0, (f1 - f2) * 200.0)
}

fn lab_to_xyz((l, a, b): Color) -> Color {
    let f1 = (l + 16.0) / 116.0;
    let f0 = a / 500.0 + f1;
    let f2 = f1 - b / 200.0;
    let cubed = |f: f64| {
        let cube = f * f * f;
        if cube > EPSILON {
            cube
        } else {
            (f * 116.0 - 16.0) / KAPPA
        }
    };
    let y = if l > 8.0 {
        let y = (l + 16.0) / 116.0;
        y * y * y
    } else {
        l / KAPPA
    };
    (cubed(f0) * D50_X, y, cubed(f2) * D50_Z)
}

fn lab_to_lch((l, a, b): Color) -> Color {
    let mut hue = atan2(b, a) * (180.0 / PI);
    if hue < 0.0 {
        hue += 360.0;
    }
    (l, (a * a + b * b).sqrt(), hue)
}

fn lch_to_lab((l, c, h): Color) -> Color {
    (l, cos(h * (PI / 180.0)) * c, sin(h * (PI / 180.0)) * c)
}

fn xyz_to_oklab(c: Color) -> Color {
    const XYZ_TO_LMS: [f64; 9] = [
        0.8190224432164319,
        0.3619062562801221,
        -0.12887378261216414,
        0.0329836671980271,
        0.9292868468965546,
        0.03614466816999844,
        0.048177199566046255,
        0.26423952494422764,
        0.6335478258136937,
    ];
    const LMS_TO_OKLAB: [f64; 9] = [
        0.2104542553,
        0.7936177850,
        -0.0040720468,
        1.9779984951,
        -2.4285922050,
        0.4505937099,
        0.0259040371,
        0.7827717662,
        -0.8086757660,
    ];
    multiply(&LMS_TO_OKLAB, each(multiply(&XYZ_TO_LMS, c), cbrt))
}

fn oklab_to_xyz(c: Color) -> Color {
    const LMS_TO_XYZ: [f64; 9] = [
        1.2268798733741557,
        -0.5578149965554813,
        0.28139105017721583,
        -0.04057576262431372,
        1.1122868293970594,
        -0.07171106666151701,
        -0.07637294974672142,
        -0.4214933239627914,
        1.5869240244272418,
    ];
    const OKLAB_TO_LMS: [f64; 9] = [
        0.99999999845051981432,
        0.39633779217376785678,
        0.21580375806075880339,
        1.0000000088817607767,
        -0.1055613423236563494,
        -0.063854174771705903402,
        1.0000000546724109177,
        -0.089484182094965759684,
        -1.2914855378640917399,
    ];
    multiply(&LMS_TO_XYZ, each(multiply(&OKLAB_TO_LMS, c), |v| v * v * v))
}

/// The color in sRGB that is nearest to one that may be out of it.
pub(crate) fn gamut_mapping_xyz_to_srgb(xyz: Color) -> Color {
    let (l, mut c, h) = lab_to_lch(xyz_to_oklab(xyz));
    if l >= 1.0 || l <= 0.0 {
        return (l, l, l);
    }
    let to_srgb = |c| gam_srgb(xyz_to_lin_srgb(oklab_to_xyz(lch_to_lab((l, c, h)))));
    let to_oklab = |rgb| xyz_to_oklab(lin_srgb_to_xyz(lin_srgb(rgb)));
    let is_inside = |(r, g, b): Color| [r, g, b].iter().all(|v| (0.0..=1.0).contains(v));
    let mut rgb = to_srgb(c);
    if is_inside(rgb) {
        return rgb;
    }
    let clip = |v: f64| v.clamp(0.0, 1.0);
    let (mut low, mut high) = (0.0, c);
    while high - low > 0.0001 {
        c = (low + high) / 2.0;
        rgb = to_srgb(c);
        if is_inside(rgb) {
            low = c;
            continue;
        }
        let clipped = each(rgb, clip);
        let (l1, a1, b1) = to_oklab(clipped);
        let (l2, a2, b2) = to_oklab(rgb);
        let (dl, da, db) = (l1 - l2, a1 - a2, b1 - b2);
        if (dl * dl + da * da + db * db).sqrt() < 0.02 {
            return clipped;
        }
        high = c;
    }
    rgb
}

fn hsl_to_rgb((hue, sat, light): Color) -> Color {
    let hue = hue / 360.0;
    let hue = (hue - hue.floor()) * 360.0;
    let (sat, light) = (sat / 100.0, light / 100.0);
    let f = |n: f64| {
        let k = (hue / 30.0 + n) / 12.0;
        let k = (k - k.floor()) * 12.0;
        let a = min(light, -light + 1.0) * sat;
        light - max(-1.0, min(min(k - 3.0, -k + 9.0), 1.0)) * a
    };
    (f(0.0), f(8.0), f(4.0))
}

fn rgb_to_hsl((red, green, blue): Color) -> Color {
    let high = max(max(red, green), blue);
    let low = min(min(red, green), blue);
    let mut hue = f64::NAN;
    let mut sat = 0.0;
    let light = (low + high) / 2.0;
    let d = high - low;
    if d != 0.0 {
        let div = min(light, -light + 1.0);
        if div != 0.0 {
            sat = (high - light) / div;
        }
        if high == red {
            hue = (green - blue) / d;
            if green < blue {
                hue += 6.0;
            }
        } else if high == green {
            hue = (blue - red) / d + 2.0;
        } else if high == blue {
            hue = (red - green) / d + 4.0;
        }
        hue *= 60.0;
    }
    (hue, sat * 100.0, light * 100.0)
}

fn hwb_to_rgb((hue, white, black): Color) -> Color {
    let (white, black) = (white / 100.0, black / 100.0);
    if white + black >= 1.0 {
        let gray = white / (white + black);
        return (gray, gray, gray);
    }
    let delta = -(white + black) + 1.0;
    each(hsl_to_rgb((hue, 100.0, 50.0)), |v| delta * v + white)
}

fn rgb_to_hwb(c @ (red, green, blue): Color) -> Color {
    let white = min(min(red, green), blue);
    let black = -max(max(red, green), blue) + 1.0;
    (rgb_to_hsl(c).0, white * 100.0, black * 100.0)
}

pub(crate) fn from_xyz(c: Color, space: ColorSpace) -> Color {
    match space {
        ColorSpace::A98Rgb => gam_a98_rgb(xyz_to_lin_a98_rgb(c)),
        ColorSpace::DisplayP3 => gam_srgb(xyz_to_lin_p3(c)),
        ColorSpace::Hsl => rgb_to_hsl(gam_srgb(xyz_to_lin_srgb(c))),
        ColorSpace::Hwb => rgb_to_hwb(gam_srgb(xyz_to_lin_srgb(c))),
        ColorSpace::Lab => xyz_to_lab(d65_to_d50(c)),
        ColorSpace::Lch => lab_to_lch(xyz_to_lab(d65_to_d50(c))),
        ColorSpace::Oklab => xyz_to_oklab(c),
        ColorSpace::Oklch => lab_to_lch(xyz_to_oklab(c)),
        ColorSpace::ProphotoRgb => gam_prophoto(xyz_to_lin_prophoto(d65_to_d50(c))),
        ColorSpace::Rec2020 => gam_2020(xyz_to_lin_2020(c)),
        ColorSpace::Srgb => gam_srgb(xyz_to_lin_srgb(c)),
        ColorSpace::SrgbLinear => xyz_to_lin_srgb(c),
        ColorSpace::XyzD50 => d65_to_d50(c),
        ColorSpace::XyzD65 => c,
    }
}

pub(crate) fn to_xyz(c: Color, space: ColorSpace) -> Color {
    match space {
        ColorSpace::A98Rgb => lin_a98_rgb_to_xyz(lin_a98_rgb(c)),
        ColorSpace::DisplayP3 => lin_p3_to_xyz(lin_srgb(c)),
        ColorSpace::Hsl => lin_srgb_to_xyz(lin_srgb(hsl_to_rgb(c))),
        ColorSpace::Hwb => lin_srgb_to_xyz(lin_srgb(hwb_to_rgb(c))),
        ColorSpace::Lab => d50_to_d65(lab_to_xyz(c)),
        ColorSpace::Lch => d50_to_d65(lab_to_xyz(lch_to_lab(c))),
        ColorSpace::Oklab => oklab_to_xyz(c),
        ColorSpace::Oklch => oklab_to_xyz(lch_to_lab(c)),
        ColorSpace::ProphotoRgb => d50_to_d65(lin_prophoto_to_xyz(lin_prophoto(c))),
        ColorSpace::Rec2020 => lin_2020_to_xyz(lin_2020(c)),
        ColorSpace::Srgb => lin_srgb_to_xyz(lin_srgb(c)),
        ColorSpace::SrgbLinear => lin_srgb_to_xyz(c),
        ColorSpace::XyzD50 => d50_to_d65(c),
        ColorSpace::XyzD65 => c,
    }
}
