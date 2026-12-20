//! Parser of template expressions.
//!
//! The official parser recovers from errors to report all of them. Every error
//! makes the official compiler fail, so this parser stops at the first one.

use super::lexer::{Kind, Token, tokenize};
use super::{Ast, Literal, MapKey, Name, Position, is_assignment};
use crate::names::trim;

type Parsed<T> = Result<T, String>;

/// The texts and expressions of a text with `{{ }}`.
pub type InterpolatedText = Ast;

/// One binding of the microsyntax of structural directives.
#[derive(Clone, Debug)]
pub enum TemplateBinding {
    /// `let key = value` or `expression as key`.
    Variable { key: String, value: Option<String> },
    /// `key: expression`. `at` is where the key is in the value of the
    /// attribute, or `None` for the key in its name.
    Expression {
        key: String,
        value: Option<Ast>,
        at: Option<Position>,
    },
}

struct Parser<'a> {
    input: &'a str,
    /// Where the input is in the template.
    at: Position,
    tokens: Vec<Token>,
    i: usize,
    /// Whether assignments and chains are allowed.
    action: bool,
    /// Whether calls accept named arguments and a comma after the last one.
    named: bool,
}

/// Parses an event handler at `at` in the template. `named` allows the named
/// arguments of the AngularDart dialect, as in the other functions.
///
/// # Errors
///
/// Returns the message of the first syntax error.
pub fn parse_action(input: &str, at: usize, named: bool) -> Parsed<Ast> {
    parse(input, at, true, named)
}

/// Parses a binding expression.
///
/// # Errors
///
/// Returns the message of the first syntax error.
pub fn parse_binding(input: &str, at: usize, named: bool) -> Parsed<Ast> {
    parse(input, at, false, named)
}

/// Parses a host binding, which cannot use pipes.
///
/// # Errors
///
/// Returns the message of the first syntax error.
pub fn parse_simple_binding(input: &str, named: bool) -> Parsed<Ast> {
    let ast = parse(input, 0, false, named)?;
    let mut pipes = false;
    ast.walk(&mut |a| pipes |= matches!(a, Ast::Pipe { .. }));
    if pipes {
        Err(format!(
            "Host binding expression cannot contain pipes [{input}]"
        ))
    } else {
        Ok(ast)
    }
}

fn parse(input: &str, at: usize, action: bool, named: bool) -> Parsed<Ast> {
    check_no_interpolation(input)?;
    parse_stripped(input, strip_comments(input), at.into(), action, named)
}

fn parse_stripped(
    input: &str,
    source: &str,
    at: Position,
    action: bool,
    named: bool,
) -> Parsed<Ast> {
    Parser {
        input,
        at,
        tokens: tokenize(source)?,
        i: 0,
        action,
        named,
    }
    .chain()
}

/// The length of `text` in UTF-16 units.
pub(crate) fn units(text: &str) -> usize {
    if text.is_ascii() {
        text.len()
    } else {
        text.encode_utf16().count()
    }
}

/// Parses a text with `{{ }}` at `at` in the template, or returns `None` when it
/// has no expression. `units_of` gives the units before an interpolation in the
/// template from those in `input`.
///
/// # Errors
///
/// Returns the message of the first syntax error.
pub fn parse_interpolation(
    input: &str,
    at: usize,
    units_of: impl Fn(usize) -> usize,
    named: bool,
) -> Parsed<Option<InterpolatedText>> {
    let mut strings = Vec::new();
    let mut expressions = Vec::new();
    let mut i = 0;
    loop {
        let start = i;
        let Some(open) = input[i..].find("{{").map(|p| p + i) else {
            strings.push(input[start..].to_string());
            break;
        };
        let Some(end) = interpolation_end(input, open + 2) else {
            strings.push(input[start..].to_string());
            break;
        };
        strings.push(input[start..open].to_string());
        let text = &input[open + 2..end];
        if trim(text).is_empty() {
            return Err(format!(
                "Blank expressions are not allowed in interpolated strings [{input}]"
            ));
        }
        let source = strip_comments(text);
        if source.len() < text.len() && trim(source).is_empty() {
            return Err(format!(
                "Interpolation expression cannot only contain a comment [{input}]"
            ));
        }
        let at = Position {
            base: at,
            units: units_of(units(&input[..open])) + 2,
        };
        expressions.push(parse_stripped(text, source, at, false, named)?);
        i = end + 2;
    }
    if expressions.is_empty() {
        return Ok(None);
    }
    Ok(Some(Ast::Interpolation {
        strings,
        expressions,
    }))
}

