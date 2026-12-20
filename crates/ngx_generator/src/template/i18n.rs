//! Messages of templates marked with `i18n`.
//!
//! The official compiler visits the tree twice, before and after it removes
//! white space. The first visit fixes the identifiers of a message, the second
//! one its text.

use std::sync::Arc;

use rustc_hash::FxHashMap;

use super::message_id::{message_id, sha1};
use super::ml::{self, Parsed, TemplateError, TextPart};
use crate::names::trim;

/// A part of a message.
#[derive(Debug)]
pub enum Node {
    Text(String),
    Container(Vec<Node>),
    Icu(Icu),
    Tag {
        start: String,
        close: String,
        children: Vec<Node>,
        is_void: bool,
    },
    Placeholder {
        value: String,
        name: String,
    },
    IcuPlaceholder {
        value: Icu,
        name: String,
    },
    Block {
        start: String,
        close: String,
        children: Vec<Node>,
    },
}

/// `{expression, kind, case {...}}`.
#[derive(Debug)]
pub struct Icu {
    expression: String,
    kind: String,
    cases: Vec<(String, Node)>,
    placeholder: Option<String>,
}

/// A message to translate.
#[derive(Debug, Default)]
pub struct Message {
    pub nodes: Vec<Node>,
    /// The source of each placeholder and its offset.
    pub placeholders: Vec<(String, String, usize)>,
    messages: Vec<(String, Arc<Message>)>,
    meaning: String,
    description: String,
    custom_id: String,
    pub id: String,
    legacy_ids: Vec<String>,
    /// The placeholder of the ICU message this message holds.
    pub icu_name: String,
}

/// What a node of the template is in its message.
#[derive(Clone, Debug)]
pub enum Meta {
    /// The node holds a message.
    Message(Arc<Message>),
    Tag {
        start: String,
        close: String,
    },
    Block {
        start: String,
        close: String,
    },
    /// A text, with the names of its placeholders.
    Text(Vec<String>),
    Icu,
    IcuPlaceholder {
        name: String,
        previous: Option<Arc<Message>>,
    },
}

impl Meta {
    /// The message of the node.
    pub fn message(&self) -> Option<&Arc<Message>> {
        if let Meta::Message(m) = self {
            Some(m)
        } else {
            None
        }
    }
}

fn set<T>(map: &mut Vec<(String, T)>, key: String, value: T) {
    match map.iter_mut().find(|(k, _)| *k == key) {
        Some(e) => e.1 = value,
        None => map.push((key, value)),
    }
}

// ---------------------------------------------------------------------------
// Text forms of a message
// ---------------------------------------------------------------------------

/// The public form of the name of a placeholder.
pub fn public_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.to_uppercase().chars() {
        if c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_' {
            out.push(c);
        } else {
            (0..c.len_utf16()).for_each(|_| out.push('_'));
        }
    }
    out
}

fn join(nodes: &[Node], separator: &str, f: &impl Fn(&Node) -> String) -> String {
    nodes.iter().map(f).collect::<Vec<_>>().join(separator)
}

/// The form that the identifiers of a message are computed from.
fn serialize(n: &Node, with_expression: bool) -> String {
    let each = |n: &Node| serialize(n, with_expression);
    let icu = |i: &Icu| {
        let cases: Vec<String> = i
            .cases
            .iter()
            .map(|(k, n)| format!("{k} {{{}}}", each(n)))
            .collect();
        let expression = if with_expression {
            format!("{}, ", i.expression)
        } else {
            String::new()
        };
        format!("{{{expression}{}, {}}}", i.kind, cases.join(", "))
    };
    match n {
        Node::Text(t) => t.clone(),
        Node::Container(c) => format!("[{}]", join(c, ", ", &each)),
        Node::Icu(i) => icu(i),
        Node::Tag {
            start,
            is_void: true,
            ..
        } => format!("<ph tag name=\"{start}\"/>"),
        Node::Tag {
            start,
            close,
            children,
            ..
        } => {
            format!(
                "<ph tag name=\"{start}\">{}</ph name=\"{close}\">",
                join(children, ", ", &each)
            )
        }
        Node::Placeholder { value, name } if value.is_empty() => format!("<ph name=\"{name}\"/>"),
        Node::Placeholder { value, name } => format!("<ph name=\"{name}\">{value}</ph>"),
        Node::IcuPlaceholder { value, name } => {
            format!("<ph icu name=\"{name}\">{}</ph>", icu(value))
        }
        Node::Block {
            start,
            close,
            children,
        } => {
            format!(
                "<ph block name=\"{start}\">{}</ph name=\"{close}\">",
                join(children, ", ", &each)
            )
        }
    }
}

