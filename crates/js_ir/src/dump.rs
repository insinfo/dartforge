//! A body as text, in a form that forgets what two correct lowerings of the
//! same source may do differently: `tests/kernel/dump.dart` writes the Kernel of
//! the CFE the same way, so that the two can be compared.
//!
//! * A constant is `K`: the CFE folds and shares them.
//! * A synthetic variable is `#`, and so is `_`; one that holds a constant is the
//!   constant, one that holds another synthetic variable is that variable.
//! * A block in a block is not a block, a label nobody breaks is not written, and
//!   neither is the `break` that ends a `case`.
//! * Consecutive constant pieces of a string are one.
//! * What runs only for its effect before a value is `(seq effect value)`.
//! * A break says how many labels it leaves behind.
//! * Types are not written, except whether a cast is checked and how.

use crate::kernel::{
    ArgsId, AsFlags, Body, Expr, ExprId, FuncId, Initializer, LabelId, List, Member, Owner, Stmt,
    StmtId, VarId, VarKind,
};
use dartforge_elements::model::{FunctionElementId, Program};
use dartforge_intern::Interner;

pub struct Dumper<'a> {
    pub body: &'a Body,
    pub program: &'a Program,
    pub interner: &'a Interner,
    /// The labels around, and whether something breaks them.
    labels: Vec<(LabelId, bool)>,
}

impl<'a> Dumper<'a> {
    pub fn new(body: &'a Body, program: &'a Program, interner: &'a Interner) -> Self {
        Dumper {
            body,
            program,
            interner,
            labels: Vec::new(),
        }
    }

    /// The member itself.
    pub fn member_text(&mut self) -> String {
        match self.body.owner {
            Owner::Field(_) => match self.body.value {
                Some(e) => self.expr(e),
                None => "none".into(),
            },
            Owner::Function(_) => self.function(FuncId(0)),
        }
    }

    fn initializer(&mut self, i: Initializer) -> String {
        match i {
            Initializer::Field { field, value } => {
                format!(
                    "{} = {};",
                    self.member(Member::Field(field)),
                    self.expr(value)
                )
            }
            Initializer::Super { target, args, .. } => {
                let name = target.map_or("new", |f| self.function_name(f));
                format!("super {name}{};", self.args(args))
            }
            Initializer::Redirecting { target, args } => {
                format!("this {}{};", self.function_name(target), self.args(args))
            }
            Initializer::Local { value, .. } => format!("let # {};", self.expr(value)),
            Initializer::Assert { condition, message } => {
                format!(
                    "assert {} {};",
                    self.expr(condition),
                    self.optional(message)
                )
            }
        }
    }

    fn function(&mut self, f: FuncId) -> String {
        let labels = std::mem::take(&mut self.labels);
        let function = *self.body.function(f);
        let mut names = Vec::new();
        for &v in self
            .body
            .list(function.positional)
            .iter()
            .chain(self.body.list(function.named))
        {
            names.push(self.var(v));
        }
        let mut body = String::new();
        if f == FuncId(0) {
            for i in &self.body.initializers {
                body += &self.initializer(*i);
                body += " ";
            }
        }
        body += &match function.body {
            Some(b) => self.stmt(b),
            None => "none".into(),
        };
        self.labels = labels;
        format!("(fn ({}) {body})", names.join(" "))
    }

    fn var(&self, v: VarId) -> String {
        match self.body.var(v).name {
            Some(n) => match self.interner.resolve(n) {
                "_" => "#".into(),
                n => n.to_string(),
            },
            None => "#".into(),
        }
    }

