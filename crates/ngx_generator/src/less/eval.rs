//! The evaluation of the nodes: `eval` of the files of `tree/` (the rulesets
//! and mixins are in `ruleset`), `Node.compare`, `mergeRules`, and the
//! operations of colors and dimensions.

use super::context::{
    Context, CssOutput, StringOutput, math, normalize_path, normalize_path_error,
};
use super::data::unit_group;
use super::error::LessError;
use super::functions::{self, FnResult};
use super::gen_css::{gen_css, to_css, to_css_plain};
use super::js::{is_space, utf16_cmp};
use super::parser::interpolation;
use super::ruleset;
use super::tree::{
    AtRuleBlock, DeclName, Id, ImportRoot, Info, Kind, NestFeatures, Nestable, NodeType, Tree,
    Unit, Val,
};
use super::{Fail, R, Session, js_type_error, js_undefined};

/// The depth of evaluation from which a compilation is refused: upstream
/// would run out of stack somewhere (`Maximum call stack size exceeded`),
/// at a depth that depends on the machine, so neither result is certain.
pub(crate) const MAX_DEPTH: usize = 2500;

fn refuse_depth() -> Fail {
    Fail::Refused(format!(
        "the Less evaluation is nested deeper than {MAX_DEPTH} levels (a recursion upstream may run out of stack)"
    ))
}

fn internal(what: &str) -> Fail {
    Fail::Refused(format!(
        "a state the Less compiler does not expect ({what})"
    ))
}

/// `eval` of a node.
pub(crate) fn eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    s.depth += 1;
    if s.depth > MAX_DEPTH {
        s.depth -= 1;
        return Err(refuse_depth());
    }
    let result = eval_node(s, cx, id);
    s.depth -= 1;
    result
}

fn eval_node(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let t = &mut s.t;
    match &t.n(id).kind {
        Kind::Missing => js_type_error("Cannot read properties of null (reading 'eval')"),
        Kind::Anonymous {
            map_lines,
            ruleset_like,
            prevent_reparse,
        } => {
            let (map_lines, ruleset_like, prevent_reparse) =
                (*map_lines, *ruleset_like, *prevent_reparse);
            let node = t.n(id);
            let (value, index, info) = (
                node.value.clone(),
                node.own_index,
                node.own_file_info.clone(),
            );
            let new = t.anonymous_full(value, index, info, map_lines, ruleset_like);
            t.copy_visibility(new, id);
            if let Kind::Anonymous {
                prevent_reparse: p, ..
            } = &mut t.m(new).kind
            {
                *p = prevent_reparse;
            }
            Ok(new)
        }
        Kind::Assignment { key } => {
            let key = key.clone();
            let value = t.value_node(id).ok_or_else(|| internal("assignment"))?;
            let value = eval(s, cx, value)?;
            Ok(s.t.assignment(&key, value))
        }
        Kind::Attribute { key, op, cif } => {
            let (key, op, cif) = (key.clone(), op.clone(), cif.clone());
            let value = t.n(id).value.clone();
            let key = match key {
                Val::Node(k) => Val::Node(eval(s, cx, k)?),
                other => other,
            };
            let value = match value {
                Val::Node(v) => Val::Node(eval(s, cx, v)?),
                other => other,
            };
            Ok(s.t.attribute(key, op, value, cif))
        }
        Kind::Call { .. } => call_eval(s, cx, id),
        Kind::Condition { .. } => {
            let result = condition_is_true(s, cx, id)?;
            Ok(s.t.bool_node(result))
        }
        Kind::AtRule(a) => match a.nestable {
            Some(Nestable::Media) => {
                let (index, info) = (t.n(id).own_index, t.n(id).own_file_info.clone());
                let result = t.nestable_new(
                    Nestable::Media,
                    None,
                    Some(NestFeatures::List(Vec::new())),
                    index,
                    info,
                );
                t.copy_visibility(result, id);
                eval_into(s, cx, id, result)
            }
            Some(Nestable::Container) => {
                if a.evaluated {
                    return Ok(id);
                }
                let (index, info) = (t.n(id).own_index, t.n(id).own_file_info.clone());
                let result = t.nestable_new(
                    Nestable::Container,
                    None,
                    Some(NestFeatures::List(Vec::new())),
                    index,
                    info,
                );
                t.copy_visibility(result, id);
                t.at_rule_mut(result).evaluated = true;
                eval_into(s, cx, id, result)
            }
            None => at_rule_eval(s, cx, id),
        },
        Kind::Declaration(_) => declaration_eval(s, cx, id),
        Kind::DetachedRuleset { ruleset, frames } => {
            let ruleset = *ruleset;
            let frames = frames.clone().unwrap_or_else(|| cx.frames.clone());
            Ok(t.detached_ruleset(ruleset, Some(frames)))
        }
        Kind::Element {
            combinator,
            is_variable,
        } => {
            let (combinator, is_variable) = (*combinator, *is_variable);
            let value = match t.n(id).value.clone() {
                Val::Node(v) => Val::Node(eval(s, cx, v)?),
                other => other,
            };
            let index = Some(s.t.index(id));
            let info = Some(s.t.file_info(id));
            let new = s.t.element(combinator, value, is_variable, index, info);
            s.t.copy_visibility(new, id);
            Ok(new)
        }
        Kind::Expression { .. } => expression_eval(s, cx, id),
        Kind::Extend(e) => {
            let (selector, option) = (e.selector, e.option.clone());
            let selector = ruleset::selector_eval(s, cx, selector)?;
            let index = Some(s.t.index(id));
            let info = Some(s.t.file_info(id));
            let new = s.t.extend_new(selector, option, index, info);
            s.t.copy_visibility(new, id);
            Ok(new)
        }
        Kind::Import(_) => import_eval(s, cx, id),
        Kind::JavaScript { expression, .. } => {
            let message = if cx.javascript_enabled {
                format!(
                    "Inline JavaScript is not supported: this compiler cannot run `{expression}`."
                )
            } else {
                "Inline JavaScript is not enabled. Is it set in your options?".to_string()
            };
            Err(LessError::new(message)
                .at(Some(t.index(id)), t.filename(id))
                .into())
        }
        Kind::MixinCall(_) => ruleset::mixin_call_eval(s, cx, id),
        Kind::NamespaceValue { .. } => namespace_value_eval(s, cx, id),
        Kind::Negative => {
            let value = t.value_node(id).ok_or_else(|| internal("negative"))?;
            if cx.is_math_on(Some("*")) {
                let minus_one = s.t.dimension(-1.0, Unit::default())?;
                let operation = s.t.operation("*", vec![minus_one, value], false);
                return eval(s, cx, operation);
            }
            let value = eval(s, cx, value)?;
            Ok(s.t.negative(value))
        }
        Kind::Operation { .. } => operation_eval(s, cx, id),
        Kind::Paren => {
            let value = t.value_node(id).ok_or_else(|| internal("paren"))?;
            let no_spacing = t.n(id).no_spacing;
            let value = eval(s, cx, value)?;
            let paren = s.t.paren(value);
            if no_spacing == Some(true) {
                s.t.m(paren).no_spacing = Some(true);
            }
            Ok(paren)
        }
        Kind::Property { .. } => property_eval(s, cx, id),
        Kind::QueryInParens(q) => {
            let (op, lvalue, mvalue, op2, rvalue) =
                (q.op.clone(), q.lvalue, q.mvalue, q.op2.clone(), q.rvalue);
            let own_index = t.n(id).own_index.unwrap_or(0);
            let Some(lvalue) = lvalue else {
                return js_undefined("eval");
            };
            let lvalue = eval(s, cx, lvalue)?;
            let Some(mvalue) = mvalue else {
                return js_type_error("Null check operator used on a null value");
            };
            let mvalue = eval(s, cx, mvalue)?;
            let rvalue = match rvalue {
                Some(r) => Some(eval(s, cx, r)?),
                None => None,
            };
            Ok(s.t.query_in_parens(
                &op,
                Some(lvalue),
                Some(mvalue),
                op2,
                rvalue,
                Some(own_index),
            ))
        }
        Kind::Quoted { .. } => quoted_eval(s, cx, id),
        Kind::Ruleset(r) => {
            if r.mixin.is_some() {
                ruleset::mixin_definition_eval(s, cx, id)
            } else {
                ruleset::ruleset_eval(s, cx, id)
            }
        }
        Kind::Selector(_) => ruleset::selector_eval(s, cx, id),
        Kind::Url { .. } => url_eval(s, cx, id),
        Kind::Value => {
            let nodes = t.list_of(id);
            if nodes.len() == 1 {
                return eval(s, cx, nodes[0]);
            }
            let mut out = Vec::with_capacity(nodes.len());
            for node in nodes {
                out.push(eval(s, cx, node)?);
            }
            Ok(s.t.value(out))
        }
        Kind::Variable { .. } => variable_eval(s, cx, id),
        Kind::VariableCall { variable } => {
            let variable = variable.clone();
            variable_call_eval(s, cx, id, &variable)
        }
        // The base `eval`: the node itself.
        _ => Ok(id),
    }
}