/// The text of a message with its placeholders, as in `{$NAME}` when `internal`.
fn message_text(n: &Node, internal: bool) -> String {
    let each = |n: &Node| message_text(n, internal);
    let placeholder = |name: &str| {
        if internal {
            format!("{{${name}}}")
        } else {
            format!("{{{}}}", public_name(name))
        }
    };
    match n {
        Node::Text(t) => t.clone(),
        Node::Container(c) => join(c, "", &each),
        Node::Icu(i) => {
            let cases: Vec<String> = i
                .cases
                .iter()
                .map(|(k, n)| format!("{k} {{{}}}", each(n)))
                .collect();
            let expression = i.placeholder.as_deref().unwrap_or("undefined");
            format!("{{{expression}, {}, {}}}", i.kind, cases.join(" "))
        }
        Node::Tag {
            start,
            is_void: true,
            ..
        } if !internal => placeholder(start),
        Node::Tag {
            start,
            close,
            children,
            ..
        }
        | Node::Block {
            start,
            close,
            children,
        } => {
            format!(
                "{}{}{}",
                placeholder(start),
                join(children, "", &each),
                placeholder(close)
            )
        }
        Node::Placeholder { name, .. } | Node::IcuPlaceholder { name, .. } => placeholder(name),
    }
}

/// The arguments of `$localize` for a message.
pub struct Localized {
    pub cooked: Vec<String>,
    pub raw: Vec<String>,
    pub placeholders: Vec<String>,
}

enum Piece {
    Literal(String),
    Placeholder(String, Option<Arc<Message>>),
}

impl Message {
    fn decimal_digest(&self) -> String {
        let text: String = self.nodes.iter().map(|n| serialize(n, false)).collect();
        message_id(&text, &self.meaning)
    }

    fn digest(&self) -> String {
        let text: String = self.nodes.iter().map(|n| serialize(n, true)).collect();
        sha1(&format!("{text}[{}]", self.meaning))
    }

    fn pieces(&self, nodes: &[Node], out: &mut Vec<Piece>) {
        let mark = |name: &str| Piece::Placeholder(public_name(name), None);
        for n in nodes {
            match n {
                Node::Text(t) => match out.last_mut() {
                    Some(Piece::Literal(l)) => l.push_str(t),
                    _ => out.push(Piece::Literal(t.clone())),
                },
                Node::Container(c) => self.pieces(c, out),
                Node::Icu(_) => out.push(Piece::Literal(message_text(n, false))),
                Node::Tag {
                    start,
                    is_void: true,
                    ..
                } => out.push(mark(start)),
                Node::Tag {
                    start,
                    close,
                    children,
                    ..
                }
                | Node::Block {
                    start,
                    close,
                    children,
                } => {
                    out.push(mark(start));
                    self.pieces(children, out);
                    out.push(mark(close));
                }
                Node::Placeholder { name, .. } => out.push(mark(name)),
                Node::IcuPlaceholder { name, .. } => {
                    let message = self
                        .messages
                        .iter()
                        .find(|(n, _)| n == name)
                        .map(|(_, m)| Arc::clone(m));
                    out.push(Piece::Placeholder(public_name(name), message));
                }
            }
        }
    }