/// Parses the microsyntax `*key="value"`, whose value is at `at`.
///
/// # Errors
///
/// Returns the message of the first syntax error.
pub fn parse_template_bindings(
    key: &str,
    value: &str,
    at: usize,
    named: bool,
) -> Parsed<Vec<TemplateBinding>> {
    let mut p = Parser {
        input: value,
        at: at.into(),
        tokens: tokenize(value)?,
        i: 0,
        action: false,
        named,
    };
    let mut out = Vec::new();
    p.directive_keyword_bindings(key, None, &mut out)?;
    while p.i < p.tokens.len() {
        if p.take_keyword("let") {
            let name = p.template_binding_key()?;
            let value = if p.eat_op("=") {
                Some(p.template_binding_key()?)
            } else {
                None
            };
            out.push(TemplateBinding::Variable { key: name, value });
        } else {
            let at = p.position(p.i);
            let k = p.template_binding_key()?;
            if let Some(b) = p.as_binding(&k)? {
                out.push(b);
            } else {
                let mut full = key.to_string();
                let mut chars = k.chars();
                if let Some(c) = chars.next() {
                    full.extend(c.to_uppercase());
                    full.push_str(chars.as_str());
                }
                p.directive_keyword_bindings(&full, Some(at), &mut out)?;
            }
        }
        p.statement_terminator();
    }
    Ok(out)
}

fn is_quote(c: u8) -> bool {
    matches!(c, b'\'' | b'"' | b'`')
}

/// The positions outside quotes, from `start`.
fn unquoted(input: &str, start: usize) -> impl Iterator<Item = usize> + '_ {
    let mut quote = None;
    let mut escapes = 0usize;
    input
        .as_bytes()
        .iter()
        .enumerate()
        .skip(start)
        .filter_map(move |(i, &c)| {
            let mut free = false;
            if is_quote(c) && quote.is_none_or(|q| q == c) && escapes.is_multiple_of(2) {
                quote = if quote.is_none() { Some(c) } else { None };
            } else {
                free = quote.is_none();
            }
            escapes = if c == b'\\' { escapes + 1 } else { 0 };
            free.then_some(i)
        })
}

fn interpolation_end(input: &str, start: usize) -> Option<usize> {
    let b = input.as_bytes();
    for i in unquoted(input, start) {
        if b[i..].starts_with(b"}}") {
            return Some(i);
        }
        if b[i..].starts_with(b"//") {
            return input[i..].find("}}").map(|p| p + i);
        }
    }
    None
}

fn check_no_interpolation(input: &str) -> Parsed<()> {
    if input.starts_with("{{") && interpolation_end(input, 1).is_some() {
        return Err(format!(
            "Got interpolation ({{{{}}}}) where expression was expected [{input}]"
        ));
    }
    Ok(())
}

fn strip_comments(input: &str) -> &str {
    let b = input.as_bytes();
    let mut quote = None;
    let mut i = 0;
    while i + 1 < b.len() {
        let c = b[i];
        if c == b'\\' {
            i += 2;
            continue;
        }
        if c == b'/' && b[i + 1] == b'/' && quote.is_none() {
            return &input[..i];
        }
        if quote == Some(c) {
            quote = None;
        } else if quote.is_none() && is_quote(c) {
            quote = Some(c);
        }
        i += 1;
    }
    input
}