fn expression_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::Expression {
        parens,
        parens_in_op,
    } = s.t.n(id).kind
    else {
        unreachable!()
    };
    let nodes = s.t.list_of(id);
    let no_spacing = s.t.n(id).no_spacing;
    let math_on = cx.is_math_on(None);
    let mut double_paren = false;
    if parens {
        cx.in_parenthesis();
    }
    let mut result;
    if nodes.len() > 1 {
        let mut out = Vec::with_capacity(nodes.len());
        for node in nodes {
            out.push(eval(s, cx, node)?);
        }
        result = s.t.expression(out, no_spacing);
    } else if nodes.len() == 1 {
        let first = nodes[0];
        if let Kind::Expression {
            parens: true,
            parens_in_op: false,
        } = s.t.n(first).kind
            && !cx.in_calc
        {
            double_paren = true;
        }
        result = eval(s, cx, first)?;
    } else {
        result = id;
    }
    if parens {
        cx.out_of_parenthesis();
    }
    if parens && parens_in_op && !math_on && !double_paren && !s.t.is_dimension(result) {
        result = s.t.paren(result);
    }
    if s.t.n(result).no_spacing != Some(true) {
        s.t.m(result).no_spacing = no_spacing;
    }
    Ok(result)
}

/// `Condition.isTrue`.
pub(crate) fn condition_is_true(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<bool> {
    let Kind::Condition {
        op,
        lvalue,
        rvalue,
        negate,
    } = s.t.n(id).kind.clone()
    else {
        unreachable!()
    };
    let a = eval(s, cx, lvalue)?;
    let b = eval(s, cx, rvalue)?;
    let result = match op.as_str() {
        "and" => s.t.truthy(a) && s.t.truthy(b),
        "or" => s.t.truthy(a) || s.t.truthy(b),
        _ => match compare(&mut s.t, a, b)? {
            Some(-1) => op == "<" || op == "=<" || op == "<=",
            Some(0) => op == "=" || op == ">=" || op == "=<" || op == "<=",
            Some(1) => op == ">" || op == ">=",
            _ => false,
        },
    };
    Ok(if negate { !result } else { result })
}

fn is_comparable(t: &Tree, id: Id) -> bool {
    matches!(
        t.n(id).kind,
        Kind::Anonymous { .. } | Kind::Color { .. } | Kind::Dimension { .. } | Kind::Quoted { .. }
    )
}

/// `compareTo` of the comparable nodes.
fn compare_to(t: &mut Tree, a: Id, other: Id) -> R<Option<i32>> {
    match &t.n(a).kind {
        Kind::Anonymous { .. } => {
            let x = to_css_plain(t, a)?;
            let y = to_css_plain(t, other)?;
            Ok(if x == y { Some(0) } else { None })
        }
        Kind::Color { rgb, alpha } => {
            let (rgb, alpha) = (*rgb, *alpha);
            Ok(match t.n(other).kind {
                Kind::Color { rgb: o, alpha: oa } if o == rgb && oa == alpha => Some(0),
                _ => None,
            })
        }
        Kind::Dimension { .. } => {
            if !t.is_dimension(other) {
                return Ok(None);
            }
            let (mut a_num, mut b_num) = (t.dimension_number(a), t.dimension_number(other));
            let (ua, ub) = (t.dimension_unit(a).clone(), t.dimension_unit(other).clone());
            if !ua.is_empty() && !ub.is_empty() {
                let (an, au) = unify(a_num, &ua);
                let (bn, bu) = unify(b_num, &ub);
                if !au.equals(&bu.text()) {
                    return Ok(None);
                }
                a_num = an;
                b_num = bn;
            }
            Ok(if a_num < b_num {
                Some(-1)
            } else if a_num == b_num {
                Some(0)
            } else if a_num > b_num {
                Some(1)
            } else {
                None
            })
        }
        Kind::Quoted { escaped, .. } => {
            let escaped = *escaped;
            if let Kind::Quoted {
                escaped: other_escaped,
                ..
            } = t.n(other).kind
                && !escaped
                && !other_escaped
            {
                return Ok(Some(utf16_cmp(t.text_of(a), t.text_of(other)) as i32));
            }
            let x = to_css_plain(t, a)?;
            let y = to_css_plain(t, other)?;
            Ok(if x == y { Some(0) } else { None })
        }
        _ => Ok(None),
    }
}

/// `Node.compare`: -1, 0, 1, or `None` for different values without order.
pub(crate) fn compare(t: &mut Tree, a: Id, b: Id) -> R<Option<i32>> {
    let bt = t.node_type(b);
    if is_comparable(t, a) && !(bt == NodeType::Quoted || bt == NodeType::Anonymous) {
        return compare_to(t, a, b);
    } else if is_comparable(t, b) {
        return Ok(compare_to(t, b, a)?.map(|r| -r));
    } else if t.node_type(a) != bt {
        return Ok(None);
    }
    let (av, bv) = (t.n(a).value.clone(), t.n(b).value.clone());
    let Val::List(al) = av else {
        return Ok(if av == bv { Some(0) } else { None });
    };
    let Val::List(bl) = bv else {
        return Ok(None);
    };
    if al.len() != bl.len() {
        return Ok(None);
    }
    for (x, y) in al.iter().zip(bl.iter()) {
        if compare(t, *x, *y)? != Some(0) {
            return Ok(None);
        }
    }
    Ok(Some(0))
}

// Dimensions.

/// `Dimension.convertTo` of a number and its unit: the groups in order.
pub(crate) fn convert_to(value: f64, unit: &Unit, conversions: &[(&str, &str)]) -> (f64, Unit) {
    let mut value = value;
    let mut unit = unit.dart_clone();
    for (group_name, target_unit) in conversions {
        let Some(group) = unit_group(group_name) else {
            continue;
        };
        let target = group
            .iter()
            .find(|(u, _)| u == target_unit)
            .map_or(f64::NAN, |(_, f)| *f);
        let mut convert = |atomic: &mut String, denominator: bool| {
            if let Some((_, factor)) = group.iter().find(|(u, _)| *u == atomic.as_str()) {
                if denominator {
                    value /= factor / target;
                } else {
                    value *= factor / target;
                }
                *atomic = target_unit.to_string();
            }
        };
        for atomic in unit.numerator.iter_mut() {
            convert(atomic, false);
        }
        for atomic in unit.denominator.iter_mut() {
            convert(atomic, true);
        }
    }
    unit.cancel();
    (value, unit)
}

pub(crate) fn unify(value: f64, unit: &Unit) -> (f64, Unit) {
    convert_to(
        value,
        unit,
        &[("length", "px"), ("duration", "s"), ("angle", "rad")],
    )
}

/// `Unit.usedUnits`: for each group (in order), the first unit of it.
pub(crate) fn used_units(unit: &Unit) -> Vec<(&'static str, String)> {
    let mut result = Vec::new();
    for group_name in ["length", "duration", "angle"] {
        let group = unit_group(group_name).unwrap_or(&[]);
        for atomic in unit.numerator.iter().chain(unit.denominator.iter()) {
            if group.iter().any(|(u, _)| u == atomic) {
                result.push((group_name, atomic.clone()));
                break;
            }
        }
    }
    result
}

/// `Dimension.convertToUnit`.
pub(crate) fn convert_to_unit(value: f64, unit: &Unit, target: &str) -> (f64, Unit) {
    let mut conversions: Vec<(&str, &str)> = Vec::new();
    for group_name in ["length", "duration", "angle"] {
        if unit_group(group_name)
            .unwrap_or(&[])
            .iter()
            .any(|(u, _)| *u == target)
        {
            conversions = vec![(group_name, target)];
        }
    }
    convert_to(value, unit, &conversions)
}

pub(crate) fn operate_numbers(op: &str, a: f64, b: f64) -> f64 {
    match op {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "/" => a / b,
        _ => f64::NAN,
    }
}

/// `Dimension.operate`.
pub(crate) fn dimension_operate(t: &mut Tree, cx: &Context, op: &str, a: Id, b: Id) -> R<Id> {
    let (a_num, b_num) = (t.dimension_number(a), t.dimension_number(b));
    let (a_unit, b_unit) = (t.dimension_unit(a).clone(), t.dimension_unit(b).clone());
    let mut value = operate_numbers(op, a_num, b_num);
    let mut unit = a_unit.dart_clone();
    if op == "+" || op == "-" {
        if unit.numerator.is_empty() && unit.denominator.is_empty() {
            unit = b_unit.dart_clone();
            if a_unit.backup_unit.is_some() {
                unit.backup_unit = a_unit.backup_unit.clone();
            }
        } else if b_unit.numerator.is_empty() && unit.denominator.is_empty() {
            // do nothing
        } else {
            let conversions = used_units(&a_unit);
            let conversions: Vec<(&str, &str)> =
                conversions.iter().map(|(g, u)| (*g, u.as_str())).collect();
            let (other_num, other_unit) = convert_to(b_num, &b_unit, &conversions);
            if cx.strict_units && other_unit.text() != unit.text() {
                return Err(LessError::new(format!(
                    "Incompatible units. Change the units or use the unit function. Bad units: '{}' and '{}'.",
                    unit.text(),
                    other_unit.text()
                ))
                .into());
            }
            value = operate_numbers(op, a_num, other_num);
        }
    } else if op == "*" {
        unit.numerator.extend(b_unit.numerator.iter().cloned());
        unit.numerator.sort();
        unit.denominator.extend(b_unit.denominator.iter().cloned());
        unit.denominator.sort();
        unit.cancel();
    } else if op == "/" {
        unit.numerator.extend(b_unit.denominator.iter().cloned());
        unit.numerator.sort();
        unit.denominator.extend(b_unit.numerator.iter().cloned());
        unit.denominator.sort();
        unit.cancel();
    }
    t.dimension(value, unit)
}

/// `Color.operate`.
pub(crate) fn color_operate(t: &mut Tree, op: &str, a: Id, b: Id) -> Id {
    let (ar, aa) = t.color_parts(a);
    let (br, ba) = t.color_parts(b);
    let rgb = [
        operate_numbers(op, ar[0], br[0]),
        operate_numbers(op, ar[1], br[1]),
        operate_numbers(op, ar[2], br[2]),
    ];
    t.color(rgb, Some(aa * (1.0 - ba) + ba), None)
}

/// `Dimension.toColor`.
fn dimension_to_color(t: &mut Tree, id: Id) -> Id {
    let n = t.dimension_number(id);
    t.color([n, n, n], None, None)
}

fn operation_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::Operation {
        op,
        operands,
        is_spaced,
    } = s.t.n(id).kind.clone()
    else {
        unreachable!()
    };
    let mut a = eval(s, cx, operands[0])?;
    let mut b = eval(s, cx, operands[1])?;
    if !cx.is_math_on(Some(&op)) {
        return Ok(s.t.operation(&op, vec![a, b], is_spaced));
    }
    let op_ = if op == "./" { "/" } else { op.as_str() };
    let t = &mut s.t;
    if t.is_dimension(a) && t.is_color(b) {
        a = dimension_to_color(t, a);
    }
    if t.is_dimension(b) && t.is_color(a) {
        b = dimension_to_color(t, b);
    }
    if t.is_dimension(a) && t.is_dimension(b) {
        return dimension_operate(t, cx, op_, a, b);
    }
    if t.is_color(a) && t.is_color(b) {
        return Ok(color_operate(t, op_, a, b));
    }
    if let Kind::Operation { op: inner, .. } = &t.n(a).kind
        && inner == "/"
        && cx.math == Some(math::PARENS_DIVISION)
    {
        return Ok(t.operation(&op, vec![a, b], is_spaced));
    }
    Err(LessError::typed("Operation", "Operation on an invalid type").into())
}

