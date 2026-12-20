//! The syntax tree of a style sheet (`internal/css_ast`).

use super::decl_table::D;
use super::lexer::T;

pub(crate) const WHITESPACE_BEFORE: u8 = 1;
pub(crate) const WHITESPACE_AFTER: u8 = 2;

/// An `@import` or a `url()`. The printer writes `path` as it is.
#[derive(Clone, Debug)]
pub(crate) struct ImportRecord {
    pub path: String,
    pub start: usize,
    pub end: usize,
    /// Whether it is a `url()`.
    pub is_url: bool,
    /// Whether it is a `url()` that loads nothing: in the prelude of a rule.
    pub is_unused: bool,
    /// Whether a `url()` is printed with quotes.
    pub is_quoted: bool,
}

/// A parsed style sheet.
#[derive(Debug, Default)]
pub(crate) struct Ast {
    pub rules: Vec<Rule>,
    pub layers_pre_import: Vec<Vec<String>>,
    pub layers_post_import: Vec<Vec<String>>,
    /// The URL of the `/*# sourceMappingURL=... */` comment.
    pub source_map_comment: Option<String>,
}

/// A component value.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Token {
    pub kind: T,
    /// The source, without quotes and escapes.
    pub text: String,
    pub loc: usize,
    /// The tokens of a function or a block, without the delimiters.
    pub children: Option<Vec<Token>>,
    /// The import record of a URL.
    pub record: usize,
    /// The length of the number of a dimension.
    pub unit_offset: usize,
    pub whitespace: u8,
}

impl Token {
    pub fn new(kind: T, text: impl Into<String>, loc: usize) -> Self {
        Token {
            kind,
            text: text.into(),
            loc,
            children: None,
            record: 0,
            unit_offset: 0,
            whitespace: 0,
        }
    }

    pub fn with_whitespace(self, whitespace: u8) -> Self {
        Token { whitespace, ..self }
    }

    pub fn with_children(self, children: Vec<Token>) -> Self {
        Token {
            children: Some(children),
            ..self
        }
    }

    pub fn is(&self, kind: T, text: &str) -> bool {
        self.kind == kind && self.text.eq_ignore_ascii_case(text)
    }

    pub fn equal_ignoring_whitespace(&self, b: &Token) -> bool {
        self.kind == b.kind
            && self.text == b.text
            && self.record == b.record
            && match (&self.children, &b.children) {
                (None, None) => true,
                (Some(a), Some(b)) => tokens_equal_ignoring_whitespace(a, b),
                _ => false,
            }
    }

    /// The number, or the percentage as a part of `reference`.
    pub fn number_or_fraction(
        &self,
        reference: f64,
        below_0: bool,
        above_100: bool,
    ) -> Option<f64> {
        match self.kind {
            T::Number => parse_float(&self.text),
            T::Percentage => {
                let f = parse_float(self.percentage())?;
                Some(if !below_0 && f < 0.0 {
                    0.0
                } else if !above_100 && f > 100.0 {
                    reference
                } else {
                    f / 100.0 * reference
                })
            }
            _ => None,
        }
    }

    pub fn clamped_fraction(&self) -> Option<f64> {
        let f = parse_float(self.percentage()).filter(|_| self.kind == T::Percentage)?;
        Some(if f < 0.0 {
            0.0
        } else if f > 100.0 {
            1.0
        } else {
            f / 100.0
        })
    }

    pub fn percentage(&self) -> &str {
        self.text
            .get(..self.text.len().wrapping_sub(1))
            .unwrap_or("")
    }

    pub fn dimension_value(&self) -> &str {
        &self.text[..self.unit_offset]
    }

    pub fn dimension_unit(&self) -> &str {
        &self.text[self.unit_offset..]
    }
}

/// Reads a number as the official compiler does. `None` when it is not one, or
/// when it is too large.
pub(crate) fn parse_float(s: &str) -> Option<f64> {
    let first = s.bytes().next()?;
    if !matches!(first, b'+' | b'-' | b'.' | b'0'..=b'9') {
        return match s.to_ascii_lowercase().as_str() {
            "inf" | "infinity" => Some(f64::INFINITY),
            "nan" => Some(f64::NAN),
            _ => None,
        };
    }
    // Dart needs a digit after the point.
    if !s
        .bytes()
        .all(|b| matches!(b, b'0'..=b'9' | b'+' | b'-' | b'.' | b'e' | b'E'))
    {
        return None;
    }
    let mantissa = s.split(['e', 'E']).next().unwrap_or("");
    if mantissa.ends_with('.') {
        return None;
    }
    s.parse().ok().filter(|f: &f64| f.is_finite())
}

