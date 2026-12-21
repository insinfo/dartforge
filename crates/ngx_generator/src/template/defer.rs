//! Parses the triggers and parameters of `@defer` blocks.

use std::sync::LazyLock;

use regex::Regex;

use super::ast::{DomTrigger, TriggerKind, Triggers, Viewport};
use crate::expr::{Ast, Expr, Kind, MapKey, Token, parse_binding, tokenize};
use crate::names::trim;

static TIME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]+\.?[0-9]*)(ms|s)?$").expect("the time pattern is valid"));

type Checked<T> = Result<T, String>;

/// A duration in whole milliseconds.
pub(super) fn parse_time(value: &str) -> Option<i64> {
    let m = TIME.captures(value)?;
    let time: f64 = m[1].trim_end_matches('.').parse().ok()?;
    let unit = if m.get(2).is_some_and(|u| u.as_str() == "s") {
        1000.0
    } else {
        1.0
    };
    #[allow(clippy::cast_possible_truncation)]
    Some((time * unit).round() as i64)
}

/// The text after the keyword that starts at `from`, without white space.
pub(super) fn after_keyword(value: &str, from: usize) -> Option<&str> {
    let rest = &value[from..];
    let rest = rest[rest.find(char::is_whitespace)?..].trim_start();
    (!rest.is_empty()).then_some(rest)
}

fn define<T>(slot: &mut Option<T>, name: &str, value: T) -> Checked<()> {
    if slot.is_some() {
        return Err(format!("Duplicate \"{name}\" trigger is not allowed"));
    }
    *slot = Some(value);
    Ok(())
}

/// Adds the `when` trigger of a parameter at `offset`.
pub(super) fn when(expression: &str, offset: usize, triggers: &mut Triggers) -> Checked<()> {
    let start = expression
        .find("when")
        .and_then(|i| after_keyword(expression, i));
    let text = start.ok_or("Could not find \"when\" keyword in expression")?;
    let ast = parse_binding(text, offset + expression.len() - text.len(), false)?;
    define(&mut triggers.when, "when", ast)?;
    triggers.when_source = trim(text).to_string();
    triggers.places.push((TriggerKind::When, offset));
    Ok(())
}

/// Adds the triggers of an `on` parameter at `offset`.
pub(super) fn on(expression: &str, offset: usize, triggers: &mut Triggers) -> Checked<()> {
    let text = expression
        .find("on")
        .and_then(|i| after_keyword(expression, i));
    let text = text.ok_or("Could not find \"on\" keyword in expression")?;
    let tokens = tokenize(text)?;
    let hydrate = expression.starts_with("hydrate");
    let unexpected = |i: usize| Err(format!("Unexpected token \"{}\"", tokens[i].text));
    let last = tokens.len().wrapping_sub(1);
    let start = offset + expression.len() - text.len();
    let mut i = 0;
    while i < tokens.len() {
        let name = &tokens[i];
        if name.kind != Kind::Identifier {
            return unexpected(i);
        }
        // The first one starts at its keywords.
        let at = if i == 0 { offset } else { start + name.start };
        if i == last || tokens[i + 1].is_char(",") {
            let kind = trigger(&name.text, &[], 0, hydrate, triggers)?;
            triggers.places.push((kind, at));
            i += 2;
        } else if tokens[i + 1].is_char("(") {
            let close = closing(&tokens, i + 1)?;
            if close < last && !tokens[close + 1].is_char(",") {
                return unexpected(close + 1);
            }
            let parameters = split_parameters(text, &tokens[i + 2..close]);
            // Where the first parameter is in the template.
            let first = parameters.first().map_or(0, |p| {
                start + (p.as_ptr() as usize - text.as_ptr() as usize)
            });
            let kind = trigger(&name.text, &parameters, first, hydrate, triggers)?;
            triggers.places.push((kind, at));
            i = close + 2;
        } else {
            return unexpected(i + 1);
        }
    }
    Ok(())
}

/// The parenthesis that closes the one at `open`.
fn closing(tokens: &[Token], open: usize) -> Checked<usize> {
    let mut stack: Vec<&str> = Vec::new();
    for (i, t) in tokens.iter().enumerate().skip(open + 1) {
        if t.is_char(")") && stack.is_empty() {
            return Ok(i);
        }
        match t.text.as_str() {
            "{" if t.kind == Kind::Character => stack.push("}"),
            "[" if t.kind == Kind::Character => stack.push("]"),
            "(" if t.kind == Kind::Character => stack.push(")"),
            _ if stack.last().is_some_and(|c| t.is_char(c)) => {
                stack.pop();
            }
            _ => {}
        }
    }
    Err("Unexpected end of expression".to_string())
}

/// The source of each parameter in `tokens`.
fn split_parameters<'a>(text: &'a str, tokens: &[Token]) -> Vec<&'a str> {
    let mut out = Vec::new();
    let (mut depth, mut first) = (0i32, 0);
    let mut push = |from: usize, to: usize| {
        if to > from {
            out.push(&text[tokens[from].start..tokens[to - 1].end]);
        }
    };
    for (i, t) in tokens.iter().enumerate() {
        if t.kind != Kind::Character {
            continue;
        }
        match t.text.as_str() {
            "{" | "[" | "(" => depth += 1,
            "}" | "]" | ")" => depth -= 1,
            // A comma without a parameter before it belongs to the next one.
            "," if depth == 0 && i > first => {
                push(first, i);
                first = i + 1;
            }
            _ => {}
        }
    }
    push(first, tokens.len());
    out
}

