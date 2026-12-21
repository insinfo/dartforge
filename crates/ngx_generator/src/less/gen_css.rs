//! The output of the nodes: `genCSS` and `toCSS` of the files of `tree/`,
//! and `tree/debug_info.dart`.

use super::context::{Context, CssOutput, StringOutput};
use super::error::LessError;
use super::js::{dmax, dmin, js_number, js_round, to_fixed};
use super::tree::{DebugInfo, DeclName, Id, Kind, Nestable, Tree, Val};
use super::{Fail, R, js_type_error, js_undefined};

/// `Node.fround`: the number rounded to the precision of the context.
pub(crate) fn fround(precision: Option<usize>, value: f64) -> f64 {
    let Some(precision) = precision else {
        return value;
    };
    if value == value.trunc() && value.abs() < 1e15 {
        return value;
    }
    // add "epsilon" to ensure numbers like 1.000000005 (represented as
    // 1.000000004999...) are properly rounded:
    to_fixed(value + 2e-16, precision)
        .parse::<f64>()
        .unwrap_or(f64::NAN)
}

fn clamp(v: f64, max: f64) -> f64 {
    dmin(dmax(v, 0.0), max)
}

/// `Color._toHex`.
pub(crate) fn to_hex(values: &[f64]) -> String {
    let mut out = String::from("#");
    for &component in values {
        let c = clamp(js_round(component), 255.0);
        if c.is_nan() {
            out.push_str("NaN");
        } else {
            if c < 16.0 {
                out.push('0');
            }
            out.push_str(&format!("{:x}", c as i64));
        }
    }
    out
}

/// `Color.toHSL`: hue in degrees, saturation and lightness in 0..1.
pub(crate) fn to_hsl(rgb: [f64; 3]) -> (f64, f64, f64) {
    let (r, g, b) = (rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0);
    let max = dmax(dmax(r, g), b);
    let min = dmin(dmin(r, g), b);
    let l = (max + min) / 2.0;
    let d = max - min;
    let (mut h, mut s) = (0.0, 0.0);
    if max != min {
        s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        h = hue(r, g, b, max, d);
    }
    (h * 360.0, s, l)
}

/// `Color.toHSV`: hue in degrees, saturation and value in 0..1.
pub(crate) fn to_hsv(rgb: [f64; 3]) -> (f64, f64, f64) {
    let (r, g, b) = (rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0);
    let max = dmax(dmax(r, g), b);
    let min = dmin(dmin(r, g), b);
    let d = max - min;
    let h = if max == min {
        0.0
    } else {
        hue(r, g, b, max, d) * 360.0
    };
    let s = if max == 0.0 { 0.0 } else { d / max };
    (h, s, max)
}

fn hue(r: f64, g: f64, b: f64, max: f64, d: f64) -> f64 {
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h / 6.0
}

/// `Color.toCSS`.
pub(crate) fn color_css(t: &Tree, cx: &Context, id: Id) -> String {
    let (rgb, alpha) = t.color_parts(id);
    let compress = cx.compress;
    let alpha = fround(cx.num_precision, alpha);
    let mut color_function = None;
    match t.n(id).value.str() {
        Some(value) if !value.is_empty() => {
            if value.starts_with("rgb") {
                if alpha < 1.0 {
                    color_function = Some("rgba");
                }
            } else if value.starts_with("hsl") {
                color_function = Some(if alpha < 1.0 { "hsla" } else { "hsl" });
            } else {
                return value.to_string();
            }
        }
        _ => {
            if alpha < 1.0 {
                color_function = Some("rgba");
            }
        }
    }
    if let Some(function) = color_function {
        let args: Vec<String> = if function == "rgba" {
            let mut args: Vec<String> = rgb
                .iter()
                .map(|c| js_number(clamp(js_round(*c), 255.0)))
                .collect();
            args.push(js_number(clamp(alpha, 1.0)));
            args
        } else {
            let (h, s, l) = to_hsl(rgb);
            let mut args = vec![
                js_number(fround(cx.num_precision, h)),
                format!("{}%", js_number(fround(cx.num_precision, s * 100.0))),
                format!("{}%", js_number(fround(cx.num_precision, l * 100.0))),
            ];
            if function == "hsla" {
                args.push(js_number(clamp(alpha, 1.0)));
            }
            args
        };
        return format!(
            "{function}({})",
            args.join(if compress { "," } else { ", " })
        );
    }
    let color = to_hex(&rgb);
    let b = color.as_bytes();
    // Convert color to short format
    if compress && b.len() >= 7 && b[1] == b[2] && b[3] == b[4] && b[5] == b[6] {
        return format!("#{}{}{}", b[1] as char, b[3] as char, b[5] as char);
    }
    color
}

