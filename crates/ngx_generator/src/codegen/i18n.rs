//! Messages to translate in the views of a component.

use std::collections::BTreeMap;
use std::sync::Arc;

use rustc_hash::FxHashMap;

use super::view::{Component, Parent, ViewId};
use super::writer::dart_string;
use crate::expr::{Ast, Expr};
use crate::selector::split_ns_name;
use crate::template::ast::{BoundAttribute, Content, Icu, Node, TextAttribute};
use crate::template::i18n::{self, Message, Meta, public_name};

/// The character around the instructions in a message.
const MARK: char = '\u{FFFD}';

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The runtime applies the message to nodes or to a bound attribute.
    Object,
    /// The translated text.
    Text,
}

/// A message of the component and what its placeholders stand for.
struct Entry {
    message: Arc<Message>,
    name: String,
    kind: Kind,
    parameters: FxHashMap<String, Vec<String>>,
    postprocessing: BTreeMap<String, String>,
    messages: FxHashMap<String, Vec<usize>>,
    templates: usize,
}

/// A message, or the part of it in an embedded view, while it is generated.
struct Block {
    view: ViewId,
    entry: usize,
    field: String,
    sub: usize,
    placeholders: usize,
    expressions: usize,
    /// The template of a structural directive whose element comes next.
    structural: Option<usize>,
    after_end: Vec<String>,
    /// The placeholders of each node.
    indexes: FxHashMap<usize, Vec<usize>>,
}

impl Block {
    fn mark(&self, kind: &str, index: usize) -> String {
        let sub = if self.sub == 0 {
            String::new()
        } else {
            format!(":{}", self.sub)
        };
        format!("{MARK}{kind}{index}{sub}{MARK}")
    }

    fn next_placeholder(&mut self, node: usize) -> usize {
        self.indexes
            .entry(node)
            .or_default()
            .push(self.placeholders);
        self.placeholders += 1;
        self.placeholders - 1
    }
}

/// The messages of a component.
#[derive(Default)]
pub(super) struct Messages {
    entries: Vec<Entry>,
    blocks: Vec<Block>,
}

/// An element that is a placeholder of a message.
pub(super) struct Tag {
    block: usize,
    index: usize,
    close: String,
    structural: Option<usize>,
}

/// A view that is a placeholder of a message.
struct SubTemplate {
    block: usize,
    index: usize,
    sub: usize,
    close: String,
    outer: Option<usize>,
    structural: bool,
}

fn literal(s: &str) -> String {
    let escaped = |c: char| format!("\\u{:04X}", c as u32);
    let ngsp = '\u{E500}';
    dart_string(s)
        .replace(MARK, &escaped(MARK))
        .replace(ngsp, &escaped(ngsp))
}

fn target_of(parent: &Parent) -> String {
    match parent {
        Parent::Host => "ngx.I18nTarget.element(host)".to_string(),
        Parent::Element(e) => format!("ngx.I18nTarget.element({e})"),
        Parent::Root => "ngx.I18nTarget.list(i18nRoot)".to_string(),
        Parent::Slot(s) => format!("ngx.I18nTarget.list({s}.add)"),
        _ => "ngx.I18nTarget.list((_) {})".to_string(),
    }
}

fn parts(ast: &Expr) -> (Vec<&str>, Vec<&Expr>) {
    match &ast.ast {
        Ast::Interpolation {
            strings,
            expressions,
        } => (
            strings.iter().map(|s| &**s).collect(),
            expressions.iter().collect(),
        ),
        _ => (vec!["", ""], vec![ast]),
    }
}

/// A branch of a block, by its [`node_key`], and the content slot it goes to.
pub(super) type BranchSlot = (usize, Option<usize>);

/// Identifies a node, or a branch of a block, while the template is alive.
pub(super) fn node_key<T>(n: &T) -> usize {
    std::ptr::from_ref(n).addr()
}

