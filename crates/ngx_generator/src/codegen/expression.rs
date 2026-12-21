//! Translates template expressions to Dart.

use super::writer::{dart_string, push_escaped};
use crate::expr::{Ast, Expr, Literal, MapKey, Name, Span, is_assignment};

/// What an expression can see and how it reaches it.
pub(super) trait Scope {
    /// `code` marked as generated from `span` of the template, for its template
    /// map (`withSourceSpan`); `code` itself where nothing is recorded.
    fn with_source_span(&mut self, code: String, _span: Span) -> String {
        code
    }
    /// The code that reads a template variable.
    fn resolve_local(&mut self, name: &str) -> Option<String>;
    /// The component or directive instance.
    fn context(&self) -> &'static str;
    /// The declared type of a member of the instance.
    fn member_type(&self, name: &str) -> Option<String>;
    /// A call of a pipe.
    fn pipe(&mut self, name: &str, args: Vec<String>) -> String;
    /// The field that holds a method of the instance.
    fn method_tear_off(&mut self, name: &str) -> Option<String>;
    /// Whether the expression is of an AngularDart template, where
    /// `$pipe.name(value)` calls a pipe.
    fn is_compat(&self) -> bool {
        false
    }
    /// The code of a name that the component exports to its template.
    fn resolve_export(&self, _name: &str) -> Option<String> {
        None
    }
    /// The code of a static member of the component.
    fn static_member(&self, _name: &str) -> Option<String> {
        None
    }
    /// The code of `$event` when one of its members is read: an expression with
    /// the type of `class`, a class of `package:web`.
    fn web_event(&mut self, class: &str) -> String {
        format!("($event.native as ngxw.{class})")
    }
    /// Reports the use of a private member: the generated code is in another
    /// library than the class.
    fn private_member(&mut self, name: &Name);
    /// Reports `read`, the read or write of the member `name`, when its receiver
    /// has no such member. `is_root` tells that the receiver is the instance.
    fn check_member(&mut self, read: &Ast, name: &Name, is_root: bool);
    /// A literal that is built again only when `args` change.
    fn pure_function(&mut self, args: &[String], build: &dyn Fn(&[String]) -> String) -> String;
    /// The code of a constant literal in a binding. Those of AngularDart are
    /// constants.
    fn constant_literal(&mut self, code: &str) -> String {
        if self.is_compat() {
            return format!("const {code}");
        }
        self.pure_function(&[], &|_| code.to_string())
    }
    /// Reports a template variable that a binding cannot read.
    fn check_local_read(&mut self, _name: &str) {}
    /// Reports a write to a template variable.
    fn illegal_local_write(&mut self, name: &str) {
        self.error(read_only(name));
    }
    /// Reports an error.
    fn error(&mut self, message: String);
    /// Whether a surrounding block or directive narrows types.
    fn narrows(&self) -> bool;
    /// The narrowing key of a template variable.
    fn local_key(&mut self, name: &str) -> Option<String>;
    /// The narrowed form of `code`.
    fn narrow(&self, key: &str, code: &str) -> Option<String>;
}

/// The error of a write to a name that is read-only.
pub(super) fn read_only(name: &str) -> String {
    format!(
        "Cannot assign a value to template variable \"{name}\". Template variables are read-only."
    )
}

/// The call of a literal built by [`Scope::pure_function`] from its slot.
pub(super) fn pure_call(
    slot: &str,
    args: &[String],
    build: &dyn Fn(&[String]) -> String,
) -> String {
    let n = args.len();
    if n == 0 {
        return format!("ngx.pureFunction0({slot}, () => {})", build(&[]));
    }
    if n <= 4 {
        let params: Vec<String> = (0..n).map(|i| format!("a{i}")).collect();
        return format!(
            "ngx.pureFunction{n}({slot}, {}, ({}) => {})",
            args.join(", "),
            params.join(", "),
            build(&params)
        );
    }
    let params: Vec<String> = (0..n).map(|i| format!("a[{i}]")).collect();
    format!(
        "ngx.pureFunctionV({slot}, [{}], (a) => {})",
        args.join(", "),
        build(&params)
    )
}

struct Code {
    code: String,
    is_bool: bool,
}

impl From<String> for Code {
    fn from(code: String) -> Self {
        Code {
            code,
            is_bool: false,
        }
    }
}

fn boolean(code: String) -> Code {
    Code {
        code,
        is_bool: true,
    }
}