/// The text of a number of a dimension (without its unit).
pub(crate) fn dimension_text(cx: &Context, number: f64) -> String {
    let value = fround(cx.num_precision, number);
    let mut text = js_number(value);
    if value != 0.0 && value < 0.000001 && value > -0.000001 {
        // would be output 1e-6 etc.
        text = to_fixed(value, 20).trim_end_matches('0').to_string();
    }
    text
}

fn dimension_gen_css(t: &Tree, cx: &Context, id: Id, out: &mut dyn CssOutput) -> R<()> {
    let unit = t.dimension_unit(id);
    if cx.strict_units && !unit.is_singular() {
        return Err(LessError::new(format!(
            "Multiple units in dimension. Correct the units or use the unit function. Bad unit: {}",
            unit.text()
        ))
        .into());
    }
    let value = fround(cx.num_precision, t.dimension_number(id));
    let mut text = dimension_text(cx, t.dimension_number(id));
    if cx.compress {
        // Zero values doesn't need a unit
        if value == 0.0 && unit.is_length() {
            out.push(&text);
            return Ok(());
        }
        // Float values doesn't need a leading zero
        if value > 0.0 && value < 1.0 {
            text = text[1..].to_string();
        }
    }
    out.push(&text);
    // `Unit.genCSS`: it may add nothing.
    let strict_units = cx.strict_units;
    if unit.numerator.len() == 1 {
        out.push(&unit.numerator[0]);
    } else if !strict_units && let Some(backup) = &unit.backup_unit {
        out.push(backup);
    } else if !strict_units && !unit.denominator.is_empty() {
        out.push(&unit.denominator[0]);
    }
    Ok(())
}

/// `toCSS` of a node.
pub(crate) fn to_css(t: &mut Tree, cx: &mut Context, id: Id) -> R<String> {
    match &t.n(id).kind {
        Kind::Color { .. } => Ok(color_css(t, cx, id)),
        Kind::Combinator => Ok(combinator_css(t, cx, id)),
        Kind::Element { .. } => element_css(t, cx, id),
        Kind::Attribute { .. } => attribute_css(t, cx, id),
        _ => {
            let mut out = StringOutput::new();
            gen_css(t, cx, id, &mut out)?;
            Ok(out.out)
        }
    }
}

/// `toCSS(Context())`.
pub(crate) fn to_css_plain(t: &mut Tree, id: Id) -> R<String> {
    to_css(t, &mut Context::new(), id)
}

fn combinator_css(t: &Tree, cx: &Context, id: Id) -> String {
    let value = t.text_of(id);
    if cx.compress || value.is_empty() || value == " " || value == "|" {
        value.to_string()
    } else {
        format!(" {value} ")
    }
}

fn element_css(t: &mut Tree, cx: &mut Context, id: Id) -> R<String> {
    let Kind::Element { combinator, .. } = t.n(id).kind else {
        unreachable!()
    };
    let text = match t.n(id).value.clone() {
        Val::Node(value) => {
            let first_selector = cx.first_selector;
            // selector in parens should not be affected by outer selector
            // flags (breaks only interpolated selectors - see #1973)
            if t.is_paren(value) {
                cx.first_selector = true;
            }
            let text = to_css(t, cx, value)?;
            cx.first_selector = first_selector;
            text
        }
        Val::Str(s) => s,
        other => other.js_string(),
    };
    if text.is_empty() && t.text_of(combinator).starts_with('&') {
        return Ok(String::new());
    }
    Ok(combinator_css(t, cx, combinator) + &text)
}

fn attribute_css(t: &mut Tree, cx: &mut Context, id: Id) -> R<String> {
    let Kind::Attribute { key, op, cif } = t.n(id).kind.clone() else {
        unreachable!()
    };
    let mut text = match key {
        Val::Node(key) => to_css(t, cx, key)?,
        other => other.js_string(),
    };
    if let Some(op) = &op {
        let value = t.n(id).value.clone();
        if value.is_null() {
            return js_type_error("Cannot read properties of null (reading 'toCSS')");
        }
        text.push_str(op);
        match value {
            Val::Node(value) => text.push_str(&to_css(t, cx, value)?),
            other => text.push_str(&other.js_string()),
        }
    }
    if let Some(cif) = cif {
        text = format!("{text} {cif}");
    }
    Ok(format!("[{text}]"))
}