impl<'a> Component<'a> {
    fn new_message(&mut self, message: &Arc<Message>, kind: Kind) -> usize {
        let entries = &mut self.messages.entries;
        entries.push(Entry {
            message: Arc::clone(message),
            name: format!("_i18n{}", entries.len()),
            kind,
            parameters: FxHashMap::default(),
            postprocessing: BTreeMap::new(),
            messages: FxHashMap::default(),
            templates: 0,
        });
        entries.len() - 1
    }

    /// The code that reads a message.
    fn message_ref(&self, entry: usize) -> String {
        format!(
            "{}.{}",
            self.root_class(),
            self.messages.entries[entry].name
        )
    }

    fn parameter(&mut self, block: usize, placeholder: &str, value: String) {
        let entry = self.messages.blocks[block].entry;
        self.messages.entries[entry]
            .parameters
            .entry(public_name(placeholder))
            .or_default()
            .push(value);
    }

    /// Declares the messages in the component view.
    pub(super) fn emit_messages(&mut self, root: ViewId) {
        for i in 0..self.messages.entries.len() {
            let code = self.message_code(i);
            let m = &self.messages.entries[i];
            let member = match m.kind {
                Kind::Object => format!(
                    "static final ngx.I18nMessage {} = ngx.I18nMessage({code});",
                    m.name
                ),
                Kind::Text => format!("static final String {} = {code};", m.name),
            };
            self.member(root, member);
        }
    }

    fn message_code(&self, entry: usize) -> String {
        let m = &self.messages.entries[entry];
        let localized = m.message.localize();
        let mut postprocessing = BTreeMap::new();
        let mut lists = false;
        let mut values = Vec::new();
        for name in &localized.placeholders {
            values.push(if let Some(messages) = m.messages.get(name) {
                let refs: Vec<String> = messages.iter().map(|m| self.message_ref(*m)).collect();
                if let [single] = refs.as_slice() {
                    single.clone()
                } else {
                    postprocessing.insert(name.clone(), format!("<String>[{}]", refs.join(", ")));
                    literal(&format!("{MARK}I18N_EXP_{name}{MARK}"))
                }
            } else {
                match m.parameters.get(name).map(Vec::as_slice) {
                    None => "null".to_string(),
                    Some([single]) => literal(single),
                    Some(list) => {
                        lists = true;
                        literal(&format!("[{}]", list.join("|")))
                    }
                }
            });
        }
        postprocessing.extend(
            m.postprocessing
                .iter()
                .map(|(k, v)| (k.clone(), literal(v))),
        );
        let list = |l: &[String]| l.iter().map(|s| literal(s)).collect::<Vec<_>>().join(", ");
        let mut code = format!(
            "ngx.$localize(const ngx.TemplateStringsArray(<String>[{}], <String>[{}])",
            list(&localized.cooked),
            list(&localized.raw)
        );
        if !values.is_empty() {
            code.push_str(&format!(", <Object?>[{}]", values.join(", ")));
        }
        code.push(')');
        if !lists && postprocessing.is_empty() {
            return code;
        }
        let map: Vec<String> = postprocessing
            .iter()
            .map(|(k, v)| format!("{}: {v}", dart_string(k)))
            .collect();
        let map = if map.is_empty() {
            String::new()
        } else {
            format!(", <String, Object>{{{}}}", map.join(", "))
        };
        format!("ngx.i18nPostprocess({code}{map})")
    }

    fn start_block(&mut self, v: ViewId, entry: usize, sub: usize) -> Parent {
        let field = self.next(v, "_ib");
        self.field(v, format!("late final ngx.I18nBlock {field};"));
        let message = self.message_ref(entry);
        self.create(
            v,
            format!("{field} = ngx.I18nBlock(this, {message}, {sub});"),
        );
        self.messages.blocks.push(Block {
            view: v,
            entry,
            field: field.clone(),
            sub,
            placeholders: 0,
            expressions: 0,
            structural: None,
            after_end: Vec::new(),
            indexes: FxHashMap::default(),
        });
        Parent::Message {
            block: self.messages.blocks.len() - 1,
            field,
            placeholder: None,
        }
    }

