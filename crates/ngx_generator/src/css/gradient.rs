//! Gradients (`internal/css_parser/css_decls_gradient.go`).

use super::ast::{Token, WHITESPACE_AFTER, WHITESPACE_BEFORE, parse_float, tokens_equal};
use super::color::{
    WouldClip, channels, degrees, lerp, looks_like_color, parse_color, to_hex_without_clipping,
};
use super::color_spaces::{
    Color, ColorSpace, from_xyz, gam_srgb, lin_srgb, lin_srgb_to_xyz, to_xyz, xyz_to_lin_srgb,
};
use super::compat::feature;
use super::go_math::{fixed, log2, max, pow};
use super::lexer::T;
use super::parser::Parser;

struct Gradient {
    leading: Vec<Token>,
    stops: Vec<Stop>,
    is_conic: bool,
}

#[derive(Clone)]
struct Stop {
    color: Token,
    positions: Vec<Token>,
    midpoint: Option<Token>,
}

#[derive(Clone, Copy, PartialEq)]
enum HueMethod {
    Shorter,
    Longer,
    Increasing,
    Decreasing,
}

#[derive(Clone, Debug)]
struct Value {
    unit: String,
    value: f64,
}

impl Value {
    fn new(unit: &str, value: f64) -> Self {
        Value {
            unit: unit.to_string(),
            value,
        }
    }
}

fn parse_gradient(token: &Token) -> Option<Gradient> {
    if token.kind != T::Function {
        return None;
    }
    let name = token.text.to_lowercase();
    let name = name.strip_prefix("repeating-").unwrap_or(&name);
    if !matches!(
        name,
        "linear-gradient" | "radial-gradient" | "conic-gradient"
    ) {
        return None;
    }
    let tokens = token.children.as_deref()?;
    // `var()` may have commas.
    if tokens.iter().any(|t| t.is(T::Function, "var")) {
        return None;
    }
    let mut gradient = Gradient {
        leading: Vec::new(),
        stops: Vec::new(),
        is_conic: name == "conic-gradient",
    };
    let n = tokens.len();
    let mut i = 0;
    if n > 0 && !looks_like_color(&tokens[0]) {
        i = tokens.iter().position(|t| t.kind == T::Comma).unwrap_or(n);
        gradient.leading = tokens[..i].to_vec();
        i = (i + 1).min(n);
    }
    while i < n {
        let color = tokens[i].clone();
        if !looks_like_color(&color) {
            return None;
        }
        i += 1;
        let is_position = |t: &Token| t.kind.is_numeric() || t.is(T::Function, "calc");
        let mut positions = Vec::new();
        while positions.len() < 2 && i < n && is_position(&tokens[i]) {
            positions.push(tokens[i].clone());
            i += 1;
        }
        let mut midpoint = None;
        if i < n {
            if tokens[i].kind != T::Comma || i + 1 >= n {
                return None;
            }
            i += 1;
            if tokens[i].kind.is_numeric() {
                midpoint = Some(tokens[i].clone());
                i += 1;
                if tokens.get(i).is_none_or(|t| t.kind != T::Comma) {
                    return None;
                }
                i += 1;
            }
        }
        gradient.stops.push(Stop {
            color,
            positions,
            midpoint,
        });
    }
    Some(gradient)
}