/// `getDebugInfo`: the line of a node, in one of the formats of
/// `dumpLineNumbers`.
pub(crate) fn debug_info_text(
    cx: &Context,
    info: Option<&DebugInfo>,
    line_separator: &str,
) -> String {
    let (Some(mode), Some(info)) = (cx.dump_line_numbers.as_deref(), info) else {
        return String::new();
    };
    if cx.compress {
        return String::new();
    }
    let comment = || {
        format!(
            "/* line {}, {} */\n",
            info.line_number,
            info.file_name.as_deref().unwrap_or("undefined")
        )
    };
    let media_query = || {
        let mut filename = info.file_name.clone().unwrap_or_else(|| "undefined".into());
        if !has_protocol(&filename) {
            filename = format!("file://{filename}");
        }
        let mut escaped = String::new();
        for c in filename.chars() {
            match c {
                '\\' => escaped.push_str("\\/"),
                '.' | ':' | '/' => {
                    escaped.push('\\');
                    escaped.push(c);
                }
                _ => escaped.push(c),
            }
        }
        format!(
            "@media -sass-debug-info{{filename{{font-family:{escaped}}}line{{font-family:\\00003{}}}}}\n",
            info.line_number
        )
    };
    match mode {
        "comments" => comment(),
        "mediaquery" => media_query(),
        "all" => comment() + line_separator + &media_query(),
        _ => String::new(),
    }
}

/// `^[a-z]+:\/\/` (case-insensitive).
fn has_protocol(text: &str) -> bool {
    let letters = text.bytes().take_while(u8::is_ascii_alphabetic).count();
    letters > 0 && text[letters..].starts_with("://")
}