fn null() -> Code {
    Code::from("null".to_string())
}

/// What `$event` stands for in the DOM listeners of AngularDart classes.
pub(super) const COMPAT_DOM_EVENT: &str = "ngx.typedValue($event.native)";

/// The same when a member of it is read, without `package:web`.
const DYNAMIC_DOM_EVENT: &str = "($event.native as dynamic)";

/// The names that generated expressions read without a prefix: the parameter of
/// an arrow function cannot have them.
const GENERATED_NAMES: [&str; 14] = [
    "ctx",
    "instance",
    "declaration",
    "injector",
    "context",
    "ngx",
    "ngxc",
    "ngxw",
    "index",
    "count",
    "first",
    "last",
    "even",
    "odd",
];

/// The reserved words of Dart that are identifiers in templates.
const RESERVED_WORDS: &str = " assert break case catch class const continue default do else enum \
extends false final finally for if in is new null rethrow return super switch this throw true try \
var void while with ";

/// The Dart name of a parameter of an arrow function.
fn parameter(name: &str) -> String {
    if GENERATED_NAMES.contains(&name)
        || RESERVED_WORDS.contains(&format!(" {name} "))
        || name.starts_with('_')
    {
        format!("p${name}")
    } else {
        name.to_string()
    }
}

/// Translates the expressions of one binding.
pub(super) struct Translator<'s, S> {
    pub scope: &'s mut S,
    event_var: Option<&'static str>,
    /// The class of `package:web` of `$event`, if its members are read as those
    /// of one.
    event_class: Option<&'static str>,
    /// The map literal whose type the context gives.
    typed_by_context: *const Ast,
    /// The paths that the operators around the expression know not to be null,
    /// as `user.name` in `user && user.name`.
    non_null: Vec<String>,
    temporaries: usize,
    arrows: Vec<Vec<String>>,
    in_action: bool,
    in_const: bool,
    skip_narrow: *const Ast,
    callee: *const Ast,
}

fn is_null_literal(a: &Ast) -> bool {
    matches!(a, Ast::Literal(Literal::Null))
}

fn is_value_literal(a: &Ast) -> bool {
    matches!(a, Ast::Literal(l) if *l != Literal::Null)
}

fn is_constant(a: &Ast) -> bool {
    match a.unwrapped() {
        Ast::Literal(_) => true,
        Ast::Array(l) => l.iter().all(|e| is_constant(e)),
        Ast::Map(l) => l
            .iter()
            .all(|(k, v)| matches!(k, MapKey::Property(_)) && is_constant(v)),
        _ => false,
    }
}

fn add(out: &mut Vec<String>, key: String) {
    if !out.contains(&key) {
        out.push(key);
    }
}

fn union(mut a: Vec<String>, b: Vec<String>) -> Vec<String> {
    b.into_iter().for_each(|k| add(&mut a, k));
    a
}

fn intersection(a: Vec<String>, b: &[String]) -> Vec<String> {
    a.into_iter().filter(|k| b.contains(k)).collect()
}

impl<'s, S: Scope> Translator<'s, S> {
    /// Creates a translator. `event_var` is what `$event` stands for.
    pub fn new(scope: &'s mut S, event_var: Option<&'static str>) -> Self {
        Translator {
            scope,
            event_var,
            event_class: None,
            typed_by_context: std::ptr::null(),
            non_null: Vec::new(),
            temporaries: 0,
            arrows: Vec::new(),
            in_action: false,
            in_const: false,
            skip_narrow: std::ptr::null(),
            callee: std::ptr::null(),
        }
    }

    /// The value of an expression. The whole expression of a binding maps to the
    /// text that it was parsed from.
    pub fn value(&mut self, a: &Expr) -> String {
        self.v_source(a).code
    }

    /// Reads the members of `$event` as those of `class`, of `package:web`.
    pub fn with_event_class(mut self, class: Option<&'static str>) -> Self {
        self.event_class = class;
        self
    }

    /// The value of a map literal written to an input that declares its type.
    pub fn map_value(&mut self, a: &Expr) -> String {
        self.typed_by_context = a.unwrapped();
        self.value(a)
    }

