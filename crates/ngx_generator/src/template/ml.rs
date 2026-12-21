//! HTML lexer and tree builder of component templates.
//!
//! The official compiler reports every error it finds. Here the first one ends
//! the parse, because a template with errors is never generated.

use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

use std::sync::Arc;

use super::entity_table::ENTITIES;
use super::i18n::{Message, Meta};
use super::schema::is_known_tag;
use crate::expr::units;
use crate::names::trim;
use crate::selector::split_ns_name;

/// An error, or an unsupported feature, at a byte offset of the template.
#[derive(Debug)]
pub struct TemplateError {
    pub offset: usize,
    pub message: String,
    pub unsupported: bool,
}

impl TemplateError {
    pub(super) fn new(offset: usize, message: impl Into<String>) -> Self {
        TemplateError {
            offset,
            message: message.into(),
            unsupported: false,
        }
    }

    pub(super) fn unsupported(offset: usize, feature: impl Into<String>) -> Self {
        TemplateError {
            offset,
            message: feature.into(),
            unsupported: true,
        }
    }
}

pub(super) type Parsed<T> = Result<T, TemplateError>;

/// How the lexer reads a text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TextKind {
    /// With interpolations and entities.
    Markup,
    Raw,
    /// A raw text with an entity at its end.
    RawEntity,
}

/// Where a text is in the template.
#[derive(Clone, Copy, Debug)]
pub struct TextSource {
    pub start: usize,
    pub end: usize,
    pub kind: TextKind,
    /// Whether the parser drops the line end at the start.
    pub skip_line: bool,
}

/// An attribute as written.
#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String,
    pub value: String,
    pub offset: usize,
    /// The end of the attribute, after its closing quote.
    pub end: usize,
    pub source: TextSource,
    pub i18n: Option<Arc<Message>>,
}

impl Attribute {
    /// Where the value starts, or the attribute when it has none.
    pub fn value_offset(&self) -> usize {
        if self.source.kind == TextKind::Raw {
            self.offset
        } else {
            self.source.start
        }
    }
}

/// An element of the source.
#[derive(Debug)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<Attribute>,
    pub children: Vec<Node>,
    pub offset: usize,
    /// The end of the start tag.
    pub start_end: usize,
    pub i18n: Option<Meta>,
}

/// An ICU message.
#[derive(Debug)]
pub struct Expansion {
    pub switch_value: String,
    /// Where the value starts, without the white space before it.
    pub switch_offset: usize,
    pub kind: String,
    pub cases: Vec<(String, Vec<Node>)>,
    pub offset: usize,
    pub end: usize,
    pub i18n: Option<Meta>,
}

/// A control flow block.
#[derive(Debug)]
pub struct Block {
    pub name: String,
    pub parameters: Vec<Parameter>,
    pub children: Vec<Node>,
    pub offset: usize,
    /// The end of the opening part, after the brace.
    pub start_end: usize,
    /// Whether the block has no braces.
    pub no_body: bool,
    pub i18n: Option<Meta>,
}

/// A parameter of a block.
#[derive(Debug)]
pub struct Parameter {
    pub expression: String,
    pub offset: usize,
}

/// A node of the source.
#[derive(Debug)]
pub enum Node {
    Element(Element),
    Text {
        value: String,
        offset: usize,
        source: TextSource,
        /// Whether the white space of the value was collapsed.
        collapsed: bool,
        i18n: Option<Meta>,
    },
    Expansion(Box<Expansion>),
    Comment,
    Block(Block),
    Let {
        name: String,
        value: String,
        offset: usize,
        value_offset: usize,
    },
}

impl Node {
    /// Where the node starts.
    pub fn offset(&self) -> usize {
        match self {
            Node::Element(e) => e.offset,
            Node::Text { offset, .. } | Node::Let { offset, .. } => *offset,
            Node::Comment => 0,
            Node::Block(b) => b.offset,
            Node::Expansion(x) => x.offset,
        }
    }

    /// Whether the node is a text of only white space.
    pub fn is_blank_text(&self) -> bool {
        matches!(self, Node::Text { value, .. } if trim(value).is_empty())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Content {
    Parsed,
    Raw,
    EscapableRaw,
}

fn is_void(tag: &str) -> bool {
    matches!(
        tag,
        "base"
            | "meta"
            | "area"
            | "embed"
            | "link"
            | "img"
            | "input"
            | "param"
            | "hr"
            | "br"
            | "source"
            | "track"
            | "wbr"
            | "col"
    )
}

/// Whether an element has no end tag.
pub(super) fn is_void_element(name: &str) -> bool {
    is_void(&tag_key(name))
}

/// The key of the tag table for `tag`: the name itself, or its lower-case form.
fn tag_key(tag: &str) -> Cow<'_, str> {
    if tag == "foreignObject" || !tag.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Borrowed(tag)
    } else {
        Cow::Owned(tag.to_lowercase())
    }
}

fn closed_by_children(tag: &str) -> &'static [&'static str] {
    match tag {
        "p" => &[
            "address",
            "article",
            "aside",
            "blockquote",
            "div",
            "dl",
            "fieldset",
            "footer",
            "form",
            "h1",
            "h2",
            "h3",
            "h4",
            "h5",
            "h6",
            "header",
            "hgroup",
            "hr",
            "main",
            "nav",
            "ol",
            "p",
            "pre",
            "section",
            "table",
            "ul",
        ],
        "thead" | "tbody" => &["tbody", "tfoot"],
        "tfoot" => &["tbody"],
        "tr" => &["tr"],
        "td" | "th" => &["td", "th"],
        "li" => &["li"],
        "dt" | "dd" => &["dt", "dd"],
        "rb" | "rt" | "rp" => &["rb", "rt", "rtc", "rp"],
        "rtc" => &["rb", "rtc", "rp"],
        "optgroup" => &["optgroup"],
        "option" => &["option", "optgroup"],
        _ => &[],
    }
}