// Calls.

fn call_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::Call { name, args, calc } = s.t.n(id).kind.clone() else {
        unreachable!()
    };
    let current_math_context = cx.math_on;
    cx.math_on = !calc;
    let entered_calc = calc || cx.in_calc;
    if entered_calc {
        cx.enter_calc();
    }
    let exit_calc = |cx: &mut Context| {
        if calc || cx.in_calc {
            cx.exit_calc();
        }
        cx.math_on = current_math_context;
    };
    let index = s.t.index(id);
    let info = s.t.file_info(id);
    // `FunctionCaller(name, context, index, fileInfo)`.
    if cx.frames.is_empty() {
        return js_undefined("functionRegistry");
    }
    if !s.t.has_registry(cx.frames[0]) {
        return js_undefined("get");
    }
    let lower = name.to_lowercase();
    let mut result = FnResult::None;
    if let Some(function) = functions::find(s, &lower) {
        match functions::call(s, cx, function, &lower, args.as_deref(), index, &info) {
            Ok(r) => {
                result = r;
                exit_calc(cx);
            }
            Err(Fail::Less(e)) => {
                if e.has_location {
                    return Err(Fail::Less(e));
                }
                let message = if e.message.is_empty() {
                    format!("Error evaluating function `{name}`")
                } else {
                    format!("Error evaluating function `{name}`: {}", e.message)
                };
                let mut out = LessError::typed(e.type_.as_deref().unwrap_or("Runtime"), message)
                    .at(Some(index), info.filename.clone());
                out.has_location = true;
                return Err(out.into());
            }
            Err(other) => return Err(other),
        }
    }
    if !matches!(result, FnResult::None) {
        // Results that that are not nodes are cast as Anonymous nodes;
        // falsy values or booleans are returned as empty nodes
        let node = match result {
            FnResult::Node(node) if !matches!(s.t.n(node).kind, Kind::Bool(_)) => node,
            FnResult::Node(_) | FnResult::Bool(_) => s.t.anonymous(Val::Null, None, None),
            FnResult::Str(text) if text.is_empty() => s.t.anonymous(Val::Null, None, None),
            FnResult::Str(text) => s.t.anonymous(Val::Str(text), None, None),
            FnResult::Num(n) => {
                let value = if n == 0.0 {
                    Val::Null
                } else {
                    Val::Str(super::js::js_number(n))
                };
                s.t.anonymous(value, None, None)
            }
            FnResult::None => unreachable!(),
        };
        let (own_index, own_info) = (s.t.n(id).own_index, s.t.n(id).own_file_info.clone());
        let n = s.t.m(node);
        n.own_index = own_index;
        n.own_file_info = own_info;
        return Ok(node);
    }
    let Some(args) = args else {
        return js_undefined("map");
    };
    let mut evald = Vec::with_capacity(args.len());
    for arg in args {
        evald.push(eval(s, cx, arg)?);
    }
    exit_calc(cx);
    Ok(s.t.call(&name, Some(evald), Some(index), Some(info)))
}

