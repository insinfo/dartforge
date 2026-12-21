//! The nodes of a Less tree (port of `tree/node.dart` and of the fields and
//! constructors of the other files of `tree/`).
//!
//! The nodes are in an arena ([`Tree`]) and refer to each other by [`Id`]:
//! upstream's objects are shared and mutated in place (a combinator changed
//! through one selector is changed in all of them), which ids keep. What Dart
//! has in `Object? value` is [`Val`], with the same uses.

use std::cell::RefCell;
use std::rc::Rc;

use rustc_hash::FxHashMap;

use super::error::LessError;
use super::js::{dart_trim, js_number};

pub(crate) type Id = usize;

const CHUNK_BITS: usize = 9;
/// The number of nodes of a chunk of the arena (about 64 KB).
const CHUNK: usize = 1 << CHUNK_BITS;

/// The file of a node (upstream's `FileInfo`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct FileInfo {
    /// The full resolved filename of the file.
    pub filename: Option<String>,
    /// The path to prepend to the URLs of the file.
    pub rootpath: Option<String>,
    /// The path to the current file, absolute.
    pub current_directory: String,
    /// The filename of the base file.
    pub root_filename: Option<String>,
    /// The absolute path to the entry file.
    pub entry_path: String,
    /// Whether to adjust the URLs to be relative.
    pub rewrite_urls: i32,
    /// Whether the file is only output in the parts that are referenced.
    pub reference: bool,
}

pub(crate) type Info = Rc<FileInfo>;

/// The line of a ruleset, for `dumpLineNumbers`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DebugInfo {
    pub line_number: usize,
    pub file_name: Option<String>,
}

/// What a node has in Dart's `Object? value`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Val {
    Null,
    Str(String),
    Num(f64),
    Node(Id),
    List(Vec<Id>),
    /// A `Unit` node (that of `get-unit()`), whose string is its text.
    Unit(Box<Unit>),
}

impl Val {
    pub(crate) fn str(&self) -> Option<&str> {
        match self {
            Val::Str(s) => Some(s),
            _ => None,
        }
    }

    pub(crate) fn node(&self) -> Option<Id> {
        match self {
            Val::Node(id) => Some(*id),
            _ => None,
        }
    }

    /// The nodes of a list value (none for another value).
    pub(crate) fn list_cloned(&self) -> Vec<Id> {
        match self {
            Val::List(l) => l.clone(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn is_null(&self) -> bool {
        matches!(self, Val::Null)
    }

    /// `String(value)`.
    pub(crate) fn js_string(&self) -> String {
        match self {
            Val::Null => "undefined".into(),
            Val::Str(s) => s.clone(),
            Val::Num(n) => js_number(*n),
            Val::Node(_) => "[object Object]".into(),
            Val::List(l) => vec!["[object Object]"; l.len()].join(","),
            Val::Unit(u) => u.text(),
        }
    }
}

/// The classes of nodes, with the names upstream has in messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NodeType {
    Node,
    Color,
    AtRule,
    DetachedRuleset,
    Operation,
    Dimension,
    Keyword,
    Variable,
    Property,
    Ruleset,
    Element,
    Attribute,
    Combinator,
    Selector,
    Quoted,
    Expression,
    Declaration,
    Call,
    Url,
    Import,
    Comment,
    Anonymous,
    Value,
    JavaScript,
    Assignment,
    Condition,
    QueryInParens,
    Paren,
    Media,
    Container,
    UnicodeDescriptor,
    Negative,
    Extend,
    VariableCall,
    NamespaceValue,
    MixinCall,
    MixinDefinition,
}

impl NodeType {
    pub(crate) fn label(self) -> &'static str {
        match self {
            NodeType::Node => "",
            NodeType::Color => "Color",
            NodeType::AtRule => "AtRule",
            NodeType::DetachedRuleset => "DetachedRuleset",
            NodeType::Operation => "Operation",
            NodeType::Dimension => "Dimension",
            NodeType::Keyword => "Keyword",
            NodeType::Variable => "Variable",
            NodeType::Property => "Property",
            NodeType::Ruleset => "Ruleset",
            NodeType::Element => "Element",
            NodeType::Attribute => "Attribute",
            NodeType::Combinator => "Combinator",
            NodeType::Selector => "Selector",
            NodeType::Quoted => "Quoted",
            NodeType::Expression => "Expression",
            NodeType::Declaration => "Declaration",
            NodeType::Call => "Call",
            NodeType::Url => "Url",
            NodeType::Import => "Import",
            NodeType::Comment => "Comment",
            NodeType::Anonymous => "Anonymous",
            NodeType::Value => "Value",
            NodeType::JavaScript => "JavaScript",
            NodeType::Assignment => "Assignment",
            NodeType::Condition => "Condition",
            NodeType::QueryInParens => "QueryInParens",
            NodeType::Paren => "Paren",
            NodeType::Media => "Media",
            NodeType::Container => "Container",
            NodeType::UnicodeDescriptor => "UnicodeDescriptor",
            NodeType::Negative => "Negative",
            NodeType::Extend => "Extend",
            NodeType::VariableCall => "VariableCall",
            NodeType::NamespaceValue => "NamespaceValue",
            NodeType::MixinCall => "MixinCall",
            NodeType::MixinDefinition => "MixinDefinition",
        }
    }
}

/// The units of a dimension (upstream's `Unit` node, which nothing else
/// refers to).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Unit {
    pub numerator: Vec<String>,
    pub denominator: Vec<String>,
    pub backup_unit: Option<String>,
}

impl Unit {
    pub(crate) fn new(
        numerator: Option<Vec<String>>,
        denominator: Option<Vec<String>>,
        backup: Option<String>,
    ) -> Unit {
        let backup_unit = backup.or_else(|| numerator.as_ref().and_then(|n| n.first().cloned()));
        let mut numerator = numerator.unwrap_or_default();
        numerator.sort();
        let mut denominator = denominator.unwrap_or_default();
        denominator.sort();
        Unit {
            numerator,
            denominator,
            backup_unit,
        }
    }

    /// `Unit.clone()`: a missing backup unit is the first of the numerator.
    pub(crate) fn dart_clone(&self) -> Unit {
        Unit::new(
            Some(self.numerator.clone()),
            Some(self.denominator.clone()),
            self.backup_unit.clone(),
        )
    }

    pub(crate) fn of(unit: &str) -> Unit {
        if unit.is_empty() {
            Unit::default()
        } else {
            Unit::new(Some(vec![unit.to_string()]), None, None)
        }
    }

    /// `toString()`.
    pub(crate) fn text(&self) -> String {
        let mut out = self.numerator.join("*");
        for unit in &self.denominator {
            out.push('/');
            out.push_str(unit);
        }
        out
    }