    /// Splits the message around its placeholders.
    pub fn localize(&self) -> Localized {
        let mut pieces = Vec::new();
        self.pieces(&self.nodes, &mut pieces);
        let is_placeholder = |p: Option<&Piece>| matches!(p, Some(Piece::Placeholder(..)));
        let mut parts = Vec::new();
        let mut placeholders = Vec::new();
        if is_placeholder(pieces.first()) {
            parts.push(String::new());
        }
        for (i, p) in pieces.iter().enumerate() {
            match p {
                Piece::Literal(l) => parts.push(l.clone()),
                Piece::Placeholder(name, message) => {
                    placeholders.push((name.clone(), message.clone()));
                    if i > 0 && is_placeholder(pieces.get(i - 1)) {
                        parts.push(String::new());
                    }
                }
            }
        }
        if is_placeholder(pieces.last()) {
            parts.push(String::new());
        }
        let mut head = self.description.clone();
        if !self.meaning.is_empty() {
            head = format!("{}|{head}", self.meaning);
        }
        if !self.custom_id.is_empty() {
            head = format!("{head}@@{}", self.custom_id);
        }
        for id in &self.legacy_ids {
            head.push('\u{241F}');
            head.push_str(id);
        }
        let mut blocks = vec![head];
        for (name, message) in &placeholders {
            let mut block = name.clone();
            if let Some(m) = message.as_ref().filter(|m| m.legacy_ids.is_empty()) {
                let text: String = m.nodes.iter().map(|n| message_text(n, true)).collect();
                block.push_str("@@");
                block.push_str(&message_id(&text, &m.meaning));
            }
            blocks.push(block);
        }
        let (cooked, raw) = blocks
            .iter()
            .zip(&parts)
            .map(|(b, p)| cooked_and_raw(b, p))
            .unzip();
        Localized {
            cooked,
            raw,
            placeholders: placeholders.into_iter().map(|(n, _)| n).collect(),
        }
    }
}

fn cooked_and_raw(block: &str, part: &str) -> (String, String) {
    let escape = |s: &str| s.replace('\\', "\\\\");
    let template = |s: String| s.replace('`', "\\`").replace("${", "$\\{");
    if block.is_empty() {
        let raw = escape(part);
        let raw = if raw.starts_with(':') {
            format!("\\{raw}")
        } else {
            raw
        };
        return (part.to_string(), template(raw));
    }
    let raw = format!(":{}:{}", escape(block).replace(':', "\\:"), escape(part));
    (format!(":{block}:{part}"), template(raw))
}

// ---------------------------------------------------------------------------
// Names of placeholders
// ---------------------------------------------------------------------------

fn tag_placeholder(tag: &str) -> String {
    let tag = tag.to_uppercase();
    let known = match tag.as_str() {
        "A" => "LINK",
        "B" => "BOLD_TEXT",
        "BR" => "LINE_BREAK",
        "EM" => "EMPHASISED_TEXT",
        "H1" => "HEADING_LEVEL1",
        "H2" => "HEADING_LEVEL2",
        "H3" => "HEADING_LEVEL3",
        "H4" => "HEADING_LEVEL4",
        "H5" => "HEADING_LEVEL5",
        "H6" => "HEADING_LEVEL6",
        "HR" => "HORIZONTAL_RULE",
        "I" => "ITALIC_TEXT",
        "LI" => "LIST_ITEM",
        "LINK" => "MEDIA_LINK",
        "OL" => "ORDERED_LIST",
        "P" => "PARAGRAPH",
        "Q" => "QUOTATION",
        "S" => "STRIKETHROUGH_TEXT",
        "SMALL" => "SMALL_TEXT",
        "SUB" => "SUBSTRIPT",
        "SUP" => "SUPERSCRIPT",
        "TBODY" => "TABLE_BODY",
        "TD" => "TABLE_CELL",
        "TFOOT" => "TABLE_FOOTER",
        "TH" => "TABLE_HEADER_CELL",
        "THEAD" => "TABLE_HEADER",
        "TR" => "TABLE_ROW",
        "TT" => "MONOSPACED_TEXT",
        "U" => "UNDERLINED_TEXT",
        "UL" => "UNORDERED_LIST",
        _ => return format!("TAG_{tag}"),
    };
    known.to_string()
}

/// Gives equal parts of a message the same name and the others distinct ones.
#[derive(Default)]
struct Names {
    counts: FxHashMap<String, usize>,
    signatures: FxHashMap<String, String>,
}

impl Names {
    fn unique(&mut self, base: &str) -> String {
        let count = self.counts.entry(base.to_string()).or_insert(0);
        *count += 1;
        if *count == 1 {
            base.to_string()
        } else {
            format!("{base}_{}", *count - 1)
        }
    }

    fn of(&mut self, signature: String, base: &str) -> String {
        if let Some(name) = self.signatures.get(&signature) {
            return name.clone();
        }
        let name = self.unique(base);
        self.signatures.insert(signature, name.clone());
        name
    }

