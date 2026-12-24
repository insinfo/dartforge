//! The size of a function for the decision to write it in place: `InlineWeeder`
//! (`ssa/builder.dart:9211`), which counts the nodes of the Kernel body.

use crate::kernel::{ArgsId, Body, Expr, ExprId, FuncId, Stmt, StmtId, VarId};
use dartforge_types::table::{Type, TypeId, TypeTable};

/// A body that may be written where it is called.
#[derive(Debug, Clone)]
pub struct Inline {
    pub body: std::sync::Arc<Body>,
    /// The source asks for it whatever its size (`dart2js:prefer-inline`).
    pub always: bool,
    /// [`nodes`].
    pub nodes: usize,
    /// [`always_throws`].
    pub throws: bool,
    /// [`mentions_parameters`].
    pub open: bool,
}

/// Whether a type of the body, other than that of `this`, has a type parameter:
/// one of the class, as only a function that is not generic is written in place.
pub fn mentions_parameters(body: &Body, table: &TypeTable) -> bool {
    let open = |t: TypeId| table.has_parameters(t);
    body.vars.iter().any(|v| open(v.ty))
        || body
            .functions
            .iter()
            .any(|f| open(f.return_type) || open(f.emitted_type))
        || body.pools.types.iter().any(|&t| open(t))
        || (body.exprs.iter().zip(&body.types)).any(|(e, &t)| match *e {
            Expr::This => false,
            Expr::Is { ty, .. } | Expr::As { ty, .. } => open(ty) || open(t),
            _ => open(t),
        })
}

/// Whether a call of it certainly does not return (`throwsAlways`). It is then
/// never written in place: it runs once at most, and what is around it is not.
pub fn always_throws(body: &Body) -> bool {
    let Some(root) = body.function(FuncId(0)).body else {
        return false;
    };
    let returns = |s: &Stmt| match *s {
        Stmt::Return(Some(e)) => !matches!(body.expr(e), Expr::Throw(_)),
        Stmt::Return(None) => true,
        _ => false,
    };
    body.functions.len() == 1
        && !body.stmts.iter().any(returns)
        && !crate::build::completes(body, root)
}

/// `regularNodeCount` of the member itself. The names of the members, the
/// argument lists and the types are nodes too. `None`: something that is never
/// written in place.
pub fn nodes(body: &Body, table: &TypeTable) -> Option<usize> {
    let count = Count { body, table };
    let f = body.function(FuncId(0));
    let parameters: usize = (body.list(f.positional).iter())
        .chain(body.list(f.named))
        .map(|&p| Some(count.variable(p) + count.optional(body.var(p).default)?))
        .sum::<Option<usize>>()?;
    Some(parameters + count.ty(f.return_type) + count.stmt(f.body?)?)
}

struct Count<'a> {
    body: &'a Body,
    table: &'a TypeTable,
}