/// `genCSS` of a node.
pub(crate) fn gen_css(t: &mut Tree, cx: &mut Context, id: Id, out: &mut dyn CssOutput) -> R<()> {
    let kind = &t.n(id).kind;
    match kind {
        Kind::NodeArray(_) | Kind::Bool(_) => js_type_error("value[i].genCSS is not a function"),
        Kind::Hole => js_undefined("genCSS"),
        Kind::Missing => js_type_error("Cannot read properties of null (reading 'genCSS')"),
        Kind::Color { .. } => {
            let text = color_css(t, cx, id);
            out.push(&text);
            Ok(())
        }
        Kind::Dimension { .. } => dimension_gen_css(t, cx, id, out),
        Kind::Keyword => {
            let value = t.text_of(id);
            if value == "%" {
                return Err(LessError::typed("Syntax", "Invalid % without number").into());
            }
            let value = value.to_string();
            out.push(&value);
            Ok(())
        }
        Kind::Combinator => {
            let text = combinator_css(t, cx, id);
            out.push(&text);
            Ok(())
        }
        Kind::Element { .. } => {
            let text = element_css(t, cx, id)?;
            let info = t.file_info(id);
            let index = t.index(id);
            out.push_at(&text, Some(&info), Some(index));
            Ok(())
        }
        Kind::Attribute { .. } => {
            let text = attribute_css(t, cx, id)?;
            out.push(&text);
            Ok(())
        }
        Kind::Selector(s) => {
            let elements = s.elements.clone();
            if !cx.first_selector {
                let Some(&first) = elements.first() else {
                    return js_undefined("combinator");
                };
                let Some(combinator) = t.element_combinator(first) else {
                    return js_undefined("value");
                };
                if t.text_of(combinator).is_empty() {
                    let info = t.file_info(id);
                    let index = t.index(id);
                    out.push_at(" ", Some(&info), Some(index));
                }
            }
            for element in elements {
                gen_css(t, cx, element, out)?;
            }
            Ok(())
        }
        Kind::Quoted { quote, escaped, .. } => {
            let (quote, escaped) = (quote.clone(), *escaped);
            let text = t.text_of(id).to_string();
            if !escaped {
                let info = t.file_info(id);
                let index = t.index(id);
                out.push_at(&quote, Some(&info), Some(index));
            }
            out.push(&text);
            if !escaped {
                out.push(&quote);
            }
            Ok(())
        }
        Kind::Expression { .. } => {
            let nodes = t.list_of(id);
            let spaced = t.n(id).no_spacing != Some(true);
            for (i, &node) in nodes.iter().enumerate() {
                gen_css(t, cx, node, out)?;
                if spaced && i + 1 < nodes.len() {
                    let next = nodes[i + 1];
                    if !(t.is_anonymous(next) && t.n(next).value == Val::Str(",".into())) {
                        out.push(" ");
                    }
                }
            }
            Ok(())
        }
        Kind::Value => {
            let nodes = t.list_of(id);
            for (i, &node) in nodes.iter().enumerate() {
                gen_css(t, cx, node, out)?;
                if i + 1 < nodes.len() {
                    out.push(if cx.compress { "," } else { ", " });
                }
            }
            Ok(())
        }
        Kind::Declaration(d) => {
            let name = match &d.name {
                DeclName::Str(s) => s.clone(),
                DeclName::Nodes(n) => vec!["[object Object]"; n.len()].join(","),
            };
            let (important, inline) = (d.important.clone(), d.inline);
            let info = t.file_info(id);
            let index = t.index(id);
            out.push_at(
                &format!("{name}{}", if cx.compress { ":" } else { ": " }),
                Some(&info),
                Some(index),
            );
            let value = t.value_node(id);
            let result = match value {
                Some(value) => gen_css(t, cx, value, out),
                None => js_type_error("Cannot read properties of null (reading 'genCSS')"),
            };
            if let Err(Fail::Less(mut e)) = result {
                e.index = t.n(id).own_index;
                e.filename = t
                    .n(id)
                    .own_file_info
                    .as_ref()
                    .and_then(|i| i.filename.clone());
                return Err(Fail::Less(e));
            }
            result?;
            let end = if inline || (cx.last_rule && cx.compress) {
                ""
            } else {
                ";"
            };
            let own_info = t.n(id).own_file_info.clone();
            let own_index = t.n(id).own_index;
            out.push_at(&format!("{important}{end}"), own_info.as_ref(), own_index);
            Ok(())
        }
        Kind::Call { name, args, .. } => {
            let name = name.clone();
            let Some(args) = args.clone() else {
                return js_type_error("Cannot read properties of null (reading 'length')");
            };
            let info = t.file_info(id);
            let index = t.index(id);
            out.push_at(&format!("{name}("), Some(&info), Some(index));
            for (i, &arg) in args.iter().enumerate() {
                gen_css(t, cx, arg, out)?;
                if i + 1 < args.len() {
                    out.push(", ");
                }
            }
            out.push(")");
            Ok(())
        }
        Kind::Url { .. } => {
            out.push("url(");
            let value = t.value_node(id).unwrap_or(id);
            gen_css(t, cx, value, out)?;
            out.push(")");
            Ok(())
        }
        Kind::Import(import) => {
            let (css, path, features) = (import.css, import.path, import.features);
            let Some(path) = path else {
                return js_type_error("Cannot read properties of null (reading 'ownFileInfo')");
            };
            if css == Some(true) {
                let Some(path_info) = t.n(path).own_file_info.clone() else {
                    return js_undefined("reference");
                };
                if !path_info.reference {
                    let own_info = t.n(id).own_file_info.clone();
                    let own_index = t.n(id).own_index;
                    out.push_at("@import ", own_info.as_ref(), own_index);
                    gen_css(t, cx, path, out)?;
                    if let Some(features) = features {
                        out.push(" ");
                        gen_css(t, cx, features, out)?;
                    }
                    out.push(";");
                }
            }
            Ok(())
        }
        Kind::Comment { debug_info, .. } => {
            if let Some(info) = debug_info.clone() {
                let text = debug_info_text(cx, Some(&info), "");
                let file_info = t.file_info(id);
                let index = t.index(id);
                out.push_at(&text, Some(&file_info), Some(index));
            }
            let value = t.text_of(id).to_string();
            out.push(&value);
            Ok(())
        }
        Kind::Anonymous { map_lines, .. } => {
            let map_lines = *map_lines;
            let value = t.n(id).value.clone();
            let visible = !value.is_null() && value != Val::Str(String::new());
            t.m(id).node_visible = Some(visible);
            if visible {
                let text = match &value {
                    Val::Str(s) => s.clone(),
                    other => other.js_string(),
                };
                let own_info = t.n(id).own_file_info.clone();
                let own_index = t.n(id).own_index;
                out.add(Some(&text), own_info.as_ref(), own_index, map_lines);
            }
            Ok(())
        }
        Kind::Paren => {
            out.push("(");
            let value = t.value_node(id).unwrap_or(id);
            gen_css(t, cx, value, out)?;
            out.push(")");
            Ok(())
        }
        Kind::Negative => {
            out.push("-");
            let value = t.value_node(id).unwrap_or(id);
            gen_css(t, cx, value, out)
        }
        Kind::Assignment { key } => {
            let text = format!("{key}=");
            out.push(&text);
            let value = t.value_node(id).unwrap_or(id);
            gen_css(t, cx, value, out)
        }
        Kind::Operation {
            op,
            operands,
            is_spaced,
        } => {
            let (op, operands, is_spaced) = (op.clone(), operands.clone(), *is_spaced);
            gen_css(t, cx, operands[0], out)?;
            if is_spaced {
                out.push(" ");
            }
            out.push(&op);
            if is_spaced {
                out.push(" ");
            }
            gen_css(t, cx, operands[1], out)
        }
        Kind::QueryInParens(q) => {
            let (op, lvalue, mvalue, op2, rvalue) =
                (q.op.clone(), q.lvalue, q.mvalue, q.op2.clone(), q.rvalue);
            let Some(lvalue) = lvalue else {
                return js_type_error("Cannot read properties of null (reading 'genCSS')");
            };
            gen_css(t, cx, lvalue, out)?;
            out.push(&format!(" {op} "));
            let Some(mvalue) = mvalue else {
                return js_type_error("Cannot read properties of null (reading 'genCSS')");
            };
            gen_css(t, cx, mvalue, out)?;
            if let Some(rvalue) = rvalue {
                out.push(&format!(" {} ", op2.as_deref().unwrap_or("null")));
                gen_css(t, cx, rvalue, out)?;
            }
            Ok(())
        }
        Kind::AtRule(a) => {
            if let Some(nestable) = a.nestable {
                let (features, rules) = (a.features, a.rules.clone());
                let own_info = t.n(id).own_file_info.clone();
                let own_index = t.n(id).own_index;
                let name = if nestable == Nestable::Media {
                    "@media "
                } else {
                    "@container "
                };
                out.push_at(name, own_info.as_ref(), own_index);
                if let Some(features) = features {
                    gen_css(t, cx, features, out)?;
                }
                return output_ruleset(t, cx, out, &rules.unwrap_or_default());
            }
            let name = a.name.clone();
            let rules = a.rules.clone().or_else(|| a.declarations.clone());
            let info = t.file_info(id);
            let index = t.index(id);
            out.push_at(&name, Some(&info), Some(index));
            if let Some(value) = t.value_node(id) {
                out.push(" ");
                gen_css(t, cx, value, out)?;
            }
            match rules {
                Some(rules) => output_ruleset(t, cx, out, &rules),
                None => {
                    out.push(";");
                    Ok(())
                }
            }
        }
        Kind::Ruleset(_) => ruleset_gen_css(t, cx, id, out),
        // The base `genCSS`: the value as a string.
        _ => {
            let value = t.n(id).value.clone();
            match value {
                Val::Null => out.add(None, None, None, false),
                other => out.push(&other.js_string()),
            }
            Ok(())
        }
    }
}