impl Parser<'_> {
    pub fn lower_gradient(&self, token: Token, mut clip: WouldClip) -> Token {
        let Some(mut gradient) = parse_gradient(&token) else {
            return token;
        };
        let lower_midpoints = self.lowers(feature::GRADIENT_MIDPOINTS);
        let lower_interpolation = self.lowers(feature::GRADIENT_INTERPOLATION);
        // A browser without color spaces in gradients does not interpolate the
        // colors that have one as it should.
        let lower_spaces = lower_interpolation || self.lowers(feature::COLOR_FUNCTIONS);
        let mut did_expand = false;
        if (lower_midpoints || lower_spaces)
            && let Some(stops) = parse_stops(&gradient)
        {
            let has_space = stops.iter().any(|s| s.has_space);
            let has_midpoint = stops.iter().any(|s| s.midpoint.is_some());
            let interpolation = remove_interpolation(&gradient.leading);
            if interpolation.is_some() && lower_interpolation
                || has_space && lower_spaces
                || has_midpoint && lower_midpoints
            {
                let space = if has_space {
                    ColorSpace::Oklab
                } else {
                    ColorSpace::Srgb
                };
                let (leading, space, hue) = interpolation
                    .unwrap_or_else(|| (gradient.leading.clone(), space, HueMethod::Shorter));
                gradient.leading = leading;
                gradient.stops = expand(token.loc, stops, space, hue);
                did_expand = true;
            }
        }
        for stop in &mut gradient.stops {
            let color = std::mem::replace(&mut stop.color, Token::new(T::Ident, "", 0));
            stop.color = self.lower_color(color, clip.as_deref_mut());
        }
        if self.lowers(feature::GRADIENT_DOUBLE_POSITION) {
            gradient.stops = to_single_positions(gradient.stops);
        } else if self.minify_syntax {
            // The same color twice in a row has two positions.
            let stops = &gradient.stops;
            let has_double = (1..stops.len()).any(|i| {
                let (previous, stop) = (&stops[i - 1], &stops[i]);
                stop.positions.len() == 1
                    && previous.positions.len() == 1
                    && previous.midpoint.is_none()
                    && same_token(&previous.color, &stop.color)
            });
            if has_double {
                gradient.stops = to_double_positions(std::mem::take(&mut gradient.stops));
            }
        }
        if self.minify_syntax || did_expand {
            remove_implied_positions(&mut gradient);
        }
        let mut children = gradient.leading;
        for mut stop in gradient.stops {
            if !children.is_empty() {
                children.push(self.comma(token.loc));
            }
            if stop.positions.is_empty() && stop.midpoint.is_none() {
                stop.color.whitespace &= !WHITESPACE_AFTER;
            }
            children.push(stop.color);
            children.append(&mut stop.positions);
            if let Some(midpoint) = stop.midpoint {
                children.push(self.comma(token.loc));
                children.push(midpoint);
            }
        }
        token.with_children(children)
    }
}

fn same_token(a: &Token, b: &Token) -> bool {
    tokens_equal(std::slice::from_ref(a), std::slice::from_ref(b))
}

fn to_double_positions(single: Vec<Stop>) -> Vec<Stop> {
    let mut result = Vec::with_capacity(single.len());
    let mut stops = single.into_iter().peekable();
    while let Some(mut stop) = stops.next() {
        if stop.positions.len() == 1
            && stop.midpoint.is_none()
            && let Some(next) = stops
                .next_if(|next| next.positions.len() == 1 && same_token(&stop.color, &next.color))
        {
            stop.positions.extend(next.positions);
            stop.midpoint = next.midpoint;
        }
        result.push(stop);
    }
    result
}

fn to_single_positions(stops: Vec<Stop>) -> Vec<Stop> {
    if stops.iter().all(|s| s.positions.len() < 2) {
        return stops;
    }
    let mut out = Vec::new();
    for stop in stops {
        if stop.positions.is_empty() {
            out.push(stop);
            continue;
        }
        let n = stop.positions.len();
        for (i, position) in stop.positions.into_iter().enumerate() {
            out.push(Stop {
                color: stop.color.clone(),
                positions: vec![position.with_whitespace(WHITESPACE_BEFORE)],
                midpoint: stop.midpoint.clone().filter(|_| i + 1 == n),
            });
        }
    }
    out
}

