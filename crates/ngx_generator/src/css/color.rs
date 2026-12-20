//! Colors (`internal/css_parser/css_decls_color.go`).

use super::ast::{Token, equal_fold, parse_float};
use super::color_spaces::{
    Color, ColorSpace, gam_srgb, gamut_mapping_xyz_to_srgb, to_xyz, xyz_to_lin_srgb,
};
use super::color_tables::{ALPHA, NAMES};
use super::compat::feature;
use super::go_math::fixed;
use super::lexer::T;
use super::parser::Parser;

/// Tells that a color was left as it is because it is not in sRGB. Without it,
/// the nearest color of sRGB is taken.
pub(crate) type WouldClip<'a> = Option<&'a mut bool>;

fn named(name: &str) -> Option<u32> {
    let name = name.to_lowercase();
    let i = NAMES.binary_search_by(|(n, _)| (*n).cmp(&name)).ok()?;
    Some(NAMES[i].1)
}

/// The digits as a number of 32 bits.
fn parse_hex(text: &str) -> Option<u32> {
    text.chars()
        .try_fold(0_u32, |n, c| Some(n << 4 | c.to_digit(16)?))
}

/// 0xABCD as 0xAABBCCDD.
fn expand_hex(v: u32) -> u32 {
    (v & 0xF000) << 16 | (v & 0xFF00) << 12 | (v & 0x0FF0) << 8 | (v & 0x00FF) << 4 | v & 0x000F
}

pub(crate) fn channels(hex: u32) -> [u32; 4] {
    hex.to_be_bytes().map(u32::from)
}

fn number_text(a: f64) -> String {
    let text = fixed(a, 3);
    let text = text.trim_end_matches('0');
    text.strip_suffix('.').unwrap_or(text).to_string()
}

pub(crate) fn degrees(token: &Token) -> Option<f64> {
    match token.kind {
        T::Number => parse_float(&token.text),
        T::Dimension => {
            let value = parse_float(token.dimension_value())?;
            match token.dimension_unit() {
                "deg" => Some(value),
                "grad" => Some(value * (360.0 / 400.0)),
                "rad" => Some(value * (180.0 / std::f64::consts::PI)),
                "turn" => Some(value * 360.0),
                _ => None,
            }
        }
        _ => None,
    }
}

fn alpha_percentage_to_number(token: Token) -> Token {
    match parse_float(token.percentage()).filter(|_| token.kind == T::Percentage) {
        Some(value) => Token {
            kind: T::Number,
            text: number_text(value / 100.0),
            ..token
        },
        None => token,
    }
}

/// A color, and its alpha channel in the last byte of `hex`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ParsedColor {
    /// The color in XYZ, for one that names a color space.
    pub xyz: Option<Color>,
    pub hex: u32,
}

pub(crate) fn looks_like_color(token: &Token) -> bool {
    match token.kind {
        T::Ident => named(&token.text).is_some(),
        T::Hash => {
            matches!(token.text.encode_utf16().count(), 3 | 4 | 6 | 8)
                && parse_hex(&token.text).is_some()
        }
        T::Function => matches!(
            token.text.to_lowercase().as_str(),
            "color-mix"
                | "color"
                | "hsl"
                | "hsla"
                | "hwb"
                | "lab"
                | "lch"
                | "oklab"
                | "oklch"
                | "rgb"
                | "rgba"
        ),
        _ => false,
    }
}

/// The three values of a function and its alpha, in `(1 2 3)` and
/// `(1 2 3 / 4)` and, when `commas`, `(1, 2, 3)` and `(1, 2, 3, 4)`.
fn arguments(args: &[Token], commas: bool) -> Option<([&Token; 3], Option<&Token>)> {
    let is = |i: usize, kind| args[i].kind == kind;
    match args.len() {
        3 => Some(([&args[0], &args[1], &args[2]], None)),
        5 if commas && is(1, T::Comma) && is(3, T::Comma) => {
            Some(([&args[0], &args[2], &args[4]], None))
        }
        5 if is(3, T::DelimSlash) => Some(([&args[0], &args[1], &args[2]], Some(&args[4]))),
        7 if commas && is(1, T::Comma) && is(3, T::Comma) && is(5, T::Comma) => {
            Some(([&args[0], &args[2], &args[4]], Some(&args[6])))
        }
        _ => None,
    }
}

