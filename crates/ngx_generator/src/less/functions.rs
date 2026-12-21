//! The functions of the language (port of `functions/*.dart`).

use super::context::Context;
use super::data::{is_text_mime_type, lookup_mime_type};
use super::error::LessError;
use super::eval::{convert_to, convert_to_unit, eval, unify};
use super::gen_css::{to_css, to_css_plain, to_hex, to_hsl, to_hsv};
use super::js::{ReplaceMatch, dmax, dmin, js_expand, js_number, js_to_number, to_fixed};
use super::tree::{Id, Info, Kind, Unit, Val};
use super::{ExtraFunction, Fail, R, Session, js_type_error, js_undefined};

/// What a function returns (upstream's `Object?`).
pub(crate) enum FnResult {
    None,
    Node(Id),
    #[allow(dead_code)]
    Bool(bool),
    #[allow(dead_code)]
    Str(String),
    #[allow(dead_code)]
    Num(f64),
}

impl From<Id> for FnResult {
    fn from(id: Id) -> FnResult {
        FnResult::Node(id)
    }
}

impl From<Option<Id>> for FnResult {
    fn from(id: Option<Id>) -> FnResult {
        id.map_or(FnResult::None, FnResult::Node)
    }
}

/// The caller of a function (`FunctionCaller`): where the call is.
pub(crate) struct Caller {
    pub index: usize,
    pub info: Info,
}