impl Parser<'_> {
    fn next(&self) -> Option<&Token> {
        self.tokens.get(self.i)
    }

    /// Where a token is in the template.
    fn position(&self, token: usize) -> Position {
        let start = self.tokens.get(token).map_or(self.input.len(), |t| t.start);
        Position {
            units: self.at.units + units(&self.input[..start]),
            ..self.at
        }
    }

    fn error<T>(&self, message: &str) -> Parsed<T> {
        let at = match self.next() {
            Some(t) => format!("at column {}", t.start + 1),
            None => "at the end of the expression".to_string(),
        };
        Err(format!("Parser Error: {message} {at} in [{}]", self.input))
    }

    fn unexpected<T>(&self, expected: &str) -> Parsed<T> {
        match self.next() {
            Some(t) => self.error(&format!("Unexpected token {}{expected}", t.text)),
            None => self.error(&format!("Unexpected end of expression{expected}")),
        }
    }

    fn is_char(&self, c: &str) -> bool {
        self.next().is_some_and(|t| t.is_char(c))
    }

    fn is_op(&self, op: &str) -> bool {
        self.next().is_some_and(|t| t.is_op(op))
    }

    fn is_keyword(&self, k: &str) -> bool {
        self.next().is_some_and(|t| t.is_keyword(k))
    }

    fn is_kind(&self, kind: Kind) -> bool {
        self.next().is_some_and(|t| t.kind == kind)
    }

    fn take(&mut self, found: bool) -> bool {
        self.i += usize::from(found);
        found
    }

    fn eat(&mut self, c: &str) -> bool {
        self.take(self.is_char(c))
    }

    fn eat_op(&mut self, op: &str) -> bool {
        self.take(self.is_op(op))
    }

    fn take_keyword(&mut self, k: &str) -> bool {
        self.take(self.is_keyword(k))
    }

    /// The operator among `ops` that is next, taken.
    fn take_op(&mut self, ops: &[&str]) -> Option<String> {
        let t = self
            .next()
            .filter(|t| t.kind == Kind::Operator && ops.contains(&t.text.as_str()))?;
        let op = t.text.clone();
        self.i += 1;
        Some(op)
    }

    fn expect(&mut self, c: &str) -> Parsed<()> {
        if self.eat(c) {
            Ok(())
        } else {
            self.error(&format!("Missing expected {c}"))
        }
    }

    /// Takes the next token and returns its text.
    fn text(&mut self) -> String {
        let text = self.next().map(|t| t.text.clone()).unwrap_or_default();
        self.i += 1;
        text
    }

    fn identifier_or_keyword(&mut self) -> Parsed<String> {
        if self.is_kind(Kind::Identifier) || self.is_kind(Kind::Keyword) {
            return Ok(self.text());
        }
        self.unexpected(", expected identifier or keyword")
    }

    fn identifier_keyword_or_string(&mut self) -> Parsed<String> {
        if self.is_kind(Kind::Str) {
            Ok(self.text())
        } else {
            self.identifier_or_keyword()
        }
    }

    fn chain(&mut self) -> Parsed<Ast> {
        let mut exprs = Vec::new();
        while self.i < self.tokens.len() {
            exprs.push(self.pipe()?);
            if self.eat(";") {
                if !self.action {
                    return self.error("Binding expression cannot contain chained expression");
                }
                while self.eat(";") {}
            } else if self.i < self.tokens.len() {
                return self.unexpected("");
            }
        }
        Ok(match exprs.len() {
            0 => Ast::Empty,
            1 => exprs.remove(0),
            _ => Ast::Chain(exprs),
        })
    }

    fn pipe(&mut self) -> Parsed<Ast> {
        let mut result = self.conditional()?;
        while self.eat_op("|") {
            if self.action {
                return self.error("Cannot have a pipe in an action expression");
            }
            let name = self.identifier_or_keyword()?;
            let mut args = Vec::new();
            while self.eat(":") {
                args.push(self.conditional()?);
            }
            result = Ast::Pipe {
                value: Box::new(result),
                name,
                args,
            };
        }
        Ok(result)
    }

    fn conditional(&mut self) -> Parsed<Ast> {
        let condition = self.logical_or()?;
        if !self.eat_op("?") {
            return Ok(condition);
        }
        let yes = self.pipe()?;
        if !self.eat(":") {
            return self.error("Conditional expression requires all 3 expressions");
        }
        let no = self.pipe()?;
        Ok(Ast::Conditional(Box::new((condition, yes, no))))
    }

    fn binary(&mut self, ops: &[&str], operand: fn(&mut Self) -> Parsed<Ast>) -> Parsed<Ast> {
        let start = self.i;
        let mut result = operand(self)?;
        while let Some(op) = self.take_op(ops) {
            let right = operand(self)?;
            result = Ast::Binary {
                op,
                operands: Box::new((result, right)),
                at: self.position(start),
            };
        }
        Ok(result)
    }

    fn logical_or(&mut self) -> Parsed<Ast> {
        self.binary(&["||"], Self::logical_and)
    }

    fn logical_and(&mut self) -> Parsed<Ast> {
        self.binary(&["&&"], Self::nullish)
    }

    fn nullish(&mut self) -> Parsed<Ast> {
        self.binary(&["??"], Self::equality)
    }

    fn equality(&mut self) -> Parsed<Ast> {
        self.binary(&["==", "===", "!=", "!=="], Self::relational)
    }

    fn relational(&mut self) -> Parsed<Ast> {
        let start = self.i;
        let mut result = self.additive()?;
        loop {
            let op = if self.is_keyword("in") || self.is_keyword("instanceof") {
                self.text()
            } else if let Some(op) = self.take_op(&["<", ">", "<=", ">="]) {
                op
            } else {
                return Ok(result);
            };
            let right = self.additive()?;
            result = Ast::Binary {
                op,
                operands: Box::new((result, right)),
                at: self.position(start),
            };
        }
    }

    fn additive(&mut self) -> Parsed<Ast> {
        self.binary(&["+", "-"], Self::multiplicative)
    }

    fn multiplicative(&mut self) -> Parsed<Ast> {
        self.binary(&["*", "%", "/"], Self::exponentiation)
    }

    fn exponentiation(&mut self) -> Parsed<Ast> {
        let start = self.i;
        let mut result = self.prefix()?;
        while self.is_op("**") {
            let unary = match &result {
                Ast::Unary { op, .. } => op != "++" && op != "--",
                Ast::Not(_) | Ast::Typeof(_) | Ast::Void(_) => true,
                _ => false,
            };
            if unary {
                return self
                    .error("Unary operator used immediately before exponentiation expression");
            }
            self.i += 1;
            let right = self.exponentiation()?;
            result = Ast::Binary {
                op: "**".to_string(),
                operands: Box::new((result, right)),
                at: self.position(start),
            };
        }
        Ok(result)
    }

    fn prefix(&mut self) -> Parsed<Ast> {
        if let Some(op) = self.take_op(&["+", "-", "!", "++", "--"]) {
            let operand = self.prefix()?;
            return match op.as_str() {
                "!" => Ok(Ast::Not(Box::new(operand))),
                "++" | "--" => self.update(op, operand, true),
                _ => Ok(Ast::Unary {
                    op,
                    operand: Box::new(operand),
                    prefix: true,
                }),
            };
        }
        if self.take_keyword("typeof") {
            return Ok(Ast::Typeof(Box::new(self.prefix()?)));
        }
        if self.take_keyword("void") {
            return Ok(Ast::Void(Box::new(self.prefix()?)));
        }
        self.call_chain()
    }

    fn update(&self, op: String, operand: Ast, prefix: bool) -> Parsed<Ast> {
        if !self.action {
            return self.error("Bindings cannot contain assignments");
        }
        let mut target = &operand;
        while let Ast::Parenthesized(inner) | Ast::NonNull(inner) = target {
            target = inner;
        }
        if !matches!(target, Ast::PropertyRead(..) | Ast::KeyedRead(_)) {
            return self.error("The expression cannot be used in the assignment");
        }
        Ok(Ast::Unary {
            op,
            operand: Box::new(operand),
            prefix,
        })
    }

    fn call_chain(&mut self) -> Parsed<Ast> {
        let start = self.i;
        let mut result = self.primary()?;
        loop {
            if self.eat(".") {
                result = self.member(result, false, start)?;
            } else if self.eat_op("?.") {
                result = if self.eat("(") {
                    Ast::SafeCall(Box::new(result), self.arguments()?)
                } else if self.eat("[") {
                    self.keyed(result, true, start)?
                } else {
                    self.member(result, true, start)?
                };
            } else if self.eat("[") {
                result = self.keyed(result, false, start)?;
            } else if self.eat("(") {
                result = Ast::Call(Box::new(result), self.arguments()?);
            } else if self.eat_op("!") {
                result = Ast::NonNull(Box::new(result));
            } else if self.is_kind(Kind::TemplateEnd) || self.is_kind(Kind::TemplatePart) {
                let (elements, expressions) = self.template_literal()?;
                result = Ast::TaggedTemplate {
                    tag: Box::new(result),
                    elements,
                    expressions,
                };
            } else {
                break;
            }
        }
        match self.take_op(&["++", "--"]) {
            Some(op) => self.update(op, result, false),
            None => Ok(result),
        }
    }

    fn primary(&mut self) -> Parsed<Ast> {
        if self.is_arrow() {
            return self.arrow();
        }
        if self.eat("(") {
            let inner = self.pipe()?;
            self.expect(")")?;
            return Ok(Ast::Parenthesized(Box::new(inner)));
        }
        if self.eat("[") {
            return self.array();
        }
        if self.is_char("{") {
            return self.map();
        }
        let Some(t) = self.next() else {
            return self.unexpected("");
        };
        let literal = match t.kind {
            Kind::Keyword => match t.text.as_str() {
                "null" | "undefined" => Literal::Null,
                "true" => Literal::Bool(true),
                "false" => Literal::Bool(false),
                "this" => {
                    self.i += 1;
                    return Ok(Ast::ThisReceiver);
                }
                _ => return self.unexpected(""),
            },
            Kind::Identifier => return self.member(Ast::ImplicitReceiver, false, self.i),
            Kind::Number => Literal::Number(t.text.clone()),
            Kind::Str => Literal::Str(t.text.clone()),
            Kind::TemplatePart | Kind::TemplateEnd => {
                let (elements, expressions) = self.template_literal()?;
                return Ok(Ast::Template {
                    elements,
                    expressions,
                });
            }
            Kind::RegExpBody => return self.regexp(),
            Kind::Character | Kind::Operator | Kind::RegExpFlags => return self.unexpected(""),
        };
        self.i += 1;
        Ok(Ast::Literal(literal))
    }

    fn array(&mut self) -> Parsed<Ast> {
        let mut elements = Vec::new();
        loop {
            if self.is_op("...") {
                elements.push(self.spread()?);
            } else if !self.is_char("]") {
                elements.push(self.pipe()?);
            } else {
                break;
            }
            if !self.eat(",") {
                break;
            }
        }
        self.expect("]")?;
        Ok(Ast::Array(elements))
    }

    fn map(&mut self) -> Parsed<Ast> {
        self.expect("{")?;
        let mut entries = Vec::new();
        if self.eat("}") {
            return Ok(Ast::Map(entries));
        }
        loop {
            if self.eat_op("...") {
                entries.push((MapKey::Spread, self.pipe()?));
            } else {
                let quoted = self.is_kind(Kind::Str);
                let at = self.position(self.i);
                let key = self.identifier_keyword_or_string()?;
                let value = if self.eat(":") {
                    self.pipe()?
                } else if quoted {
                    return self.error("Missing expected :");
                } else {
                    let name = Name {
                        text: key.clone(),
                        at,
                    };
                    Ast::PropertyRead(Box::new(Ast::ImplicitReceiver), name)
                };
                entries.push((MapKey::Property(key), value));
            }
            if !self.eat(",") || self.is_char("}") {
                break;
            }
        }
        self.expect("}")?;
        Ok(Ast::Map(entries))
    }

    /// The operator when an assignment is next.
    fn assignment(&mut self, safe: bool) -> Parsed<Option<String>> {
        let Some(t) = self
            .next()
            .filter(|t| t.kind == Kind::Operator && is_assignment(&t.text))
        else {
            return Ok(None);
        };
        let op = t.text.clone();
        if safe {
            return self.error("The '?.' operator cannot be used in the assignment");
        }
        if !self.action {
            return self.error("Bindings cannot contain assignments");
        }
        self.i += 1;
        Ok(Some(op))
    }

    /// A member of `receiver`, which starts at the token `start`.
    fn member(&mut self, receiver: Ast, safe: bool, start: usize) -> Parsed<Ast> {
        let at = self.position(self.i);
        let name = self.identifier_or_keyword()?;
        let receiver = Box::new(receiver);
        let assignment = self.assignment(safe)?;
        if safe {
            return Ok(Ast::SafePropertyRead(receiver, Name { text: name, at }));
        }
        let read = Ast::PropertyRead(receiver, Name { text: name, at });
        match assignment {
            Some(op) => Ok(Ast::Binary {
                op,
                operands: Box::new((read, self.conditional()?)),
                at: self.position(start),
            }),
            None => Ok(read),
        }
    }

    fn keyed(&mut self, receiver: Ast, safe: bool, start: usize) -> Parsed<Ast> {
        let key = self.pipe()?;
        self.expect("]")?;
        // A keyed write is accepted by the official parser even in a binding.
        let op = match self.next() {
            Some(t) if t.kind == Kind::Operator && is_assignment(&t.text) => {
                if safe {
                    return self.error("The '?.' operator cannot be used in the assignment");
                }
                Some(self.text())
            }
            _ => None,
        };
        let pair = Box::new((receiver, key));
        if safe {
            return Ok(Ast::SafeKeyedRead(pair));
        }
        match op {
            Some(op) => Ok(Ast::Binary {
                op,
                operands: Box::new((Ast::KeyedRead(pair), self.conditional()?)),
                at: self.position(start),
            }),
            None => Ok(Ast::KeyedRead(pair)),
        }
    }

    /// The arguments after the opening parenthesis.
    fn arguments(&mut self) -> Parsed<Vec<Ast>> {
        let mut args = Vec::new();
        if self.eat(")") {
            return Ok(args);
        }
        let mut names: Vec<String> = Vec::new();
        loop {
            if self.named && self.is_char(")") {
                break;
            }
            if self.named
                && self.is_kind(Kind::Identifier)
                && self.tokens.get(self.i + 1).is_some_and(|t| t.is_char(":"))
            {
                let name = self.text();
                self.i += 1;
                if names.contains(&name) {
                    return self.error(&format!("Duplicate named argument '{name}'"));
                }
                args.push(Ast::Named(name.clone(), Box::new(self.pipe()?)));
                names.push(name);
            } else if names.is_empty() {
                args.push(if self.is_op("...") {
                    self.spread()?
                } else {
                    self.pipe()?
                });
            } else {
                return self.error("Positional arguments must come before named arguments");
            }
            if !self.eat(",") {
                break;
            }
        }
        self.expect(")")?;
        Ok(args)
    }

    fn spread(&mut self) -> Parsed<Ast> {
        self.i += 1;
        Ok(Ast::Spread(Box::new(self.pipe()?)))
    }

    fn template_literal(&mut self) -> Parsed<(Vec<String>, Vec<Ast>)> {
        let mut elements = Vec::new();
        let mut expressions = Vec::new();
        while let Some(kind) = self.next().map(|t| t.kind) {
            match kind {
                Kind::TemplateEnd => {
                    elements.push(self.text());
                    break;
                }
                Kind::TemplatePart => elements.push(self.text()),
                _ if self.eat_op("${") => {
                    let e = self.pipe()?;
                    if matches!(e, Ast::Empty) {
                        return self.error("Template literal interpolation cannot be empty");
                    }
                    expressions.push(e);
                    self.expect("}")?;
                }
                _ => return self.unexpected(""),
            }
        }
        Ok((elements, expressions))
    }

    fn regexp(&mut self) -> Parsed<Ast> {
        let body = self.text();
        let flags = if self.is_kind(Kind::RegExpFlags) {
            self.text()
        } else {
            String::new()
        };
        for (i, c) in flags.char_indices() {
            if !"dgimsuvy".contains(c) || flags[..i].contains(c) {
                return self.error(&format!("Invalid regular expression flag \"{c}\""));
            }
        }
        Ok(Ast::RegExp { body, flags })
    }

    fn is_arrow(&self) -> bool {
        let t = &self.tokens[self.i.min(self.tokens.len())..];
        if t.len() < 2 {
            return false;
        }
        if t[0].kind == Kind::Identifier && t[1].is_op("=>") {
            return true;
        }
        if !t[0].is_char("(") {
            return false;
        }
        let n = t[1..]
            .iter()
            .take_while(|t| t.kind == Kind::Identifier || t.is_char(","))
            .count()
            + 1;
        n + 1 < t.len() && t[n].is_char(")") && t[n + 1].is_op("=>")
    }

    fn arrow(&mut self) -> Parsed<Ast> {
        let mut parameters = Vec::new();
        if self.eat("(") {
            while !self.eat(")") {
                if !self.is_kind(Kind::Identifier) {
                    return self.unexpected("");
                }
                parameters.push(self.text());
                if !self.is_char(")") {
                    self.expect(",")?;
                }
            }
        } else {
            parameters.push(self.text());
        }
        self.i += 1;
        if self.is_char("{") {
            return self.error("Multi-line arrow functions are not supported");
        }
        let action = std::mem::replace(&mut self.action, true);
        let body = self.conditional()?;
        self.action = action;
        Ok(Ast::Arrow {
            parameters,
            body: Box::new(body),
        })
    }

    fn statement_terminator(&mut self) {
        if !self.eat(";") {
            self.eat(",");
        }
    }

    fn template_binding_key(&mut self) -> Parsed<String> {
        let mut key = String::new();
        loop {
            key.push_str(&self.identifier_keyword_or_string()?);
            if !self.eat_op("-") {
                return Ok(key);
            }
            key.push('-');
        }
    }

    fn as_binding(&mut self, value: &str) -> Parsed<Option<TemplateBinding>> {
        if !self.take_keyword("as") {
            return Ok(None);
        }
        let key = self.template_binding_key()?;
        self.statement_terminator();
        Ok(Some(TemplateBinding::Variable {
            key,
            value: Some(value.to_string()),
        }))
    }

    fn directive_keyword_bindings(
        &mut self,
        key: &str,
        at: Option<Position>,
        out: &mut Vec<TemplateBinding>,
    ) -> Parsed<()> {
        self.eat(":");
        let value = if self.next().is_none() || self.is_keyword("as") || self.is_keyword("let") {
            None
        } else {
            Some(self.pipe()?)
        };
        let binding = self.as_binding(key)?;
        if binding.is_none() {
            self.statement_terminator();
        }
        out.push(TemplateBinding::Expression {
            key: key.to_string(),
            value,
            at,
        });
        out.extend(binding);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_interpolations() {
        let Ok(Some(Ast::Interpolation {
            strings,
            expressions,
        })) = parse_interpolation("a {{ b | c: 1 }} d {{e}}", 0, |n| n, false)
        else {
            panic!("an interpolation is expected")
        };
        assert_eq!(strings, ["a ", " d ", ""]);
        assert!(
            matches!(&expressions[0], Ast::Pipe { name, args, .. } if name == "c" && args.len() == 1)
        );
        assert!(
            parse_interpolation("plain", 0, |n| n, false)
                .expect("valid")
                .is_none()
        );
        assert!(parse_interpolation("{{ }}", 0, |n| n, false).is_err());
    }

    #[test]
    fn parses_microsyntax() {
        let b = parse_template_bindings(
            "ngFor",
            "let item of items; index as i; trackBy: f",
            0,
            false,
        )
        .expect("valid");
        let names: Vec<String> = b
            .iter()
            .map(|b| match b {
                TemplateBinding::Variable { key, value } => {
                    format!("{key}={}", value.as_deref().unwrap_or(""))
                }
                TemplateBinding::Expression { key, .. } => key.clone(),
            })
            .collect();
        assert_eq!(
            names,
            ["ngFor", "item=", "ngForOf", "i=index", "ngForTrackBy"]
        );
    }

    #[test]
    fn rejects_invalid_expressions() {
        for s in ["a =", "a +", "a = 1", "a; b", "#a", "{{a}}"] {
            assert!(parse_binding(s, 0, false).is_err(), "{s}");
        }
        assert!(parse_action("a = 1; b()", 0, false).is_ok());
        assert!(parse_binding("f(1, a: 2, )", 0, false).is_err());
        assert!(parse_binding("f(1, a: 2, )", 0, true).is_ok());
        assert!(parse_binding("f(a: 2, 1)", 0, true).is_err());
        assert!(parse_binding("f(a: 2, a: 1)", 0, true).is_err());
    }
}