/// Compares tokens, but not their places.
pub(crate) fn tokens_equal(a: &[Token], b: &[Token]) -> bool {
    let equal = |(a, b): (&Token, &Token)| {
        (a.kind, &a.text, a.whitespace) == (b.kind, &b.text, b.whitespace)
            && (a.kind != T::Url || a.record == b.record)
            && match (&a.children, &b.children) {
                (None, None) => true,
                (Some(a), Some(b)) => tokens_equal(a, b),
                _ => false,
            }
    };
    a.len() == b.len() && a.iter().zip(b).all(equal)
}

pub(crate) fn tokens_equal_ignoring_whitespace(a: &[Token], b: &[Token]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.equal_ignoring_whitespace(b))
}

/// Compares as Go's `strings.EqualFold`, for `b` in ASCII.
pub(crate) fn equal_fold(a: &str, b: &str) -> bool {
    if a.is_ascii() {
        return a.eq_ignore_ascii_case(b);
    }
    // The only other characters that are an ASCII letter in another case.
    let folded: String = a
        .chars()
        .map(|c| match c {
            '\u{212a}' => 'k',
            '\u{17f}' => 's',
            c => c,
        })
        .collect();
    folded.eq_ignore_ascii_case(b)
}

/// A rule and where it starts.
#[derive(Clone, Debug)]
pub(crate) struct Rule {
    pub loc: usize,
    pub data: R,
}