    /// The expression as a Dart `bool`.
    pub fn condition(&mut self, a: &Expr) -> String {
        let a = a.unparenthesized();
        match &a.ast {
            Ast::Binary { op, operands, .. } if op == "&&" || op == "||" => {
                let paths = self.right_operand(op, &operands.0);
                let right = self.non_null_in(paths, |t| t.condition(&operands.1));
                let left = self.condition(&operands.0);
                format!("({left} {op} {right})")
            }
            Ast::Not(e) => format!("!{}", self.condition(e)),
            _ => {
                let c = self.v(a);
                if c.is_bool {
                    c.code
                } else {
                    format!("ngx.truthy({})", c.code)
                }
            }
        }
    }

    /// The statements of an event handler.
    pub fn statements(&mut self, a: &Expr) -> Vec<String> {
        let previous = std::mem::replace(&mut self.in_action, true);
        let out = match &a.ast {
            Ast::Chain(l) => l.iter().map(|x| format!("{};", self.v(x).code)).collect(),
            Ast::Empty => Vec::new(),
            _ => vec![format!("{};", self.v(a).code)],
        };
        self.in_action = previous;
        out
    }

    /// The value of the whole handler of a two-way binding, which maps to the
    /// text that it was parsed from.
    pub fn action_source(&mut self, a: &Expr) -> String {
        let previous = std::mem::replace(&mut self.in_action, true);
        let out = self.v_source(a).code;
        self.in_action = previous;
        out
    }

    /// The value of an expression of an event handler.
    pub fn action(&mut self, a: &Expr) -> String {
        let previous = std::mem::replace(&mut self.in_action, true);
        let out = self.v(a).code;
        self.in_action = previous;
        out
    }

    /// The paths that are not null where the right operand of `&&` or `||` is
    /// evaluated.
    fn right_operand(&mut self, op: &str, left: &Ast) -> Vec<String> {
        if op == "&&" {
            self.when_truthy(left)
        } else {
            self.when_falsy(left)
        }
    }

    /// Runs `f` for an operand that is evaluated only where `paths` are not null.
    fn non_null_in<T>(&mut self, paths: Vec<String>, f: impl FnOnce(&mut Self) -> T) -> T {
        if paths.is_empty() {
            return f(self);
        }
        let mut all = self.non_null.clone();
        all.extend(paths);
        let previous = std::mem::replace(&mut self.non_null, all);
        let out = f(self);
        self.non_null = previous;
        out
    }

    fn check_public(&mut self, name: &Name) {
        if name.starts_with('_') {
            self.scope.private_member(name);
        }
    }

    fn check_member(&mut self, read: &Ast, name: &Name, is_root: bool) {
        // The parameters of an arrow function are not names of the scope.
        if is_root || self.arrows.is_empty() {
            self.scope.check_member(read, name, is_root);
        }
    }

    /// The receiver of a member.
    fn receiver(&mut self, a: &Expr, null_checked: bool) -> String {
        if a.unwrapped().implicit_name() == Some("$event")
            && !self.is_arrow_parameter("$event")
            && let Some(event) = self.event_var
        {
            return match self.event_class {
                Some(class) => self.scope.web_event(class),
                None if event == COMPAT_DOM_EVENT => DYNAMIC_DOM_EVENT.to_string(),
                None => event.to_string(),
            };
        }
        if null_checked {
            self.null_checked(a).code
        } else {
            self.v(a).code
        }
    }

    fn is_arrow_parameter(&self, name: &str) -> bool {
        self.arrows.iter().any(|s| s.iter().any(|n| n == name))
    }

    /// Whether the name is of the expression itself.
    fn is_own(&self, name: &str) -> bool {
        self.is_arrow_parameter(name) || name == "$event" && self.event_var.is_some()
    }

    fn local(&mut self, name: &str) -> Option<String> {
        if self.is_arrow_parameter(name) {
            return Some(parameter(name));
        }
        if name == "$event"
            && let Some(e) = self.event_var
        {
            return Some(e.to_string());
        }
        self.scope.resolve_local(name)
    }

    fn temporary(&mut self) -> String {
        self.temporaries += 1;
        format!("$$t{}", self.temporaries - 1)
    }

    /// The code of an expression whose null is checked next.
    fn null_checked(&mut self, a: &Expr) -> Code {
        let previous = std::mem::replace(&mut self.skip_narrow, a.unwrapped());
        let out = self.v(a);
        self.skip_narrow = previous;
        out
    }