    /// `toCSS` (`genCSS`).
    pub(crate) fn css(&self, strict_units: bool) -> String {
        if self.numerator.len() == 1 {
            self.numerator[0].clone()
        } else if !strict_units && let Some(backup) = &self.backup_unit {
            backup.clone()
        } else if !strict_units && !self.denominator.is_empty() {
            self.denominator[0].clone()
        } else {
            String::new()
        }
    }

    pub(crate) fn equals(&self, unit: &str) -> bool {
        super::js::dart_upper(&self.text()) == super::js::dart_upper(unit)
    }

    pub(crate) fn is_length(&self) -> bool {
        matches!(
            self.css(false).to_lowercase().as_str(),
            "px" | "em"
                | "ex"
                | "ch"
                | "rem"
                | "in"
                | "cm"
                | "mm"
                | "pc"
                | "pt"
                | "vw"
                | "vh"
                | "vmin"
                | "vmax"
        )
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.numerator.is_empty() && self.denominator.is_empty()
    }

    pub(crate) fn is_singular(&self) -> bool {
        self.numerator.len() <= 1 && self.denominator.is_empty()
    }

    pub(crate) fn cancel(&mut self) {
        if self.numerator.len() + self.denominator.len() < 2 {
            return;
        }
        // Insertion-ordered, as a Dart map.
        let mut counter: Vec<(String, i64)> = Vec::new();
        for unit in &self.numerator {
            match counter.iter_mut().find(|(u, _)| u == unit) {
                Some((_, c)) => *c += 1,
                None => counter.push((unit.clone(), 1)),
            }
        }
        for unit in &self.denominator {
            match counter.iter_mut().find(|(u, _)| u == unit) {
                Some((_, c)) => *c -= 1,
                None => counter.push((unit.clone(), -1)),
            }
        }
        self.numerator.clear();
        self.denominator.clear();
        for (unit, count) in counter {
            for _ in 0..count.max(0) {
                self.numerator.push(unit.clone());
            }
            for _ in 0..(-count).max(0) {
                self.denominator.push(unit.clone());
            }
        }
        self.numerator.sort();
        self.denominator.sort();
    }
}

/// An argument of a mixin call or a parameter of a mixin definition.
#[derive(Clone, Debug, Default)]
pub(crate) struct MixinArg {
    pub name: Option<String>,
    pub value: Option<Id>,
    pub variadic: bool,
    pub expand: bool,
}

/// What a frame has for the selector of a mixin call; shared (and mutated) as
/// upstream's objects are.
#[derive(Debug)]
pub(crate) struct MixinMatch {
    pub rule: Id,
    /// The namespaces of the mixin, from the inside out.
    pub path: Vec<Id>,
}

pub(crate) type MatchRef = Rc<RefCell<MixinMatch>>;