fn closed_by_parent(tag: &str) -> bool {
    is_void(tag) || !matches!(tag, "thead" | "dt") && !closed_by_children(tag).is_empty()
}

fn implicit_namespace(tag: &str) -> &'static str {
    match tag {
        "svg" | "foreignObject" => "svg",
        "math" => "math",
        _ => "",
    }
}

fn content_type(tag: &str, prefix: &str) -> Content {
    match &*tag_key(tag) {
        "style" | "script" => Content::Raw,
        "title" if prefix == "svg" => Content::Parsed,
        "title" | "textarea" => Content::EscapableRaw,
        _ => Content::Parsed,
    }
}

fn can_self_close(full_name: &str) -> bool {
    let key = tag_key(full_name);
    // Elements with special rules are known, but only some of them in the schema.
    let special = matches!(&*key, "foreignObject" | "svg" | "math" | "listing")
        || !closed_by_children(&key).is_empty();
    full_name.starts_with(':') || is_void(&key) || !(special || is_known_tag(&key))
}

/// Joins a namespace and a name.
pub fn merge_ns_and_name(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        format!(":{prefix}:{name}")
    }
}

const WHITESPACE: fn(u32) -> bool = |c| (9..=32).contains(&c) || c == 160;

fn is_quote(c: char) -> bool {
    matches!(c, '\'' | '"' | '`')
}

fn is_name_end(c: char) -> bool {
    WHITESPACE(c as u32) || matches!(c, '>' | '<' | '/' | '\'' | '"' | '=' | '\0')
}

const BLOCKS: [&str; 13] = [
    "@if",
    "@else",
    "@for",
    "@switch",
    "@case",
    "@default",
    "@empty",
    "@defer",
    "@placeholder",
    "@loading",
    "@boundary",
    "@error",
    "@content",
];

static ELSE_IF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^else[^\S\r\n]+if").expect("the pattern is valid"));
static DEFAULT_NEVER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^default[^\S\r\n]+never").expect("the pattern is valid"));
static ENTITY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&([^;]+);").expect("the pattern is valid"));

fn named_entity(name: &str) -> Option<&'static str> {
    let i = ENTITIES.binary_search_by(|(k, _)| (*k).cmp(name)).ok()?;
    Some(ENTITIES[i].1).filter(|v| !v.is_empty())
}

fn decode_entities(text: &str) -> Cow<'_, str> {
    if !text.contains('&') {
        return Cow::Borrowed(text);
    }
    ENTITY.replace_all(text, |m: &regex::Captures<'_>| {
        let entity = &m[1];
        if let Some(v) = named_entity(entity) {
            return v.to_string();
        }
        let code = entity
            .strip_prefix('#')
            .and_then(|d| match d.strip_prefix(['x', 'X']) {
                Some(h) if !h.is_empty() && h.bytes().all(|b| b.is_ascii_hexdigit()) => {
                    u32::from_str_radix(h, 16).ok()
                }
                None if !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()) => d.parse().ok(),
                _ => None,
            });
        code.and_then(char::from_u32)
            .map_or_else(|| m[0].to_string(), String::from)
    })
}

fn normalize_lines(text: &str) -> Cow<'_, str> {
    if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum End {
    Text,
    Quote(char),
    Name,
}

enum Container {
    Element(Element),
    Block(Block),
}

impl Container {
    fn children(&mut self) -> &mut Vec<Node> {
        match self {
            Container::Element(e) => &mut e.children,
            Container::Block(b) => &mut b.children,
        }
    }
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    roots: Vec<Node>,
    stack: Vec<Container>,
    /// Whether the cursor is in a case of an ICU message.
    in_case: bool,
    /// Whether the template has blocks, `@let` and ICU messages.
    blocks: bool,
    /// Whether the line endings of the expressions of ICU messages are
    /// normalized.
    normalize_icus: bool,
}

/// A part of a text as the lexer splits it.
pub(super) enum TextPart {
    Text(String),
    /// An interpolation: all of it and the expression.
    Expression {
        text: String,
        expression: String,
        offset: usize,
    },
}

/// Splits a text around its interpolations. Returns `None` for a text that the
/// lexer reads as one token.
///
/// # Errors
///
/// Returns the errors of entities, which the parser has already checked.
pub(super) fn text_parts(
    src: &str,
    source: &TextSource,
    collapsed: bool,
) -> Parsed<Option<Vec<TextPart>>> {
    if source.kind == TextKind::Raw {
        return Ok(None);
    }
    let mut p = Parser::new(&src[..source.end], source.start);
    let mut parts: Vec<TextPart> = Vec::new();
    let mut text = String::new();
    let mut tokens = 1;
    let mut plain = p.pos;
    let mut skip_line = source.skip_line;
    let mut flush = |text: &mut String, from: usize, to: usize| {
        let segment = normalize_lines(&src[from..to]);
        let segment = if std::mem::take(&mut skip_line) {
            segment.strip_prefix('\n').unwrap_or(&segment)
        } else {
            &*segment
        };
        if collapsed && source.kind == TextKind::Markup {
            text.push_str(&collapse(segment));
        } else {
            text.push_str(segment);
        }
    };
    while p.pos < p.src.len() {
        if source.kind == TextKind::Markup && p.rest().starts_with("{{") {
            flush(&mut text, plain, p.pos);
            parts.push(TextPart::Text(std::mem::take(&mut text)));
            let start = p.pos;
            let closed = p.interpolation(End::Text, &mut String::new())?;
            let whole = normalize_lines(&src[start..p.pos]).into_owned();
            let expression = whole[2..whole.len() - if closed { 2 } else { 0 }].to_string();
            parts.push(TextPart::Expression {
                text: whole,
                expression,
                offset: start,
            });
            (tokens, plain) = (tokens + 1, p.pos);
        } else if p.peek() == '&' {
            let start = p.pos;
            let mut entity = String::new();
            p.entity(&mut entity)?;
            // A lone ampersand is part of the text around it.
            if p.pos > start + 1 {
                flush(&mut text, plain, start);
                text.push_str(&entity);
                (tokens, plain) = (tokens + 1, p.pos);
            }
        } else {
            p.advance()?;
        }
    }
    flush(&mut text, plain, p.pos);
    parts.push(TextPart::Text(text));
    Ok((tokens > 1).then_some(parts))
}

