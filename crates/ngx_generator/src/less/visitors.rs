//! The visitors (port of `visitors/*.dart`, `transform_tree.dart` and of the
//! `accept` methods of the nodes), and the joining of selectors of
//! `tree/ruleset.dart`.

use rustc_hash::FxHashSet;

use super::context::Context;
use super::error::LessError;
use super::eval::merge_rules;
use super::gen_css::{to_css, to_css_plain};
use super::tree::{Id, Kind, MixinArg, NodeType, Val};
use super::{Fail, R, Session, js_undefined};

fn internal(what: &str) -> Fail {
    Fail::Refused(format!(
        "a state the Less compiler does not expect ({what})"
    ))
}

/// What the nodes ask a visitor for in `accept` (upstream's `TreeVisitor`).
pub(crate) trait TreeVisitor {
    fn visit(&mut self, s: &mut Session<'_>, node: Option<Id>) -> R<Option<Id>>;
    /// The visited list, or `None` when it is unchanged (a visitor that does
    /// not replace nodes returns the same list upstream).
    fn visit_array(&mut self, s: &mut Session<'_>, nodes: &[Id]) -> R<Option<Vec<Id>>>;
    fn visit_args(&mut self, s: &mut Session<'_>, args: &[MixinArg]) -> R<()> {
        for arg in args {
            self.visit(s, arg.value)?;
        }
        Ok(())
    }
    /// The paths of the ruleset `ruleset`.
    fn visit_paths(&mut self, _s: &mut Session<'_>, _ruleset: Id) -> R<()> {
        Ok(())
    }
}

/// The visitors of upstream's `Visitor` class: `enter` and `leave`.
pub(crate) trait Visitor {
    const REPLACING: bool;
    /// `visitDeeper`.
    fn deeper(&mut self) -> &mut bool;
    fn enter(&mut self, s: &mut Session<'_>, node: Id) -> R<Option<Id>>;
    fn leave(&mut self, _s: &mut Session<'_>, _node: Option<Id>, _type: NodeType) -> R<()> {
        Ok(())
    }
}

/// `Visitor.visit`.
fn base_visit<V: Visitor + TreeVisitor>(
    v: &mut V,
    s: &mut Session<'_>,
    node: Option<Id>,
) -> R<Option<Id>> {
    let Some(node) = node else {
        return Ok(None);
    };
    if matches!(s.t.n(node).kind, Kind::Hole) {
        return Ok(None);
    }
    let node_type = s.t.node_type(node);
    if node_type == NodeType::Node {
        return Ok(Some(node));
    }
    *v.deeper() = true;
    let entered = v.enter(s, node)?;
    let result = if V::REPLACING { entered } else { Some(node) };
    if *v.deeper()
        && let Some(result) = result
    {
        if let Kind::NodeArray(children) = s.t.n(result).kind.clone() {
            for child in children {
                accept(s, child, v)?;
            }
        } else {
            accept(s, result, v)?;
        }
    }
    v.leave(s, result, node_type)?;
    Ok(result)
}

/// `Visitor.visitArray`.
fn base_visit_array<V: Visitor + TreeVisitor>(
    v: &mut V,
    s: &mut Session<'_>,
    nodes: &[Id],
) -> R<Option<Vec<Id>>> {
    if !V::REPLACING {
        for &node in nodes {
            v.visit(s, Some(node))?;
        }
        return Ok(None);
    }
    let mut out = Vec::with_capacity(nodes.len());
    for &node in nodes {
        if let Some(result) = v.visit(s, Some(node))? {
            flatten(s, result, &mut out);
        }
    }
    Ok(Some(out))
}

fn flatten(s: &Session<'_>, node: Id, out: &mut Vec<Id>) {
    if let Kind::NodeArray(nodes) = &s.t.n(node).kind {
        for &n in nodes {
            flatten(s, n, out);
        }
    } else {
        out.push(node);
    }
}

macro_rules! base_tree_visitor {
    ($t:ty) => {
        impl TreeVisitor for $t {
            fn visit(&mut self, s: &mut Session<'_>, node: Option<Id>) -> R<Option<Id>> {
                base_visit(self, s, node)
            }
            fn visit_array(&mut self, s: &mut Session<'_>, nodes: &[Id]) -> R<Option<Vec<Id>>> {
                base_visit_array(self, s, nodes)
            }
        }
    };
}

fn opt(value: Option<Id>) -> Val {
    value.map_or(Val::Null, Val::Node)
}

/// `accept` of a node: its children visited.
/// What `accept` visits in a node, taken from it without cloning the rest.
enum Visit {
    Nothing,
    Detached(Option<Id>),
    Element(Id, Option<Id>),
    List(Vec<Id>),
    Extend(Id),
    Query(Option<Id>, Option<Id>, Option<Id>),
    Condition(Id, Id),
    Operation(Vec<Id>),
    Call(Vec<Id>),
    Nestable(Option<Id>, Option<Vec<Id>>),
    AtRule(Option<Vec<Id>>, Option<Vec<Id>>, Option<Id>),
    Import(Option<Id>, Option<Id>, Option<Id>),
    Selector(Vec<Id>, Option<Vec<Id>>, Option<Id>),
    Mixin(Vec<MixinArg>, Option<Vec<Id>>, Option<Id>),
    Ruleset(bool, Option<Vec<Id>>, Option<Vec<Id>>),
    MixinCall(Id, Vec<MixinArg>),
    Value(Id),
}

fn what_to_visit(s: &Session<'_>, id: Id) -> Visit {
    let node = s.t.n(id);
    match &node.kind {
        Kind::NodeArray(_) | Kind::Hole | Kind::Dimension { .. } => Visit::Nothing,
        Kind::DetachedRuleset { ruleset, .. } => Visit::Detached(*ruleset),
        Kind::Element { combinator, .. } => Visit::Element(*combinator, node.value.node()),
        Kind::Expression { .. } | Kind::Value => Visit::List(node.value.list_cloned()),
        Kind::Extend(e) => Visit::Extend(e.selector),
        Kind::QueryInParens(q) => Visit::Query(q.lvalue, q.mvalue, q.rvalue),
        Kind::Condition { lvalue, rvalue, .. } => Visit::Condition(*lvalue, *rvalue),
        Kind::Operation { operands, .. } => Visit::Operation(operands.clone()),
        Kind::Call { args, .. } => args.clone().map_or(Visit::Nothing, Visit::Call),
        Kind::AtRule(a) if a.nestable.is_some() => Visit::Nestable(a.features, a.rules.clone()),
        Kind::AtRule(a) => Visit::AtRule(
            a.rules.clone(),
            if a.rules.is_none() {
                a.declarations.clone()
            } else {
                None
            },
            node.value.node(),
        ),
        Kind::Import(i) => Visit::Import(
            i.features,
            i.path,
            match i.root {
                super::tree::ImportRoot::Node(root) if !i.options.inline => Some(root),
                _ => None,
            },
        ),
        Kind::Selector(sel) => {
            Visit::Selector(sel.elements.clone(), sel.extend_list.clone(), sel.condition)
        }
        Kind::Ruleset(r) => match &r.mixin {
            Some(m) => Visit::Mixin(m.params.clone(), r.rules.clone(), m.condition),
            None => Visit::Ruleset(
                r.paths.is_some(),
                if r.paths.is_none() {
                    r.selectors.clone()
                } else {
                    None
                },
                r.rules.clone().filter(|rules| !rules.is_empty()),
            ),
        },
        Kind::MixinCall(call) => Visit::MixinCall(call.selector, call.arguments.clone()),
        _ => node.value.node().map_or(Visit::Nothing, Visit::Value),
    }
}

/// `accept` of a node: its children visited.
pub(crate) fn accept<V: TreeVisitor + ?Sized>(s: &mut Session<'_>, id: Id, v: &mut V) -> R<()> {
    match what_to_visit(s, id) {
        Visit::Nothing => {}
        Visit::Detached(ruleset) => {
            let r = v.visit(s, ruleset)?;
            if let Kind::DetachedRuleset { ruleset, .. } = &mut s.t.m(id).kind {
                *ruleset = r;
            }
        }
        Visit::Element(combinator, value) => {
            let c = v.visit(s, Some(combinator))?;
            if let (Some(c), Kind::Element { combinator, .. }) = (c, &mut s.t.m(id).kind) {
                *combinator = c;
            }
            if let Some(value) = value {
                let r = v.visit(s, Some(value))?;
                s.t.m(id).value = opt(r);
            }
        }
        Visit::List(nodes) => {
            if let Some(out) = v.visit_array(s, &nodes)? {
                s.t.m(id).value = Val::List(out);
            }
        }
        Visit::Extend(selector) => {
            if let Some(r) = v.visit(s, Some(selector))? {
                s.t.extend_mut(id).selector = r;
            }
        }
        Visit::Query(lvalue, mvalue, rvalue) => {
            let l = v.visit(s, lvalue)?;
            let m = v.visit(s, mvalue)?;
            let r = if rvalue.is_some() {
                Some(v.visit(s, rvalue)?)
            } else {
                None
            };
            if let Kind::QueryInParens(q) = &mut s.t.m(id).kind {
                q.lvalue = l;
                q.mvalue = m;
                if let Some(r) = r {
                    q.rvalue = r;
                }
            }
        }
        Visit::Condition(lvalue, rvalue) => {
            let l = v.visit(s, Some(lvalue))?;
            let r = v.visit(s, Some(rvalue))?;
            if let Kind::Condition { lvalue, rvalue, .. } = &mut s.t.m(id).kind {
                if let Some(l) = l {
                    *lvalue = l;
                }
                if let Some(r) = r {
                    *rvalue = r;
                }
            }
        }
        Visit::Operation(operands) => {
            if let Some(out) = v.visit_array(s, &operands)?
                && let Kind::Operation { operands, .. } = &mut s.t.m(id).kind
            {
                *operands = out;
            }
        }
        Visit::Call(args) => {
            if let Some(out) = v.visit_array(s, &args)?
                && let Kind::Call { args, .. } = &mut s.t.m(id).kind
            {
                *args = Some(out);
            }
        }
        Visit::Nestable(features, rules) => {
            if features.is_some() {
                let f = v.visit(s, features)?;
                s.t.at_rule_mut(id).features = f;
            }
            if let Some(rules) = &rules
                && let Some(out) = v.visit_array(s, rules)?
            {
                s.t.at_rule_mut(id).rules = Some(out);
            }
        }
        Visit::AtRule(rules, declarations, value) => {
            if let Some(rules) = &rules {
                if let Some(out) = v.visit_array(s, rules)? {
                    s.t.at_rule_mut(id).rules = Some(out);
                }
            } else if let Some(declarations) = &declarations
                && let Some(out) = v.visit_array(s, declarations)?
            {
                s.t.at_rule_mut(id).declarations = Some(out);
            }
            if let Some(value) = value {
                let r = v.visit(s, Some(value))?;
                s.t.m(id).value = opt(r);
            }
        }
        Visit::Import(features, path, root) => {
            if features.is_some() {
                let f = v.visit(s, features)?;
                s.t.import_mut(id).features = f;
            }
            let p = v.visit(s, path)?;
            s.t.import_mut(id).path = p;
            if let Some(root) = root {
                let r = v.visit(s, Some(root))?;
                s.t.import_mut(id).root = match r {
                    Some(r) => super::tree::ImportRoot::Node(r),
                    None => super::tree::ImportRoot::None,
                };
            }
        }
        Visit::Selector(elements, extend_list, condition) => {
            if let Some(out) = v.visit_array(s, &elements)? {
                s.t.selector_mut(id).elements = out;
            }
            if let Some(list) = &extend_list
                && let Some(out) = v.visit_array(s, list)?
            {
                s.t.selector_mut(id).extend_list = Some(out);
            }
            if condition.is_some() {
                let c = v.visit(s, condition)?;
                s.t.selector_mut(id).condition = c;
            }
        }
        Visit::Mixin(params, rules, condition) => {
            if !params.is_empty() {
                v.visit_args(s, &params)?;
            }
            if let Some(rules) = &rules
                && let Some(out) = v.visit_array(s, rules)?
            {
                s.t.ruleset_mut(id).rules = Some(out);
            }
            if condition.is_some() {
                let c = v.visit(s, condition)?;
                if let Some(m) = &mut s.t.ruleset_mut(id).mixin {
                    m.condition = c;
                }
            }
        }
        Visit::Ruleset(has_paths, selectors, rules) => {
            if has_paths {
                v.visit_paths(s, id)?;
            } else if let Some(selectors) = &selectors
                && let Some(out) = v.visit_array(s, selectors)?
            {
                s.t.ruleset_mut(id).selectors = Some(out);
            }
            // Upstream reads the rules after the paths and selectors.
            let rules = if has_paths || selectors.is_some() {
                s.t.ruleset(id)
                    .rules
                    .clone()
                    .filter(|rules| !rules.is_empty())
            } else {
                rules
            };
            if let Some(rules) = &rules
                && let Some(out) = v.visit_array(s, rules)?
            {
                s.t.ruleset_mut(id).rules = Some(out);
            }
        }
        Visit::MixinCall(selector, arguments) => {
            if let Some(r) = v.visit(s, Some(selector))?
                && let Kind::MixinCall(c) = &mut s.t.m(id).kind
            {
                c.selector = r;
            }
            if !arguments.is_empty() {
                v.visit_args(s, &arguments)?;
            }
        }
        Visit::Value(value) => {
            let r = v.visit(s, Some(value))?;
            s.t.m(id).value = opt(r);
        }
    }
    Ok(())
}

/// `transformTree`: the evaluated tree, joined, made visible, extended and
/// cleaned for the output.
pub(crate) fn transform_tree(s: &mut Session<'_>, root: Id, cx: &mut Context) -> R<Id> {
    let evald = super::eval::eval(s, cx, root)?;
    let mut join = JoinSelectorVisitor {
        deeper: true,
        contexts: vec![Vec::new()],
    };
    join.visit(s, Some(evald))?;
    let mut visibility = SetTreeVisibilityVisitor { visible: true };
    visibility.visit(s, Some(evald))?;
    extend::run(s, evald)?;
    let mut to_css = ToCssVisitor {
        deeper: true,
        cx: Context {
            compress: cx.compress,
            ..Context::new()
        },
        charset: false,
    };
    to_css.visit(s, Some(evald))?;
    Ok(evald)
}

// Joining selectors.

struct JoinSelectorVisitor {
    deeper: bool,
    contexts: Vec<Vec<Vec<Id>>>,
}

base_tree_visitor!(JoinSelectorVisitor);

impl Visitor for JoinSelectorVisitor {
    const REPLACING: bool = false;

    fn deeper(&mut self) -> &mut bool {
        &mut self.deeper
    }

    fn enter(&mut self, s: &mut Session<'_>, node: Id) -> R<Option<Id>> {
        match s.t.node_type(node) {
            NodeType::Declaration | NodeType::MixinDefinition => self.deeper = false,
            NodeType::Ruleset => self.visit_ruleset(s, node)?,
            NodeType::Media => {
                let block =
                    s.t.at_rule(node)
                        .rules
                        .as_ref()
                        .and_then(|r| r.first().copied());
                let is_root = self.contexts.last().is_none_or(Vec::is_empty);
                if let Some(block) = block
                    && let Kind::Ruleset(r) = &mut s.t.m(block).kind
                {
                    r.root = Some(is_root);
                }
            }
            NodeType::AtRule => {
                let a = s.t.at_rule(node);
                if a.declarations.as_ref().is_none_or(Vec::is_empty)
                    && let Some(&block) = a.rules.as_ref().and_then(|r| r.first())
                {
                    let root = a.is_rooted || self.contexts.last().is_none_or(Vec::is_empty);
                    if let Kind::Ruleset(r) = &mut s.t.m(block).kind {
                        r.root = Some(root);
                    }
                }
            }
            _ => {}
        }
        Ok(Some(node))
    }

    fn leave(&mut self, _s: &mut Session<'_>, _node: Option<Id>, node_type: NodeType) -> R<()> {
        if node_type == NodeType::Ruleset {
            self.contexts.pop();
        }
        Ok(())
    }
}

impl JoinSelectorVisitor {
    fn visit_ruleset(&mut self, s: &mut Session<'_>, ruleset: Id) -> R<()> {
        let context = self.contexts.last().cloned().unwrap_or_default();
        self.contexts.push(Vec::new());
        if s.t.ruleset(ruleset).root == Some(true) {
            return Ok(());
        }
        let mut paths: Vec<Vec<Id>> = Vec::new();
        let mut selectors = s.t.ruleset(ruleset).selectors.clone();
        if let Some(list) = &selectors {
            let output: Vec<Id> = list
                .iter()
                .copied()
                .filter(|&sel| s.t.selector(sel).evald_condition)
                .collect();
            if output.is_empty() {
                selectors = None;
                s.t.ruleset_mut(ruleset).selectors = None;
            } else {
                s.t.ruleset_mut(ruleset).selectors = Some(output.clone());
                for &selector in &output {
                    join_selector(s, &mut paths, &context, selector)?;
                }
                selectors = Some(output);
            }
        }
        if selectors.is_none() {
            s.t.ruleset_mut(ruleset).rules = None;
        }
        if let Some(last) = self.contexts.last_mut() {
            *last = paths.clone();
        }
        s.t.ruleset_mut(ruleset).paths = Some(paths);
        Ok(())
    }
}

fn join_selector(
    s: &mut Session<'_>,
    paths: &mut Vec<Vec<Id>>,
    context: &[Vec<Id>],
    selector: Id,
) -> R<()> {
    let mut new_paths: Vec<Vec<Id>> = Vec::new();
    let had_parent_selector = replace_parent_selector(s, &mut new_paths, context, selector)?;
    if !had_parent_selector {
        new_paths = if context.is_empty() {
            vec![vec![selector]]
        } else {
            let mut out = Vec::new();
            for path in context {
                let mut joined = Vec::new();
                for &from in path {
                    let sel = s.t.selector(from).clone();
                    let derived = s.t.create_derived(
                        from,
                        sel.elements,
                        sel.extend_list,
                        Some(sel.evald_condition),
                    );
                    s.t.copy_visibility(derived, selector);
                    joined.push(derived);
                }
                joined.push(selector);
                out.push(joined);
            }
            out
        };
    }
    paths.extend(new_paths);
    Ok(())
}

/// `Ruleset._elementLike`.
fn element_like(s: &mut Session<'_>, combinator: Id, value: Val, original: Id) -> Id {
    let is_variable = matches!(
        s.t.n(original).kind,
        Kind::Element {
            is_variable: true,
            ..
        }
    );
    let (index, info) = (
        s.t.n(original).own_index,
        s.t.n(original).own_file_info.clone(),
    );
    s.t.element(combinator, value, is_variable, index, info)
}

fn create_parenthesis(s: &mut Session<'_>, elements_to_pak: &[Id], original: Id) -> R<Id> {
    if elements_to_pak.is_empty() {
        return js_undefined("toCSS");
    }
    let mut elements = Vec::with_capacity(elements_to_pak.len());
    for &element in elements_to_pak {
        let combinator = s.t.combinator(None);
        elements.push(element_like(s, combinator, Val::Node(element), original));
    }
    let selector = s.t.selector_of(elements);
    Ok(s.t.paren(selector))
}

fn create_selector(s: &mut Session<'_>, contained: Id, original: Id) -> Id {
    let combinator = s.t.combinator(None);
    let element = element_like(s, combinator, Val::Node(contained), original);
    s.t.selector_of(vec![element])
}

fn add_replacement_into_path(
    s: &mut Session<'_>,
    beginning_path: &[Id],
    add_path: &[Id],
    replaced_element: Id,
    original_selector: Id,
) -> R<Vec<Id>> {
    let mut new_selector_path: Vec<Id> = Vec::new();
    let new_joined_selector = if let Some((&last, rest)) = beginning_path.split_last() {
        new_selector_path = rest.to_vec();
        let elements = s.t.selector(last).elements.clone();
        s.t.create_derived(original_selector, elements, None, None)
    } else {
        s.t.create_derived(original_selector, Vec::new(), None, None)
    };
    if let Some(&first_add) = add_path.first() {
        // so if the & does not have a combinator that is "" or " " then and
        // there is a combinator on the parent, then grab that.
        let mut combinator =
            s.t.element_combinator(replaced_element)
                .ok_or_else(|| internal("an element"))?;
        let add_elements = s.t.selector(first_add).elements.clone();
        let parent_el = *add_elements
            .first()
            .ok_or_else(|| internal("an empty selector"))?;
        let parent_combinator =
            s.t.element_combinator(parent_el)
                .ok_or_else(|| internal("an element"))?;
        let empty = |c: &str| c.is_empty() || c == " ";
        if empty(s.t.text_of(combinator)) && !empty(s.t.text_of(parent_combinator)) {
            combinator = parent_combinator;
        }
        let value = s.t.n(parent_el).value.clone();
        let joined = element_like(s, combinator, value, replaced_element);
        let sel = s.t.selector_mut(new_joined_selector);
        sel.elements.push(joined);
        sel.elements.extend(add_elements.iter().skip(1).copied());
    }
    // now add the joined selector - but only if it is not empty
    if !s.t.selector(new_joined_selector).elements.is_empty() {
        new_selector_path.push(new_joined_selector);
    }
    // put together the parent selectors after the join (e.g. the rest of the parent)
    for &selector in add_path.iter().skip(1) {
        let elements = s.t.selector(selector).elements.clone();
        new_selector_path.push(s.t.create_derived(selector, elements, Some(Vec::new()), None));
    }
    Ok(new_selector_path)
}

fn merge_elements_on_to_selectors(
    s: &mut Session<'_>,
    elements: &[Id],
    selectors: &mut Vec<Vec<Id>>,
) {
    if elements.is_empty() {
        return;
    }
    if selectors.is_empty() {
        let selector = s.t.selector_of(elements.to_vec());
        selectors.push(vec![selector]);
        return;
    }
    for sel in selectors.iter_mut() {
        // if the previous thing in sel is a parent this needs to join on to it
        if let Some(&last) = sel.last() {
            let mut all = s.t.selector(last).elements.clone();
            all.extend(elements.iter().copied());
            let derived = s.t.create_derived(last, all, None, None);
            *sel.last_mut().unwrap_or(&mut 0) = derived;
        } else {
            let selector = s.t.selector_of(elements.to_vec());
            sel.push(selector);
        }
    }
}

fn replace_parent_selector(
    s: &mut Session<'_>,
    paths: &mut Vec<Vec<Id>>,
    context: &[Vec<Id>],
    in_selector: Id,
) -> R<bool> {
    let mut had_parent_selector = false;
    // the elements from the current selector so far
    let mut current_elements: Vec<Id> = Vec::new();
    // the current list of new selectors to add to the path.
    let mut new_selectors: Vec<Vec<Id>> = vec![Vec::new()];
    let elements = s.t.selector(in_selector).elements.clone();
    for el in elements {
        let is_element = s.t.is_element(el);
        let value = s.t.n(el).value.clone();
        // non parent reference elements just get added
        if !is_element || value != Val::Str("&".into()) {
            let nested = match value {
                Val::Node(v) if s.t.is_paren(v) => {
                    s.t.value_node(v).filter(|&n| s.t.is_selector(n))
                }
                _ => None,
            };
            let (true, Some(nested)) = (is_element, nested) else {
                current_elements.push(el);
                continue;
            };
            // merge the current list of non parent selector elements on to
            // the current list of selectors to add
            merge_elements_on_to_selectors(s, &current_elements, &mut new_selectors);
            let mut replacements: Vec<Id> = Vec::new();
            let nested_elements = s.t.selector(nested).elements.clone();
            if nested_elements.iter().any(|&e| s.t.is_selector(e)) {
                // A comma-separated selector list inside the paren, e.g.
                // :not(&.a, &.b): process each sub-selector individually
                let mut resolved: Vec<Id> = Vec::new();
                for sub in nested_elements {
                    if !s.t.is_selector(sub) {
                        resolved.push(sub);
                        continue;
                    }
                    let mut sub_paths: Vec<Vec<Id>> = Vec::new();
                    let replaced = replace_parent_selector(s, &mut sub_paths, context, sub)?;
                    had_parent_selector = had_parent_selector || replaced;
                    resolved.push(match sub_paths.first().and_then(|p| p.first()) {
                        Some(&first) => first,
                        None => sub,
                    });
                }
                let joined = s.t.selector_of(resolved);
                let paren = create_parenthesis(s, &[joined], el)?;
                replacements.push(create_selector(s, paren, el));
            } else {
                let mut nested_paths: Vec<Vec<Id>> = Vec::new();
                let replaced = replace_parent_selector(s, &mut nested_paths, context, nested)?;
                had_parent_selector = had_parent_selector || replaced;
                for path in nested_paths {
                    let paren = create_parenthesis(s, &path, el)?;
                    replacements.push(create_selector(s, paren, el));
                }
            }
            let mut multiplied = Vec::new();
            for &replacement in &replacements {
                for path in &new_selectors {
                    multiplied.push(add_replacement_into_path(
                        s,
                        path,
                        &[replacement],
                        el,
                        in_selector,
                    )?);
                }
            }
            new_selectors = multiplied;
            current_elements = Vec::new();
        } else {
            had_parent_selector = true;
            merge_elements_on_to_selectors(s, &current_elements, &mut new_selectors);
            // the new list of selectors to add
            let mut selectors_multiplied: Vec<Vec<Id>> = Vec::new();
            for sel in std::mem::take(&mut new_selectors) {
                // if we don't have any parent paths, the & might be in a mixin
                if context.is_empty() {
                    // the combinator used on el should now be applied to the
                    // next element instead so that it is not lost
                    if let Some(&first) = sel.first() {
                        let combinator =
                            s.t.element_combinator(el)
                                .ok_or_else(|| internal("an element"))?;
                        let element = element_like(s, combinator, Val::Str(String::new()), el);
                        s.t.selector_mut(first).elements.push(element);
                    }
                    selectors_multiplied.push(sel);
                } else {
                    for parent in context {
                        selectors_multiplied.push(add_replacement_into_path(
                            s,
                            &sel,
                            parent,
                            el,
                            in_selector,
                        )?);
                    }
                }
            }
            new_selectors = selectors_multiplied;
            current_elements = Vec::new();
        }
    }
    // if we have any elements left over (e.g. .a& .b == .b) add them on to
    // all the current selectors
    merge_elements_on_to_selectors(s, &current_elements, &mut new_selectors);
    let extend_list = s.t.selector(in_selector).extend_list.clone();
    for mut path in new_selectors {
        let Some(&last) = path.last() else {
            continue;
        };
        let elements = s.t.selector(last).elements.clone();
        let derived =
            s.t.create_derived(last, elements, extend_list.clone(), None);
        if let Some(l) = path.last_mut() {
            *l = derived;
        }
        paths.push(path);
    }
    Ok(had_parent_selector)
}

// Visibility.

struct SetTreeVisibilityVisitor {
    visible: bool,
}

impl TreeVisitor for SetTreeVisibilityVisitor {
    fn visit(&mut self, s: &mut Session<'_>, node: Option<Id>) -> R<Option<Id>> {
        let Some(node) = node else {
            return Ok(None);
        };
        if s.t.blocks_visibility(node) {
            return Ok(Some(node));
        }
        if let Kind::NodeArray(nodes) = s.t.n(node).kind.clone() {
            self.visit_array(s, &nodes)?;
            return Ok(Some(node));
        }
        if self.visible {
            s.t.ensure_visibility(node);
        } else {
            s.t.ensure_invisibility(node);
        }
        accept(s, node, self)?;
        Ok(Some(node))
    }

    fn visit_array(&mut self, s: &mut Session<'_>, nodes: &[Id]) -> R<Option<Vec<Id>>> {
        for &node in nodes {
            self.visit(s, Some(node))?;
        }
        Ok(None)
    }

    fn visit_args(&mut self, _s: &mut Session<'_>, _args: &[MixinArg]) -> R<()> {
        Ok(())
    }

    fn visit_paths(&mut self, s: &mut Session<'_>, ruleset: Id) -> R<()> {
        let paths = s.t.ruleset(ruleset).paths.clone().unwrap_or_default();
        for path in &paths {
            self.visit_array(s, path)?;
        }
        Ok(())
    }
}

// The output.

struct ToCssVisitor {
    deeper: bool,
    cx: Context,
    charset: bool,
}

base_tree_visitor!(ToCssVisitor);

impl Visitor for ToCssVisitor {
    const REPLACING: bool = true;

    fn deeper(&mut self) -> &mut bool {
        &mut self.deeper
    }

    fn enter(&mut self, s: &mut Session<'_>, node: Id) -> R<Option<Id>> {
        match s.t.node_type(node) {
            NodeType::Declaration => {
                Ok(if s.t.blocks_visibility(node) || s.t.decl(node).variable {
                    None
                } else {
                    Some(node)
                })
            }
            NodeType::MixinDefinition => {
                // mixin definitions do not get eval'd - this means they keep
                // state, so we have to clear that state here
                if let Some(m) = &mut s.t.ruleset_mut(node).mixin {
                    m.frames = Some(Vec::new());
                }
                Ok(None)
            }
            NodeType::Extend => Ok(None),
            NodeType::Comment => {
                if s.t.blocks_visibility(node) || self.is_silent(s, node) {
                    Ok(None)
                } else {
                    Ok(Some(node))
                }
            }
            NodeType::Media => {
                accept(s, node, self)?;
                self.deeper = false;
                Ok(resolve_visibility(s, node))
            }
            NodeType::Import => Ok(if s.t.blocks_visibility(node) {
                None
            } else {
                Some(node)
            }),
            NodeType::AtRule => {
                if s.t
                    .at_rule(node)
                    .rules
                    .as_ref()
                    .is_some_and(|r| !r.is_empty())
                {
                    self.visit_at_rule_with_body(s, node)
                } else {
                    self.visit_at_rule_without_body(s, node)
                }
            }
            NodeType::Anonymous => {
                if s.t.blocks_visibility(node) {
                    return Ok(None);
                }
                accept(s, node, self)?;
                Ok(Some(node))
            }
            NodeType::Ruleset => self.visit_ruleset(s, node),
            _ => Ok(Some(node)),
        }
    }
}

fn is_empty(rules: Option<&Vec<Id>>) -> bool {
    rules.is_none_or(Vec::is_empty)
}

fn resolve_visibility(s: &mut Session<'_>, node: Id) -> Option<Id> {
    if !s.t.blocks_visibility(node) {
        return if is_empty(s.t.at_rule(node).rules.as_ref()) {
            None
        } else {
            Some(node)
        };
    }
    if is_empty(s.t.at_rule(node).rules.as_ref()) {
        return None;
    }
    let body = s.t.at_rule(node).rules.as_ref()?[0];
    if let Kind::Ruleset(r) = &s.t.n(body).kind
        && let Some(rules) = r.rules.clone()
    {
        let visible: Vec<Id> = rules
            .into_iter()
            .filter(|&rule| s.t.is_visible(rule))
            .collect();
        s.t.ruleset_mut(body).rules = Some(visible);
    }
    if is_empty(s.t.node_rules(body)) {
        return None;
    }
    s.t.ensure_visibility(node);
    s.t.remove_visibility_block(node);
    Some(node)
}

fn is_visible_ruleset(s: &Session<'_>, ruleset: Id) -> bool {
    let r = s.t.ruleset(ruleset);
    if r.first_root {
        return true;
    }
    if is_empty(r.rules.as_ref()) {
        return false;
    }
    r.root == Some(true) || r.paths.as_ref().is_some_and(|p| !p.is_empty())
}

impl ToCssVisitor {
    fn is_silent(&self, s: &Session<'_>, node: Id) -> bool {
        if matches!(
            s.t.n(node).kind,
            Kind::Comment {
                is_line_comment: true,
                ..
            }
        ) {
            return true;
        }
        let text = s.t.text_of(node).as_bytes();
        self.cx.compress && (text.len() < 3 || text[2] != b'!')
    }

    fn visit_at_rule_with_body(&mut self, s: &mut Session<'_>, node: Id) -> R<Option<Id>> {
        accept(s, node, self)?;
        self.deeper = false;
        if let Some(&first) = s.t.at_rule(node).rules.as_ref().and_then(|r| r.first())
            && let Some(mut rules) = s.t.node_rules(first).cloned()
        {
            merge_rules(&mut s.t, &mut rules);
            set_node_rules(s, first, rules);
        }
        Ok(resolve_visibility(s, node))
    }

    fn visit_at_rule_without_body(&mut self, s: &mut Session<'_>, node: Id) -> R<Option<Id>> {
        if s.t.blocks_visibility(node) {
            return Ok(None);
        }
        let a = s.t.at_rule(node);
        if a.nestable.is_none() && a.name == "@charset" {
            // Only output the debug info together with subsequent @charset
            // definitions
            if self.charset {
                if let Some(debug_info) = a.debug_info.clone() {
                    let text = to_css(&mut s.t, &mut self.cx, node)?.replace('\n', "");
                    let comment = s.t.comment(&format!("/* {text} */\n"), false, None, None);
                    if let Kind::Comment { debug_info: d, .. } = &mut s.t.m(comment).kind {
                        *d = Some(debug_info);
                    }
                    return self.visit(s, Some(comment));
                }
                return Ok(None);
            }
            self.charset = true;
        }
        Ok(Some(node))
    }

    fn check_valid_nodes(&self, s: &Session<'_>, rules: Option<&Vec<Id>>, is_root: bool) -> R<()> {
        let Some(rules) = rules else {
            return Ok(());
        };
        for &node in rules {
            let fail = |message: String| -> R<()> {
                Err(LessError::new(message)
                    .at(Some(s.t.index(node)), s.t.filename(node))
                    .into())
            };
            if is_root && matches!(&s.t.n(node).kind, Kind::Declaration(d) if !d.variable) {
                fail(
                    "Properties must be inside selector blocks. They cannot be in the root".into(),
                )?;
            }
            if let Kind::Call { name, .. } = &s.t.n(node).kind {
                fail(format!("Function '{name}' did not return a root node"))?;
            }
            if !s.t.allow_root(node) {
                fail(format!(
                    "{} node returned by a function is not valid here",
                    s.t.node_type(node).label()
                ))?;
            }
        }
        Ok(())
    }

    fn visit_ruleset(&mut self, s: &mut Session<'_>, ruleset: Id) -> R<Option<Id>> {
        // at this point rulesets are nested into each other
        let first_root = s.t.ruleset(ruleset).first_root;
        let rules = s.t.ruleset(ruleset).rules.clone();
        self.check_valid_nodes(s, rules.as_ref(), first_root)?;
        let mut rulesets: Vec<Option<Id>> = Vec::new();
        if s.t.ruleset(ruleset).root != Some(true) {
            // remove invisible paths
            compile_ruleset_paths(s, ruleset)?;
            // remove rulesets from this ruleset body and compile them separately
            if let Some(rules) = s.t.ruleset(ruleset).rules.clone()
                && rules.iter().any(|&r| s.t.node_rules(r).is_some())
            {
                let kept: Vec<Id> = rules
                    .iter()
                    .copied()
                    .filter(|&r| s.t.node_rules(r).is_none())
                    .collect();
                s.t.ruleset_mut(ruleset).rules = Some(kept);
                for rule in rules {
                    // visit because we are moving them out from being a child
                    if s.t.node_rules(rule).is_some() {
                        rulesets.push(self.visit(s, Some(rule))?);
                    }
                }
            }
            // accept the visitor to remove rules and refactor itself
            if is_empty(s.t.ruleset(ruleset).rules.as_ref()) {
                s.t.ruleset_mut(ruleset).rules = None;
            } else {
                accept(s, ruleset, self)?;
            }
        } else {
            accept(s, ruleset, self)?;
        }
        self.deeper = false;
        if let Some(mut rules) = s.t.ruleset(ruleset).rules.clone() {
            merge_rules(&mut s.t, &mut rules);
            self.remove_duplicate_rules(s, &mut rules)?;
            s.t.ruleset_mut(ruleset).rules = Some(rules);
        }
        // now decide whether we keep the ruleset
        if is_visible_ruleset(s, ruleset) {
            s.t.ensure_visibility(ruleset);
            rulesets.insert(0, Some(ruleset));
        }
        if rulesets.len() == 1 {
            return Ok(rulesets[0]);
        }
        let nodes: Vec<Id> = rulesets.into_iter().flatten().collect();
        Ok(Some(s.t.node_array(nodes)))
    }

    fn remove_duplicate_rules(&mut self, s: &mut Session<'_>, rules: &mut Vec<Id>) -> R<()> {
        enum Known {
            Rule(Id),
            Texts(FxHashSet<String>),
        }
        let mut cache: rustc_hash::FxHashMap<String, Known> = rustc_hash::FxHashMap::default();
        let mut i = rules.len();
        while i > 0 {
            i -= 1;
            let rule = rules[i];
            let Kind::Declaration(d) = &s.t.n(rule).kind else {
                continue;
            };
            let name = match &d.name {
                super::tree::DeclName::Str(n) => n.clone(),
                super::tree::DeclName::Nodes(_) => {
                    return Err(internal("a declaration with a list name"));
                }
            };
            match cache.remove(&name) {
                None => {
                    cache.insert(name, Known::Rule(rule));
                }
                Some(known) => {
                    let mut texts = match known {
                        Known::Rule(known) => {
                            let mut set = FxHashSet::default();
                            set.insert(to_css(&mut s.t, &mut self.cx, known)?);
                            set
                        }
                        Known::Texts(set) => set,
                    };
                    if !texts.insert(to_css(&mut s.t, &mut self.cx, rule)?) {
                        rules.remove(i);
                    }
                    cache.insert(name, Known::Texts(texts));
                }
            }
        }
        Ok(())
    }
}

fn set_node_rules(s: &mut Session<'_>, node: Id, rules: Vec<Id>) {
    match &mut s.t.m(node).kind {
        Kind::Ruleset(r) => r.rules = Some(rules),
        Kind::AtRule(a) => a.rules = Some(rules),
        _ => {}
    }
}

fn compile_ruleset_paths(s: &mut Session<'_>, ruleset: Id) -> R<()> {
    let Some(paths) = s.t.ruleset(ruleset).paths.clone() else {
        return Ok(());
    };
    let mut kept = Vec::new();
    for path in paths {
        let Some(&first_sel) = path.first() else {
            return Err(internal("an empty selector path"));
        };
        let Some(&first) = s.t.selector(first_sel).elements.first() else {
            return Err(internal("an empty selector"));
        };
        let Some(combinator) = s.t.element_combinator(first) else {
            return js_undefined("value");
        };
        if s.t.text_of(combinator) == " " {
            let c = s.t.combinator(Some(""));
            if let Kind::Element { combinator, .. } = &mut s.t.m(first).kind {
                *combinator = c;
            }
        }
        if path
            .iter()
            .any(|&sel| s.t.is_visible(sel) && s.t.selector(sel).evald_condition)
        {
            kept.push(path);
        }
    }
    s.t.ruleset_mut(ruleset).paths = Some(kept);
    Ok(())
}

/// The extend visitors (port of `visitors/extend_visitor.dart`).
mod extend {
    use super::*;

    struct ExtendFinderVisitor {
        deeper: bool,
        all_extends_stack: Vec<Vec<Id>>,
        found_extends: bool,
    }

    base_tree_visitor!(ExtendFinderVisitor);

    impl Visitor for ExtendFinderVisitor {
        const REPLACING: bool = false;

        fn deeper(&mut self) -> &mut bool {
            &mut self.deeper
        }

        fn enter(&mut self, s: &mut Session<'_>, node: Id) -> R<Option<Id>> {
            match s.t.node_type(node) {
                NodeType::Declaration | NodeType::MixinDefinition => self.deeper = false,
                NodeType::Ruleset => self.visit_ruleset(s, node)?,
                NodeType::Media | NodeType::AtRule => {
                    s.t.at_rule_mut(node).all_extends = Vec::new();
                    // The list of the at-rule is the one on the stack.
                    self.all_extends_stack.push(Vec::new());
                }
                _ => {}
            }
            Ok(Some(node))
        }

        fn leave(&mut self, s: &mut Session<'_>, node: Option<Id>, node_type: NodeType) -> R<()> {
            if node_type == NodeType::Media || node_type == NodeType::AtRule {
                let list = self.all_extends_stack.pop().unwrap_or_default();
                if let Some(node) = node {
                    s.t.at_rule_mut(node).all_extends = list;
                }
            }
            Ok(())
        }
    }

    impl ExtendFinderVisitor {
        fn visit_ruleset(&mut self, s: &mut Session<'_>, ruleset: Id) -> R<()> {
            if s.t.ruleset(ruleset).root == Some(true) {
                return Ok(());
            }
            // get &:extend(.a); rules which apply to all selectors in this ruleset
            let mut all_selectors_extend_list = Vec::new();
            if let Some(rules) = s.t.ruleset(ruleset).rules.clone() {
                for rule in rules {
                    if matches!(s.t.n(rule).kind, Kind::Extend(_)) {
                        all_selectors_extend_list.push(rule);
                        s.t.ruleset_mut(ruleset).extend_on_every_path = true;
                    }
                }
            }
            // now find every selector and apply the extends that apply to all
            // extends and the ones which apply to an individual extend
            let paths =
                s.t.ruleset(ruleset)
                    .paths
                    .clone()
                    .ok_or_else(|| internal("a ruleset without paths"))?;
            for selector_path in paths {
                let Some(&last) = selector_path.last() else {
                    return Err(internal("an empty selector path"));
                };
                let own = s.t.selector(last).extend_list.clone();
                if own.is_none() && all_selectors_extend_list.is_empty() {
                    continue;
                }
                let mut is_first = true;
                let mut all = own.unwrap_or_default();
                all.extend(all_selectors_extend_list.iter().copied());
                for original in all {
                    self.found_extends = true;
                    let extend = clone_extend(s, original);
                    find_self_selectors(s, extend, &selector_path);
                    let e = s.t.extend_mut(extend);
                    e.ruleset = Some(ruleset);
                    e.first_extend_on_this_selector_path = is_first;
                    is_first = false;
                    if let Some(top) = self.all_extends_stack.last_mut() {
                        top.push(extend);
                    }
                }
            }
            Ok(())
        }
    }

    /// `Extend.clone`.
    fn clone_extend(s: &mut Session<'_>, original: Id) -> Id {
        let e = s.t.extend(original).clone();
        let index = Some(s.t.index(original));
        let info = Some(s.t.file_info(original));
        let new = s.t.extend_new(e.selector, e.option, index, info);
        s.t.copy_visibility(new, original);
        new
    }

    /// `Extend.findSelfSelectors`: the selectors joined.
    fn find_self_selectors(s: &mut Session<'_>, extend: Id, selectors: &[Id]) {
        let mut self_elements = Vec::new();
        for (i, &selector) in selectors.iter().enumerate() {
            let elements = s.t.selector(selector).elements.clone();
            // duplicate the logic in genCSS function inside the selector node.
            if i > 0
                && let Some(&first) = elements.first()
                && let Some(combinator) = s.t.element_combinator(first)
                && s.t.text_of(combinator).is_empty()
            {
                s.t.m(combinator).value = Val::Str(" ".into());
            }
            self_elements.extend(elements);
        }
        let selector = s.t.selector_of(self_elements);
        s.t.copy_visibility(selector, extend);
        s.t.extend_mut(extend).self_selectors = vec![selector];
    }

    struct Match {
        path_index: usize,
        index: usize,
        initial_combinator: Id,
        matched: usize,
        end_path_index: usize,
        end_path_element_index: usize,
    }

    struct ExtendVisitor {
        deeper: bool,
        all_extends_stack: Vec<Vec<Id>>,
        extend_indices: FxHashSet<String>,
    }

    base_tree_visitor!(ExtendVisitor);

    pub(crate) fn run(s: &mut Session<'_>, root: Id) -> R<()> {
        let mut finder = ExtendFinderVisitor {
            deeper: true,
            all_extends_stack: vec![Vec::new()],
            found_extends: false,
        };
        finder.visit(s, Some(root))?;
        s.t.ruleset_mut(root).all_extends = finder
            .all_extends_stack
            .first()
            .cloned()
            .unwrap_or_default();
        if !finder.found_extends {
            return Ok(());
        }
        let mut v = ExtendVisitor {
            deeper: true,
            all_extends_stack: Vec::new(),
            extend_indices: FxHashSet::default(),
        };
        let all = s.t.ruleset(root).all_extends.clone();
        let chained = v.do_extend_chaining(s, &all, &all, 0)?;
        let mut root_extends = all;
        root_extends.extend(chained);
        s.t.ruleset_mut(root).all_extends = root_extends.clone();
        v.all_extends_stack = vec![root_extends.clone()];
        v.visit(s, Some(root))?;
        v.check_extends_for_non_matched(s, &root_extends);
        Ok(())
    }

    impl Visitor for ExtendVisitor {
        const REPLACING: bool = false;

        fn deeper(&mut self) -> &mut bool {
            &mut self.deeper
        }

        fn enter(&mut self, s: &mut Session<'_>, node: Id) -> R<Option<Id>> {
            match s.t.node_type(node) {
                NodeType::Declaration | NodeType::MixinDefinition | NodeType::Selector => {
                    self.deeper = false
                }
                NodeType::Ruleset => self.visit_ruleset(s, node)?,
                NodeType::Media | NodeType::AtRule => {
                    let own = s.t.at_rule(node).all_extends.clone();
                    let mut all = own.clone();
                    all.extend(self.all_extends_stack.last().cloned().unwrap_or_default());
                    let chained = self.do_extend_chaining(s, &all, &own, 0)?;
                    all.extend(chained);
                    self.all_extends_stack.push(all);
                }
                _ => {}
            }
            Ok(Some(node))
        }

        fn leave(&mut self, _s: &mut Session<'_>, _node: Option<Id>, node_type: NodeType) -> R<()> {
            if node_type == NodeType::Media || node_type == NodeType::AtRule {
                self.all_extends_stack.pop();
            }
            Ok(())
        }
    }

    impl ExtendVisitor {
        fn check_extends_for_non_matched(&mut self, s: &mut Session<'_>, extends: &[Id]) {
            if s.log.is_none() {
                return;
            }
            for &extend in extends {
                let e = s.t.extend(extend);
                if e.has_found_matches || e.parent_ids.len() != 1 {
                    continue;
                }
                let selector_id = e.selector;
                let selector =
                    to_css_plain(&mut s.t, selector_id).unwrap_or_else(|_| "_unknown_".into());
                let key = format!("{} {selector}", s.t.index(extend));
                if self.extend_indices.insert(key) {
                    s.warn(format!("WARNING: extend '{selector}' has no matches"));
                }
            }
        }

        fn do_extend_chaining(
            &mut self,
            s: &mut Session<'_>,
            extends_list: &[Id],
            extends_list_target: &[Id],
            iteration_count: usize,
        ) -> R<Vec<Id>> {
            let mut extends_to_add: Vec<Id> = Vec::new();
            for &extend in extends_list {
                for &target_extend in extends_list_target {
                    // look for circular references
                    let target_object = s.t.extend(target_extend).object_id;
                    if s.t.extend(extend).parent_ids.contains(&target_object) {
                        continue;
                    }
                    // find a match in the target extends self selector
                    let Some(&target_self) = s.t.extend(target_extend).self_selectors.first()
                    else {
                        return Err(internal("an extend without selectors"));
                    };
                    let selector_path = vec![target_self];
                    let matches = find_match(s, extend, &selector_path)?;
                    if matches.is_empty() {
                        continue;
                    }
                    s.t.extend_mut(extend).has_found_matches = true;
                    // we found a match, so for each self selector..
                    let self_selectors = s.t.extend(extend).self_selectors.clone();
                    let is_visible = s.t.is_visible(extend);
                    for self_selector in self_selectors {
                        // process the extend as usual
                        let new_selector = extend_selector(
                            s,
                            &matches,
                            &selector_path,
                            self_selector,
                            is_visible,
                        )?;
                        // but now we create a new extend from it
                        let te = s.t.extend(target_extend).clone();
                        let info = Some(s.t.file_info(target_extend));
                        let new_extend =
                            s.t.extend_new(te.selector, te.option.clone(), Some(0), info);
                        s.t.copy_visibility(new_extend, target_extend);
                        s.t.extend_mut(new_extend).self_selectors = new_selector.clone();
                        // add the extend onto the list of extends for that selector
                        if let Some(&last) = new_selector.last() {
                            s.t.selector_mut(last).extend_list = Some(vec![new_extend]);
                        }
                        // record that we need to add it.
                        extends_to_add.push(new_extend);
                        let extend_parents = s.t.extend(extend).parent_ids.clone();
                        let ne = s.t.extend_mut(new_extend);
                        ne.ruleset = te.ruleset;
                        // remember its parents for circular references
                        ne.parent_ids.extend(te.parent_ids.iter().copied());
                        ne.parent_ids.extend(extend_parents);
                        // only process the selector once
                        if te.first_extend_on_this_selector_path {
                            s.t.extend_mut(new_extend)
                                .first_extend_on_this_selector_path = true;
                            let target_ruleset = te
                                .ruleset
                                .ok_or_else(|| internal("an extend without ruleset"))?;
                            s.t.ruleset_mut(target_ruleset)
                                .paths
                                .get_or_insert_with(Vec::new)
                                .push(new_selector);
                        }
                    }
                }
            }
            if extends_to_add.is_empty() {
                return Ok(extends_to_add);
            }
            // try to detect circular references to stop a stack overflow.
            if iteration_count > 100 {
                let first = extends_to_add[0];
                let mut selector_one = "{unable to calculate}".to_string();
                let mut selector_two = "{unable to calculate}".to_string();
                if let Some(&sel) = s.t.extend(first).self_selectors.first()
                    && let Ok(text) = to_css_plain(&mut s.t, sel)
                {
                    selector_one = text;
                    let target = s.t.extend(first).selector;
                    if let Ok(text) = to_css_plain(&mut s.t, target) {
                        selector_two = text;
                    }
                }
                return Err(LessError::new(format!(
                    "extend circular reference detected. One of the circular extends is currently:{selector_one}:extend({selector_two})"
                ))
                .into());
            }
            // now process the new extends on the existing rules
            let more = self.do_extend_chaining(
                s,
                &extends_to_add,
                extends_list_target,
                iteration_count + 1,
            )?;
            extends_to_add.extend(more);
            Ok(extends_to_add)
        }

        fn visit_ruleset(&mut self, s: &mut Session<'_>, ruleset: Id) -> R<()> {
            let r = s.t.ruleset(ruleset);
            if r.root == Some(true) || r.extend_on_every_path {
                return Ok(());
            }
            let all_extends = self.all_extends_stack.last().cloned().unwrap_or_default();
            let paths = r
                .paths
                .clone()
                .ok_or_else(|| internal("a ruleset without paths"))?;
            let mut selectors_to_add: Vec<Vec<Id>> = Vec::new();
            for &extend in &all_extends {
                for selector_path in &paths {
                    let Some(&last) = selector_path.last() else {
                        continue;
                    };
                    if s.t
                        .selector(last)
                        .extend_list
                        .as_ref()
                        .is_some_and(|l| !l.is_empty())
                    {
                        continue;
                    }
                    let matches = find_match(s, extend, selector_path)?;
                    if matches.is_empty() {
                        continue;
                    }
                    s.t.extend_mut(extend).has_found_matches = true;
                    let self_selectors = s.t.extend(extend).self_selectors.clone();
                    let is_visible = s.t.is_visible(extend);
                    for self_selector in self_selectors {
                        selectors_to_add.push(extend_selector(
                            s,
                            &matches,
                            selector_path,
                            self_selector,
                            is_visible,
                        )?);
                    }
                }
            }
            if !selectors_to_add.is_empty() {
                let mut all = paths;
                all.extend(selectors_to_add);
                s.t.ruleset_mut(ruleset).paths = Some(all);
            }
            Ok(())
        }
    }

    fn combinator_text<'s>(s: &'s Session<'_>, selector: Id, i: usize) -> R<&'s str> {
        let element = s.t.selector(selector).elements[i];
        match s.t.element_combinator(element) {
            Some(c) => Ok(s.t.text_of(c)),
            None => js_undefined("value"),
        }
    }

    fn find_match(s: &Session<'_>, extend: Id, haystack_selector_path: &[Id]) -> R<Vec<Match>> {
        let e = s.t.extend(extend);
        let needle_elements = &s.t.selector(e.selector).elements;
        let allow_before = e.allow_before;
        let allow_after = allow_before;
        // Without elements before, the first one decides.
        if !allow_before {
            let first = &s.t.selector(haystack_selector_path[0]).elements;
            if let Some(&f) = first.first() {
                let Some(&needle) = needle_elements.first() else {
                    return Err(internal("an empty extend"));
                };
                if !is_element_values_equal(s, &s.t.n(needle).value, &s.t.n(f).value) {
                    return Ok(Vec::new());
                }
            }
        }
        let mut potential_matches: Vec<Match> = Vec::new();
        let mut matches: Vec<Match> = Vec::new();
        for (selector_index, &haystack_selector) in haystack_selector_path.iter().enumerate() {
            let elements = &s.t.selector(haystack_selector).elements;
            for (element_index, &haystack_element) in elements.iter().enumerate() {
                // if we allow elements before our match we can add a potential
                // match every time. otherwise only at the first element.
                if allow_before || (selector_index == 0 && element_index == 0) {
                    let initial_combinator =
                        s.t.element_combinator(haystack_element)
                            .ok_or_else(|| internal("an element"))?;
                    potential_matches.push(Match {
                        path_index: selector_index,
                        index: element_index,
                        initial_combinator,
                        matched: 0,
                        end_path_index: 0,
                        end_path_element_index: 0,
                    });
                }
                let mut i = 0;
                while i < potential_matches.len() {
                    // work out what the resulting combinator will be
                    let mut target_combinator =
                        combinator_text(s, haystack_selector, element_index)?;
                    if target_combinator.is_empty() && element_index == 0 {
                        target_combinator = " ";
                    }
                    let matched = potential_matches[i].matched;
                    let Some(&needle) = needle_elements.get(matched) else {
                        return Err(internal("an extend match"));
                    };
                    let mut is_match = is_element_values_equal(
                        s,
                        &s.t.n(needle).value,
                        &s.t.n(haystack_element).value,
                    ) && (matched == 0
                        || combinator_text(s, e.selector, matched)? == target_combinator);
                    let mut is_finished = false;
                    if is_match {
                        potential_matches[i].matched += 1;
                        // test whether we have elements after and whether these are allowed
                        is_finished = potential_matches[i].matched == needle_elements.len();
                        if is_finished
                            && !allow_after
                            && (element_index + 1 < elements.len()
                                || selector_index + 1 < haystack_selector_path.len())
                        {
                            is_match = false;
                        }
                    }
                    if !is_match {
                        potential_matches.remove(i);
                    } else if is_finished {
                        let mut found = potential_matches.remove(i);
                        found.end_path_index = selector_index;
                        found.end_path_element_index = element_index + 1;
                        // we don't allow matches to overlap, so start matching again
                        potential_matches.clear();
                        matches.push(found);
                        i = 0;
                    } else {
                        i += 1;
                    }
                }
            }
        }
        Ok(matches)
    }

    fn is_element_values_equal(s: &Session<'_>, value1: &Val, value2: &Val) -> bool {
        if matches!(value1, Val::Str(_)) || matches!(value2, Val::Str(_)) {
            return value1 == value2;
        }
        if let Val::Node(n1) = value1
            && let Kind::Attribute {
                key: key1, op: op1, ..
            } = &s.t.n(*n1).kind
        {
            let Val::Node(n2) = value2 else {
                return false;
            };
            let Kind::Attribute {
                key: key2, op: op2, ..
            } = &s.t.n(*n2).kind
            else {
                return false;
            };
            if op1 != op2 || key1 != key2 {
                return false;
            }
            let (a, b) = (s.t.n(*n1).value.clone(), s.t.n(*n2).value.clone());
            if a.is_null() || b.is_null() {
                return a.is_null() && b.is_null();
            }
            let inner = |v: Val| -> Val {
                match v {
                    Val::Node(n) => {
                        let value = s.t.n(n).value.clone();
                        if value.is_null() { Val::Node(n) } else { value }
                    }
                    other => other,
                }
            };
            return inner(a) == inner(b);
        }
        let inner1 = match value1 {
            Val::Node(n) => s.t.n(*n).value.clone(),
            _ => Val::Null,
        };
        let inner2 = match value2 {
            Val::Node(n) => s.t.n(*n).value.clone(),
            _ => Val::Null,
        };
        let (Val::Node(sel1), Val::Node(sel2)) = (inner1, inner2) else {
            return false;
        };
        if !s.t.is_selector(sel1) || !s.t.is_selector(sel2) {
            return false;
        }
        let (e1, e2) = (
            s.t.selector(sel1).elements.clone(),
            s.t.selector(sel2).elements.clone(),
        );
        if e1.len() != e2.len() {
            return false;
        }
        for i in 0..e1.len() {
            let (Some(c1), Some(c2)) =
                (s.t.element_combinator(e1[i]), s.t.element_combinator(e2[i]))
            else {
                return false;
            };
            let (c1, c2) = (s.t.text_of(c1), s.t.text_of(c2));
            if c1 != c2 {
                let norm = |c: &str| {
                    if c.is_empty() {
                        " ".to_string()
                    } else {
                        c.to_string()
                    }
                };
                if i != 0 || norm(c1) != norm(c2) {
                    return false;
                }
            }
            if !is_element_values_equal(s, &s.t.n(e1[i]).value, &s.t.n(e2[i]).value) {
                return false;
            }
        }
        true
    }

    fn extend_selector(
        s: &mut Session<'_>,
        matches: &[Match],
        selector_path: &[Id],
        replacement_selector: Id,
        is_visible: bool,
    ) -> R<Vec<Id>> {
        // for a set of matches, replace each match with the replacement selector
        let mut current_selector_path_index = 0;
        let mut current_selector_path_element_index = 0;
        let mut path: Vec<Id> = Vec::new();
        let add_rest = |s: &mut Session<'_>, path: &[Id], index: usize, element_index: usize| {
            let Some(&last) = path.last() else {
                return;
            };
            let rest: Vec<Id> =
                s.t.selector(selector_path[index])
                    .elements
                    .iter()
                    .skip(element_index)
                    .copied()
                    .collect();
            s.t.selector_mut(last).elements.extend(rest);
        };
        for (match_index, m) in matches.iter().enumerate() {
            let selector = selector_path[m.path_index];
            let replacement_elements = s.t.selector(replacement_selector).elements.clone();
            let first = *replacement_elements
                .first()
                .ok_or_else(|| internal("an empty selector"))?;
            let first_value = s.t.n(first).value.clone();
            let is_variable = matches!(
                s.t.n(first).kind,
                Kind::Element {
                    is_variable: true,
                    ..
                }
            );
            let index = Some(s.t.index(first));
            let info = Some(s.t.file_info(first));
            let first_element =
                s.t.element(m.initial_combinator, first_value, is_variable, index, info);
            if m.path_index > current_selector_path_index && current_selector_path_element_index > 0
            {
                add_rest(
                    s,
                    &path,
                    current_selector_path_index,
                    current_selector_path_element_index,
                );
                current_selector_path_element_index = 0;
                current_selector_path_index += 1;
            }
            let selector_elements = s.t.selector(selector).elements.clone();
            let mut new_elements: Vec<Id> = selector_elements
                .iter()
                .take(m.index)
                .skip(current_selector_path_element_index)
                .copied()
                .collect();
            new_elements.push(first_element);
            new_elements.extend(replacement_elements.iter().skip(1).copied());
            if current_selector_path_index == m.path_index && match_index > 0 {
                if let Some(&last) = path.last() {
                    s.t.selector_mut(last).elements.extend(new_elements);
                }
            } else {
                path.extend(
                    selector_path
                        .iter()
                        .take(m.path_index)
                        .skip(current_selector_path_index)
                        .copied(),
                );
                path.push(s.t.selector_of(new_elements));
            }
            current_selector_path_index = m.end_path_index;
            current_selector_path_element_index = m.end_path_element_index;
            if current_selector_path_element_index
                >= s.t
                    .selector(selector_path[current_selector_path_index])
                    .elements
                    .len()
            {
                current_selector_path_element_index = 0;
                current_selector_path_index += 1;
            }
        }
        if current_selector_path_index < selector_path.len()
            && current_selector_path_element_index > 0
        {
            add_rest(
                s,
                &path,
                current_selector_path_index,
                current_selector_path_element_index,
            );
            current_selector_path_index += 1;
        }
        path.extend(
            selector_path
                .iter()
                .skip(current_selector_path_index)
                .copied(),
        );
        let mut out = Vec::with_capacity(path.len());
        for selector in path {
            // we can re-use elements here, because the visibility property
            // matters only for selectors
            let elements = s.t.selector(selector).elements.clone();
            let derived = s.t.create_derived(selector, elements, None, None);
            s.t.m(derived).node_visible = Some(is_visible);
            out.push(derived);
        }
        Ok(out)
    }
}

pub(crate) mod import {
    //! The import visitor and sequencer (port of
    //! `visitors/import_visitor.dart` and `visitors/import_sequencer.dart`).

    use std::collections::VecDeque;

    use super::*;
    use crate::less::context::ParseContext;
    use crate::less::imports::{ImportedFile, load_import};
    use crate::less::tree::{ImportOptions, ImportRoot, Info};

    /// A file the import manager is asked for (`ImportManager.push`).
    struct PushTask {
        path: String,
        current_file_info: Info,
        options: ImportOptions,
        try_append_extension: bool,
        item: usize,
        import: Id,
        context: Context,
    }

    /// What the sequencer runs.
    enum SeqCallback {
        OnImported {
            import: Id,
            context: Context,
            imported: ImportedFile,
        },
    }

    struct VariableImport {
        node: Id,
        context: Context,
        import_parent: Id,
    }

    struct ImportVisitor<'p> {
        deeper: bool,
        cx: Context,
        parse_cx: &'p ParseContext,
        recursion_detector: FxHashSet<String>,
        is_finished: bool,
        is_done: bool,
        error: Option<Box<LessError>>,
        // The sequencer.
        items: VecDeque<usize>,
        callbacks: rustc_hash::FxHashMap<usize, SeqCallback>,
        next_item: usize,
        variable_imports: VecDeque<VariableImport>,
        current_depth: usize,
        // The queue of the import manager.
        queue: VecDeque<PushTask>,
    }

    /// `ImportVisitor.run`.
    pub(crate) fn run(s: &mut Session<'_>, root: Id, parse_cx: &ParseContext) -> R<()> {
        let mut v = ImportVisitor {
            deeper: true,
            cx: Context::new(),
            parse_cx,
            recursion_detector: FxHashSet::default(),
            is_finished: false,
            is_done: false,
            error: None,
            items: VecDeque::new(),
            callbacks: rustc_hash::FxHashMap::default(),
            next_item: 0,
            variable_imports: VecDeque::new(),
            current_depth: 0,
            queue: VecDeque::new(),
        };
        match v.visit(s, Some(root)) {
            Ok(_) => {}
            Err(Fail::Less(e)) => v.error = Some(e),
            Err(other) => return Err(other),
        }
        v.is_finished = true;
        v.try_run(s)?;
        while !v.is_done && v.load_next(s)? {}
        match v.error {
            Some(e) => Err(Fail::Less(e)),
            None => Ok(()),
        }
    }

    impl TreeVisitor for ImportVisitor<'_> {
        fn visit(&mut self, s: &mut Session<'_>, node: Option<Id>) -> R<Option<Id>> {
            base_visit(self, s, node)
        }
        fn visit_array(&mut self, s: &mut Session<'_>, nodes: &[Id]) -> R<Option<Vec<Id>>> {
            base_visit_array(self, s, nodes)
        }
    }

