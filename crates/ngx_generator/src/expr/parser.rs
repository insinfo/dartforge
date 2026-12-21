//! Parser of template expressions.
//!
//! The official parser recovers from errors to report all of them. Every error
//! makes the official compiler fail, so this parser stops at the first one.

use super::lexer::{Kind, Token, tokenize};
use super::{Ast, Expr, Literal, MapKey, Name, Position, Span, is_assignment};
use crate::names::trim;

type Parsed<T> = Result<T, String>;

/// The texts and expressions of a text with `{{ }}`.
pub type InterpolatedText = Expr;

/// One binding of the microsyntax of structural directives.
#[derive(Clone, Debug)]
pub enum TemplateBinding {
    /// `let key = value` or `expression as key`.
    Variable { key: String, value: Option<String> },
    /// `key: expression`. `at` is where the key is in the value of the
    /// attribute, or `None` for the key in its name.
    Expression {
        key: String,
        value: Option<Expr>,
        at: Option<Position>,
        /// The end of the binding (`ExpressionBinding.sourceSpan`).
        end: Position,
    },
}

struct Parser<'a> {
    input: &'a str,
    /// Where the input is in the template.
    at: Position,
    tokens: Vec<Token>,
    i: usize,
    /// Whether the input is ASCII: its bytes are its UTF-16 units.
    ascii: bool,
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
pub fn parse_action(input: &str, at: usize, named: bool) -> Parsed<Expr> {
    parse(input, at, true, named)
}

/// Parses a binding expression.
///
/// # Errors
///
/// Returns the message of the first syntax error.
pub fn parse_binding(input: &str, at: usize, named: bool) -> Parsed<Expr> {
    parse(input, at, false, named)
}