fn remove_implied_positions(gradient: &mut Gradient) {
    let is_conic = gradient.is_conic;
    let stops = &mut gradient.stops;
    let positions: Vec<Option<Value>> = stops
        .iter()
        .map(|s| match s.positions.as_slice() {
            [position] => parse_value(position, is_conic).filter(|v| !v.value.is_nan()),
            _ => None,
        })
        .collect();
    let mut start = 0;
    while start < stops.len() {
        if let Some(first) = &positions[start] {
            let mut end = start + 1;
            while stops[end - 1].midpoint.is_none() && end < stops.len() {
                let Some(last) = positions[end].as_ref().filter(|v| v.unit == first.unit) else {
                    break;
                };
                let is_implied = |i: usize| {
                    let t = (i - start) as f64 / (end - start) as f64;
                    let implied = lerp(first.value, last.value, t);
                    let value = positions[i].as_ref().map_or(f64::NAN, |v| v.value);
                    // NaN is not larger than anything.
                    (value - implied).abs().partial_cmp(&0.01) != Some(std::cmp::Ordering::Greater)
                };
                if !(start + 1..end).all(is_implied) {
                    break;
                }
                end += 1;
            }
            if end - start > 1 {
                for stop in &mut stops[start + 1..end - 1] {
                    stop.positions.clear();
                }
                start = end - 1;
                continue;
            }
        }
        start += 1;
    }
    let is_zero = |t: &Token| match t.kind {
        T::Percentage => t.percentage() == "0",
        T::Dimension => t.dimension_value() == "0",
        _ => false,
    };
    if let Some(first) = stops.first_mut()
        && matches!(first.positions.as_slice(), [t] if is_zero(t))
    {
        first.positions.clear();
    }
    let is_end = |t: &Token| t.kind == T::Percentage && t.percentage() == "100";
    if let Some(last) = stops.last_mut()
        && matches!(last.positions.as_slice(), [t] if is_end(t))
    {
        last.positions.clear();
    }
}

fn parse_value(token: &Token, is_conic: bool) -> Option<Value> {
    match token.kind {
        T::Percentage => Some(Value::new("%", parse_float(token.percentage())?)),
        T::Dimension if is_conic => Some(Value::new("%", degrees(token)? * (100.0 / 360.0))),
        T::Dimension => {
            let value = parse_float(token.dimension_value())?;
            Some(Value::new(token.dimension_unit(), value))
        }
        T::Number if !is_conic && parse_float(&token.text)? == 0.0 => Some(Value::new("%", 0.0)),
        _ => None,
    }
}

/// The tokens without the interpolation method, and the method.
fn remove_interpolation(tokens: &[Token]) -> Option<(Vec<Token>, ColorSpace, HueMethod)> {
    let is_method = |w: &[Token]| w[0].is(T::Ident, "in") && w[1].kind == T::Ident;
    let i = tokens.windows(2).position(is_method)?;
    let mut end = i + 2;
    let space = ColorSpace::of(&tokens[i + 1].text.to_lowercase())?;
    let mut hue = HueMethod::Shorter;
    if space.is_polar()
        && tokens.get(i + 3).is_some_and(|t| t.is(T::Ident, "hue"))
        && tokens[i + 2].kind == T::Ident
    {
        hue = match tokens[i + 2].text.to_lowercase().as_str() {
            "shorter" => HueMethod::Shorter,
            "longer" => HueMethod::Longer,
            "increasing" => HueMethod::Increasing,
            "decreasing" => HueMethod::Decreasing,
            _ => return None,
        };
        end = i + 4;
    }
    let mut remaining = [&tokens[..i], &tokens[end..]].concat();
    if let Some(first) = remaining.first_mut() {
        first.whitespace &= !WHITESPACE_BEFORE;
    }
    if let Some(last) = remaining.last_mut() {
        last.whitespace &= !WHITESPACE_AFTER;
    }
    Some((remaining, space, hue))
}

/// A color stop, to interpolate.
struct ParsedStop {
    /// It may be a sum of two units.
    position: Vec<Value>,
    midpoint: Option<Value>,
    xyz: Color,
    rgb: Color,
    alpha: f64,
    /// The color in the space of the interpolation.
    v: Color,
    has_space: bool,
}

