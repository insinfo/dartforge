//! Production: an `async` body as a state machine instead of a JavaScript
//! generator (`docs/JS-PRODUCAO-VELOCIDADE.md` §9).
//!
//! The development contract (DDC) compiles `async` with a generator: each
//! `await` is a `yield`, and the step registered in the zone resumes it with
//! `next`/`throw`. `dart2js` writes a `switch` over a state variable instead,
//! and so does this lowering, over the same runtime helpers
//! (`_makeAsyncAwaitCompleter`, `_wrapJsFunctionForAsync`, `_asyncStartSync`,
//! `_asyncAwait`, `_asyncReturn`, `_asyncRethrow`): the same completer, the
//! same zone-registered step, the same microtasks, in the same order. Only the
//! generator object, its `{value, done}` results and its frames go away.
//!
//! The input is the generator body the emitter already wrote. It is parsed
//! (oxc) and rewritten by splicing: code without `yield` is copied as it is
//! (renaming only the hoisted variables), and only the control structure
//! around the `yield`s becomes states:
//!
//! * the bindings of the blocks that hold a `yield` move to the enclosing
//!   function (they must outlive each step), renamed when the name is taken;
//! * an expression with a `yield` is evaluated in order, the values computed
//!   before the `await` kept in temporaries unless nothing can change them;
//! * loops, `if`, `switch`, labels and `try`/`catch`/`finally` become states;
//!   an error (thrown in a step, or the error of an awaited future) goes to
//!   the state of the innermost handler, as in `dart2js` (`t$handler`), and
//!   `finally` continues to the states stacked in `t$next`.
//!
//! A `sync*` body becomes the same machine ([`lower_sync_star`]), which the
//! `_SyncStarIterator` of the runtime steps, as in `dart2js`: `yield` leaves the
//! value in the iterator and returns 1, `yield*` returns what `_yieldStar`
//! returns, the end of the body returns 0, and an error that leaves it goes to
//! `_datum` and returns 3.
//!
//! Whatever falls outside what this handles (another `yield*`, patterns in hoisted
//! declarations, a `yield` in a template, a captured loop variable that would
//! lose its per-iteration binding, …) keeps the generator: the lowering
//! refuses, it never guesses.

use oxc_ast::ast::{
    Argument, ArrayExpressionElement, AssignmentTarget, AssignmentTargetPattern, BindingPattern,
    Expression, ForStatementInit, ForStatementLeft, ObjectPropertyKind, PropertyKey,
    SimpleAssignmentTarget, Statement, VariableDeclaration,
};
use oxc_ast_visit::{Visit, walk};
use oxc_semantic::Scoping;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{AssignmentOperator, BinaryOperator, LogicalOperator, UnaryOperator};
use oxc_syntax::scope::ScopeFlags;
use oxc_syntax::symbol::SymbolId;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};
use std::ops::Range;

/// Why the generator stays (diagnostics: `DARTFORGE_JSPROD_ASYNC_MACHINE_DEBUG=1`).
type Refusal = &'static str;

/// The function that the machine steps for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `yield` is an `await`; the completer takes the result.
    Async,
    /// The iterator `t$it` takes the values.
    SyncStar,
}

impl Mode {
    /// The end of the body with the result `value` (a `sync*` has none).
    fn complete(self, value: &str) -> String {
        match self {
            Mode::Async => format!("return async._asyncReturn({value}, t$completer);"),
            Mode::SyncStar => "return 0;".into(),
        }
    }

    /// The end of the body with an error that nothing in it catches.
    fn fail(self, error: &str) -> String {
        match self {
            Mode::Async => deliver(&format!("async._asyncRethrow({error}, t$completer)")),
            Mode::SyncStar => format!("return t$it[_datum] = {error}, 3;"),
        }
    }
}

/// The statement that runs `call`, which gives to a future or to a stream the error that
/// ends a function, or to a stream its end. The mark tells the loop of
/// `_wrapJsFunctionForAsync` (`sdk_patches`) that an error of `call` itself goes to the
/// caller. `call` cannot set it: there may be no stack to enter it.
pub(crate) fn deliver(call: &str) -> String {
    format!("try {{ return {call}; }} catch (t$x) {{ async._undelivered = true; throw t$x; }}")
}

/// What a step does first with an error. The loop sets the mark before it calls the step
/// with one: an error that comes back with the mark did not enter the step, for lack of
/// stack, and goes to the caller too.
pub(crate) const TAKEN: &str = "async._undelivered = false;";

/// The text that replaces the generator, from the completer to the
/// `_asyncStartSync` (the caller writes the head and the prologue).
///
/// The variables are `var`, as in dart2js: the engine tests, at each use of a
/// `let` of an outer function, that it is initialized.
///
/// `user_futures`: each `await` hands over the completer, which only the `await` of
/// a future written by the program reads (`_awaitUserFuture`, `sdk_patches`).
pub(crate) fn lower_async(
    body: &str,
    rti: &str,
    outer_text: &str,
    mutable_free: &HashSet<String>,
    user_futures: bool,
    is_class: &dyn Fn(&str, &str) -> bool,
) -> Result<String, Refusal> {
    let Machine { vars, steps, .. } = lower(
        Mode::Async,
        body,
        outer_text,
        mutable_free,
        user_futures,
        is_class,
    )?;
    Ok(format!(
        "var t$completer = async._makeAsyncAwaitCompleter({rti}), {vars};\n\
var t$body = async._wrapJsFunctionForAsync((t$code, t$res) => {{\n{steps}}});\n\
return async._asyncStartSync(t$body, t$completer);\n"
    ))
}

/// The text that replaces the generator of a `sync*` body: the variables of an
/// iterator and the function that the iterator steps. The caller runs it once
/// for each iterator, in an arrow that declares the `copies` of parameters that
/// `body` starts from.
///
/// V8 keeps the variables of a function with one or two of them for its closures
/// in cells (`--function-context-cells`, `Scope::AllocateVariablesRecursively`),
/// and a step that writes them was a half slower. A block never has cells.
pub(crate) fn lower_sync_star(
    body: &str,
    copies: usize,
    outer_text: &str,
    mutable_free: &HashSet<String>,
    is_class: &dyn Fn(&str, &str) -> bool,
) -> Result<String, Refusal> {
    let Machine { vars, count, steps } = lower(
        Mode::SyncStar,
        body,
        outer_text,
        mutable_free,
        false,
        is_class,
    )?;
    let (open, kind, close) = if count + copies > 2 {
        ("", "var", "")
    } else {
        ("{\n", "let", "}\n")
    };
    Ok(format!(
        "{open}{kind} {vars};\nreturn (t$it, t$code, t$res) => {{\n{steps}}};\n{close}"
    ))
}

/// The machine of a generator body.
struct Machine {
    /// The declarators of its variables, and how many of them the minifier keeps:
    /// it takes away the ones that the steps of a `sync*` only write. The steps of
    /// an `async` do not need the number.
    vars: String,
    count: usize,
    /// The statements of the function that runs a step (`t$code` is 1 when `t$res`
    /// is an error).
    steps: String,
}

fn lower(
    mode: Mode,
    body: &str,
    outer_text: &str,
    mutable_free: &HashSet<String>,
    user_futures: bool,
    is_class: &dyn Fn(&str, &str) -> bool,
) -> Result<Machine, Refusal> {
    let src = format!("(function*() {{\n{body}}})");
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, &src, oxc_span::SourceType::cjs()).parse();
    if !parsed.diagnostics.is_empty() {
        return Err("parse");
    }
    let Some(Statement::ExpressionStatement(es)) = parsed.program.body.first() else {
        return Err("shape");
    };
    let mut callee = &es.expression;
    while let Expression::ParenthesizedExpression(p) = callee {
        callee = &p.expression;
    }
    let Expression::FunctionExpression(f) = callee else {
        return Err("shape");
    };
    let Some(fbody) = &f.body else {
        return Err("shape");
    };
    let semantic = oxc_semantic::SemanticBuilder::new()
        .build(&parsed.program)
        .semantic;
    let scoping = semantic.scoping();

    let mut facts = Facts {
        scoping,
        depth: 0,
        functions: 0,
        yields: Vec::new(),
        captured: HashSet::default(),
        free_written: HashSet::default(),
        names: HashSet::default(),
        refusal: None,
    };
    for s in &fbody.statements {
        facts.visit_statement(s);
    }
    if let Some(r) = facts.refusal {
        return Err(r);
    }
    facts.yields.sort_unstable();
    let mut used_names = facts.names;
    let outer_words: HashSet<String> = words(outer_text).map(str::to_string).collect();
    used_names.extend(outer_words.iter().cloned());

    let mut lw = Lower {
        mode,
        src: &src,
        scoping,
        stmts: &fbody.statements,
        numbers: None,
        yields: facts.yields,
        captured: facts.captured,
        free_written: facts.free_written,
        mutable_free,
        is_class,
        renames: HashMap::default(),
        hoisted: Vec::new(),
        hoisted_syms: HashSet::default(),
        used_names,
        outer_words,
        out: String::new(),
        states: 0,
        pending_goto: None,
        reachable: true,
        uses_loop: false,
        uses_label: false,
        has_try: false,
        uses_next: false,
        ret_state: None,
        handler: 0,
        top_handler: 0,
        finallies: Vec::new(),
        targets: Vec::new(),
        targets_floor: 0,
        in_finally_body: 0,
        pending_labels: Vec::new(),
        temp_pool: Vec::new(),
        temps_taken: Vec::new(),
        loop_depth: 0,
        inline_returns: Vec::new(),
        catch_starts: Vec::new(),
        user_futures,
        finally_starts: Vec::new(),
        yield_states: HashMap::default(),
        region: None,
        guards: false,
    };
    // Bindings of the blocks that need states, with their renames, before
    // anything is rendered (a closure may name a binding declared later).
    lw.has_try = lw.plan(&fbody.statements, 0)?;
    lw.catch_starts.sort_unstable();
    lw.finally_starts.sort_unstable();
    if lw.has_try {
        lw.top_handler = lw.state();
        lw.handler = lw.top_handler;
    }
    lw.out.push_str("case 0:\n");
    lw.list(&fbody.statements)?;
    if lw.reachable {
        lw.emit(&mode.complete("void 0"));
        lw.reachable = false;
    }
    lw.flush();
    if let Some(r) = lw.ret_state {
        lw.out
            .push_str(&format!("case {r}:\n{}\n", mode.complete("t$ret")));
    }
    if lw.has_try {
        lw.out.push_str(&format!(
            "case {}:\n{}\n",
            lw.top_handler,
            mode.fail("t$err")
        ));
    }

    let mut vars = vec!["t$goto = 0".to_string()];
    if lw.has_try {
        vars.push(format!("t$handler = {}", lw.top_handler));
        vars.push("t$err".into());
    }
    if lw.uses_next {
        vars.push("t$next = []".into());
    }
    if lw.ret_state.is_some() && mode == Mode::Async {
        vars.push("t$ret".into());
    }
    let only_written = match mode {
        Mode::Async => 0,
        Mode::SyncStar => (lw.hoisted.iter())
            .filter(|name| !reads(&lw.out, name))
            .count(),
    };
    vars.append(&mut lw.hoisted);
    let taken = match mode {
        Mode::Async => format!("{TAKEN} "),
        Mode::SyncStar => String::new(),
    };
    let mut before = if lw.has_try {
        format!("if (t$code === 1) {{ {taken}t$err = t$res; t$goto = t$handler; }}\n")
    } else if mode == Mode::Async {
        format!("if (t$code === 1) {{ {taken}{} }}\n", mode.fail("t$res"))
    } else {
        format!("if (t$code === 1) {}\n", mode.fail("t$res"))
    };
    if lw.guards {
        // A step inside a region would read what the iterator had before it: the
        // body refuses it, as the generator does.
        vars.push("t$busy = false".into());
        let again = mode.fail("new globalThis.TypeError(\"Generator is already running\")");
        before.push_str(&format!("if (t$busy) {again}\n"));
    }
    let dispatch = match (lw.uses_label, lw.uses_loop) {
        (true, _) => "t$sm: while (true) switch (t$goto) {\n",
        (false, true) => "while (true) switch (t$goto) {\n",
        (false, false) => "switch (t$goto) {\n",
    };
    Ok(Machine {
        vars: vars.join(", "),
        count: vars.len() - only_written,
        steps: format!("{before}{dispatch}{}}}\n", lw.out),
    })
}

/// The variables of `stmts` that hold only numbers of JavaScript, and nothing
/// else, from their declaration on. Each of their writes proves it, from the ones
/// that are numbers already: the greatest set that holds, looked for a few times.
/// A `BigInt` of a JavaScript library is not one, and no operator mixes the two.
fn numbers(
    stmts: &[Statement<'_>],
    scoping: &Scoping,
    captured: &HashSet<SymbolId>,
) -> HashSet<SymbolId> {
    let mut numbers: HashSet<SymbolId> = (scoping.symbol_ids())
        .filter(|s| !captured.contains(s))
        .collect();
    for _ in 0..8 {
        let before = numbers.len();
        let mut writes = NumberWrites { scoping, numbers };
        stmts.iter().for_each(|s| writes.visit_statement(s));
        numbers = writes.numbers;
        if numbers.len() == before {
            return numbers;
        }
    }
    HashSet::default()
}

/// The iterable of `yield async._IterationMarker.yieldStar(iterable)`, which is
/// how the emitter writes the `yield*` of a `sync*`. Its `async` is the library
/// of the SDK: a class of the program with the same names is a member of `L$…`.
fn yield_star<'b, 'a>(e: &'b Expression<'a>, scoping: &Scoping) -> Option<&'b Expression<'a>> {
    let Expression::CallExpression(c) = e else {
        return None;
    };
    let Expression::StaticMemberExpression(m) = &c.callee else {
        return None;
    };
    let Expression::StaticMemberExpression(marker) = &m.object else {
        return None;
    };
    let Expression::Identifier(library) = &marker.object else {
        return None;
    };
    let bound = library
        .reference_id
        .get()
        .is_none_or(|r| scoping.get_reference(r).symbol_id().is_some());
    if m.property.name != "yieldStar"
        || marker.property.name != "_IterationMarker"
        || library.name != "async"
        || bound
    {
        return None;
    }
    match c.arguments.as_slice() {
        [a] => a.as_expression(),
        _ => None,
    }
}

/// The body of the emitter's IIFE in a generator,
/// `yield* (function*() {…}).call(this)` (`FnEmitter::iife`).
fn inline_iife<'b, 'a>(e: &'b Expression<'a>) -> Option<&'b oxc_ast::ast::FunctionBody<'a>> {
    let Expression::CallExpression(c) = e else {
        return None;
    };
    let Expression::StaticMemberExpression(m) = &c.callee else {
        return None;
    };
    if m.property.name != "call" || !matches!(c.arguments.as_slice(), [Argument::ThisExpression(_)])
    {
        return None;
    }
    let mut f = &m.object;
    while let Expression::ParenthesizedExpression(p) = f {
        f = &p.expression;
    }
    match f {
        Expression::FunctionExpression(f)
            if f.generator && f.params.items.is_empty() && f.params.rest.is_none() =>
        {
            f.body.as_deref()
        }
        _ => None,
    }
}

/// The body of the emitter's IIFE that has no `yield`, `(() => {…})()`
/// (`FnEmitter::iife`): it runs there and does not outlive the step.
fn arrow_iife<'b, 'a>(
    c: &'b oxc_ast::ast::CallExpression<'a>,
) -> Option<&'b oxc_ast::ast::ArrowFunctionBody<'a>> {
    let mut f = &c.callee;
    while let Expression::ParenthesizedExpression(p) = f {
        f = &p.expression;
    }
    match f {
        Expression::ArrowFunctionExpression(f)
            if !f.r#async
                && c.arguments.is_empty()
                && f.params.items.is_empty()
                && f.params.rest.is_none() =>
        {
            Some(&f.body)
        }
        _ => None,
    }
}

/// The identifier-like words of a text (names the hoisted variables must not
/// take: the parameters and the prologue).
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$'))
        .filter(|w| !w.is_empty())
}