    pub(super) fn end_block(&mut self, parent: &Parent, target: &str) {
        let Parent::Message { block, field, .. } = parent else {
            return;
        };
        let b = &mut self.messages.blocks[*block];
        let (v, expressions, lines) = (b.view, b.expressions, std::mem::take(&mut b.after_end));
        self.create(v, format!("{field}.end({target});"));
        lines.into_iter().for_each(|l| self.create(v, l));
        if expressions > 0 {
            self.update(v, format!("{field}.apply();"));
        }
    }

    /// Ends the message of an element whose nodes go to `parent`.
    pub(super) fn end_block_in(&mut self, message: &Parent, parent: &Parent) {
        self.end_block(message, &target_of(parent));
    }

    /// Adds a line after the end of the message.
    pub(super) fn after_message(&mut self, parent: &Parent, line: String) {
        if let Parent::Message { block, .. } = parent {
            self.messages.blocks[*block].after_end.push(line);
        }
    }

    /// Starts the message of a node. Returns where its children go.
    pub(super) fn start_message(&mut self, v: ViewId, meta: Option<&Meta>) -> Option<Parent> {
        let message = meta?.message()?;
        let entry = self.new_message(message, Kind::Object);
        Some(self.start_block(v, entry, 0))
    }

    /// Opens an element that is a placeholder of the message around it.
    pub(super) fn open_tag(
        &mut self,
        parent: &Parent,
        node: usize,
        meta: Option<&Meta>,
    ) -> Option<Tag> {
        let (Parent::Message { block, .. }, Some(Meta::Tag { start, close })) = (parent, meta)
        else {
            return None;
        };
        let b = &mut self.messages.blocks[*block];
        let index = b.next_placeholder(node);
        let structural = b.structural.take();
        let mut value = b.mark("#", index);
        if close.is_empty() {
            value += &b.mark("/#", index);
        }
        if let Some(s) = structural {
            let mut template = b.mark("*", s);
            if close.is_empty() {
                template += &b.mark("/*", s);
                value = format!("{template}{value}{template}");
            } else {
                value = format!("{template}{value}");
            }
        }
        self.parameter(*block, start, value);
        Some(Tag {
            block: *block,
            index,
            close: close.clone(),
            structural,
        })
    }

    pub(super) fn close_tag(&mut self, tag: Option<Tag>) {
        let Some(t) = tag.filter(|t| !t.close.is_empty()) else {
            return;
        };
        let b = &self.messages.blocks[t.block];
        let mut value = b.mark("/#", t.index);
        if let Some(s) = t.structural {
            value += &b.mark("/*", s);
        }
        self.parameter(t.block, &t.close, value);
    }

    /// Gives the node of a placeholder to the message.
    pub(super) fn message_node(&mut self, v: ViewId, tag: &Tag, member: &str, arguments: &str) {
        let field = &self.messages.blocks[tag.block].field;
        let line = format!("{field}.{member}({}, {arguments});", tag.index);
        self.create(v, line);
    }

    /// Where the children of an element placeholder go.
    pub(super) fn tag_parent(&self, tag: &Tag) -> Parent {
        let field = self.messages.blocks[tag.block].field.clone();
        Parent::Message {
            block: tag.block,
            field,
            placeholder: Some(tag.index),
        }
    }