// Declarations, variables and properties.

fn declaration_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let d = s.t.decl(id).clone();
    let mut variable = d.variable;
    let name = match &d.name {
        DeclName::Str(n) => n.clone(),
        DeclName::Nodes(nodes) => {
            variable = false; // never treat expanded interpolation as new variable name
            // expand 'primitive' name directly to get things faster
            if nodes.len() == 1 && s.t.is_keyword(nodes[0]) {
                s.t.text_of(nodes[0]).to_string()
            } else {
                let mut out = StringOutput::new();
                for &particle in nodes {
                    let value = eval(s, cx, particle)?;
                    gen_css(&mut s.t, cx, value, &mut out)?;
                }
                out.out
            }
        }
    };
    let prev_math = cx.math;
    let math_bypass = name == "font" && cx.math == Some(math::ALWAYS);
    if math_bypass {
        cx.math = Some(math::PARENS_DIVISION);
    }
    let result = (|| -> R<Id> {
        cx.important_scope.borrow_mut().push(None);
        let value = s.t.value_node(id).ok_or_else(|| internal("declaration"))?;
        let evald_value = eval(s, cx, value)?;
        let kind = s.t.node_type(evald_value);
        if !d.variable && (kind == NodeType::DetachedRuleset || s.t.is_node_array(evald_value)) {
            return Err(
                LessError::new("Rulesets cannot be evaluated on a property.")
                    .at(Some(s.t.index(id)), s.t.filename(id))
                    .into(),
            );
        }
        let mut important = d.important.clone();
        let important_result = cx.important_scope.borrow_mut().pop().flatten();
        if important.is_empty() {
            important = important_result.unwrap_or_default();
        }
        let index = Some(s.t.index(id));
        let info = Some(s.t.file_info(id));
        Ok(s.t.declaration(
            DeclName::Str(name.clone()),
            evald_value,
            Some(&important),
            d.merge.clone(),
            index,
            info,
            d.inline,
            Some(variable),
        ))
    })();
    if math_bypass {
        cx.math = prev_math;
    }
    match result {
        Err(Fail::Less(mut e)) => {
            if e.index.is_none() {
                e.index = Some(s.t.index(id));
                e.filename = s.t.filename(id);
            }
            Err(Fail::Less(e))
        }
        other => other,
    }
}

fn set_important(cx: &Context, important: &str) -> R<()> {
    let mut scope = cx.important_scope.borrow_mut();
    match scope.last_mut() {
        Some(last) => {
            *last = Some(important.to_string());
            Ok(())
        }
        None => js_type_error("Cannot set properties of undefined (setting 'important')"),
    }
}

fn variable_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::Variable { name, evaluating } = s.t.n(id).kind.clone() else {
        unreachable!()
    };
    let mut name = name;
    if let Some(rest) = name.strip_prefix("@@") {
        let _ = rest;
        let index = Some(s.t.index(id));
        let info = Some(s.t.file_info(id));
        let inner = s.t.variable(&name[1..], index, info);
        let value = eval(s, cx, inner)?;
        name = format!("@{}", s.t.n(value).value.js_string());
    }
    if evaluating {
        return Err(
            LessError::typed("Name", format!("Recursive variable definition for {name}"))
                .at(Some(s.t.index(id)), s.t.filename(id))
                .into(),
        );
    }
    set_evaluating(&mut s.t, id, true);
    // Index by index: the evaluation inside puts frames and takes them out.
    let mut next = 0;
    while next < cx.frames.len() {
        let frame = cx.frames[next];
        next += 1;
        let Some(v) = ruleset::find_variable(s, frame, &name)? else {
            continue;
        };
        let important = s.t.decl(v).important.clone();
        if !important.is_empty() {
            set_important(cx, &important)?;
        }
        let value_node = s.t.value_node(v).ok_or_else(|| internal("variable"))?;
        // If in calc, wrap vars in a function call to cascade evaluate args first
        let value = if cx.in_calc {
            let call = s.t.call("_SELF", Some(vec![value_node]), Some(0), None);
            eval(s, cx, call)?
        } else {
            eval(s, cx, value_node)?
        };
        if s.t.truthy(value) {
            set_evaluating(&mut s.t, id, false);
            return Ok(value);
        }
    }
    Err(
        LessError::typed("Name", format!("variable {name} is undefined"))
            .at(Some(s.t.index(id)), s.t.filename(id))
            .into(),
    )
}

fn set_evaluating(t: &mut Tree, id: Id, value: bool) {
    match &mut t.m(id).kind {
        Kind::Variable { evaluating, .. } | Kind::Property { evaluating, .. } => {
            *evaluating = value
        }
        _ => {}
    }
}

fn property_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::Property { name, evaluating } = s.t.n(id).kind.clone() else {
        unreachable!()
    };
    if evaluating {
        return Err(
            LessError::typed("Name", format!("Recursive property reference for {name}"))
                .at(Some(s.t.index(id)), s.t.filename(id))
                .into(),
        );
    }
    set_evaluating(&mut s.t, id, true);
    // Index by index: the evaluation inside puts frames and takes them out.
    let mut next = 0;
    while next < cx.frames.len() {
        let frame = cx.frames[next];
        next += 1;
        let Some(found) = ruleset::find_property(s, frame, &name)? else {
            continue;
        };
        let mut declarations = Vec::new();
        for v in found {
            let d = s.t.decl(v).clone();
            let value = s.t.value_node(v).ok_or_else(|| internal("property"))?;
            let index = Some(s.t.index(v));
            let info = Some(s.t.file_info(v));
            declarations.push(s.t.declaration(
                d.name.clone(),
                value,
                Some(&d.important),
                d.merge.clone(),
                index,
                info,
                d.inline,
                Some(d.variable),
            ));
        }
        merge_rules(&mut s.t, &mut declarations);
        let Some(&last) = declarations.last() else {
            return js_type_error("Bad state: No element");
        };
        let important = s.t.decl(last).important.clone();
        if !important.is_empty() {
            set_important(cx, &important)?;
        }
        let value_node = s.t.value_node(last).ok_or_else(|| internal("property"))?;
        let value = eval(s, cx, value_node)?;
        if s.t.truthy(value) {
            set_evaluating(&mut s.t, id, false);
            return Ok(value);
        }
    }
    Err(
        LessError::typed("Name", format!("Property '{name}' is undefined"))
            .at(Some(s.t.index(id)), s.t.filename(id))
            .into(),
    )
}