/// The tokens of a text as the lexer splits it.
pub(super) enum Token {
    Text(String),
    /// An interpolation, which keeps its source.
    Interpolation(String),
    /// A decoded entity and the length of its source.
    Entity(String, usize),
}

/// Splits a text of markup into the tokens of the lexer, the first and the last
/// of which are texts. Returns `None` for a raw text.
///
/// # Errors
///
/// Returns the errors of entities, which the parser has already checked.
pub(super) fn text_tokens(src: &str, source: &TextSource) -> Parsed<Option<Vec<Token>>> {
    if source.kind != TextKind::Markup {
        return Ok(None);
    }
    let mut p = Parser::new(&src[..source.end], source.start);
    let (mut out, mut plain) = (Vec::new(), p.pos);
    let mut skip_line = source.skip_line;
    let mut text = |from: usize, to: usize| {
        let text = normalize_lines(&src[from..to]);
        let text = if std::mem::take(&mut skip_line) {
            text.strip_prefix('\n').unwrap_or(&text)
        } else {
            &*text
        };
        Token::Text(text.to_string())
    };
    while p.pos < p.src.len() {
        let start = p.pos;
        let token = if p.rest().starts_with("{{") {
            p.interpolation(End::Text, &mut String::new())?;
            Token::Interpolation(normalize_lines(&src[start..p.pos]).into_owned())
        } else if p.peek() == '&' {
            let mut decoded = String::new();
            p.entity(&mut decoded)?;
            if p.pos == start + 1 {
                // A lone ampersand is part of the text around it.
                continue;
            }
            Token::Entity(decoded, p.pos - start)
        } else {
            p.advance()?;
            continue;
        };
        out.push(text(plain, start));
        out.push(token);
        plain = p.pos;
    }
    out.push(text(plain, p.pos));
    Ok(Some(out))
}

/// The UTF-16 units before some places of the source of a text, by the units
/// before them in its value.
pub(super) type UnitMap = Vec<(usize, usize)>;

/// What the official compiler knows about the places of a text: where its
/// tokens end. It counts an interpolation with an entity as written, although
/// the value has it decoded.
pub(super) fn unit_map(src: &str, source: &TextSource, collapsed: bool) -> Parsed<UnitMap> {
    // Only an entity is longer in the source than in the value.
    if source.kind != TextKind::Markup || !src[source.start..source.end].contains('&') {
        return Ok(Vec::new());
    }
    let (mut value, mut written) = (0, 0);
    let mut out = Vec::new();
    for t in text_tokens(src, source)?.unwrap_or_default() {
        let (decoded, encoded) = match &t {
            Token::Text(t) if collapsed => {
                let n = units(&collapse(t));
                (n, n)
            }
            Token::Text(t) | Token::Interpolation(t) => (units(t), units(t)),
            Token::Entity(t, encoded) => (units(t), *encoded),
        };
        value += decoded;
        written += encoded;
        out.push((value, written));
    }
    Ok(out)
}

/// The units in the source for `n` units of the value.
pub(super) fn mapped(map: &UnitMap, n: usize) -> usize {
    map.iter()
        .rev()
        .find(|(value, _)| *value == n)
        .map_or(n, |(_, written)| *written)
}

/// The name of the block that starts at `offset`, with its `@`, as written.
pub(crate) fn block_label(src: &str, offset: usize) -> &str {
    let mut p = Parser::new(src, offset + 1);
    p.block_name();
    trim(&src[offset..p.pos])
}

/// Parses a template. Without `blocks`, the syntax of blocks, `@let` and ICU
/// messages is text.
///
/// # Errors
///
/// Returns the first error.
pub fn parse(src: &str, blocks: bool, normalize_icus: bool) -> Parsed<Vec<Node>> {
    let mut p = Parser::new(src, 0);
    p.blocks = blocks;
    p.normalize_icus = normalize_icus;
    p.run()?;
    p.finish()
}

impl<'a> Parser<'a> {
    fn new(src: &'a str, pos: usize) -> Self {
        Parser {
            src,
            pos,
            roots: Vec::new(),
            stack: Vec::new(),
            in_case: false,
            blocks: true,
            normalize_icus: false,
        }
    }

    /// Closes what is open and returns the nodes.
    fn finish(&mut self) -> Parsed<Vec<Node>> {
        if let Some(Container::Block(b)) =
            self.stack.iter().find(|c| matches!(c, Container::Block(_)))
        {
            return Err(TemplateError::new(
                b.offset,
                format!("Unclosed block \"{}\"", b.name),
            ));
        }
        self.close_to(0);
        Ok(std::mem::take(&mut self.roots))
    }