type Builtin = fn(&mut Session<'_>, &mut Context, &Caller, &Args) -> R<FnResult>;

#[derive(Clone, Copy)]
pub(crate) enum Function {
    Builtin { function: Builtin, eval_args: bool },
    Extra(ExtraFunction),
}

/// The arguments of a call (`Args`).
pub(crate) struct Args(Vec<Id>);

impl Args {
    fn get(&self, i: usize) -> Option<Id> {
        self.0.get(i).copied()
    }

    fn require(&self, i: usize, property: &str) -> R<Id> {
        match self.get(i) {
            Some(id) => Ok(id),
            None => js_undefined(property),
        }
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn number(&self, s: &Session<'_>, i: usize) -> R<f64> {
        let id = self.require(i, "value")?;
        Ok(match &s.t.n(id).value {
            Val::Num(n) => *n,
            Val::Str(text) => js_to_number(text),
            _ => f64::NAN,
        })
    }
}

/// The function of a name (in lower case) in the registry.
pub(crate) fn find(s: &Session<'_>, name: &str) -> Option<Function> {
    if let Some(extra) = s.extra_functions.get(name) {
        return Some(Function::Extra(*extra));
    }
    let (function, eval_args): (Builtin, bool) = match name {
        "isdefined" => (is_defined, false),
        "if" => (if_function, false),
        "boolean" => (boolean, true),
        "default" => (default_function, true),
        "rgb" | "rgba" | "hsl" | "hsla" | "hsv" | "hsva" | "hue" | "saturation" | "lightness"
        | "hsvhue" | "hsvsaturation" | "hsvvalue" | "red" | "green" | "blue" | "alpha" | "luma"
        | "luminance" | "saturate" | "desaturate" | "lighten" | "darken" | "fadein" | "fadeout"
        | "fade" | "spin" | "mix" | "greyscale" | "contrast" | "argb" | "color" | "tint"
        | "shade" => (color::call, true),
        "multiply" | "screen" | "overlay" | "softlight" | "hardlight" | "difference"
        | "exclusion" | "average" | "negation" => (blend, true),
        "data-uri" => (data_uri, true),
        "_self" | "~" | "extract" | "length" | "range" | "each" => (list::call, true),
        "ceil" | "floor" | "sqrt" | "abs" | "tan" | "sin" | "cos" | "atan" | "asin" | "acos"
        | "round" => (math_function, true),
        "min" | "max" | "convert" | "pi" | "mod" | "pow" | "percentage" => (number_function, true),
        "e" | "escape" | "replace" | "%" => (string::call, true),
        "svg-gradient" => (svg_gradient, true),
        "isruleset" | "iscolor" | "isnumber" | "isstring" | "iskeyword" | "isurl" | "ispixel"
        | "ispercentage" | "isem" | "isunit" | "unit" | "get-unit" => (types, true),
        "style" => (style, true),
        "image-size" | "image-width" | "image-height" => (image_size, true),
        _ => return None,
    };
    Some(Function::Builtin {
        function,
        eval_args,
    })
}

thread_local! {
    /// The name of the function being called (the builtins share a few
    /// entry points).
    static CALLED: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn called() -> String {
    CALLED.with(|c| c.borrow().clone())
}

/// `FunctionCaller.call`.
pub(crate) fn call(
    s: &mut Session<'_>,
    cx: &mut Context,
    function: Function,
    name: &str,
    args: Option<&[Id]>,
    index: usize,
    info: &Info,
) -> R<FnResult> {
    let eval_args = match function {
        Function::Builtin { eval_args, .. } => eval_args,
        Function::Extra(_) => true,
    };
    let Some(args) = args else {
        return js_undefined("eval");
    };
    let mut list = Vec::with_capacity(args.len());
    for &arg in args {
        let node = if eval_args { eval(s, cx, arg)? } else { arg };
        if s.t.is_comment(node) {
            continue;
        }
        let Kind::Expression { parens, .. } = s.t.n(node).kind else {
            list.push(node);
            continue;
        };
        let sub_nodes: Vec<Id> =
            s.t.list_of(node)
                .into_iter()
                .filter(|&n| !s.t.is_comment(n))
                .collect();
        if sub_nodes.len() != 1 {
            list.push(s.t.expression(sub_nodes, None));
        } else {
            let only = sub_nodes[0];
            let is_division = matches!(&s.t.n(only).kind, Kind::Operation { op, .. } if op == "/");
            list.push(if parens && is_division { node } else { only });
        }
    }
    match function {
        Function::Builtin { function, .. } => {
            let previous =
                CALLED.with(|c| std::mem::replace(&mut *c.borrow_mut(), name.to_string()));
            let caller = Caller {
                index,
                info: info.clone(),
            };
            let result = function(s, cx, &caller, &Args(list));
            CALLED.with(|c| *c.borrow_mut() = previous);
            result
        }
        Function::Extra(function) => Ok(function(s, &list)?.into()),
    }
}

fn argument_error(message: &str) -> Fail {
    LessError::typed("Argument", message).into()
}

fn dimension(s: &mut Session<'_>, value: f64, unit: Unit) -> R<FnResult> {
    Ok(FnResult::Node(s.t.dimension(value, unit)?))
}

fn yes_no(s: &Session<'_>, value: bool) -> FnResult {
    FnResult::Node(if value { s.t.yes } else { s.t.no })
}

// Booleans.

fn boolean(s: &mut Session<'_>, _: &mut Context, _: &Caller, args: &Args) -> R<FnResult> {
    let truthy = args.get(0).is_some_and(|c| s.t.truthy(c));
    Ok(yes_no(s, truthy))
}

fn if_function(s: &mut Session<'_>, cx: &mut Context, _: &Caller, args: &Args) -> R<FnResult> {
    let condition = args.require(0, "eval")?;
    let condition = eval(s, cx, condition)?;
    if s.t.truthy(condition) {
        let Some(then) = args.get(1) else {
            return js_undefined("eval");
        };
        return Ok(eval(s, cx, then)?.into());
    }
    match args.get(2) {
        Some(other) => Ok(eval(s, cx, other)?.into()),
        None => Ok(s.t.anonymous(Val::Null, None, None).into()),
    }
}

fn is_defined(s: &mut Session<'_>, cx: &mut Context, _: &Caller, args: &Args) -> R<FnResult> {
    let node = args.require(0, "eval")?;
    match eval(s, cx, node) {
        Ok(_) => Ok(yes_no(s, true)),
        Err(Fail::Less(_)) => Ok(yes_no(s, false)),
        Err(other) => Err(other),
    }
}

fn default_function(s: &mut Session<'_>, _: &mut Context, _: &Caller, _: &Args) -> R<FnResult> {
    if s.t.default_func.is_error {
        return Err(LessError::typed(
            "Syntax",
            "it is currently only allowed in parametric mixin guards,",
        )
        .into());
    }
    Ok(match s.t.default_func.value {
        Some(value) => yes_no(s, value),
        None => FnResult::None,
    })
}

// Colors.

mod color {
    use super::*;

    /// A number argument of the color functions: a node, a number computed
    /// by another function, or nothing.
    #[derive(Clone, Copy)]
    pub(super) enum Num {
        Null,
        Node(Id),
        Value(f64),
    }

    impl From<Option<Id>> for Num {
        fn from(id: Option<Id>) -> Num {
            id.map_or(Num::Null, Num::Node)
        }
    }

    fn clamp(value: f64) -> f64 {
        dmin(1.0, dmax(0.0, value))
    }

    pub(super) fn number(s: &Session<'_>, n: Num) -> R<f64> {
        match n {
            Num::Node(id) if s.t.is_dimension(id) => {
                let value = s.t.dimension_number(id);
                Ok(if s.t.dimension_unit(id).equals("%") {
                    value / 100.0
                } else {
                    value
                })
            }
            Num::Value(v) => Ok(v),
            _ => Err(argument_error("color functions take numbers as parameters")),
        }
    }

    fn scaled(s: &Session<'_>, n: Num, size: f64) -> R<f64> {
        if let Num::Node(id) = n
            && s.t.is_dimension(id)
            && s.t.dimension_unit(id).equals("%")
        {
            return Ok(s.t.dimension_number(id) * size / 100.0);
        }
        number(s, n)
    }

    fn components(s: &Session<'_>, args: &Args) -> (Num, Num, Num, Num) {
        let first = args.get(0);
        let Some(first) = first.filter(|&f| s.t.is_expression(f)) else {
            return (
                first.into(),
                args.get(1).into(),
                args.get(2).into(),
                Num::Value(1.0),
            );
        };
        let nodes = s.t.list_of(first);
        let at = |i: usize| -> Num { nodes.get(i).copied().into() };
        if let Some(&last) = nodes.get(2)
            && let Kind::Operation { operands, .. } = &s.t.n(last).kind
        {
            return (at(0), at(1), Num::Node(operands[0]), Num::Node(operands[1]));
        }
        (at(0), at(1), at(2), Num::Value(1.0))
    }

    pub(super) fn rgba(s: &mut Session<'_>, r: Num, g: Num, b: Num, a: Num) -> R<Option<Id>> {
        let result = (|| -> R<Id> {
            if let Num::Node(id) = r
                && s.t.is_color(id)
            {
                let (rgb, alpha) = s.t.color_parts(id);
                let alpha = if matches!(g, Num::Null) {
                    alpha
                } else {
                    number(s, g)?
                };
                return Ok(s.t.color(rgb, Some(alpha), Some("rgba".into())));
            }
            let rgb = [
                scaled(s, r, 255.0)?,
                scaled(s, g, 255.0)?,
                scaled(s, b, 255.0)?,
            ];
            let alpha = number(s, a)?;
            Ok(s.t.color(rgb, Some(alpha), Some("rgba".into())))
        })();
        match result {
            Ok(id) => Ok(Some(id)),
            Err(Fail::Less(_)) => Ok(None),
            Err(other) => Err(other),
        }
    }

    pub(super) fn hsla(s: &mut Session<'_>, h: Num, sat: Num, l: Num, a: Num) -> R<Option<Id>> {
        let result = (|| -> R<Id> {
            if let Num::Node(id) = h
                && s.t.is_color(id)
            {
                let (rgb, alpha) = s.t.color_parts(id);
                let alpha = if matches!(sat, Num::Null) {
                    alpha
                } else {
                    number(s, sat)?
                };
                return Ok(s.t.color(rgb, Some(alpha), Some("hsla".into())));
            }
            let hue = (number(s, h)? % 360.0) / 360.0;
            let saturation = clamp(number(s, sat)?);
            let lightness = clamp(number(s, l)?);
            let alpha = clamp(number(s, a)?);
            let m2 = if lightness <= 0.5 {
                lightness * (saturation + 1.0)
            } else {
                lightness + saturation - lightness * saturation
            };
            let m1 = lightness * 2.0 - m2;
            let channel = |h: f64| -> f64 {
                let h = if h < 0.0 {
                    h + 1.0
                } else if h > 1.0 {
                    h - 1.0
                } else {
                    h
                };
                if h * 6.0 < 1.0 {
                    m1 + (m2 - m1) * h * 6.0
                } else if h * 2.0 < 1.0 {
                    m2
                } else if h * 3.0 < 2.0 {
                    m1 + (m2 - m1) * (2.0 / 3.0 - h) * 6.0
                } else {
                    m1
                }
            };
            let rgb = [
                channel(hue + 1.0 / 3.0) * 255.0,
                channel(hue) * 255.0,
                channel(hue - 1.0 / 3.0) * 255.0,
            ];
            Ok(s.t.color(rgb, Some(alpha), Some("hsla".into())))
        })();
        match result {
            Ok(id) => Ok(Some(id)),
            Err(Fail::Less(_)) => Ok(None),
            Err(other) => Err(other),
        }
    }

    fn hsva(
        s: &mut Session<'_>,
        hue: Num,
        saturation: Num,
        value: Num,
        alpha: Num,
    ) -> R<Option<Id>> {
        let h = (number(s, hue)? % 360.0) / 360.0 * 360.0;
        let (sat, v, a) = (number(s, saturation)?, number(s, value)?, number(s, alpha)?);
        let i = ((h / 60.0) % 6.0).floor();
        if i.is_nan() {
            return Err(Fail::Refused("hsv() of a hue that is not a number".into()));
        }
        if i < 0.0 {
            return js_undefined("0");
        }
        let i = i as usize;
        let f = h / 60.0 - i as f64;
        let vs = [
            v,
            v * (1.0 - sat),
            v * (1.0 - f * sat),
            v * (1.0 - (1.0 - f) * sat),
        ];
        const PERM: [[usize; 3]; 6] = [
            [0, 3, 1],
            [2, 0, 1],
            [1, 0, 3],
            [1, 2, 0],
            [3, 1, 0],
            [0, 1, 2],
        ];
        let p = PERM[i];
        rgba(
            s,
            Num::Value(vs[p[0]] * 255.0),
            Num::Value(vs[p[1]] * 255.0),
            Num::Value(vs[p[2]] * 255.0),
            Num::Value(a),
        )
    }

    fn color_arg(s: &Session<'_>, args: &Args, i: usize, method: &str) -> R<Id> {
        let node = args.require(i, method)?;
        if s.t.is_color(node) {
            Ok(node)
        } else {
            Err(LessError::new("Argument cannot be evaluated to a color").into())
        }
    }

    fn channels(s: &Session<'_>, args: &Args, i: usize) -> R<Id> {
        let node = args.require(i, "rgb")?;
        if s.t.is_color(node) {
            Ok(node)
        } else {
            js_undefined("0")
        }
    }

    /// `_like`: an HSLA color in the form of `original`.
    fn like(s: &mut Session<'_>, original: Id, h: f64, sat: f64, l: f64, a: f64) -> R<FnResult> {
        let color = hsla(
            s,
            Num::Value(h),
            Num::Value(sat),
            Num::Value(l),
            Num::Value(a),
        )?;
        if let Some(color) = color {
            let form = s.t.n(original).value.str().map(str::to_string);
            let form = match form {
                Some(f) if f.starts_with("rgb") || f.starts_with("hsl") => f,
                _ => "rgb".to_string(),
            };
            s.t.m(color).value = Val::Str(form);
        }
        Ok(color.into())
    }

    fn mix(s: &mut Session<'_>, color1: Id, color2: Id, weight: f64) -> Id {
        let (rgb1, a1) = s.t.color_parts(color1);
        let (rgb2, a2) = s.t.color_parts(color2);
        let p = weight / 100.0;
        let w = p * 2.0 - 1.0;
        let a = a1 - a2;
        let w1 = ((if w * a == -1.0 {
            w
        } else {
            (w + a) / (1.0 + w * a)
        }) + 1.0)
            / 2.0;
        let w2 = 1.0 - w1;
        let rgb = [
            rgb1[0] * w1 + rgb2[0] * w2,
            rgb1[1] * w1 + rgb2[1] * w2,
            rgb1[2] * w1 + rgb2[2] * w2,
        ];
        s.t.color(rgb, Some(a1 * p + a2 * (1.0 - p)), None)
    }

    fn weight(s: &Session<'_>, args: &Args, i: usize) -> R<f64> {
        if args.get(i).is_none() {
            Ok(50.0)
        } else {
            args.number(s, i)
        }
    }

    pub(super) fn luma(rgb: [f64; 3]) -> f64 {
        let channel = |v: f64| {
            let v = v / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])
    }

    fn adjust(s: &mut Session<'_>, args: &Args, component: usize, sign: f64) -> R<FnResult> {
        let color = color_arg(s, args, 0, "toHSL")?;
        let (rgb, alpha) = s.t.color_parts(color);
        let (h, sat, l) = to_hsl(rgb);
        let amount = args.number(s, 1)?;
        let is_relative = args
            .get(2)
            .is_some_and(|n| s.t.n(n).value == Val::Str("relative".into()));
        let change = |c: f64| {
            clamp(
                c + sign
                    * if is_relative {
                        c * amount / 100.0
                    } else {
                        amount / 100.0
                    },
            )
        };
        let (mut sat, mut l, mut a) = (sat, l, alpha);
        match component {
            0 => sat = change(sat),
            1 => l = change(l),
            _ => a = change(a),
        }
        like(s, color, h, sat, l, a)
    }

    fn to_color(s: &mut Session<'_>, args: &Args) -> R<FnResult> {
        let node = args.require(0, "value")?;
        if s.t.is_quoted(node) {
            let text = s.t.text_of(node).to_string();
            if is_hex_color(&text) {
                return Ok(s.t.color_hex(&text[1..], Some(text.clone())).into());
            }
        }
        let color = if s.t.is_color(node) {
            Some(node)
        } else {
            match s.t.n(node).value.clone() {
                Val::Str(keyword) => s.t.color_from_keyword(&keyword),
                _ => return js_type_error("keyword.toLowerCase is not a function"),
            }
        };
        let Some(color) = color else {
            return Err(argument_error(
                "argument must be a color keyword or 3|4|6|8 digit hex e.g. #FFF",
            ));
        };
        s.t.m(color).value = Val::Null;
        Ok(color.into())
    }

    /// `^#([A-Fa-f0-9]{8}|[A-Fa-f0-9]{6}|[A-Fa-f0-9]{3,4})$`.
    fn is_hex_color(text: &str) -> bool {
        let Some(digits) = text.strip_prefix('#') else {
            return false;
        };
        matches!(digits.len(), 3 | 4 | 6 | 8) && digits.bytes().all(|b| b.is_ascii_hexdigit())
    }

    pub(super) fn call(
        s: &mut Session<'_>,
        _: &mut Context,
        _: &Caller,
        args: &Args,
    ) -> R<FnResult> {
        let name = called();
        match name.as_str() {
            "rgb" => {
                let (r, g, b, a) = components(s, args);
                let color = rgba(s, r, g, b, a)?;
                if let Some(c) = color {
                    s.t.m(c).value = Val::Str("rgb".into());
                }
                Ok(color.into())
            }
            "rgba" => Ok(rgba(
                s,
                args.get(0).into(),
                args.get(1).into(),
                args.get(2).into(),
                args.get(3).into(),
            )?
            .into()),
            "hsl" => {
                let (h, sat, l, a) = components(s, args);
                let color = hsla(s, h, sat, l, a)?;
                if let Some(c) = color {
                    s.t.m(c).value = Val::Str("hsl".into());
                }
                Ok(color.into())
            }
            "hsla" => Ok(hsla(
                s,
                args.get(0).into(),
                args.get(1).into(),
                args.get(2).into(),
                args.get(3).into(),
            )?
            .into()),
            "hsv" => Ok(hsva(
                s,
                args.get(0).into(),
                args.get(1).into(),
                args.get(2).into(),
                Num::Value(1.0),
            )?
            .into()),
            "hsva" => Ok(hsva(
                s,
                args.get(0).into(),
                args.get(1).into(),
                args.get(2).into(),
                args.get(3).into(),
            )?
            .into()),
            "hue" | "saturation" | "lightness" | "alpha" => {
                let color = color_arg(s, args, 0, "toHSL")?;
                let (rgb, alpha) = s.t.color_parts(color);
                let (h, sat, l) = to_hsl(rgb);
                match name.as_str() {
                    "hue" => dimension(s, h, Unit::default()),
                    "saturation" => dimension(s, sat * 100.0, Unit::of("%")),
                    "lightness" => dimension(s, l * 100.0, Unit::of("%")),
                    _ => dimension(s, alpha, Unit::default()),
                }
            }
            "hsvhue" | "hsvsaturation" | "hsvvalue" => {
                let color = color_arg(s, args, 0, "toHSV")?;
                let (h, sat, v) = to_hsv(s.t.color_parts(color).0);
                match name.as_str() {
                    "hsvhue" => dimension(s, h, Unit::default()),
                    "hsvsaturation" => dimension(s, sat * 100.0, Unit::of("%")),
                    _ => dimension(s, v * 100.0, Unit::of("%")),
                }
            }
            "red" | "green" | "blue" => {
                let color = channels(s, args, 0)?;
                let rgb = s.t.color_parts(color).0;
                let i = match name.as_str() {
                    "red" => 0,
                    "green" => 1,
                    _ => 2,
                };
                dimension(s, rgb[i], Unit::default())
            }
            "luma" => {
                let color = args.require(0, "luma")?;
                if !s.t.is_color(color) {
                    return js_type_error("color.luma is not a function");
                }
                let (rgb, alpha) = s.t.color_parts(color);
                dimension(s, luma(rgb) * alpha * 100.0, Unit::of("%"))
            }
            "luminance" => {
                let color = channels(s, args, 0)?;
                let (rgb, alpha) = s.t.color_parts(color);
                let luminance = (0.2126 * rgb[0] / 255.0)
                    + (0.7152 * rgb[1] / 255.0)
                    + (0.0722 * rgb[2] / 255.0);
                dimension(s, luminance * alpha * 100.0, Unit::of("%"))
            }
            "saturate" => {
                let first = args.require(0, "rgb")?;
                if s.t.is_color(first) {
                    adjust(s, args, 0, 1.0)
                } else {
                    Ok(FnResult::None)
                }
            }
            "desaturate" => adjust(s, args, 0, -1.0),
            "lighten" => adjust(s, args, 1, 1.0),
            "darken" => adjust(s, args, 1, -1.0),
            "fadein" => adjust(s, args, 2, 1.0),
            "fadeout" => adjust(s, args, 2, -1.0),
            "fade" => {
                let color = color_arg(s, args, 0, "toHSL")?;
                let (h, sat, l) = to_hsl(s.t.color_parts(color).0);
                let a = clamp(args.number(s, 1)? / 100.0);
                like(s, color, h, sat, l, a)
            }
            "spin" => {
                let color = color_arg(s, args, 0, "toHSL")?;
                let (rgb, alpha) = s.t.color_parts(color);
                let (h, sat, l) = to_hsl(rgb);
                let hue = (h + args.number(s, 1)?) % 360.0;
                like(
                    s,
                    color,
                    if hue < 0.0 { 360.0 + hue } else { hue },
                    sat,
                    l,
                    alpha,
                )
            }
            "mix" => {
                let weight = weight(s, args, 2)?;
                let a = color_arg(s, args, 0, "toHSL")?;
                let b = color_arg(s, args, 1, "toHSL")?;
                Ok(mix(s, a, b, weight).into())
            }
            "greyscale" => {
                let color = color_arg(s, args, 0, "toHSL")?;
                let (rgb, alpha) = s.t.color_parts(color);
                let (h, sat, l) = to_hsl(rgb);
                like(s, color, h, clamp(sat - 1.0), l, alpha)
            }
            "contrast" => {
                let color = args.require(0, "rgb")?;
                // filter: contrast(3.2); should be kept as is
                if !s.t.is_color(color) {
                    return Ok(FnResult::None);
                }
                let color_at = |s: &mut Session<'_>, i: usize, name: &str, channel: f64| -> R<Id> {
                    match args.get(i) {
                        None => Ok(s.t.color([channel; 3], Some(1.0), Some("rgba".into()))),
                        Some(c) if s.t.is_color(c) => Ok(c),
                        Some(_) => js_type_error(&format!("{name}.luma is not a function")),
                    }
                };
                let mut dark = color_at(s, 1, "dark", 0.0)?;
                let mut light = color_at(s, 2, "light", 255.0)?;
                // Figure out which is actually light and dark:
                if luma(s.t.color_parts(dark).0) > luma(s.t.color_parts(light).0) {
                    std::mem::swap(&mut dark, &mut light);
                }
                let threshold = match args.get(3) {
                    None => 0.43,
                    Some(t) => number(s, Num::Node(t))?,
                };
                Ok(if luma(s.t.color_parts(color).0) < threshold {
                    light
                } else {
                    dark
                }
                .into())
            }
            "argb" => {
                let color = args.require(0, "toARGB")?;
                if !s.t.is_color(color) {
                    return js_type_error("color.toARGB is not a function");
                }
                let (rgb, alpha) = s.t.color_parts(color);
                let text = to_hex(&[alpha * 255.0, rgb[0], rgb[1], rgb[2]]);
                Ok(s.t.anonymous(Val::Str(text), None, None).into())
            }
            "color" => to_color(s, args),
            "tint" | "shade" => {
                let base = if name == "tint" { 255.0 } else { 0.0 };
                let white = s.t.color([base; 3], None, None);
                let color = color_arg(s, args, 0, "toHSL")?;
                let weight = weight(s, args, 1)?;
                Ok(mix(s, white, color, weight).into())
            }
            _ => Ok(FnResult::None),
        }
    }
}

fn blend(s: &mut Session<'_>, _: &mut Context, _: &Caller, args: &Args) -> R<FnResult> {
    let name = called();
    let c1 = args.require(0, "alpha")?;
    let c2 = args.require(1, "alpha")?;
    if !s.t.is_color(c1) || !s.t.is_color(c2) {
        return js_undefined("0");
    }
    let mode = |cb: f64, cs: f64| -> f64 {
        let multiply = |cb: f64, cs: f64| cb * cs;
        let screen = |cb: f64, cs: f64| cb + cs - cb * cs;
        let overlay = |cb: f64, cs: f64| {
            let cb = cb * 2.0;
            if cb <= 1.0 {
                multiply(cb, cs)
            } else {
                screen(cb - 1.0, cs)
            }
        };
        match name.as_str() {
            "multiply" => multiply(cb, cs),
            "screen" => screen(cb, cs),
            "overlay" => overlay(cb, cs),
            "softlight" => {
                let mut d = 1.0;
                let mut e = cb;
                if cs > 0.5 {
                    e = 1.0;
                    d = if cb > 0.25 {
                        cb.sqrt()
                    } else {
                        ((16.0 * cb - 12.0) * cb + 4.0) * cb
                    };
                }
                cb - (1.0 - 2.0 * cs) * e * (d - cb)
            }
            "hardlight" => overlay(cs, cb),
            "difference" => (cb - cs).abs(),
            "exclusion" => cb + cs - 2.0 * cb * cs,
            "average" => (cb + cs) / 2.0,
            _ => 1.0 - (cb + cs - 1.0).abs(),
        }
    };
    let (rgb1, ab) = s.t.color_parts(c1);
    let (rgb2, as_) = s.t.color_parts(c2);
    let ar = as_ + ab * (1.0 - as_);
    let channel = |cb: f64, cs: f64| {
        let cr = mode(cb, cs);
        if ar == 0.0 {
            cr
        } else {
            (as_ * cs + ab * (cb - as_ * (cb + cs - cr))) / ar
        }
    };
    let rgb = [
        channel(rgb1[0] / 255.0, rgb2[0] / 255.0) * 255.0,
        channel(rgb1[1] / 255.0, rgb2[1] / 255.0) * 255.0,
        channel(rgb1[2] / 255.0, rgb2[2] / 255.0) * 255.0,
    ];
    Ok(s.t.color(rgb, Some(ar), None).into())
}

// Lists.

mod list {
    use super::*;

    fn items(s: &Session<'_>, node: Id) -> Vec<Id> {
        match &s.t.n(node).value {
            Val::List(l) => l.clone(),
            _ => vec![node],
        }
    }

    fn raw(s: &mut Session<'_>, value: Val) -> Id {
        let anonymous = s.t.anonymous(value, None, None);
        s.t.value(vec![anonymous])
    }

    fn range(s: &mut Session<'_>, args: &Args) -> R<FnResult> {
        let first = args.require(0, "value")?;
        let end = args.get(1);
        let to = end.unwrap_or(first);
        let from = if end.is_none() {
            1.0
        } else {
            args.number(s, 0)?
        };
        let step = if args.get(2).is_none() {
            1.0
        } else {
            args.number(s, 2)?
        };
        let last = args.number(s, if end.is_none() { 0 } else { 1 })?;
        if step <= 0.0 && from <= last {
            return Err(argument_error("the step of a range must be positive"));
        }
        let unit = if s.t.is_dimension(to) {
            s.t.dimension_unit(to).dart_clone()
        } else {
            Unit::default()
        };
        let mut list = Vec::new();
        let mut i = from;
        while i <= last {
            list.push(s.t.dimension(i, unit.clone())?);
            i += step;
        }
        Ok(s.t.expression(list, None).into())
    }

    fn each(s: &mut Session<'_>, cx: &mut Context, caller: &Caller, args: &Args) -> R<FnResult> {
        let list = args.require(0, "value")?;
        let eval_all = |s: &mut Session<'_>, cx: &mut Context, nodes: Vec<Id>| -> R<Vec<Id>> {
            let mut out = Vec::with_capacity(nodes.len());
            for n in nodes {
                out.push(eval(s, cx, n)?);
            }
            Ok(out)
        };
        let value = s.t.n(list).value.clone();
        let ruleset = match s.t.n(list).kind {
            Kind::DetachedRuleset { ruleset, .. } => ruleset,
            _ => None,
        };
        let iterator: Vec<Id> = if !value.is_null()
            && value != Val::Str(String::new())
            && value != Val::Num(0.0)
            && !s.t.is_quoted(list)
        {
            match value {
                Val::List(nodes) => eval_all(s, cx, nodes)?,
                Val::Node(node) => vec![eval(s, cx, node)?],
                other => vec![raw(s, other)],
            }
        } else if let Some(ruleset) = ruleset {
            let evald = eval(s, cx, ruleset)?;
            match s.t.node_rules(evald) {
                Some(rules) => rules.clone(),
                None => return js_undefined("length"),
            }
        } else if let Some(rules) = s.t.node_rules(list).cloned() {
            eval_all(s, cx, rules)?
        } else if let Kind::NodeArray(nodes) = s.t.n(list).kind.clone() {
            eval_all(s, cx, nodes)?
        } else {
            vec![eval(s, cx, list)?]
        };
        let mut value_name = Some("@value".to_string());
        let mut key_name = Some("@key".to_string());
        let mut index_name = Some("@index".to_string());
        let body = args.require(1, "params")?;
        let block: Option<Id> = match &s.t.n(body).kind {
            Kind::Ruleset(r) if r.mixin.is_some() => {
                let m = r
                    .mixin
                    .as_ref()
                    .map(|m| (**m).clone())
                    .unwrap_or_else(|| unreachable!());
                let parameter = |i: usize| m.params.get(i).and_then(|p| p.name.clone());
                value_name = parameter(0);
                key_name = parameter(1);
                index_name = parameter(2);
                m.body
            }
            Kind::DetachedRuleset { ruleset, .. } => *ruleset,
            _ => None,
        };
        let create = |s: &mut Session<'_>, rules: Vec<Id>| -> R<Id> {
            let Some(block) = block else {
                return js_undefined("strictImports");
            };
            let strict = s.t.ruleset(block).strict_imports;
            let selector = s.t.selector_new(None, None, None, None, None);
            let r = s.t.ruleset_new(Some(vec![selector]), Some(rules), strict);
            s.t.copy_visibility(r, block);
            Ok(r)
        };
        let mut rules = Vec::new();
        for (i, &item) in iterator.iter().enumerate() {
            let (key, value) = if let Kind::Declaration(d) = &s.t.n(item).kind {
                let name = match &d.name {
                    super::super::tree::DeclName::Nodes(n) => s.t.n(n[0]).value.clone(),
                    super::super::tree::DeclName::Str(n) => Val::Str(n.clone()),
                };
                let value = s.t.value_node(item).unwrap_or(item);
                (raw(s, name), value)
            } else {
                (s.t.dimension((i + 1) as f64, Unit::default())?, item)
            };
            if s.t.is_comment(item) {
                continue;
            }
            let Some(block) = block else {
                return js_undefined("rules");
            };
            let mut new_rules = s.t.node_rules(block).cloned().unwrap_or_default();
            let mut declare = |s: &mut Session<'_>, name: &Option<String>, value: Id| {
                if let Some(name) = name {
                    let info = Some(caller.info.clone());
                    let d = s.t.declaration(
                        super::super::tree::DeclName::Str(name.clone()),
                        value,
                        None,
                        None,
                        Some(caller.index),
                        info,
                        false,
                        None,
                    );
                    new_rules.push(d);
                }
            };
            declare(s, &value_name, value);
            let index = s.t.dimension((i + 1) as f64, Unit::default())?;
            declare(s, &index_name, index);
            declare(s, &key_name, key);
            rules.push(create(s, new_rules)?);
        }
        let all = create(s, rules)?;
        Ok(eval(s, cx, all)?.into())
    }

    pub(super) fn call(
        s: &mut Session<'_>,
        cx: &mut Context,
        caller: &Caller,
        args: &Args,
    ) -> R<FnResult> {
        match called().as_str() {
            "_self" => Ok(args.get(0).into()),
            "~" => {
                if args.len() == 1 {
                    return Ok(args.get(0).into());
                }
                Ok(s.t.value(args.0.clone()).into())
            }
            "extract" => {
                let index = args.number(s, 1)? - 1.0;
                let items = items(s, args.require(0, "value")?);
                if index >= 0.0 && index < items.len() as f64 && index == index.trunc() {
                    Ok(FnResult::Node(items[index as usize]))
                } else {
                    Ok(FnResult::None)
                }
            }
            "length" => {
                let count = items(s, args.require(0, "value")?).len();
                dimension(s, count as f64, Unit::default())
            }
            "range" => range(s, args),
            "each" => each(s, cx, caller, args),
            _ => Ok(FnResult::None),
        }
    }
}

