//! The optimizing pipeline of `crates/js_ir`, one function at a time: what it
//! refuses keeps the direct emitter.

mod fields;
mod generate;
mod host;

use crate::body::FnEmitter;
use crate::ctx::Ctx;
use dartforge_elements::model::{ClassId, FunctionElementId, FunctionKind, FunctionRef, UnitId};
use dartforge_frontend::ast;
use dartforge_js_ir::build;
use dartforge_js_ir::kernel::{Body, Expr};
use dartforge_js_ir::lower::{Facts, Input, Refusal, lower_function};
use std::io::Write;
use std::sync::{Mutex, OnceLock};

pub(crate) use host::Program;

struct ContextFacts<'c, 'a>(&'c Ctx<'a>);

/// Nothing folded: what the front end sees, to compare with its Kernel.
struct NoFacts<'c, 'a>(&'c Ctx<'a>);

impl Facts for NoFacts<'_, '_> {
    fn condition(&self, _: UnitId, _: ast::ExprId) -> Option<bool> {
        None
    }
    fn asserts(&self) -> bool {
        true
    }
    fn mixed_in(&self, c: ClassId) -> bool {
        self.0.is_mixed_in(c)
    }
}

impl Facts for ContextFacts<'_, '_> {
    fn condition(&self, unit: UnitId, e: ast::ExprId) -> Option<bool> {
        self.0.filter?.const_bool(unit, e)
    }
    fn asserts(&self) -> bool {
        self.0.filter.is_none_or(|f| f.keep_asserts())
    }
    fn mixed_in(&self, c: ClassId) -> bool {
        self.0.is_mixed_in(c)
    }
}

/// `DARTFORGE_JSPROD_SSA_REPORT=file`: one line per function that the pipeline
/// considers, with why it was refused. With `DARTFORGE_JSPROD_SSA_DUMP=1` an
/// accepted one has the text of its body, in the form of `js_ir::dump`.
fn report() -> Option<&'static Mutex<std::fs::File>> {
    static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    FILE.get_or_init(|| {
        let path = dartforge_elements::env_switch!("DARTFORGE_JSPROD_SSA_REPORT")?;
        std::fs::File::create(path).ok().map(Mutex::new)
    })
    .as_ref()
}

pub(crate) fn consider(ctx: &Ctx<'_>, f: FunctionElementId) {
    let Some(file) = report() else { return };
    if !ctx.production() {
        return;
    }
    let dump = dartforge_elements::env_switch!("DARTFORGE_JSPROD_SSA_DUMP").is_some();
    let (real, none) = (ContextFacts(ctx), NoFacts(ctx));
    let facts: &dyn Facts = if dump { &none } else { &real };
    let result = match lower_function(input(ctx, facts), f) {
        Ok(body) => match dartforge_js_ir::verify::verify(&body) {
            Ok(()) if dump => {
                dartforge_js_ir::dump::Dumper::new(&body, ctx.program, ctx.interner).member_text()
            }
            Ok(()) => "ok".to_string(),
            Err(e) => format!("INVALID {e}"),
        },
        Err(Refusal(reason)) => reason.to_string(),
    };
    let element = ctx.program.function(f);
    let class = element
        .class
        .map(|c| format!("{}.", ctx.name(ctx.program.class(c).name)))
        .unwrap_or_default();
    let line = format!(
        "{result}\t{}\t{class}{}{}\n",
        ctx.program.library(element.library).uri,
        ctx.name(element.name),
        if element.kind == FunctionKind::Setter {
            "="
        } else {
            ""
        }
    );
    if let Ok(mut file) = file.lock() {
        // A report that cannot be written is not worth failing the build.
        let _ = file.write_all(line.as_bytes());
    }
}