    fn narrowed(&mut self, a: &Ast, code: Code) -> Code {
        let narrows = self.scope.narrows();
        if !narrows && self.non_null.is_empty() || std::ptr::eq(a, self.skip_narrow) {
            return code;
        }
        let Some(key) = self.path_key(a) else {
            return code;
        };
        let guarded = if narrows {
            self.scope.narrow(&key, &code.code)
        } else {
            None
        };
        let narrowed = guarded.or_else(|| {
            (!code.is_bool && self.non_null.contains(&key)).then(|| format!("{}!", code.code))
        });
        match narrowed {
            Some(n) => Code {
                code: n,
                is_bool: code.is_bool,
            },
            None => code,
        }
    }

    /// The key of a path such as `a.b`, under which its narrowing is stored.
    pub fn path_key(&mut self, a: &Ast) -> Option<String> {
        match a.unwrapped() {
            Ast::NonNull(e) => self.path_key(e),
            Ast::PropertyRead(r, name) => match r.ast {
                Ast::ThisReceiver => Some(format!("ctx.{name}")),
                Ast::ImplicitReceiver => {
                    if self.is_arrow_parameter(name) || name == "$event" && self.event_var.is_some()
                    {
                        return None;
                    }
                    if let Some(k) = self.scope.local_key(name) {
                        return Some(k);
                    }
                    if self.scope.resolve_local(name).is_some() {
                        return None;
                    }
                    Some(format!("ctx.{name}"))
                }
                _ => self.path_key(r).map(|k| format!("{k}.{name}")),
            },
            Ast::SafePropertyRead(r, name) => self.path_key(r).map(|k| format!("{k}.{name}")),
            _ => None,
        }
    }

    fn path_and_receivers(&mut self, a: &Ast, out: &mut Vec<String>) {
        let mut a = a.unwrapped();
        let mut known = true;
        while let Some(key) = self.path_key(a) {
            if known {
                add(out, key);
            }
            (a, known) = match a {
                Ast::NonNull(e) => (e.unwrapped(), known),
                Ast::PropertyRead(r, _) if !matches!(r.ast, Ast::ImplicitReceiver) => {
                    (r.unwrapped(), false)
                }
                Ast::SafePropertyRead(r, _) => (r.unwrapped(), true),
                _ => return,
            };
        }
    }

    fn compared(&mut self, left: &Ast, right: &Ast, is_operand: fn(&Ast) -> bool) -> Vec<String> {
        let mut out = Vec::new();
        if is_operand(right) {
            self.path_and_receivers(left, &mut out);
        }
        if is_operand(left) {
            self.path_and_receivers(right, &mut out);
        }
        out
    }

    /// The paths that are not null where `left` and `right` are equal: one of them
    /// is a literal that is not null.
    pub fn when_equal(&mut self, left: &Ast, right: &Ast) -> Vec<String> {
        self.compared(left, right, is_value_literal)
    }

    /// The paths that are not null where `left` and `right` are different: one of
    /// them is the null literal.
    pub fn when_different(&mut self, left: &Ast, right: &Ast) -> Vec<String> {
        self.compared(left, right, is_null_literal)
    }

    /// The paths that are not null when the expression is true.
    pub fn when_truthy(&mut self, a: &Ast) -> Vec<String> {
        match a.unwrapped() {
            Ast::Not(e) => self.when_falsy(e),
            Ast::Binary {
                op, operands: p, ..
            } => match op.as_str() {
                "&&" => {
                    let left = self.when_truthy(&p.0);
                    union(left, self.when_truthy(&p.1))
                }
                "||" => {
                    let left = self.when_truthy(&p.0);
                    intersection(left, &self.when_truthy(&p.1))
                }
                "!=" | "!==" => self.when_different(&p.0, &p.1),
                "==" | "===" => self.when_equal(&p.0, &p.1),
                _ => Vec::new(),
            },
            a => {
                let mut out = Vec::new();
                self.path_and_receivers(a, &mut out);
                out
            }
        }
    }