pub(crate) fn parse_color(token: &Token) -> Option<ParsedColor> {
    let plain = |hex| Some(ParsedColor { xyz: None, hex });
    let text = &token.text;
    match token.kind {
        T::Ident => return plain(named(text)?),
        T::Hash => {
            let hex = parse_hex(text);
            return match text.len() {
                3 => plain(expand_hex(hex?) << 8 | 0xFF),
                4 => plain(expand_hex(hex?)),
                6 => plain(hex? << 8 | 0xFF),
                8 => plain(hex?),
                _ => None,
            };
        }
        T::Function => {}
        _ => return None,
    }
    let name = text.to_lowercase();
    let args = token.children.as_deref()?;
    let in_space = |color, space, alpha: Option<&Token>| {
        Some(ParsedColor {
            xyz: Some(to_xyz(color, space)),
            hex: alpha_byte(alpha)?,
        })
    };
    match name.as_str() {
        "rgb" | "rgba" => {
            let (rgb, alpha) = arguments(args, true)?;
            let mut hex = 0;
            for v in rgb {
                hex = hex << 8 | color_byte(v, 1.0)?;
            }
            plain(hex << 8 | alpha_byte(alpha)?)
        }
        "hsl" | "hsla" | "hwb" => {
            let is_hwb = name == "hwb";
            let ([h, a, b], alpha) = arguments(args, !is_hwb)?;
            let (h, a, b) = (degrees(h)?, a.clamped_fraction()?, b.clamped_fraction()?);
            let alpha = alpha_byte(alpha)?;
            let rgb = if is_hwb {
                hwb_to_rgb(h, a, b)
            } else {
                hsl_to_rgb(h, a, b)
            };
            plain(pack(rgb, alpha))
        }
        "color" => {
            let alpha = match args.len() {
                4 => None,
                6 if args[4].kind == T::DelimSlash => Some(&args[5]),
                _ => return None,
            };
            let space = Some(&args[0]).filter(|t| t.kind == T::Ident)?;
            let v = |i: usize| args[i].number_or_fraction(1.0, false, false);
            let color = (v(1)?, v(2)?, v(3)?);
            let space = ColorSpace::of(&space.text.to_lowercase());
            let has_syntax =
                |s: &ColorSpace| !s.is_polar() && !matches!(s, ColorSpace::Lab | ColorSpace::Oklab);
            in_space(color, space.filter(has_syntax)?, alpha)
        }
        "lab" | "lch" | "oklab" | "oklch" => {
            let ([a, b, c], alpha) = arguments(args, false)?;
            let (first, reference) = if name.starts_with("ok") {
                (1.0, 0.4)
            } else {
                (100.0, 125.0)
            };
            let space = ColorSpace::of(&name)?;
            let a = a.number_or_fraction(first, false, false)?;
            let color = if space.is_polar() {
                let b = b.number_or_fraction(reference, false, true)?;
                (a, b, degrees(c)?)
            } else {
                let b = b.number_or_fraction(reference, true, true)?;
                (a, b, c.number_or_fraction(reference, true, true)?)
            };
            in_space(color, space, alpha)
        }
        _ => None,
    }
}