// Math and numbers.

fn math_helper(
    s: &mut Session<'_>,
    f: &dyn Fn(f64) -> f64,
    unit: Option<&str>,
    n: Option<Id>,
    css_evaluable: bool,
) -> R<FnResult> {
    let Some(n) = n.filter(|&n| s.t.is_dimension(n)) else {
        // A runtime CSS value such as var()/env() stays an unevaluated call.
        if css_evaluable && n.is_some_and(|n| matches!(s.t.n(n).kind, Kind::Call { .. })) {
            return Ok(FnResult::None);
        }
        return Err(argument_error("argument must be a number"));
    };
    let number = s.t.dimension_number(n);
    let own = s.t.dimension_unit(n).dart_clone();
    match unit {
        None => dimension(s, f(number), own),
        Some(unit) => {
            let (value, _) = unify(number, &own);
            dimension(s, f(value), Unit::of(unit))
        }
    }
}

fn math_function(s: &mut Session<'_>, _: &mut Context, _: &Caller, args: &Args) -> R<FnResult> {
    let name = called();
    let n = args.get(0);
    match name.as_str() {
        "ceil" => math_helper(s, &f64::ceil, None, n, false),
        "floor" => math_helper(s, &f64::floor, None, n, false),
        "sqrt" => math_helper(s, &f64::sqrt, None, n, true),
        "abs" => math_helper(s, &f64::abs, None, n, true),
        "tan" => math_helper(s, &f64::tan, Some(""), n, true),
        "sin" => math_helper(s, &f64::sin, Some(""), n, true),
        "cos" => math_helper(s, &f64::cos, Some(""), n, true),
        "atan" => math_helper(s, &f64::atan, Some("rad"), n, true),
        "asin" => math_helper(s, &f64::asin, Some("rad"), n, true),
        "acos" => math_helper(s, &f64::acos, Some("rad"), n, true),
        _ => {
            // round
            let fraction = if args.get(1).is_none() {
                0.0
            } else {
                args.number(s, 1)?
            };
            let count = if fraction.is_nan() {
                0.0
            } else {
                fraction.trunc()
            };
            if !(0.0..=100.0).contains(&count) {
                return Err(
                    LessError::new("toFixed() digits argument must be between 0 and 100").into(),
                );
            }
            let f = move |v: f64| {
                if count > 20.0 {
                    v
                } else {
                    to_fixed(v, count as usize)
                        .parse::<f64>()
                        .unwrap_or(f64::NAN)
                }
            };
            math_helper(s, &f, None, n, false)
        }
    }
}