fn parse_stops(gradient: &Gradient) -> Option<Vec<ParsedStop>> {
    let mut stops: Vec<ParsedStop> = Vec::new();
    for stop in &gradient.stops {
        let color = parse_color(&stop.color)?;
        let [r, g, b, a] = channels(color.hex).map(|v| f64::from(v) / 255.0);
        let (xyz, rgb) = match color.xyz {
            None => (lin_srgb_to_xyz(lin_srgb((r, g, b))), (r, g, b)),
            Some(xyz) => (xyz, gam_srgb(xyz_to_lin_srgb(xyz))),
        };
        let mut positions = Vec::new();
        for token in &stop.positions {
            positions.push(vec![parse_value(token, gradient.is_conic)?]);
        }
        if positions.is_empty() {
            positions.push(Vec::new());
        }
        for position in positions {
            stops.push(ParsedStop {
                position,
                midpoint: None,
                xyz,
                rgb,
                alpha: a,
                v: (0.0, 0.0, 0.0),
                has_space: color.xyz.is_some(),
            });
        }
        if let Some(midpoint) = &stop.midpoint {
            let midpoint = parse_value(midpoint, gradient.is_conic)?;
            stops.last_mut()?.midpoint = Some(midpoint);
        }
    }
    if stops.is_empty() {
        return Some(stops);
    }
    let last = stops.len() - 1;
    for (i, value) in [(0, 0.0), (last, 100.0)] {
        if stops[i].position.is_empty() {
            stops[i].position = vec![Value::new("%", value)];
        }
    }
    // Each position is after the one before it.
    for i in 0..stops.len() {
        let mut previous = Value::new("", 0.0);
        for before in stops[..i].iter().rev() {
            if let Some(midpoint) = &before.midpoint {
                previous = midpoint.clone();
                break;
            }
            if let [position] = before.position.as_slice() {
                previous = position.clone();
                break;
            }
        }
        let stop = &mut stops[i];
        if let [position] = stop.position.as_mut_slice() {
            if previous.unit == position.unit {
                position.value = max(previous.value, position.value);
            }
            previous = position.clone();
        }
        if let Some(midpoint) = &mut stop.midpoint
            && previous.unit == midpoint.unit
        {
            midpoint.value = max(previous.value, midpoint.value);
        }
    }
    // The positions that are missing.
    let mut missing = Vec::new();
    for i in 0..stops.len() {
        if stops[i].position.len() == 1 {
            continue;
        }
        let (mut from, mut to) = (Value::new("", 0.0), Value::new("", 0.0));
        let (mut from_count, mut to_count) = (0, 0);
        for before in stops[..i].iter().rev() {
            from_count += 1;
            if let Some(midpoint) = &before.midpoint {
                from = midpoint.clone();
                break;
            }
            if let [position] = before.position.as_slice() {
                from = position.clone();
                break;
            }
        }
        for j in i..stops.len() {
            to_count += 1;
            if let Some(midpoint) = &stops[j].midpoint {
                to = midpoint.clone();
                break;
            }
            if let Some([position]) = stops.get(j + 1).map(|s| s.position.as_slice()) {
                to = position.clone();
                break;
            }
        }
        let t = f64::from(from_count) / f64::from(from_count + to_count);
        missing.push((
            i,
            if from.unit == to.unit {
                vec![Value::new(&from.unit, lerp(from.value, to.value, t))]
            } else {
                vec![
                    Value::new(&from.unit, (-t + 1.0) * from.value),
                    Value::new(&to.unit, t * to.value),
                ]
            },
        ));
    }
    for (i, position) in missing {
        stops[i].position = position;
    }
    for (i, stop) in stops.iter().enumerate() {
        let Some(midpoint) = &stop.midpoint else {
            continue;
        };
        let has_its_unit =
            |s: &ParsedStop| matches!(s.position.as_slice(), [p] if p.unit == midpoint.unit);
        if !has_its_unit(stop) || !stops.get(i + 1).is_some_and(has_its_unit) {
            return None;
        }
    }
    Some(stops)
}

/// A point between two color stops.
#[derive(Clone, Copy)]
struct Point {
    rgb: Color,
    alpha: f64,
    t: f64,
}

struct Expansion {
    loc: usize,
    space: ColorSpace,
    hue: HueMethod,
    stops: Vec<Stop>,
}