impl Parser<'_> {
    pub fn comma(&self, loc: usize) -> Token {
        let whitespace = if self.minify_whitespace {
            0
        } else {
            super::ast::WHITESPACE_AFTER
        };
        Token::new(T::Comma, ",", loc).with_whitespace(whitespace)
    }

    /// Writes a new syntax as an old one for the browsers that do not have it.
    pub fn lower_color(&self, mut token: Token, clip: WouldClip) -> Token {
        let text = token.text.as_str();
        match token.kind {
            T::Hash if matches!(text.len(), 4 | 8) && self.lowers(feature::HEX_RGBA) => {
                if let Some(hex) = parse_hex(text) {
                    let hex = if text.len() == 4 {
                        expand_hex(hex)
                    } else {
                        hex
                    };
                    return self.generate_color(token, ParsedColor { xyz: None, hex }, None);
                }
            }
            T::Ident
                if self.lowers(feature::REBECCA_PURPLE) && equal_fold(text, "rebeccapurple") =>
            {
                token.kind = T::Hash;
                token.text = "663399".to_string();
            }
            T::Function => {
                let is_lowered = match text.to_lowercase().as_str() {
                    "rgb" | "rgba" | "hsl" | "hsla" => {
                        if self.lowers(feature::MODERN_RGB_HSL) {
                            token = self.lower_modern_rgb_hsl(token);
                        }
                        false
                    }
                    "hwb" => self.lowers(feature::HWB),
                    "color" | "lab" | "lch" | "oklab" | "oklch" => {
                        self.lowers(feature::COLOR_FUNCTIONS)
                    }
                    _ => false,
                };
                if is_lowered && let Some(color) = parse_color(&token) {
                    return self.generate_color(token, color, clip);
                }
            }
            _ => {}
        }
        // The shortest way to write the color.
        if self.minify_syntax
            && let Some(color) = parse_color(&token)
        {
            token = self.generate_color(token, color, clip);
        }
        token
    }

    fn lower_modern_rgb_hsl(&self, token: Token) -> Token {
        let mut args = token.children.clone().unwrap_or_default();
        let (mut remove_alpha, mut add_alpha) = (false, false);
        if matches!(token.text.as_str(), "hsl" | "hsla")
            && let Some(first) = args.first_mut()
            && let Some(value) = degrees(first)
        {
            first.kind = T::Number;
            first.text = number_text(value);
        }
        // `var()` may stand for several values.
        let numeric = |list: &[usize]| list.iter().all(|i| args[*i].kind.is_numeric());
        let comma = |list: &[usize]| list.iter().all(|i| args[*i].kind == T::Comma);
        let separator = self.comma(token.loc);
        let plain = |i: usize| args[i].clone().with_whitespace(0);
        match args.len() {
            3 if numeric(&[0, 1, 2]) => {
                remove_alpha = true;
                args = vec![
                    plain(0),
                    separator.clone(),
                    plain(1),
                    separator,
                    args[2].clone(),
                ];
            }
            5 if numeric(&[0, 2, 4]) && comma(&[1, 3]) => remove_alpha = true,
            5 if numeric(&[0, 1, 2, 4]) && args[3].kind == T::DelimSlash => {
                add_alpha = true;
                args = vec![
                    plain(0),
                    separator.clone(),
                    plain(1),
                    separator.clone(),
                    plain(2),
                    separator,
                    alpha_percentage_to_number(args[4].clone()),
                ];
            }
            7 if numeric(&[0, 2, 4, 6]) && comma(&[1, 3, 5]) => {
                add_alpha = true;
                args[6] = alpha_percentage_to_number(args[6].clone());
            }
            _ => {}
        }
        let name = match token.text.to_lowercase().as_str() {
            "rgba" if remove_alpha => "rgb".to_string(),
            "hsla" if remove_alpha => "hsl".to_string(),
            "rgb" if add_alpha => "rgba".to_string(),
            "hsl" if add_alpha => "hsla".to_string(),
            _ => token.text.clone(),
        };
        Token {
            text: name,
            children: Some(args),
            ..token
        }
    }

    fn generate_color(&self, token: Token, color: ParsedColor, clip: WouldClip) -> Token {
        let hex = match color.xyz {
            None => color.hex,
            Some(xyz) => match (to_hex_without_clipping(xyz, color.hex), clip) {
                (Some(hex), _) => hex,
                (None, Some(clip)) => {
                    *clip = true;
                    return token;
                }
                (None, None) => pack(gamut_mapping_xyz_to_srgb(xyz), color.hex),
            },
        };
        let hash = |text| Token {
            kind: T::Hash,
            text,
            children: None,
            ..token.clone()
        };
        let [r, g, b, a] = channels(hex);
        if a == 255 {
            if self.minify_syntax
                && let Some((_, name)) = SHORT_NAMES.iter().find(|(h, _)| *h == hex)
            {
                return Token {
                    kind: T::Ident,
                    text: (*name).to_string(),
                    children: None,
                    ..token
                };
            }
            let hex = hex >> 8;
            let compact = compact_hex(hex);
            return hash(if self.minify_syntax && hex == expand_hex(compact) {
                format!("{compact:03x}")
            } else {
                format!("{hex:06x}")
            });
        }
        if !self.lowers(feature::HEX_RGBA) {
            let compact = compact_hex(hex);
            return hash(if self.minify_syntax && hex == expand_hex(compact) {
                format!("{compact:04x}")
            } else {
                format!("{hex:08x}")
            });
        }
        let mut children = Vec::with_capacity(7);
        for v in [r, g, b] {
            children.push(Token::new(T::Number, v.to_string(), token.loc));
            children.push(self.comma(token.loc));
        }
        children.push(Token::new(T::Number, ALPHA[a as usize], token.loc));
        Token {
            kind: T::Function,
            text: "rgba".to_string(),
            children: Some(children),
            ..token
        }
    }
}