/// Parses a host binding, which cannot use pipes.
///
/// # Errors
///
/// Returns the message of the first syntax error.
pub fn parse_simple_binding(input: &str, named: bool) -> Parsed<Expr> {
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

fn parse(input: &str, at: usize, action: bool, named: bool) -> Parsed<Expr> {
    check_no_interpolation(input)?;
    let mut expr = parse_stripped(input, strip_comments(input), at.into(), action, named)?;
    expr.source = Some(Span {
        base: at,
        start: 0,
        end: units(input),
    });
    Ok(expr)
}

fn parse_stripped(
    input: &str,
    source: &str,
    at: Position,
    action: bool,
    named: bool,
) -> Parsed<Expr> {
    Parser {
        input,
        at,
        tokens: tokenize(source)?,
        i: 0,
        ascii: input.is_ascii(),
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
    let span = Span {
        base: at,
        start: 0,
        end: units(input),
    };
    let mut interpolation = Expr::new(
        Ast::Interpolation {
            strings,
            expressions,
        },
        span,
    );
    interpolation.source = Some(span);
    Ok(Some(interpolation))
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
        ascii: value.is_ascii(),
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

    /// The units of the input before the byte `offset`, after the start of the
    /// template node (the official parser's indexes, with `offset`).
    fn units_at(&self, offset: usize) -> usize {
        let before = if self.ascii {
            offset
        } else {
            units(&self.input[..offset])
        };
        self.at.units + before
    }

    /// Where the next token starts, or the end of the last one at the end
    /// (`inputIndex`).
    fn input_index(&self) -> usize {
        match self.tokens.get(self.i) {
            Some(t) => self.units_at(t.start),
            None => self.current_end(),
        }
    }

    /// Where the last token taken ends, or where the first one starts before any
    /// (`currentEndIndex`).
    fn current_end(&self) -> usize {
        if self.i > 0 {
            let end = self
                .tokens
                .get(self.i - 1)
                .map_or(self.input.len(), |t| t.end);
            return self.units_at(end);
        }
        match self.tokens.first() {
            Some(t) => self.units_at(t.start),
            None => self.units_at(self.input.len()),
        }
    }

    /// The span from `start` to the end of the last token taken, or to
    /// `artificial_end` when it is further (`sourceSpan`).
    fn span_to(&self, start: usize, artificial_end: Option<usize>) -> Span {
        let mut end = self.current_end();
        if let Some(a) = artificial_end
            && a > end
        {
            end = a;
        }
        let (start, end) = if start > end {
            (end, start)
        } else {
            (start, end)
        };
        Span {
            base: self.at.base,
            start,
            end,
        }
    }

    fn node(&self, ast: Ast, start: usize) -> Expr {
        Expr::new(ast, self.span_to(start, None))
    }

    fn chain(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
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
            0 => {
                let (first, last) = (self.at.units, self.units_at(self.input.len()));
                Expr::new(Ast::Empty, self.span_to(first, Some(last)))
            }
            1 => exprs.remove(0),
            _ => self.node(Ast::Chain(exprs), start),
        })
    }

    fn pipe(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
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
            let pipe = Ast::Pipe {
                value: Box::new(result),
                name,
                args,
            };
            result = self.node(pipe, start);
        }
        Ok(result)
    }

    fn conditional(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
        let condition = self.logical_or()?;
        if !self.eat_op("?") {
            return Ok(condition);
        }
        let yes = self.pipe()?;
        if !self.eat(":") {
            return self.error("Conditional expression requires all 3 expressions");
        }
        let no = self.pipe()?;
        Ok(self.node(Ast::Conditional(Box::new((condition, yes, no))), start))
    }

    fn binary_node(&self, op: String, left: Expr, right: Expr, start: usize) -> Expr {
        let span = self.span_to(start, None);
        let binary = Ast::Binary {
            op,
            operands: Box::new((left, right)),
            at: span.start(),
        };
        Expr::new(binary, span)
    }

    fn binary(&mut self, ops: &[&str], operand: fn(&mut Self) -> Parsed<Expr>) -> Parsed<Expr> {
        let start = self.input_index();
        let mut result = operand(self)?;
        while let Some(op) = self.take_op(ops) {
            let right = operand(self)?;
            result = self.binary_node(op, result, right, start);
        }
        Ok(result)
    }

    fn logical_or(&mut self) -> Parsed<Expr> {
        self.binary(&["||"], Self::logical_and)
    }

    fn logical_and(&mut self) -> Parsed<Expr> {
        self.binary(&["&&"], Self::nullish)
    }

    fn nullish(&mut self) -> Parsed<Expr> {
        self.binary(&["??"], Self::equality)
    }

    fn equality(&mut self) -> Parsed<Expr> {
        self.binary(&["==", "===", "!=", "!=="], Self::relational)
    }

    fn relational(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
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
            result = self.binary_node(op, result, right, start);
        }
    }

    fn additive(&mut self) -> Parsed<Expr> {
        self.binary(&["+", "-"], Self::multiplicative)
    }

    fn multiplicative(&mut self) -> Parsed<Expr> {
        self.binary(&["*", "%", "/"], Self::exponentiation)
    }

    fn exponentiation(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
        let mut result = self.prefix()?;
        while self.is_op("**") {
            let unary = match &result.ast {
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
            result = self.binary_node("**".to_string(), result, right, start);
        }
        Ok(result)
    }

    fn prefix(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
        if let Some(op) = self.take_op(&["+", "-", "!", "++", "--"]) {
            let operand = self.prefix()?;
            return match op.as_str() {
                "!" => Ok(self.node(Ast::Not(Box::new(operand)), start)),
                "++" | "--" => self.update(op, operand, true, start),
                _ => {
                    let unary = Ast::Unary {
                        op,
                        operand: Box::new(operand),
                        prefix: true,
                    };
                    Ok(self.node(unary, start))
                }
            };
        }
        if self.take_keyword("typeof") {
            let operand = self.prefix()?;
            return Ok(self.node(Ast::Typeof(Box::new(operand)), start));
        }
        if self.take_keyword("void") {
            let operand = self.prefix()?;
            return Ok(self.node(Ast::Void(Box::new(operand)), start));
        }
        self.call_chain()
    }

    fn update(&self, op: String, operand: Expr, prefix: bool, start: usize) -> Parsed<Expr> {
        if !self.action {
            return self.error("Bindings cannot contain assignments");
        }
        let mut target = &operand.ast;
        while let Ast::Parenthesized(inner) | Ast::NonNull(inner) = target {
            target = &inner.ast;
        }
        if !matches!(target, Ast::PropertyRead(..) | Ast::KeyedRead(_)) {
            return self.error("The expression cannot be used in the assignment");
        }
        let unary = Ast::Unary {
            op,
            operand: Box::new(operand),
            prefix,
        };
        Ok(self.node(unary, start))
    }

    fn call_chain(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
        let mut result = self.primary()?;
        loop {
            if self.eat(".") {
                result = self.member(result, false, start)?;
            } else if self.eat_op("?.") {
                result = if self.eat("(") {
                    let args = self.arguments()?;
                    self.node(Ast::SafeCall(Box::new(result), args), start)
                } else if self.eat("[") {
                    self.keyed(result, true, start)?
                } else {
                    self.member(result, true, start)?
                };
            } else if self.eat("[") {
                result = self.keyed(result, false, start)?;
            } else if self.eat("(") {
                let args = self.arguments()?;
                result = self.node(Ast::Call(Box::new(result), args), start);
            } else if self.eat_op("!") {
                result = self.node(Ast::NonNull(Box::new(result)), start);
            } else if self.is_kind(Kind::TemplateEnd) || self.is_kind(Kind::TemplatePart) {
                let (elements, expressions) = self.template_literal()?;
                let tagged = Ast::TaggedTemplate {
                    tag: Box::new(result),
                    elements,
                    expressions,
                };
                result = self.node(tagged, start);
            } else {
                break;
            }
        }
        match self.take_op(&["++", "--"]) {
            Some(op) => self.update(op, result, false, start),
            None => Ok(result),
        }
    }

    fn primary(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
        if self.is_arrow() {
            return self.arrow(start);
        }
        if self.eat("(") {
            let inner = self.pipe()?;
            self.expect(")")?;
            return Ok(self.node(Ast::Parenthesized(Box::new(inner)), start));
        }
        if self.eat("[") {
            return self.array(start);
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
                    return Ok(self.node(Ast::ThisReceiver, start));
                }
                _ => return self.unexpected(""),
            },
            Kind::Identifier => {
                let receiver = self.node(Ast::ImplicitReceiver, start);
                return self.member(receiver, false, start);
            }
            Kind::Number => Literal::Number(t.text.clone()),
            Kind::Str => Literal::Str(t.text.clone()),
            Kind::TemplatePart | Kind::TemplateEnd => {
                let (elements, expressions) = self.template_literal()?;
                let template = Ast::Template {
                    elements,
                    expressions,
                };
                return Ok(self.node(template, start));
            }
            Kind::RegExpBody => return self.regexp(),
            Kind::Character | Kind::Operator | Kind::RegExpFlags => return self.unexpected(""),
        };
        self.i += 1;
        Ok(self.node(Ast::Literal(literal), start))
    }

    fn array(&mut self, start: usize) -> Parsed<Expr> {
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
        Ok(self.node(Ast::Array(elements), start))
    }

    fn map(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
        self.expect("{")?;
        let mut entries = Vec::new();
        if self.eat("}") {
            return Ok(self.node(Ast::Map(entries), start));
        }
        loop {
            if self.eat_op("...") {
                entries.push((MapKey::Spread, self.pipe()?));
            } else {
                let quoted = self.is_kind(Kind::Str);
                let key_start = self.input_index();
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
                    let span = self.span_to(key_start, None);
                    let receiver = Expr::new(Ast::ImplicitReceiver, span);
                    Expr::new(Ast::PropertyRead(Box::new(receiver), name), span)
                };
                entries.push((MapKey::Property(key), value));
            }
            if !self.eat(",") || self.is_char("}") {
                break;
            }
        }
        self.expect("}")?;
        Ok(self.node(Ast::Map(entries), start))
    }

    /// The assignment operator that is next, if there is one, not taken.
    fn assignment(&self, safe: bool) -> Parsed<Option<String>> {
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
        Ok(Some(op))
    }

    /// A member of `receiver`, whose chain starts at `start`.
    fn member(&mut self, receiver: Expr, safe: bool, start: usize) -> Parsed<Expr> {
        let at = self.position(self.i);
        let name = self.identifier_or_keyword()?;
        let receiver = Box::new(receiver);
        let assignment = self.assignment(safe)?;
        let name = Name { text: name, at };
        if safe {
            return Ok(self.node(Ast::SafePropertyRead(receiver, name), start));
        }
        let read = self.node(Ast::PropertyRead(receiver, name), start);
        match assignment {
            Some(op) => {
                self.i += 1;
                let value = self.conditional()?;
                Ok(self.binary_node(op, read, value, start))
            }
            None => Ok(read),
        }
    }

    fn keyed(&mut self, receiver: Expr, safe: bool, start: usize) -> Parsed<Expr> {
        let key = self.pipe()?;
        self.expect("]")?;
        // A keyed write is accepted by the official parser even in a binding.
        let op = match self.next() {
            Some(t) if t.kind == Kind::Operator && is_assignment(&t.text) => {
                if safe {
                    return self.error("The '?.' operator cannot be used in the assignment");
                }
                Some(t.text.clone())
            }
            _ => None,
        };
        let pair = Box::new((receiver, key));
        if safe {
            return Ok(self.node(Ast::SafeKeyedRead(pair), start));
        }
        let read = self.node(Ast::KeyedRead(pair), start);
        match op {
            Some(op) => {
                self.i += 1;
                let value = self.conditional()?;
                Ok(self.binary_node(op, read, value, start))
            }
            None => Ok(read),
        }
    }

    /// The arguments after the opening parenthesis, and the closing one.
    fn arguments(&mut self) -> Parsed<Vec<Expr>> {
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
                // The official parser has no node for it: only the value maps.
                let value = self.pipe()?;
                args.push(Expr::bare(Ast::Named(name.clone(), Box::new(value))));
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

    fn spread(&mut self) -> Parsed<Expr> {
        let start = self.input_index();
        self.i += 1;
        let inner = self.pipe()?;
        Ok(self.node(Ast::Spread(Box::new(inner)), start))
    }

    fn template_literal(&mut self) -> Parsed<(Vec<String>, Vec<Expr>)> {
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
                    if matches!(e.ast, Ast::Empty) {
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

    fn regexp(&mut self) -> Parsed<Expr> {
        let body_start = self.next().map_or(0, |t| t.start);
        let body = self.text();
        let mut end = self.tokens.get(self.i - 1).map_or(0, |t| t.end);
        let flags = if self.is_kind(Kind::RegExpFlags) {
            end = self.next().map_or(end, |t| t.end);
            self.text()
        } else {
            String::new()
        };
        for (i, c) in flags.char_indices() {
            if !"dgimsuvy".contains(c) || flags[..i].contains(c) {
                return self.error(&format!("Invalid regular expression flag \"{c}\""));
            }
        }
        // The official parser takes these two without the offset of the input.
        let local = |offset: usize| units(&self.input[..offset]);
        let span = self.span_to(local(body_start), Some(local(end)));
        Ok(Expr::new(Ast::RegExp { body, flags }, span))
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

    fn arrow(&mut self, start: usize) -> Parsed<Expr> {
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
        let arrow = Ast::Arrow {
            parameters,
            body: Box::new(body),
        };
        Ok(self.node(arrow, start))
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
            // The text of the expression is the source of the binding.
            let mut value = self.pipe()?;
            value.source = Some(value.span);
            Some(value)
        };
        let mut end = self.input_index();
        let binding = self.as_binding(key)?;
        if binding.is_none() {
            self.statement_terminator();
            end = self.input_index();
        }
        let end = Position {
            base: self.at.base,
            units: end,
        };
        out.push(TemplateBinding::Expression {
            key: key.to_string(),
            value,
            at,
            end,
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
        let parsed = parse_interpolation("a {{ b | c: 1 }} d {{e}}", 0, |n| n, false);
        let Ok(Some(Expr {
            ast:
                Ast::Interpolation {
                    strings,
                    expressions,
                },
            ..
        })) = parsed
        else {
            panic!("an interpolation is expected")
        };
        assert_eq!(strings, ["a ", " d ", ""]);
        assert!(
            matches!(&expressions[0].ast, Ast::Pipe { name, args, .. } if name == "c" && args.len() == 1)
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