    fn open_template(
        &mut self,
        v: ViewId,
        parent: &Parent,
        node: usize,
        meta: Option<&Meta>,
        anchor: &str,
        structural: bool,
    ) -> Option<SubTemplate> {
        let Parent::Message { block, field, .. } = parent else {
            return None;
        };
        let (Meta::Tag { start, close } | Meta::Block { start, close }) = meta? else {
            return None;
        };
        let index = self.messages.blocks[*block].next_placeholder(node);
        self.create(v, format!("{field}.element({index}, {anchor});"));
        let entry = self.messages.blocks[*block].entry;
        self.messages.entries[entry].templates += 1;
        let sub = self.messages.entries[entry].templates;
        let mut template = SubTemplate {
            block: *block,
            index,
            sub,
            close: close.clone(),
            outer: None,
            structural,
        };
        if structural {
            return Some(template);
        }
        let b = &mut self.messages.blocks[*block];
        template.outer = b.structural.take();
        if let Some(o) = template.outer {
            let mut value = b.mark("*", o);
            if close.is_empty() {
                value += &b.mark("/*", o);
            }
            self.parameter(*block, start, value);
        }
        let mut value = format!("{MARK}*{index}:{sub}{MARK}");
        if close.is_empty() {
            value += &format!("{MARK}/*{index}:{sub}{MARK}");
        }
        self.parameter(*block, start, value);
        Some(template)
    }

    fn close_template(&mut self, t: &SubTemplate) {
        if t.structural || t.close.is_empty() {
            return;
        }
        self.parameter(
            t.block,
            &t.close,
            format!("{MARK}/*{}:{}{MARK}", t.index, t.sub),
        );
        if let Some(o) = t.outer {
            let value = self.messages.blocks[t.block].mark("/*", o);
            self.parameter(t.block, &t.close, value);
        }
    }

