//! Template expressions: syntax tree, lexer and parser.

mod lexer;
mod parser;

pub(crate) use lexer::{Kind, Token, dart_double, tokenize};
pub(crate) use parser::units;
pub use parser::{
    InterpolatedText, TemplateBinding, parse_action, parse_binding, parse_interpolation,
    parse_simple_binding, parse_template_bindings,
};

/// A place in the source of a template: some UTF-16 units after a byte offset.
///
/// The official compiler counts units in the decoded text of an expression, so
/// the place is not exact after an entity. It is the same place here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Position {
    pub base: usize,
    pub units: usize,
}

impl From<usize> for Position {
    fn from(base: usize) -> Self {
        Position { base, units: 0 }
    }
}

/// Where an expression is in the template: its start and its end, in UTF-16
/// units after the same byte offset (`sourceSpan` of the official parser). An
/// expression that the template does not have, as one that a transformation
/// made, has an empty span.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub base: usize,
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn start(&self) -> Position {
        Position {
            base: self.base,
            units: self.start,
        }
    }

    pub fn end(&self) -> Position {
        Position {
            base: self.base,
            units: self.end,
        }
    }

    /// Whether the span covers nothing, so that no code maps to it.
    pub fn is_empty(&self) -> bool {
        self.end <= self.start
    }
}

/// An expression and where it is in the template.
#[derive(Clone, Debug)]
pub struct Expr {
    pub ast: Ast,
    pub span: Span,
    /// For the whole expression of a binding, the whole text that it was parsed
    /// from, spaces included (the span of `ASTWithSource` in the official
    /// parser).
    pub source: Option<Span>,
}

impl Expr {
    pub fn new(ast: Ast, span: Span) -> Self {
        Expr {
            ast,
            span,
            source: None,
        }
    }

    /// An expression that the template does not have.
    pub fn bare(ast: Ast) -> Self {
        Expr::new(ast, Span::default())
    }

    /// The expression without its parentheses, with its span.
    pub fn unparenthesized(&self) -> &Expr {
        let mut a = self;
        while let Ast::Parenthesized(inner) = &a.ast {
            a = inner;
        }
        a
    }
}

impl std::ops::Deref for Expr {
    type Target = Ast;

    fn deref(&self) -> &Ast {
        &self.ast
    }
}

/// The name of a member and where it is.
#[derive(Clone, Debug)]
pub struct Name {
    pub text: String,
    pub at: Position,
}

impl std::ops::Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

impl PartialEq<str> for Name {
    fn eq(&self, other: &str) -> bool {
        self.text == other
    }
}

impl Name {
    /// Where the name is (`nameSpan`).
    pub fn span(&self) -> Span {
        Span {
            base: self.at.base,
            start: self.at.units,
            end: self.at.units + parser::units(&self.text),
        }
    }
}

impl std::fmt::Display for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// A literal value.
#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Null,
    Bool(bool),
    /// A number, as Dart prints it.
    Number(String),
    Str(String),
}

/// A key of a map literal.
#[derive(Clone, Debug)]
pub enum MapKey {
    Property(String),
    Spread,
}

/// A template expression.
#[derive(Clone, Debug)]
pub enum Ast {
    Empty,
    ImplicitReceiver,
    ThisReceiver,
    Chain(Vec<Expr>),
    Conditional(Box<(Expr, Expr, Expr)>),
    PropertyRead(Box<Expr>, Name),
    SafePropertyRead(Box<Expr>, Name),
    KeyedRead(Box<(Expr, Expr)>),
    SafeKeyedRead(Box<(Expr, Expr)>),
    Pipe {
        value: Box<Expr>,
        name: String,
        args: Vec<Expr>,
    },
    Literal(Literal),
    Array(Vec<Expr>),
    Spread(Box<Expr>),
    Map(Vec<(MapKey, Expr)>),
    Interpolation {
        strings: Vec<String>,
        expressions: Vec<Expr>,
    },
    Binary {
        op: String,
        operands: Box<(Expr, Expr)>,
        at: Position,
    },
    Unary {
        op: String,
        operand: Box<Expr>,
        prefix: bool,
    },
    Not(Box<Expr>),
    Typeof(Box<Expr>),
    Void(Box<Expr>),
    NonNull(Box<Expr>),
    /// The named arguments, as [`Ast::Named`], come last.
    Call(Box<Expr>, Vec<Expr>),
    SafeCall(Box<Expr>, Vec<Expr>),
    /// A named argument of a call, in the AngularDart dialect.
    Named(String, Box<Expr>),
    Template {
        elements: Vec<String>,
        expressions: Vec<Expr>,
    },
    TaggedTemplate {
        tag: Box<Expr>,
        elements: Vec<String>,
        expressions: Vec<Expr>,
    },
    Parenthesized(Box<Expr>),
    Arrow {
        parameters: Vec<String>,
        body: Box<Expr>,
    },
    RegExp {
        body: String,
        flags: String,
    },
}

impl Ast {
    /// The expression without its parentheses.
    pub fn unwrapped(&self) -> &Ast {
        let mut a = self;
        while let Ast::Parenthesized(inner) = a {
            a = &inner.ast;
        }
        a
    }

    /// The name read from the component or a template variable, as in `name`.
    pub fn implicit_name(&self) -> Option<&str> {
        match self {
            Ast::PropertyRead(r, name) if matches!(r.ast, Ast::ImplicitReceiver) => Some(name),
            _ => None,
        }
    }

    /// Calls `f` for this expression and everything below it.
    pub fn walk(&self, f: &mut impl FnMut(&Ast)) {
        f(self);
        match self {
            Ast::Chain(l) | Ast::Array(l) => l.iter().for_each(|a| a.walk(f)),
            Ast::Conditional(c) => [&c.0, &c.1, &c.2].into_iter().for_each(|a| a.walk(f)),
            Ast::PropertyRead(a, _)
            | Ast::SafePropertyRead(a, _)
            | Ast::Named(_, a)
            | Ast::Spread(a)
            | Ast::Not(a)
            | Ast::Typeof(a)
            | Ast::Void(a)
            | Ast::NonNull(a)
            | Ast::Parenthesized(a) => a.walk(f),
            Ast::Unary { operand, .. } => operand.walk(f),
            Ast::Arrow { body, .. } => body.walk(f),
            Ast::KeyedRead(p) | Ast::SafeKeyedRead(p) | Ast::Binary { operands: p, .. } => {
                p.0.walk(f);
                p.1.walk(f);
            }
            Ast::Pipe { value, args, .. } => {
                value.walk(f);
                args.iter().for_each(|a| a.walk(f));
            }
            Ast::Map(entries) => entries.iter().for_each(|(_, v)| v.walk(f)),
            Ast::Interpolation { expressions, .. } | Ast::Template { expressions, .. } => {
                expressions.iter().for_each(|a| a.walk(f));
            }
            Ast::TaggedTemplate {
                tag, expressions, ..
            } => {
                tag.walk(f);
                expressions.iter().for_each(|a| a.walk(f));
            }
            Ast::Call(r, args) | Ast::SafeCall(r, args) => {
                r.walk(f);
                args.iter().for_each(|a| a.walk(f));
            }
            Ast::Empty
            | Ast::ImplicitReceiver
            | Ast::ThisReceiver
            | Ast::Literal(_)
            | Ast::RegExp { .. } => {}
        }
    }
}

/// Whether `op` assigns.
pub fn is_assignment(op: &str) -> bool {
    matches!(
        op,
        "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "**=" | "&&=" | "||=" | "??="
    )
}