/// `mergeRules`: joins the declarations with `+:` and `+_:` into the first
/// of each property.
pub(crate) fn merge_rules(t: &mut Tree, rules: &mut Vec<Id>) {
    if !rules
        .iter()
        .any(|&r| matches!(&t.n(r).kind, Kind::Declaration(d) if d.is_merged()))
    {
        return;
    }
    let mut groups: Vec<(String, Vec<Id>)> = Vec::new();
    let mut i = 0;
    while i < rules.len() {
        let rule = rules[i];
        let Kind::Declaration(d) = &t.n(rule).kind else {
            i += 1;
            continue;
        };
        if !d.is_merged() {
            i += 1;
            continue;
        }
        let key = match &d.name {
            DeclName::Str(s) => s.clone(),
            DeclName::Nodes(n) => vec!["[object Object]"; n.len()].join(","),
        };
        match groups.iter_mut().find(|(k, _)| *k == key) {
            None => {
                groups.push((key, vec![rule]));
                i += 1;
            }
            Some((_, group)) => {
                group.push(rule);
                rules.remove(i);
            }
        }
    }
    for (_, group) in groups {
        let result = group[0];
        let mut space: Vec<Id> = Vec::new();
        let mut comma: Vec<Vec<Id>> = Vec::new();
        for &rule in &group {
            let d = t.decl(rule);
            if d.merge.as_deref() == Some("+") && !space.is_empty() {
                comma.push(std::mem::take(&mut space));
            }
            let important = d.important.clone();
            space.push(t.value_node(rule).unwrap_or(rule));
            if t.decl(result).important.is_empty() {
                t.decl_mut(result).important = important;
            }
        }
        comma.push(space);
        let expressions: Vec<Id> = comma
            .into_iter()
            .map(|nodes| t.expression(nodes, None))
            .collect();
        let value = t.value(expressions);
        t.m(result).value = Val::Node(value);
    }
}

// Strings and URLs.

fn quoted_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::Quoted {
        quote,
        escaped,
        loose,
    } = s.t.n(id).kind.clone()
    else {
        unreachable!()
    };
    let index = s.t.index(id);
    let info = s.t.file_info(id);
    let mut text = s.t.text_of(id).to_string();
    if text.contains('@') {
        text = replace_interpolations(s, cx, &text, false, loose, index, &info)?;
    }
    if text.contains('$') {
        text = replace_interpolations(s, cx, &text, true, loose, index, &info)?;
    }
    Ok(s.t.quoted(&quote, &text, escaped, Some(index), Some(info)))
}

#[allow(clippy::too_many_arguments)]
fn replace_interpolations(
    s: &mut Session<'_>,
    cx: &mut Context,
    text: &str,
    properties: bool,
    loose: bool,
    index: usize,
    info: &Info,
) -> R<String> {
    let mut text = text.to_string();
    loop {
        let found = interpolation::find_all(&text, properties, loose);
        if found.is_empty() {
            return Ok(text);
        }
        let mut out = String::new();
        let mut last = 0;
        for f in &found {
            out.push_str(&text[last..f.start]);
            let raw = &text[f.name.0..f.name.1];
            let node = if properties {
                interpolation::resolve_property(&mut s.t, raw, Some(index), Some(info.clone()))
            } else {
                interpolation::resolve_variable(&mut s.t, raw, Some(index), Some(info.clone()))
            };
            let v = eval(s, cx, node)?;
            if s.t.is_quoted(v) {
                out.push_str(s.t.text_of(v));
            } else {
                out.push_str(&to_css(&mut s.t, cx, v)?);
            }
            last = f.end;
        }
        out.push_str(&text[last..]);
        if out == text {
            return Ok(text);
        }
        text = out;
    }
}

/// `^\s*data:`.
fn is_data(path: &str) -> bool {
    path.trim_start_matches(|c: char| is_space(c as u32))
        .starts_with("data:")
}

fn url_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::Url { is_evald } = s.t.n(id).kind else {
        unreachable!()
    };
    let value = s.t.value_node(id).ok_or_else(|| internal("url"))?;
    let result = eval(s, cx, value)?;
    let info = s.t.file_info(id);
    let index = s.t.index(id);
    if !is_evald {
        // Add the rootpath if the URL requires a rewrite
        let text = s.t.n(result).value.clone();
        let mut path = match (&info.rootpath, &text) {
            (Some(rootpath), Val::Str(text)) if cx.path_requires_rewrite(text) => {
                let mut rootpath = rootpath.clone();
                let unquoted = match &s.t.n(result).kind {
                    Kind::Quoted { quote, .. } => quote.is_empty(),
                    _ => true,
                };
                if unquoted {
                    let mut escaped = String::new();
                    for c in rootpath.chars() {
                        if matches!(c, '(' | ')' | '\'' | '"') || is_space(c as u32) {
                            escaped.push('\\');
                        }
                        escaped.push(c);
                    }
                    rootpath = escaped;
                }
                cx.rewrite_path(text, Some(&rootpath))
            }
            (_, Val::Str(text)) => normalize_path(text),
            (_, other) => return Err(normalize_path_error(other.is_null()).into()),
        };
        // Add url args if enabled
        if !cx.url_args.is_empty() && !is_data(&path) {
            let url_args = format!(
                "{}{}",
                if path.contains('?') { "&" } else { "?" },
                cx.url_args
            );
            path = if path.contains('#') {
                path.replacen('#', &format!("{url_args}#"), 1)
            } else {
                path + &url_args
            };
        }
        s.t.m(result).value = Val::Str(path);
    }
    Ok(s.t.url(result, Some(index), Some(info), true))
}

// Variable calls and lookups.

fn variable_call_eval(s: &mut Session<'_>, cx: &mut Context, id: Id, variable: &str) -> R<Id> {
    let index = Some(s.t.index(id));
    let info = Some(s.t.file_info(id));
    let var = s.t.variable(variable, index, info);
    let mut detached = eval(s, cx, var)?;
    let is_full = matches!(
        s.t.n(detached).kind,
        Kind::DetachedRuleset {
            ruleset: Some(_),
            ..
        }
    );
    if !is_full {
        let rules = if s.t.node_rules(detached).is_some() {
            detached
        } else if let Kind::NodeArray(nodes) = &s.t.n(detached).kind {
            let nodes = nodes.clone();
            s.t.ruleset_new(None, Some(nodes), false)
        } else if let Val::List(nodes) = &s.t.n(detached).value {
            let nodes = nodes.clone();
            s.t.ruleset_new(None, Some(nodes), false)
        } else {
            return Err(LessError::wrap(
                &LessError::new(format!("Could not evaluate variable call {variable}")),
                None,
                None,
            )
            .into());
        };
        detached = s.t.detached_ruleset(Some(rules), None);
    }
    detached_call_eval(s, cx, detached)
}

/// `DetachedRuleset.callEval`.
pub(crate) fn detached_call_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::DetachedRuleset { ruleset, frames } = s.t.n(id).kind.clone() else {
        unreachable!()
    };
    let Some(ruleset) = ruleset else {
        return js_type_error("Null check operator used on a null value");
    };
    match frames {
        None => eval(s, cx, ruleset),
        Some(frames) => {
            let mut all = frames;
            all.extend(cx.frames.iter().copied());
            let mut inner = Context::eval_from(cx, all);
            eval(s, &mut inner, ruleset)
        }
    }
}

