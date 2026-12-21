//! Rulesets, selectors and mixins: port of `tree/ruleset.dart`,
//! `tree/selector.dart`, `tree/mixin_call.dart` and
//! `tree/mixin_definition.dart`.

use std::cell::RefCell;
use std::rc::Rc;

use rustc_hash::FxHashMap;

use super::context::Context;
use super::error::LessError;
use super::eval::{bubble_selectors, eval, make_important};
use super::gen_css::{to_css, to_css_plain};
use super::js::is_name_char;
use super::parser::Parser;
use super::tree::{DeclName, Id, ImportRoot, Kind, MatchRef, MixinArg, MixinMatch, Val};
use super::{Fail, R, Session, js_type_error, js_undefined};

fn internal(what: &str) -> Fail {
    Fail::Refused(format!(
        "a state the Less compiler does not expect ({what})"
    ))
}

// Selectors.

/// `Selector.eval`.
pub(crate) fn selector_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let sel = s.t.selector(id).clone();
    let evald_condition = match sel.condition {
        Some(c) => {
            let v = eval(s, cx, c)?;
            Some(s.t.truthy(v))
        }
        None => None,
    };
    let mut elements = Vec::with_capacity(sel.elements.len());
    for e in &sel.elements {
        elements.push(eval(s, cx, *e)?);
    }
    let extend_list = match &sel.extend_list {
        Some(list) => {
            let mut out = Vec::with_capacity(list.len());
            for e in list {
                out.push(eval(s, cx, *e)?);
            }
            Some(out)
        }
        None => None,
    };
    Ok(s.t.create_derived(id, elements, extend_list, evald_condition))
}

/// `Selector.isJustParentSelector`.
fn is_just_parent_selector(s: &Session<'_>, id: Id) -> bool {
    let sel = s.t.selector(id);
    if sel.media_empty || sel.elements.len() != 1 {
        return false;
    }
    let element = sel.elements[0];
    match s.t.n(element).kind {
        Kind::Element { combinator, .. } => {
            let c = s.t.text_of(combinator);
            s.t.n(element).value == Val::Str("&".into()) && (c.is_empty() || c == " ")
        }
        _ => false,
    }
}

/// `Selector.mixinElements`.
fn mixin_elements(s: &mut Session<'_>, id: Id) -> R<()> {
    if s.t.selector(id).mixin_elements.is_some() {
        return Ok(());
    }
    let elements = s.t.selector(id).elements.clone();
    let t = &s.t;
    let text = if elements.len() == 1
        && let Kind::Element { combinator, .. } = t.n(elements[0]).kind
        && let Val::Str(value) = &t.n(elements[0]).value
    {
        format!("{}{value}", t.text_of(combinator))
    } else {
        let mut out = String::new();
        for &element in &elements {
            match t.n(element).kind {
                Kind::Element { combinator, .. } => out.push_str(t.text_of(combinator)),
                _ => return js_undefined("value"),
            }
            let mut value = t.n(element).value.clone();
            if let Val::Node(node) = value {
                let inner = t.n(node).value.clone();
                if !inner.is_null() && inner != Val::Str(String::new()) && inner != Val::Num(0.0) {
                    value = inner;
                }
            }
            out.push_str(&value.js_string());
        }
        out
    };
    let mut result = split_mixin_name(&text);
    if result.first().is_some_and(|f| f == "&") {
        result.remove(0);
    }
    s.t.selector_mut(id).mixin_elements = Some(result);
    Ok(())
}

/// `Selector._split`.
fn split_mixin_name(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut result = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        // , & # * .
        if !is_name_char(c as i32) && !matches!(c, b',' | b'&' | b'#' | b'*' | b'.') {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        while i < b.len() {
            let c = b[i];
            if is_name_char(c as i32) {
                i += 1;
            } else if c == b'\\' && i + 1 < b.len() && !is_line_terminator(&text[i + 1..]) {
                i += 1;
                i += text[i..].chars().next().map_or(1, char::len_utf8);
            } else {
                break;
            }
        }
        result.push(text[start..i].to_string());
    }
    result
}

fn is_line_terminator(rest: &str) -> bool {
    matches!(
        rest.chars().next(),
        Some('\n' | '\r' | '\u{2028}' | '\u{2029}')
    )
}

/// `Selector.match`: the number of matched elements.
fn selector_match(s: &mut Session<'_>, this: Id, other: Id) -> R<usize> {
    mixin_elements(s, other)?;
    let t = &s.t;
    let elements = &t.selector(this).elements;
    let mixin = t
        .selector(other)
        .mixin_elements
        .as_deref()
        .unwrap_or_default();
    let count = mixin.len();
    if count == 0 || elements.len() < count {
        return Ok(0);
    }
    for i in 0..count {
        if t.n(elements[i]).value.str() != Some(mixin[i].as_str()) {
            return Ok(0);
        }
    }
    Ok(count)
}

// Rulesets.

fn rules_len(s: &Session<'_>, id: Id) -> usize {
    s.t.ruleset(id).rules.as_ref().map_or(0, Vec::len)
}