/// Whether `text` has `name` anywhere but to the left of a ` = `. A property or a
/// piece of a string with that name counts too.
fn reads(text: &str, name: &str) -> bool {
    let in_word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
    text.match_indices(name).any(|(at, _)| {
        let rest = &text[at + name.len()..];
        !text[..at].ends_with(in_word) && !rest.starts_with(in_word) && !rest.starts_with(" = ")
    })
}

/// What the lowering needs to know before it starts.
struct Facts<'s> {
    scoping: &'s Scoping,
    /// Nesting of functions and classes (0: the generator body and the arrows
    /// that run where they are).
    depth: u32,
    /// Nesting of what has an `arguments` of its own.
    functions: u32,
    /// Start of each `yield` of the generator itself.
    yields: Vec<u32>,
    /// Bindings named from a nested function or class.
    captured: HashSet<SymbolId>,
    /// Free names the body assigns.
    free_written: HashSet<String>,
    /// Every name the body declares or cites.
    names: HashSet<String>,
    refusal: Option<Refusal>,
}

impl<'a> Visit<'a> for Facts<'_> {
    fn visit_call_expression(&mut self, it: &oxc_ast::ast::CallExpression<'a>) {
        match arrow_iife(it) {
            Some(body) => self.visit_arrow_function_body(body),
            None => walk::walk_call_expression(self, it),
        }
    }
    fn visit_function(&mut self, it: &oxc_ast::ast::Function<'a>, flags: ScopeFlags) {
        self.depth += 1;
        self.functions += 1;
        walk::walk_function(self, it, flags);
        self.functions -= 1;
        self.depth -= 1;
    }
    fn visit_arrow_function_expression(&mut self, it: &oxc_ast::ast::ArrowFunctionExpression<'a>) {
        self.depth += 1;
        walk::walk_arrow_function_expression(self, it);
        self.depth -= 1;
    }
    fn visit_class(&mut self, it: &oxc_ast::ast::Class<'a>) {
        self.depth += 1;
        walk::walk_class(self, it);
        self.depth -= 1;
    }
    fn visit_yield_expression(&mut self, it: &oxc_ast::ast::YieldExpression<'a>) {
        if self.depth == 0 {
            self.yields.push(it.span.start);
            if it.delegate {
                // The emitter's IIFE in a generator: its body is part of
                // this one (its `yield`s are this function's `await`s).
                match it.argument.as_ref().and_then(inline_iife) {
                    Some(body) => {
                        for s in &body.statements {
                            self.visit_statement(s);
                        }
                    }
                    None => self.refusal = Some("yield*"),
                }
                return;
            }
        }
        walk::walk_yield_expression(self, it);
    }
    fn visit_new_target(&mut self, _it: &oxc_ast::ast::NewTarget) {
        self.refusal = Some("new.target");
    }
    fn visit_identifier_reference(&mut self, it: &oxc_ast::ast::IdentifierReference<'a>) {
        self.names.insert(it.name.to_string());
        if let Some(r) = it.reference_id.get() {
            let reference = self.scoping.get_reference(r);
            match reference.symbol_id() {
                Some(sym) if self.depth > 0 => {
                    self.captured.insert(sym);
                }
                Some(_) => {}
                // The step would read its own.
                None if self.functions == 0 && it.name == "arguments" => {
                    self.refusal = Some("arguments");
                }
                None if reference.is_write() => {
                    self.free_written.insert(it.name.to_string());
                }
                None => {}
            }
        }
    }
    fn visit_binding_identifier(&mut self, it: &oxc_ast::ast::BindingIdentifier<'a>) {
        self.names.insert(it.name.to_string());
    }
}

/// A `break`/`continue` target of the states.
struct Target {
    labels: Vec<String>,
    /// Unlabeled `break` reaches it (a loop or a `switch`).
    breakable: bool,
    brk: u32,
    cont: Option<u32>,
    /// `finallies.len()` where the target is.
    fdepth: usize,
}

struct Lower<'s> {
    mode: Mode,
    src: &'s str,
    scoping: &'s Scoping,
    /// The body, and its [`numbers`] once a region needs them.
    stmts: &'s [Statement<'s>],
    numbers: Option<HashSet<SymbolId>>,
    yields: Vec<u32>,
    captured: HashSet<SymbolId>,
    free_written: HashSet<String>,
    mutable_free: &'s HashSet<String>,
    /// Whether a member of a library, by the names of the two, is a class.
    is_class: &'s dyn Fn(&str, &str) -> bool,
    renames: HashMap<SymbolId, String>,
    /// Hoisted names (bindings and temporaries), in order.
    hoisted: Vec<String>,
    hoisted_syms: HashSet<SymbolId>,
    used_names: HashSet<String>,
    /// Names of the enclosing function's head and prologue.
    outer_words: HashSet<String>,
    /// The `case`s.
    out: String,
    states: u32,
    pending_goto: Option<u32>,
    reachable: bool,
    uses_loop: bool,
    uses_label: bool,
    has_try: bool,
    uses_next: bool,
    ret_state: Option<u32>,
    /// The state errors go to here.
    handler: u32,
    top_handler: u32,
    /// The `finally` states of the enclosing `try`s, innermost last.
    finallies: Vec<u32>,
    targets: Vec<Target>,
    /// Jumps from a `finally` body must stay inside it (`t$next` would keep
    /// a stale continuation).
    targets_floor: usize,
    in_finally_body: u32,
    pending_labels: Vec<String>,
    temp_pool: Vec<String>,
    temps_taken: Vec<String>,
    loop_depth: u32,
    /// The inlined IIFEs being lowered, innermost last: their `return`.
    inline_returns: Vec<InlineReturn>,
    /// Starts of the `try`s without a `finally` that need states, sorted.
    catch_starts: Vec<u32>,
    /// [`lower_async`].
    user_futures: bool,
    /// The ones with a `finally`.
    finally_starts: Vec<u32>,
    /// The state that follows each `yield` of a `sync*`, by its start: a loop
    /// written twice ([`Lower::native_loop`]) has one for both.
    yield_states: HashMap<u32, u32>,
    /// The [`Region`] being written.
    region: Option<Region>,
    /// Some region may run code of the program (`t$busy`).
    guards: bool,
}

/// Statements of a `sync*` with loops that compute, which keep the hoisted
/// variables of those loops in variables of their own.
struct Region {
    /// The ones it writes: the name that the steps share, and its own.
    written: Vec<(String, String)>,
    /// It may run code of the program.
    guarded: bool,
}

/// What a [`Region`] needs to know about its statements.
struct Loops {
    /// The hoisted variables that the loops name.
    names: Vec<LoopName>,
    /// [`Region::guarded`].
    code: bool,
}

struct LoopName {
    sym: SymbolId,
    /// The region writes it.
    written: bool,
    /// The region declares it: what the iterator has is of another turn.
    declared: bool,
}

/// Where the `return` of an inlined IIFE goes.
struct InlineReturn {
    result: String,
    end: u32,
    fdepth: usize,
    finally_level: u32,
}