fn hwb_to_rgb(hue: f64, white: f64, black: f64) -> Color {
    if white + black >= 1.0 {
        let gray = white / (white + black);
        return (gray, gray, gray);
    }
    let delta = -(white + black) + 1.0;
    let (r, g, b) = hsl_to_rgb(hue, 1.0, 0.5);
    (delta * r + white, delta * g + white, delta * b + white)
}

fn hsl_to_rgb(hue: f64, sat: f64, light: f64) -> Color {
    let hue = hue / 360.0;
    let t2 = if light <= 0.5 {
        (sat + 1.0) * light
    } else {
        light + sat - light * sat
    };
    let t1 = light * 2.0 - t2;
    let channel = |hue: f64| {
        let hue = (hue - hue.floor()) * 6.0;
        if hue < 1.0 {
            lerp(t1, t2, hue)
        } else if hue < 3.0 {
            t2
        } else if hue < 4.0 {
            lerp(t1, t2, -hue + 4.0)
        } else {
            t1
        }
    };
    (
        channel(hue + 1.0 / 3.0),
        channel(hue),
        channel(hue - 1.0 / 3.0),
    )
}

pub(crate) fn lerp(a: f64, b: f64, t: f64) -> f64 {
    (b - a) * t + a
}

fn pack((r, g, b): Color, alpha: u32) -> u32 {
    let byte = |v: f64| round_to_byte(v * 255.0);
    byte(r) << 24 | byte(g) << 16 | byte(b) << 8 | alpha
}

/// NaN is 0.
fn round_to_byte(f: f64) -> u32 {
    f.round().clamp(0.0, 255.0) as u32
}

fn alpha_byte(token: Option<&Token>) -> Option<u32> {
    token.map_or(Some(255), |t| color_byte(t, 255.0))
}

fn color_byte(token: &Token, scale: f64) -> Option<u32> {
    match token.kind {
        T::Number => Some(round_to_byte(parse_float(&token.text)? * scale)),
        T::Percentage => {
            let f = parse_float(token.percentage())?;
            Some(round_to_byte(f * (255.0 / 100.0)))
        }
        _ => None,
    }
}

pub(crate) fn to_hex_without_clipping(xyz: Color, alpha: u32) -> Option<u32> {
    let rgb = gam_srgb(xyz_to_lin_srgb(xyz));
    let is_outside = |v: f64| v < -0.5 / 255.0 || v > 255.5 / 255.0;
    let (r, g, b) = rgb;
    if is_outside(r) || is_outside(g) || is_outside(b) {
        return None;
    }
    Some(pack(rgb, alpha))
}

/// `0xAABBCCDD` as `0xABCD`.
fn compact_hex(v: u32) -> u32 {
    ((v & 0x0FF0_0000) >> 12) | ((v & 0x0000_0FF0) >> 4)
}

/// The colors whose name is shorter than their hexadecimal form.
const SHORT_NAMES: [(u32, &str); 31] = [
    (0x000080ff, "navy"),
    (0x008000ff, "green"),
    (0x008080ff, "teal"),
    (0x4b0082ff, "indigo"),
    (0x800000ff, "maroon"),
    (0x800080ff, "purple"),
    (0x808000ff, "olive"),
    (0x808080ff, "gray"),
    (0xa0522dff, "sienna"),
    (0xa52a2aff, "brown"),
    (0xc0c0c0ff, "silver"),
    (0xcd853fff, "peru"),
    (0xd2b48cff, "tan"),
    (0xda70d6ff, "orchid"),
    (0xdda0ddff, "plum"),
    (0xee82eeff, "violet"),
    (0xf0e68cff, "khaki"),
    (0xf0ffffff, "azure"),
    (0xf5deb3ff, "wheat"),
    (0xf5f5dcff, "beige"),
    (0xfa8072ff, "salmon"),
    (0xfaf0e6ff, "linen"),
    (0xff0000ff, "red"),
    (0xff6347ff, "tomato"),
    (0xff7f50ff, "coral"),
    (0xffa500ff, "orange"),
    (0xffc0cbff, "pink"),
    (0xffd700ff, "gold"),
    (0xffe4c4ff, "bisque"),
    (0xfffafaff, "snow"),
    (0xfffff0ff, "ivory"),
];
