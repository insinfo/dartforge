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
    Chain(Vec<Ast>),
    Conditional(Box<(Ast, Ast, Ast)>),
    PropertyRead(Box<Ast>, Name),
    SafePropertyRead(Box<Ast>, String),
    KeyedRead(Box<(Ast, Ast)>),
    SafeKeyedRead(Box<(Ast, Ast)>),
    Pipe {
        value: Box<Ast>,
        name: String,
        args: Vec<Ast>,
    },
    Literal(Literal),
    Array(Vec<Ast>),
    Spread(Box<Ast>),
    Map(Vec<(MapKey, Ast)>),
    Interpolation {
        strings: Vec<String>,
        expressions: Vec<Ast>,
    },
    Binary {
        op: String,
        operands: Box<(Ast, Ast)>,
        at: Position,
    },
    Unary {
        op: String,
        operand: Box<Ast>,
        prefix: bool,
    },
    Not(Box<Ast>),
    Typeof(Box<Ast>),
    Void(Box<Ast>),
    NonNull(Box<Ast>),
    /// The named arguments, as [`Ast::Named`], come last.
    Call(Box<Ast>, Vec<Ast>),
    SafeCall(Box<Ast>, Vec<Ast>),
    /// A named argument of a call, in the AngularDart dialect.
    Named(String, Box<Ast>),
    Template {
        elements: Vec<String>,
        expressions: Vec<Ast>,
    },
    TaggedTemplate {
        tag: Box<Ast>,
        elements: Vec<String>,
        expressions: Vec<Ast>,
    },
    Parenthesized(Box<Ast>),
    Arrow {
        parameters: Vec<String>,
        body: Box<Ast>,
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
            a = inner;
        }
        a
    }

    /// The name read from the component or a template variable, as in `name`.
    pub fn implicit_name(&self) -> Option<&str> {
        match self {
            Ast::PropertyRead(r, name) if matches!(**r, Ast::ImplicitReceiver) => Some(name),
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