impl Lower<'_> {
    fn text(&self, span: Span) -> &str {
        &self.src[span.start as usize..span.end as usize]
    }

    fn has_yield(&self, span: Span) -> bool {
        starts_in(&self.yields, span)
    }

    fn state(&mut self) -> u32 {
        self.states += 1;
        self.states
    }

    fn fresh(&mut self, base: &str) -> String {
        let mut n = 1;
        loop {
            let name = format!("{base}${n}");
            if self.used_names.insert(name.clone()) {
                return name;
            }
            n += 1;
        }
    }

    fn temp(&mut self) -> String {
        let t = self.temp_pool.pop().unwrap_or_else(|| {
            let t = self.fresh("t$t");
            self.hoisted.push(t.clone());
            t
        });
        self.temps_taken.push(t.clone());
        t
    }

    fn release_temps(&mut self) {
        self.temp_pool.append(&mut self.temps_taken);
    }

    /// A temporary of its own (never returned to the pool).
    fn own_temp(&mut self, base: &str) -> String {
        let t = self.fresh(base);
        self.hoisted.push(t.clone());
        t
    }

    // ---------------------------------------------------------------- plan

    /// Hoists the bindings of the statement lists that need states. Returns
    /// whether some `try` needs states.
    fn plan(&mut self, stmts: &[Statement<'_>], loops: u32) -> Result<bool, Refusal> {
        let mut has_try = false;
        for s in stmts {
            has_try |= self.plan_stmt(s, loops)?;
        }
        Ok(has_try)
    }

    fn hoist(&mut self, pattern: &BindingPattern<'_>, loops: u32) -> Result<(), Refusal> {
        let BindingPattern::BindingIdentifier(id) = pattern else {
            return Err("pattern declaration");
        };
        let Some(sym) = id.symbol_id.get() else {
            return Err("unbound declaration");
        };
        if self.hoisted_syms.contains(&sym) {
            return Ok(());
        }
        if loops > 0 && self.captured.contains(&sym) {
            return Err("captured loop binding");
        }
        let name = id.name.as_str();
        // The name stays when no other binding or free name uses it.
        let clash = self
            .scoping
            .symbol_ids()
            .any(|o| o != sym && self.scoping.symbol_name(o) == name)
            || self.scoping.root_unresolved_references().contains_key(name)
            || self.hoisted.iter().any(|h| h == name);
        let js = if clash || self.outer_words.contains(name) {
            let n = self.fresh(name);
            self.renames.insert(sym, n.clone());
            n
        } else {
            name.to_string()
        };
        if self.hoisted_syms.insert(sym) {
            self.hoisted.push(js);
        }
        Ok(())
    }

    fn plan_decl(&mut self, d: &VariableDeclaration<'_>, loops: u32) -> Result<(), Refusal> {
        for v in &d.declarations {
            self.hoist(&v.id, loops)?;
        }
        Ok(())
    }

    /// The IIFEs inlined in expressions: their bindings are hoisted too.
    fn plan_exprs(
        &mut self,
        exprs: &[Option<&Expression<'_>>],
        loops: u32,
    ) -> Result<bool, Refusal> {
        let mut v = PlanIife {
            lw: self,
            loops,
            depth: 0,
            has_try: false,
            refusal: None,
        };
        for e in exprs.iter().flatten() {
            v.visit_expression(e);
        }
        let has_try = v.has_try;
        match v.refusal {
            Some(r) => Err(r),
            None => Ok(has_try),
        }
    }

    fn plan_stmt(&mut self, s: &Statement<'_>, loops: u32) -> Result<bool, Refusal> {
        if let Statement::VariableDeclaration(d) = s {
            self.plan_decl(d, loops)?;
            if !self.has_yield(d.span) {
                return Ok(false);
            }
            let inits: Vec<Option<&Expression<'_>>> =
                d.declarations.iter().map(|v| v.init.as_ref()).collect();
            return self.plan_exprs(&inits, loops);
        }
        if let Statement::FunctionDeclaration(_) | Statement::ClassDeclaration(_) = s {
            return Err("declaration in a block with states");
        }
        if !self.has_yield(s.span()) {
            return Ok(false);
        }
        let exprs: Vec<Option<&Expression<'_>>> = match s {
            Statement::ExpressionStatement(e) => vec![Some(&e.expression)],
            Statement::ReturnStatement(r) => vec![r.argument.as_ref()],
            Statement::ThrowStatement(t) => vec![Some(&t.argument)],
            Statement::IfStatement(i) => vec![Some(&i.test)],
            Statement::WhileStatement(w) => vec![Some(&w.test)],
            Statement::DoWhileStatement(w) => vec![Some(&w.test)],
            Statement::ForStatement(f) => {
                let mut exprs = vec![f.test.as_ref(), f.update.as_ref()];
                match &f.init {
                    Some(ForStatementInit::VariableDeclaration(d)) => {
                        exprs.extend(d.declarations.iter().map(|v| v.init.as_ref()));
                    }
                    Some(init) => exprs.push(init.as_expression()),
                    None => {}
                }
                exprs
            }
            Statement::ForOfStatement(f) => vec![Some(&f.right)],
            Statement::SwitchStatement(sw) => vec![Some(&sw.discriminant)],
            _ => Vec::new(),
        };
        let loops_in = match s {
            Statement::WhileStatement(_)
            | Statement::DoWhileStatement(_)
            | Statement::ForStatement(_) => loops + 1,
            _ => loops,
        };
        let in_exprs = self.plan_exprs(&exprs, loops_in)?;
        // Both are visited whatever the other finds.
        let in_body = match s {
            Statement::BlockStatement(b) => self.plan(&b.body, loops)?,
            Statement::IfStatement(i) => {
                let a = self.plan_stmt(&i.consequent, loops)?;
                let b = match &i.alternate {
                    Some(e) => self.plan_stmt(e, loops)?,
                    None => false,
                };
                a || b
            }
            Statement::WhileStatement(w) => self.plan_stmt(&w.body, loops + 1)?,
            Statement::DoWhileStatement(w) => self.plan_stmt(&w.body, loops + 1)?,
            Statement::ForStatement(f) => {
                if let Some(ForStatementInit::VariableDeclaration(d)) = &f.init {
                    self.plan_decl(d, loops + 1)?;
                }
                self.plan_stmt(&f.body, loops + 1)?
            }
            Statement::ForOfStatement(f) => {
                if f.r#await {
                    return Err("for await");
                }
                if let ForStatementLeft::VariableDeclaration(d) = &f.left {
                    self.plan_decl(d, loops + 1)?;
                }
                self.plan_stmt(&f.body, loops + 1)?
            }
            Statement::LabeledStatement(l) => self.plan_stmt(&l.body, loops)?,
            Statement::SwitchStatement(sw) => {
                let mut t = false;
                for c in &sw.cases {
                    t |= self.plan(&c.consequent, loops)?;
                }
                t
            }
            Statement::TryStatement(t) => {
                match t.finalizer {
                    Some(_) => self.finally_starts.push(t.span.start),
                    None => self.catch_starts.push(t.span.start),
                }
                self.plan(&t.block.body, loops)?;
                if let Some(h) = &t.handler {
                    if let Some(p) = &h.param {
                        self.hoist(&p.pattern, loops)?;
                    }
                    self.plan(&h.body.body, loops)?;
                }
                if let Some(f) = &t.finalizer {
                    self.plan(&f.body, loops)?;
                }
                true
            }
            Statement::ExpressionStatement(_)
            | Statement::ReturnStatement(_)
            | Statement::ThrowStatement(_) => false,
            _ => return Err("statement kind"),
        };
        Ok(in_exprs || in_body)
    }

    // ------------------------------------------------------------ emission

    fn flush(&mut self) {
        if let Some(s) = self.pending_goto.take() {
            self.out.push_str(&format!("t$goto = {s}; break;\n"));
            self.uses_loop = true;
        }
    }

    fn emit(&mut self, text: &str) {
        if !self.reachable {
            return;
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn label(&mut self, s: u32) {
        if self.pending_goto == Some(s) {
            self.pending_goto = None;
        } else {
            self.flush();
        }
        self.out.push_str(&format!("case {s}:\n"));
        self.reachable = true;
    }

    fn goto(&mut self, s: u32) {
        if self.reachable {
            self.pending_goto = Some(s);
            self.reachable = false;
        }
    }

    /// `if (cond) goto s;`
    fn goto_if(&mut self, cond: &str, s: u32) {
        self.uses_loop = true;
        self.emit(&format!("if ({cond}) {{ t$goto = {s}; break; }}"));
    }

    /// Text of a jump to `state` at `fdepth`, through the `finally`s in
    /// between. `verbatim`: from copied code (inside loops or `switch`es of
    /// its own, where `break` does not reach the dispatch).
    fn jump_text(&mut self, state: u32, fdepth: usize, verbatim: bool) -> String {
        let crossing: Vec<u32> = self.finallies[fdepth..].to_vec();
        let (first, then) = match crossing.split_last() {
            None => (state, String::new()),
            Some((&inner, outer)) => {
                self.uses_next = true;
                let mut pushed = vec![state.to_string()];
                pushed.extend(outer.iter().map(u32::to_string));
                (inner, format!("t$next.push({}); ", pushed.join(", ")))
            }
        };
        let save = self.save();
        self.uses_loop = true;
        if verbatim {
            self.uses_label = true;
            format!("{then}{save}t$goto = {first}; continue t$sm;")
        } else {
            format!("{then}{save}t$goto = {first}; break;")
        }
    }

    fn ret_state(&mut self) -> u32 {
        match self.ret_state {
            Some(s) => s,
            None => {
                let s = self.state();
                self.ret_state = Some(s);
                s
            }
        }
    }

    /// Resolves a `break`/`continue` to the states' targets.
    fn resolve(&self, label: Option<&str>, is_continue: bool) -> Result<(u32, usize), Refusal> {
        let found = self
            .targets
            .iter()
            .enumerate()
            .rev()
            .find(|(_, t)| match label {
                Some(l) => t.labels.iter().any(|x| x == l) && (!is_continue || t.cont.is_some()),
                None if is_continue => t.cont.is_some(),
                None => t.breakable,
            });
        let Some((i, t)) = found else {
            return Err("jump target");
        };
        if i < self.targets_floor {
            return Err("jump out of finally");
        }
        Ok((
            if is_continue {
                t.cont.unwrap_or(t.brk)
            } else {
                t.brk
            },
            t.fdepth,
        ))
    }

    /// The `return` of a value already evaluated (`value`: an expression).
    /// `local_finally`: from copied code inside a JavaScript `try … finally`
    /// of its own, which must run before the completion. `local_catch`: inside a
    /// `try … catch` of its own, which has the errors of the value and not those of
    /// the completion.
    fn return_text(
        &mut self,
        value: &str,
        verbatim: bool,
        local_finally: bool,
        local_catch: bool,
    ) -> Result<String, Refusal> {
        let (state, fdepth, assign) = match self.inline_returns.last() {
            Some(ir) => {
                if self.in_finally_body > ir.finally_level {
                    return Err("return in finally");
                }
                (ir.end, ir.fdepth, format!("{} = {value};", ir.result))
            }
            None => {
                if self.in_finally_body > 0 {
                    return Err("return in finally");
                }
                // Without a completer to call, a JavaScript `finally` around
                // it already runs first.
                let sync = self.mode == Mode::SyncStar;
                if self.finallies.is_empty() && (sync || !(local_finally || local_catch)) {
                    return Ok(self.mode.complete(value));
                }
                let assign = if sync {
                    String::new()
                } else {
                    format!("t$ret = {value};")
                };
                (self.ret_state(), 0, assign)
            }
        };
        if local_finally && self.finallies.len() > fdepth {
            return Err("return through two finallies");
        }
        let jump = self.jump_text(state, fdepth, verbatim);
        Ok(format!("{assign} {jump}"))
    }

    // -------------------------------------------------------------- render

    /// Copies a part without `yield`, renaming the hoisted bindings and
    /// rewriting the `return`s and the jumps that leave it.
    fn render(
        &mut self,
        span: Span,
        node: &dyn Fn(&mut Render<'_, '_>),
    ) -> Result<String, Refusal> {
        self.render_in(span, None, node)
    }

    /// [`Self::render`] inside a [`Self::native_loop`] with these labels: each
    /// `yield` ends the step, and the declarations of its blocks are hoisted.
    fn render_in(
        &mut self,
        span: Span,
        native_loop: Option<&[String]>,
        node: &dyn Fn(&mut Render<'_, '_>),
    ) -> Result<String, Refusal> {
        let mut r = Render {
            lw: self,
            edits: Vec::new(),
            depth: 0,
            loops: u32::from(native_loop.is_some()),
            switches: 0,
            labels: native_loop.unwrap_or_default().to_vec(),
            local_finally: 0,
            local_catch: 0,
            steps: native_loop.is_some(),
            refusal: None,
        };
        node(&mut r);
        r.text(span)
    }

    fn render_expr(&mut self, e: &Expression<'_>) -> Result<String, Refusal> {
        self.render(e.span(), &|r| r.visit_expression(e))
    }

    fn render_stmt(&mut self, s: &Statement<'_>) -> Result<String, Refusal> {
        self.render(s.span(), &|r| r.visit_statement(s))
    }

    // ---------------------------------------------------- loops of a `sync*`

    /// The text that ends a step with the value of a `yield` or `yield*`, and the
    /// state that goes on from it.
    fn yield_step(
        &mut self,
        y: &oxc_ast::ast::YieldExpression<'_>,
    ) -> Result<(String, u32), Refusal> {
        let value = y.argument.as_ref().ok_or("yield without a value")?;
        let k = match self.yield_states.get(&y.span.start) {
            Some(&k) => k,
            None => {
                let k = self.state();
                self.yield_states.insert(y.span.start, k);
                k
            }
        };
        let text = match yield_star(value, self.scoping) {
            // As in dart2js, the iterable is evaluated before the step ends: a
            // body that steps its own iterator there comes back to this `yield*`.
            Some(iterable) => {
                let simple = matches!(iterable, Expression::Identifier(_));
                let text = self.expr(iterable)?;
                let save = self.save();
                if simple {
                    format!("t$goto = {k}; {save}return t$it[_yieldStar]({text});")
                } else {
                    format!("t$res = {text};\nt$goto = {k}; {save}return t$it[_yieldStar](t$res);")
                }
            }
            None => {
                let text = self.expr(value)?;
                let save = self.save();
                let effects = Effects::of_expression(value);
                if save.is_empty() || !effects.code && !effects.writes {
                    format!("t$goto = {k}; {save}return t$it[_current] = {text}, 1;")
                } else {
                    // The value may still write a variable of the region, and the
                    // code that it runs may step this iterator.
                    format!(
                        "t$res = {text};\nt$goto = {k}; {save}return t$it[_current] = t$res, 1;"
                    )
                }
            }
        };
        Ok((text, k))
    }

    /// The end of a region, or a way out of it, gives its variables back to the
    /// iterator. From there on the body may be entered again: nothing of the region
    /// is read after it.
    fn save(&self) -> String {
        let Some(region) = &self.region else {
            return String::new();
        };
        let mut text = String::new();
        if region.guarded {
            text.push_str("t$busy = false; ");
        }
        for (shared, own) in &region.written {
            text.push_str(&format!("{shared} = {own}; "));
        }
        text
    }

    /// Where the loops of `stmts`, statements without a `yield`, are: from what is
    /// set just before the first to the last. With `hoisted`, the declarations of
    /// `stmts` are; without it, one of them ends the range, whose block would hide it.
    fn loops_in(&self, stmts: &[Statement<'_>], hoisted: bool) -> Option<(Range<usize>, Loops)> {
        if self.mode != Mode::SyncStar || self.region.is_some() {
            return None;
        }
        let declares = |s: &Statement<'_>| !hoisted && s.is_declaration();
        let mut start = stmts.iter().position(is_loop)?;
        let stop = (stmts[start..].iter().position(declares)).map_or(stmts.len(), |n| start + n);
        let end = 1 + stmts[..stop].iter().rposition(is_loop)?;
        // The engine knows the type of a variable that it sees set.
        while start > 0
            && !declares(&stmts[start - 1])
            && !Effects::of(&stmts[start - 1..start]).code
        {
            start -= 1;
        }
        Some((start..end, self.loops(&stmts[start..end])))
    }

    fn loops(&self, stmts: &[Statement<'_>]) -> Loops {
        let mut named = Named {
            scoping: self.scoping,
            syms: HashSet::default(),
            written: HashSet::default(),
            declared: HashSet::default(),
        };
        let others = stmts.iter().filter(|s| !is_loop(s));
        others.for_each(|s| named.visit_statement(s));
        named.syms.clear();
        let loops = stmts.iter().filter(|s| is_loop(s));
        loops.for_each(|s| named.visit_statement(s));
        // A closure shares the variable itself.
        let mut names: Vec<LoopName> = (named.syms.iter())
            .filter(|s| self.hoisted_syms.contains(s) && !self.captured.contains(s))
            .map(|s| LoopName {
                sym: *s,
                written: named.written.contains(s),
                declared: named.declared.contains(s),
            })
            .collect();
        names.sort_unstable_by_key(|n| n.sym);
        Loops {
            names,
            code: Effects::of(stmts).code,
        }
    }

    /// The text of a [`Region`]. The variables of the iterator are shared with the
    /// next step, and the engine reads and writes each one in memory: a loop that
    /// computes was up to twice as slow as in a generator, which keeps them in
    /// registers. Here they are variables of the block around the loops, read when
    /// it starts and written when it ends, so that the other steps pay nothing.
    ///
    /// The engine does not know the type of what it reads there, and a loop that
    /// adds to it tests the sum in every turn: `- 0`, which changes no number,
    /// tells it.
    fn in_region(
        &mut self,
        loops: &Loops,
        write: impl FnOnce(&mut Self) -> Result<String, Refusal>,
    ) -> Result<String, Refusal> {
        if loops.names.is_empty() {
            return write(self);
        }
        let numbers = (self.numbers.take())
            .unwrap_or_else(|| numbers(self.stmts, self.scoping, &self.captured));
        let mut set = Vec::new();
        let mut written = Vec::new();
        let mut renames = Vec::new();
        for &LoopName {
            sym,
            written: writes,
            declared,
        } in &loops.names
        {
            let name = self.scoping.symbol_name(sym);
            let own = self.fresh(name);
            let before = self.renames.insert(sym, own.clone());
            let shared = before.clone().unwrap_or_else(|| name.to_string());
            renames.push((sym, before));
            set.push(if declared {
                own.clone()
            } else if numbers.contains(&sym) {
                format!("{own} = {shared} - 0")
            } else {
                format!("{own} = {shared}")
            });
            if writes {
                written.push((shared, own));
            }
        }
        self.numbers = Some(numbers);
        self.region = Some(Region {
            written,
            guarded: loops.code,
        });
        let text = write(self);
        let save = self.save();
        self.region = None;
        for (sym, before) in renames {
            match before {
                Some(name) => self.renames.insert(sym, name),
                None => self.renames.remove(&sym),
            };
        }
        let mut text = text?;
        let mut busy = "";
        if loops.code {
            self.guards = true;
            busy = "t$busy = true;\n";
            // A handler of the body reads what the region wrote before the error. A
            // way out gave the variables back already: the getter `iterator` of the
            // operand of a `yield*`, which runs after that, may step this iterator,
            // and throw.
            if self.has_try {
                let error = self.fresh("t$x");
                let inside = text.trim_end();
                text = format!(
                    "try {{\n{inside}\n}} catch ({error}) {{ if (t$busy) {{ {save}}} throw {error}; }}"
                );
            }
        }
        Ok(format!(
            "{{\n{busy}let {};\n{}\n{}\n}}",
            set.join(", "),
            text.trim_end(),
            save.trim_end()
        ))
    }

    /// Whether the loop `s`, which has a `yield`, may go round without one.
    fn turns_without_yield(&self, s: &Statement<'_>) -> bool {
        let body = match s {
            Statement::ForStatement(f) => &f.body,
            Statement::WhileStatement(w) => &w.body,
            Statement::DoWhileStatement(w) => &w.body,
            Statement::ForOfStatement(f) => &f.body,
            _ => return false,
        };
        let mut labels = InnerLabels {
            yields: &self.yields,
            found: Vec::new(),
        };
        labels.visit_statement(body);
        let mut turns = Turns {
            inner_labels: labels.found,
            again: false,
        };
        self.passes(body, &mut turns) || turns.again
    }

    /// Whether `s` may come to its end, without an error, and without a `yield`.
    /// `turns.again` is set when a jump that may start another turn is reached so.
    fn passes(&self, s: &Statement<'_>, turns: &mut Turns) -> bool {
        let all = |stmts: &[Statement<'_>], turns: &mut Turns| {
            stmts.iter().all(|s| self.passes(s, turns))
        };
        if self.has_yield(s.span()) {
            match s {
                Statement::ExpressionStatement(_) => return false,
                Statement::BlockStatement(b) => return all(&b.body, turns),
                Statement::IfStatement(i) => {
                    let then = self.passes(&i.consequent, turns);
                    let other = (i.alternate.as_ref()).is_none_or(|a| self.passes(a, turns));
                    return then || other;
                }
                Statement::TryStatement(t) => {
                    return all(&t.block.body, turns)
                        && (t.finalizer.as_ref()).is_none_or(|f| all(&f.body, turns));
                }
                _ => {}
            }
        }
        let mut jumps = Jumps {
            yields: &self.yields,
            own: &self.pending_labels,
            inner_labels: &turns.inner_labels,
            inner: 0,
            finallies: 0,
            found: false,
        };
        jumps.visit_statement(s);
        turns.again |= jumps.found;
        match s {
            Statement::ReturnStatement(_)
            | Statement::ThrowStatement(_)
            | Statement::ContinueStatement(_)
            | Statement::BreakStatement(_) => false,
            Statement::LabeledStatement(l) => self.passes(&l.body, turns),
            Statement::DoWhileStatement(w) => self.passes(&w.body, turns),
            _ => true,
        }
    }

    /// The loop `s` of a `sync*`, without the start of a `for`, as a loop of
    /// JavaScript, when it may go round without a `yield`: a turn through the
    /// states costs more than one of the generator. A `yield` in it ends the step;
    /// the states written after it only go on from there, and come back to the loop.
    fn native_loop(&mut self, s: &Statement<'_>) -> Result<Option<String>, Refusal> {
        if self.mode != Mode::SyncStar || !self.turns_without_yield(s) {
            return Ok(None);
        }
        let mut loops = self.loops(std::slice::from_ref(s));
        // The start of a `for` stays before the region.
        if let Statement::ForStatement(f) = s
            && let Some(ForStatementInit::VariableDeclaration(d)) = &f.init
        {
            let start: Vec<SymbolId> = (d.declarations.iter())
                .filter_map(|v| v.id.get_binding_identifier()?.symbol_id.get())
                .collect();
            for name in &mut loops.names {
                name.declared &= !start.contains(&name.sym);
            }
        }
        self.in_region(&loops, |lw| lw.native_loop_text(s))
            .map(Some)
    }

    fn native_loop_text(&mut self, s: &Statement<'_>) -> Result<String, Refusal> {
        let labels = self.pending_labels.clone();
        let mut text: String = labels.iter().map(|l| format!("{l}: ")).collect();
        let expr = |lw: &mut Self, e: &Expression<'_>| {
            lw.render_in(e.span(), Some(&labels), &|r| r.visit_expression(e))
        };
        match s {
            Statement::ForStatement(f) => {
                let test = f.test.as_ref().map(|t| expr(self, t)).transpose()?;
                let update = f.update.as_ref().map(|u| expr(self, u)).transpose()?;
                text.push_str(&format!(
                    "for (; {}; {}) ",
                    test.unwrap_or_default(),
                    update.unwrap_or_default()
                ));
            }
            Statement::WhileStatement(w) => {
                text.push_str(&format!("while ({}) ", expr(self, &w.test)?));
            }
            Statement::DoWhileStatement(_) => text.push_str("do "),
            _ => return Err("a loop that may turn without a yield"),
        }
        let body = match s {
            Statement::ForStatement(f) => &f.body,
            Statement::WhileStatement(w) => &w.body,
            Statement::DoWhileStatement(w) => &w.body,
            _ => return Err("a loop that may turn without a yield"),
        };
        text.push_str(&self.render_in(body.span(), Some(&labels), &|r| r.visit_statement(body))?);
        if let Statement::DoWhileStatement(w) = s {
            text.push_str(&format!(" while ({});", expr(self, &w.test)?));
        }
        Ok(text)
    }

    // ---------------------------------------------------------- statements

    /// The statements of a list, the ones of a [`Region`] in its block.
    fn list(&mut self, stmts: &[Statement<'_>]) -> Result<(), Refusal> {
        let mut at = 0;
        while at < stmts.len() {
            let run = (stmts[at..].iter().position(|s| self.has_yield(s.span())))
                .map_or(stmts.len(), |n| at + n);
            if let Some((range, loops)) = self.loops_in(&stmts[at..run], true) {
                let (start, end) = (at + range.start, at + range.end);
                self.each(&stmts[at..start])?;
                if self.reachable {
                    let text = self.in_region(&loops, |lw| {
                        let outer = std::mem::take(&mut lw.out);
                        let done = lw.each(&stmts[start..end]);
                        let text = std::mem::replace(&mut lw.out, outer);
                        done.map(|()| text)
                    })?;
                    // Written even when the region does not come to its end.
                    self.out.push_str(&text);
                    self.out.push('\n');
                }
                at = end;
            } else {
                // Up to the statement with a `yield`.
                let end = stmts.len().min(run + 1);
                self.each(&stmts[at..end])?;
                at = end;
            }
        }
        Ok(())
    }

    fn each(&mut self, stmts: &[Statement<'_>]) -> Result<(), Refusal> {
        for s in stmts {
            self.stmt(s)?;
            self.release_temps();
        }
        Ok(())
    }

    fn stmt(&mut self, s: &Statement<'_>) -> Result<(), Refusal> {
        if let Statement::VariableDeclaration(d) = s {
            return self.declaration(d);
        }
        if !self.has_yield(s.span()) {
            let t = self.render_stmt(s)?;
            self.emit(&t);
            if matches!(
                s,
                Statement::ReturnStatement(_) | Statement::ThrowStatement(_)
            ) {
                self.reachable = false;
            }
            return Ok(());
        }
        match s {
            Statement::ExpressionStatement(e) => match &e.expression {
                Expression::YieldExpression(y) if self.mode == Mode::SyncStar && !y.delegate => {
                    let (step, k) = self.yield_step(y)?;
                    self.emit(&step);
                    self.reachable = false;
                    self.label(k);
                }
                e => {
                    let v = self.expr(e)?;
                    self.discard(&v);
                }
            },
            Statement::BlockStatement(b) => self.list(&b.body)?,
            Statement::ReturnStatement(r) => {
                let v = match &r.argument {
                    Some(a) => self.expr(a)?,
                    None => "void 0".into(),
                };
                let t = self.return_text(&v, false, false, false)?;
                self.emit(&t);
                self.reachable = false;
            }
            Statement::ThrowStatement(t) => {
                let v = self.expr(&t.argument)?;
                self.emit(&format!("throw {v};"));
                self.reachable = false;
            }
            Statement::IfStatement(i) => {
                let test = self.expr(&i.test)?;
                self.release_temps();
                let needs = self.has_yield(i.consequent.span())
                    || i.alternate
                        .as_ref()
                        .is_some_and(|a| self.has_yield(a.span()));
                if !needs {
                    let c = self.render_stmt(&i.consequent)?;
                    let text = match &i.alternate {
                        Some(a) => {
                            let a = self.render_stmt(a)?;
                            format!("if ({test}) {c}\nelse {a}")
                        }
                        None => format!("if ({test}) {c}"),
                    };
                    self.emit(&text);
                    return Ok(());
                }
                let end = self.state();
                match &i.alternate {
                    None => {
                        self.goto_if(&format!("!{}", paren(&test)), end);
                        self.stmt(&i.consequent)?;
                    }
                    Some(a) => {
                        let other = self.state();
                        let reachable = self.reachable;
                        self.goto_if(&format!("!{}", paren(&test)), other);
                        self.stmt(&i.consequent)?;
                        self.goto(end);
                        if reachable {
                            self.label(other);
                        }
                        self.stmt(a)?;
                    }
                }
                self.label(end);
            }
            Statement::WhileStatement(w) => {
                let top = self.state();
                let end = self.state();
                self.label(top);
                self.reset_handler(s.span());
                if let Some(text) = self.native_loop(s)? {
                    self.emit(&text);
                    self.goto(end);
                }
                let test = self.expr(&w.test)?;
                self.goto_if(&format!("!{}", paren(&test)), end);
                self.release_temps();
                self.loop_body(&w.body, end, top)?;
                self.goto(top);
                self.label(end);
                self.reset_handler(s.span());
            }
            Statement::DoWhileStatement(w) => {
                let top = self.state();
                let test_state = self.state();
                let end = self.state();
                self.label(top);
                self.reset_handler(s.span());
                if let Some(text) = self.native_loop(s)? {
                    self.emit(&text);
                    self.goto(end);
                }
                self.loop_body(&w.body, end, test_state)?;
                self.label(test_state);
                self.reset_handler(s.span());
                let test = self.expr(&w.test)?;
                self.goto_if(&test, top);
                self.release_temps();
                self.label(end);
                self.reset_handler(s.span());
            }
            Statement::ForStatement(f) => {
                match &f.init {
                    Some(ForStatementInit::VariableDeclaration(d)) => self.declaration(d)?,
                    Some(init) => {
                        let e = init.to_expression();
                        let v = self.expr(e)?;
                        self.discard(&v);
                        self.release_temps();
                    }
                    None => {}
                }
                let top = self.state();
                let update = self.state();
                let end = self.state();
                self.label(top);
                self.reset_handler(s.span());
                if let Some(text) = self.native_loop(s)? {
                    self.emit(&text);
                    self.goto(end);
                }
                if let Some(t) = &f.test {
                    let test = self.expr(t)?;
                    self.goto_if(&format!("!{}", paren(&test)), end);
                    self.release_temps();
                }
                self.loop_body(&f.body, end, update)?;
                self.label(update);
                self.reset_handler(s.span());
                if let Some(u) = &f.update {
                    let v = self.expr(u)?;
                    self.discard(&v);
                    self.release_temps();
                }
                self.goto(top);
                self.label(end);
                self.reset_handler(s.span());
            }
            Statement::ForOfStatement(f) => {
                if self.mode == Mode::SyncStar && self.turns_without_yield(s) {
                    return Err("a loop that may turn without a yield");
                }
                let iterable = self.expr(&f.right)?;
                let it = self.own_temp("t$i");
                let step = self.own_temp("t$s");
                self.emit(&format!("{it} = {}[Symbol.iterator]();", paren(&iterable)));
                self.release_temps();
                let top = self.state();
                let end = self.state();
                self.label(top);
                self.reset_handler(s.span());
                self.emit(&format!("{step} = {it}.next();"));
                self.goto_if(&format!("{step}.done"), end);
                let target = match &f.left {
                    ForStatementLeft::VariableDeclaration(d) => {
                        let [v] = d.declarations.as_slice() else {
                            return Err("for-of declaration");
                        };
                        self.binding_name(&v.id)?
                    }
                    ForStatementLeft::AssignmentTargetIdentifier(id) => {
                        self.render(id.span, &|r| r.visit_identifier_reference(id))?
                    }
                    _ => return Err("for-of target"),
                };
                self.emit(&format!("{target} = {step}.value;"));
                self.loop_body(&f.body, end, top)?;
                self.goto(top);
                self.label(end);
                self.reset_handler(s.span());
            }
            Statement::LabeledStatement(l) => {
                self.pending_labels.push(l.label.name.to_string());
                if l.body.is_iteration_statement() {
                    self.stmt(&l.body)?;
                } else {
                    let labels = std::mem::take(&mut self.pending_labels);
                    let end = self.state();
                    self.targets.push(Target {
                        labels,
                        breakable: false,
                        brk: end,
                        cont: None,
                        fdepth: self.finallies.len(),
                    });
                    self.stmt(&l.body)?;
                    self.targets.pop();
                    self.label(end);
                    self.reset_handler(s.span());
                }
            }
            Statement::SwitchStatement(sw) => {
                let d = self.expr(&sw.discriminant)?;
                let disc = self.own_temp("t$d");
                self.emit(&format!("{disc} = {d};"));
                self.release_temps();
                let end = self.state();
                let mut states = Vec::new();
                let mut default = None;
                for c in &sw.cases {
                    let s = self.state();
                    states.push(s);
                    match &c.test {
                        Some(t) => {
                            if self.has_yield(t.span()) {
                                return Err("yield in case");
                            }
                            let t = self.render_expr(t)?;
                            self.goto_if(&format!("{disc} === ({t})"), s);
                        }
                        None => default = Some(s),
                    }
                }
                self.goto(default.unwrap_or(end));
                let labels = std::mem::take(&mut self.pending_labels);
                self.targets.push(Target {
                    labels,
                    breakable: true,
                    brk: end,
                    cont: None,
                    fdepth: self.finallies.len(),
                });
                for (c, s) in sw.cases.iter().zip(states) {
                    self.label(s);
                    self.list(&c.consequent)?;
                }
                self.targets.pop();
                self.label(end);
                self.reset_handler(s.span());
            }
            Statement::TryStatement(t) => self.try_stmt(t)?,
            _ => return Err("statement with yield"),
        }
        Ok(())
    }

    /// After a target reached by a jump from another handler region.
    fn reset_handler(&mut self, construct: Span) {
        // Only a jump from a `try` inside the construct changes the handler, and
        // a `finally` on the way sets the one of outside before it goes on.
        if starts_in(&self.catch_starts, construct) {
            let h = self.handler;
            self.emit(&format!("t$handler = {h};"));
        }
    }

    fn loop_body(&mut self, body: &Statement<'_>, brk: u32, cont: u32) -> Result<(), Refusal> {
        let labels = std::mem::take(&mut self.pending_labels);
        self.targets.push(Target {
            labels,
            breakable: true,
            brk,
            cont: Some(cont),
            fdepth: self.finallies.len(),
        });
        self.loop_depth += 1;
        self.stmt(body)?;
        self.release_temps();
        self.loop_depth -= 1;
        self.targets.pop();
        Ok(())
    }

    fn binding_name(&self, p: &BindingPattern<'_>) -> Result<String, Refusal> {
        let BindingPattern::BindingIdentifier(id) = p else {
            return Err("pattern declaration");
        };
        let sym = id.symbol_id.get().ok_or("unbound declaration")?;
        // Nothing would declare it.
        if !self.hoisted_syms.contains(&sym) {
            return Err("declaration without a plan");
        }
        Ok(self
            .renames
            .get(&sym)
            .cloned()
            .unwrap_or_else(|| id.name.to_string()))
    }

    /// A hoisted declaration: its initializers become assignments.
    fn declaration(&mut self, d: &VariableDeclaration<'_>) -> Result<(), Refusal> {
        for v in &d.declarations {
            let name = self.binding_name(&v.id)?;
            match &v.init {
                Some(init) => {
                    let value = self.expr(init)?;
                    self.emit(&format!("{name} = {value};"));
                }
                // A binding re-entered in a loop starts `undefined` again.
                None if self.loop_depth > 0 => self.emit(&format!("{name} = void 0;")),
                None => {}
            }
            self.release_temps();
        }
        Ok(())
    }

    fn try_stmt(&mut self, t: &oxc_ast::ast::TryStatement<'_>) -> Result<(), Refusal> {
        if self.in_finally_body > 0 && t.handler.is_some() {
            return Err("try-catch in finally");
        }
        let outer = self.handler;
        let after = self.state();
        let catch = t.handler.as_ref().map(|_| self.state());
        let fin = t.finalizer.as_ref().map(|_| self.state());
        let errfin = fin.map(|_| self.state());
        let rethrow = fin.map(|_| self.state());
        let saved_error = fin.map(|_| self.own_temp("t$e"));
        let body_handler = catch.or(errfin).unwrap_or(outer);
        // An error that leaves an inner `finally` leaves its continuation in
        // `t$next`: the handlers here drop it.
        let in_block = starts_in(&self.finally_starts, t.block.span);
        let in_catch =
            (t.handler.as_ref()).is_some_and(|h| starts_in(&self.finally_starts, h.body.span));
        let depth = (in_block || fin.is_some() && in_catch).then(|| self.own_temp("t$n"));
        if let Some(n) = &depth {
            self.uses_next = true;
            self.emit(&format!("{n} = t$next.length;"));
        }
        self.emit(&format!("t$handler = {body_handler};"));
        self.handler = body_handler;
        if let Some(f) = fin {
            self.finallies.push(f);
        }
        self.list(&t.block.body)?;
        // Normal end of the block.
        self.leave_try(fin, after);
        if let (Some(c), Some(h)) = (catch, &t.handler) {
            self.label(c);
            if let Some(n) = depth.as_ref().filter(|_| in_block) {
                self.emit(&format!("t$next.length = {n};"));
            }
            let catch_handler = errfin.unwrap_or(outer);
            self.emit(&format!("t$handler = {catch_handler};"));
            self.handler = catch_handler;
            if let Some(p) = &h.param {
                let name = self.binding_name(&p.pattern)?;
                self.emit(&format!("{name} = t$err;"));
            }
            self.list(&h.body.body)?;
            self.leave_try(fin, after);
        }
        if let (Some(f), Some(ef), Some(rt), Some(e), Some(block)) =
            (fin, errfin, rethrow, &saved_error, &t.finalizer)
        {
            self.finallies.pop();
            self.label(ef);
            self.uses_next = true;
            if let Some(n) = &depth {
                self.emit(&format!("t$next.length = {n};"));
            }
            self.emit(&format!("{e} = t$err; t$next.push({rt});"));
            self.label(f);
            self.emit(&format!("t$handler = {outer};"));
            self.handler = outer;
            let floor = std::mem::replace(&mut self.targets_floor, self.targets.len());
            self.in_finally_body += 1;
            self.list(&block.body)?;
            self.in_finally_body -= 1;
            self.targets_floor = floor;
            self.uses_loop = true;
            self.emit("t$goto = t$next.pop(); break;");
            self.reachable = false;
            self.label(rt);
            self.emit(&format!("t$err = {e}; t$goto = t$handler; break;"));
            self.reachable = false;
        }
        self.handler = outer;
        self.label(after);
        // The `finally` did it.
        if fin.is_none() {
            self.emit(&format!("t$handler = {outer};"));
        }
        Ok(())
    }

    /// The normal end of a `try` block or `catch` body.
    fn leave_try(&mut self, fin: Option<u32>, after: u32) {
        match fin {
            Some(f) => {
                if self.reachable {
                    self.uses_next = true;
                    self.emit(&format!("t$next.push({after});"));
                    self.goto(f);
                }
            }
            None => self.goto(after),
        }
    }

    // --------------------------------------------------------- expressions

    /// An expression statement's value, discarded.
    fn discard(&mut self, v: &str) {
        let trivial = v.is_empty()
            || v == "t$res"
            || v == "void 0"
            || (v.starts_with("t$t") && v[3..].chars().all(|c| c.is_ascii_digit() || c == '$'));
        if !trivial {
            self.emit(&format!("{v};"));
        }
    }

    /// Nothing between its evaluation here and its use after an `await` can
    /// change its value.
    fn is_stable(&self, e: &Expression<'_>) -> bool {
        match e {
            Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::ThisExpression(_)
            | Expression::Super(_)
            | Expression::FunctionExpression(_)
            | Expression::ArrowFunctionExpression(_) => true,
            Expression::ParenthesizedExpression(p) => self.is_stable(&p.expression),
            Expression::UnaryExpression(u) => {
                u.operator == UnaryOperator::Void && self.is_stable(&u.argument)
            }
            // An rti: `t$R("R")`, `dart_rti._Universe.eval(…, "R", true)`,
            // `T[_eval]("R")`, `dart_rti.instanceType(this)` (types do not
            // change).
            Expression::CallExpression(c) => {
                let callee = self.text(c.callee.span());
                let args_stable = c.arguments.iter().all(|a| match a {
                    Argument::SpreadElement(_) => false,
                    other => self.is_stable(other.to_expression()),
                });
                let rti_callee = matches!(
                    callee,
                    "t$R"
                        | "dart_rti._Universe.eval"
                        | "dart_rti._theUniverse"
                        | "dart_rti.instanceType"
                ) || matches!(&c.callee, Expression::ComputedMemberExpression(m)
                    if matches!(self.text(m.expression.span()), "_eval" | "_bind")
                        && self.is_stable(&m.object));
                rti_callee && args_stable
            }
            Expression::Identifier(id) => {
                let Some(r) = id.reference_id.get() else {
                    return false;
                };
                match self.scoping.get_reference(r).symbol_id() {
                    Some(sym) => !self
                        .scoping
                        .get_resolved_references(sym)
                        .any(|r| r.is_write()),
                    None => {
                        let n = id.name.as_str();
                        !self.mutable_free.contains(n) && !self.free_written.contains(n)
                    }
                }
            }
            // The class of a static call: it does not change, and the production
            // profile keeps the static members that the text cites through it
            // (`verify.rs`, `own_sdk.rs`).
            Expression::StaticMemberExpression(m) if !m.optional => {
                matches!(&m.object, Expression::Identifier(id)
                    if self.is_stable(&m.object)
                        && (self.is_class)(id.name.as_str(), m.property.name.as_str()))
            }
            _ => false,
        }
    }

    /// A namespace path (`L$lib.C.new`, `core.print`) used as a callee: a
    /// class or a library member, constant for the program.
    fn is_static_path(&self, e: &Expression<'_>) -> bool {
        match e {
            Expression::Identifier(_) => self.is_stable(e),
            Expression::StaticMemberExpression(m) => !m.optional && self.is_static_path(&m.object),
            Expression::ParenthesizedExpression(p) => self.is_static_path(&p.expression),
            _ => false,
        }
    }

    /// Keeps `v` in a temporary unless it is stable.
    fn keep(&mut self, v: String, stable: bool) -> String {
        if stable {
            return v;
        }
        let t = self.temp();
        self.emit(&format!("{t} = {v};"));
        t
    }

    /// Evaluates the expressions in order; the ones before the last `yield`
    /// are kept.
    fn in_order(&mut self, items: &[&Expression<'_>]) -> Result<Vec<String>, Refusal> {
        let last = items.iter().rposition(|e| self.has_yield(e.span()));
        let mut out = Vec::with_capacity(items.len());
        for (i, e) in items.iter().enumerate() {
            let v = self.expr(e)?;
            let v = if last.is_some_and(|l| i < l) {
                let stable = self.is_stable(e);
                self.keep(v, stable)
            } else {
                v
            };
            out.push(v);
        }
        Ok(out)
    }

    /// The value of `e`, with what it needs before it emitted.
    fn expr(&mut self, e: &Expression<'_>) -> Result<String, Refusal> {
        if !self.has_yield(e.span()) {
            return self.render_expr(e);
        }
        Ok(match e {
            Expression::ParenthesizedExpression(p) => self.expr(&p.expression)?,
            Expression::YieldExpression(y) if y.delegate => {
                let Some(body) = y.argument.as_ref().and_then(inline_iife) else {
                    return Err("yield*");
                };
                self.inline(body)?
            }
            Expression::YieldExpression(_) if self.mode == Mode::SyncStar => {
                return Err("yield in an expression");
            }
            Expression::YieldExpression(y) => {
                let v = match &y.argument {
                    Some(a) => self.expr(a)?,
                    None => "void 0".into(),
                };
                let k = self.state();
                let completer = if self.user_futures {
                    ", t$completer"
                } else {
                    ""
                };
                self.emit(&format!(
                    "t$goto = {k}; return async._asyncAwait({v}, t$body{completer});"
                ));
                self.reachable = false;
                self.label(k);
                "t$res".into()
            }
            Expression::SequenceExpression(sq) => {
                let n = sq.expressions.len();
                let mut last = String::new();
                for (i, x) in sq.expressions.iter().enumerate() {
                    let v = self.expr(x)?;
                    if i + 1 == n {
                        last = v;
                    } else {
                        self.discard(&v);
                    }
                }
                last
            }
            Expression::BinaryExpression(b) => {
                let v = self.in_order(&[&b.left, &b.right])?;
                format!("{} {} {}", paren(&v[0]), b.operator.as_str(), paren(&v[1]))
            }
            Expression::UnaryExpression(u) => {
                if u.operator == UnaryOperator::Delete {
                    return Err("delete with yield");
                }
                format!(
                    "{} {}",
                    u.operator.as_str(),
                    paren(&self.expr(&u.argument)?)
                )
            }
            Expression::LogicalExpression(l) => {
                let left = self.expr(&l.left)?;
                if !self.has_yield(l.right.span()) {
                    let right = self.render_expr(&l.right)?;
                    return Ok(format!(
                        "{} {} {}",
                        paren(&left),
                        l.operator.as_str(),
                        paren(&right)
                    ));
                }
                let t = self.temp();
                self.emit(&format!("{t} = {left};"));
                let end = self.state();
                let skip = match l.operator {
                    LogicalOperator::And => format!("!{t}"),
                    LogicalOperator::Or => t.clone(),
                    LogicalOperator::Coalesce => format!("{t} != null"),
                };
                self.goto_if(&skip, end);
                let right = self.expr(&l.right)?;
                self.emit(&format!("{t} = {right};"));
                self.label(end);
                t
            }
            Expression::ConditionalExpression(c) => {
                let test = self.expr(&c.test)?;
                if !self.has_yield(c.consequent.span()) && !self.has_yield(c.alternate.span()) {
                    let a = self.render_expr(&c.consequent)?;
                    let b = self.render_expr(&c.alternate)?;
                    return Ok(format!("{} ? {} : {}", paren(&test), paren(&a), paren(&b)));
                }
                let t = self.temp();
                let other = self.state();
                let end = self.state();
                self.goto_if(&format!("!{}", paren(&test)), other);
                let a = self.expr(&c.consequent)?;
                self.emit(&format!("{t} = {a};"));
                self.goto(end);
                self.label(other);
                let b = self.expr(&c.alternate)?;
                self.emit(&format!("{t} = {b};"));
                self.label(end);
                t
            }
            Expression::AssignmentExpression(a) => {
                if a.operator.is_logical() {
                    return Err("logical assignment with yield");
                }
                let op = a.operator.as_str();
                let compound = op != "=";
                match &a.left {
                    AssignmentTarget::AssignmentTargetIdentifier(id) => {
                        let name = self.render(id.span, &|r| r.visit_identifier_reference(id))?;
                        if compound {
                            let old = self.keep(name.clone(), false);
                            let v = self.expr(&a.right)?;
                            let bin = &op[..op.len() - 1];
                            format!("{name} = ({old}) {bin} ({v})")
                        } else {
                            let v = self.expr(&a.right)?;
                            format!("{name} = {v}")
                        }
                    }
                    AssignmentTarget::StaticMemberExpression(m) => {
                        let v = self.in_order(&[&m.object, &a.right])?;
                        let target = format!("{}.{}", paren(&v[0]), m.property.name);
                        self.assign_member(target, compound, op, &v[1], &a.right)?
                    }
                    AssignmentTarget::ComputedMemberExpression(m) => {
                        let v = self.in_order(&[&m.object, &m.expression, &a.right])?;
                        let target = format!("{}[{}]", paren(&v[0]), v[1]);
                        self.assign_member(target, compound, op, &v[2], &a.right)?
                    }
                    _ => return Err("assignment target with yield"),
                }
            }
            Expression::CallExpression(c) => {
                if c.optional {
                    return Err("optional call with yield");
                }
                let mut callee = &c.callee;
                while let Expression::ParenthesizedExpression(p) = callee {
                    callee = &p.expression;
                }
                let args: Vec<&Expression<'_>> = c
                    .arguments
                    .iter()
                    .map(|a| match a {
                        Argument::SpreadElement(s) => &s.argument,
                        other => other.to_expression(),
                    })
                    .collect();
                let spread: Vec<bool> = c
                    .arguments
                    .iter()
                    .map(|a| matches!(a, Argument::SpreadElement(_)))
                    .collect();
                let (head, values) = match callee {
                    Expression::StaticMemberExpression(m) if !m.optional => {
                        let mut items = vec![&m.object];
                        items.extend(args.iter().copied());
                        let mut v = self.in_order(&items)?;
                        let o = v.remove(0);
                        (format!("{}.{}", paren(&o), m.property.name), v)
                    }
                    Expression::ComputedMemberExpression(m) if !m.optional => {
                        let mut items = vec![&m.object, &m.expression];
                        items.extend(args.iter().copied());
                        let mut v = self.in_order(&items)?;
                        let o = v.remove(0);
                        let k = v.remove(0);
                        (format!("{}[{k}]", paren(&o)), v)
                    }
                    Expression::StaticMemberExpression(_)
                    | Expression::ComputedMemberExpression(_)
                    | Expression::PrivateFieldExpression(_) => {
                        return Err("callee with yield");
                    }
                    _ => {
                        // As written: `(0, o.f)(…)` stays in parentheses. With a
                        // `yield` in `o` only the value of the sequence comes
                        // back, `t$res.f`, which would be called on its object.
                        let mut items = vec![&c.callee];
                        items.extend(args.iter().copied());
                        let mut v = self.in_order(&items)?;
                        let f = v.remove(0);
                        if crate::js::is_member_reference(&f) {
                            (format!("(0, {f})"), v)
                        } else {
                            (paren(&f), v)
                        }
                    }
                };
                format!("{head}({})", join_args(&values, &spread))
            }
            Expression::NewExpression(n) => {
                let args: Vec<&Expression<'_>> = n
                    .arguments
                    .iter()
                    .map(|a| match a {
                        Argument::SpreadElement(s) => &s.argument,
                        other => other.to_expression(),
                    })
                    .collect();
                let spread: Vec<bool> = n
                    .arguments
                    .iter()
                    .map(|a| matches!(a, Argument::SpreadElement(_)))
                    .collect();
                if !self.has_yield(n.callee.span()) && self.is_static_path(&n.callee) {
                    let head = self.render_expr(&n.callee)?;
                    let v = self.in_order(&args)?;
                    format!("new {head}({})", join_args(&v, &spread))
                } else {
                    let mut items = vec![&n.callee];
                    items.extend(args.iter().copied());
                    let mut v = self.in_order(&items)?;
                    let f = v.remove(0);
                    format!("new {}({})", paren(&f), join_args(&v, &spread))
                }
            }
            Expression::StaticMemberExpression(m) if !m.optional => {
                format!("{}.{}", paren(&self.expr(&m.object)?), m.property.name)
            }
            Expression::ComputedMemberExpression(m) if !m.optional => {
                let v = self.in_order(&[&m.object, &m.expression])?;
                format!("{}[{}]", paren(&v[0]), v[1])
            }
            Expression::ArrayExpression(a) => {
                let mut items = Vec::new();
                let mut kinds = Vec::new();
                for el in &a.elements {
                    match el {
                        ArrayExpressionElement::SpreadElement(s) => {
                            items.push(&s.argument);
                            kinds.push(1u8);
                        }
                        ArrayExpressionElement::Elision(_) => kinds.push(2),
                        other => {
                            items.push(other.to_expression());
                            kinds.push(0);
                        }
                    }
                }
                let mut v = self.in_order(&items)?.into_iter();
                let parts: Vec<String> = kinds
                    .iter()
                    .map(|k| match k {
                        0 => v.next().unwrap_or_default(),
                        1 => format!("...{}", v.next().unwrap_or_default()),
                        _ => String::new(),
                    })
                    .collect();
                format!("[{}]", parts.join(", "))
            }
            Expression::ObjectExpression(o) => {
                // Keys are rendered as written (a computed key with a
                // `yield` refuses); values in order.
                let mut items = Vec::new();
                for p in &o.properties {
                    match p {
                        ObjectPropertyKind::ObjectProperty(p) => {
                            if p.computed && self.has_yield(p.key.span()) {
                                return Err("computed key with yield");
                            }
                            if p.computed && !matches!(p.key, PropertyKey::StringLiteral(_)) {
                                return Err("computed key");
                            }
                            if p.method || p.kind != oxc_ast::ast::PropertyKind::Init {
                                if self.has_yield(p.span) {
                                    return Err("accessor with yield");
                                }
                                continue;
                            }
                            items.push(&p.value);
                        }
                        ObjectPropertyKind::SpreadProperty(s) => items.push(&s.argument),
                    }
                }
                let mut v = self.in_order(&items)?.into_iter();
                let mut parts = Vec::new();
                for p in &o.properties {
                    match p {
                        ObjectPropertyKind::ObjectProperty(p) => {
                            if p.method || p.kind != oxc_ast::ast::PropertyKind::Init {
                                parts.push(self.render(p.span, &|r| r.visit_object_property(p))?);
                                continue;
                            }
                            let key = self.text(p.key.span()).to_string();
                            let key = if p.computed { format!("[{key}]") } else { key };
                            parts.push(format!("{key}: {}", v.next().unwrap_or_default()));
                        }
                        ObjectPropertyKind::SpreadProperty(_) => {
                            parts.push(format!("...{}", v.next().unwrap_or_default()));
                        }
                    }
                }
                format!("({{{}}})", parts.join(", "))
            }
            _ => return Err("expression with yield"),
        })
    }

    /// The statements of an inlined IIFE; its value is the temporary its
    /// `return`s assign.
    fn inline(&mut self, body: &oxc_ast::ast::FunctionBody<'_>) -> Result<String, Refusal> {
        let result = self.temp();
        let end = self.state();
        let outer_taken = std::mem::take(&mut self.temps_taken);
        let floor = std::mem::replace(&mut self.targets_floor, self.targets.len());
        let labels = std::mem::take(&mut self.pending_labels);
        let handler = self.handler;
        self.inline_returns.push(InlineReturn {
            result: result.clone(),
            end,
            fdepth: self.finallies.len(),
            finally_level: self.in_finally_body,
        });
        self.list(&body.statements)?;
        self.inline_returns.pop();
        if self.reachable {
            self.emit(&format!("{result} = void 0;"));
        }
        self.goto(end);
        self.label(end);
        self.handler = handler;
        self.reset_handler(body.span);
        self.pending_labels = labels;
        self.targets_floor = floor;
        self.temps_taken = outer_taken;
        Ok(result)
    }

    fn assign_member(
        &mut self,
        target: String,
        compound: bool,
        op: &str,
        value: &str,
        right: &Expression<'_>,
    ) -> Result<String, Refusal> {
        if !compound {
            return Ok(format!("{target} = {value}"));
        }
        // `o.p op= v`: the old value is read before `v` is evaluated.
        if self.has_yield(right.span()) {
            return Err("compound member assignment with yield");
        }
        Ok(format!("{target} {op} {value}"))
    }
}

/// Whether one of the sorted `starts` is in `span`.
fn starts_in(starts: &[u32], span: Span) -> bool {
    let i = starts.partition_point(|&s| s < span.start);
    i < starts.len() && starts[i] < span.end
}

/// `v` as an operand: in parentheses unless it is a name or a member path.
fn paren(v: &str) -> String {
    if v.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '.')
    {
        v.to_string()
    } else {
        format!("({v})")
    }
}

/// Plans the IIFEs inlined in an expression.
struct PlanIife<'l, 's> {
    lw: &'l mut Lower<'s>,
    loops: u32,
    depth: u32,
    has_try: bool,
    refusal: Option<Refusal>,
}

impl<'a> Visit<'a> for PlanIife<'_, '_> {
    fn visit_function(&mut self, it: &oxc_ast::ast::Function<'a>, flags: ScopeFlags) {
        self.depth += 1;
        walk::walk_function(self, it, flags);
        self.depth -= 1;
    }
    fn visit_arrow_function_expression(&mut self, it: &oxc_ast::ast::ArrowFunctionExpression<'a>) {
        self.depth += 1;
        walk::walk_arrow_function_expression(self, it);
        self.depth -= 1;
    }
    fn visit_class(&mut self, it: &oxc_ast::ast::Class<'a>) {
        self.depth += 1;
        walk::walk_class(self, it);
        self.depth -= 1;
    }
    fn visit_yield_expression(&mut self, it: &oxc_ast::ast::YieldExpression<'a>) {
        if self.depth == 0
            && it.delegate
            && let Some(body) = it.argument.as_ref().and_then(inline_iife)
        {
            match self.lw.plan(&body.statements, self.loops) {
                Ok(t) => self.has_try |= t,
                Err(e) => self.refusal = Some(e),
            }
            return;
        }
        walk::walk_yield_expression(self, it);
    }
}

fn join_args(values: &[String], spread: &[bool]) -> String {
    values
        .iter()
        .zip(spread)
        .map(|(v, s)| if *s { format!("...{v}") } else { v.clone() })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether `s` is a loop, with its labels.
fn is_loop(s: &Statement<'_>) -> bool {
    let mut s = s;
    while let Statement::LabeledStatement(l) = s {
        s = &l.body;
    }
    s.is_iteration_statement()
}

/// The names of statements of the body, and the ones that they write.
struct Named<'s> {
    scoping: &'s Scoping,
    syms: HashSet<SymbolId>,
    written: HashSet<SymbolId>,
    declared: HashSet<SymbolId>,
}

impl<'a> Visit<'a> for Named<'_> {
    fn visit_identifier_reference(&mut self, it: &oxc_ast::ast::IdentifierReference<'a>) {
        let Some(reference) = it.reference_id.get() else {
            return;
        };
        let reference = self.scoping.get_reference(reference);
        if let Some(sym) = reference.symbol_id() {
            self.syms.insert(sym);
            if reference.is_write() {
                self.written.insert(sym);
            }
        }
    }
    fn visit_binding_identifier(&mut self, it: &oxc_ast::ast::BindingIdentifier<'a>) {
        self.syms.extend(it.symbol_id.get());
        self.written.extend(it.symbol_id.get());
        self.declared.extend(it.symbol_id.get());
    }
}

/// Takes out of `numbers` what a statement may set to something else ([`numbers`]).
struct NumberWrites<'s> {
    scoping: &'s Scoping,
    numbers: HashSet<SymbolId>,
}

impl NumberWrites<'_> {
    fn symbol(&self, it: &oxc_ast::ast::IdentifierReference<'_>) -> Option<SymbolId> {
        (self.scoping.get_reference(it.reference_id.get()?)).symbol_id()
    }

    fn other(&mut self, sym: Option<SymbolId>) {
        if let Some(sym) = sym {
            self.numbers.remove(&sym);
        }
    }

    fn is_number(&self, e: &Expression<'_>) -> bool {
        match e {
            Expression::NumericLiteral(_) => true,
            Expression::Identifier(id) => {
                self.symbol(id).is_some_and(|s| self.numbers.contains(&s))
            }
            Expression::ParenthesizedExpression(p) => self.is_number(&p.expression),
            Expression::UnaryExpression(u) => match u.operator {
                UnaryOperator::UnaryPlus => true,
                UnaryOperator::UnaryNegation | UnaryOperator::BitwiseNot => {
                    self.is_number(&u.argument)
                }
                _ => false,
            },
            Expression::BinaryExpression(b) => match b.operator {
                BinaryOperator::Addition => self.is_number(&b.left) && self.is_number(&b.right),
                BinaryOperator::ShiftRightZeroFill => true,
                BinaryOperator::Subtraction
                | BinaryOperator::Multiplication
                | BinaryOperator::Division
                | BinaryOperator::Remainder
                | BinaryOperator::Exponential
                | BinaryOperator::ShiftLeft
                | BinaryOperator::ShiftRight
                | BinaryOperator::BitwiseOR
                | BinaryOperator::BitwiseXOR
                | BinaryOperator::BitwiseAnd => self.is_number(&b.left) || self.is_number(&b.right),
                _ => false,
            },
            Expression::ConditionalExpression(c) => {
                self.is_number(&c.consequent) && self.is_number(&c.alternate)
            }
            _ => false,
        }
    }
}

impl<'a> Visit<'a> for NumberWrites<'_> {
    fn visit_variable_declarator(&mut self, it: &oxc_ast::ast::VariableDeclarator<'a>) {
        match (&it.id, &it.init) {
            (BindingPattern::BindingIdentifier(id), Some(init)) => {
                if !self.is_number(init) {
                    self.other(id.symbol_id.get());
                }
                self.visit_expression(init);
            }
            _ => walk::walk_variable_declarator(self, it),
        }
    }
    fn visit_assignment_expression(&mut self, it: &oxc_ast::ast::AssignmentExpression<'a>) {
        let AssignmentTarget::AssignmentTargetIdentifier(id) = &it.left else {
            return walk::walk_assignment_expression(self, it);
        };
        // The other operators of a number give one.
        let number = match it.operator {
            AssignmentOperator::Assign | AssignmentOperator::Addition => self.is_number(&it.right),
            operator => !operator.is_logical(),
        };
        if !number {
            self.other(self.symbol(id));
        }
        self.visit_expression(&it.right);
    }
    fn visit_update_expression(&mut self, it: &oxc_ast::ast::UpdateExpression<'a>) {
        // A number stays one.
        if !matches!(
            it.argument,
            SimpleAssignmentTarget::AssignmentTargetIdentifier(_)
        ) {
            walk::walk_update_expression(self, it);
        }
    }
    /// The writes that are none of those, and the declarations without a value.
    fn visit_identifier_reference(&mut self, it: &oxc_ast::ast::IdentifierReference<'a>) {
        let written =
            (it.reference_id.get()).is_some_and(|r| self.scoping.get_reference(r).is_write());
        if written {
            self.other(self.symbol(it));
        }
    }
    fn visit_binding_identifier(&mut self, it: &oxc_ast::ast::BindingIdentifier<'a>) {
        self.other(it.symbol_id.get());
    }
}