#[derive(Clone, Debug)]
pub(crate) struct MixinDef {
    pub name: String,
    pub params: Vec<MixinArg>,
    pub condition: Option<Id>,
    pub variadic: bool,
    pub frames: Option<Vec<Id>>,
    pub body: Option<Id>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Ruleset {
    pub selectors: Option<Vec<Id>>,
    pub rules: Option<Vec<Id>>,
    pub strict_imports: bool,
    pub root: Option<bool>,
    pub first_root: bool,
    pub allow_imports: bool,
    /// Whether the ruleset has a function registry (they are all empty here:
    /// only plugins add functions to them).
    pub registry: bool,
    pub original_ruleset: Option<Id>,
    pub debug_info: Option<DebugInfo>,
    pub paths: Option<Vec<Vec<Id>>>,
    pub extend_on_every_path: bool,
    pub all_extends: Vec<Id>,
    pub lookups: Option<FxHashMap<String, Vec<MatchRef>>>,
    pub variables: Option<FxHashMap<String, Id>>,
    pub properties: Option<FxHashMap<String, Vec<Id>>>,
    /// Set for a `MixinDefinition` (a subclass upstream).
    pub mixin: Option<Box<MixinDef>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Nestable {
    Media,
    Container,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct AtRule {
    pub name: String,
    pub rules: Option<Vec<Id>>,
    pub declarations: Option<Vec<Id>>,
    pub simple_block: bool,
    pub is_rooted: bool,
    pub debug_info: Option<DebugInfo>,
    pub all_extends: Vec<Id>,
    /// Set for `Media` and `Container` (subclasses upstream).
    pub nestable: Option<Nestable>,
    pub features: Option<Id>,
    /// `Container._evaluated`.
    pub evaluated: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Selector {
    pub elements: Vec<Id>,
    pub extend_list: Option<Vec<Id>>,
    pub condition: Option<Id>,
    pub evald_condition: bool,
    pub media_empty: bool,
    pub mixin_elements: Option<Vec<String>>,
}

#[derive(Clone, Debug)]
pub(crate) enum DeclName {
    Str(String),
    Nodes(Vec<Id>),
}

#[derive(Clone, Debug)]
pub(crate) struct Declaration {
    pub name: DeclName,
    pub important: String,
    pub merge: Option<String>,
    pub inline: bool,
    pub variable: bool,
    pub parsed: bool,
}

impl Declaration {
    pub(crate) fn is_merged(&self) -> bool {
        self.merge.as_deref().is_some_and(|m| !m.is_empty())
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ImportOptions {
    pub less: Option<bool>,
    pub multiple: bool,
    pub inline: bool,
    pub reference: bool,
    pub optional: bool,
}

/// What an import has as its `root`: nothing, the text of an inline import,
/// or the ruleset of the file.
#[derive(Clone, Debug, Default)]
pub(crate) enum ImportRoot {
    #[default]
    None,
    Text(String),
    Node(Id),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Import {
    pub options: ImportOptions,
    pub path: Option<Id>,
    pub features: Option<Id>,
    pub css: Option<bool>,
    pub layer_css: Option<bool>,
    pub root: ImportRoot,
    pub imported_filename: Option<String>,
    pub skip: bool,
    /// `skipWhen`: skip when the file (by its full path) was imported already.
    pub skip_when: Option<String>,
    pub error: Option<Box<LessError>>,
}

#[derive(Clone, Debug)]
pub(crate) struct Extend {
    pub selector: Id,
    /// `all`, `!all` or none.
    pub option: Option<String>,
    pub object_id: usize,
    pub parent_ids: Vec<usize>,
    /// Whether there may be other elements around the match.
    pub allow_before: bool,
    pub self_selectors: Vec<Id>,
    pub ruleset: Option<Id>,
    pub first_extend_on_this_selector_path: bool,
    pub has_found_matches: bool,
}

/// A query in parentheses of a media feature (`QueryInParens`).
#[derive(Clone, Debug)]
pub(crate) struct Query {
    pub op: String,
    pub lvalue: Option<Id>,
    pub mvalue: Option<Id>,
    pub op2: Option<String>,
    pub rvalue: Option<Id>,
}

#[derive(Clone, Debug)]
pub(crate) struct MixinCall {
    pub selector: Id,
    pub arguments: Vec<MixinArg>,
    pub important: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Kind {
    /// An array, where upstream's `eval` returns one instead of a node.
    NodeArray(Vec<Id>),
    /// A boolean, where upstream's `eval` returns one instead of a node.
    Bool(bool),
    /// A missing element of an array.
    Hole,
    /// The value of a variable declared without one (`@a: ;`).
    Missing,
    Color {
        rgb: [f64; 3],
        alpha: f64,
    },
    AtRule(Box<AtRule>),
    DetachedRuleset {
        ruleset: Option<Id>,
        frames: Option<Vec<Id>>,
    },
    Operation {
        op: String,
        operands: Vec<Id>,
        is_spaced: bool,
    },
    Dimension {
        unit: Box<Unit>,
    },
    Keyword,
    Variable {
        name: String,
        evaluating: bool,
    },
    Property {
        name: String,
        evaluating: bool,
    },
    Ruleset(Box<Ruleset>),
    Element {
        combinator: Id,
        is_variable: bool,
    },
    Attribute {
        key: Val,
        op: Option<String>,
        cif: Option<String>,
    },
    Combinator,
    Selector(Box<Selector>),
    Quoted {
        quote: String,
        escaped: bool,
        /// `allowBareReferences()`.
        loose: bool,
    },
    Expression {
        parens: bool,
        parens_in_op: bool,
    },
    Declaration(Box<Declaration>),
    Call {
        name: String,
        args: Option<Vec<Id>>,
        calc: bool,
    },
    Url {
        is_evald: bool,
    },
    Import(Box<Import>),
    Comment {
        is_line_comment: bool,
        debug_info: Option<DebugInfo>,
    },
    Anonymous {
        map_lines: bool,
        ruleset_like: bool,
        prevent_reparse: bool,
    },
    Value,
    JavaScript {
        expression: String,
        /// `~` before it (the result of JavaScript is not evaluated here).
        #[allow(dead_code)]
        escaped: bool,
    },
    Assignment {
        key: String,
    },
    Condition {
        op: String,
        lvalue: Id,
        rvalue: Id,
        negate: bool,
    },
    QueryInParens(Box<Query>),
    Paren,
    UnicodeDescriptor,
    Negative,
    Extend(Box<Extend>),
    VariableCall {
        variable: String,
    },
    NamespaceValue {
        lookups: Vec<String>,
    },
    MixinCall(Box<MixinCall>),
}

#[derive(Clone, Debug)]
pub(crate) struct Node {
    pub parent: Option<Id>,
    pub visibility_blocks: Option<i64>,
    pub node_visible: Option<bool>,
    pub value: Val,
    /// Upstream's `_index` and `_fileInfo`.
    pub own_index: Option<usize>,
    pub own_file_info: Option<Info>,
    /// Whether the parts of an expression are printed without spaces.
    pub no_spacing: Option<bool>,
    pub kind: Kind,
}

/// The default function's state (upstream's `DefaultFunc` statics).
#[derive(Clone, Debug, Default)]
pub(crate) struct DefaultFunc {
    pub value: Option<bool>,
    pub is_error: bool,
}

impl DefaultFunc {
    pub(crate) fn reset(&mut self) {
        self.value = None;
        self.is_error = false;
    }
}

/// The arena of the nodes, and the state upstream keeps in statics.
pub(crate) struct Tree {
    /// The nodes, in chunks of [`CHUNK`]: small blocks, which the allocator
    /// gives back for reuse (one big block per compilation stays cached by
    /// the allocator of macOS, and a resident process grows).
    chunks: Vec<Vec<Node>>,
    pub default_func: DefaultFunc,
    pub next_extend_id: usize,
    /// `Keyword.yes` and `Keyword.no`.
    pub yes: Id,
    pub no: Id,
    pub none_info: Info,
}

impl Default for Tree {
    fn default() -> Self {
        Tree::new()
    }
}

impl Tree {
    pub(crate) fn new() -> Tree {
        let mut tree = Tree {
            chunks: Vec::new(),
            default_func: DefaultFunc::default(),
            next_extend_id: 0,
            yes: 0,
            no: 0,
            none_info: Rc::new(FileInfo::default()),
        };
        tree.yes = tree.keyword("true");
        tree.no = tree.keyword("false");
        tree
    }

    #[inline]
    pub(crate) fn n(&self, id: Id) -> &Node {
        &self.chunks[id >> CHUNK_BITS][id & (CHUNK - 1)]
    }

    #[inline]
    pub(crate) fn m(&mut self, id: Id) -> &mut Node {
        &mut self.chunks[id >> CHUNK_BITS][id & (CHUNK - 1)]
    }

    pub(crate) fn add(&mut self, kind: Kind, value: Val) -> Id {
        if self.chunks.last().is_none_or(|c| c.len() == CHUNK) {
            self.chunks.push(Vec::with_capacity(CHUNK));
        }
        let id = ((self.chunks.len() - 1) << CHUNK_BITS) + self.chunks.last().map_or(0, Vec::len);
        let chunk = self.chunks.last_mut().unwrap_or_else(|| unreachable!());
        chunk.push(Node {
            parent: None,
            visibility_blocks: None,
            node_visible: None,
            value,
            own_index: None,
            own_file_info: None,
            no_spacing: None,
            kind,
        });
        id
    }

    fn located(&mut self, id: Id, index: Option<usize>, info: Option<Info>) -> Id {
        let node = self.m(id);
        node.own_index = index;
        node.own_file_info = info;
        id
    }

    pub(crate) fn set_parent(&mut self, node: Option<Id>, parent: Id) {
        if let Some(node) = node {
            self.m(node).parent = Some(parent);
        }
    }

    pub(crate) fn set_parents(&mut self, nodes: &[Id], parent: Id) {
        for &node in nodes {
            self.m(node).parent = Some(parent);
        }
    }

    pub(crate) fn node_type(&self, id: Id) -> NodeType {
        match &self.n(id).kind {
            Kind::NodeArray(_) | Kind::Bool(_) | Kind::Hole | Kind::Missing => NodeType::Node,
            Kind::Color { .. } => NodeType::Color,
            Kind::AtRule(a) => match a.nestable {
                None => NodeType::AtRule,
                Some(Nestable::Media) => NodeType::Media,
                Some(Nestable::Container) => NodeType::Container,
            },
            Kind::DetachedRuleset { .. } => NodeType::DetachedRuleset,
            Kind::Operation { .. } => NodeType::Operation,
            Kind::Dimension { .. } => NodeType::Dimension,
            Kind::Keyword => NodeType::Keyword,
            Kind::Variable { .. } => NodeType::Variable,
            Kind::Property { .. } => NodeType::Property,
            Kind::Ruleset(r) => {
                if r.mixin.is_some() {
                    NodeType::MixinDefinition
                } else {
                    NodeType::Ruleset
                }
            }
            Kind::Element { .. } => NodeType::Element,
            Kind::Attribute { .. } => NodeType::Attribute,
            Kind::Combinator => NodeType::Combinator,
            Kind::Selector(_) => NodeType::Selector,
            Kind::Quoted { .. } => NodeType::Quoted,
            Kind::Expression { .. } => NodeType::Expression,
            Kind::Declaration(_) => NodeType::Declaration,
            Kind::Call { .. } => NodeType::Call,
            Kind::Url { .. } => NodeType::Url,
            Kind::Import(_) => NodeType::Import,
            Kind::Comment { .. } => NodeType::Comment,
            Kind::Anonymous { .. } => NodeType::Anonymous,
            Kind::Value => NodeType::Value,
            Kind::JavaScript { .. } => NodeType::JavaScript,
            Kind::Assignment { .. } => NodeType::Assignment,
            Kind::Condition { .. } => NodeType::Condition,
            Kind::QueryInParens(_) => NodeType::QueryInParens,
            Kind::Paren => NodeType::Paren,
            Kind::UnicodeDescriptor => NodeType::UnicodeDescriptor,
            Kind::Negative => NodeType::Negative,
            Kind::Extend(_) => NodeType::Extend,
            Kind::VariableCall { .. } => NodeType::VariableCall,
            Kind::NamespaceValue { .. } => NodeType::NamespaceValue,
            Kind::MixinCall(_) => NodeType::MixinCall,
        }
    }

    // The accessors of the subclasses.

    pub(crate) fn is_ruleset(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Ruleset(_))
    }

    pub(crate) fn ruleset(&self, id: Id) -> &Ruleset {
        match &self.n(id).kind {
            Kind::Ruleset(r) => r,
            _ => unreachable!("not a ruleset"),
        }
    }

    pub(crate) fn ruleset_mut(&mut self, id: Id) -> &mut Ruleset {
        match &mut self.m(id).kind {
            Kind::Ruleset(r) => r,
            _ => unreachable!("not a ruleset"),
        }
    }

    pub(crate) fn at_rule(&self, id: Id) -> &AtRule {
        match &self.n(id).kind {
            Kind::AtRule(a) => a,
            _ => unreachable!("not an at-rule"),
        }
    }

    pub(crate) fn at_rule_mut(&mut self, id: Id) -> &mut AtRule {
        match &mut self.m(id).kind {
            Kind::AtRule(a) => a,
            _ => unreachable!("not an at-rule"),
        }
    }

    pub(crate) fn is_selector(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Selector(_))
    }

    pub(crate) fn selector(&self, id: Id) -> &Selector {
        match &self.n(id).kind {
            Kind::Selector(s) => s,
            _ => unreachable!("not a selector"),
        }
    }

    pub(crate) fn selector_mut(&mut self, id: Id) -> &mut Selector {
        match &mut self.m(id).kind {
            Kind::Selector(s) => s,
            _ => unreachable!("not a selector"),
        }
    }

    pub(crate) fn is_declaration(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Declaration(_))
    }

    pub(crate) fn decl(&self, id: Id) -> &Declaration {
        match &self.n(id).kind {
            Kind::Declaration(d) => d,
            _ => unreachable!("not a declaration"),
        }
    }

    pub(crate) fn decl_mut(&mut self, id: Id) -> &mut Declaration {
        match &mut self.m(id).kind {
            Kind::Declaration(d) => d,
            _ => unreachable!("not a declaration"),
        }
    }

    pub(crate) fn import(&self, id: Id) -> &Import {
        match &self.n(id).kind {
            Kind::Import(i) => i,
            _ => unreachable!("not an import"),
        }
    }

    pub(crate) fn import_mut(&mut self, id: Id) -> &mut Import {
        match &mut self.m(id).kind {
            Kind::Import(i) => i,
            _ => unreachable!("not an import"),
        }
    }

    pub(crate) fn extend(&self, id: Id) -> &Extend {
        match &self.n(id).kind {
            Kind::Extend(e) => e,
            _ => unreachable!("not an extend"),
        }
    }

    pub(crate) fn extend_mut(&mut self, id: Id) -> &mut Extend {
        match &mut self.m(id).kind {
            Kind::Extend(e) => e,
            _ => unreachable!("not an extend"),
        }
    }

    pub(crate) fn is_element(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Element { .. })
    }

    /// The combinator of an element.
    pub(crate) fn element_combinator(&self, id: Id) -> Option<Id> {
        match self.n(id).kind {
            Kind::Element { combinator, .. } => Some(combinator),
            _ => None,
        }
    }

    pub(crate) fn is_expression(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Expression { .. })
    }

    pub(crate) fn is_keyword(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Keyword)
    }

    pub(crate) fn is_dimension(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Dimension { .. })
    }

    pub(crate) fn is_color(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Color { .. })
    }