impl Count<'_> {
    fn ty(&self, t: TypeId) -> usize {
        let all = |l: &[TypeId]| l.iter().map(|&t| self.ty(t)).sum::<usize>();
        1 + match self.table.get(t) {
            Type::Interface { args, .. } | Type::ExtensionType { args, .. } => all(args),
            Type::Function {
                ret,
                positional,
                optional,
                named,
                ..
            } => {
                self.ty(*ret)
                    + all(positional)
                    + all(optional)
                    + named.iter().map(|n| self.ty(n.1)).sum::<usize>()
            }
            Type::Record {
                positional, named, ..
            } => all(positional) + named.iter().map(|n| self.ty(n.1)).sum::<usize>(),
            Type::FutureOr { arg, .. } => self.ty(*arg),
            _ => 0,
        }
    }

    fn variable(&self, v: VarId) -> usize {
        1 + self.ty(self.body.var(v).ty)
    }

    fn optional(&self, e: Option<ExprId>) -> Option<usize> {
        e.map_or(Some(0), |e| self.expr(e))
    }

    fn args(&self, a: ArgsId) -> usize {
        let a = self.body.arguments(a);
        let types = self.body.list(a.types).iter().map(|&t| self.ty(t));
        1 + types.sum::<usize>() + self.body.list(a.named).len()
    }

    fn expr(&self, e: ExprId) -> Option<usize> {
        let body = self.body;
        let own = match body.expr(e) {
            // The condition is often a constant for a caller: the larger arm.
            Expr::Conditional {
                condition,
                then,
                otherwise,
            } => {
                let (then, otherwise) = (self.expr(then)?, self.expr(otherwise)?);
                let f = body.function(FuncId(0));
                let arms = match body.expr(condition) {
                    Expr::VariableGet(v)
                        if body.list(f.positional).contains(&v)
                            || body.list(f.named).contains(&v) =>
                    {
                        then.max(otherwise)
                    }
                    _ => then + otherwise,
                };
                return Some(1 + self.expr(condition)? + arms);
            }
            Expr::Block { stmts, .. } => 2 + self.stmts(body.list(stmts))?,
            Expr::VariableGet(v) if body.var(v).ty != body.ty(e) => 1 + self.ty(body.ty(e)),
            Expr::This
            | Expr::Constant(_)
            | Expr::VariableGet(_)
            | Expr::VariableSet { .. }
            | Expr::StaticGet { .. }
            | Expr::StaticSet { .. }
            | Expr::EqualsNull(_)
            | Expr::EqualsCall { .. }
            | Expr::Not(_)
            | Expr::Logical { .. }
            | Expr::StringConcatenation(_)
            | Expr::NullCheck(_)
            | Expr::Throw(_) => 1,
            Expr::InstanceGet { .. } | Expr::InstanceSet { .. } => 2,
            Expr::Is { ty, .. } | Expr::As { ty, .. } => 1 + self.ty(ty),
            Expr::Let { var, .. } => 1 + self.variable(var),
            Expr::InstanceInvocation { args, .. } | Expr::FunctionInvocation { args, .. } => {
                2 + self.args(args)
            }
            Expr::StaticInvocation { args, .. } | Expr::ConstructorInvocation { args, .. } => {
                1 + self.args(args)
            }
            Expr::DynamicGet { .. }
            | Expr::DynamicSet { .. }
            | Expr::DynamicInvocation { .. }
            | Expr::InstanceTearOff { .. }
            | Expr::FunctionTearOff { .. }
            | Expr::SuperGet { .. }
            | Expr::SuperTearOff { .. }
            | Expr::SuperSet { .. }
            | Expr::SuperInvocation { .. }
            | Expr::StaticTearOff { .. }
            | Expr::ConstructorTearOff { .. }
            | Expr::RecordIndexGet { .. }
            | Expr::RecordNameGet { .. }
            | Expr::InstanceGetterInvocation { .. }
            | Expr::LocalFunctionInvocation { .. }
            | Expr::Instantiation { .. }
            | Expr::Rethrow
            | Expr::Await(_)
            | Expr::TypeLiteral(_)
            | Expr::ListLiteral { .. }
            | Expr::SetLiteral { .. }
            | Expr::MapLiteral { .. }
            | Expr::RecordLiteral { .. }
            | Expr::Function(_)
            | Expr::LoadLibrary(_)
            | Expr::CheckLibraryIsLoaded(_) => return None,
        };
        let mut all = Some(own);
        body.for_each_child(e, &mut |x| {
            all = all.and_then(|n| Some(n + self.expr(x)?));
        });
        all
    }

    fn stmts(&self, l: &[StmtId]) -> Option<usize> {
        l.iter().map(|&s| self.stmt(s)).sum()
    }

    fn stmt(&self, s: StmtId) -> Option<usize> {
        let body = self.body;
        Some(match body.stmt(s) {
            Stmt::Empty | Stmt::Break(_) => 1,
            Stmt::Expression(e) => 1 + self.expr(e)?,
            Stmt::Block(l) => 1 + self.stmts(body.list(l))?,
            Stmt::Labeled { body, .. } => 1 + self.stmt(body)?,
            Stmt::Return(e) => 1 + self.optional(e)?,
            Stmt::Variable { var, value } => self.variable(var) + self.optional(value)?,
            Stmt::If {
                condition,
                then,
                otherwise,
            } => {
                let otherwise = otherwise.map_or(Some(0), |s| self.stmt(s))?;
                1 + self.expr(condition)? + self.stmt(then)? + otherwise
            }
            Stmt::Assert { .. }
            | Stmt::While { .. }
            | Stmt::DoWhile { .. }
            | Stmt::For { .. }
            | Stmt::ForIn { .. }
            | Stmt::Switch(_)
            | Stmt::ContinueSwitch { .. }
            | Stmt::Try(_)
            | Stmt::Yield { .. }
            | Stmt::Function { .. } => return None,
        })
    }
}