    fn function_name(&self, f: FunctionElementId) -> &'a str {
        // Only a constructor has no name.
        match self.interner.resolve(self.program.function(f).name) {
            "" => "new",
            name => name,
        }
    }

    fn member(&self, m: Member) -> &'a str {
        match m {
            Member::Field(v) => self.interner.resolve(self.program.variable(v).name),
            Member::Function(f) => self.function_name(f),
        }
    }

    fn args(&mut self, a: ArgsId) -> String {
        let a = *self.body.arguments(a);
        let mut s = String::new();
        for &x in self.body.list(a.positional) {
            s.push(' ');
            s += &self.expr(x);
        }
        for &(n, x) in self.body.list(a.named) {
            let value = self.expr(x);
            s += &format!(" {}:{value}", self.interner.resolve(n));
        }
        s
    }

    fn exprs(&mut self, l: &[ExprId]) -> String {
        l.iter().map(|&x| format!(" {}", self.expr(x))).collect()
    }

    fn expr(&mut self, e: ExprId) -> String {
        match self.body.expr(e) {
            Expr::This => "this".into(),
            Expr::Constant(_) => "K".into(),
            Expr::VariableGet(v) => self.var(v),
            Expr::VariableSet { var, value } => {
                format!("(set {} {})", self.var(var), self.expr(value))
            }
            Expr::DynamicGet { receiver, name, .. } => format!(
                "(dget {} {})",
                self.interner.resolve(name),
                self.expr(receiver)
            ),
            Expr::InstanceGet {
                receiver, target, ..
            } => format!("(get {} {})", self.member(target), self.expr(receiver)),
            Expr::InstanceTearOff {
                receiver, target, ..
            } => format!(
                "(tear {} {})",
                self.function_name(target),
                self.expr(receiver)
            ),
            Expr::FunctionTearOff { receiver } => format!("(tear call {})", self.expr(receiver)),
            Expr::DynamicSet {
                receiver,
                name,
                value,
                ..
            } => format!(
                "(dset {} {} {})",
                self.interner.resolve(name),
                self.expr(receiver),
                self.expr(value)
            ),
            Expr::InstanceSet {
                receiver,
                target,
                value,
            } => format!(
                "(put {} {} {})",
                self.member(target),
                self.expr(receiver),
                self.expr(value)
            ),
            Expr::SuperGet { target } => format!("(super.get {})", self.member(target)),
            Expr::SuperTearOff { target } => {
                format!("(super.tear {})", self.function_name(target))
            }
            Expr::SuperSet { target, value } => {
                format!("(super.put {} {})", self.member(target), self.expr(value))
            }
            Expr::StaticGet { target } => format!("(sget {})", self.member(target)),
            Expr::StaticTearOff { .. } | Expr::ConstructorTearOff { .. } => "K".into(),
            Expr::StaticSet { target, value } => {
                format!("(sput {} {})", self.member(target), self.expr(value))
            }
            Expr::RecordIndexGet { receiver, index } => {
                format!("(rget ${} {})", index + 1, self.expr(receiver))
            }
            Expr::RecordNameGet { receiver, name } => format!(
                "(rget {} {})",
                self.interner.resolve(name),
                self.expr(receiver)
            ),
            Expr::DynamicInvocation {
                receiver,
                name,
                args,
                ..
            } => {
                let receiver = self.expr(receiver);
                format!(
                    "(dcall {} {receiver}{})",
                    self.interner.resolve(name),
                    self.args(args)
                )
            }
            Expr::InstanceInvocation {
                receiver,
                target,
                args,
                ..
            } => {
                let receiver = self.expr(receiver);
                format!(
                    "(call {} {receiver}{})",
                    self.function_name(target),
                    self.args(args)
                )
            }
            Expr::InstanceGetterInvocation {
                receiver,
                target,
                args,
                ..
            } => {
                let receiver = self.expr(receiver);
                format!(
                    "(getter {} {receiver}{})",
                    self.member(target),
                    self.args(args)
                )
            }
            Expr::FunctionInvocation { function, args, .. } => {
                let function = self.expr(function);
                format!("(fcall {function}{})", self.args(args))
            }
            Expr::LocalFunctionInvocation { var, args } => {
                format!("(local {}{})", self.var(var), self.args(args))
            }
            Expr::EqualsNull(x) => format!("(null? {})", self.expr(x)),
            Expr::EqualsCall { left, right, .. } => {
                format!("(== {} {})", self.expr(left), self.expr(right))
            }
            Expr::SuperInvocation { target, args } => format!(
                "(super.call {}{})",
                self.function_name(target),
                self.args(args)
            ),
            Expr::StaticInvocation { target, args } => {
                format!("(static {}{})", self.function_name(target), self.args(args))
            }
            Expr::ConstructorInvocation { target, args } => {
                format!("(new {}{})", self.function_name(target), self.args(args))
            }
            Expr::Instantiation { function, .. } => match self.expr(function) {
                k if k == "K" => k,
                f => format!("(inst {f})"),
            },
            Expr::Not(x) => format!("(not {})", self.expr(x)),
            Expr::Logical { and, left, right } => format!(
                "({} {} {})",
                if and { "and" } else { "or" },
                self.expr(left),
                self.expr(right)
            ),
            Expr::Conditional {
                condition,
                then,
                otherwise,
            } => format!(
                "(if {} {} {})",
                self.expr(condition),
                self.expr(then),
                self.expr(otherwise)
            ),
            Expr::StringConcatenation(l) => {
                let mut parts: Vec<String> = Vec::new();
                for &x in self.body.list(l) {
                    let x = self.expr(x);
                    if x != "K" || parts.last() != Some(&x) {
                        parts.push(x);
                    }
                }
                format!("(str {})", parts.join(" "))
            }

            Expr::Is { value, .. } => format!("(is {})", self.expr(value)),
            Expr::As { value, flags, .. } => {
                let value = self.expr(value);
                if flags.has(AsFlags::UNCHECKED) {
                    return value;
                }
                let kind = [
                    (AsFlags::COVARIANCE, "covariant"),
                    (AsFlags::DYNAMIC, "dynamic"),
                    (AsFlags::TYPE_ERROR, "implicit"),
                ]
                .into_iter()
                .find(|&(f, _)| flags.has(f))
                .map_or("as", |(_, n)| n);
                format!("({kind} {value})")
            }
            Expr::NullCheck(x) => format!("(! {})", self.expr(x)),
            Expr::Throw(x) => format!("(throw {})", self.expr(x)),
            Expr::Rethrow => "rethrow".into(),
            Expr::Await(x) => format!("(await {})", self.expr(x)),
            Expr::TypeLiteral(_) => "K".into(),
            Expr::ListLiteral { items, .. } => {
                format!("(list{})", self.exprs(self.body.list(items)))
            }
            Expr::SetLiteral { items, .. } => {
                format!("(set-of{})", self.exprs(self.body.list(items)))
            }
            Expr::MapLiteral { entries, .. } => {
                let mut s = String::from("(map");
                for &(k, v) in self.body.list(entries) {
                    s += &format!(" {} {}", self.expr(k), self.expr(v));
                }
                s + ")"
            }
            Expr::RecordLiteral { positional, named } => {
                let mut s = format!("(record{}", self.exprs(self.body.list(positional)));
                for &(n, x) in self.body.list(named) {
                    s += &format!(" {}:{}", self.interner.resolve(n), self.expr(x));
                }
                s + ")"
            }
            Expr::Function(f) => self.function(f),
            Expr::Let { var, value, body }
                if matches!(self.body.expr(value), Expr::VariableGet(v)
                    if self.body.var(v).name.is_none())
                    && self.body.var(var).name.is_none() =>
            {
                self.expr(body)
            }
            Expr::Let { var, value, body } => {
                format!(
                    "(let {} {} {})",
                    self.var(var),
                    self.expr(value),
                    self.expr(body)
                )
            }
            Expr::Block { stmts, value } => {
                let mut effects = Vec::new();
                self.flatten(stmts, &mut effects);
                let mut open = 0;
                let mut s = String::new();
                for x in effects {
                    s += &match self.body.stmt(x) {
                        Stmt::Expression(e) => format!("(seq {} ", self.expr(e)),
                        Stmt::Variable {
                            var,
                            value: Some(value),
                        } if self.body.var(var).name.is_none() => {
                            format!("(let # {} ", self.expr(value))
                        }
                        _ => format!("(seq {} ", self.stmt(x)),
                    };
                    open += 1;
                }
                s + &self.expr(value) + &")".repeat(open)
            }
            Expr::LoadLibrary(_) => "load".into(),
            Expr::CheckLibraryIsLoaded(_) => "loaded".into(),
        }
    }

    fn stmts(&mut self, l: &[StmtId]) -> String {
        let mut out = Vec::new();
        for &s in l {
            match self.body.stmt(s) {
                Stmt::Empty => {}
                Stmt::Block(inner) => match self.stmts(self.body.list(inner)) {
                    t if t.is_empty() => {}
                    t => out.push(t),
                },
                _ => out.push(self.stmt(s)),
            }
        }
        out.join(" ")
    }

    fn flatten(&self, l: List<StmtId>, out: &mut Vec<StmtId>) {
        for &s in self.body.list(l) {
            match self.body.stmt(s) {
                Stmt::Block(l) => self.flatten(l, out),
                _ => out.push(s),
            }
        }
    }

    /// The body of a `case`, without the `break` that ends it.
    fn case(&mut self, s: StmtId) -> String {
        let Stmt::Block(l) = self.body.stmt(s) else {
            return self.stmt(s);
        };
        let mut list = self.body.list(l);
        if let Some((&last, rest)) = list.split_last()
            && let Stmt::Break(l) = self.body.stmt(last)
            && self.labels.last().is_some_and(|&(x, _)| x == l)
        {
            list = rest;
        }
        format!("{{{}}}", self.stmts(list))
    }

    fn optional(&mut self, e: Option<ExprId>) -> String {
        e.map_or("none".into(), |e| self.expr(e))
    }

    fn stmt(&mut self, s: StmtId) -> String {
        match self.body.stmt(s) {
            Stmt::Expression(e) => self.expr(e) + ";",
            Stmt::Block(l) => format!("{{{}}}", self.stmts(self.body.list(l))),
            Stmt::Empty => "{}".into(),
            Stmt::Assert { condition, message } => {
                format!(
                    "assert {} {};",
                    self.expr(condition),
                    self.optional(message)
                )
            }
            Stmt::Labeled { label, body } => {
                self.labels.push((label, false));
                let s = self.stmt(body);
                match self.labels.pop() {
                    Some((_, true)) => format!("label {s}"),
                    _ => s,
                }
            }
            Stmt::Break(l) => {
                let Some(at) = self.labels.iter().rposition(|&(x, _)| x == l) else {
                    return "break ?;".into();
                };
                self.labels[at].1 = true;
                format!("break {};", self.labels.len() - 1 - at)
            }
            Stmt::While { condition, body } => {
                format!("while {} {}", self.expr(condition), self.stmt(body))
            }
            Stmt::DoWhile { body, condition } => {
                format!("do {} while {};", self.stmt(body), self.expr(condition))
            }
            Stmt::For {
                vars,
                condition,
                updates,
                body,
            } => format!(
                "for ({}) {} ({}) {}",
                self.stmts(self.body.list(vars)),
                self.optional(condition),
                self.exprs(self.body.list(updates)).trim_start(),
                self.stmt(body)
            ),
            Stmt::ForIn {
                var,
                iterable,
                body,
                ..
            } => format!(
                "for {} in {} {}",
                self.var(var),
                self.expr(iterable),
                self.stmt(body)
            ),
            Stmt::Switch(s) => {
                let switch = self.body.switches[s.index()];
                let mut s = format!("switch {} {{", self.expr(switch.value));
                for c in self.body.list(switch.cases).to_vec() {
                    s += &format!(
                        " case{}{}:{}",
                        self.exprs(self.body.list(c.values)),
                        if c.is_default { " default" } else { "" },
                        self.case(c.body)
                    );
                }
                s + "}"
            }
            Stmt::ContinueSwitch { index, .. } => format!("continue {index};"),
            Stmt::If {
                condition,
                then,
                otherwise,
            } => {
                let mut s = format!("if {} {}", self.expr(condition), self.stmt(then));
                if let Some(o) = otherwise {
                    s += &format!(" else {}", self.stmt(o));
                }
                s
            }
            Stmt::Return(e) => format!("return {};", self.optional(e)),
            Stmt::Try(t) => {
                let t = self.body.tries[t.index()];
                let mut s = format!("try {}", self.stmt(t.body));
                for c in self.body.list(t.catches).to_vec() {
                    let names: Vec<String> = [c.exception, c.stack_trace]
                        .into_iter()
                        .flatten()
                        .map(|v| self.var(v))
                        .collect();
                    s += &format!(" catch ({}) {}", names.join(" "), self.stmt(c.body));
                }
                if let Some(f) = t.finally {
                    s += &format!(" finally {}", self.stmt(f));
                }
                s
            }
            Stmt::Yield { value, .. } => format!("yield {};", self.expr(value)),
            Stmt::Variable { var, value } => {
                debug_assert!(self.body.var(var).kind != VarKind::LocalFunction);
                format!("var {} {};", self.var(var), self.optional(value))
            }
            Stmt::Function { var, function } => {
                format!("def {} {}", self.var(var), self.function(function))
            }
        }
    }
}