/// `AtRule.outputRuleset`.
pub(crate) fn output_ruleset(
    t: &mut Tree,
    cx: &mut Context,
    out: &mut dyn CssOutput,
    rules: &[Id],
) -> R<()> {
    cx.tab_level += 1;
    // Compressed
    if cx.compress {
        out.push("{");
        for &rule in rules {
            gen_css(t, cx, rule, out)?;
        }
        out.push("}");
        cx.tab_level -= 1;
        return Ok(());
    }
    // Non-compressed
    let tab_set_str = format!("\n{}", "  ".repeat((cx.tab_level - 1).max(0) as usize));
    let tab_rule_str = format!("{tab_set_str}  ");
    if rules.is_empty() {
        out.push(&format!(" {{{tab_set_str}}}"));
    } else {
        out.push(&format!(" {{{tab_rule_str}"));
        gen_css(t, cx, rules[0], out)?;
        for &rule in &rules[1..] {
            out.push(&tab_rule_str);
            gen_css(t, cx, rule, out)?;
        }
        out.push(&format!("{tab_set_str}}}"));
    }
    cx.tab_level -= 1;
    Ok(())
}

fn ruleset_gen_css(t: &mut Tree, cx: &mut Context, id: Id, out: &mut dyn CssOutput) -> R<()> {
    let r = t.ruleset(id);
    let is_root = r.root == Some(true);
    let first_root = r.first_root;
    let debug_info = r.debug_info.clone();
    let paths = r.paths.clone();
    let Some(rules) = r.rules.clone() else {
        return js_type_error("Null check operator used on a null value");
    };
    if !is_root {
        cx.tab_level += 1;
    }
    let compress = cx.compress;
    let tab_rule_str = if compress {
        String::new()
    } else {
        "  ".repeat(cx.tab_level.max(0) as usize)
    };
    let tab_set_str = if compress || cx.tab_level == 0 {
        String::new()
    } else {
        "  ".repeat((cx.tab_level - 1).max(0) as usize)
    };
    // The @charset and the imports go before the other rules.
    let mut rule_nodes = rules.clone();
    if rules
        .iter()
        .any(|&r| matches!(t.n(r).kind, Kind::Import(_) | Kind::AtRule(_)))
    {
        rule_nodes = Vec::new();
        let mut charset_node_index = 0;
        let mut import_node_index = 0;
        for (i, &rule) in rules.iter().enumerate() {
            match &t.n(rule).kind {
                Kind::Comment { .. } => {
                    if import_node_index == i {
                        import_node_index += 1;
                    }
                    rule_nodes.push(rule);
                }
                Kind::AtRule(a) if a.nestable.is_none() && a.name == "@charset" => {
                    rule_nodes.insert(charset_node_index, rule);
                    charset_node_index += 1;
                    import_node_index += 1;
                }
                Kind::Import(_) => {
                    rule_nodes.insert(import_node_index, rule);
                    import_node_index += 1;
                }
                _ => rule_nodes.push(rule),
            }
        }
    }
    // If this is the root node, we don't render a selector, or {}.
    if !is_root {
        let debug = debug_info_text(cx, debug_info.as_ref(), &tab_set_str);
        if !debug.is_empty() {
            out.push(&debug);
            out.push(&tab_set_str);
        }
        let Some(paths) = paths else {
            return js_undefined("length");
        };
        let separator = if compress {
            ",".to_string()
        } else {
            format!(",\n{tab_set_str}")
        };
        for (i, path) in paths.iter().enumerate() {
            if path.is_empty() {
                continue;
            }
            if i > 0 {
                out.push(&separator);
            }
            cx.first_selector = true;
            gen_css(t, cx, path[0], out)?;
            cx.first_selector = false;
            for &selector in &path[1..] {
                gen_css(t, cx, selector, out)?;
            }
        }
        out.push(&format!(
            "{}{tab_rule_str}",
            if compress { "{" } else { " {\n" }
        ));
    }
    // Compile rules and rulesets
    let count = rule_nodes.len();
    for (i, &rule) in rule_nodes.iter().enumerate() {
        if i + 1 == count {
            cx.last_rule = true;
        }
        let current_last_rule = cx.last_rule;
        if t.is_ruleset_like(rule) {
            cx.last_rule = false;
        }
        gen_css(t, cx, rule, out)?;
        cx.last_rule = current_last_rule;
        if !cx.last_rule && t.is_visible(rule) {
            if compress {
                out.push("");
            } else {
                out.push(&format!("\n{tab_rule_str}"));
            }
        } else {
            cx.last_rule = false;
        }
    }
    if !is_root {
        if compress {
            out.push("}");
        } else {
            out.push(&format!("\n{tab_set_str}}}"));
        }
        cx.tab_level -= 1;
    }
    if !out.is_empty() && !compress && first_root {
        out.push("\n");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_round_to_the_precision() {
        assert_eq!(fround(Some(8), 1.000000005), 1.00000001);
        assert_eq!(fround(Some(8), 0.1 + 0.2), 0.3);
        assert_eq!(fround(None, 0.1 + 0.2), 0.1 + 0.2);
        assert_eq!(to_hex(&[255.0, 0.0, 16.0]), "#ff0010");
        assert!(has_protocol("http://a"));
        assert!(!has_protocol("/a"));
    }
}