fn rule_at(s: &Session<'_>, id: Id, i: usize) -> Id {
    s.t.ruleset(id).rules.as_ref().map_or(0, |r| r[i])
}

fn set_rule(s: &mut Session<'_>, id: Id, i: usize, rule: Id) {
    if let Some(r) = s.t.ruleset_mut(id).rules.as_mut() {
        r[i] = rule;
    }
}

fn splice_rule(s: &mut Session<'_>, id: Id, i: usize, rules: &[Id]) {
    if let Some(r) = s.t.ruleset_mut(id).rules.as_mut() {
        r.splice(i..i + 1, rules.iter().copied());
    }
}

pub(crate) fn reset_cache(s: &mut Session<'_>, id: Id) {
    let r = s.t.ruleset_mut(id);
    r.variables = None;
    r.properties = None;
    r.lookups = None;
}

/// What `Ruleset.eval` takes of the ruleset.
struct OwnRuleset {
    selectors: Option<Vec<Id>>,
    rules: Option<Vec<Id>>,
    strict_imports: bool,
    root: Option<bool>,
    first_root: bool,
    allow_imports: bool,
    debug_info: Option<super::tree::DebugInfo>,
}

/// `Ruleset.eval`.
pub(crate) fn ruleset_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let own = {
        let r = s.t.ruleset(id);
        OwnRuleset {
            selectors: r.selectors.clone(),
            rules: r.rules.clone(),
            strict_imports: r.strict_imports,
            root: r.root,
            first_root: r.first_root,
            allow_imports: r.allow_imports,
            debug_info: r.debug_info.clone(),
        }
    };
    let mut selectors: Option<Vec<Id>> = None;
    let mut has_one_passing_selector = false;
    match &own.selectors {
        Some(own_selectors) if !own_selectors.is_empty() => {
            let mut has_variable = false;
            s.t.default_func.is_error = true;
            let mut list = Vec::with_capacity(own_selectors.len());
            for &own_selector in own_selectors {
                let selector = selector_eval(s, cx, own_selector)?;
                let t = &s.t;
                has_variable = has_variable
                    || t.selector(selector).elements.iter().any(|&e| {
                        matches!(
                            t.n(e).kind,
                            Kind::Element {
                                is_variable: true,
                                ..
                            }
                        )
                    });
                if t.selector(selector).evald_condition {
                    has_one_passing_selector = true;
                }
                list.push(selector);
            }
            if has_variable {
                let mut texts = Vec::with_capacity(list.len());
                for &selector in &list {
                    texts.push(to_css(&mut s.t, cx, selector)?);
                }
                let text = texts.join(",");
                let info = s.t.file_info(list[0]);
                let index = s.t.index(list[0]);
                if let Some(parsed) = Parser::node(s, info, index).parse_selectors(&text)? {
                    list = parsed;
                }
            }
            s.t.default_func.reset();
            selectors = Some(list);
        }
        _ => has_one_passing_selector = true,
    }
    let rules = own.rules.clone();
    let ruleset =
        s.t.ruleset_new(selectors.clone(), rules, own.strict_imports);
    s.t.copy_visibility(ruleset, id);
    {
        let r = s.t.ruleset_mut(ruleset);
        r.original_ruleset = Some(id);
        r.root = own.root;
        r.first_root = own.first_root;
        r.allow_imports = own.allow_imports;
        r.debug_info = own.debug_info.clone();
    }
    if !has_one_passing_selector {
        match s.t.ruleset_mut(ruleset).rules.as_mut() {
            Some(r) => r.clear(),
            None => return js_type_error("Cannot set properties of null (setting 'length')"),
        }
    }
    // inherit a function registry from the frames stack when possible;
    // otherwise from the global registry
    s.t.ruleset_mut(ruleset).registry = true;
    // push the current ruleset to the frames stack
    cx.frames.insert(0, ruleset);
    // Evaluate imports
    if own.root == Some(true) || own.allow_imports || !own.strict_imports {
        eval_imports(s, cx, ruleset)?;
    }
    if s.t.ruleset(ruleset).rules.is_none() {
        return js_type_error("Cannot read properties of null (reading '0')");
    }
    // Store the frames around mixin definitions, so they can be evaluated
    // like closures when the time comes.
    let mut i = 0;
    while i < rules_len(s, ruleset) {
        let rule = rule_at(s, ruleset, i);
        if s.t.eval_first(rule) {
            let evald = eval(s, cx, rule)?;
            set_rule(s, ruleset, i, evald);
        }
        i += 1;
    }
    let media_block_count = cx.media_blocks.as_ref().map_or(0, Vec::len);
    // Evaluate mixin calls.
    let mut i = 0;
    while i < rules_len(s, ruleset) {
        let rule = rule_at(s, ruleset, i);
        let called: Vec<Id> = match s.t.n(rule).kind {
            Kind::MixinCall(_) => {
                let result = eval(s, cx, rule)?;
                let Kind::NodeArray(nodes) = s.t.n(result).kind.clone() else {
                    return Err(internal("a mixin call that is not an array"));
                };
                let mut out = Vec::new();
                for r in nodes {
                    // do not pollute the scope if the variable is already there.
                    let keep = match &s.t.n(r).kind {
                        Kind::Declaration(d) if d.variable => {
                            let name = match &d.name {
                                DeclName::Str(n) => n.clone(),
                                DeclName::Nodes(_) => {
                                    return Err(internal("a variable with a list name"));
                                }
                            };
                            find_variable_in(s, ruleset, &name)?.is_none()
                        }
                        _ => true,
                    };
                    if keep {
                        out.push(r);
                    }
                }
                out
            }
            Kind::VariableCall { .. } => {
                let result = eval(s, cx, rule)?;
                let Some(nodes) = s.t.node_rules(result).cloned() else {
                    return js_undefined("filter");
                };
                // do not pollute the scope at all
                nodes
                    .into_iter()
                    .filter(|&r| !matches!(&s.t.n(r).kind, Kind::Declaration(d) if d.variable))
                    .collect()
            }
            _ => {
                i += 1;
                continue;
            }
        };
        splice_rule(s, ruleset, i, &called);
        i += called.len();
        reset_cache(s, ruleset);
    }
    // Evaluate everything else
    let mut i = 0;
    while i < rules_len(s, ruleset) {
        let rule = rule_at(s, ruleset, i);
        if !s.t.eval_first(rule) {
            let evald = eval(s, cx, rule)?;
            set_rule(s, ruleset, i, evald);
        }
        i += 1;
    }
    // Fold the rulesets that are just `&`.
    let mut i = 0;
    while i < rules_len(s, ruleset) {
        let rule = rule_at(s, ruleset, i);
        if let Kind::Ruleset(r) = &s.t.n(rule).kind
            && let Some(sels) = &r.selectors
            && sels.len() == 1
            && is_just_parent_selector(s, sels[0])
        {
            let sub_rules = r.rules.clone().unwrap_or_default();
            let folded: Vec<Id> = sub_rules
                .iter()
                .copied()
                .filter(|&sub| !matches!(&s.t.n(sub).kind, Kind::Declaration(d) if d.variable))
                .collect();
            for &sub in &sub_rules {
                s.t.copy_visibility(sub, rule);
            }
            splice_rule(s, ruleset, i, &folded);
            i += folded.len();
            continue;
        }
        i += 1;
    }
    // Pop the stack
    cx.frames.remove(0);
    if let Some(blocks) = cx.media_blocks.clone() {
        for &block in blocks.iter().skip(media_block_count) {
            bubble_selectors(&mut s.t, block, selectors.as_ref());
        }
    }
    Ok(ruleset)
}