/// The stops, and others between them that approximate the interpolation.
fn expand(loc: usize, mut stops: Vec<ParsedStop>, space: ColorSpace, hue: HueMethod) -> Vec<Stop> {
    for stop in &mut stops {
        stop.v = from_xyz(stop.xyz, space);
        if stop.alpha < 1.0 {
            stop.v = scale(stop.v, |c| c * stop.alpha, space);
        }
    }
    let mut e = Expansion {
        loc,
        space,
        hue,
        stops: Vec::new(),
    };
    for (i, stop) in stops.iter().enumerate() {
        e.add(stop.xyz, stop.alpha, &stop.position);
        if let Some(next) = stops.get(i + 1) {
            let point = |s: &ParsedStop, t| Point {
                rgb: s.rgb,
                alpha: s.alpha,
                t,
            };
            e.between(0, stop, next, point(stop, 0.0), point(next, 1.0));
        }
    }
    e.stops
}

impl Expansion {
    fn add(&mut self, xyz: Color, alpha: f64, position: &[Value]) {
        self.stops.push(Stop {
            color: color_token(self.loc, xyz, alpha),
            positions: vec![position_token(self.loc, position).with_whitespace(WHITESPACE_BEFORE)],
            midpoint: None,
        });
    }

    fn between(
        &mut self,
        depth: u32,
        from: &ParsedStop,
        to: &ParsedStop,
        previous: Point,
        next: Point,
    ) {
        if depth > 4 {
            return;
        }
        let t = (previous.t + next.t) / 2.0;
        let mut position_t = t;
        if let Some(midpoint) = &from.midpoint {
            let (start, end) = (from.position[0].value, to.position[0].value);
            let stop = lerp(start, end, t);
            let h = (midpoint.value - start) / (end - start);
            let p = (stop - start) / (end - start);
            position_t = if h <= 0.0 {
                1.0
            } else if h >= 1.0 {
                0.0
            } else {
                pow(p, -1.0 / log2(h))
            };
        }
        let alpha = lerp(from.alpha, to.alpha, position_t);
        let mut v = self.interpolate(from.v, to.v, position_t);
        if alpha > 0.0 && alpha < 1.0 {
            v = scale(v, |c| c / alpha, self.space);
        }
        let xyz = to_xyz(v, self.space);
        let rgb = gam_srgb(xyz_to_lin_srgb(xyz));
        // It is enough when the middle in sRGB is near.
        let epsilon = 4.0 / 255.0;
        let distance = |v: f64, before: f64, after: f64| {
            v * alpha - (before * previous.alpha + after * next.alpha) / 2.0
        };
        let dr = distance(rgb.0, previous.rgb.0, next.rgb.0);
        let dg = distance(rgb.1, previous.rgb.1, next.rgb.1);
        let db = distance(rgb.2, previous.rgb.2, next.rgb.2);
        if dr * dr + dg * dg + db * db < epsilon * epsilon {
            return;
        }
        let point = Point { rgb, alpha, t };
        self.between(depth + 1, from, to, previous, point);
        self.add(
            xyz,
            alpha,
            &interpolate_positions(&from.position, &to.position, t),
        );
        self.between(depth + 1, from, to, point, next);
    }

    fn interpolate(&self, a: Color, b: Color, t: f64) -> Color {
        let hue = |a, b| interpolate_hues(a, b, t, self.hue);
        let v1 = lerp(a.1, b.1, t);
        match self.space {
            ColorSpace::Hsl | ColorSpace::Hwb => (hue(a.0, b.0), v1, lerp(a.2, b.2, t)),
            ColorSpace::Lch | ColorSpace::Oklch => (lerp(a.0, b.0, t), v1, hue(a.2, b.2)),
            _ => (lerp(a.0, b.0, t), v1, lerp(a.2, b.2, t)),
        }
    }
}