fn namespace_value_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::NamespaceValue { lookups } = s.t.n(id).kind.clone() else {
        unreachable!()
    };
    let value =
        s.t.value_node(id)
            .ok_or_else(|| internal("namespace value"))?;
    let mut rules = eval(s, cx, value)?;
    for mut name in lookups {
        // Eval'd DRs return rulesets. Eval'd mixins return rules, so let's
        // make a ruleset if we need it.
        if let Kind::NodeArray(nodes) = &s.t.n(rules).kind {
            let nodes = nodes.clone();
            let selector = s.t.selector_new(None, None, None, None, None);
            rules = s.t.ruleset_new(Some(vec![selector]), Some(nodes), false);
        }
        let mut found: Option<Id>;
        if name.is_empty() {
            if !s.t.is_ruleset(rules) {
                return js_type_error("rs.lastDeclaration is not a function");
            }
            found = ruleset::last_declaration(s, rules)?;
        } else if name.starts_with('@') {
            if name.starts_with("@@") {
                let inner = s.t.variable(&name[1..], None, None);
                let value = eval(s, cx, inner)?;
                name = format!("@{}", s.t.n(value).value.js_string());
            }
            found = if s.t.is_ruleset(rules) {
                ruleset::find_variable(s, rules, &name)?
            } else {
                Some(rules)
            };
            if found.is_none() {
                return Err(
                    LessError::typed("Name", format!("variable {name} not found"))
                        .at(Some(s.t.index(id)), s.t.filename(id))
                        .into(),
                );
            }
        } else {
            if name.starts_with("$@") {
                let inner = s.t.variable(&name[1..], None, None);
                let value = eval(s, cx, inner)?;
                name = format!("${}", s.t.n(value).value.js_string());
            } else if !name.starts_with('$') {
                name = format!("${name}");
            }
            found = None;
            if s.t.is_ruleset(rules) {
                let Some(properties) = ruleset::find_property(s, rules, &name)? else {
                    return Err(LessError::typed(
                        "Name",
                        format!("property \"{}\" not found", &name[1..]),
                    )
                    .at(Some(s.t.index(id)), s.t.filename(id))
                    .into());
                };
                found = properties.last().copied();
            }
        }
        let Some(mut f) = found else {
            return js_undefined("value");
        };
        if !s.t.n(f).value.is_null() {
            let evald = eval(s, cx, f)?;
            f = match s.t.n(evald).value.clone() {
                Val::Node(node) => node,
                Val::List(nodes) => s.t.node_array(nodes),
                other => s.t.anonymous(other, None, None),
            };
        }
        rules = match s.t.n(f).kind {
            Kind::DetachedRuleset { ruleset, .. } => {
                let Some(ruleset) = ruleset else {
                    return js_type_error("Null check operator used on a null value");
                };
                eval(s, cx, ruleset)?
            }
            _ => f,
        };
    }
    Ok(rules)
}

// Imports.

fn import_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let result = import_do_eval(s, cx, id)?;
    if s.t.import(id).options.reference || s.t.blocks_visibility(id) {
        if let Kind::NodeArray(nodes) = &s.t.n(result).kind {
            for node in nodes.clone() {
                s.t.add_visibility_block(node);
            }
        } else {
            s.t.add_visibility_block(result);
        }
    }
    Ok(result)
}

/// `Import._isLayer`.
fn is_layer(t: &Tree, features: &[Id]) -> bool {
    features.len() >= 2
        && t.is_keyword(features[0])
        && t.text_of(features[0]) == "layer"
        && t.is_paren(features[1])
}

/// `Import._parts`: the list in the first feature, when it has two items.
fn parts(t: &Tree, features: &[Id]) -> Option<(Id, Vec<Id>)> {
    let first = *features.first()?;
    match &t.n(first).value {
        Val::List(l) if l.len() >= 2 => Some((first, l.clone())),
        _ => None,
    }
}

/// `Import._joinLayer`: the first two items of the list of `holder` joined.
fn join_layer(t: &mut Tree, holder: Id, parts: &[Id]) {
    let layer = t.expression(parts[..2].to_vec(), Some(true));
    let mut list = parts.to_vec();
    list[0] = layer;
    list.remove(1);
    t.m(holder).value = Val::List(list);
}

/// `Import.evalPath`.
fn import_eval_path(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let path = s.t.import(id).path.ok_or_else(|| internal("import path"))?;
    let path = eval(s, cx, path)?;
    if !matches!(s.t.n(path).kind, Kind::Url { .. }) {
        // Add the rootpath if the URL requires a rewrite
        let text = s.t.n(path).value.clone();
        let own_info = s.t.n(id).own_file_info.clone();
        let new = match (&own_info, &text) {
            (Some(info), Val::Str(text)) if !text.is_empty() && cx.path_requires_rewrite(text) => {
                cx.rewrite_path(text, info.rootpath.as_deref())
            }
            (_, Val::Str(text)) => normalize_path(text),
            (_, other) => return Err(normalize_path_error(other.is_null()).into()),
        };
        s.t.m(path).value = Val::Str(new);
    }
    Ok(path)
}

/// `Import.evalForImport`.
pub(crate) fn import_eval_for_import(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let path =
        s.t.import_path_node(id)
            .ok_or_else(|| internal("import path"))?;
    let path = eval(s, cx, path)?;
    let import = s.t.import(id);
    let (features, options) = (import.features, import.options.clone());
    let index = Some(s.t.n(id).own_index.unwrap_or(0));
    let info = s.t.n(id).own_file_info.clone();
    let new = s.t.import_new(Some(path), features, options, index, info);
    s.t.copy_visibility(new, id);
    Ok(new)
}

fn import_do_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let own_features = s.t.import(id).features;
    let features = match own_features {
        Some(f) => Some(eval(s, cx, f)?),
        None => None,
    };
    if let Some(full_path) = s.t.import_mut(id).skip_when.take() {
        let skip = !s.imports.once_file_detection.insert(full_path);
        s.t.import_mut(id).skip = skip;
    }
    if s.t.import(id).skip {
        return Ok(s.t.node_array(Vec::new()));
    }
    let own = own_features.map(|f| s.t.n(f).value.clone());
    let own_list = match &own {
        Some(Val::List(l)) if !l.is_empty() => Some(l.clone()),
        _ => None,
    };
    if let Some(list) = &own_list
        && s.t.is_expression(list[0])
        && let Some((_, p)) = parts(&s.t, list)
        && is_layer(&s.t, &p)
    {
        s.t.import_mut(id).css = Some(false);
    }
    let import = s.t.import(id).clone();
    let media_features = || match &own {
        Some(Val::List(l)) => NestFeatures::List(l.clone()),
        Some(Val::Node(n)) => NestFeatures::Node(*n),
        _ => NestFeatures::List(Vec::new()),
    };
    if import.options.inline {
        let reference = import
            .path
            .and_then(|p| s.t.n(p).own_file_info.clone())
            .is_some_and(|i| i.reference);
        let info = std::rc::Rc::new(super::tree::FileInfo {
            filename: import.imported_filename.clone(),
            reference,
            ..super::tree::FileInfo::default()
        });
        let root = match &import.root {
            ImportRoot::Text(text) => Val::Str(text.clone()),
            ImportRoot::Node(n) => Val::Node(*n),
            ImportRoot::None => Val::Null,
        };
        let contents = s.t.anonymous_full(root, Some(0), Some(info), true, true);
        return Ok(if own_features.is_some() {
            s.t.nestable_new(
                Nestable::Media,
                Some(vec![contents]),
                Some(media_features()),
                None,
                None,
            )
        } else {
            s.t.node_array(vec![contents])
        });
    }
    if import.css == Some(true) || import.layer_css == Some(true) {
        let path = import_eval_path(s, cx, id)?;
        let index = Some(s.t.n(id).own_index.unwrap_or(0));
        let new =
            s.t.import_new(Some(path), features, import.options.clone(), index, None);
        if import.layer_css == Some(true) {
            s.t.import_mut(new).css = import.layer_css;
            let own_info = s.t.n(id).own_file_info.clone();
            if let Some(p) = s.t.import(new).path {
                s.t.m(p).own_file_info = own_info;
            }
        }
        if s.t.import(new).css != Some(true)
            && let Some(error) = &import.error
        {
            return Err(Fail::Less(error.clone()));
        }
        return Ok(new);
    }
    if let ImportRoot::Node(root) = import.root
        && s.t.is_ruleset(root)
    {
        if let Some(list) = &own_list
            && list.len() == 1
            && s.t.is_expression(list[0])
            && let Some((holder, p)) = parts(&s.t, list)
            && is_layer(&s.t, &p)
        {
            s.t.import_mut(id).layer_css = Some(true);
            join_layer(&mut s.t, holder, &p);
            return Ok(id);
        }
        let root_rules =
            s.t.ruleset(root)
                .rules
                .clone()
                .ok_or_else(|| internal("import root"))?;
        let ruleset = s.t.ruleset_new(None, Some(root_rules), false);
        ruleset::eval_imports(s, cx, ruleset)?;
        let rules = s.t.ruleset(ruleset).rules.clone().unwrap_or_default();
        return Ok(if own_features.is_some() {
            s.t.nestable_new(
                Nestable::Media,
                Some(rules),
                Some(media_features()),
                None,
                None,
            )
        } else {
            s.t.node_array(rules)
        });
    }
    if let Some(list) = &own_list
        && let Some((holder, p)) = parts(&s.t, list)
        && is_layer(&s.t, &p)
    {
        s.t.import_mut(id).css = Some(true);
        join_layer(&mut s.t, holder, &p);
        return Ok(id);
    }
    Ok(s.t.node_array(Vec::new()))
}