    /// Parses `{value, kind, case {...} ...}`.
    fn expansion(&mut self) -> Parsed<()> {
        let offset = self.pos;
        self.pos += 1;
        let mut switch_value = Cow::Borrowed(self.until(",")?);
        // Where the expression starts, in the template as it is written.
        let blank = switch_value.len() - switch_value.trim_start_matches(TRIVIA).len();
        if self.normalize_icus {
            switch_value = normalize_lines(&switch_value).into_owned().into();
        }
        let switch_value = switch_value.into_owned();
        self.skip_whitespace();
        let kind = self.until(",")?.to_string();
        self.skip_whitespace();
        let mut cases = Vec::new();
        while !self.eat('}') {
            let start = self.pos;
            let value = trim(self.until("{")?).to_string();
            if value.is_empty() || value.starts_with(['<', '@']) {
                return Err(TemplateError::new(start, "Invalid ICU message."));
            }
            self.skip_whitespace();
            let stack = std::mem::take(&mut self.stack);
            let roots = std::mem::take(&mut self.roots);
            let in_case = std::mem::replace(&mut self.in_case, true);
            self.run()?;
            if !self.eat('}') {
                return Err(TemplateError::new(
                    offset,
                    "Invalid ICU message. Missing '}'.",
                ));
            }
            self.skip_whitespace();
            cases.push((value, self.finish()?));
            (self.stack, self.roots, self.in_case) = (stack, roots, in_case);
        }
        let expansion = Expansion {
            switch_value,
            switch_offset: offset + 1 + blank,
            kind,
            cases,
            offset,
            end: self.pos,
            i18n: None,
        };
        self.add(Node::Expansion(Box::new(expansion)));
        Ok(())
    }

    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    /// The character at the cursor. A NUL stands for the end.
    fn peek(&self) -> char {
        match self.src.as_bytes().get(self.pos) {
            Some(b) if b.is_ascii() => *b as char,
            Some(_) => self.rest().chars().next().unwrap_or('\0'),
            None => '\0',
        }
    }

    fn advance(&mut self) -> Parsed<()> {
        if self.pos >= self.src.len() {
            return Err(TemplateError::new(self.pos, "Unexpected character \"EOF\""));
        }
        self.pos += self.peek().len_utf8();
        Ok(())
    }

    fn eat(&mut self, c: char) -> bool {
        let found = self.src.as_bytes().get(self.pos) == Some(&(c as u8));
        self.pos += usize::from(found);
        found
    }

    fn eat_str(&mut self, s: &str) -> bool {
        let found = self.rest().starts_with(s);
        if found {
            self.pos += s.len();
        }
        found
    }

    fn unexpected<T>(&self) -> Parsed<T> {
        let c = if self.pos >= self.src.len() {
            "EOF".to_string()
        } else {
            self.peek().to_string()
        };
        Err(TemplateError::new(
            self.pos,
            format!("Unexpected character \"{c}\""),
        ))
    }

    fn require(&mut self, s: &str) -> Parsed<()> {
        if self.eat_str(s) {
            Ok(())
        } else {
            self.unexpected()
        }
    }

    fn skip_while(&mut self, f: impl Fn(char) -> bool) {
        while self.pos < self.src.len() && f(self.peek()) {
            self.pos += self.peek().len_utf8();
        }
    }

    fn skip_whitespace(&mut self) {
        self.skip_while(|c| WHITESPACE(c as u32));
    }

    fn run(&mut self) -> Parsed<()> {
        while self.pos < self.src.len() {
            let start = self.pos;
            if self.eat('<') {
                if self.eat('!') {
                    if self.eat('[') {
                        self.require("CDATA[")?;
                        let text = self.until("]]>")?;
                        self.close_void();
                        self.add_text(normalize_lines(text).into_owned(), start, true, RAW);
                    } else if self.eat('-') {
                        self.require("-")?;
                        self.until("-->")?;
                        self.close_void();
                        self.add(Node::Comment);
                    } else {
                        self.until(">")?;
                    }
                } else if self.eat('/') {
                    self.tag_close(start)?;
                } else if self.eat('?') {
                    self.until_unquoted(|c| c == '?' || c == '>')?;
                    let question = self.peek() == '?';
                    self.advance()?;
                    if question {
                        self.require(">")?;
                    }
                } else if self.peek().is_ascii_alphabetic() {
                    self.tag_open(start)?;
                } else {
                    self.text(start)?;
                }
            } else if !self.blocks {
                self.text(start)?;
            } else if self.rest().starts_with("@let") {
                self.let_declaration(start)?;
            } else if self.is_block_start() {
                if self.in_case {
                    return Err(TemplateError::unsupported(start, "block in an ICU message"));
                }
                self.block_start(start)?;
            } else if self.in_case && self.peek() == '}' {
                return Ok(());
            } else if self.eat('}') {
                self.close_void();
                self.block_close(start)?;
            } else if self.is_icu_start() {
                self.expansion()?;
            } else {
                self.text(start)?;
            }
        }
        Ok(())
    }