    impl Visitor for ImportVisitor<'_> {
        const REPLACING: bool = false;

        fn deeper(&mut self) -> &mut bool {
            &mut self.deeper
        }

        fn enter(&mut self, s: &mut Session<'_>, node: Id) -> R<Option<Id>> {
            match s.t.node_type(node) {
                NodeType::Import => {
                    self.visit_import(s, node)?;
                    self.deeper = false;
                }
                NodeType::Declaration => {
                    let value = s.t.value_node(node);
                    if value.is_some_and(|v| s.t.node_type(v) == NodeType::DetachedRuleset) {
                        self.cx.frames.insert(0, node);
                    } else {
                        self.deeper = false;
                    }
                }
                NodeType::AtRule => {
                    // Upstream removes a frame for every at-rule, also for
                    // those that do not add one.
                    let a = s.t.at_rule(node);
                    let has_value = !s.t.n(node).value.is_null();
                    let declarations = a.declarations.clone();
                    if !has_value
                        && let Some(d) = declarations.as_ref().filter(|d| !d.is_empty())
                        && !a.is_rooted
                    {
                        self.cx.frames.insert(0, d[0]);
                    } else if has_value
                        || declarations.as_ref().is_some_and(|d| !d.is_empty())
                        || a.rules.as_ref().is_some_and(|r| !r.is_empty())
                    {
                        self.cx.frames.insert(0, node);
                    }
                }
                NodeType::MixinDefinition | NodeType::Ruleset => self.cx.frames.insert(0, node),
                NodeType::Media => {
                    let block =
                        s.t.at_rule(node)
                            .rules
                            .as_ref()
                            .and_then(|r| r.first().copied());
                    self.cx
                        .frames
                        .insert(0, block.ok_or_else(|| internal("media without block"))?);
                }
                _ => {}
            }
            Ok(Some(node))
        }