fn interpolate_hues(a: f64, b: f64, t: f64, method: HueMethod) -> f64 {
    let (mut a, mut b) = (a / 360.0, b / 360.0);
    a -= a.floor();
    b -= b.floor();
    let delta = b - a;
    match method {
        HueMethod::Shorter => {
            if delta > 0.5 {
                a += 1.0;
            }
            if delta < -0.5 {
                b += 1.0;
            }
        }
        HueMethod::Longer => {
            if delta > 0.0 && delta < 0.5 {
                a += 1.0;
            }
            if delta > -0.5 && delta <= 0.0 {
                b += 1.0;
            }
        }
        HueMethod::Increasing => {
            if b < a {
                b += 1.0;
            }
        }
        HueMethod::Decreasing => {
            if a < b {
                a += 1.0;
            }
        }
    }
    lerp(a, b, t) * 360.0
}

fn interpolate_positions(a: &[Value], b: &[Value], t: f64) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let mut add = |term: &Value, factor: f64| {
        let value = factor * term.value;
        match out.iter_mut().find(|v| v.unit == term.unit) {
            Some(v) => v.value += value,
            None => out.push(Value::new(&term.unit, value + 0.0)),
        }
    };
    a.iter().for_each(|term| add(term, -t + 1.0));
    b.iter().for_each(|term| add(term, t));
    // One zero is enough to keep the unit of the others.
    if out.len() > 1
        && let Some(zero) = out.iter().position(|v| v.value == 0.0)
    {
        out.remove(zero);
    }
    out
}

/// Applies `f` to every component but the hue.
fn scale(v: Color, f: impl Fn(f64) -> f64, space: ColorSpace) -> Color {
    match space {
        ColorSpace::Hsl | ColorSpace::Hwb => (v.0, f(v.1), f(v.2)),
        ColorSpace::Lch | ColorSpace::Oklch => (f(v.0), f(v.1), v.2),
        _ => (f(v.0), f(v.1), f(v.2)),
    }
}

fn float_text(value: f64, decimals: usize) -> String {
    let text = fixed(value, decimals);
    let text = text.trim_end_matches('0');
    text.strip_suffix('.').unwrap_or(text).to_string()
}

fn value_token(loc: usize, value: &Value) -> Token {
    let text = float_text(value.value, 2);
    if value.unit == "%" {
        return Token::new(T::Percentage, format!("{text}%"), loc);
    }
    Token {
        unit_offset: text.len(),
        ..Token::new(T::Dimension, format!("{text}{}", value.unit), loc)
    }
}

const BOTH: u8 = WHITESPACE_BEFORE | WHITESPACE_AFTER;

fn position_token(loc: usize, terms: &[Value]) -> Token {
    if let [term] = terms {
        return value_token(loc, term);
    }
    let mut children = Vec::new();
    for (i, term) in terms.iter().enumerate() {
        if i > 0 {
            children.push(Token::new(T::DelimPlus, "+", loc).with_whitespace(BOTH));
        }
        children.push(value_token(loc, term));
    }
    Token::new(T::Function, "calc", loc).with_children(children)
}

fn color_token(loc: usize, xyz: Color, a: f64) -> Token {
    // NaN, between two stops at the same place, is 0.
    let alpha = (a * 255.0).round() as i64;
    if let Some(hex) = to_hex_without_clipping(xyz, alpha as u32) {
        let text = if alpha == 255 {
            format!("{:06x}", hex >> 8)
        } else {
            format!("{hex:08x}")
        };
        return Token::new(T::Hash, text, loc);
    }
    let number = |value, whitespace| {
        Token::new(T::Number, float_text(value, 3), loc).with_whitespace(whitespace)
    };
    let mut children = vec![
        Token::new(T::Ident, "xyz", loc).with_whitespace(WHITESPACE_AFTER),
        number(xyz.0, BOTH),
        number(xyz.1, BOTH),
        number(xyz.2, WHITESPACE_BEFORE),
    ];
    if a < 1.0 {
        children.push(Token::new(T::DelimSlash, "/", loc).with_whitespace(BOTH));
        children.push(number(a, WHITESPACE_BEFORE));
    }
    Token::new(T::Function, "color", loc).with_children(children)
}