    pub(crate) fn is_quoted(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Quoted { .. })
    }

    pub(crate) fn is_anonymous(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Anonymous { .. })
    }

    pub(crate) fn is_comment(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Comment { .. })
    }

    pub(crate) fn is_paren(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Paren)
    }

    pub(crate) fn is_variable(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::Variable { .. })
    }

    pub(crate) fn is_node_array(&self, id: Id) -> bool {
        matches!(self.n(id).kind, Kind::NodeArray(_))
    }

    pub(crate) fn dimension_number(&self, id: Id) -> f64 {
        match self.n(id).value {
            Val::Num(n) => n,
            _ => f64::NAN,
        }
    }

    pub(crate) fn dimension_unit(&self, id: Id) -> &Unit {
        match &self.n(id).kind {
            Kind::Dimension { unit } => unit,
            _ => unreachable!("not a dimension"),
        }
    }

    pub(crate) fn color_parts(&self, id: Id) -> ([f64; 3], f64) {
        match self.n(id).kind {
            Kind::Color { rgb, alpha } => (rgb, alpha),
            _ => unreachable!("not a color"),
        }
    }

    /// The nodes of an `Expression` or a `Value` (their `value`).
    pub(crate) fn list_of(&self, id: Id) -> Vec<Id> {
        match &self.n(id).value {
            Val::List(l) => l.clone(),
            _ => Vec::new(),
        }
    }

    /// The text of a combinator (or of any node whose value is a string).
    pub(crate) fn text_of(&self, id: Id) -> &str {
        self.n(id).value.str().unwrap_or("")
    }

    /// The `value` node of a node (`Paren`, `Negative`, `Url`, ...).
    pub(crate) fn value_node(&self, id: Id) -> Option<Id> {
        self.n(id).value.node()
    }

    /// `index` of a node: its own, or that of the nodes it is in.
    pub(crate) fn index(&self, id: Id) -> usize {
        let mut node = Some(id);
        while let Some(n) = node {
            let n = self.n(n);
            if let Some(index) = n.own_index
                && index != 0
            {
                return index;
            }
            node = n.parent;
        }
        0
    }

    /// `fileInfo` of a node: its own, or that of the nodes it is in.
    pub(crate) fn file_info(&self, id: Id) -> Info {
        let mut node = Some(id);
        while let Some(n) = node {
            let n = self.n(n);
            if let Some(info) = &n.own_file_info {
                return info.clone();
            }
            node = n.parent;
        }
        self.none_info.clone()
    }

    pub(crate) fn filename(&self, id: Id) -> Option<String> {
        self.file_info(id).filename.clone()
    }

    pub(crate) fn allow_root(&self, id: Id) -> bool {
        match &self.n(id).kind {
            Kind::NodeArray(_)
            | Kind::Bool(_)
            | Kind::AtRule(_)
            | Kind::Ruleset(_)
            | Kind::Declaration(_)
            | Kind::Import(_)
            | Kind::Comment { .. }
            | Kind::Anonymous { .. }
            | Kind::Extend(_)
            | Kind::VariableCall { .. }
            | Kind::MixinCall(_) => true,
            Kind::Quoted { escaped, .. } => *escaped,
            _ => false,
        }
    }

    pub(crate) fn eval_first(&self, id: Id) -> bool {
        match &self.n(id).kind {
            Kind::DetachedRuleset { .. } => true,
            Kind::Ruleset(r) => r.mixin.is_some(),
            _ => false,
        }
    }

    pub(crate) fn is_ruleset_like(&self, id: Id) -> bool {
        match &self.n(id).kind {
            Kind::Ruleset(_) => true,
            Kind::Anonymous { ruleset_like, .. } => *ruleset_like,
            Kind::AtRule(a) => a.nestable.is_some() || a.rules.is_some() || a.name != "@charset",
            _ => false,
        }
    }

    /// `rules` of any node.
    pub(crate) fn node_rules(&self, id: Id) -> Option<&Vec<Id>> {
        match &self.n(id).kind {
            Kind::Ruleset(r) => r.rules.as_ref(),
            Kind::AtRule(a) => a.rules.as_ref(),
            _ => None,
        }
    }

    /// Whether a frame has a function registry.
    pub(crate) fn has_registry(&self, id: Id) -> bool {
        match &self.n(id).kind {
            Kind::Ruleset(r) => r.registry,
            _ => false,
        }
    }

    pub(crate) fn blocks_visibility(&self, id: Id) -> bool {
        self.n(id).visibility_blocks.unwrap_or(0) != 0
    }

    pub(crate) fn add_visibility_block(&mut self, id: Id) {
        let node = self.m(id);
        node.visibility_blocks = Some(node.visibility_blocks.unwrap_or(0) + 1);
    }

    pub(crate) fn remove_visibility_block(&mut self, id: Id) {
        let node = self.m(id);
        node.visibility_blocks = Some(node.visibility_blocks.unwrap_or(0) - 1);
    }

    pub(crate) fn ensure_visibility(&mut self, id: Id) {
        self.m(id).node_visible = Some(true);
    }

    pub(crate) fn ensure_invisibility(&mut self, id: Id) {
        self.m(id).node_visible = Some(false);
    }

    pub(crate) fn is_visible(&self, id: Id) -> bool {
        self.n(id).node_visible.unwrap_or(false)
    }

    /// `copyVisibilityInfo(node.visibilityInfo())`.
    pub(crate) fn copy_visibility(&mut self, id: Id, from: Id) {
        let (blocks, visible) = (self.n(from).visibility_blocks, self.n(from).node_visible);
        let node = self.m(id);
        node.visibility_blocks = blocks;
        node.node_visible = visible;
    }

    // The constructors.

    pub(crate) fn node_array(&mut self, nodes: Vec<Id>) -> Id {
        self.add(Kind::NodeArray(nodes), Val::Null)
    }

    pub(crate) fn bool_node(&mut self, value: bool) -> Id {
        self.add(Kind::Bool(value), Val::Null)
    }

    pub(crate) fn hole(&mut self) -> Id {
        self.add(Kind::Hole, Val::Null)
    }

    pub(crate) fn missing(&mut self) -> Id {
        self.add(Kind::Missing, Val::Null)
    }

    /// Whether the result of an `eval` is truthy.
    pub(crate) fn truthy(&self, id: Id) -> bool {
        !matches!(self.n(id).kind, Kind::Bool(false))
    }

    pub(crate) fn keyword(&mut self, value: &str) -> Id {
        self.add(Kind::Keyword, Val::Str(value.to_string()))
    }

    pub(crate) fn anonymous(&mut self, value: Val, index: Option<usize>, info: Option<Info>) -> Id {
        self.anonymous_full(value, index, info, false, false)
    }

    pub(crate) fn anonymous_full(
        &mut self,
        value: Val,
        index: Option<usize>,
        info: Option<Info>,
        map_lines: bool,
        ruleset_like: bool,
    ) -> Id {
        let id = self.add(
            Kind::Anonymous {
                map_lines,
                ruleset_like,
                prevent_reparse: false,
            },
            value,
        );
        self.located(id, index, info)
    }

    pub(crate) fn color(
        &mut self,
        rgb: [f64; 3],
        alpha: Option<f64>,
        original_form: Option<String>,
    ) -> Id {
        self.add(
            Kind::Color {
                rgb,
                alpha: alpha.unwrap_or(1.0),
            },
            original_form.map_or(Val::Null, Val::Str),
        )
    }

    /// `Color.hex`.
    pub(crate) fn color_hex(&mut self, digits: &str, original_form: Option<String>) -> Id {
        let size = if digits.len() >= 6 { 2 } else { 1 };
        let component = |i: usize| -> f64 {
            let text = &digits[i * size..(i + 1) * size];
            let text = if size == 2 {
                text.to_string()
            } else {
                format!("{text}{text}")
            };
            i64::from_str_radix(&text, 16).unwrap_or(0) as f64
        };
        let has_alpha = digits.len() > 3 * size;
        let rgb = [component(0), component(1), component(2)];
        let alpha = if has_alpha {
            Some(component(3) / 255.0)
        } else {
            None
        };
        self.color(rgb, alpha, original_form)
    }

    /// `Color.fromKeyword`.
    pub(crate) fn color_from_keyword(&mut self, keyword: &str) -> Option<Id> {
        let key = keyword.to_lowercase();
        if let Some(hex) = super::data::color_hex(&key) {
            return Some(self.color_hex(&hex[1..], Some(keyword.to_string())));
        }
        if key == "transparent" {
            return Some(self.color([0.0, 0.0, 0.0], Some(0.0), Some(keyword.to_string())));
        }
        None
    }

    /// `Dimension(value, unit)`: an error for NaN.
    pub(crate) fn dimension(&mut self, value: f64, unit: Unit) -> super::R<Id> {
        if value.is_nan() {
            return Err(LessError::new("Dimension is not a number.").into());
        }
        Ok(self.add(
            Kind::Dimension {
                unit: Box::new(unit),
            },
            Val::Num(value),
        ))
    }

    pub(crate) fn combinator(&mut self, value: Option<&str>) -> Id {
        let text = match value {
            Some(" ") => " ".to_string(),
            Some(v) => dart_trim(v).to_string(),
            None => String::new(),
        };
        self.add(Kind::Combinator, Val::Str(text))
    }

    /// `Element(combinator, value)`: `value` is a string or a node.
    pub(crate) fn element(
        &mut self,
        combinator: Id,
        value: Val,
        is_variable: bool,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let value = match value {
            Val::Str(s) => Val::Str(dart_trim(&s).to_string()),
            Val::Null => Val::Str(String::new()),
            other => other,
        };
        let id = self.add(
            Kind::Element {
                combinator,
                is_variable,
            },
            value,
        );
        self.located(id, index, info);
        self.m(combinator).parent = Some(id);
        id
    }

    pub(crate) fn selector_new(
        &mut self,
        elements: Option<Vec<Id>>,
        extend_list: Option<Vec<Id>>,
        condition: Option<Id>,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let elements = match elements {
            Some(e) => e,
            None => {
                let combinator = self.combinator(Some(""));
                vec![self.element(combinator, Val::Str("&".into()), false, index, info.clone())]
            }
        };
        let evald_condition = condition.is_none();
        let id = self.add(
            Kind::Selector(Box::new(Selector {
                elements: elements.clone(),
                extend_list,
                condition,
                evald_condition,
                media_empty: false,
                mixin_elements: None,
            })),
            Val::Null,
        );
        self.located(id, index, info);
        self.set_parents(&elements, id);
        id
    }

    pub(crate) fn selector_of(&mut self, elements: Vec<Id>) -> Id {
        self.selector_new(Some(elements), None, None, None, None)
    }

    /// `Selector.createEmptySelectors`.
    pub(crate) fn empty_selectors(&mut self, index: Option<usize>, info: Option<Info>) -> Vec<Id> {
        let selector = self.selector_new(None, None, None, index, info);
        self.selector_mut(selector).media_empty = true;
        vec![selector]
    }

    /// `Selector.createDerived`.
    pub(crate) fn create_derived(
        &mut self,
        selector: Id,
        elements: Vec<Id>,
        extend_list: Option<Vec<Id>>,
        evald_condition: Option<bool>,
    ) -> Id {
        let (own_extends, own_condition, media_empty) = {
            let s = self.selector(selector);
            (s.extend_list.clone(), s.evald_condition, s.media_empty)
        };
        let index = Some(self.index(selector));
        let info = Some(self.file_info(selector));
        let id = self.selector_new(
            Some(elements),
            extend_list.or(own_extends),
            None,
            index,
            info,
        );
        self.copy_visibility(id, selector);
        let s = self.selector_mut(id);
        s.evald_condition = evald_condition.unwrap_or(own_condition);
        s.media_empty = media_empty;
        id
    }

    pub(crate) fn ruleset_new(
        &mut self,
        selectors: Option<Vec<Id>>,
        rules: Option<Vec<Id>>,
        strict_imports: bool,
    ) -> Id {
        let id = self.add(
            Kind::Ruleset(Box::new(Ruleset {
                selectors: selectors.clone(),
                rules: rules.clone(),
                strict_imports,
                ..Ruleset::default()
            })),
            Val::Null,
        );
        if let Some(s) = &selectors {
            self.set_parents(s, id);
        }
        if let Some(r) = &rules {
            self.set_parents(r, id);
        }
        id
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn mixin_definition(
        &mut self,
        name: Option<&str>,
        params: Vec<MixinArg>,
        rules: Option<Vec<Id>>,
        condition: Option<Id>,
        variadic: bool,
        frames: Option<Vec<Id>>,
        body: Option<Id>,
    ) -> Id {
        let combinator = self.combinator(None);
        let element = self.element(
            combinator,
            Val::Str(name.unwrap_or("").to_string()),
            false,
            None,
            None,
        );
        let selector = self.selector_of(vec![element]);
        let name = match name {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => "anonymous mixin".into(),
        };
        // `Ruleset.bare`: the parents are not set.
        self.add(
            Kind::Ruleset(Box::new(Ruleset {
                selectors: Some(vec![selector]),
                rules,
                mixin: Some(Box::new(MixinDef {
                    name,
                    params,
                    condition,
                    variadic,
                    frames,
                    body,
                })),
                ..Ruleset::default()
            })),
            Val::Null,
        )
    }

    pub(crate) fn detached_ruleset(&mut self, ruleset: Option<Id>, frames: Option<Vec<Id>>) -> Id {
        let id = self.add(Kind::DetachedRuleset { ruleset, frames }, Val::Null);
        self.set_parent(ruleset, id);
        id
    }

    pub(crate) fn expression(&mut self, value: Vec<Id>, no_spacing: Option<bool>) -> Id {
        let id = self.add(
            Kind::Expression {
                parens: false,
                parens_in_op: false,
            },
            Val::List(value),
        );
        self.m(id).no_spacing = no_spacing;
        id
    }

    pub(crate) fn value(&mut self, value: Vec<Id>) -> Id {
        self.add(Kind::Value, Val::List(value))
    }

    pub(crate) fn paren(&mut self, node: Id) -> Id {
        self.add(Kind::Paren, Val::Node(node))
    }

    pub(crate) fn negative(&mut self, node: Id) -> Id {
        self.add(Kind::Negative, Val::Node(node))
    }

    pub(crate) fn operation(&mut self, op: &str, operands: Vec<Id>, is_spaced: bool) -> Id {
        self.add(
            Kind::Operation {
                op: op.to_string(),
                operands,
                is_spaced,
            },
            Val::Null,
        )
    }

    pub(crate) fn variable(&mut self, name: &str, index: Option<usize>, info: Option<Info>) -> Id {
        let id = self.add(
            Kind::Variable {
                name: name.to_string(),
                evaluating: false,
            },
            Val::Null,
        );
        self.located(id, index, info)
    }

    pub(crate) fn property(&mut self, name: &str, index: Option<usize>, info: Option<Info>) -> Id {
        let id = self.add(
            Kind::Property {
                name: name.to_string(),
                evaluating: false,
            },
            Val::Null,
        );
        self.located(id, index, info)
    }

    pub(crate) fn quoted(
        &mut self,
        quote: &str,
        value: &str,
        escaped: bool,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let id = self.add(
            Kind::Quoted {
                quote: quote.to_string(),
                escaped,
                loose: false,
            },
            Val::Str(value.to_string()),
        );
        self.located(id, index, info)
    }

    pub(crate) fn url(
        &mut self,
        value: Id,
        index: Option<usize>,
        info: Option<Info>,
        is_evald: bool,
    ) -> Id {
        let id = self.add(Kind::Url { is_evald }, Val::Node(value));
        self.located(id, index, info)
    }

    pub(crate) fn call(
        &mut self,
        name: &str,
        args: Option<Vec<Id>>,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let id = self.add(
            Kind::Call {
                name: name.to_string(),
                args,
                calc: name == "calc",
            },
            Val::Null,
        );
        self.located(id, index, info)
    }

    pub(crate) fn comment(
        &mut self,
        value: &str,
        is_line_comment: bool,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let id = self.add(
            Kind::Comment {
                is_line_comment,
                debug_info: None,
            },
            Val::Str(value.to_string()),
        );
        self.located(id, index, info)
    }

    pub(crate) fn assignment(&mut self, key: &str, value: Id) -> Id {
        self.add(
            Kind::Assignment {
                key: key.to_string(),
            },
            Val::Node(value),
        )
    }

    pub(crate) fn attribute(
        &mut self,
        key: Val,
        op: Option<String>,
        value: Val,
        cif: Option<String>,
    ) -> Id {
        self.add(Kind::Attribute { key, op, cif }, value)
    }

    pub(crate) fn condition(
        &mut self,
        op: &str,
        lvalue: Id,
        rvalue: Id,
        index: Option<usize>,
        negate: bool,
    ) -> Id {
        let id = self.add(
            Kind::Condition {
                op: op.to_string(),
                lvalue,
                rvalue,
                negate,
            },
            Val::Null,
        );
        self.m(id).own_index = index;
        id
    }

    pub(crate) fn unicode_descriptor(&mut self, value: &str) -> Id {
        self.add(Kind::UnicodeDescriptor, Val::Str(value.to_string()))
    }

    pub(crate) fn javascript(
        &mut self,
        expression: &str,
        escaped: bool,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let id = self.add(
            Kind::JavaScript {
                expression: expression.to_string(),
                escaped,
            },
            Val::Null,
        );
        self.located(id, index, info)
    }

    pub(crate) fn variable_call(
        &mut self,
        variable: &str,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let id = self.add(
            Kind::VariableCall {
                variable: variable.to_string(),
            },
            Val::Null,
        );
        self.located(id, index, info)
    }

    pub(crate) fn namespace_value(
        &mut self,
        rule_call: Id,
        lookups: Vec<String>,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let id = self.add(Kind::NamespaceValue { lookups }, Val::Node(rule_call));
        self.located(id, index, info)
    }

    pub(crate) fn query_in_parens(
        &mut self,
        op: &str,
        lvalue: Option<Id>,
        mvalue: Option<Id>,
        op2: Option<String>,
        rvalue: Option<Id>,
        index: Option<usize>,
    ) -> Id {
        let id = self.add(
            Kind::QueryInParens(Box::new(Query {
                op: op.to_string(),
                lvalue,
                mvalue,
                op2,
                rvalue,
            })),
            Val::Null,
        );
        self.m(id).own_index = index;
        id
    }

    pub(crate) fn mixin_call(
        &mut self,
        elements: Option<Vec<Id>>,
        args: Option<Vec<MixinArg>>,
        index: Option<usize>,
        info: Option<Info>,
        important: bool,
    ) -> Id {
        let selector = self.selector_new(elements, None, None, None, None);
        let id = self.add(
            Kind::MixinCall(Box::new(MixinCall {
                selector,
                arguments: args.unwrap_or_default(),
                important,
            })),
            Val::Null,
        );
        self.located(id, index, info);
        self.m(selector).parent = Some(id);
        id
    }

    pub(crate) fn extend_new(
        &mut self,
        selector: Id,
        option: Option<String>,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let object_id = self.next_extend_id;
        self.next_extend_id += 1;
        let allow_before = matches!(option.as_deref(), Some("all") | Some("!all"));
        let id = self.add(
            Kind::Extend(Box::new(Extend {
                selector,
                option,
                object_id,
                parent_ids: vec![object_id],
                allow_before,
                self_selectors: Vec::new(),
                ruleset: None,
                first_extend_on_this_selector_path: false,
                has_found_matches: false,
            })),
            Val::Null,
        );
        self.located(id, index, info);
        self.m(selector).parent = Some(id);
        id
    }

    /// `Declaration(name, value, ...)`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn declaration(
        &mut self,
        name: DeclName,
        value: Id,
        important: Option<&str>,
        merge: Option<String>,
        index: Option<usize>,
        info: Option<Info>,
        inline: bool,
        variable: Option<bool>,
    ) -> Id {
        let important = match important {
            None | Some("") => String::new(),
            Some(i) => format!(" {}", dart_trim(i)),
        };
        let variable = variable.unwrap_or(matches!(&name, DeclName::Str(n) if n.starts_with('@')));
        // The rules of a mixin call assigned to a variable.
        let value = if let Kind::NodeArray(nodes) = &self.n(value).kind {
            let nodes = nodes.clone();
            let anonymous = self.anonymous(Val::List(nodes), None, None);
            self.value(vec![anonymous])
        } else {
            value
        };
        let id = self.add(
            Kind::Declaration(Box::new(Declaration {
                name,
                important,
                merge,
                inline,
                variable,
                parsed: false,
            })),
            Val::Node(value),
        );
        self.located(id, index, info);
        self.m(value).parent = Some(id);
        id
    }

    pub(crate) fn simple_declaration(&mut self, name: &str, value: Id) -> Id {
        self.declaration(
            DeclName::Str(name.to_string()),
            value,
            None,
            None,
            None,
            None,
            false,
            None,
        )
    }

    pub(crate) fn import_new(
        &mut self,
        path: Option<Id>,
        features: Option<Id>,
        options: ImportOptions,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let id = self.add(
            Kind::Import(Box::new(Import {
                options: options.clone(),
                path,
                features,
                ..Import::default()
            })),
            Val::Null,
        );
        self.located(id, index, info);
        let css = if options.less.is_some() || options.inline {
            Some(options.less != Some(true) || options.inline)
        } else if self.import_path_text(id).is_some_and(|t| import_is_css(&t)) {
            Some(true)
        } else {
            None
        };
        self.import_mut(id).css = css;
        self.set_parent(features, id);
        self.set_parent(path, id);
        id
    }

    /// The path node of an import (inside its `url()`).
    pub(crate) fn import_path_node(&self, id: Id) -> Option<Id> {
        let path = self.import(id).path?;
        match self.n(path).kind {
            Kind::Url { .. } => self.value_node(path),
            _ => Some(path),
        }
    }

    pub(crate) fn import_path_text(&self, id: Id) -> Option<String> {
        let path = self.import_path_node(id)?;
        self.n(path).value.str().map(str::to_string)
    }

    /// `AtRule(name, value, block)`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn at_rule_new(
        &mut self,
        name: &str,
        value: Option<Id>,
        block: AtRuleBlock,
        index: Option<usize>,
        info: Option<Info>,
        debug_info: Option<DebugInfo>,
        is_rooted: bool,
    ) -> Id {
        let id = self.add(
            Kind::AtRule(Box::new(AtRule {
                name: name.to_string(),
                is_rooted,
                debug_info,
                ..AtRule::default()
            })),
            value.map_or(Val::Null, Val::Node),
        );
        self.located(id, index, info.clone());
        let mut simple_block = false;
        let mut declarations: Option<Vec<Id>> = None;
        let mut rules: Option<Vec<Id>> = None;
        match block {
            AtRuleBlock::None => return id,
            AtRuleBlock::List(block) => {
                let mut all_ruleset_declarations = true;
                for &rule in &block {
                    if self.node_type(rule) == NodeType::Ruleset
                        && let Some(r) = self.node_rules(rule)
                    {
                        let r = r.clone();
                        all_ruleset_declarations =
                            all_ruleset_declarations && self.declarations_block(&r, true);
                    }
                }
                if self.declarations_block(&block, false) && !is_rooted {
                    simple_block = true;
                    declarations = Some(block);
                } else if all_ruleset_declarations
                    && block.len() == 1
                    && !is_rooted
                    && value.is_none()
                {
                    simple_block = true;
                    declarations = Some(self.node_rules(block[0]).cloned().unwrap_or(block));
                } else {
                    rules = Some(block);
                }
            }
            AtRuleBlock::Ruleset(ruleset) => {
                let ruleset_rules = self.ruleset(ruleset).rules.clone().unwrap_or_default();
                if self.declarations_block(&ruleset_rules, false) && !is_rooted && value.is_none() {
                    simple_block = true;
                    declarations = self.ruleset(ruleset).rules.clone();
                } else {
                    rules = Some(vec![ruleset]);
                    let selectors = self.empty_selectors(index, info);
                    self.ruleset_mut(ruleset).selectors = Some(selectors);
                }
            }
        }
        if !simple_block {
            for &rule in rules.as_deref().unwrap_or(&[]) {
                if let Kind::Ruleset(r) = &mut self.m(rule).kind {
                    r.allow_imports = true;
                }
            }
        }
        if let Some(d) = &declarations {
            self.set_parents(d, id);
        }
        if let Some(r) = &rules {
            self.set_parents(r, id);
        }
        let a = self.at_rule_mut(id);
        a.simple_block = simple_block;
        a.declarations = declarations;
        a.rules = rules;
        id
    }

    /// `AtRule.declarationsBlock`.
    pub(crate) fn declarations_block(&self, rules: &[Id], mergeable: bool) -> bool {
        for &node in rules {
            if let Kind::Declaration(d) = &self.n(node).kind {
                if !mergeable && d.is_merged() {
                    return false;
                }
            } else if self.node_type(node) != NodeType::Comment {
                return false;
            }
        }
        true
    }

    /// `Media(rules, features)` and `Container(rules, features)`
    /// (`NestableAtRule`).
    pub(crate) fn nestable_new(
        &mut self,
        kind: Nestable,
        rules: Option<Vec<Id>>,
        features: Option<NestFeatures>,
        index: Option<usize>,
        info: Option<Info>,
    ) -> Id {
        let id = self.add(
            Kind::AtRule(Box::new(AtRule {
                nestable: Some(kind),
                ..AtRule::default()
            })),
            Val::Null,
        );
        self.located(id, index, info.clone());
        let selectors = self.empty_selectors(index, info);
        let features = match features {
            Some(NestFeatures::List(list)) => self.value(list),
            Some(NestFeatures::Node(node)) => self.value(vec![node]),
            None => self.value(Vec::new()),
        };
        let block = self.ruleset_new(Some(selectors.clone()), rules, false);
        self.ruleset_mut(block).allow_imports = true;
        let a = self.at_rule_mut(id);
        a.features = Some(features);
        a.rules = Some(vec![block]);
        self.set_parents(&selectors, id);
        self.set_parent(Some(features), id);
        self.set_parents(&[block], id);
        id
    }
}