        fn leave(&mut self, s: &mut Session<'_>, node: Option<Id>, node_type: NodeType) -> R<()> {
            match node_type {
                NodeType::Declaration => {
                    let value = node.and_then(|n| s.t.value_node(n));
                    if !value.is_some_and(|v| s.t.node_type(v) == NodeType::DetachedRuleset) {
                        return Ok(());
                    }
                    if !self.cx.frames.is_empty() {
                        self.cx.frames.remove(0);
                    }
                }
                NodeType::AtRule
                | NodeType::MixinDefinition
                | NodeType::Ruleset
                | NodeType::Media
                    if !self.cx.frames.is_empty() =>
                {
                    self.cx.frames.remove(0);
                }
                _ => {}
            }
            Ok(())
        }
    }

    impl ImportVisitor<'_> {
        fn visit_import(&mut self, s: &mut Session<'_>, node: Id) -> R<()> {
            let import = s.t.import(node);
            if import.css == Some(true) && !import.options.inline {
                return Ok(());
            }
            let context = Context::eval_from(&self.cx, self.cx.frames.clone());
            let Some(&import_parent) = context.frames.first() else {
                return Err(internal("an import outside of a ruleset"));
            };
            let is_variable_import = match s.t.import_path_node(node) {
                Some(path) => match &s.t.n(path).kind {
                    Kind::Quoted { loose, .. } => {
                        crate::less::parser::interpolation::contains_variables(
                            s.t.text_of(path),
                            *loose,
                        )
                    }
                    _ => true,
                },
                None => true,
            };
            if is_variable_import {
                self.variable_imports.push_back(VariableImport {
                    node,
                    context,
                    import_parent,
                });
            } else {
                self.process_import_node(s, node, context, import_parent)?;
            }
            Ok(())
        }

        fn process_import_node(
            &mut self,
            s: &mut Session<'_>,
            node: Id,
            context: Context,
            import_parent: Id,
        ) -> R<()> {
            let mut context = context;
            let evald = match crate::less::eval::import_eval_for_import(s, &mut context, node) {
                Ok(evald) => Some(evald),
                Err(Fail::Less(mut e)) => {
                    locate(s, &mut e, node);
                    // attempt to eval properly and treat as css
                    let import = s.t.import_mut(node);
                    import.css = Some(true);
                    // if that fails, this error will be thrown
                    import.error = Some(e);
                    None
                }
                Err(other) => return Err(other),
            };
            let Some(evald) = evald.filter(|&e| {
                let i = s.t.import(e);
                !(i.css == Some(true) && !i.options.inline)
            }) else {
                if self.is_finished {
                    self.try_run(s)?;
                }
                return Ok(());
            };
            if s.t.import(evald).options.multiple {
                context.import_multiple = true;
            }
            // try appending if we haven't determined if it is css or not
            let try_append_extension = s.t.import(evald).css.is_none();
            let mut rules =
                s.t.node_rules(import_parent)
                    .cloned()
                    .ok_or_else(|| internal("an import parent"))?;
            if let Some(p) = rules.iter().position(|&r| r == node) {
                rules[p] = evald;
                match &mut s.t.m(import_parent).kind {
                    Kind::Ruleset(r) => r.rules = Some(rules),
                    Kind::AtRule(a) => a.rules = Some(rules),
                    _ => {}
                }
            }
            let item = self.next_item;
            self.next_item += 1;
            self.items.push_back(item);
            let path =
                s.t.import_path_text(evald)
                    .ok_or_else(|| internal("an import path"))?;
            let current_file_info = s.t.file_info(evald);
            let options = s.t.import(evald).options.clone();
            self.queue.push_back(PushTask {
                path,
                current_file_info,
                options,
                try_append_extension,
                item,
                import: evald,
                context,
            });
            Ok(())
        }

        /// `ImportManager.loadNext`.
        fn load_next(&mut self, s: &mut Session<'_>) -> R<bool> {
            let Some(task) = self.queue.pop_front() else {
                return Ok(false);
            };
            let imported = load_import(
                s,
                self.parse_cx,
                &task.path,
                &task.current_file_info,
                &task.options,
                task.try_append_extension,
            )?;
            // `ready(() => _onImported(...))`.
            self.callbacks.insert(
                task.item,
                SeqCallback::OnImported {
                    import: task.import,
                    context: task.context,
                    imported,
                },
            );
            self.try_run(s)?;
            Ok(true)
        }

        /// `ImportSequencer.tryRun`.
        fn try_run(&mut self, s: &mut Session<'_>) -> R<()> {
            self.current_depth += 1;
            let result = self.try_run_loop(s);
            self.current_depth -= 1;
            let reached_end = result?;
            if reached_end && self.current_depth == 0 && self.is_finished {
                self.is_done = true;
            }
            Ok(())
        }

        /// The loop of `tryRun`; false when it returned early.
        fn try_run_loop(&mut self, s: &mut Session<'_>) -> R<bool> {
            loop {
                while let Some(&first) = self.items.front() {
                    let Some(callback) = self.callbacks.remove(&first) else {
                        return Ok(false);
                    };
                    self.items.pop_front();
                    match callback {
                        SeqCallback::OnImported {
                            import,
                            context,
                            imported,
                        } => self.on_imported(s, import, context, imported)?,
                    }
                }
                let Some(variable) = self.variable_imports.pop_front() else {
                    break;
                };
                self.process_import_node(
                    s,
                    variable.node,
                    variable.context,
                    variable.import_parent,
                )?;
            }
            Ok(true)
        }

        fn on_imported(
            &mut self,
            s: &mut Session<'_>,
            node: Id,
            context: Context,
            imported: ImportedFile,
        ) -> R<()> {
            let ImportedFile {
                error,
                root,
                full_path,
                is_root,
                is_manager_error,
            } = imported;
            if let Some(mut error) = error {
                locate(s, &mut error, node);
                if is_manager_error {
                    s.imports.error = Some(error.clone());
                }
                self.error = Some(error);
            }
            let duplicate_import = is_root
                || full_path
                    .as_ref()
                    .is_some_and(|p| self.recursion_detector.contains(p));
            if !context.import_multiple {
                if duplicate_import {
                    s.t.import_mut(node).skip = true;
                } else {
                    s.t.import_mut(node).skip_when =
                        Some(full_path.clone().unwrap_or_else(|| "null".to_string()));
                }
            }
            if full_path.is_none() && s.t.import(node).options.optional {
                s.t.import_mut(node).skip = true;
            }
            if !matches!(root, ImportRoot::None) {
                let root_node = match &root {
                    ImportRoot::Node(n) => Some(*n),
                    _ => None,
                };
                let import = s.t.import_mut(node);
                import.root = root;
                import.imported_filename = full_path.clone();
                if let (Some(root_node), Some(full_path)) = (root_node, &full_path)
                    && (context.import_multiple || !duplicate_import)
                {
                    self.recursion_detector.insert(full_path.clone());
                    let old = std::mem::replace(&mut self.cx, context);
                    match self.visit(s, Some(root_node)) {
                        Ok(_) => {}
                        Err(Fail::Less(e)) => self.error = Some(e),
                        Err(other) => {
                            self.cx = old;
                            return Err(other);
                        }
                    }
                    self.cx = old;
                }
            }
            if self.is_finished {
                self.try_run(s)?;
            }
            Ok(())
        }
    }

    /// `ImportVisitor._locate`.
    fn locate(s: &Session<'_>, e: &mut LessError, node: Id) {
        if e.filename.is_none() {
            e.index = Some(s.t.index(node));
            e.filename = s.t.filename(node);
        }
    }
}