fn number_function(s: &mut Session<'_>, cx: &mut Context, _: &Caller, args: &Args) -> R<FnResult> {
    let name = called();
    match name.as_str() {
        "min" | "max" => match find_min_max(s, cx, args.0.clone(), name == "min") {
            Ok(r) => Ok(r),
            Err(Fail::Less(_)) => Ok(FnResult::None),
            Err(other) => Err(other),
        },
        "convert" => {
            let value = args.require(0, "convertTo")?;
            if !s.t.is_dimension(value) {
                return js_type_error("val.convertTo is not a function");
            }
            let unit = s.t.n(args.require(1, "value")?).value.clone();
            let (number, own) = (
                s.t.dimension_number(value),
                s.t.dimension_unit(value).clone(),
            );
            let (n, u) = match unit {
                Val::Str(unit) => convert_to_unit(number, &own, &unit),
                _ => convert_to(number, &own, &[]),
            };
            dimension(s, n, u)
        }
        "pi" => dimension(s, std::f64::consts::PI, Unit::default()),
        "mod" => {
            let a = args.require(0, "value")?;
            let value = args.number(s, 0)? % args.number(s, 1)?;
            let unit = if s.t.is_dimension(a) {
                s.t.dimension_unit(a).dart_clone()
            } else {
                Unit::default()
            };
            dimension(s, value, unit)
        }
        "pow" => {
            let (Some(x), Some(y)) = (args.get(0), args.get(1)) else {
                return Err(argument_error("arguments must be numbers"));
            };
            if !s.t.is_dimension(x) || !s.t.is_dimension(y) {
                return Err(argument_error("arguments must be numbers"));
            }
            let value = s.t.dimension_number(x).powf(s.t.dimension_number(y));
            let unit = s.t.dimension_unit(x).dart_clone();
            dimension(s, value, unit)
        }
        _ => math_helper(s, &|v| v * 100.0, Some("%"), args.get(0), false),
    }
}