fn trigger(
    name: &str,
    parameters: &[&str],
    first: usize,
    hydrate: bool,
    triggers: &mut Triggers,
) -> Checked<TriggerKind> {
    let dom = || -> Checked<DomTrigger> {
        if hydrate && !parameters.is_empty() {
            return Err(format!(
                "Hydration trigger \"{name}\" cannot have parameters"
            ));
        }
        if parameters.len() > 1 {
            return Err(format!(
                "\"{name}\" trigger can only have zero or one parameters"
            ));
        }
        Ok(DomTrigger {
            reference: parameters.first().map(|p| (*p).to_string()),
        })
    };
    let time = |p: &str| {
        parse_time(p).ok_or_else(|| format!("Could not parse time value of trigger \"{name}\""))
    };
    match name {
        "idle" => {
            if parameters.len() > 1 {
                return Err("\"idle\" trigger can only have zero or one parameters".to_string());
            }
            define(
                &mut triggers.idle,
                name,
                parameters.first().map(|p| time(p)).transpose()?,
            )?;
            Ok(TriggerKind::Idle)
        }
        "timer" => {
            let [p] = parameters else {
                return Err("\"timer\" trigger must have exactly one parameter".to_string());
            };
            define(&mut triggers.timer, name, time(p)?)?;
            Ok(TriggerKind::Timer)
        }
        "immediate" => {
            if !parameters.is_empty() {
                return Err("\"immediate\" trigger cannot have parameters".to_string());
            }
            define(&mut triggers.immediate, name, ())?;
            Ok(TriggerKind::Immediate)
        }
        "hover" => {
            define(&mut triggers.hover, name, dom()?)?;
            Ok(TriggerKind::Hover)
        }
        "interaction" => {
            define(&mut triggers.interaction, name, dom()?)?;
            Ok(TriggerKind::Interaction)
        }
        "viewport" => {
            define(
                &mut triggers.viewport,
                name,
                viewport(parameters, first, hydrate)?,
            )?;
            Ok(TriggerKind::Viewport)
        }
        _ => Err(format!("Unrecognized trigger type \"{name}\"")),
    }
}

fn viewport(parameters: &[&str], first: usize, hydrate: bool) -> Checked<Viewport> {
    if parameters.len() > 1 {
        return Err("\"viewport\" trigger can only have zero or one parameters".to_string());
    }
    let mut options = None;
    let mut reference = None;
    match parameters.first() {
        None => {}
        Some(p) if !p.starts_with('{') => reference = Some((*p).to_string()),
        Some(p) => {
            let parsed = parse_binding(p, first, false)?;
            let span = parsed.span;
            let Ast::Map(mut entries) = parsed.ast else {
                let message =
                    "Options parameter of the \"viewport\" trigger must be an object literal";
                return Err(message.to_string());
            };
            let is = |k: &MapKey, name: &str| matches!(k, MapKey::Property(p) if p == name);
            if entries.iter().any(|(k, _)| matches!(k, MapKey::Spread)) {
                return Err("Spread operator are not allowed in this context".to_string());
            }
            if entries.iter().any(|(k, _)| is(k, "root")) {
                return Err(
                    "The \"root\" option is not supported in the \"viewport\" trigger".to_string(),
                );
            }
            if let Some(i) = entries.iter().position(|(k, _)| is(k, "trigger")) {
                let (_, value) = entries.remove(i);
                let name = value.implicit_name();
                reference = Some(
                    name.ok_or(
                        "\"trigger\" option of the \"viewport\" trigger must be an identifier",
                    )?
                    .to_string(),
                );
            }
            let map = Expr::new(Ast::Map(entries), span);
            let mut fixed = true;
            map.walk(&mut |a| fixed &= matches!(a, Ast::Literal(_) | Ast::Array(_) | Ast::Map(_)));
            if !fixed {
                return Err(
                    "Options of the \"viewport\" trigger must only contain literal values"
                        .to_string(),
                );
            }
            options = Some(map);
        }
    }
    if hydrate && reference.is_some() {
        return Err("\"viewport\" hydration trigger cannot have a \"trigger\"".to_string());
    }
    Ok(Viewport {
        trigger: DomTrigger { reference },
        options,
    })
}

#[cfg(test)]
mod tests {
    use super::{on, parse_time, when};
    use crate::template::ast::Triggers;

    #[test]
    fn parses_times() {
        assert_eq!(parse_time("500"), Some(500));
        assert_eq!(parse_time("1.5s"), Some(1500));
        assert_eq!(parse_time("20ms"), Some(20));
        assert_eq!(parse_time("2m"), None);
    }

    #[test]
    fn parses_several_triggers() {
        let mut t = Triggers::default();
        on(
            "on timer(2s), hover(button), viewport({trigger: box, rootMargin: '1px'})",
            10,
            &mut t,
        )
        .unwrap();
        when("when ready()", 90, &mut t).unwrap();
        let places: Vec<usize> = t.places.iter().map(|p| p.1).collect();
        assert_eq!(places, [10, 24, 39, 90]);
        assert_eq!(t.timer, Some(2000));
        assert_eq!(t.hover.unwrap().reference.as_deref(), Some("button"));
        let v = t.viewport.unwrap();
        assert_eq!(v.trigger.reference.as_deref(), Some("box"));
        assert!(v.options.is_some() && t.when.is_some());
    }

    #[test]
    fn rejects_invalid_triggers() {
        let parse = |s: &str| on(s, 0, &mut Triggers::default());
        assert!(parse("on hover(a, b)").is_err());
        assert!(parse("on timer").is_err());
        assert!(parse("on idle, idle").is_err());
        assert!(parse("hydrate on hover(a)").is_err());
        assert!(parse("on later").is_err());
        assert!(parse("on timer(1s) hover").is_err());
    }
}