    fn until(&mut self, marker: &str) -> Parsed<&'a str> {
        match self.rest().find(marker) {
            Some(n) => {
                let text = &self.rest()[..n];
                self.pos += n + marker.len();
                Ok(text)
            }
            None => Err(TemplateError::new(
                self.src.len(),
                "Unexpected character \"EOF\"",
            )),
        }
    }

    fn until_unquoted(&mut self, f: impl Fn(char) -> bool) -> Parsed<()> {
        while self.pos < self.src.len() {
            let c = self.peek();
            if f(c) {
                break;
            }
            if is_quote(c) {
                self.advance()?;
                while self.peek() != c || self.pos >= self.src.len() {
                    if self.peek() == '\\' {
                        self.advance()?;
                    }
                    self.advance()?;
                }
            }
            self.advance()?;
        }
        Ok(())
    }

    fn is_block_start(&self) -> bool {
        self.peek() == '@' && BLOCKS.iter().any(|b| self.rest().starts_with(b))
    }

    fn is_icu_start(&self) -> bool {
        self.rest().starts_with('{') && !self.rest().starts_with("{{")
    }

    fn is_tag_start(&self) -> bool {
        let b = &self.src.as_bytes()[self.pos..];
        b.first() == Some(&b'<')
            && b.get(1)
                .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, b'/' | b'!' | b'?'))
    }

    fn is_end(&self, end: End) -> bool {
        match end {
            End::Text => {
                self.pos >= self.src.len()
                    || match self.src.as_bytes()[self.pos] {
                        b'<' => self.is_tag_start(),
                        _ if !self.blocks => false,
                        b'{' => self.is_icu_start(),
                        b'@' => {
                            !self.in_case
                                && (self.is_block_start() || self.rest().starts_with("@let"))
                        }
                        b'}' => true,
                        _ => false,
                    }
            }
            End::Quote(q) => self.pos < self.src.len() && self.peek() == q,
            End::Name => is_name_end(self.peek()),
        }
    }

    /// Consumes a text with interpolations and entities.
    fn interpolated(&mut self, end: End, out: &mut String) -> Parsed<()> {
        let mut plain = self.pos;
        while !self.is_end(end) {
            match self.peek() {
                '{' if self.rest().starts_with("{{") => {
                    out.push_str(&normalize_lines(&self.src[plain..self.pos]));
                    self.interpolation(end, out)?;
                    plain = self.pos;
                }
                '&' => {
                    out.push_str(&normalize_lines(&self.src[plain..self.pos]));
                    self.entity(out)?;
                    plain = self.pos;
                }
                _ => self.advance()?,
            }
        }
        out.push_str(&normalize_lines(&self.src[plain..self.pos]));
        Ok(())
    }

    /// Consumes an interpolation; returns whether it has an end.
    fn interpolation(&mut self, end: End, out: &mut String) -> Parsed<bool> {
        let start = self.pos;
        let mut closed = false;
        self.pos += 2;
        let mut quote = None;
        let mut comment = false;
        while self.pos < self.src.len() {
            let premature = match end {
                End::Text => self.is_tag_start(),
                _ => self.is_end(end),
            };
            if premature || self.is_tag_start() {
                break;
            }
            if quote.is_none() {
                if self.eat_str("}}") {
                    closed = true;
                    break;
                }
                if self.eat_str("//") {
                    comment = true;
                }
            }
            let c = self.peek();
            self.advance()?;
            if c == '\\' {
                self.advance()?;
            } else if quote == Some(c) {
                quote = None;
            } else if !comment && quote.is_none() && is_quote(c) {
                quote = Some(c);
            }
        }
        out.push_str(&decode_entities(&normalize_lines(
            &self.src[start..self.pos],
        )));
        Ok(closed)
    }

    fn entity(&mut self, out: &mut String) -> Parsed<()> {
        let start = self.pos;
        self.pos += 1;
        if self.eat('#') {
            let hex = self.eat('x') || self.eat('X');
            let digits = self.pos;
            self.skip_while(|c| c.is_ascii_hexdigit());
            let text = &self.src[digits..self.pos];
            self.advance()?;
            if self.src.as_bytes()[self.pos - 1] != b';' {
                let message = format!("Unable to parse entity \"{}\"", &self.src[start..self.pos]);
                return Err(TemplateError::new(start, message));
            }
            let radix = if hex { 16 } else { 10 };
            let valid = text
                .find(|c: char| !c.is_digit(radix))
                .map_or(text, |n| &text[..n]);
            let Some(c) = u32::from_str_radix(valid, radix)
                .ok()
                .and_then(char::from_u32)
            else {
                let message = format!("Unknown entity \"{}\"", &self.src[start..self.pos]);
                return Err(TemplateError::new(start, message));
            };
            out.push(c);
            return Ok(());
        }
        let name = self.pos;
        self.skip_while(|c| c.is_ascii_alphanumeric());
        if self.peek() != ';' {
            self.pos = name;
            out.push('&');
            return Ok(());
        }
        let name = &self.src[name..self.pos];
        self.pos += 1;
        let Some(text) = named_entity(name) else {
            return Err(TemplateError::new(
                start,
                format!("Unknown entity \"{name}\""),
            ));
        };
        out.push_str(text);
        Ok(())
    }

    fn text(&mut self, start: usize) -> Parsed<()> {
        self.close_void();
        let mut out = self.src[start..self.pos].to_string();
        self.interpolated(End::Text, &mut out)?;
        let offset = start
            + self.src[start..self.pos]
                .find(|c| !TRIVIA.contains(&c))
                .unwrap_or(0);
        let source = TextSource {
            start,
            end: self.pos,
            kind: TextKind::Markup,
            skip_line: false,
        };
        self.add_text(
            out,
            offset,
            self.src[start..].starts_with(['\n', '\r']),
            source,
        );
        Ok(())
    }

    fn add_text(
        &mut self,
        mut value: String,
        offset: usize,
        raw_start: bool,
        mut source: TextSource,
    ) {
        if raw_start
            && value.starts_with('\n')
            && let Some(Container::Element(e)) = self.stack.last()
            && e.children.is_empty()
            && matches!(&*tag_key(&e.name), "pre" | "listing" | "textarea")
        {
            value.remove(0);
            source.skip_line = true;
        }
        if !value.is_empty() {
            self.add(Node::Text {
                value,
                offset,
                source,
                collapsed: false,
                i18n: None,
            });
        }
    }

    fn add(&mut self, node: Node) {
        match self.stack.last_mut() {
            Some(c) => c.children().push(node),
            None => self.roots.push(node),
        }
    }

    /// Pops the containers above `depth`, attaching each to its parent.
    fn close_to(&mut self, depth: usize) {
        while self.stack.len() > depth {
            let Some(c) = self.stack.pop() else { return };
            self.add(match c {
                Container::Element(e) => Node::Element(e),
                Container::Block(b) => Node::Block(b),
            });
        }
    }

    fn close_void(&mut self) {
        if matches!(self.stack.last(), Some(Container::Element(e)) if is_void(&tag_key(&e.name))) {
            self.close_to(self.stack.len() - 1);
        }
    }

    fn pop_element(&mut self, name: &str) -> bool {
        let mut clean = true;
        for i in (0..self.stack.len()).rev() {
            match &self.stack[i] {
                Container::Element(e) if e.name == name => {
                    self.close_to(i);
                    return clean;
                }
                Container::Element(e) if closed_by_parent(&tag_key(&e.name)) => {}
                _ => clean = false,
            }
        }
        false
    }

    fn prefix_and_name(&mut self, bracketed: bool) -> Parsed<(String, String)> {
        let start = self.pos;
        self.skip_while(|c| c.is_ascii_alphanumeric());
        let mut prefix = "";
        let mut name = start;
        if self.peek() == ':' && self.pos > start {
            prefix = &self.src[start..self.pos];
            self.pos += 1;
            name = self.pos;
        }
        let mut open = 0i32;
        while self.pos < self.src.len() {
            let c = self.peek();
            if bracketed {
                open += i32::from(c == '[') - i32::from(c == ']');
            }
            if if open > 0 {
                c == '\n' || c == '\r'
            } else {
                is_name_end(c)
            } {
                break;
            }
            self.advance()?;
        }
        if open > 0 && self.pos >= self.src.len() || !prefix.is_empty() && self.pos == name {
            return self.unexpected();
        }
        Ok((prefix.to_string(), self.src[name..self.pos].to_string()))
    }

    fn full_name(&self, prefix: &str, name: &str) -> String {
        let prefix = if prefix.is_empty() {
            implicit_namespace(&tag_key(name))
        } else {
            prefix
        };
        if prefix.is_empty() {
            let parent = self.stack.iter().rev().find_map(|c| match c {
                Container::Element(e) => Some(e),
                Container::Block(_) => None,
            });
            if let Some(p) = parent {
                let (ns, local) = split_ns_name(&p.name);
                if local != "foreignObject" {
                    return merge_ns_and_name(ns.unwrap_or(""), name);
                }
            }
        }
        merge_ns_and_name(prefix, name)
    }

    fn tag_open(&mut self, start: usize) -> Parsed<()> {
        let (prefix, name) = self.prefix_and_name(false)?;
        let full_name = self.full_name(&prefix, &name);
        self.skip_whitespace();
        let mut attrs = Vec::new();
        loop {
            if self.eat_str("//") {
                self.skip_while(|c| c != '\n' && c != '\r');
                self.skip_whitespace();
            } else if self.eat_str("/*") {
                let end = self
                    .rest()
                    .find("*/")
                    .map_or(self.src.len(), |n| self.pos + n + 2);
                self.pos = end;
                self.skip_whitespace();
            } else if matches!(self.peek(), '/' | '>' | '<' | '\0') {
                break;
            } else {
                attrs.push(self.attribute()?);
            }
        }
        let self_closing = self.eat('/');
        if !self.eat('>') {
            return Err(TemplateError::new(
                start,
                format!("Opening tag \"{full_name}\" not terminated."),
            ));
        }
        if self_closing && !can_self_close(&full_name) {
            let message =
                format!("Only void, custom and foreign elements can be self closed \"{name}\"");
            return Err(TemplateError::new(start, message));
        }
        if let Some(Container::Element(p)) = self.stack.last() {
            let key = tag_key(&p.name);
            if is_void(&key)
                || closed_by_children(&key).contains(&full_name.to_lowercase().as_str())
            {
                self.close_to(self.stack.len() - 1);
            }
        }
        self.stack.push(Container::Element(Element {
            name: full_name,
            attrs,
            children: Vec::new(),
            offset: start,
            start_end: self.pos,
            i18n: None,
        }));
        if self_closing {
            self.close_to(self.stack.len() - 1);
        }
        match content_type(&name, &prefix) {
            Content::Parsed => Ok(()),
            kind => self.raw_content(&prefix, &name, kind == Content::EscapableRaw),
        }
    }

    /// Whether the cursor is at the end tag of a raw text; returns its end.
    fn raw_end(&self, name: &str) -> Option<usize> {
        let space = |s: &'a str| s.trim_start_matches(|c| WHITESPACE(c as u32));
        let rest = space(self.rest().strip_prefix("</")?);
        let (tag, rest) = rest.split_at_checked(name.len())?;
        let rest = space(rest).strip_prefix('>')?;
        tag.eq_ignore_ascii_case(name)
            .then(|| self.src.len() - rest.len())
    }

    fn raw_content(&mut self, prefix: &str, name: &str, entities: bool) -> Parsed<()> {
        let mut start = self.pos;
        loop {
            if self.peek() == '<'
                && let Some(end) = self.raw_end(name)
            {
                self.close_void();
                let text = normalize_lines(&self.src[start..self.pos]).into_owned();
                self.add_text(text, start, true, RAW);
                let close = self.pos;
                self.pos = end;
                let full_name = self.full_name(prefix, name);
                return self.close_tag_named(close, &full_name, name);
            }
            if entities && self.peek() == '&' {
                self.close_void();
                let mut text = normalize_lines(&self.src[start..self.pos]).into_owned();
                let (offset, amp) = (start, self.pos);
                let mut entity = String::new();
                self.entity(&mut entity)?;
                if self.pos == amp + 1 {
                    // A lone ampersand is a text of its own.
                    self.add_text(text, offset, true, RAW);
                    self.add_text(entity, amp, false, RAW);
                } else {
                    let raw_start = !text.is_empty();
                    text.push_str(&entity);
                    let source = TextSource {
                        start: offset,
                        end: self.pos,
                        kind: TextKind::RawEntity,
                        skip_line: false,
                    };
                    self.add_text(text, offset, raw_start, source);
                }
                start = self.pos;
                continue;
            }
            self.advance()?;
        }
    }

    fn attribute(&mut self) -> Parsed<Attribute> {
        let offset = self.pos;
        if matches!(self.peek(), '\'' | '"') {
            return self.unexpected();
        }
        let (prefix, name) = self.prefix_and_name(self.peek() == '[')?;
        if prefix.is_empty() && name.starts_with(':') {
            let message = format!(
                "Invalid attribute name '{name}'. Attribute names cannot start with a colon."
            );
            return Err(TemplateError::new(offset, message));
        }
        self.skip_whitespace();
        let mut value = String::new();
        let mut source = RAW;
        let mut end = self.src[..self.pos].trim_end_matches(TRIVIA).len();
        if self.eat('=') {
            self.skip_whitespace();
            let quote = self.peek();
            if matches!(quote, '\'' | '"') {
                self.pos += 1;
                source.start = self.pos;
                self.interpolated(End::Quote(quote), &mut value)?;
                source.end = self.pos;
                self.pos += 1;
            } else {
                source.start = self.pos;
                self.interpolated(End::Name, &mut value)?;
                source.end = self.pos;
            }
            source.kind = TextKind::Markup;
            end = self.pos;
        }
        self.skip_whitespace();
        Ok(Attribute {
            name: merge_ns_and_name(&prefix, &name),
            value,
            offset,
            end,
            source,
            i18n: None,
        })
    }

    fn tag_close(&mut self, start: usize) -> Parsed<()> {
        self.skip_whitespace();
        let (prefix, name) = self.prefix_and_name(false)?;
        self.skip_whitespace();
        self.require(">")?;
        let full_name = self.full_name(&prefix, &name);
        self.close_tag_named(start, &full_name, &name)
    }

    fn close_tag_named(&mut self, start: usize, full_name: &str, name: &str) -> Parsed<()> {
        if is_void(&tag_key(full_name)) {
            return Err(TemplateError::new(
                start,
                format!("Void elements do not have end tags \"{name}\""),
            ));
        }
        if self.pop_element(full_name) {
            return Ok(());
        }
        let message = format!(
            "Unexpected closing tag \"{full_name}\". It may happen when the tag has already been closed by another tag."
        );
        Err(TemplateError::new(start, message))
    }

    fn block_name(&mut self) -> String {
        let start = self.pos;
        let mut named = false;
        while self.pos < self.src.len() {
            let c = self.peek();
            if WHITESPACE(c as u32) {
                if !named {
                    break;
                }
            } else if c.is_ascii_alphanumeric() || c == '_' {
                named = true;
            } else {
                break;
            }
            self.pos += c.len_utf8();
        }
        let name = trim(&self.src[start..self.pos]);
        if ELSE_IF.is_match(name) {
            "else if".to_string()
        } else if DEFAULT_NEVER.is_match(name) {
            "default never".to_string()
        } else {
            name.to_string()
        }
    }

    fn block_start(&mut self, start: usize) -> Parsed<()> {
        self.close_void();
        self.pos += 1;
        let name = self.block_name();
        let incomplete = || {
            let message = format!(
                "Incomplete block \"{name}\". If you meant to write the @ character, you should use the \"&#64;\" HTML \
                 entity instead."
            );
            TemplateError::new(start, message)
        };
        let mut parameters = Vec::new();
        if self.eat('(') {
            let separator = |c| c == ';' || WHITESPACE(c as u32);
            self.skip_while(separator);
            while self.pos < self.src.len() && self.peek() != ')' {
                parameters.push(self.block_parameter()?);
                self.skip_while(separator);
            }
            self.skip_whitespace();
            if !self.eat(')') {
                return Err(incomplete());
            }
            self.skip_whitespace();
        }
        let no_body = if name == "default never" && self.eat(';') {
            true
        } else if self.eat('{') {
            false
        } else if matches!(name.as_str(), "case" | "default") && self.is_block_start() {
            true
        } else {
            return Err(incomplete());
        };
        let start_end = self.pos;
        self.stack.push(Container::Block(Block {
            name,
            parameters,
            children: Vec::new(),
            offset: start,
            start_end,
            no_body,
            i18n: None,
        }));
        if no_body {
            self.close_to(self.stack.len() - 1);
        }
        Ok(())
    }

    fn block_parameter(&mut self) -> Parsed<Parameter> {
        let start = self.pos;
        let mut quote = None;
        let mut open = 0;
        while self.pos < self.src.len() && self.peek() != ';' || quote.is_some() {
            let c = self.peek();
            if c == '\\' {
                self.advance()?;
            } else if quote == Some(c) {
                quote = None;
            } else if quote.is_none() && is_quote(c) {
                quote = Some(c);
            } else if c == '(' && quote.is_none() {
                open += 1;
            } else if c == ')' && quote.is_none() {
                if open == 0 {
                    break;
                }
                open -= 1;
            }
            self.advance()?;
        }
        Ok(Parameter {
            expression: self.src[start..self.pos].to_string(),
            offset: start,
        })
    }

    fn block_close(&mut self, start: usize) -> Parsed<()> {
        for i in (0..self.stack.len()).rev() {
            match &self.stack[i] {
                Container::Block(_) => {
                    self.close_to(i);
                    return Ok(());
                }
                Container::Element(e) if closed_by_parent(&tag_key(&e.name)) => {}
                Container::Element(_) => break,
            }
        }
        let message = "Unexpected closing block. The block may have been closed earlier. If you meant to write the `}` \
                       character, you should use the \"&#125;\" HTML entity instead.";
        Err(TemplateError::new(start, message))
    }

    fn let_declaration(&mut self, start: usize) -> Parsed<()> {
        self.close_void();
        self.pos += "@let".len();
        let incomplete = || {
            let message = "Incomplete @let declaration. @let declarations must be written as `@let <name> = <value>;`";
            TemplateError::new(start, message)
        };
        if !WHITESPACE(self.peek() as u32) {
            return Err(incomplete());
        }
        self.skip_whitespace();
        let name = self.pos;
        if !self.peek().is_ascii_digit() {
            self.skip_while(|c| c.is_ascii_alphanumeric() || c == '$' || c == '_');
        }
        let name = self.src[name..self.pos].to_string();
        self.skip_whitespace();
        if !self.eat('=') {
            return Err(incomplete());
        }
        if name.is_empty() {
            let message = "Invalid @let declaration. Declaration must have a name.";
            return Err(TemplateError::new(start, message));
        }
        self.skip_whitespace();
        let value_offset = self.pos;
        self.until_unquoted(|c| c == ';')?;
        let value = self.src[value_offset..self.pos].to_string();
        if !self.eat(';') {
            return Err(incomplete());
        }
        self.add(Node::Let {
            name,
            value,
            offset: start,
            value_offset,
        });
        Ok(())
    }
}