fn find_min_max(
    s: &mut Session<'_>,
    cx: &mut Context,
    mut args: Vec<Id>,
    is_min: bool,
) -> R<FnResult> {
    if args.is_empty() {
        return Err(argument_error("one or more arguments required"));
    }
    let mut order: Vec<Id> = Vec::new();
    let mut values: Vec<(String, usize)> = Vec::new();
    let mut unit_static: Option<String> = None;
    let mut unit_clone: Option<String> = None;
    let unify_dimension = |s: &Session<'_>, d: Id, unit_clone: &Option<String>| -> (f64, Unit) {
        let (number, unit) = (s.t.dimension_number(d), s.t.dimension_unit(d).clone());
        match unit_clone {
            Some(clone) if unit.is_empty() => unify(number, &Unit::of(clone)),
            _ => unify(number, &unit),
        }
    };
    let mut i = 0;
    while i < args.len() {
        let current = args[i];
        i += 1;
        if !s.t.is_dimension(current) {
            let Val::List(items) = s.t.n(current).value.clone() else {
                return Err(argument_error("incompatible types"));
            };
            args.extend(items);
            continue;
        }
        let (current_number, current_unit) = unify_dimension(s, current, &unit_clone);
        let mut unit = current_unit.text();
        if unit.is_empty()
            && let Some(st) = &unit_static
        {
            unit = st.clone();
        }
        if !unit.is_empty()
            && (unit_static.is_none()
                || unify(s.t.dimension_number(order[0]), s.t.dimension_unit(order[0]))
                    .1
                    .is_empty())
        {
            unit_static = Some(unit.clone());
        }
        if !unit.is_empty() && unit_clone.is_none() {
            unit_clone = Some(s.t.dimension_unit(current).text());
        }
        let lookup = |key: &str| values.iter().find(|(k, _)| k == key).map(|(_, j)| *j);
        let j = if lookup("").is_some() && !unit.is_empty() && Some(&unit) == unit_static.as_ref() {
            lookup("")
        } else {
            lookup(&unit)
        };
        let Some(j) = j else {
            if let Some(st) = &unit_static
                && unit != *st
            {
                return Err(argument_error("incompatible types"));
            }
            match values.iter_mut().find(|(k, _)| *k == unit) {
                Some(entry) => entry.1 = order.len(),
                None => values.push((unit, order.len())),
            }
            order.push(current);
            continue;
        };
        let reference = unify_dimension(s, order[j], &unit_clone).0;
        if if is_min {
            current_number < reference
        } else {
            current_number > reference
        } {
            order[j] = current;
        }
    }
    if order.len() == 1 {
        return Ok(FnResult::Node(order[0]));
    }
    let mut texts = Vec::with_capacity(order.len());
    for &d in &order {
        texts.push(to_css(&mut s.t, cx, d)?);
    }
    let text = format!(
        "{}({})",
        if is_min { "min" } else { "max" },
        texts.join(if cx.compress { "," } else { ", " })
    );
    Ok(s.t.anonymous(Val::Str(text), None, None).into())
}