/// `Ruleset.evalImports`.
pub(crate) fn eval_imports(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<()> {
    if s.t.ruleset(id).rules.is_none() {
        return Ok(());
    }
    let mut i = 0;
    while i < rules_len(s, id) {
        let rule = rule_at(s, id, i);
        if !matches!(s.t.n(rule).kind, Kind::Import(_)) {
            i += 1;
            continue;
        }
        let imported = eval(s, cx, rule)?;
        if let Kind::NodeArray(nodes) = s.t.n(imported).kind.clone() {
            splice_rule(s, id, i, &nodes);
            i += nodes.len();
        } else {
            set_rule(s, id, i, imported);
            i += 1;
        }
        reset_cache(s, id);
    }
    Ok(())
}

/// `Ruleset.variables`.
fn variables(s: &mut Session<'_>, id: Id) -> R<()> {
    if s.t.ruleset(id).variables.is_some() {
        return Ok(());
    }
    let mut result = FxHashMap::default();
    let rules = s.t.ruleset(id).rules.clone().unwrap_or_default();
    for r in rules {
        match &s.t.n(r).kind {
            Kind::Declaration(d) => {
                if d.variable {
                    let name = match &d.name {
                        DeclName::Str(n) => n.clone(),
                        DeclName::Nodes(n) => vec!["[object Object]"; n.len()].join(","),
                    };
                    result.insert(name, r);
                }
            }
            Kind::Import(import) => {
                // when evaluating variables in an import statement, imports
                // have not been eval'd so we need to go inside them.
                if let ImportRoot::Node(root) = import.root
                    && s.t.is_ruleset(root)
                {
                    variables(s, root)?;
                    let names: Vec<String> =
                        s.t.ruleset(root)
                            .variables
                            .as_ref()
                            .map(|v| v.keys().cloned().collect())
                            .unwrap_or_default();
                    for name in names {
                        let Some(found) = find_variable_in(s, root, &name)? else {
                            return Err(internal("an import variable"));
                        };
                        result.insert(name, found);
                    }
                }
            }
            _ => {}
        }
    }
    s.t.ruleset_mut(id).variables = Some(result);
    Ok(())
}

/// `Ruleset.properties`.
fn properties(s: &mut Session<'_>, id: Id) {
    if s.t.ruleset(id).properties.is_some() {
        return;
    }
    let mut result: FxHashMap<String, Vec<Id>> = FxHashMap::default();
    let rules = s.t.ruleset(id).rules.clone().unwrap_or_default();
    for r in rules {
        if let Kind::Declaration(d) = &s.t.n(r).kind
            && !d.variable
        {
            let text = match &d.name {
                DeclName::Nodes(n) if n.len() == 1 && s.t.is_keyword(n[0]) => {
                    s.t.text_of(n[0]).to_string()
                }
                DeclName::Nodes(n) => vec!["[object Object]"; n.len()].join(","),
                DeclName::Str(n) => n.clone(),
            };
            // Properties don't overwrite as they can merge
            result.entry(format!("${text}")).or_default().push(r);
        }
    }
    s.t.ruleset_mut(id).properties = Some(result);
}

fn find_variable_in(s: &mut Session<'_>, id: Id, name: &str) -> R<Option<Id>> {
    variables(s, id)?;
    let found =
        s.t.ruleset(id)
            .variables
            .as_ref()
            .and_then(|v| v.get(name).copied());
    let Some(declaration) = found else {
        return Ok(None);
    };
    Ok(Some(parse_value(s, declaration)?))
}

/// `findVariable` of a frame.
pub(crate) fn find_variable(s: &mut Session<'_>, frame: Id, name: &str) -> R<Option<Id>> {
    match &s.t.n(frame).kind {
        Kind::Ruleset(_) => find_variable_in(s, frame, name),
        Kind::AtRule(a) => {
            // assuming that there is only one rule at this point
            match a.rules.as_ref().and_then(|r| r.first().copied()) {
                Some(first) => find_variable(s, first, name),
                None => Ok(None),
            }
        }
        _ => js_type_error("frame.variable is not a function"),
    }
}

/// `findProperty` of a frame.
pub(crate) fn find_property(s: &mut Session<'_>, frame: Id, name: &str) -> R<Option<Vec<Id>>> {
    if !s.t.is_ruleset(frame) {
        return js_type_error("frame.property is not a function");
    }
    properties(s, frame);
    let found =
        s.t.ruleset(frame)
            .properties
            .as_ref()
            .and_then(|p| p.get(name).cloned());
    let Some(declarations) = found else {
        return Ok(None);
    };
    let mut out = Vec::with_capacity(declarations.len());
    for d in declarations {
        out.push(parse_value(s, d)?);
    }
    Ok(Some(out))
}

/// `Ruleset.lastDeclaration`.
pub(crate) fn last_declaration(s: &mut Session<'_>, id: Id) -> R<Option<Id>> {
    let Some(rules) = s.t.ruleset(id).rules.clone() else {
        return js_type_error("Null check operator used on a null value");
    };
    for &rule in rules.iter().rev() {
        if s.t.is_declaration(rule) {
            return Ok(Some(parse_value(s, rule)?));
        }
    }
    Ok(None)
}

/// `Ruleset._parseValue`: the value of a declaration stored as text, parsed.
fn parse_value(s: &mut Session<'_>, declaration: Id) -> R<Id> {
    let Some(value) = s.t.value_node(declaration) else {
        return Ok(declaration);
    };
    if let Kind::Anonymous {
        prevent_reparse: false,
        ..
    } = s.t.n(value).kind
        && !s.t.decl(declaration).parsed
    {
        if let Val::Str(text) = s.t.n(value).value.clone() {
            let info = s.t.file_info(declaration);
            let index = s.t.index(value);
            if let Some(result) = Parser::node(s, info, index).parse_value(&text)? {
                let new = match result.value {
                    Some(v) => v,
                    None => s.t.missing(),
                };
                s.t.m(declaration).value = Val::Node(new);
                s.t.decl_mut(declaration).important = result.important.unwrap_or_default();
            }
        }
        s.t.decl_mut(declaration).parsed = true;
    }
    Ok(declaration)
}

/// `Ruleset.prependRule`.
fn prepend_rule(s: &mut Session<'_>, id: Id, rule: Id) {
    let r = s.t.ruleset_mut(id);
    match r.rules.as_mut() {
        Some(rules) => rules.insert(0, rule),
        None => r.rules = Some(vec![rule]),
    }
    s.t.m(rule).parent = Some(id);
}

/// `findMixins` of a frame; `filter` is upstream's `matchArgs(null)` filter.
pub(crate) fn find_mixins(
    s: &mut Session<'_>,
    cx: &mut Context,
    frame: Id,
    selector: Id,
    self_: Option<Id>,
    filter: bool,
) -> R<Vec<MatchRef>> {
    match &s.t.n(frame).kind {
        Kind::Ruleset(_) => {}
        Kind::AtRule(a) => {
            let Some(first) = a.rules.as_ref().and_then(|r| r.first().copied()) else {
                return js_undefined("length");
            };
            return find_mixins(s, cx, first, selector, self_, filter);
        }
        _ => return js_type_error("context.frames[i].find is not a function"),
    }
    let self_ = self_.unwrap_or(frame);
    let key = to_css_plain(&mut s.t, selector)?;
    if let Some(cached) =
        s.t.ruleset(frame)
            .lookups
            .as_ref()
            .and_then(|l| l.get(&key))
    {
        return Ok(cached.clone());
    }
    let mut found: Vec<MatchRef> = Vec::new();
    let rules = s.t.ruleset(frame).rules.clone();
    if let Some(rules) = rules {
        for rule in rules {
            if !s.t.is_ruleset(rule) || rule == self_ {
                continue;
            }
            let others = s.t.ruleset(rule).selectors.clone().unwrap_or_default();
            for other in others {
                let matched = selector_match(s, selector, other)?;
                if matched == 0 {
                    continue;
                }
                let elements = s.t.selector(selector).elements.clone();
                if elements.len() > matched {
                    if !filter || match_args(s, cx, rule, None)? {
                        let sub = s.t.selector_of(elements[matched..].to_vec());
                        let nested = find_mixins(s, cx, rule, sub, Some(self_), filter)?;
                        for mixin in &nested {
                            mixin.borrow_mut().path.push(rule);
                        }
                        found.extend(nested);
                    }
                } else {
                    found.push(Rc::new(RefCell::new(MixinMatch {
                        rule,
                        path: Vec::new(),
                    })));
                }
                break;
            }
        }
    }
    s.t.ruleset_mut(frame)
        .lookups
        .get_or_insert_with(FxHashMap::default)
        .insert(key, found.clone());
    Ok(found)
}

// Mixins.

/// `matchArgs` of a ruleset or a mixin definition.
pub(crate) fn match_args(
    s: &mut Session<'_>,
    cx: &mut Context,
    rule: Id,
    args: Option<&[MixinArg]>,
) -> R<bool> {
    let Some(mixin) = s.t.ruleset(rule).mixin.clone() else {
        return Ok(args.is_none_or(|a| a.is_empty()));
    };
    let params = &mixin.params;
    if params.is_empty() {
        return Ok(args.is_none_or(|a| a.is_empty()));
    }
    let mut matched: Vec<Option<MixinArg>> = vec![None; params.len()];
    let mut positional_args: Vec<MixinArg> = Vec::new();
    if let Some(args) = args {
        for arg in args {
            let Some(name) = &arg.name else {
                positional_args.push(arg.clone());
                continue;
            };
            let mut param_index = 0;
            while param_index < params.len()
                && (params[param_index].name.as_ref() != Some(name)
                    || matched[param_index].is_some())
            {
                param_index += 1;
            }
            if param_index == params.len() {
                return Ok(false);
            }
            matched[param_index] = Some(arg.clone());
        }
    }
    let mut positional_index = 0;
    for i in 0..params.len() {
        if matched[i].is_some() {
            continue;
        }
        if params[i].variadic {
            positional_index = positional_args.len();
            continue;
        }
        if positional_index < positional_args.len() {
            matched[i] = Some(positional_args[positional_index].clone());
            positional_index += 1;
        } else if params[i].name.is_none() || params[i].value.is_none() {
            return Ok(false);
        }
    }
    if positional_index < positional_args.len() {
        return Ok(false);
    }
    // check patterns
    for i in 0..params.len() {
        if params[i].name.is_none() && !params[i].variadic {
            let arg = matched[i]
                .as_ref()
                .and_then(|m| m.value)
                .ok_or_else(|| internal("a pattern argument"))?;
            let a = eval(s, cx, arg)?;
            let a = to_css_plain(&mut s.t, a)?;
            let param = params[i].value.ok_or_else(|| internal("a pattern"))?;
            let b = eval(s, cx, param)?;
            let b = to_css_plain(&mut s.t, b)?;
            if a != b {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// `matchCondition` of a ruleset or a mixin definition.
pub(crate) fn match_condition(
    s: &mut Session<'_>,
    cx: &mut Context,
    rule: Id,
    args: Option<&[MixinArg]>,
) -> R<bool> {
    let r = s.t.ruleset(rule).clone();
    let Some(mixin) = &r.mixin else {
        let Some(&last) = r.selectors.as_ref().and_then(|s| s.last()) else {
            return js_type_error("Null check operator used on a null value");
        };
        let sel = s.t.selector(last).clone();
        if !sel.evald_condition {
            return Ok(false);
        }
        let Some(condition) = sel.condition else {
            return Ok(true);
        };
        let mut inner = Context::eval_from(cx, cx.frames.clone());
        let v = eval(s, &mut inner, condition)?;
        return Ok(s.t.truthy(v));
    };
    let Some(condition) = mixin.condition else {
        return Ok(true);
    };
    let frames = mixin.frames.clone();
    let mixin_frames = match &frames {
        None => cx.frames.clone(),
        Some(f) => f.iter().chain(cx.frames.iter()).copied().collect(),
    };
    let mut mixin_env = Context::eval_from(cx, mixin_frames);
    let params_frame = eval_params(s, cx, rule, &mut mixin_env, args, &mut Vec::new())?;
    let mut all = vec![params_frame];
    if let Some(f) = &frames {
        all.extend(f.iter().copied());
    }
    all.extend(cx.frames.iter().copied());
    let mut inner = Context::eval_from(cx, all);
    let v = eval(s, &mut inner, condition)?;
    Ok(s.t.truthy(v))
}

/// `MixinDefinition._evalParams`.
fn eval_params(
    s: &mut Session<'_>,
    cx: &mut Context,
    rule: Id,
    mixin_env: &mut Context,
    args: Option<&[MixinArg]>,
    evald_arguments: &mut Vec<Option<Id>>,
) -> R<Id> {
    let mixin =
        s.t.ruleset(rule)
            .mixin
            .clone()
            .ok_or_else(|| internal("a mixin"))?;
    let params = &mixin.params;
    let frame = s.t.ruleset_new(None, None, false);
    let mut args_length = 0;
    fn set_argument(evald: &mut Vec<Option<Id>>, i: usize, value: Id) {
        while evald.len() <= i {
            evald.push(None);
        }
        evald[i] = Some(value);
    }
    fn has_argument(evald: &[Option<Id>], i: usize) -> bool {
        i < evald.len() && evald[i].is_some()
    }
    if let Some(&first) = mixin_env.frames.first()
        && s.t.has_registry(first)
    {
        s.t.ruleset_mut(frame).registry = true;
    }
    let mut env_frames = vec![frame];
    env_frames.extend(mixin_env.frames.iter().copied());
    let mut mixin_env = Context::eval_from(mixin_env, env_frames);
    let mut args: Option<Vec<MixinArg>> = args.map(<[MixinArg]>::to_vec);
    if let Some(list) = &mut args {
        args_length = list.len();
        let mut i = 0;
        while i < list.len() {
            let arg = list[i].clone();
            let Some(name) = &arg.name else {
                i += 1;
                continue;
            };
            let mut is_named_found = false;
            for (j, param) in params.iter().enumerate() {
                if !has_argument(evald_arguments, j) && param.name.as_ref() == Some(name) {
                    let value = arg.value.ok_or_else(|| internal("a named argument"))?;
                    let evald = eval(s, cx, value)?;
                    set_argument(evald_arguments, j, evald);
                    let evald = eval(s, cx, value)?;
                    let declaration = s.t.simple_declaration(name, evald);
                    prepend_rule(s, frame, declaration);
                    is_named_found = true;
                    break;
                }
            }
            if !is_named_found {
                return Err(LessError::typed(
                    "Runtime",
                    format!("Named argument for {} {name} not found", mixin.name),
                )
                .into());
            }
            list.remove(i);
        }
    }
    // As upstream, the count is that of before the named arguments were taken.
    let rest =
        |s: &mut Session<'_>, cx: &mut Context, args: &Option<Vec<MixinArg>>, i: usize| -> R<Id> {
            match args.as_ref().and_then(|a| a.get(i)) {
                Some(arg) => {
                    let value = arg.value.ok_or_else(|| internal("an argument"))?;
                    eval(s, cx, value)
                }
                None => js_undefined("value"),
            }
        };
    let mut arg_index = 0;
    for (i, param) in params.iter().enumerate() {
        if has_argument(evald_arguments, i) {
            continue;
        }
        let arg = args.as_ref().and_then(|a| a.get(arg_index)).cloned();
        if let Some(name) = &param.name {
            if param.variadic {
                let mut varargs = Vec::new();
                for j in arg_index..args_length {
                    varargs.push(rest(s, cx, &args, j)?);
                }
                let expression = s.t.expression(varargs, None);
                let value = eval(s, cx, expression)?;
                let declaration = s.t.simple_declaration(name, value);
                prepend_rule(s, frame, declaration);
            } else {
                let value = match arg.and_then(|a| a.value) {
                    Some(v) if s.t.is_node_array(v) => {
                        // This was a mixin call, pass in a detached ruleset of it's eval'd rules
                        let Kind::NodeArray(nodes) = s.t.n(v).kind.clone() else {
                            unreachable!()
                        };
                        let ruleset = s.t.ruleset_new(None, Some(nodes), false);
                        s.t.detached_ruleset(Some(ruleset), None)
                    }
                    Some(v) => eval(s, cx, v)?,
                    None => match param.value {
                        Some(default) => {
                            let value = eval(s, &mut mixin_env, default)?;
                            reset_cache(s, frame);
                            value
                        }
                        None => {
                            return Err(LessError::typed(
                                "Runtime",
                                format!(
                                    "wrong number of arguments for {} ({args_length} for {})",
                                    mixin.name,
                                    params.len()
                                ),
                            )
                            .into());
                        }
                    },
                };
                let declaration = s.t.simple_declaration(name, value);
                prepend_rule(s, frame, declaration);
                set_argument(evald_arguments, i, value);
            }
        }
        if param.variadic && args.is_some() {
            for j in arg_index..args_length {
                let value = rest(s, cx, &args, j)?;
                set_argument(evald_arguments, j, value);
            }
        }
        arg_index += 1;
    }
    Ok(frame)
}

/// `MixinDefinition.eval`.
pub(crate) fn mixin_definition_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let r = s.t.ruleset(id).clone();
    let m = r.mixin.as_ref().ok_or_else(|| internal("a mixin"))?;
    let frames = m.frames.clone().unwrap_or_else(|| cx.frames.clone());
    Ok(s.t.mixin_definition(
        Some(&m.name),
        m.params.clone(),
        r.rules.clone(),
        m.condition,
        m.variadic,
        Some(frames),
        m.body,
    ))
}

/// `MixinDefinition.evalCall`.
fn eval_call(
    s: &mut Session<'_>,
    cx: &mut Context,
    id: Id,
    args: &[MixinArg],
    important: bool,
) -> R<Id> {
    let r = s.t.ruleset(id).clone();
    let m = r.mixin.as_ref().ok_or_else(|| internal("a mixin"))?;
    let mut arguments: Vec<Option<Id>> = Vec::new();
    let mixin_frames: Vec<Id> = match &m.frames {
        None => cx.frames.clone(),
        Some(f) => f.iter().chain(cx.frames.iter()).copied().collect(),
    };
    let mut env = Context::eval_from(cx, mixin_frames.clone());
    let frame = eval_params(s, cx, id, &mut env, Some(args), &mut arguments)?;
    let mut nodes = Vec::with_capacity(arguments.len());
    for a in arguments {
        nodes.push(match a {
            Some(a) => a,
            None => s.t.hole(),
        });
    }
    let expression = s.t.expression(nodes, None);
    let value = eval(s, cx, expression)?;
    let declaration = s.t.simple_declaration("@arguments", value);
    prepend_rule(s, frame, declaration);
    let Some(rules) = r.rules.clone() else {
        return js_type_error("Null check operator used on a null value");
    };
    let ruleset = s.t.ruleset_new(None, Some(rules), false);
    s.t.ruleset_mut(ruleset).original_ruleset = Some(id);
    let mut all = vec![id, frame];
    all.extend(mixin_frames);
    let mut inner = Context::eval_from(cx, all);
    let result = eval(s, &mut inner, ruleset)?;
    if important {
        make_important(&mut s.t, result)
    } else {
        Ok(result)
    }
}

const DEF_FALSE_EITHER_CASE: i32 = -1;
const DEF_NONE: i32 = 0;
const DEF_TRUE: i32 = 1;
const DEF_FALSE: i32 = 2;

/// `MixinCall._calcDefGroup`.
fn calc_def_group(
    s: &mut Session<'_>,
    cx: &mut Context,
    mixin: Id,
    mixin_path: &[Id],
    args: &[MixinArg],
) -> R<i32> {
    let mut matches = |s: &mut Session<'_>, is_default: bool| -> R<bool> {
        s.t.default_func.value = Some(is_default);
        for &namespace in mixin_path {
            if !match_condition(s, cx, namespace, None)? {
                return Ok(false);
            }
        }
        match_condition(s, cx, mixin, Some(args))
    };
    let when_not = matches(s, false)?;
    let when_default = matches(s, true)?;
    if !when_not && !when_default {
        return Ok(DEF_FALSE_EITHER_CASE);
    }
    if when_not == when_default {
        return Ok(DEF_NONE);
    }
    Ok(if when_default { DEF_TRUE } else { DEF_FALSE })
}

fn is_recursive(s: &Session<'_>, cx: &Context, mixin: Id) -> bool {
    cx.frames.iter().any(|&frame| {
        let target = match &s.t.n(frame).kind {
            Kind::Ruleset(r) => r.original_ruleset.unwrap_or(frame),
            _ => frame,
        };
        target == mixin
    })
}

fn format_call(s: &mut Session<'_>, selector: Id, args: &[MixinArg]) -> R<String> {
    let mut list = Vec::with_capacity(args.len());
    for arg in args {
        let name = arg.name.as_ref().map_or(String::new(), |n| format!("{n}:"));
        let value = match arg.value {
            Some(v) if s.t.is_node_array(v) => "???".to_string(),
            Some(v) => to_css_plain(&mut s.t, v)?,
            None => return js_type_error("Null check operator used on a null value"),
        };
        list.push(format!("{name}{value}"));
    }
    let selector = to_css_plain(&mut s.t, selector)?;
    Ok(format!(
        "{}({})",
        super::js::dart_trim(&selector),
        list.join(", ")
    ))
}

/// `MixinCall.eval`.
pub(crate) fn mixin_call_eval(s: &mut Session<'_>, cx: &mut Context, id: Id) -> R<Id> {
    let Kind::MixinCall(call) = s.t.n(id).kind.clone() else {
        unreachable!()
    };
    let selector = selector_eval(s, cx, call.selector)?;
    if let Kind::MixinCall(c) = &mut s.t.m(id).kind {
        c.selector = selector;
    }
    let index = s.t.index(id);
    let filename = s.t.filename(id);
    let mut args: Vec<MixinArg> = Vec::new();
    for arg in &call.arguments {
        let value = arg.value.ok_or_else(|| internal("an argument"))?;
        let value = eval(s, cx, value)?;
        let items = s.t.n(value).value.clone();
        if let (true, Val::List(items)) = (arg.expand, &items) {
            for &item in items {
                args.push(MixinArg {
                    value: Some(item),
                    ..MixinArg::default()
                });
            }
        } else if s.t.is_expression(value) && matches!(&items, Val::List(l) if l.is_empty()) {
            // an unset variadic holds no captured args; omit it
        } else {
            args.push(MixinArg {
                name: arg.name.clone(),
                value: Some(value),
                ..MixinArg::default()
            });
        }
    }
    let mut rules: Vec<Id> = Vec::new();
    let mut matched = false;
    let mut is_one_found = false;
    let mut candidates: Vec<(Id, i32)> = Vec::new();
    let frames = cx.frames.clone();
    for frame in frames {
        let mixins = find_mixins(s, cx, frame, selector, None, true)?;
        if mixins.is_empty() {
            continue;
        }
        is_one_found = true;
        // At first we evaluate each guard *twice* (with `default() == true`
        // and `default() == false`), then we make a final decision.
        for found in &mixins {
            let (mixin, path) = {
                let f = found.borrow();
                (f.rule, f.path.clone())
            };
            if s.t.ruleset(mixin).mixin.is_none() && is_recursive(s, cx, mixin) {
                continue;
            }
            if match_args(s, cx, mixin, Some(&args))? {
                let group = calc_def_group(s, cx, mixin, &path, &args)?;
                if group != DEF_FALSE_EITHER_CASE {
                    candidates.push((mixin, group));
                }
                matched = true;
            }
        }
        s.t.default_func.reset();
        let mut count = [0usize; 3];
        for &(_, group) in &candidates {
            count[group as usize] += 1;
        }
        let default_result;
        if count[DEF_NONE as usize] > 0 {
            default_result = DEF_FALSE;
        } else {
            default_result = DEF_TRUE;
            if count[DEF_TRUE as usize] + count[DEF_FALSE as usize] > 1 {
                let text = format_call(s, selector, &args)?;
                return Err(LessError::typed(
                    "Runtime",
                    format!("Ambiguous use of `default()` found when matching for `{text}`"),
                )
                .at(Some(index), filename)
                .into());
            }
        }
        for &(mixin, group) in &candidates.clone() {
            if group != DEF_NONE && group != default_result {
                continue;
            }
            let result = (|| -> R<Vec<Id>> {
                let definition = if s.t.ruleset(mixin).mixin.is_some() {
                    mixin
                } else {
                    let original = s.t.ruleset(mixin).original_ruleset.unwrap_or(mixin);
                    let mixin_rules = s.t.ruleset(mixin).rules.clone();
                    let definition = s.t.mixin_definition(
                        Some(""),
                        Vec::new(),
                        mixin_rules,
                        None,
                        false,
                        None,
                        None,
                    );
                    s.t.copy_visibility(definition, original);
                    s.t.ruleset_mut(definition).original_ruleset = Some(original);
                    definition
                };
                let result = eval_call(s, cx, definition, &args, call.important)?;
                let Some(new_rules) = s.t.ruleset(result).rules.clone() else {
                    return js_type_error("Null check operator used on a null value");
                };
                if s.t.blocks_visibility(id) {
                    for &rule in &new_rules {
                        s.t.add_visibility_block(rule);
                    }
                }
                Ok(new_rules)
            })();
            match result {
                Ok(new_rules) => rules.extend(new_rules),
                Err(Fail::Less(e)) => {
                    // Upstream copies the fields of the error, and with them
                    // it loses the line of the inner one.
                    let mut out =
                        LessError::new(e.message.clone()).at(Some(index), filename.clone());
                    out.type_ = e.type_.clone();
                    out.has_location = e.has_location;
                    return Err(out.into());
                }
                Err(other) => return Err(other),
            }
        }
        if matched {
            return Ok(s.t.node_array(rules));
        }
    }
    if is_one_found {
        let text = format_call(s, selector, &args)?;
        Err(LessError::typed(
            "Runtime",
            format!("No matching definition was found for `{text}`"),
        )
        .at(Some(index), filename)
        .into())
    } else {
        let text = to_css_plain(&mut s.t, selector)?;
        Err(LessError::typed(
            "Name",
            format!("{} is undefined", super::js::dart_trim(&text)),
        )
        .at(Some(index), filename)
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixin_names_split() {
        assert_eq!(split_mixin_name(".a.b"), vec![".a", ".b"]);
        assert_eq!(split_mixin_name("#ns > .m"), vec!["#ns", ".m"]);
        assert_eq!(split_mixin_name(".a\\:b"), vec![".a\\:b"]);
    }
}