// At-rules.

fn at_rule_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let a = s.t.at_rule(id).clone();
    // media stored inside other atrule should not bubble over it
    let media_path_backup = cx.media_path.take();
    let media_blocks_backup = cx.media_blocks.take();
    cx.media_path = Some(Vec::new());
    cx.media_blocks = Some(Vec::new());
    let value = match s.t.value_node(id) {
        Some(v) => Some(eval(s, cx, v)?),
        None => None,
    };
    let mut rules = a.rules.clone().or_else(|| a.declarations.clone());
    if let Some(mut list) = rules.take() {
        list = eval_root(s, cx, &a, list)?;
        let Some(&first_rule) = list.first() else {
            return Err(internal("an at-rule without rules"));
        };
        if let Some(first) = s.t.node_rules(first_rule).cloned()
            && !first.is_empty()
            && s.t.declarations_block(&first, true)
            && !a.is_rooted
            && value.is_none()
        {
            let mut first = first;
            merge_rules(&mut s.t, &mut first);
            list = first;
            for &rule in &list {
                if let Kind::Declaration(d) = &mut s.t.m(rule).kind {
                    d.merge = None;
                }
            }
        }
        if a.simple_block {
            let mut out = Vec::with_capacity(list.len());
            for rule in list {
                out.push(eval(s, cx, rule)?);
            }
            list = out;
        }
        rules = Some(list);
    }
    // restore media bubbling information
    cx.media_path = media_path_backup;
    cx.media_blocks = media_blocks_backup;
    let index = Some(s.t.index(id));
    let info = Some(s.t.file_info(id));
    let block = match rules {
        Some(r) => AtRuleBlock::List(r),
        None => AtRuleBlock::None,
    };
    let new = s.t.at_rule_new(
        &a.name,
        value,
        block,
        index,
        info,
        a.debug_info.clone(),
        a.is_rooted,
    );
    s.t.copy_visibility(new, id);
    Ok(new)
}

/// `AtRule._evalRoot`.
fn eval_root(
    s: &mut Session<'_>,
    cx: &mut Context,
    a: &super::tree::AtRule,
    rules: Vec<Id>,
) -> R<Vec<Id>> {
    let mut rules = rules;
    let mut ampersand_count = 0;
    let mut no_ampersand_count = 0;
    let mut no_ampersands = true;
    if !a.simple_block {
        let Some(&first) = rules.first() else {
            return Err(internal("an at-rule without rules"));
        };
        rules = vec![eval(s, cx, first)?];
    }
    // Whether all the elements of the selectors seen so far are `&`.
    let mut has_selectors = false;
    let mut all_ampersands = true;
    for &frame in &cx.frames {
        let t = &s.t;
        if let Kind::Ruleset(r) = &t.n(frame).kind
            && r.mixin.is_none()
            && r.rules.as_ref().is_some_and(|r| !r.is_empty())
            && r.root != Some(true)
            && r.selectors.as_ref().is_some_and(|s| !s.is_empty())
        {
            has_selectors = true;
            all_ampersands = all_ampersands
                && r.selectors.as_ref().is_some_and(|selectors| {
                    selectors.iter().all(|&sel| {
                        let elements = &t.selector(sel).elements;
                        !elements.is_empty()
                            && elements
                                .iter()
                                .all(|&e| t.n(e).value == Val::Str("&".into()))
                    })
                });
        }
        if has_selectors {
            if all_ampersands {
                no_ampersands = false;
                no_ampersand_count += 1;
            } else {
                ampersand_count += 1;
            }
        }
    }
    let mixed_ampersands = ampersand_count > 0 && no_ampersand_count > 0 && !no_ampersands;
    if (a.is_rooted && ampersand_count > 0 && no_ampersand_count == 0 && no_ampersands)
        || !mixed_ampersands
    {
        let Some(&first) = rules.first() else {
            return js_type_error("Cannot set properties of undefined (setting 'root')");
        };
        if let Kind::Ruleset(r) = &mut s.t.m(first).kind {
            r.root = Some(true);
        }
    }
    Ok(rules)
}

/// `NestableAtRule.evalInto`: `this` evaluated into `result`.
fn eval_into(s: &mut Session<'_>, cx: &mut Context, this: Id, result: Id) -> R<Id> {
    if cx.media_blocks.is_none() {
        cx.media_blocks = Some(Vec::new());
        cx.media_path = Some(Vec::new());
    }
    let a = s.t.at_rule(this).clone();
    let block = a
        .rules
        .as_ref()
        .and_then(|r| r.first().copied())
        .ok_or_else(|| internal("media block"))?;
    if let Some(debug_info) = &a.debug_info {
        if let Kind::Ruleset(r) = &mut s.t.m(block).kind {
            r.debug_info = Some(debug_info.clone());
        }
        s.t.at_rule_mut(result).debug_info = Some(debug_info.clone());
    }
    let features = a.features.ok_or_else(|| internal("media features"))?;
    let features = eval(s, cx, features)?;
    s.t.at_rule_mut(result).features = Some(features);
    cx.media_path.get_or_insert_with(Vec::new).push(result);
    cx.media_blocks.get_or_insert_with(Vec::new).push(result);
    let Some(&frame0) = cx.frames.first() else {
        return Err(internal("media without frames"));
    };
    if s.t.has_registry(frame0)
        && let Kind::Ruleset(r) = &mut s.t.m(block).kind
    {
        r.registry = true;
    }
    cx.frames.insert(0, block);
    let evald = eval(s, cx, block)?;
    s.t.at_rule_mut(result).rules = Some(vec![evald]);
    cx.frames.remove(0);
    if let Some(path) = &mut cx.media_path {
        path.pop();
    }
    if cx.media_path.as_ref().is_none_or(|p| p.is_empty()) {
        eval_top(s, cx, result)
    } else {
        eval_nested(s, cx, result)
    }
}