// Strings.

/// `Uri.encodeFull`: all but the characters of URIs.
pub(crate) fn encode_full(text: &str) -> String {
    percent_encode(text, |b| {
        b.is_ascii_alphanumeric() || b"-_.!~*'()#?&=+$,;:@/".contains(&b)
    })
}

/// `Uri.encodeComponent`: all but the unreserved characters.
pub(crate) fn encode_component(text: &str) -> String {
    percent_encode(text, |b| {
        b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b)
    })
}

fn percent_encode(text: &str, keep: impl Fn(u8) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    for &b in text.as_bytes() {
        if keep(b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

mod string {
    use super::*;

    fn text(s: &Session<'_>, args: &Args, i: usize, method: &str) -> R<String> {
        let id = args.require(i, "value")?;
        match &s.t.n(id).value {
            Val::Null => js_undefined(method),
            Val::Str(text) => Ok(text.clone()),
            _ => js_type_error(&format!("result.{method} is not a function")),
        }
    }

    fn quoted_like(s: &mut Session<'_>, string: Id, text: &str) -> Id {
        match s.t.n(string).kind.clone() {
            Kind::Quoted { quote, escaped, .. } => s.t.quoted(&quote, text, escaped, None, None),
            _ => s.t.quoted("", text, true, None, None),
        }
    }

    fn replace(s: &mut Session<'_>, args: &Args) -> R<FnResult> {
        let string = args.require(0, "value")?;
        let replacement = args.require(2, "type")?;
        let flags = match args.get(3) {
            None => String::new(),
            Some(f) => s.t.n(f).value.js_string(),
        };
        for flag in flags.chars() {
            if !"dgimsu".contains(flag) || flags.matches(flag).count() > 1 {
                return Err(LessError::new(format!(
                    "Invalid flags supplied to RegExp constructor '{flags}'"
                ))
                .into());
            }
        }
        let pattern_node = args.require(1, "value")?;
        let pattern = s.t.n(pattern_node).value.js_string();
        let regex = super::super::regexp::translate(&pattern, &flags)?;
        let text = text(s, args, 0, "replace")?;
        let template = if s.t.is_quoted(replacement) {
            s.t.text_of(replacement).to_string()
        } else {
            to_css_plain(&mut s.t, replacement)?
        };
        let global = flags.contains('g');
        let mut out = String::new();
        let mut last = 0;
        for captures in super::super::regexp::matches(&regex, &text, global) {
            let whole = captures.get(0).unwrap_or_else(|| unreachable!());
            let m = ReplaceMatch {
                start: whole.start(),
                end: whole.end(),
                groups: (0..captures.len())
                    .map(|i| captures.get(i).map(|g| g.as_str()))
                    .collect(),
                names: regex
                    .capture_names()
                    .enumerate()
                    .filter_map(|(i, n)| n.map(|n| (n.to_string(), i)))
                    .collect(),
            };
            out.push_str(&text[last..m.start]);
            if template.contains('$') {
                out.push_str(&js_expand(&text, &m, &template));
            } else {
                out.push_str(&template);
            }
            last = m.end;
        }
        out.push_str(&text[last..]);
        Ok(quoted_like(s, string, &out).into())
    }

    fn format(s: &mut Session<'_>, args: &Args) -> R<FnResult> {
        let mut result = text(s, args, 0, "replace")?;
        for &arg in args.0.iter().skip(1) {
            // `%[sda]`, case-insensitively, from the start.
            let b = result.as_bytes();
            let Some(p) = (0..b.len().saturating_sub(1)).find(|&i| {
                b[i] == b'%' && matches!(b[i + 1], b's' | b'S' | b'd' | b'D' | b'a' | b'A')
            }) else {
                continue;
            };
            let kind = b[p + 1];
            let is_string = kind == b's' || kind == b'S';
            let value = if s.t.is_quoted(arg) && is_string {
                s.t.text_of(arg).to_string()
            } else {
                to_css_plain(&mut s.t, arg)?
            };
            let value = if kind < b'a' {
                encode_component(&value)
            } else {
                value
            };
            result = format!("{}{value}{}", &result[..p], &result[p + 2..]);
        }
        let first = args.require(0, "value")?;
        Ok(quoted_like(s, first, &result.replace("%%", "%")).into())
    }

    pub(super) fn call(
        s: &mut Session<'_>,
        _: &mut Context,
        _: &Caller,
        args: &Args,
    ) -> R<FnResult> {
        match called().as_str() {
            "e" => {
                let value = s.t.n(args.require(0, "value")?).value.clone();
                let text = if value.is_null() || value == Val::Num(0.0) {
                    String::new()
                } else {
                    value.js_string()
                };
                Ok(s.t.quoted("\"", &text, true, None, None).into())
            }
            "escape" => {
                let value = s.t.n(args.require(0, "value")?).value.js_string();
                let value = encode_full(&value)
                    .replace('=', "%3D")
                    .replace(':', "%3A")
                    .replace('#', "%23")
                    .replace(';', "%3B")
                    .replace('(', "%28")
                    .replace(')', "%29");
                let prevent = value.contains('%');
                let a = s.t.anonymous(Val::Str(value), None, None);
                if let Kind::Anonymous {
                    prevent_reparse, ..
                } = &mut s.t.m(a).kind
                {
                    *prevent_reparse = prevent;
                }
                Ok(a.into())
            }
            "replace" => replace(s, args),
            _ => format(s, args),
        }
    }
}

// Other functions.

fn svg_gradient(s: &mut Session<'_>, _: &mut Context, caller: &Caller, args: &Args) -> R<FnResult> {
    let descriptor = || {
        argument_error(
            "svg-gradient expects direction, start_color [start_position], [color position,]..., end_color [end_position] or direction, color list",
        )
    };
    let first = args.require(0, "toCSS")?;
    let direction = to_css_plain(&mut s.t, first)?;
    let stops: Vec<Option<Id>> = if args.len() == 2 {
        match s.t.n(args.0[1]).value.clone() {
            Val::Null => return js_undefined("length"),
            Val::List(l) if l.len() < 2 => return Err(descriptor()),
            Val::Str(t) if super::js::utf16_len(&t) < 2 => return Err(descriptor()),
            Val::List(l) => l.into_iter().map(Some).collect(),
            // It is an error too, but after that of the direction.
            _ => vec![None],
        }
    } else if args.len() < 3 {
        return Err(descriptor());
    } else {
        args.0[1..].iter().copied().map(Some).collect()
    };
    let mut gradient_type = "linear";
    let mut rectangle_dimension = "x=\"0\" y=\"0\" width=\"1\" height=\"1\"";
    let gradient_direction_svg = match direction.as_str() {
        "to bottom" => "x1=\"0%\" y1=\"0%\" x2=\"0%\" y2=\"100%\"",
        "to right" => "x1=\"0%\" y1=\"0%\" x2=\"100%\" y2=\"0%\"",
        "to bottom right" => "x1=\"0%\" y1=\"0%\" x2=\"100%\" y2=\"100%\"",
        "to top right" => "x1=\"0%\" y1=\"100%\" x2=\"100%\" y2=\"0%\"",
        "ellipse" | "ellipse at center" => {
            gradient_type = "radial";
            rectangle_dimension = "x=\"-50\" y=\"-50\" width=\"101\" height=\"101\"";
            "cx=\"50%\" cy=\"50%\" r=\"75%\""
        }
        _ => {
            return Err(argument_error(
                "svg-gradient direction must be 'to bottom', 'to right', 'to bottom right', 'to top right' or 'ellipse at center'",
            ));
        }
    };
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1 1\"><{gradient_type}Gradient id=\"g\" {gradient_direction_svg}>"
    );
    let count = stops.len();
    for (i, stop) in stops.into_iter().enumerate() {
        let mut color = stop;
        let mut position = None;
        if let Some(stop) = stop
            && s.t.is_expression(stop)
        {
            let nodes = s.t.list_of(stop);
            color = nodes.first().copied();
            position = nodes.get(1).copied();
        }
        let is_end = i == 0 || i + 1 == count;
        let Some(color) = color.filter(|&c| s.t.is_color(c)) else {
            return Err(descriptor());
        };
        if !(is_end && position.is_none()) && !position.is_some_and(|p| s.t.is_dimension(p)) {
            return Err(descriptor());
        }
        let offset = match position {
            Some(p) => to_css_plain(&mut s.t, p)?,
            None => (if i == 0 { "0%" } else { "100%" }).to_string(),
        };
        let (rgb, alpha) = s.t.color_parts(color);
        let opacity = if alpha < 1.0 {
            format!(" stop-opacity=\"{}\"", js_number(alpha))
        } else {
            String::new()
        };
        svg.push_str(&format!(
            "<stop offset=\"{offset}\" stop-color=\"{}\"{opacity}/>",
            to_hex(&rgb)
        ));
    }
    svg.push_str(&format!(
        "</{gradient_type}Gradient><rect {rectangle_dimension} fill=\"url(#g)\" /></svg>"
    ));
    let uri = format!("data:image/svg+xml,{}", encode_component(&svg));
    let info = Some(caller.info.clone());
    let quoted =
        s.t.quoted("'", &uri, false, Some(caller.index), info.clone());
    Ok(s.t.url(quoted, Some(caller.index), info, false).into())
}

fn types(s: &mut Session<'_>, _: &mut Context, _: &Caller, args: &Args) -> R<FnResult> {
    let name = called();
    let first = args.get(0);
    let is = |s: &Session<'_>, f: fn(&Kind) -> bool| first.is_some_and(|n| f(&s.t.n(n).kind));
    let is_unit = |s: &Session<'_>, unit: &str| {
        first.is_some_and(|n| s.t.is_dimension(n) && s.t.dimension_unit(n).equals(unit))
    };
    let result = match name.as_str() {
        "isruleset" => is(s, |k| matches!(k, Kind::DetachedRuleset { .. })),
        "iscolor" => is(s, |k| matches!(k, Kind::Color { .. })),
        "isnumber" => is(s, |k| matches!(k, Kind::Dimension { .. })),
        "isstring" => is(s, |k| matches!(k, Kind::Quoted { .. })),
        "iskeyword" => is(s, |k| matches!(k, Kind::Keyword)),
        "isurl" => is(s, |k| matches!(k, Kind::Url { .. })),
        "ispixel" => is_unit(s, "px"),
        "ispercentage" => is_unit(s, "%"),
        "isem" => is_unit(s, "em"),
        "isunit" => {
            let Some(unit) = args.get(1) else {
                return Err(argument_error(
                    "missing the required second argument to isunit.",
                ));
            };
            let Val::Str(name) = s.t.n(unit).value.clone() else {
                return Err(argument_error(
                    "Second argument to isunit should be a unit or a string.",
                ));
            };
            is_unit(s, &name)
        }
        "unit" => {
            let value = args.get(0);
            let Some(value) = value.filter(|&v| s.t.is_dimension(v)) else {
                let hint = if value.is_some_and(|v| matches!(s.t.n(v).kind, Kind::Operation { .. }))
                {
                    ". Have you forgotten parenthesis?"
                } else {
                    ""
                };
                return Err(argument_error(&format!(
                    "the first argument to unit must be a number{hint}"
                )));
            };
            let unit = match args.get(1) {
                None => String::new(),
                Some(u) if s.t.is_keyword(u) => s.t.text_of(u).to_string(),
                Some(u) => to_css_plain(&mut s.t, u)?,
            };
            let number = s.t.dimension_number(value);
            return dimension(s, number, Unit::of(&unit));
        }
        _ => {
            // get-unit
            let value = args.require(0, "unit")?;
            let unit = if s.t.is_dimension(value) {
                Val::Unit(Box::new(s.t.dimension_unit(value).clone()))
            } else {
                Val::Null
            };
            return Ok(s.t.anonymous(unit, None, None).into());
        }
    };
    Ok(yes_no(s, result))
}

fn style(s: &mut Session<'_>, cx: &mut Context, caller: &Caller, args: &Args) -> R<FnResult> {
    // When style() is used as a CSS function, arguments won't be valid Less
    // variables: undefined lets it be plain CSS.
    let Some(Val::Str(name)) = args.get(0).map(|a| s.t.n(a).value.clone()) else {
        return Ok(FnResult::None);
    };
    let variable =
        s.t.variable(&name, Some(caller.index), Some(caller.info.clone()));
    let result = (|| -> R<Id> {
        let value = eval(s, cx, variable)?;
        let text = to_css(&mut s.t, cx, value)?;
        Ok(s.t.anonymous(Val::Str(format!("style({text})")), None, None))
    })();
    match result {
        Ok(id) => Ok(id.into()),
        Err(Fail::Less(_)) => Ok(FnResult::None),
        Err(other) => Err(other),
    }
}

/// `loadArgument` of `data-uri()` and `image-size()`.
struct Loaded {
    path: String,
    fragment: String,
    file: Option<(String, Vec<u8>)>,
    error: Option<LessError>,
}

fn load_argument(s: &mut Session<'_>, caller: &Caller, node: Id) -> R<Loaded> {
    let Val::Str(value) = s.t.n(node).value.clone() else {
        return js_type_error("filePath.indexOf is not a function");
    };
    let (path, fragment) = match value.find('#') {
        Some(p) => (value[..p].to_string(), value[p..].to_string()),
        None => (value.clone(), String::new()),
    };
    let info = &caller.info;
    let current_directory = if info.rewrite_urls != 0 {
        &info.current_directory
    } else {
        &info.entry_path
    };
    if s.files.is_none() {
        let error = LessError::typed("File", format!("Can not set up FileManager for {path}"));
        return Ok(Loaded {
            path,
            fragment,
            file: None,
            error: Some(error),
        });
    }
    match super::imports::load_bytes(s, &path, current_directory) {
        Ok(file) => Ok(Loaded {
            path,
            fragment,
            file: Some(file),
            error: None,
        }),
        Err(Fail::Less(e)) => Ok(Loaded {
            path,
            fragment,
            file: None,
            error: Some(*e),
        }),
        Err(other) => Err(other),
    }
}

fn data_uri(s: &mut Session<'_>, cx: &mut Context, caller: &Caller, args: &Args) -> R<FnResult> {
    let mimetype_node = if args.get(1).is_none() {
        None
    } else {
        args.get(0)
    };
    let file_path_node = match args.get(1) {
        Some(n) => n,
        None => args.require(0, "value")?,
    };
    let loaded = load_argument(s, caller, file_path_node)?;
    let Some((_, contents)) = loaded.file else {
        s.warn(format!(
            "Skipped data-uri embedding of {} because file not found",
            loaded.path
        ));
        let url = s.t.url(
            file_path_node,
            Some(caller.index),
            Some(caller.info.clone()),
            false,
        );
        return Ok(eval(s, cx, url)?.into());
    };
    let (mimetype, use_base64) = match mimetype_node {
        None => {
            let mut mimetype = lookup_mime_type(&loaded.path);
            // use base 64 unless it's an ASCII or UTF-8 format
            let use_base64 = mimetype != "image/svg+xml" && !is_text_mime_type(&mimetype);
            if use_base64 {
                mimetype.push_str(";base64");
            }
            (mimetype, use_base64)
        }
        Some(node) => {
            let mimetype = s.t.n(node).value.js_string();
            let use_base64 = mimetype.ends_with(";base64");
            (mimetype, use_base64)
        }
    };
    let data = if use_base64 {
        base64(&contents)
    } else {
        encode_component(&String::from_utf8_lossy(&contents))
    };
    let info = Some(caller.info.clone());
    let quoted = s.t.quoted(
        "\"",
        &format!("data:{mimetype},{data}{}", loaded.fragment),
        false,
        Some(caller.index),
        info.clone(),
    );
    Ok(s.t.url(quoted, Some(caller.index), info, false).into())
}

fn base64(data: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(DIGITS[(n >> 18) as usize & 63] as char);
        out.push(DIGITS[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            DIGITS[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            DIGITS[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

fn image_size(s: &mut Session<'_>, _: &mut Context, caller: &Caller, args: &Args) -> R<FnResult> {
    let node = args.require(0, "value")?;
    let loaded = load_argument(s, caller, node)?;
    let Some((_, contents)) = loaded.file else {
        return Err(loaded.error.map_or_else(
            || Fail::Refused("image-size() without a file".into()),
            Fail::from,
        ));
    };
    let Some((width, height)) = super::image_size::read_image_size(&contents)? else {
        return Err(LessError::typed(
            "File",
            format!("Unrecognised image format for '{}'", loaded.path),
        )
        .into());
    };
    match called().as_str() {
        "image-size" => {
            let w = s.t.dimension(width, Unit::of("px"))?;
            let h = s.t.dimension(height, Unit::of("px"))?;
            Ok(s.t.expression(vec![w, h], None).into())
        }
        "image-width" => dimension(s, width, Unit::of("px")),
        _ => dimension(s, height, Unit::of("px")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uri_encodings_are_dart_ones() {
        let text = "a b[c]%\u{e9}#?&=+$,;:@!~*'()/|^`{}\"<>\\";
        assert_eq!(
            encode_full(text),
            "a%20b%5Bc%5D%25%C3%A9#?&=+$,;:@!~*'()/%7C%5E%60%7B%7D%22%3C%3E%5C"
        );
        assert_eq!(
            encode_component(text),
            "a%20b%5Bc%5D%25%C3%A9%23%3F%26%3D%2B%24%2C%3B%3A%40!~*'()%2F%7C%5E%60%7B%7D%22%3C%3E%5C"
        );
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(base64(b"abc"), "YWJj");
    }
}