fn input<'c, 'a>(ctx: &'c Ctx<'a>, facts: &'c dyn Facts) -> Input<'c> {
    Input {
        program: ctx.program,
        interner: ctx.interner,
        table: ctx.table,
        core: ctx.core,
        outline: ctx.outline,
        bodies: ctx.bodies,
        facts,
    }
}

/// The Kernel form of a function, with what the program folds.
fn lower(ctx: &Ctx<'_>, f: FunctionElementId) -> Result<Body, Refusal> {
    lower_function(input(ctx, &ContextFacts(ctx)), f)
}

/// The statements of the body of `f`, whose parameters `e` has declared;
/// `None` leaves it to the direct emitter. All are left, unless
/// `DARTFORGE_JSPROD_SSA=1`.
pub(crate) fn body_text(e: &mut FnEmitter<'_, '_>, f: FunctionElementId) -> Option<String> {
    let ctx = e.ctx;
    if dartforge_elements::env_switch!("DARTFORGE_JSPROD_SSA") != Some("1") || !ctx.production() {
        return None;
    }
    let (temps, out) = (e.temps.len(), e.w.out.len());
    // The accessors that the direct emitter writes read the fields of `this`.
    e.start_this_fields();
    let result = optimized(e, f).map(|body| e.finish_this_fields(body));
    e.this_fields = None;
    e.temps.truncate(temps);
    e.w.out.truncate(out);
    if let Some(file) = report() {
        let element = ctx.program.function(f);
        let class = element.class.map(|c| ctx.name(ctx.program.class(c).name));
        let line = format!(
            "SSA\t{}\t{}\t{}.{}\n",
            result.as_ref().err().map_or("ok", |r| r.0),
            ctx.program.library(element.library).uri,
            class.unwrap_or_default(),
            ctx.name(element.name),
        );
        if let Ok(mut file) = file.lock() {
            let _ = file.write_all(line.as_bytes());
        }
    }
    result.ok()
}

fn optimized(e: &mut FnEmitter<'_, '_>, f: FunctionElementId) -> Result<String, Refusal> {
    let ctx = e.ctx;
    if !host::ordinary(ctx, f) {
        return Err(Refusal("ssa: not of the program"));
    }
    // What the parameters need is declared by the caller.
    if !e.temps.is_empty() || !e.w.out.is_empty() {
        return Err(Refusal("ssa: temporary of the parameters"));
    }
    let program = ctx.ssa_program().ok_or(Refusal("ssa: no program"))?;
    let host = host::ContextHost {
        ctx,
        program,
        checks: e.checks,
    };
    // The direct emitter writes the reads of a typed list for the arrays of
    // JavaScript in a loop of its own; here they would be calls.
    if let FunctionRef::Function { function, .. } = ctx.program.function(f).node
        && e.may_version_a_loop(e.ast().function(function).span)
    {
        return Err(Refusal("ssa: loop over a typed list"));
    }
    let body = lower(ctx, f)?;
    if body.vars.iter().any(|v| {
        v.name
            .is_some_and(|n| ["$s", "$v", "$c"].iter().any(|s| ctx.name(n).contains(s)))
    }) {
        return Err(Refusal("ssa: name like the ones it makes"));
    }
    // The cheap refusals first: most functions of a large program that are
    // refused never have a graph.
    build::covers(&body)?;
    // The default of a parameter is written with the parameters.
    let default = |e: usize| (body.vars.iter()).any(|v| v.default.is_some_and(|d| d.index() == e));
    let unwritten =
        |e: &Expr| matches!(*e, Expr::Constant(c) if !generate::writes(ctx, body.constant(c)));
    if (body.exprs.iter().enumerate()).any(|(i, e)| unwritten(e) && !default(i)) {
        return Err(Refusal("ssa: constant"));
    }
    dartforge_js_ir::verify::verify(&body).map_err(|_| Refusal("ssa: invalid body"))?;
    let cx = build::Context {
        program: ctx.program,
        interner: ctx.interner,
        core: ctx.core,
        host: &host,
        world: &host,
    };
    let mut graph = build::build(&cx, std::sync::Arc::new(body))?;
    check(ctx, f, &graph, &host, "built");
    dartforge_js_ir::opt::remove_dead(&mut graph, &host);
    check(ctx, f, &graph, &host, "without dead code");
    dartforge_js_ir::opt::remove_known(&mut graph);
    generate::generate(e, &host, &graph)
}

/// `DARTFORGE_JSPROD_SSA_WHY=1`: more about each refusal, in the standard error.
fn why() -> bool {
    dartforge_elements::env_switch!("DARTFORGE_JSPROD_SSA_WHY").is_some_and(|v| v == "1")
}

/// `DARTFORGE_JSPROD_SSA_VERIFY=1`, and any build with debug assertions (the
/// tests): a graph that breaks a rule of `js_ir::verify_graph` stops the
/// compilation.
fn verifies() -> bool {
    dartforge_elements::env_switch!("DARTFORGE_JSPROD_SSA_VERIFY")
        .map_or(cfg!(debug_assertions), |v| v == "1")
}

fn check(
    ctx: &Ctx<'_>,
    f: FunctionElementId,
    graph: &dartforge_js_ir::graph::Graph,
    host: &host::ContextHost<'_, '_>,
    when: &str,
) {
    if verifies()
        && let Err(e) = dartforge_js_ir::verify_graph::verify(graph, host)
    {
        let name = ctx.name(ctx.program.function(f).name);
        panic!(
            "ssa: the graph of {name}, {when}, is not valid: {e}\n{:?}\n{:?}",
            graph.regions,
            graph
                .nodes
                .iter()
                .map(|n| (n.op, &n.inputs))
                .enumerate()
                .collect::<Vec<_>>()
        );
    }
}