/// `NestableAtRule._evalFunction`.
fn eval_function(t: &mut Tree, id: Id) {
    let Some(features) = t.at_rule(id).features else {
        return;
    };
    let Val::List(mut values) = t.n(features).value.clone() else {
        return;
    };
    let mut changed = false;
    let mut i = 0;
    while i + 1 < values.len() {
        let node = values[i];
        if matches!(t.node_type(node), NodeType::Keyword | NodeType::Variable)
            && t.n(node).no_spacing != Some(false)
        {
            let paren = values[i + 1];
            if t.is_paren(paren) && t.n(paren).no_spacing == Some(true) {
                values[i] = t.expression(vec![node, paren], Some(true));
                values.remove(i + 1);
                changed = true;
            }
        }
        i += 1;
    }
    if changed {
        t.m(features).value = Val::List(values);
    }
}

fn eval_top(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    eval_function(&mut s.t, id);
    let mut result = id;
    // Render all dependent Media blocks.
    let blocks = cx.media_blocks.clone().unwrap_or_default();
    if blocks.len() > 1 {
        let index = Some(s.t.index(id));
        let info = Some(s.t.file_info(id));
        let selectors = s.t.empty_selectors(index, info);
        result = s.t.ruleset_new(Some(selectors), Some(blocks), false);
        s.t.copy_visibility(result, id);
        s.t.m(result).parent = Some(id);
    }
    cx.media_blocks = None;
    cx.media_path = None;
    Ok(result)
}

fn eval_nested(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    eval_function(&mut s.t, id);
    let own_type = s.t.node_type(id);
    let mut path: Vec<Vec<Id>> = Vec::new();
    // Extract the media-query conditions separated with `,` (OR).
    let mut chain = cx.media_path.clone().unwrap_or_default();
    chain.push(id);
    for rule in chain {
        if s.t.node_type(rule) != own_type {
            if let Some(blocks) = &mut cx.media_blocks
                && let Some(p) = blocks.iter().position(|&b| b == id)
            {
                blocks.remove(p);
            }
            return Ok(id);
        }
        let features =
            s.t.at_rule(rule)
                .features
                .ok_or_else(|| internal("media features"))?;
        path.push(if matches!(s.t.n(features).kind, Kind::Value) {
            s.t.list_of(features)
        } else {
            vec![features]
        });
    }
    // Trace all permutations to generate the resulting media-query.
    let mut expressions = Vec::new();
    for fragments in permute(&path) {
        let joined = join_fragments(&mut s.t, fragments);
        expressions.push(s.t.expression(joined, None));
    }
    let features = s.t.value(expressions);
    s.t.at_rule_mut(id).features = Some(features);
    s.t.set_parent(Some(features), id);
    // Fake a tree-node that doesn't output anything.
    Ok(s.t.ruleset_new(Some(Vec::new()), Some(Vec::new()), false))
}

fn permute(lists: &[Vec<Id>]) -> Vec<Vec<Id>> {
    if lists.len() == 1 {
        return lists[0].iter().map(|&n| vec![n]).collect();
    }
    let mut out = Vec::new();
    for rest in permute(&lists[1..]) {
        for &node in &lists[0] {
            let mut v = vec![node];
            v.extend(rest.iter().copied());
            out.push(v);
        }
    }
    out
}

fn starts_with_media_type(t: &Tree, fragment: Id) -> bool {
    let head: Option<Val> = match t.node_type(fragment) {
        NodeType::Keyword | NodeType::Anonymous => Some(t.n(fragment).value.clone()),
        NodeType::Expression => {
            let parts: Vec<Val> = t
                .list_of(fragment)
                .iter()
                .map(|&p| t.n(p).value.clone())
                .filter(|v| !v.is_null())
                .collect();
            let mut i = 0;
            if let Some(first) = parts.first() {
                let first = first.js_string().to_lowercase();
                if first == "not" || first == "only" {
                    i += 1;
                }
            }
            parts.get(i).cloned()
        }
        _ => None,
    };
    let Some(Val::Str(head)) = head else {
        return false;
    };
    if head.is_empty() {
        return false;
    }
    let text = super::js::dart_trim(&head);
    let end = text
        .find(|c: char| c == '(' || is_space(c as u32))
        .unwrap_or(text.len());
    let first_token = text[..end].to_lowercase();
    !first_token.is_empty() && first_token != "and" && first_token != "or"
}

fn join_fragments(t: &mut Tree, fragments: Vec<Id>) -> Vec<Id> {
    // A media type nested inside conditions must move ahead of them.
    let mut fragments = fragments;
    let types: Vec<Id> = fragments
        .iter()
        .copied()
        .filter(|&f| starts_with_media_type(t, f))
        .collect();
    if !types.is_empty() && types.len() < fragments.len() {
        let mut reordered = types.clone();
        reordered.extend(
            fragments
                .iter()
                .copied()
                .filter(|&f| !starts_with_media_type(t, f)),
        );
        fragments = reordered;
    }
    let mut out = Vec::new();
    for (i, fragment) in fragments.into_iter().enumerate() {
        if i > 0 {
            out.push(t.anonymous(Val::Str("and".into()), None, None));
        }
        out.push(fragment);
    }
    out
}

/// `NestableAtRule.bubbleSelectors`.
pub(crate) fn bubble_selectors(t: &mut Tree, id: Id, selectors: Option<&Vec<Id>>) {
    let Some(selectors) = selectors else {
        return;
    };
    let Some(first) = t
        .at_rule(id)
        .rules
        .as_ref()
        .and_then(|r| r.first().copied())
    else {
        return;
    };
    let ruleset = t.ruleset_new(Some(selectors.clone()), Some(vec![first]), false);
    t.at_rule_mut(id).rules = Some(vec![ruleset]);
    t.set_parents(&[ruleset], id);
}

/// `makeImportant`.
pub(crate) fn make_important(t: &mut Tree, id: Id) -> R<Id> {
    match &t.n(id).kind {
        Kind::Declaration(d) => {
            let d = d.clone();
            let value = t.value_node(id).ok_or_else(|| internal("declaration"))?;
            let index = Some(t.index(id));
            let info = Some(t.file_info(id));
            Ok(t.declaration(
                d.name,
                value,
                Some("!important"),
                d.merge,
                index,
                info,
                d.inline,
                None,
            ))
        }
        Kind::Ruleset(r) => {
            let r = (**r).clone();
            if let Some(m) = &r.mixin {
                let rules = match &r.rules {
                    Some(rules) => {
                        let mut out = Vec::with_capacity(rules.len());
                        for &rule in rules {
                            out.push(make_important(t, rule)?);
                        }
                        Some(out)
                    }
                    None => None,
                };
                return Ok(t.mixin_definition(
                    Some(&m.name),
                    m.params.clone(),
                    rules,
                    m.condition,
                    m.variadic,
                    m.frames.clone(),
                    m.body,
                ));
            }
            let Some(rules) = &r.rules else {
                return js_type_error("Null check operator used on a null value");
            };
            let mut out = Vec::with_capacity(rules.len());
            for &rule in rules {
                out.push(make_important(t, rule)?);
            }
            let new = t.ruleset_new(r.selectors.clone(), Some(out), r.strict_imports);
            t.copy_visibility(new, id);
            Ok(new)
        }
        _ => Ok(id),
    }
}

/// `CssOutput` of a node into a string (for the callers that only have a
/// tree).
#[allow(dead_code)]
pub(crate) fn css_of(t: &mut Tree, cx: &mut Context, id: Id) -> R<String> {
    let mut out = StringOutput::new();
    gen_css(t, cx, id, &mut out as &mut dyn CssOutput)?;
    Ok(out.out)
}