/// The block of an `AtRule` constructor: a list of rules or a ruleset.
pub(crate) enum AtRuleBlock {
    None,
    List(Vec<Id>),
    Ruleset(Id),
}

/// The features of a `NestableAtRule` constructor.
pub(crate) enum NestFeatures {
    List(Vec<Id>),
    Node(Id),
}

/// `Import._css`: `[#.&?]css([?;].*)?$`.
fn import_is_css(text: &str) -> bool {
    let b = text.as_bytes();
    // Find a `css` preceded by one of `#.&?` that is followed by the end or by
    // `?`/`;` (anything may follow those, except a line terminator).
    let mut i = 0;
    while let Some(p) = text[i..].find("css") {
        let at = i + p;
        if at > 0 && matches!(b[at - 1], b'#' | b'.' | b'&' | b'?') {
            let rest = &text[at + 3..];
            if rest.is_empty() {
                return true;
            }
            if (rest.starts_with('?') || rest.starts_with(';'))
                && !rest.contains(['\n', '\r', '\u{2028}', '\u{2029}'])
            {
                return true;
            }
        }
        i = at + 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_imports_are_recognised() {
        assert!(import_is_css("a.css"));
        assert!(import_is_css("a.css?x=1"));
        assert!(import_is_css("a?css"));
        assert!(!import_is_css("a.cssx"));
        assert!(!import_is_css("a.less"));
    }

    #[test]
    fn nodes_are_small() {
        assert!(
            std::mem::size_of::<Node>() <= 176,
            "{}",
            std::mem::size_of::<Node>()
        );
        let mut t = Tree::new();
        let ids: Vec<Id> = (0..2000).map(|i| t.keyword(&i.to_string())).collect();
        assert!(
            ids.iter()
                .enumerate()
                .all(|(i, &id)| t.text_of(id) == i.to_string())
        );
    }

    #[test]
    fn units_cancel() {
        let mut unit = Unit::new(
            Some(vec!["px".into(), "s".into()]),
            Some(vec!["px".into()]),
            None,
        );
        unit.cancel();
        assert_eq!(unit.text(), "s");
    }
}