/// The characters that the places of texts skip.
pub(super) const TRIVIA: [char; 4] = [' ', '\n', '\r', '\t'];

const RAW: TextSource = TextSource {
    start: 0,
    end: 0,
    kind: TextKind::Raw,
    skip_line: false,
};

/// What `&ngsp;` stands for until the template is transformed.
pub(super) const NGSP: char = '\u{E500}';

/// Replaces the characters written as `&ngsp;` with spaces.
pub fn replace_ngsp(value: &str) -> Cow<'_, str> {
    if value.contains(NGSP) {
        Cow::Owned(value.replace(NGSP, " "))
    } else {
        Cow::Borrowed(value)
    }
}

fn is_collapsible(c: char) -> bool {
    matches!(
        c,
        ' ' | '\u{c}' | '\n' | '\r' | '\t' | '\u{b}' | '\u{1680}' | '\u{180e}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

fn collapse(value: &str) -> String {
    let value = replace_ngsp(value);
    let mut out = String::with_capacity(value.len());
    let mut it = value.chars().peekable();
    while let Some(c) = it.next() {
        if is_collapsible(c) && it.peek().is_some_and(|n| is_collapsible(*n)) {
            while it.next_if(|n| is_collapsible(*n)).is_some() {}
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

const PRESERVE: &str = "ngPreserveWhitespaces";

/// Removes blank texts and collapses the white space of the others.
pub fn remove_whitespace(nodes: &mut Vec<Node>) {
    remove_whitespace_of(nodes, true);
}

/// Removes the attribute that keeps white space from the cases of an ICU
/// message, whose texts do not change.
fn clean_case(nodes: &mut [Node]) {
    for n in nodes {
        match n {
            Node::Element(e) if e.attrs.iter().any(|a| a.name == PRESERVE) => {
                e.attrs.retain(|a| a.name != PRESERVE);
            }
            Node::Element(e) if !keeps_whitespace(&e.name) => clean_case(&mut e.children),
            Node::Expansion(x) => x.cases.iter_mut().for_each(|(_, nodes)| clean_case(nodes)),
            _ => {}
        }
    }
}

fn keeps_whitespace(element: &str) -> bool {
    matches!(
        element,
        "pre" | "template" | "textarea" | "script" | "style"
    )
}

fn remove_whitespace_of(nodes: &mut Vec<Node>, root: bool) {
    // Below the root, a blank text next to an ICU message stays.
    let icu: Vec<bool> = nodes
        .iter()
        .map(|n| !root && matches!(n, Node::Expansion(_)))
        .collect();
    let mut index = 0;
    nodes.retain_mut(|n| {
        let i = index;
        index += 1;
        remove_whitespace_at(n, i > 0 && icu[i - 1] || icu.get(i + 1) == Some(&true))
    });
}

fn remove_whitespace_at(n: &mut Node, beside_icu: bool) -> bool {
    match n {
        Node::Text {
            value, collapsed, ..
        } => {
            let keep = beside_icu || !value.chars().all(is_collapsible);
            if keep {
                *value = collapse(value);
                *collapsed = true;
            }
            keep
        }
        Node::Expansion(x) => {
            x.cases.iter_mut().for_each(|(_, nodes)| clean_case(nodes));
            true
        }
        Node::Element(e) => {
            if e.attrs.iter().any(|a| a.name == PRESERVE) {
                e.attrs.retain(|a| a.name != PRESERVE);
            } else if !keeps_whitespace(&e.name) {
                remove_whitespace_of(&mut e.children, false);
            }
            true
        }
        Node::Block(b) => {
            remove_whitespace_of(&mut b.children, false);
            // The official compiler makes a new block without the old metadata.
            b.i18n = None;
            true
        }
        Node::Comment | Node::Let { .. } => true,
    }
}