    fn start_tag(&mut self, tag: &str, attrs: &[ml::Attribute], is_void: bool) -> String {
        let mut values: Vec<(String, &str)> = Vec::new();
        attrs
            .iter()
            .for_each(|a| set(&mut values, a.name.clone(), a.value.as_str()));
        values.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
        let attrs: String = values.iter().map(|(k, v)| format!(" {k}={v}")).collect();
        let end = if is_void {
            "/>".to_string()
        } else {
            format!("></{tag}>")
        };
        let base = tag_placeholder(tag);
        let base = if is_void {
            base
        } else {
            format!("START_{base}")
        };
        self.of(format!("<{tag}{attrs}{end}"), &base)
    }

    fn close_tag(&mut self, tag: &str) -> String {
        self.of(
            format!("</{tag}>"),
            &format!("CLOSE_{}", tag_placeholder(tag)),
        )
    }

    fn content(&mut self, name: &str, content: &str) -> String {
        let name = name.to_uppercase();
        self.of(format!("PH: {name}={content}"), &name)
    }

    fn block(&mut self, name: &str, mut parameters: Vec<&str>, open: bool) -> String {
        parameters.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        let list = if parameters.is_empty() {
            String::new()
        } else {
            format!(" ({})", parameters.join("; "))
        };
        let mut base = String::new();
        for c in name.to_uppercase().chars() {
            if c.is_ascii_uppercase() || c.is_ascii_digit() {
                base.push(c);
            } else {
                (0..c.len_utf16()).for_each(|_| base.push('_'));
            }
        }
        if open {
            self.of(
                format!("@{name}{list} {{}}"),
                &format!("START_BLOCK_{base}"),
            )
        } else {
            self.of(
                format!("@close_{name} {{}}"),
                &format!("CLOSE_BLOCK_{base}"),
            )
        }
    }
}

/// The name in a comment such as `// i18n(ph="name")` of an expression.
fn custom_name(expression: &str) -> Option<&str> {
    let after =
        |text: &'static str, from: usize| Some(expression[from..].find(text)? + from + text.len());
    let first = after(
        "=",
        after("ph", after("(", after("i18n", after("//", 0)?)?)?)?,
    )?;
    let last = expression.rfind(')')?;
    let quote = |from: usize, q: char| {
        expression[from..]
            .find(q)
            .map(|n| n + from)
            .filter(|n| *n < last)
    };
    // The official pattern takes the last quote that has a pair before the parenthesis.
    let (start, end) = expression[first..]
        .char_indices()
        .filter(|(_, c)| matches!(c, '"' | '\''))
        .filter_map(|(i, q)| Some((first + i + 1, quote(first + i + 1, q)?)))
        .next_back()?;
    Some(&expression[start..end]).filter(|n| !n.is_empty())
}

// ---------------------------------------------------------------------------
// Messages from the HTML tree
// ---------------------------------------------------------------------------

struct Builder<'a> {
    src: &'a str,
    /// Whether the nodes keep what they are in the message.
    mark: bool,
    is_icu: bool,
    depth: usize,
    names: Names,
    placeholders: Vec<(String, String, usize)>,
    messages: Vec<(String, Arc<Message>)>,
}