    /// Builds an embedded view of `v`, as a part of the message when it has an anchor there.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn build_in_message(
        &mut self,
        v: ViewId,
        view: ViewId,
        nodes: &'a [Node],
        parent: &Parent,
        node: usize,
        meta: Option<&Meta>,
        anchor: Option<&str>,
        structural: bool,
    ) {
        let template =
            anchor.and_then(|a| self.open_template(v, parent, node, meta, a, structural));
        let Some(t) = template else {
            self.build(view, nodes, &Parent::Root);
            return;
        };
        let entry = self.messages.blocks[t.block].entry;
        let inner = self.start_block(view, entry, t.sub);
        if let (true, Parent::Message { block, .. }) = (t.structural, &inner) {
            self.messages.blocks[*block].structural = Some(t.index);
        }
        self.build(view, nodes, &inner);
        self.end_block_in(&inner, &Parent::Root);
        self.close_template(&t);
    }

    /// Builds the view of a template that is a message.
    pub(super) fn build_message(&mut self, view: ViewId, nodes: &'a [Node], meta: &Meta) {
        let Some(message) = self.start_message(view, Some(meta)) else {
            return;
        };
        self.build(view, nodes, &message);
        self.end_block_in(&message, &Parent::Root);
    }

    /// The anchor of a block that is a placeholder of the message around it.
    pub(super) fn block_anchor(
        &mut self,
        v: ViewId,
        parent: &Parent,
        meta: Option<&Meta>,
    ) -> Option<String> {
        if !matches!(
            (parent, meta),
            (Parent::Message { .. }, Some(Meta::Block { .. }))
        ) {
            return None;
        }
        let anchor = self.next(v, "a");
        self.create(v, format!("final {anchor} = nr.createComment('');"));
        Some(anchor)
    }

    /// An anchor for each branch that is a placeholder or goes to a slot of its
    /// own. Empty when the branches share one.
    pub(super) fn branch_anchors(
        &mut self,
        v: ViewId,
        parent: &Parent,
        metas: &[Option<&Meta>],
    ) -> Vec<String> {
        if let Parent::Branches(branches) = parent {
            return branches.iter().map(|p| self.anchor(v, p)).collect();
        }
        if !metas.iter().all(|m| matches!(m, Some(Meta::Block { .. }))) {
            return Vec::new();
        }
        metas
            .iter()
            .filter_map(|m| self.block_anchor(v, parent, *m))
            .collect()
    }

    /// Generates `<ng-content>` in a message. Returns whether it is a placeholder.
    pub(super) fn message_content(
        &mut self,
        v: ViewId,
        n: &Content,
        parent: &Parent,
        node: usize,
        component: &str,
    ) -> bool {
        let Some(tag) = self.open_tag(parent, node, n.i18n.as_ref()) else {
            return false;
        };
        self.message_node(
            v,
            &tag,
            "projection",
            &format!("{component}.projectedNodes({})", n.slot),
        );
        self.close_tag(Some(tag));
        if !n.children.iter().all(Node::is_blank) {
            self.error(
                n.offset,
                "Fallback content of <ng-content> inside an i18n message is not supported",
            );
        }
        true
    }

    /// The function that sends the nodes of a message to the slots of a
    /// component. Text and the other items without a placeholder go to `text_slot`.
    /// `slots_of` gives the branches of a block with their slots.
    pub(super) fn message_route(
        &self,
        parent: &Parent,
        children: &[(&Node, Option<usize>)],
        slots_of: &dyn Fn(&Node) -> Option<Vec<BranchSlot>>,
        slots: &[String],
        text_slot: Option<usize>,
        prefix: &str,
    ) -> String {
        fn collect(
            b: &Block,
            n: &Node,
            slot: Option<usize>,
            slots_of: &dyn Fn(&Node) -> Option<Vec<BranchSlot>>,
            out: &mut Vec<(Option<usize>, Vec<usize>)>,
        ) {
            let parts = slots_of(n).unwrap_or_else(|| vec![(node_key(n), slot)]);
            for (key, slot) in parts {
                for i in b.indexes.get(&key).into_iter().flatten() {
                    match out.iter_mut().find(|(s, _)| *s == slot) {
                        Some((_, indexes)) => indexes.push(*i),
                        None => out.push((slot, vec![*i])),
                    }
                }
            }
            if let Node::Element(e) = n
                && split_ns_name(&e.name).1 == "ng-container"
            {
                let children = e.children.iter();
                children.for_each(|c| collect(b, c, slot, slots_of, out));
            }
        }
        let Parent::Message { block, .. } = parent else {
            return String::new();
        };
        let mut by_slot = Vec::new();
        for (n, slot) in children {
            collect(
                &self.messages.blocks[*block],
                n,
                *slot,
                slots_of,
                &mut by_slot,
            );
        }
        let mut out = format!("(Object item, int ph) {{{prefix}");
        let mut first = true;
        for (slot, indexes) in by_slot.iter().filter(|(s, _)| *s != text_slot) {
            let condition: Vec<String> = indexes.iter().map(|i| format!("ph == {i}")).collect();
            let add = slot.map_or(String::new(), |s| format!(" {}.add(item); ", slots[s]));
            let start = if first { " " } else { " else " };
            out.push_str(&format!("{start}if ({}) {{{add}}}", condition.join(" || ")));
            first = false;
        }
        match text_slot {
            Some(w) if first => out.push_str(&format!(" {}.add(item); ", slots[w])),
            Some(w) => out.push_str(&format!(" else {{ {}.add(item); }} ", slots[w])),
            None if !first => out.push(' '),
            None => {}
        }
        out.push('}');
        out
    }

    /// Updates an expression of the message.
    fn message_expression(
        &mut self,
        v: ViewId,
        block: usize,
        ast: &Expr,
        injector: &str,
    ) -> String {
        let b = &mut self.messages.blocks[block];
        let (index, field) = (b.expressions, b.field.clone());
        b.expressions += 1;
        let mark = b.mark("", index);
        let code = self.value(v, ast, injector);
        self.update(v, format!("{field}.exp({index}, {code});"));
        mark
    }

    pub(super) fn message_text(
        &mut self,
        v: ViewId,
        ast: &Expr,
        names: &[String],
        block: usize,
        injector: &str,
    ) {
        for (i, e) in parts(ast).1.into_iter().enumerate() {
            let mark = self.message_expression(v, block, e, injector);
            if let Some(name) = names.get(i) {
                self.parameter(block, name, mark);
            }
        }
    }

    pub(super) fn icu(&mut self, v: ViewId, n: &Icu, parent: &Parent, injector: &str) {
        let own = if matches!(parent, Parent::Message { .. }) {
            None
        } else {
            let entry = self.new_message(&n.message, Kind::Object);
            Some(self.start_block(v, entry, 0))
        };
        let Parent::Message { block, .. } = own.as_ref().unwrap_or(parent) else {
            return;
        };
        let block = *block;
        let root = self.messages.blocks[block].entry;
        let mut target = root;
        if n.message.id != self.messages.entries[root].message.id {
            target = self.new_message(&n.message, Kind::Text);
            let name = public_name(&n.message.icu_name);
            self.messages.entries[root]
                .messages
                .entry(name)
                .or_default()
                .push(target);
        }
        for (name, ast) in &n.variables {
            let value = self.icu_value(v, block, ast, injector);
            self.messages.entries[target]
                .postprocessing
                .insert(public_name(name), value);
        }
        for (name, node) in &n.placeholders {
            let value = match node {
                Node::BoundText(ast, _) => self.icu_value(v, block, ast, injector),
                Node::Text(t) => t.clone(),
                _ => continue,
            };
            self.messages.entries[target]
                .postprocessing
                .insert(public_name(name), value);
        }
        if let Some(b) = own {
            self.end_block_in(&b, parent);
        }
    }

    fn icu_value(&mut self, v: ViewId, block: usize, ast: &Expr, injector: &str) -> String {
        let (strings, expressions) = parts(ast);
        let mut out = strings.first().copied().unwrap_or("").to_string();
        for (i, e) in expressions.into_iter().enumerate() {
            out += &self.message_expression(v, block, e, injector);
            out.push_str(strings.get(i + 1).copied().unwrap_or(""));
        }
        out
    }

    /// The value of a fixed attribute. Each use declares a message of its own.
    pub(super) fn attribute_value(&mut self, a: &TextAttribute) -> String {
        match &a.i18n {
            None => dart_string(&a.value),
            Some(m) => {
                let entry = self.new_message(m, Kind::Text);
                self.message_ref(entry)
            }
        }
    }

    pub(super) fn binding_value(
        &mut self,
        v: ViewId,
        b: &BoundAttribute,
        injector: &str,
    ) -> String {
        let (Some(message), Ast::Interpolation { expressions, .. }) = (&b.i18n, &b.value.ast)
        else {
            return self.value(v, &b.value, injector);
        };
        let entry = self.new_message(message, Kind::Object);
        let mut names = Vec::new();
        for n in &message.nodes {
            match n {
                i18n::Node::Placeholder { name, .. } => names.push(name),
                i18n::Node::Container(c) => names.extend(c.iter().filter_map(|n| match n {
                    i18n::Node::Placeholder { name, .. } => Some(name),
                    _ => None,
                })),
                _ => {}
            }
        }
        let mut values = Vec::new();
        for (i, e) in expressions.iter().enumerate() {
            if let Some(name) = names.get(i) {
                let parameters = &mut self.messages.entries[entry].parameters;
                parameters
                    .entry(public_name(name))
                    .or_default()
                    .push(format!("{MARK}{i}{MARK}"));
            }
            values.push(self.value(v, e, injector));
        }
        let message = self.message_ref(entry);
        match values.as_slice() {
            [a] => format!("{message}.attribute1({a})"),
            [a, b] => format!("{message}.attribute2({a}, {b})"),
            all => format!("{message}.attribute(<Object?>[{}])", all.join(", ")),
        }
    }
}

/// Whether a node is a placeholder of the message around it.
pub(super) fn is_placeholder(parent: &Parent, meta: Option<&Meta>) -> bool {
    matches!(
        (parent, meta),
        (
            Parent::Message { .. },
            Some(Meta::Tag { .. } | Meta::Block { .. })
        )
    )
}
