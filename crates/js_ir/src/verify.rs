//! What every body has to satisfy, whoever builds it: each node has one parent,
//! a variable is declared before it is used and in an enclosing scope, a break
//! leaves a statement around it.

use crate::kernel::{ArgsId, Body, Expr, ExprId, FuncId, Initializer, LabelId, StmtId, VarId};
use crate::kernel::{Stmt, SwitchId, VarFlags};

struct Verifier<'a> {
    body: &'a Body,
    exprs: Vec<bool>,
    stmts: Vec<bool>,
    in_scope: Vec<bool>,
    /// The variables in scope, in order.
    scope: Vec<VarId>,
    labels: Vec<LabelId>,
    switches: Vec<SwitchId>,
    catches: u32,
    function: FuncId,
}

type Checked = Result<(), String>;

/// The first rule that `body` breaks.
pub fn verify(body: &Body) -> Checked {
    let mut v = Verifier {
        body,
        exprs: vec![false; body.exprs.len()],
        stmts: vec![false; body.stmts.len()],
        in_scope: vec![false; body.vars.len()],
        scope: Vec::new(),
        labels: Vec::new(),
        switches: Vec::new(),
        catches: 0,
        function: FuncId(0),
    };
    if body.types.len() != body.exprs.len() || body.offsets.len() != body.exprs.len() {
        return Err("parallel arrays of different sizes".into());
    }
    if let Some(value) = body.value {
        v.expr(value)?;
    }
    v.function(FuncId(0))
}