impl Rule {
    pub fn new(loc: usize, data: R) -> Self {
        Rule { loc, data }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ImportConditions {
    pub queries: Vec<MediaQuery>,
    /// One token at most.
    pub layers: Vec<Token>,
    /// One token at most.
    pub supports: Vec<Token>,
}

#[derive(Clone, Debug)]
pub(crate) struct KeyframeBlock {
    pub selectors: Vec<String>,
    pub rules: Vec<Rule>,
    /// Where the first selector is.
    pub loc: usize,
    /// Where the `}` is; 0 without one.
    pub close: usize,
}

/// A name that the official compiler keeps as a symbol: where it is is where the
/// file names it first. Two are equal by the name.
#[derive(Clone, Debug)]
pub(crate) struct Symbol {
    pub name: String,
    pub loc: usize,
}

impl PartialEq for Symbol {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Declaration {
    pub key: D,
    pub key_text: String,
    pub value: Vec<Token>,
    pub important: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum R {
    AtCharset(String),
    AtImport {
        record: usize,
        conditions: Option<ImportConditions>,
    },
    AtKeyframes {
        at_token: String,
        name: Symbol,
        blocks: Vec<KeyframeBlock>,
        close: usize,
    },
    KnownAt {
        at_token: String,
        prelude: Vec<Token>,
        /// `None` without a block.
        rules: Option<Vec<Rule>>,
        close: usize,
    },
    UnknownAt {
        at_token: String,
        prelude: Vec<Token>,
        block: Option<Vec<Token>>,
    },
    Selector {
        selectors: Vec<ComplexSelector>,
        rules: Vec<Rule>,
        close: usize,
    },
    Qualified {
        prelude: Vec<Token>,
        rules: Vec<Rule>,
        close: usize,
    },
    Declaration(Declaration),
    BadDeclaration(Vec<Token>),
    Comment(String),
    AtLayer {
        names: Vec<Vec<String>>,
        /// `None` without a block.
        rules: Option<Vec<Rule>>,
        close: usize,
    },
    AtMedia {
        queries: Vec<MediaQuery>,
        rules: Vec<Rule>,
        close: usize,
    },
    AtScope {
        start: Option<Vec<ComplexSelector>>,
        end: Option<Vec<ComplexSelector>>,
        rules: Vec<Rule>,
        close: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MediaOp {
    None,
    Not,
    Only,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cmp {
    None,
    Eq,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Cmp {
    pub fn text(self) -> &'static str {
        match self {
            Cmp::Lt => "<",
            Cmp::Le => "<=",
            Cmp::Gt => ">",
            Cmp::Ge => ">=",
            Cmp::Eq | Cmp::None => "=",
        }
    }

    pub fn direction(self) -> i32 {
        match self {
            Cmp::Lt | Cmp::Le => -1,
            Cmp::Gt | Cmp::Ge => 1,
            Cmp::Eq | Cmp::None => 0,
        }
    }

    pub fn flipped(self) -> Self {
        match self {
            Cmp::Lt => Cmp::Ge,
            Cmp::Le => Cmp::Gt,
            Cmp::Gt => Cmp::Le,
            Cmp::Ge => Cmp::Lt,
            c => c,
        }
    }

    pub fn reversed(self) -> Self {
        match self {
            Cmp::Lt => Cmp::Gt,
            Cmp::Le => Cmp::Ge,
            Cmp::Gt => Cmp::Lt,
            Cmp::Ge => Cmp::Le,
            c => c,
        }
    }
}

/// A media query, and where it is.
#[derive(Clone, Debug)]
pub(crate) struct MediaQuery {
    pub loc: usize,
    pub data: MQ,
}

impl MediaQuery {
    pub fn new(loc: usize, data: MQ) -> Self {
        MediaQuery { loc, data }
    }

    pub fn equal_ignoring_whitespace(&self, b: &MediaQuery) -> bool {
        self.data.equal_ignoring_whitespace(&b.data)
    }
}

#[derive(Clone, Debug)]
pub(crate) enum MQ {
    Type {
        op: MediaOp,
        name: String,
        and: Option<Box<MediaQuery>>,
    },
    Not(Box<MediaQuery>),
    Binary {
        is_or: bool,
        terms: Vec<MediaQuery>,
    },
    Tokens(Vec<Token>),
    Plain {
        name: String,
        value: Option<Vec<Token>>,
    },
    Range {
        before: Vec<Token>,
        before_cmp: Cmp,
        name: String,
        after_cmp: Cmp,
        after: Vec<Token>,
        name_loc: usize,
    },
}

impl MQ {
    pub fn equal_ignoring_whitespace(&self, b: &MQ) -> bool {
        use MQ as Q;
        match (self, b) {
            (
                Q::Type { op, name, and },
                Q::Type {
                    op: op_b,
                    name: name_b,
                    and: and_b,
                },
            ) => {
                op == op_b
                    && name == name_b
                    && match (and, and_b) {
                        (None, None) => true,
                        (Some(a), Some(b)) => a.equal_ignoring_whitespace(b),
                        _ => false,
                    }
            }
            (Q::Not(a), Q::Not(b)) => a.equal_ignoring_whitespace(b),
            (
                Q::Binary { is_or, terms },
                Q::Binary {
                    is_or: is_or_b,
                    terms: terms_b,
                },
            ) => is_or == is_or_b && queries_equal_ignoring_whitespace(terms, terms_b),
            (Q::Tokens(a), Q::Tokens(b)) => tokens_equal_ignoring_whitespace(a, b),
            (
                Q::Plain { name, value },
                Q::Plain {
                    name: name_b,
                    value: value_b,
                },
            ) => {
                let tokens = |v: &'_ Option<Vec<Token>>| v.as_deref().unwrap_or_default().to_vec();
                name == name_b && tokens_equal_ignoring_whitespace(&tokens(value), &tokens(value_b))
            }
            (
                Q::Range {
                    before,
                    before_cmp,
                    name,
                    after_cmp,
                    after,
                    ..
                },
                Q::Range {
                    before: before_b,
                    before_cmp: before_cmp_b,
                    name: name_b,
                    after_cmp: after_cmp_b,
                    after: after_b,
                    ..
                },
            ) => {
                (before_cmp, after_cmp, name) == (before_cmp_b, after_cmp_b, name_b)
                    && tokens_equal_ignoring_whitespace(before, before_b)
                    && tokens_equal_ignoring_whitespace(after, after_b)
            }
            _ => false,
        }
    }
}

pub(crate) fn queries_equal_ignoring_whitespace(a: &[MediaQuery], b: &[MediaQuery]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.equal_ignoring_whitespace(b))
}

/// Compound selectors with combinators.
#[derive(Clone, Debug, Default)]
pub(crate) struct ComplexSelector(pub Vec<CompoundSelector>);

impl ComplexSelector {
    pub fn contains_nesting_combinator(&self) -> bool {
        self.0.iter().any(|inner| {
            !inner.nesting_locs.is_empty()
                || inner.subclasses.iter().any(|ss| match &ss.data {
                    SS::PseudoList { selectors, .. } => selectors
                        .iter()
                        .any(ComplexSelector::contains_nesting_combinator),
                    _ => false,
                })
        })
    }

    pub fn is_relative(&self) -> bool {
        self.0[0].combinator.is_some() || !self.contains_nesting_combinator()
    }

    pub fn uses_pseudo_element(&self) -> bool {
        let subclasses = self.0.iter().flat_map(|s| &s.subclasses);
        subclasses.into_iter().any(|ss| match &ss.data {
            SS::Pseudo {
                name, is_element, ..
            } => {
                *is_element
                    || matches!(
                        name.as_str(),
                        "before" | "after" | "first-line" | "first-letter"
                    )
            }
            _ => false,
        })
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct CompoundSelector {
    pub type_selector: Option<NamespacedName>,
    pub subclasses: Vec<SubclassSelector>,
    /// Where each `&` is.
    pub nesting_locs: Vec<usize>,
    /// `>`, `+` or `~`.
    pub combinator: Option<char>,
    pub combinator_loc: usize,
}

impl CompoundSelector {
    pub fn is_single_ampersand(&self) -> bool {
        self.nesting_locs.len() == 1
            && self.combinator.is_none()
            && self.type_selector.is_none()
            && self.subclasses.is_empty()
    }
}

/// Two are equal without their places.
#[derive(Clone, Debug)]
pub(crate) struct NameToken {
    pub text: String,
    pub kind: T,
    pub start: usize,
}

impl PartialEq for NameToken {
    fn eq(&self, other: &Self) -> bool {
        (&self.text, self.kind) == (&other.text, other.kind)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NamespacedName {
    /// An identifier or `*`, before a `|`.
    pub prefix: Option<NameToken>,
    /// An identifier or `*`.
    pub name: NameToken,
}

#[derive(Clone, Debug)]
pub(crate) struct SubclassSelector {
    pub data: SS,
    pub start: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PseudoClass {
    Global,
    Has,
    Is,
    Local,
    Not,
    NthChild,
    NthLastChild,
    NthLastOfType,
    NthOfType,
    Where,
}

impl PseudoClass {
    const ALL: [PseudoClass; 10] = [
        PseudoClass::Global,
        PseudoClass::Has,
        PseudoClass::Is,
        PseudoClass::Local,
        PseudoClass::Not,
        PseudoClass::NthChild,
        PseudoClass::NthLastChild,
        PseudoClass::NthLastOfType,
        PseudoClass::NthOfType,
        PseudoClass::Where,
    ];

    pub fn of(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    pub fn has_nth_index(self) -> bool {
        use PseudoClass as P;
        matches!(
            self,
            P::NthChild | P::NthLastChild | P::NthLastOfType | P::NthOfType
        )
    }

    pub fn name(self) -> &'static str {
        match self {
            PseudoClass::Global => "global",
            PseudoClass::Has => "has",
            PseudoClass::Is => "is",
            PseudoClass::Local => "local",
            PseudoClass::Not => "not",
            PseudoClass::NthChild => "nth-child",
            PseudoClass::NthLastChild => "nth-last-child",
            PseudoClass::NthLastOfType => "nth-last-of-type",
            PseudoClass::NthOfType => "nth-of-type",
            PseudoClass::Where => "where",
        }
    }
}

/// `An+B`. The second part may be `even` or `odd`.
#[derive(Clone, Debug, Default)]
pub(crate) struct NthIndex {
    pub a: String,
    pub b: String,
}

impl NthIndex {
    /// The shortest way to write it.
    pub fn minify(&mut self) {
        if self.b == "even" {
            self.a = "2".to_string();
            self.b = String::new();
        } else if self.a == "2" && self.b == "1" {
            self.a = String::new();
            self.b = "odd".to_string();
        } else if self.a == "0" {
            self.a = String::new();
            if self.b.is_empty() {
                self.b = "0".to_string();
            }
        } else if self.b == "0" && !self.a.is_empty() {
            self.b = String::new();
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum SS {
    Hash(Symbol),
    Class(Symbol),
    Attribute {
        name: NamespacedName,
        /// Empty, or one of `=`, `~=`, `|=`, `^=`, `$=` and `*=`.
        op: &'static str,
        value: String,
        modifier: Option<char>,
    },
    Pseudo {
        name: String,
        /// `None` without parentheses.
        args: Option<Vec<Token>>,
        /// Whether it has two colons.
        is_element: bool,
    },
    PseudoList {
        kind: PseudoClass,
        selectors: Vec<ComplexSelector>,
        index: NthIndex,
    },
}