    /// The paths that are not null when the expression is false.
    pub fn when_falsy(&mut self, a: &Ast) -> Vec<String> {
        match a.unwrapped() {
            Ast::Not(e) => self.when_truthy(e),
            Ast::Binary {
                op, operands: p, ..
            } => match op.as_str() {
                "||" => {
                    let left = self.when_falsy(&p.0);
                    union(left, self.when_falsy(&p.1))
                }
                "&&" => {
                    let left = self.when_falsy(&p.0);
                    intersection(left, &self.when_falsy(&p.1))
                }
                "==" | "===" => self.when_different(&p.0, &p.1),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    /// The text of an interpolation.
    pub fn interpolation(&mut self, strings: &[String], expressions: &[Expr]) -> String {
        if let [single] = expressions
            && strings.iter().all(String::is_empty)
        {
            return format!("ngx.str({})", self.v(single).code);
        }
        let mut out = "'".to_string();
        for (i, s) in strings.iter().enumerate() {
            push_escaped(s, &mut out);
            if let Some(e) = expressions.get(i) {
                out.push_str("${ngx.str(");
                out.push_str(&self.v(e).code);
                out.push_str(")}");
            }
        }
        out.push('\'');
        out
    }

    fn list(&mut self, l: &[Expr]) -> Vec<String> {
        l.iter().map(|a| self.v(a).code).collect()
    }

    fn constant_part(&mut self, a: &Expr) -> String {
        let previous = std::mem::replace(&mut self.in_const, true);
        let code = self.v(a).code;
        self.in_const = previous;
        code
    }

    fn literal(&mut self, a: &Ast, parts: &[&Expr], build: &dyn Fn(&[String]) -> String) -> Code {
        if is_constant(a) {
            let codes: Vec<String> = parts.iter().map(|p| self.constant_part(p)).collect();
            let code = build(&codes);
            return Code::from(
                if self.in_const || self.in_action || !self.arrows.is_empty() {
                    code
                } else {
                    self.scope.constant_literal(&code)
                },
            );
        }
        // The constant parts are created with the literal.
        let codes: Vec<String> = parts
            .iter()
            .map(|p| {
                if is_constant(p) {
                    self.constant_part(p)
                } else {
                    self.v(p).code
                }
            })
            .collect();
        if self.in_action || !self.arrows.is_empty() {
            return Code::from(build(&codes));
        }
        let dynamic: Vec<usize> = (0..parts.len())
            .filter(|i| !is_constant(parts[*i]))
            .collect();
        let args: Vec<String> = dynamic.iter().map(|i| codes[*i].clone()).collect();
        Code::from(self.scope.pure_function(&args, &|params| {
            let mut substituted = codes.clone();
            for (i, p) in dynamic.iter().zip(params) {
                substituted[*i].clone_from(p);
            }
            build(&substituted)
        }))
    }

    /// The code of `a`, marked with its span (`_v`).
    fn v(&mut self, a: &Expr) -> Code {
        let c = self.visit(a);
        self.spanned(c, a.span)
    }

    /// The code of `a`, marked with the text it was parsed from when it is the
    /// whole expression of a binding (`_v` of an `ASTWithSource`).
    fn v_source(&mut self, a: &Expr) -> Code {
        match a.source {
            Some(source) => {
                let c = self.visit(a);
                self.spanned(c, source)
            }
            None => self.v(a),
        }
    }

    fn spanned(&mut self, c: Code, span: Span) -> Code {
        if span.is_empty() {
            return c;
        }
        Code {
            code: self.scope.with_source_span(c.code, span),
            is_bool: c.is_bool,
        }
    }

    /// The name of a member, marked with its span (`_name`): Dart reports unknown
    /// members and reads of a null at the name.
    fn name(&mut self, name: &Name) -> String {
        let span = name.span();
        if span.is_empty() {
            return name.to_string();
        }
        self.scope.with_source_span(name.to_string(), span)
    }

    fn visit(&mut self, a: &Expr) -> Code {
        match &a.ast {
            Ast::Empty => null(),
            Ast::ImplicitReceiver | Ast::ThisReceiver => {
                Code::from(self.scope.context().to_string())
            }
            Ast::Chain(_) => {
                self.scope.error(
                    "Chained expressions (;) are only allowed in event bindings".to_string(),
                );
                null()
            }
            Ast::Conditional(c) => {
                let condition = self.condition(&c.0);
                let paths = self.when_truthy(&c.0);
                let yes = self.non_null_in(paths, |t| t.v(&c.1)).code;
                let paths = self.when_falsy(&c.0);
                let no = self.non_null_in(paths, |t| t.v(&c.2)).code;
                Code::from(format!("({condition} ? {yes} : {no})"))
            }
            Ast::Interpolation {
                strings,
                expressions,
            } => Code::from(self.interpolation(strings, expressions)),
            Ast::PropertyRead(r, name) => self.property_read(a, r, name),
            Ast::SafePropertyRead(r, name) => {
                self.check_public(name);
                self.check_member(a, name, false);
                let receiver = self.receiver(r, true);
                let code = format!("{receiver}?.{}", self.name(name));
                self.narrowed(a, Code::from(code))
            }
            Ast::KeyedRead(p) => {
                let receiver = self.v(&p.0).code;
                Code::from(format!("{receiver}[{}]", self.v(&p.1).code))
            }
            Ast::SafeKeyedRead(p) => {
                let receiver = self.null_checked(&p.0).code;
                Code::from(format!("{receiver}?[{}]", self.v(&p.1).code))
            }
            Ast::Pipe { value, name, args } => {
                let mut codes = vec![self.v(value).code];
                codes.append(&mut self.list(args));
                Code::from(self.scope.pipe(name, codes))
            }
            Ast::Literal(l) => match l {
                Literal::Null => null(),
                Literal::Bool(b) => boolean(b.to_string()),
                Literal::Number(n) => Code::from(n.clone()),
                Literal::Str(s) => Code::from(dart_string(s)),
            },
            Ast::Array(l) => {
                let mut spreads = Vec::with_capacity(l.len());
                let mut parts = Vec::with_capacity(l.len());
                for x in l {
                    let (spread, part) = match &x.ast {
                        Ast::Spread(e) => ("...", &**e),
                        _ => ("", x),
                    };
                    spreads.push(spread);
                    parts.push(part);
                }
                self.literal(a, &parts, &|codes| {
                    let elements: Vec<String> = spreads
                        .iter()
                        .zip(codes)
                        .map(|(spread, code)| format!("{spread}{code}"))
                        .collect();
                    format!("[{}]", elements.join(", "))
                })
            }
            Ast::Spread(e) => Code::from(format!("...{}", self.v(e).code)),
            Ast::Named(name, e) => Code::from(format!("{name}: {}", self.v(e).code)),
            Ast::Map(entries) => self.map(a, entries),
            Ast::Binary { op, operands, .. } => self.binary(op, operands),
            Ast::Unary {
                op,
                operand,
                prefix,
            } => {
                let x = self.v(operand).code;
                Code::from(match op.as_str() {
                    "+" => format!("ngx.toNumber({x})"),
                    "++" | "--" => {
                        let Some(target) = self.write_target(operand) else {
                            return null();
                        };
                        if *prefix {
                            format!("{op}{target}")
                        } else {
                            format!("{target}{op}")
                        }
                    }
                    _ => format!("({op}{x})"),
                })
            }
            Ast::Not(e) => boolean(format!("!{}", self.condition(e))),
            Ast::Typeof(e) => Code::from(format!("ngx.jsTypeof({})", self.v(e).code)),
            Ast::Void(e) => Code::from(format!("ngx.voidOf({})", self.v(e).code)),
            Ast::NonNull(e) => Code::from(format!("{}!", self.null_checked(e).code)),
            Ast::Call(r, args) => self.call(r, args),
            Ast::SafeCall(r, args) => {
                let args = self.list(args).join(", ");
                Code::from(format!("{}?.call({args})", self.null_checked(r).code))
            }
            Ast::Template {
                elements,
                expressions,
            } => {
                let mut out = "'".to_string();
                for (i, s) in elements.iter().enumerate() {
                    push_escaped(s, &mut out);
                    if let Some(e) = expressions.get(i) {
                        out.push_str("${");
                        out.push_str(&self.v(e).code);
                        out.push('}');
                    }
                }
                out.push('\'');
                Code::from(out)
            }
            Ast::TaggedTemplate {
                tag,
                elements,
                expressions,
            } => {
                let strings: Vec<String> = elements.iter().map(|s| dart_string(s)).collect();
                let values = self.list(expressions).join(", ");
                let tag = self.v(tag).code;
                Code::from(format!(
                    "{tag}(<String>[{}], <Object?>[{values}])",
                    strings.join(", ")
                ))
            }
            Ast::Parenthesized(e) => {
                let c = self.v(e);
                Code {
                    code: format!("({})", c.code),
                    is_bool: c.is_bool,
                }
            }
            Ast::Arrow { parameters, body } => {
                // A binding keeps its function, which reads the members and the
                // variables when it is called.
                let is_kept = !self.in_action && self.arrows.is_empty();
                self.arrows.push(parameters.clone());
                // It runs later, when the paths may be null.
                let non_null = std::mem::take(&mut self.non_null);
                let body = self.v(body).code;
                self.non_null = non_null;
                self.arrows.pop();
                let names: Vec<String> = parameters.iter().map(|p| parameter(p)).collect();
                let function = format!("({}) => {body}", names.join(", "));
                Code::from(if is_kept {
                    self.scope.pure_function(&[], &|_| function.clone())
                } else {
                    function
                })
            }
            Ast::RegExp { body, flags } => {
                let mut out = format!("RegExp({}", dart_string(body));
                for (names, argument) in [
                    ("i", "caseSensitive: false"),
                    ("m", "multiLine: true"),
                    ("s", "dotAll: true"),
                    ("uv", "unicode: true"),
                ] {
                    if names.chars().any(|c| flags.contains(c)) {
                        out.push_str(", ");
                        out.push_str(argument);
                    }
                }
                out.push(')');
                Code::from(out)
            }
        }
    }

    fn property_read(&mut self, a: &Ast, receiver: &Expr, name: &Name) -> Code {
        if matches!(receiver.ast, Ast::ImplicitReceiver) {
            if let Some(code) = self.scope.resolve_export(name) {
                return Code::from(code);
            }
            if self.event_var.is_none() && !self.is_own(name) {
                self.scope.check_local_read(name);
            }
            if let Some(local) = self.local(name) {
                return self.narrowed(a, Code::from(local));
            }
            self.check_public(name);
            if let Some(code) = self.scope.static_member(name) {
                return Code::from(code);
            }
            self.check_member(a, name, true);
            if !std::ptr::eq(a, self.callee)
                && let Some(f) = self.scope.method_tear_off(name)
            {
                return Code::from(f);
            }
            let is_bool = self.scope.member_type(name).as_deref() == Some("bool");
            let code = format!("{}.{}", self.scope.context(), self.name(name));
            return self.narrowed(a, Code { code, is_bool });
        }
        self.check_public(name);
        self.check_member(a, name, false);
        let receiver = self.receiver(receiver, false);
        let is_bool = matches!(
            &**name,
            "isEmpty" | "isNotEmpty" | "isEven" | "isOdd" | "isNaN"
        );
        let code = format!("{receiver}.{}", self.name(name));
        self.narrowed(a, Code { code, is_bool })
    }

    fn map(&mut self, a: &Ast, entries: &[(MapKey, Expr)]) -> Code {
        // The type of a literal whose entries do not give it.
        let map_type = if std::ptr::eq(a, self.typed_by_context) {
            ""
        } else {
            "<String, Object?>"
        };
        let values: Vec<&Expr> = entries.iter().map(|(_, v)| v).collect();
        if entries
            .iter()
            .all(|(k, _)| matches!(k, MapKey::Property(_)))
        {
            let keys: Vec<String> = entries
                .iter()
                .map(|(k, _)| {
                    if let MapKey::Property(k) = k {
                        dart_string(k)
                    } else {
                        String::new()
                    }
                })
                .collect();
            return self.literal(a, &values, &|codes| {
                let open = if codes.is_empty() { map_type } else { "" };
                let pairs: Vec<String> = keys
                    .iter()
                    .zip(codes)
                    .map(|(k, c)| format!("{k}: {c}"))
                    .collect();
                format!("{open}{{{}}}", pairs.join(", "))
            });
        }
        self.literal(a, &values, &|codes| {
            let parts: Vec<String> = entries
                .iter()
                .zip(codes)
                .map(|((k, _), code)| match k {
                    MapKey::Property(k) => format!("{}: {code}", dart_string(k)),
                    MapKey::Spread => format!("...{code}"),
                })
                .collect();
            format!("{map_type}{{{}}}", parts.join(", "))
        })
    }

    fn binary(&mut self, op: &str, p: &(Expr, Expr)) -> Code {
        if is_assignment(op) {
            return self.assignment(op, p);
        }
        match op {
            "==" | "===" | "!=" | "!==" => {
                let left = self.null_checked(&p.0).code;
                let right = self.null_checked(&p.1).code;
                boolean(format!("({left} {} {right})", &op[..2]))
            }
            "&&" | "||" => {
                let left = self.v(&p.0);
                let paths = self.right_operand(op, &p.0);
                let right = self.non_null_in(paths, |t| t.v(&p.1));
                if left.is_bool && right.is_bool {
                    return boolean(format!("({} {op} {})", left.code, right.code));
                }
                let t = self.temporary();
                let not = if op == "||" { "" } else { "!" };
                Code::from(format!(
                    "(switch ({}) {{ final {t} when {not}ngx.truthy({t}) => {t}, _ => {} }})",
                    left.code, right.code
                ))
            }
            "??" => {
                let left = self.null_checked(&p.0).code;
                Code::from(format!("({left} ?? {})", self.v(&p.1).code))
            }
            "instanceof" => {
                let message =
                    "'instanceof' is not supported in ngx templates; use a component method";
                self.scope.error(message.to_string());
                boolean("false".to_string())
            }
            _ => {
                let left = self.v(&p.0).code;
                let right = self.v(&p.1).code;
                match op {
                    "**" => Code::from(format!("ngx.pow({left}, {right})")),
                    "in" => boolean(format!("ngx.jsIn({left}, {right})")),
                    _ => Code {
                        code: format!("({left} {op} {right})"),
                        is_bool: matches!(op, "<" | ">" | "<=" | ">="),
                    },
                }
            }
        }
    }

    fn assignment(&mut self, op: &str, p: &(Expr, Expr)) -> Code {
        let Some(target) = self.write_target(&p.0) else {
            return null();
        };
        let value = self.v(&p.1).code;
        Code::from(match op {
            "**=" => format!("{target} = ngx.pow({target}, {value})"),
            "&&=" | "||=" => {
                let t = self.temporary();
                let not = if op == "&&=" { "!" } else { "" };
                format!(
                    "{target} = (switch ({target}) {{ final {t} when {not}ngx.truthy({t}) => {t}, _ => {value} }})"
                )
            }
            _ => format!("{target} {op} {value}"),
        })
    }

    fn write_target(&mut self, target: &Expr) -> Option<String> {
        let target = target.unwrapped();
        match target {
            Ast::PropertyRead(r, name) => {
                if matches!(r.ast, Ast::ImplicitReceiver) {
                    if self.local(name).is_some() {
                        if self.is_own(name) {
                            self.scope.error(read_only(name));
                        } else {
                            self.scope.illegal_local_write(name);
                        }
                        return None;
                    }
                    self.check_public(name);
                    self.check_member(target, name, true);
                    return Some(format!("{}.{name}", self.scope.context()));
                }
                self.check_public(name);
                self.check_member(target, name, false);
                Some(format!("{}.{name}", self.receiver(r, false)))
            }
            Ast::KeyedRead(p) => {
                let receiver = self.v(&p.0).code;
                Some(format!("{receiver}[{}]", self.v(&p.1).code))
            }
            _ => {
                self.scope
                    .error("Cannot assign to this expression".to_string());
                None
            }
        }
    }

    fn call(&mut self, receiver: &Expr, args: &[Expr]) -> Code {
        let implicit = receiver.implicit_name();
        let positional = args
            .iter()
            .take_while(|a| !matches!(a.ast, Ast::Named(..)))
            .count();
        if implicit == Some("$any") && self.local("$any").is_none() {
            let [value] = &args[..positional] else {
                self.scope
                    .error("$any() expects exactly one argument".to_string());
                return null();
            };
            return Code::from(format!("({} as dynamic)", self.v(value).code));
        }
        // It chooses between the null and the undefined of `a?.b` in Angular.
        const MIGRATION: &str = "$safeNavigationMigration";
        if implicit == Some(MIGRATION) && self.local(MIGRATION).is_none() {
            let [value] = &args[..positional] else {
                self.scope.error(format!(
                    "The {MIGRATION} builtin function expects exactly one argument."
                ));
                return null();
            };
            return self.v(value);
        }
        if let Ast::PropertyRead(r, name) = &receiver.ast
            && r.implicit_name() == Some("$pipe")
            && self.scope.is_compat()
        {
            if positional == 0 {
                self.scope.error(format!(
                    "$pipe.{name}() expects the value as its first argument"
                ));
                return null();
            }
            let args = self.list(&args[..positional]);
            return Code::from(self.scope.pipe(name, args));
        }
        let args = self.list(args).join(", ");
        let previous = std::mem::replace(&mut self.callee, &receiver.ast);
        let callee = self.v(receiver).code;
        self.callee = previous;
        let ty = implicit.and_then(|n| self.scope.member_type(n));
        let is_bool = matches!(
            ty.as_deref(),
            Some("bool" | "Signal<bool>" | "WritableSignal<bool>")
        );
        Code {
            code: format!("{callee}({args})"),
            is_bool,
        }
    }
}