/// What [`Lower::passes`] knows of a loop.
struct Turns {
    /// The labels of [`InnerLabels`].
    inner_labels: Vec<String>,
    /// A jump that may start another turn is reached without a `yield`.
    again: bool,
}

/// The labels in the body of a loop whose statement has a `yield`: a jump to one of
/// them may go over that `yield`. What has none passes anyway.
struct InnerLabels<'s> {
    yields: &'s [u32],
    found: Vec<String>,
}

impl<'a> Visit<'a> for InnerLabels<'_> {
    fn visit_expression(&mut self, _it: &Expression<'a>) {}
    fn visit_function(&mut self, _it: &oxc_ast::ast::Function<'a>, _flags: ScopeFlags) {}
    fn visit_class(&mut self, _it: &oxc_ast::ast::Class<'a>) {}
    fn visit_labeled_statement(&mut self, it: &oxc_ast::ast::LabeledStatement<'a>) {
        if starts_in(self.yields, it.span) {
            self.found.push(it.label.name.to_string());
        }
        walk::walk_labeled_statement(self, it);
    }
}

/// Whether a statement of a loop has a jump that may start another turn of it. One that
/// leaves the loop, to its own label with `break` or to one around it, does not.
struct Jumps<'s> {
    yields: &'s [u32],
    /// The labels of the loop.
    own: &'s [String],
    inner_labels: &'s [String],
    /// Loops without a `yield` around this point.
    inner: u32,
    /// Blocks with a `finally` around this point.
    finallies: u32,
    found: bool,
}

impl<'a> Visit<'a> for Jumps<'_> {
    fn visit_function(&mut self, _it: &oxc_ast::ast::Function<'a>, _flags: ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _it: &oxc_ast::ast::ArrowFunctionExpression<'a>) {
    }
    fn visit_class(&mut self, _it: &oxc_ast::ast::Class<'a>) {}
    fn visit_statement(&mut self, it: &Statement<'a>) {
        let inner = it.is_iteration_statement() && !starts_in(self.yields, it.span());
        self.inner += u32::from(inner);
        walk::walk_statement(self, it);
        self.inner -= u32::from(inner);
    }
    fn visit_try_statement(&mut self, it: &oxc_ast::ast::TryStatement<'a>) {
        let finally = u32::from(it.finalizer.is_some());
        self.finallies += finally;
        self.visit_block_statement(&it.block);
        if let Some(h) = &it.handler {
            self.visit_catch_clause(h);
        }
        self.finallies -= finally;
        if let Some(f) = &it.finalizer {
            self.visit_block_statement(f);
        }
    }
    fn visit_continue_statement(&mut self, it: &oxc_ast::ast::ContinueStatement<'a>) {
        self.found |= match &it.label {
            None => self.inner == 0,
            Some(l) => {
                is_one(self.own, l.name.as_str()) || is_one(self.inner_labels, l.name.as_str())
            }
        };
    }
    fn visit_break_statement(&mut self, it: &oxc_ast::ast::BreakStatement<'a>) {
        // The states cannot leave code that computes through its `finally`
        // (`Render::jump`): a loop of JavaScript can.
        let refused = self.finallies > 0;
        self.found |= it.label.as_ref().is_some_and(|l| {
            let label = l.name.as_str();
            is_one(self.inner_labels, label) || refused && is_one(self.own, label)
        });
    }
}

fn is_one(labels: &[String], name: &str) -> bool {
    labels.iter().any(|l| l == name)
}

/// What a part of the body does besides computing with variables.
#[derive(Default)]
struct Effects {
    /// It may run code of the program, or throw. Only what is known to do neither
    /// does not: a call, a member, a class and a pattern do.
    code: bool,
    /// It writes a variable.
    writes: bool,
}

impl Effects {
    fn of(stmts: &[Statement<'_>]) -> Self {
        let mut effects = Effects::default();
        stmts.iter().for_each(|s| effects.visit_statement(s));
        effects
    }

    fn of_expression(e: &Expression<'_>) -> Self {
        let mut effects = Effects::default();
        effects.visit_expression(e);
        effects
    }
}

impl<'a> Visit<'a> for Effects {
    fn visit_statement(&mut self, it: &Statement<'a>) {
        match it {
            Statement::ForOfStatement(_)
            | Statement::ForInStatement(_)
            | Statement::ThrowStatement(_)
            | Statement::ClassDeclaration(_) => self.code = true,
            Statement::FunctionDeclaration(_) => {}
            _ => walk::walk_statement(self, it),
        }
    }
    fn visit_expression(&mut self, it: &Expression<'a>) {
        match it {
            Expression::Identifier(_)
            | Expression::ThisExpression(_)
            | Expression::NullLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::StringLiteral(_)
            | Expression::FunctionExpression(_)
            | Expression::ArrowFunctionExpression(_) => {}
            Expression::AssignmentExpression(_) | Expression::UpdateExpression(_) => {
                self.writes = true;
                walk::walk_expression(self, it);
            }
            Expression::ParenthesizedExpression(_)
            | Expression::SequenceExpression(_)
            | Expression::ConditionalExpression(_)
            | Expression::LogicalExpression(_)
            | Expression::YieldExpression(_) => walk::walk_expression(self, it),
            Expression::UnaryExpression(u) if u.operator != UnaryOperator::Delete => {
                walk::walk_expression(self, it);
            }
            Expression::BinaryExpression(b)
                if !matches!(b.operator, BinaryOperator::In | BinaryOperator::Instanceof) =>
            {
                walk::walk_expression(self, it);
            }
            _ => self.code = true,
        }
    }
    fn visit_simple_assignment_target(&mut self, it: &SimpleAssignmentTarget<'a>) {
        self.code |= !matches!(it, SimpleAssignmentTarget::AssignmentTargetIdentifier(_));
    }
    fn visit_assignment_target_pattern(&mut self, _it: &AssignmentTargetPattern<'a>) {
        self.code = true;
    }
    fn visit_binding_pattern(&mut self, it: &BindingPattern<'a>) {
        self.code |= !matches!(it, BindingPattern::BindingIdentifier(_));
    }
}

/// Copies code without `yield`: the edits rename the hoisted bindings and
/// rewrite what leaves the copied part (`return`, `break`, `continue`).
struct Render<'r, 's> {
    lw: &'r mut Lower<'s>,
    edits: Vec<(u32, u32, String)>,
    /// Nested functions and classes.
    depth: u32,
    loops: u32,
    switches: u32,
    labels: Vec<String>,
    /// JavaScript `try … finally` of the copied code around this point.
    local_finally: u32,
    /// The same of its `try … catch`.
    local_catch: u32,
    /// In a [`Lower::native_loop`].
    steps: bool,
    refusal: Option<Refusal>,
}

impl Render<'_, '_> {
    fn renamed(&self, it: &oxc_ast::ast::IdentifierReference<'_>) -> Option<String> {
        let r = it.reference_id.get()?;
        let sym = self.lw.scoping.get_reference(r).symbol_id()?;
        self.lw.renames.get(&sym).cloned()
    }

    fn sub_expr(&mut self, e: &Expression<'_>) -> String {
        let mut r = Render {
            lw: &mut *self.lw,
            edits: Vec::new(),
            depth: self.depth,
            loops: self.loops,
            switches: self.switches,
            labels: self.labels.clone(),
            local_finally: self.local_finally,
            local_catch: self.local_catch,
            steps: self.steps,
            refusal: None,
        };
        r.visit_expression(e);
        match r.text(e.span()) {
            Ok(text) => text,
            Err(why) => {
                self.refusal = Some(why);
                String::new()
            }
        }
    }

    /// The text of `span` with the edits.
    fn text(self, span: Span) -> Result<String, Refusal> {
        if let Some(why) = self.refusal {
            return Err(why);
        }
        let src = self.lw.src;
        let mut edits = self.edits;
        edits.sort_by_key(|e| e.0);
        let mut out = String::new();
        let mut at = span.start;
        for (start, end, text) in edits {
            out.push_str(&src[at as usize..start as usize]);
            out.push_str(&text);
            at = end;
        }
        out.push_str(&src[at as usize..span.end as usize]);
        Ok(out)
    }

    fn jump(&mut self, span: Span, label: Option<&str>, is_continue: bool) {
        match self.lw.resolve(label, is_continue) {
            Ok((state, fdepth)) => {
                if self.local_finally > 0 && fdepth < self.lw.finallies.len() {
                    self.refusal = Some("jump through two finallies");
                    return;
                }
                // The `finally` of the copied code would run after the save.
                if self.local_finally > 0 && self.lw.region.is_some() {
                    self.refusal = Some("jump out of a loop through its finally");
                    return;
                }
                let verbatim = self.loops + self.switches > 0;
                let t = self.lw.jump_text(state, fdepth, verbatim);
                self.edits
                    .push((span.start, span.end, format!("{{ {t} }}")));
            }
            Err(e) => self.refusal = Some(e),
        }
    }
}

impl<'a> Visit<'a> for Render<'_, '_> {
    fn visit_statements(&mut self, it: &oxc_allocator::Vec<'a, Statement<'a>>) {
        let mut at = 0;
        while self.depth == 0
            && !self.steps
            && let Some((range, loops)) = self.lw.loops_in(&it[at..], false)
        {
            let (start, end) = (at + range.start, at + range.end);
            for s in &it[at..start] {
                self.visit_statement(s);
            }
            let span = Span::new(it[start].span().start, it[end - 1].span().end);
            let (around, switches) = (self.loops, self.switches);
            let (local_finally, local_catch) = (self.local_finally, self.local_catch);
            let labels = self.labels.clone();
            let text = self.lw.in_region(&loops, |lw| {
                let mut r = Render {
                    lw,
                    edits: Vec::new(),
                    depth: 0,
                    loops: around,
                    switches,
                    labels,
                    local_finally,
                    local_catch,
                    steps: false,
                    refusal: None,
                };
                for s in &it[start..end] {
                    r.visit_statement(s);
                }
                r.text(span)
            });
            match text {
                Ok(text) => self.edits.push((span.start, span.end, text)),
                Err(why) => self.refusal = Some(why),
            }
            at = end;
        }
        for s in &it[at..] {
            self.visit_statement(s);
        }
    }
    fn visit_expression_statement(&mut self, it: &oxc_ast::ast::ExpressionStatement<'a>) {
        if self.steps
            && self.depth == 0
            && let Expression::YieldExpression(y) = &it.expression
            && !y.delegate
        {
            match self.lw.yield_step(y) {
                Ok((text, _)) => {
                    (self.edits).push((it.span.start, it.span.end, format!("{{ {text} }}")));
                }
                Err(e) => self.refusal = Some(e),
            }
            return;
        }
        walk::walk_expression_statement(self, it);
    }
    fn visit_yield_expression(&mut self, it: &oxc_ast::ast::YieldExpression<'a>) {
        if self.steps && self.depth == 0 {
            self.refusal = Some("yield in an expression");
            return;
        }
        walk::walk_yield_expression(self, it);
    }
    fn visit_variable_declaration(&mut self, it: &VariableDeclaration<'a>) {
        let hoisted = self.steps
            && self.depth == 0
            && it.declarations.iter().any(|d| {
                let BindingPattern::BindingIdentifier(id) = &d.id else {
                    return false;
                };
                (id.symbol_id.get()).is_some_and(|s| self.lw.hoisted_syms.contains(&s))
            });
        if !hoisted {
            walk::walk_variable_declaration(self, it);
            return;
        }
        // `let a = 1, b;` → `a = 1, b = void 0;`
        let mut at = it.span.start;
        for d in &it.declarations {
            let name = match self.lw.binding_name(&d.id) {
                Ok(name) => name,
                Err(e) => {
                    self.refusal = Some(e);
                    return;
                }
            };
            let id = d.id.span();
            if at == it.span.start {
                self.edits.push((at, id.start, String::new()));
                at = id.end;
            }
            match &d.init {
                Some(init) => {
                    self.edits.push((id.start, id.end, name));
                    self.visit_expression(init);
                }
                None => (self.edits).push((id.start, id.end, format!("{name} = void 0"))),
            }
        }
    }
    fn visit_function(&mut self, it: &oxc_ast::ast::Function<'a>, flags: ScopeFlags) {
        self.depth += 1;
        walk::walk_function(self, it, flags);
        self.depth -= 1;
    }
    fn visit_arrow_function_expression(&mut self, it: &oxc_ast::ast::ArrowFunctionExpression<'a>) {
        self.depth += 1;
        walk::walk_arrow_function_expression(self, it);
        self.depth -= 1;
    }
    fn visit_class(&mut self, it: &oxc_ast::ast::Class<'a>) {
        self.depth += 1;
        walk::walk_class(self, it);
        self.depth -= 1;
    }
    fn visit_identifier_reference(&mut self, it: &oxc_ast::ast::IdentifierReference<'a>) {
        if let Some(n) = self.renamed(it) {
            self.edits.push((it.span.start, it.span.end, n));
        }
    }
    fn visit_object_property(&mut self, it: &oxc_ast::ast::ObjectProperty<'a>) {
        if it.shorthand
            && let Expression::Identifier(id) = &it.value
            && let Some(n) = self.renamed(id)
        {
            self.edits
                .push((it.span.start, it.span.end, format!("{}: {n}", id.name)));
            return;
        }
        walk::walk_object_property(self, it);
    }
    fn visit_assignment_target_property_identifier(
        &mut self,
        it: &oxc_ast::ast::AssignmentTargetPropertyIdentifier<'a>,
    ) {
        if self.renamed(&it.binding).is_some() {
            self.refusal = Some("shorthand assignment pattern");
            return;
        }
        walk::walk_assignment_target_property_identifier(self, it);
    }
    fn visit_return_statement(&mut self, it: &oxc_ast::ast::ReturnStatement<'a>) {
        if self.depth > 0 {
            walk::walk_return_statement(self, it);
            return;
        }
        let value = match &it.argument {
            Some(a) => self.sub_expr(a),
            None => "void 0".into(),
        };
        // A copied `finally` runs before the completion, as in the generator.
        let verbatim = self.loops + self.switches > 0;
        let (local_finally, local_catch) = (self.local_finally > 0, self.local_catch > 0);
        match (self.lw).return_text(&value, verbatim, local_finally, local_catch) {
            Ok(t) if t.starts_with("return ") => self.edits.push((it.span.start, it.span.end, t)),
            Ok(t) => self
                .edits
                .push((it.span.start, it.span.end, format!("{{ {t} }}"))),
            Err(e) => self.refusal = Some(e),
        }
    }
    fn visit_break_statement(&mut self, it: &oxc_ast::ast::BreakStatement<'a>) {
        if self.depth > 0 {
            return;
        }
        let local = match &it.label {
            Some(l) => self.labels.iter().any(|x| x == l.name.as_str()),
            None => self.loops + self.switches > 0,
        };
        if !local {
            let label = it.label.as_ref().map(|l| l.name.to_string());
            self.jump(it.span, label.as_deref(), false);
        }
    }
    fn visit_continue_statement(&mut self, it: &oxc_ast::ast::ContinueStatement<'a>) {
        if self.depth > 0 {
            return;
        }
        let local = match &it.label {
            Some(l) => self.labels.iter().any(|x| x == l.name.as_str()),
            None => self.loops > 0,
        };
        if !local {
            let label = it.label.as_ref().map(|l| l.name.to_string());
            self.jump(it.span, label.as_deref(), true);
        }
    }
    fn visit_labeled_statement(&mut self, it: &oxc_ast::ast::LabeledStatement<'a>) {
        self.labels.push(it.label.name.to_string());
        walk::walk_labeled_statement(self, it);
        self.labels.pop();
    }
    fn visit_while_statement(&mut self, it: &oxc_ast::ast::WhileStatement<'a>) {
        self.loops += 1;
        walk::walk_while_statement(self, it);
        self.loops -= 1;
    }
    fn visit_do_while_statement(&mut self, it: &oxc_ast::ast::DoWhileStatement<'a>) {
        self.loops += 1;
        walk::walk_do_while_statement(self, it);
        self.loops -= 1;
    }
    fn visit_for_statement(&mut self, it: &oxc_ast::ast::ForStatement<'a>) {
        self.loops += 1;
        walk::walk_for_statement(self, it);
        self.loops -= 1;
    }
    fn visit_for_in_statement(&mut self, it: &oxc_ast::ast::ForInStatement<'a>) {
        self.loops += 1;
        walk::walk_for_in_statement(self, it);
        self.loops -= 1;
    }
    fn visit_for_of_statement(&mut self, it: &oxc_ast::ast::ForOfStatement<'a>) {
        if self.steps && self.depth == 0 && self.lw.has_yield(it.span) {
            // Leaving it would end the iteration.
            self.refusal = Some("a loop that may turn without a yield");
            return;
        }
        self.loops += 1;
        walk::walk_for_of_statement(self, it);
        self.loops -= 1;
    }
    fn visit_switch_statement(&mut self, it: &oxc_ast::ast::SwitchStatement<'a>) {
        self.switches += 1;
        walk::walk_switch_statement(self, it);
        self.switches -= 1;
    }
    fn visit_try_statement(&mut self, it: &oxc_ast::ast::TryStatement<'a>) {
        if self.steps && self.depth == 0 && self.lw.has_yield(it.span) {
            // Its handlers are states.
            self.refusal = Some("a loop that may turn without a yield");
            return;
        }
        if self.depth > 0 {
            walk::walk_try_statement(self, it);
            return;
        }
        if it.finalizer.is_none() {
            self.local_catch += 1;
            self.visit_block_statement(&it.block);
            self.local_catch -= 1;
            if let Some(h) = &it.handler {
                self.visit_catch_clause(h);
            }
            return;
        }
        self.local_finally += 1;
        self.visit_block_statement(&it.block);
        if let Some(h) = &it.handler {
            self.visit_catch_clause(h);
        }
        self.local_finally -= 1;
        if let Some(f) = &it.finalizer {
            self.visit_block_statement(f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lower(body: &str) -> Result<String, Refusal> {
        lower_async(
            body,
            "|n",
            "function f(i) {",
            &HashSet::default(),
            false,
            &|library, name| library == "L$m" && name == "C",
        )
    }

    fn lower_iterator(body: &str) -> Result<String, Refusal> {
        lower_sync_star(
            body,
            0,
            "function f(n, rest) {",
            &HashSet::default(),
            &|_, _| false,
        )
    }

    #[test]
    fn an_await_hands_over_the_completer_when_the_program_writes_futures() {
        let out = lower_async(
            "return (yield L$m.leaf(i));\n",
            "|n",
            "function f(i) {",
            &HashSet::default(),
            true,
            &|_, _| false,
        )
        .unwrap();
        assert!(
            out.contains("return async._asyncAwait(L$m.leaf(i), t$body, t$completer);"),
            "{out}"
        );
    }

    #[test]
    fn the_class_of_a_static_call_stays_in_the_call() {
        let out = lower("L$m.C.from(i, (yield 1));\n").unwrap();
        assert!(out.contains("L$m.C.from("), "{out}");
        let out = lower("L$m.c.from(i, (yield 1));\n").unwrap();
        assert!(out.contains("t$t$1 = L$m.c;"), "{out}");
    }

    #[test]
    fn straight_awaits_need_no_loop() {
        let out = lower(
            "let a = (yield L$m.leaf(i));\nlet b = (yield L$m.leaf(i + 1));\nreturn a + b;\n",
        )
        .unwrap();
        assert!(out.contains("switch (t$goto) {\ncase 0:\n"), "{out}");
        assert!(!out.contains("while (true)"), "{out}");
        assert!(
            out.contains("t$goto = 1; return async._asyncAwait(L$m.leaf(i), t$body);"),
            "{out}"
        );
        assert!(out.contains("a = t$res;"), "{out}");
        assert!(
            out.contains("return async._asyncReturn(a + b, t$completer);"),
            "{out}"
        );
        assert!(out.contains(", t$goto = 0, a, b;"), "{out}");
    }

    /// An error of the delivery of the result goes to the caller (JS345).
    #[test]
    fn the_handlers_of_the_body_do_not_take_an_error_of_the_delivery() {
        let out = lower("(yield f());\n").unwrap();
        let fail = "if (t$code === 1) { async._undelivered = false; \
                    try { return async._asyncRethrow(t$res, t$completer); } \
                    catch (t$x) { async._undelivered = true; throw t$x; } }\n";
        assert!(out.contains(fail), "{out}");
        // A step with a handler gives it the error, and takes the mark first.
        let out = lower("try {\n  (yield f());\n} catch (e) {\n  g();\n}\n").unwrap();
        let taken = "if (t$code === 1) { async._undelivered = false; t$err = t$res;";
        assert!(out.contains(taken), "{out}");
        // A `try` without an `await` stays one of JavaScript: the function has no handler.
        let body = "(yield f());\ntry {\n  return g();\n} catch (e) {\n  return 2;\n}\n";
        let out = lower(body).unwrap();
        assert!(out.contains(fail), "{out}");
        assert!(out.contains("{ t$ret = g(); t$goto = 2; break; }"), "{out}");
        assert!(
            out.contains("case 2:\nreturn async._asyncReturn(t$ret, t$completer);"),
            "{out}"
        );
        let handler = "return async._asyncReturn(2, t$completer);";
        assert!(out.contains(handler), "{out}");
    }

    #[test]
    fn values_read_before_an_await_are_kept() {
        let out = lower("let s = 0;\nfor (let k = 0; k < 3; (k = k + 1)) {\n  (s = s + (yield f(k)));\n}\nreturn s;\n")
            .unwrap();
        assert!(out.contains("t$t$1 = s;"), "{out}");
        assert!(out.contains("s = t$t$1 + t$res;"), "{out}");
        assert!(out.contains("while (true)"), "{out}");
    }

    #[test]
    fn try_finally_routes_returns_and_errors() {
        let out = lower("try {\n  (yield f());\n  return 1;\n} finally {\n  g();\n}\n").unwrap();
        assert!(out.contains("t$handler"), "{out}");
        assert!(out.contains("t$next.push("), "{out}");
        assert!(out.contains("t$ret = 1;"), "{out}");
        assert!(out.contains("t$goto = t$next.pop(); break;"), "{out}");
    }

    #[test]
    fn inlines_the_emitter_iife() {
        let out = lower(
            "let t$0;\nf((yield* (function*() {\nt$0 = [];\nfor (let x of l) {\n  t$0.push((yield x));\n}\nreturn t$0;\n}).call(this)));\n",
        )
        .unwrap();
        assert!(!out.contains("function*"), "{out}");
        assert!(out.contains("t$t$2.push(t$res);"), "{out}");
        assert!(out.contains("f(t$t$1);"), "{out}");
    }

    #[test]
    fn a_sync_star_body_steps_an_iterator() {
        let out = lower_iterator(
            "for (let i = 0; i < n; i = i + 1) {\n  yield i;\n}\nyield async._IterationMarker.yieldStar(rest);\n",
        )
        .unwrap();
        assert!(
            out.starts_with("{\nlet t$goto = 0, i;\nreturn (t$it, ") && out.ends_with("};\n}\n"),
            "{out}"
        );
        assert!(out.contains("return t$it[_current] = i, 1;"), "{out}");
        assert!(out.contains("return t$it[_yieldStar](rest);"), "{out}");
        // An iterable with effects comes before the end of the step.
        let call = lower_iterator("yield async._IterationMarker.yieldStar(f());\n").unwrap();
        let (value, step) = call.split_once("t$res = f();\n").unwrap();
        assert!(!value.contains("t$goto = 1"), "{call}");
        assert!(
            step.starts_with("t$goto = 1; return t$it[_yieldStar](t$res);"),
            "{call}"
        );
        assert!(
            out.contains("if (t$code === 1) return t$it[_datum] = t$res, 3;"),
            "{out}"
        );
        assert!(out.contains("return 0;"), "{out}");
        assert!(!out.contains("t$completer"), "{out}");
    }

    #[test]
    fn a_variable_that_is_only_written_does_not_count() {
        let start = |write: &str| {
            let out = lower_iterator(&format!(
                "let i = 0, d = 0;\nwhile (i < n) {{\n  {write}\n  yield i;\n  i = i + 1;\n}}\n"
            ))
            .unwrap();
            out.split_once(";\n").unwrap().0.to_string()
        };
        assert_eq!(start("d = i;"), "{\nlet t$goto = 0, i, d");
        // The minifier keeps the ones with another use.
        assert_eq!(start("d = d + i;"), "var t$goto = 0, i, d");
        assert_eq!(start("d += i;"), "var t$goto = 0, i, d");
        assert!(reads("g(a, x);", "x") && reads("x === 1", "x") && reads("x = x$1 + x;", "x"));
        assert!(!reads("x = x$1; t$x = 2;", "x"));
    }

    #[test]
    fn a_sync_star_return_runs_the_finally() {
        let out = lower_iterator("try {\n  yield 1;\n  return;\n} finally {\n  g();\n}\n").unwrap();
        assert!(out.contains("t$next.push("), "{out}");
        assert!(out.contains("return t$it[_datum] = t$err, 3;"), "{out}");
        assert!(!out.contains("t$ret"), "{out}");
    }

    #[test]
    fn a_loop_that_may_turn_without_a_yield_stays_a_loop() {
        let out = lower_iterator(
            "let h = 1;\nfor (let i = 0; i < n; i = i + 1) {\n  h = h * 31 + i;\n  if (h % 7 === 0) {\n    yield i;\n  }\n}\n",
        )
        .unwrap();
        assert!(
            out.starts_with("var t$goto = 0, h, i;\nreturn (t$it, ") && out.ends_with("}\n};\n"),
            "{out}"
        );
        assert!(out.contains("let h$1 = h - 0, i$1 = i - 0;\n"), "{out}");
        assert!(out.contains("for (; i$1 < n; i$1 = i$1 + 1) {"), "{out}");
        assert!(
            out.contains(
                "{ t$goto = 4; h = h$1; i = i$1; return t$it[_current] = i$1, 1; }\n  }\n}\nh = h$1; i = i$1;\n}\nt$goto = 3; break;\ncase 4:\n"
            ),
            "{out}"
        );
        // Nothing in it may step the iterator again.
        assert!(!out.contains("t$busy"), "{out}");
        // After the `yield`, only the rest of the turn.
        assert_eq!(out.matches("h * 31").count(), 0, "{out}");
        assert_eq!(out.matches("h$1 * 31").count(), 1, "{out}");
        // A value that writes a variable of the loop comes before it is kept.
        let out =
            lower_iterator("while (n > 0) {\n  if (g()) {\n    yield i++;\n  }\n}\n").unwrap();
        assert!(out.contains("return t$it[_current] = i++, 1;"), "{out}");
        let out =
            lower_iterator("let i = 0;\nwhile (i < n) {\n  if (g()) {\n    yield i++;\n  }\n}\n")
                .unwrap();
        assert!(
            out.contains(
                "{ t$res = i$1++;\nt$goto = 3; t$busy = false; i = i$1; return t$it[_current] = t$res, 1; }"
            ),
            "{out}"
        );
    }

    #[test]
    fn a_value_that_runs_code_comes_before_the_end_of_the_step() {
        let out = lower_iterator(
            "let i = 0;\nwhile (i < n) {\n  i = i + 1;\n  if (g()) {\n    yield h(i);\n  }\n}\n",
        )
        .unwrap();
        assert!(
            out.contains(
                "{ t$res = h(i$1);\nt$goto = 3; t$busy = false; i = i$1; return t$it[_current] = t$res, 1; }"
            ),
            "{out}"
        );
        assert!(
            out.contains("if (t$busy) return t$it[_datum] = new globalThis.TypeError("),
            "{out}"
        );
        // With nothing kept, the state comes first, as in dart2js.
        let out = lower_iterator("yield h(n);\n").unwrap();
        assert!(
            out.contains("t$goto = 1; return t$it[_current] = h(n), 1;"),
            "{out}"
        );
    }

    #[test]
    fn a_loop_that_yields_in_every_turn_is_states() {
        let out = lower_iterator(
            "for (let i = 0; i < n; i = i + 1) {\n  try {\n    yield i;\n  } finally {\n    g();\n  }\n  if (i % 2 === 1) {\n    continue;\n  }\n  g();\n}\n",
        )
        .unwrap();
        assert!(!out.contains("for ("), "{out}");
    }

    #[test]
    fn a_loop_between_two_yields_has_variables_of_its_own() {
        let out = lower_iterator(
            "let h = 7, j = 0;\nwhile (true) {\n  for (let k = 0; k < n; k = k + 1) {\n    h = h + k;\n  }\n  j = j + 1;\n  yield h;\n}\n",
        )
        .unwrap();
        assert!(
            out.contains("{\nlet h$1 = h - 0;\nfor (let k = 0; k < n; k = k + 1) {\n    h$1 = h$1 + k;\n  }\nh = h$1;\n}\nj = j + 1;\n"),
            "{out}"
        );
        assert!(
            out.contains("return t$it[_current] = h, 1;") && !out.contains("t$busy"),
            "{out}"
        );
        // With what is set just before it.
        let out = lower_iterator(
            "while (true) {\n  let h = 7;\n  for (let k = 0; k < n; k = k + 1) {\n    h = h + k;\n  }\n  yield h;\n}\n",
        )
        .unwrap();
        assert!(out.contains("{\nlet h$1;\nh$1 = 7;\nfor ("), "{out}");
        // In a block that is copied, only the loop: the rest reads `r`.
        let out = lower_iterator(
            "let h = 7;\nyield h;\nif (n > 1) {\n  let r = 0;\n  for (let k = 0; k < n; k = k + 1) {\n    h = h + k;\n    r = r + k;\n  }\n  g(r);\n}\n",
        )
        .unwrap();
        assert!(
            out.contains("  let r = 0;\n  {\nlet h$1 = h - 0;\nfor (")
                && out.contains("h = h$1;\n}\n  g(r);\n"),
            "{out}"
        );
        // A way out of the loop gives the variables back.
        let out = lower_iterator(
            "let h = 7;\na: while (true) {\n  for (let k = 0; k < 9; k = k + 1) {\n    h = h + k;\n    if (h > n) {\n      break a;\n    }\n  }\n  yield h;\n}\n",
        )
        .unwrap();
        assert!(
            out.contains("{ h = h$1; t$goto = 2; continue t$sm; }"),
            "{out}"
        );
        // Also to a block, which is not a loop.
        let out = lower_iterator(
            "let h = 7;\nb: {\n  for (let k = 0; k < 9; k = k + 1) {\n    h = h + k;\n    if (h > n) {\n      break b;\n    }\n  }\n  yield h;\n}\ng(h);\n",
        )
        .unwrap();
        assert!(
            out.contains("{ h = h$1; t$goto = 1; continue t$sm; }"),
            "{out}"
        );
        // Not through a `finally` that may still write them.
        assert_eq!(
            lower_iterator(
                "let h = 7;\nb: {\n  for (let k = 0; k < 9; k = k + 1) {\n    try {\n      break b;\n    } finally {\n      h = h + k;\n    }\n  }\n  yield h;\n}\n"
            ),
            Err("jump out of a loop through its finally")
        );
        // A closure shares the variable itself.
        let out = lower_iterator(
            "let h = 7;\ng(() => h);\nfor (let k = 0; k < n; k = k + 1) {\n  h = h + k;\n}\nyield h;\n",
        )
        .unwrap();
        assert!(!out.contains("h$1") && !out.contains("t$busy"), "{out}");
    }

    #[test]
    fn a_jump_that_leaves_a_loop_is_not_another_turn() {
        let inner = |label: &str, jump: &str| {
            lower_iterator(&format!(
                "let h = 7;\n{label}while (h < n) {{\n  for (let k = 0; k < 9; k = k + 1) {{\n    h = h + k;\n    if (h > 99) {{\n      {jump}\n    }}\n  }}\n  yield h;\n}}\n"
            ))
            .unwrap()
        };
        let is_loop = |out: &str| out.contains("while (h$1 < n)");
        for jump in ["break a;", "break;", "continue;", "return;"] {
            let out = inner("a: ", jump);
            assert!(!is_loop(&out), "{jump}: {out}");
        }
        let out = inner("a: ", "continue a;");
        assert!(is_loop(&out) && out.contains("continue a;"), "{out}");
        // Of two loops, a jump of the inner one to the outer one is a turn of that one.
        let nested = |jump: &str| {
            lower_iterator(&format!(
                "let h = 7;\na: while (h < n) {{\n  do {{\n    for (let k = 0; k < 9; k = k + 1) {{\n      h = h + k;\n      if (h > 99) {{\n        {jump}\n      }}\n    }}\n    yield h;\n  }} while (h < 50);\n  yield 1;\n}}\n"
            ))
            .unwrap()
        };
        let out = nested("continue a;");
        assert!(is_loop(&out) && out.contains("do {"), "{out}");
        let out = nested("break a;");
        assert!(!is_loop(&out) && !out.contains("do {"), "{out}");
        // A jump over a `yield` of the same turn leads to another one.
        let out = lower_iterator(
            "let h = 7;\nwhile (h < n) {\n  b: {\n    for (let k = 0; k < 9; k = k + 1) {\n      h = h + k;\n      if (h > 99) {\n        break b;\n      }\n    }\n    yield h;\n  }\n}\n",
        )
        .unwrap();
        assert!(is_loop(&out) && out.contains("break b;"), "{out}");
        // The states cannot go through the `finally` of a loop that computes.
        let out = lower_iterator(
            "let h = 7;\na: while (h < n) {\n  for (let k = 0; k < 9; k = k + 1) {\n    try {\n      break a;\n    } finally {\n      h = h + k;\n    }\n  }\n  yield h;\n}\ng(h);\n",
        )
        .unwrap();
        assert!(
            is_loop(&out)
                && out.contains("      break a;\n    } finally {\n      h$1 = h$1 + k;\n")
                && out.contains("h = h$1;\n}\nt$goto = 2; break;\n"),
            "{out}"
        );
    }

    #[test]
    fn a_region_tells_which_variables_are_numbers() {
        let region = |body: &str| {
            let out = lower_iterator(&format!(
                "{body}\nwhile (v < n) {{\n  if (g()) {{\n    yield v;\n  }}\n  v = v + w;\n}}\n"
            ))
            .unwrap();
            let (_, own) = out.split_once("t$busy = true;\nlet ").unwrap();
            own.split_once(";\n").unwrap().0.to_string()
        };
        let numbers = "v$1 = v - 0, w$1 = w - 0";
        assert_eq!(region("let v = 0, w = -1;"), numbers);
        assert_eq!(region("let v = n & 1, w = 1;\nw *= n;\nv++;"), numbers);
        // What is not a number, or may be a `BigInt`, stays as it is.
        let same = "v$1 = v, w$1 = w";
        assert_eq!(region("let v = 0, w = n;"), same);
        assert_eq!(region("let v = 0, w = n * n;"), same);
        assert_eq!(region("let v = 0, w = 1;\nw += \"\";"), same);
        // One may be a number when the other is not.
        assert_eq!(region("let v = null, w = 1;"), "v$1 = v, w$1 = w - 0");
        // Without a value it is not one yet.
        assert_eq!(region("let v = 0, w;\nw = 1;"), same);
        assert_eq!(region("let v = 0, w = 1;\n[w] = rest;"), same);
        assert_eq!(region("let v = 0, w = 1;\nw ??= n;"), same);
        // What the loop declares has no value from before it.
        let out = lower_iterator(
            "for (let i = 0; i < n; i = i + 1) {\n  let x = rest[i];\n  if (x > 1) {\n    yield x;\n  }\n}\n",
        )
        .unwrap();
        assert!(out.contains("let i$1 = i - 0, x$1;\n"), "{out}");
    }

    #[test]
    fn a_handler_sees_what_the_loop_wrote() {
        let out = lower_iterator(
            "let i = 0;\ntry {\n  while (i < n) {\n    i = i + 1;\n    if (g(i)) {\n      yield i;\n    }\n  }\n} catch (e) {\n  yield i;\n}\n",
        )
        .unwrap();
        assert!(
            out.contains(
                "} catch (t$x$1) { if (t$busy) { t$busy = false; i = i$1; } throw t$x$1; }\n"
            ),
            "{out}"
        );
    }

    #[test]
    fn a_loop_that_may_turn_without_a_yield_and_cannot_be_copied_keeps_the_generator() {
        for body in [
            "for (let x of rest) {\n  if (g(x)) {\n    yield x;\n  }\n}\n",
            "while (n > 0) {\n  if (g()) {\n    try {\n      yield 1;\n    } finally {\n      h();\n    }\n  }\n}\n",
        ] {
            assert_eq!(
                lower_iterator(body),
                Err("a loop that may turn without a yield")
            );
        }
        assert!(lower_iterator("for (let x of rest) {\n  yield x;\n}\n").is_ok());
    }

    #[test]
    fn only_the_marker_of_the_sdk_delegates() {
        let out = lower_iterator("yield L$m._IterationMarker.yieldStar(rest);\n").unwrap();
        assert!(
            out.contains("return t$it[_current] = L$m._IterationMarker.yieldStar(rest), 1;"),
            "{out}"
        );
        assert_eq!(
            lower_iterator("f((yield 1));\n"),
            Err("yield in an expression")
        );
    }

    #[test]
    fn a_collection_that_does_not_wait_stays_in_the_step() {
        // `i` is read by the arrow, which runs there: no binding for each step.
        let out = lower(
            "for (let i = 0; i < 3; i = i + 1) {\n  (yield f((() => {\nlet l = [];\nl.push(i);\nreturn l;\n})()));\n}\n",
        )
        .unwrap();
        assert!(out.contains("l.push(i$1);"), "{out}");
        // One that outlives it still needs its own.
        assert_eq!(
            lower(
                "for (let i = 0; i < 3; i = i + 1) {\n  (yield f((() => {\nreturn [() => i];\n})()));\n}\n"
            ),
            Err("captured loop binding")
        );
    }

    #[test]
    fn the_collection_of_a_for_initializer_declares_its_variables() {
        let out = lower(
            "for (let l = (yield* (function*() {\nt = [];\nfor (let k = 0; k < 2; k = k + 1) {\n  t.push((yield k));\n}\nreturn t;\n}).call(this)); l.length < 9;) {\n  l.push(0);\n}\n",
        )
        .unwrap();
        assert!(out.contains(", k, l"), "{out}");
        assert!(!out.contains("let k"), "{out}");
    }

    #[test]
    fn a_try_in_the_test_does_not_hide_the_body() {
        let out = lower(
            "if ((yield* (function*() {\ntry {\n  return (yield f());\n} finally {\n  g();\n}\n}).call(this))) {\n  let y = (yield h());\n  try {\n    (yield y);\n  } catch (e) {\n    k(e);\n  }\n}\n",
        )
        .unwrap();
        assert!(out.contains(", y"), "{out}");
        assert!(out.contains("t$handler = "), "{out}");
    }

    #[test]
    fn a_jump_out_of_a_try_restores_the_handler() {
        let count = |text: &str| text.matches("t$handler = ").count();
        // The `finally` restores it: the declaration, the entry of the block and
        // the one of the `finally`.
        let out = lower(
            "while (true) {\n  try {\n    (yield f());\n    break;\n  } finally {\n    g();\n  }\n}\n(yield h());\n",
        )
        .unwrap();
        assert_eq!(count(&out), 3, "{out}");
        // Nothing does it on the way when there is only a `catch`: also the two
        // targets of the loop, the `catch` and the end of the statement.
        let out = lower(
            "while (true) {\n  try {\n    (yield f());\n    break;\n  } catch (e) {\n    g(e);\n  }\n}\n(yield h());\n",
        )
        .unwrap();
        assert_eq!(count(&out), 6, "{out}");
    }

    #[test]
    fn the_handler_drops_what_an_inner_finally_left() {
        let out = lower(
            "try {\n  try {\n    (yield f());\n  } finally {\n    g();\n  }\n} catch (e) {\n  h(e);\n}\n",
        )
        .unwrap();
        assert!(out.contains("t$n$1 = t$next.length;"), "{out}");
        assert!(out.contains("t$next.length = t$n$1;"), "{out}");
        let out = lower("try {\n  (yield f());\n} finally {\n  g();\n}\n").unwrap();
        assert!(!out.contains("t$next.length"), "{out}");
    }

    #[test]
    fn refuses_what_it_does_not_handle() {
        assert_eq!(lower("f(arguments, (yield 0));\n"), Err("arguments"));
        assert!(lower("f('arguments', (yield 0));\n").is_ok());
        assert_eq!(lower("yield* g();\n"), Err("yield*"));
        assert_eq!(
            lower("for (let x of l) {\n  (yield 0);\n  fs.push(() => x);\n}\n"),
            Err("captured loop binding")
        );
        assert_eq!(lower("let {a} = (yield 0);\n"), Err("pattern declaration"));
    }

    #[test]
    fn renames_a_hoisted_name_that_is_taken() {
        let out = lower("{\n  let i = (yield 1);\n  f(i);\n}\n").unwrap();
        // `i` is the enclosing function's parameter.
        assert!(out.contains("i$1 = t$res;"), "{out}");
        assert!(out.contains("f(i$1);"), "{out}");
    }
}