/// What a message is built from.
enum Source<'n> {
    Nodes(&'n mut [ml::Node]),
    Expansion(&'n mut ml::Expansion),
    Attribute(&'n ml::Attribute),
}

impl<'a> Builder<'a> {
    fn build(src: &'a str, source: Source<'_>, mark: bool) -> Parsed<Message> {
        let mut b = Builder {
            src,
            mark,
            is_icu: match &source {
                Source::Nodes(n) => matches!(n, [ml::Node::Expansion(_)]),
                Source::Expansion(_) => true,
                Source::Attribute(_) => false,
            },
            depth: 0,
            names: Names::default(),
            placeholders: Vec::new(),
            messages: Vec::new(),
        };
        let nodes = match source {
            Source::Nodes(n) => b.nodes(n)?,
            Source::Expansion(x) => vec![b.expansion(x)?],
            Source::Attribute(a) => {
                let parts = ml::text_parts(b.src, &a.source, false)?;
                vec![b.text(parts, &a.value)]
            }
        };
        Ok(Message {
            nodes,
            placeholders: b.placeholders,
            messages: b.messages,
            ..Message::default()
        })
    }

    fn placeholder(&mut self, name: &str, text: String, offset: usize) {
        match self.placeholders.iter_mut().find(|(n, ..)| n == name) {
            Some(p) => (p.1, p.2) = (text, offset),
            None => self.placeholders.push((name.to_string(), text, offset)),
        }
    }

    fn nodes(&mut self, nodes: &mut [ml::Node]) -> Parsed<Vec<Node>> {
        let mut out = Vec::new();
        for n in nodes {
            match n {
                ml::Node::Comment | ml::Node::Let { .. } => {}
                ml::Node::Text {
                    value,
                    source,
                    collapsed,
                    i18n,
                    ..
                } => {
                    let parts = ml::text_parts(self.src, source, *collapsed)?;
                    let node = self.text(parts, value);
                    if self.mark {
                        let mut names = Vec::new();
                        if let Node::Container(c) = &node {
                            names.extend(c.iter().filter_map(|n| match n {
                                Node::Placeholder { name, .. } => Some(name.clone()),
                                _ => None,
                            }));
                        }
                        *i18n = Some(Meta::Text(names));
                    }
                    out.push(node);
                }
                ml::Node::Expansion(x) => out.push(self.expansion(x)?),
                ml::Node::Element(e) => out.push(self.element(e)?),
                ml::Node::Block(b) => out.push(self.block(b)?),
            }
        }
        Ok(out)
    }

    fn text(&mut self, parts: Option<Vec<TextPart>>, value: &str) -> Node {
        let Some(parts) = parts else {
            return Node::Text(value.to_string());
        };
        let mut nodes = Vec::new();
        let mut interpolated = false;
        for p in parts {
            match p {
                TextPart::Text(t) if t.is_empty() => {}
                TextPart::Text(t) => nodes.push(Node::Text(t)),
                TextPart::Expression {
                    text,
                    expression,
                    offset,
                } => {
                    interpolated = true;
                    let base = custom_name(&expression)
                        .unwrap_or("INTERPOLATION")
                        .to_string();
                    let name = self.names.content(&base, &expression);
                    self.placeholder(&name, text, offset);
                    nodes.push(Node::Placeholder {
                        value: expression,
                        name,
                    });
                }
            }
        }
        if interpolated {
            Node::Container(nodes)
        } else {
            nodes.pop().unwrap_or_else(|| Node::Text(value.to_string()))
        }
    }

    fn element(&mut self, e: &mut ml::Element) -> Parsed<Node> {
        let children = self.nodes(&mut e.children)?;
        let is_void = ml::is_void_element(&e.name);
        let start = self.names.start_tag(&e.name, &e.attrs, is_void);
        self.placeholder(
            &start,
            self.src[e.offset..e.start_end].to_string(),
            e.offset,
        );
        let mut close = String::new();
        if !is_void {
            close = self.names.close_tag(&e.name);
            self.placeholder(&close, format!("</{}>", e.name), e.offset);
        }
        if self.mark {
            e.i18n = Some(Meta::Tag {
                start: start.clone(),
                close: close.clone(),
            });
        }
        Ok(Node::Tag {
            start,
            close,
            children,
            is_void,
        })
    }

    fn block(&mut self, b: &mut ml::Block) -> Parsed<Node> {
        let children = self.nodes(&mut b.children)?;
        if b.name == "switch" {
            return Ok(Node::Container(children));
        }
        let parameters = b.parameters.iter().map(|p| p.expression.as_str()).collect();
        let start = self.names.block(&b.name, parameters, true);
        let close = self.names.block(&b.name, Vec::new(), false);
        if self.mark {
            b.i18n = Some(Meta::Block {
                start: start.clone(),
                close: close.clone(),
            });
        }
        Ok(Node::Block {
            start,
            close,
            children,
        })
    }

    fn expansion(&mut self, x: &mut ml::Expansion) -> Parsed<Node> {
        self.depth += 1;
        let mut cases: Vec<(String, Node)> = Vec::new();
        for (value, nodes) in &mut x.cases {
            let nodes = self.nodes(nodes)?;
            set(&mut cases, value.clone(), Node::Container(nodes));
        }
        self.depth -= 1;
        // JavaScript visits the keys that are array indexes first.
        cases.sort_by_key(|(k, _)| array_index(k).unwrap_or(u64::MAX));
        let mut icu = Icu {
            expression: x.switch_value.clone(),
            kind: x.kind.clone(),
            cases,
            placeholder: None,
        };
        if self.is_icu || self.depth > 0 {
            let name = self.names.unique(&format!("VAR_{}", x.kind).to_uppercase());
            self.placeholder(&name, x.switch_value.clone(), x.switch_offset);
            icu.placeholder = Some(name);
            if self.mark {
                x.i18n = Some(Meta::Icu);
            }
            return Ok(Node::Icu(icu));
        }
        let name = self.names.content("ICU", &self.src[x.offset..x.end]);
        let message = Builder::build(self.src, Source::Expansion(x), false)?;
        set(&mut self.messages, name.clone(), Arc::new(message));
        if self.mark {
            let previous = x.i18n.as_ref().and_then(Meta::message).cloned();
            x.i18n = Some(Meta::IcuPlaceholder {
                name: name.clone(),
                previous,
            });
        }
        Ok(Node::IcuPlaceholder { value: icu, name })
    }
}

fn array_index(key: &str) -> Option<u64> {
    let digits = !key.is_empty() && key.len() <= 10 && key.bytes().all(|b| b.is_ascii_digit());
    let n = key
        .parse()
        .ok()
        .filter(|_| digits && (key == "0" || !key.starts_with('0')))?;
    (n <= 4_294_967_294).then_some(n)
}

/// Where the meaning, the description and the identifiers come from.
enum Origin<'m> {
    Attribute(&'m str),
    Message(&'m Message),
    Icu(Option<&'m Arc<Message>>),
}

/// One visit of the tree.
pub(super) struct Visitor<'a> {
    pub src: &'a str,
    /// Whether the `i18n` attributes stay for the next visit.
    pub keep_attributes: bool,
    pub legacy_ids: bool,
    /// Whether the template has messages.
    pub found: bool,
}

/// Splits `meaning|description@@id`.
fn parse_meta(meta: &str) -> (String, String, String) {
    let meta = trim(meta);
    let (text, id) = meta.split_once("@@").unwrap_or((meta, ""));
    match text.split_once('|') {
        Some((meaning, description)) => {
            (meaning.to_string(), description.to_string(), id.to_string())
        }
        // The separator counts even when it is in the identifier.
        None if id.contains('|') => (text.to_string(), String::new(), id.to_string()),
        None => (String::new(), text.to_string(), id.to_string()),
    }
}

pub(super) fn is_marker(name: &str) -> bool {
    name == "i18n" || name.starts_with("i18n-")
}

/// Whether a translation cannot be trusted as the value of an attribute.
fn is_unsafe(element: &str, attribute: &str) -> bool {
    let (element, name) = (element.to_lowercase(), attribute.to_lowercase());
    let sink = matches!(name.as_str(), "innerhtml" | "outerhtml")
        || matches!(
            (element.as_str(), name.as_str()),
            ("iframe", "srcdoc" | "src") | ("embed", "src") | ("object", "codebase" | "data")
        );
    sink || name.len() > 2 && name != "only" && name.starts_with("on")
}

impl Visitor<'_> {
    fn message(&self, source: Source<'_>, origin: &Origin<'_>, mark: bool) -> Parsed<Message> {
        let mut m = Builder::build(self.src, source, mark)?;
        match origin {
            Origin::Attribute(text) => (m.meaning, m.description, m.custom_id) = parse_meta(text),
            Origin::Message(p) => {
                m.meaning.clone_from(&p.meaning);
                m.description.clone_from(&p.description);
                m.custom_id.clone_from(&p.custom_id);
            }
            Origin::Icu(_) => {}
        }
        m.id = match origin {
            _ if !m.custom_id.is_empty() => m.custom_id.clone(),
            Origin::Message(p) if !p.id.is_empty() => p.id.clone(),
            _ => m.decimal_digest(),
        };
        m.legacy_ids = match origin {
            _ if self.legacy_ids => vec![m.digest(), m.decimal_digest()],
            Origin::Message(p) => p.legacy_ids.clone(),
            Origin::Icu(Some(p)) => p.legacy_ids.clone(),
            _ => Vec::new(),
        };
        Ok(m)
    }

    /// Visits the children of a node that holds `message`.
    pub fn nodes(
        &mut self,
        nodes: &mut [ml::Node],
        mut message: Option<&mut Message>,
    ) -> Parsed<()> {
        for n in nodes {
            match n {
                ml::Node::Element(e) => self.element(e)?,
                ml::Node::Block(b) => self.nodes(&mut b.children, message.as_deref_mut())?,
                ml::Node::Expansion(x) => self.expansion(x, message.as_deref_mut())?,
                ml::Node::Text { .. } | ml::Node::Comment | ml::Node::Let { .. } => {}
            }
        }
        Ok(())
    }

    fn expansion(&mut self, x: &mut ml::Expansion, current: Option<&mut Message>) -> Parsed<()> {
        self.found = true;
        let meta = x.i18n.take();
        let message = if let Some(Meta::IcuPlaceholder { name, previous }) = meta {
            let mut m =
                self.message(Source::Expansion(x), &Origin::Icu(previous.as_ref()), false)?;
            m.icu_name.clone_from(&name);
            let m = Arc::new(m);
            if let Some(c) = current {
                set(&mut c.messages, name, Arc::clone(&m));
            }
            m
        } else {
            let origin = match (&current, &meta) {
                (Some(c), _) => Origin::Message(c),
                (None, Some(Meta::Message(m))) => Origin::Message(m),
                (None, None) => Origin::Attribute(""),
                (None, Some(_)) => Origin::Icu(None),
            };
            Arc::new(self.message(Source::Expansion(x), &origin, false)?)
        };
        x.i18n = Some(Meta::Message(message));
        Ok(())
    }

    fn element(&mut self, e: &mut ml::Element) -> Parsed<()> {
        let mut message = None;
        if e.attrs.iter().any(|a| is_marker(&a.name)) {
            self.found = true;
            let mut metas: Vec<(String, String)> = Vec::new();
            for i in 0..e.attrs.len() {
                let a = &e.attrs[i];
                if a.name == "i18n" {
                    let (value, meta) = (a.value.clone(), e.i18n.take());
                    let origin = match &meta {
                        None => Origin::Attribute(&value),
                        Some(Meta::Message(m)) => Origin::Message(m),
                        Some(_) => Origin::Icu(None),
                    };
                    let m = self.message(Source::Nodes(&mut e.children), &origin, true)?;
                    message = (!m.nodes.is_empty()).then_some(m);
                } else if let Some(name) = a.name.strip_prefix("i18n-") {
                    if is_unsafe(&e.name, name) {
                        let text = format!(
                            "Translating attribute '{name}' is disallowed for security reasons."
                        );
                        return Err(TemplateError::new(a.offset, text));
                    }
                    set(&mut metas, name.to_string(), a.value.clone());
                }
            }
            for a in e
                .attrs
                .iter_mut()
                .filter(|a| !is_marker(&a.name) && !a.value.is_empty())
            {
                let Some((_, meta)) = metas.iter().find(|(n, _)| *n == a.name) else {
                    continue;
                };
                let previous = a.i18n.take();
                let origin = previous
                    .as_ref()
                    .map_or(Origin::Attribute(meta), |m| Origin::Message(m));
                a.i18n = Some(Arc::new(self.message(
                    Source::Attribute(&*a),
                    &origin,
                    false,
                )?));
            }
            if !self.keep_attributes {
                e.attrs.retain(|a| !is_marker(&a.name));
            }
        }
        self.nodes(&mut e.children, message.as_mut())?;
        if let Some(m) = message {
            e.i18n = Some(Meta::Message(Arc::new(m)));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{custom_name, parse_meta, public_name};

    #[test]
    fn metadata_has_three_parts() {
        let owned = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        assert_eq!(
            parse_meta(" site|a title@@id "),
            owned("site", "a title", "id")
        );
        assert_eq!(parse_meta("a title"), owned("", "a title", ""));
        assert_eq!(parse_meta("@@id"), owned("", "", "id"));
        assert_eq!(parse_meta(""), owned("", "", ""));
    }

    #[test]
    fn names_of_placeholders() {
        assert_eq!(public_name("start_tag_:svg:g"), "START_TAG__SVG_G");
        assert_eq!(custom_name("x // i18n(ph=\"the name\")"), Some("the name"));
        assert_eq!(custom_name("x // i18n(ph='')"), None);
        assert_eq!(custom_name("a // b"), None);
    }
}