impl Verifier<'_> {
    fn scoped(&mut self, f: impl FnOnce(&mut Self) -> Checked) -> Checked {
        let start = self.scope.len();
        f(self)?;
        for v in self.scope.drain(start..) {
            self.in_scope[v.index()] = false;
        }
        Ok(())
    }

    fn declare(&mut self, v: VarId) -> Checked {
        if self.in_scope[v.index()] {
            return Err(format!("{v:?} declared twice"));
        }
        if self.body.var(v).function != self.function {
            return Err(format!("{v:?} belongs to another function"));
        }
        self.in_scope[v.index()] = true;
        self.scope.push(v);
        Ok(())
    }

    fn used(&self, v: VarId) -> Checked {
        if !self.in_scope[v.index()] {
            return Err(format!("{v:?} out of scope"));
        }
        let var = self.body.var(v);
        if var.function != self.function && !var.flags.has(VarFlags::CAPTURED) {
            return Err(format!("{v:?} captured without the flag"));
        }
        Ok(())
    }

    fn function(&mut self, f: FuncId) -> Checked {
        let outer = (
            std::mem::replace(&mut self.function, f),
            std::mem::take(&mut self.labels),
            std::mem::take(&mut self.switches),
            std::mem::replace(&mut self.catches, 0),
        );
        let function = *self.body.function(f);
        self.scoped(|s| {
            let positional = s.body.list(function.positional);
            for &p in positional.iter().chain(s.body.list(function.named)) {
                if let Some(d) = s.body.var(p).default {
                    s.expr(d)?;
                }
                s.declare(p)?;
            }
            if function.required as usize > positional.len() {
                return Err("more required parameters than parameters".into());
            }
            if f == FuncId(0) {
                s.initializers()?;
            }
            match function.body {
                Some(b) => s.stmt(b),
                None => Ok(()),
            }
        })?;
        (self.function, self.labels, self.switches, self.catches) = outer;
        Ok(())
    }

    fn initializers(&mut self) -> Checked {
        for i in &self.body.initializers {
            match *i {
                Initializer::Field { value, .. } => self.expr(value)?,
                Initializer::Super { args, .. } | Initializer::Redirecting { args, .. } => {
                    self.args(args)?
                }
                Initializer::Local { var, value } => {
                    self.expr(value)?;
                    self.declare(var)?;
                }
                Initializer::Assert { condition, message } => {
                    self.expr(condition)?;
                    if let Some(m) = message {
                        self.expr(m)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn args(&mut self, a: ArgsId) -> Checked {
        let a = *self.body.arguments(a);
        for &x in self.body.list(a.positional) {
            self.expr(x)?;
        }
        for &(_, x) in self.body.list(a.named) {
            self.expr(x)?;
        }
        Ok(())
    }

    fn expr(&mut self, e: ExprId) -> Checked {
        if std::mem::replace(&mut self.exprs[e.index()], true) {
            return Err(format!("{e:?} has two parents"));
        }
        match self.body.expr(e) {
            Expr::VariableGet(v) => self.used(v),
            Expr::VariableSet { var, value } => {
                self.used(var)?;
                if !self.body.var(var).flags.has(VarFlags::ASSIGNED) {
                    return Err(format!("{var:?} assigned without the flag"));
                }
                self.expr(value)
            }
            Expr::LocalFunctionInvocation { var, args } => {
                self.used(var)?;
                self.args(args)
            }
            Expr::Let { var, value, body } => {
                self.expr(value)?;
                self.scoped(|s| {
                    s.declare(var)?;
                    s.expr(body)
                })
            }
            Expr::Block { stmts, value } => self.scoped(|s| {
                for &x in s.body.list(stmts) {
                    s.stmt(x)?;
                }
                s.expr(value)
            }),
            Expr::Function(f) => {
                if self.body.function(f).parent != Some(self.function) {
                    return Err(format!("{f:?} has another parent"));
                }
                self.function(f)
            }
            Expr::Rethrow if self.catches == 0 => Err("rethrow outside a catch".into()),
            _ => {
                let mut children = Vec::new();
                self.body.for_each_child(e, &mut |x| children.push(x));
                children.into_iter().try_for_each(|x| self.expr(x))
            }
        }
    }

    fn stmt(&mut self, s: StmtId) -> Checked {
        if std::mem::replace(&mut self.stmts[s.index()], true) {
            return Err(format!("{s:?} has two parents"));
        }
        let optional = |v: &mut Self, e: Option<ExprId>| e.map_or(Ok(()), |e| v.expr(e));
        match self.body.stmt(s) {
            Stmt::Empty => Ok(()),
            Stmt::Expression(e) => self.expr(e),
            Stmt::Yield { value, .. } => self.expr(value),
            Stmt::Return(e) => optional(self, e),
            Stmt::Block(l) => self.scoped(|v| {
                let list = v.body.list(l);
                list.iter().try_for_each(|&x| v.stmt(x))
            }),
            Stmt::Assert { condition, message } => {
                self.expr(condition)?;
                optional(self, message)
            }
            Stmt::Labeled { label, body } => {
                self.labels.push(label);
                self.scoped(|v| v.stmt(body))?;
                self.labels.pop();
                Ok(())
            }
            Stmt::Break(l) if self.labels.contains(&l) => Ok(()),
            Stmt::Break(l) => Err(format!("{l:?} is not around the break")),
            Stmt::While { condition, body } => {
                self.expr(condition)?;
                self.scoped(|v| v.stmt(body))
            }
            Stmt::DoWhile { body, condition } => {
                self.scoped(|v| v.stmt(body))?;
                self.expr(condition)
            }
            Stmt::For {
                vars,
                condition,
                updates,
                body,
            } => self.scoped(|v| {
                for &x in v.body.list(vars) {
                    v.stmt(x)?;
                }
                optional(v, condition)?;
                v.scoped(|v| v.stmt(body))?;
                let list = v.body.list(updates);
                list.iter().try_for_each(|&x| v.expr(x))
            }),
            Stmt::ForIn {
                var,
                iterable,
                body,
                ..
            } => {
                self.expr(iterable)?;
                self.scoped(|v| {
                    v.declare(var)?;
                    v.stmt(body)
                })
            }
            Stmt::Switch(s) => {
                let switch = self.body.switches[s.index()];
                self.expr(switch.value)?;
                self.switches.push(s);
                for c in self.body.list(switch.cases) {
                    for &x in self.body.list(c.values) {
                        self.expr(x)?;
                    }
                    self.scoped(|v| v.stmt(c.body))?;
                }
                self.switches.pop();
                Ok(())
            }
            Stmt::ContinueSwitch { switch, index } => {
                let cases = self.body.switches[switch.index()].cases;
                if !self.switches.contains(&switch) || index as usize >= cases.len() {
                    return Err("continue to a case that is not there".into());
                }
                Ok(())
            }
            Stmt::If {
                condition,
                then,
                otherwise,
            } => {
                self.expr(condition)?;
                self.scoped(|v| v.stmt(then))?;
                match otherwise {
                    Some(s) => self.scoped(|v| v.stmt(s)),
                    None => Ok(()),
                }
            }
            Stmt::Try(t) => {
                let t = self.body.tries[t.index()];
                self.scoped(|v| v.stmt(t.body))?;
                for c in self.body.list(t.catches) {
                    self.catches += 1;
                    self.scoped(|v| {
                        for x in [c.exception, c.stack_trace].into_iter().flatten() {
                            v.declare(x)?;
                        }
                        v.stmt(c.body)
                    })?;
                    self.catches -= 1;
                }
                match t.finally {
                    Some(s) => self.scoped(|v| v.stmt(s)),
                    None => Ok(()),
                }
            }
            Stmt::Variable { var, value } => {
                optional(self, value)?;
                self.declare(var)
            }
            Stmt::Function { var, function } => {
                self.declare(var)?;
                if self.body.function(function).parent != Some(self.function) {
                    return Err(format!("{function:?} has another parent"));
                }
                self.function(function)
            }
        }
    }
}
