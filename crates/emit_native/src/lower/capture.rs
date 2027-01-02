//! Capture analysis (P1): which local variables a closure or local
//! function sees from outside, and which of them live in a cell.
//!
//! The specification (§17.11 "Function Expressions", §10 "Variables") says that the
//! closure captures the **variable**, not the value: a write made after the
//! creation is seen by it, and a write of its own is seen from outside. `dartdevc`
//! and `dart2js` lower this into two classes, as here:
//!
//! * captured and **never assigned** after the declaration (the common case:
//!   a parameter, a `final`, a `var` only initialized): the value is copied into the
//!   environment when the closure is created — there is nothing to observe;
//! * captured and assigned at any point (outside or inside some
//!   closure, before or after the capture): the variable lives in a heap `Cell`
//!   from its declaration on, and both the function and the closures go through it.
//!   A local function counts as assigned (the name is bound after the
//!   closure exists — that is how it calls itself).
//!
//! The analysis is per **lowered function** (the top-level one and each closure, when
//! it is lowered): it looks at the whole body, with the nested closures, and decides the
//! cells of the variables declared in **that** function. The free variables of
//! a closure are computed at its creation, against the visible locals.
//!
//! A reference is local when the resolution says `Local`/`Parameter` or says
//! nothing (closure bodies are not inferred yet: everything in them is
//! `dynamic` and without a resolution); an identifier that resolves to a member or
//! a top-level element is never a capture. The scopes follow those of the specification:
//! block, `for` (the loop variable), `catch`, `case`, parameters.

use crate::context::Context;
use dartforge_diagnostics::Span;
use dartforge_elements::model::{FunctionElementId, UnitId};
use dartforge_frontend::ast::{
    self, CollectionElement, ExprId, ExprKind, ForInTarget, ForInit, FunctionBody, FunctionId,
    ListPatternElement, PatternId, PatternKind, StmtId, StmtKind, UnaryOp,
};
use dartforge_intern::SymbolId;
use dartforge_types::TypeId;
use dartforge_types::resolved::{MemberRef, Resolved};
use dartforge_types::table::TypeParamId;
use std::collections::{HashMap, HashSet};

/// A declaration seen by the walk: the offset of the name and the function
/// depth (0 = the analyzed function).
#[derive(Clone, Copy)]
struct Decl {
    offset: usize,
    prof: u32,
    /// The number of its scope.
    scope: usize,
}

/// The names of a scope.
struct Scope {
    names: HashMap<SymbolId, Decl>,
    number: usize,
    /// How many functions, loops and initializers of `late` variables are around it.
    level: u32,
}

/// A single walk over the body of a function, with the scope stack.
struct Walk<'x, 'a> {
    ctx: &'x Context<'a>,
    unit: UnitId,
    ast: &'x ast::Ast,
    scopes: Vec<Scope>,
    /// The number of the last scope.
    last_scope: usize,
    /// The level of the next one ([`Scope::level`]).
    level: u32,
    prof: u32,
    /// Declarations of depth 0 read or written from inside a
    /// nested function.
    captured: HashSet<usize>,
    /// Declarations of depth 0 written at some point (or local
    /// functions).
    assigned: HashSet<usize>,
    /// Names read or written without a declaration in the walk (the free
    /// variables, in order of first reference).
    free_set: Vec<SymbolId>,
    /// Those whose value it reads, or that it calls.
    read_free: HashSet<SymbolId>,
    /// Names without a declaration in the walk that it writes.
    stored_free: HashSet<SymbolId>,
    // --- direct local functions (`direct_functions.rs`) ---
    /// The open functions, from the outermost to the current one: the named local
    /// function (`Some`) or the function expression (`None`). The length is `prof`.
    stack: Vec<Option<FunctionId>>,
    /// Name (offset) of each local function declared in the walk → the function.
    local_functions: HashMap<usize, FunctionId>,
    /// Each reference to a local function: the function, whether it is the target of an
    /// `f(…)` call, and the functions crossed between the declaration and the
    /// reference.
    refs: Vec<(FunctionId, bool, Vec<Option<FunctionId>>)>,
    /// Local functions that cannot be direct because of their shape (generic,
    /// `async`/generator, optional or named parameter, reads an outer `late`).
    discarded_set: HashSet<FunctionId>,
    /// The pattern is the right side of a `||`: its variables are those that the
    /// left side declared, and the lowering has them at the offsets of the left
    /// (`FnBuilder::link_default`).
    second_side: bool,
    /// Offsets of the `late` declarations.
    lates: HashSet<usize>,
    /// The initializer of each `late` declaration that has one: a closure
    /// that reads the variable may run it (the lazy initialization), so what
    /// it reads is captured too.
    late_inits: HashMap<usize, ExprId>,
    /// The `late` initializers being walked from a closure (a recursive one
    /// is walked once).
    walking_late_inits: HashSet<usize>,
    /// Names from outside the root that are `late`.
    outside_lates: HashSet<SymbolId>,
    /// The identifier that is the target of the call being walked.
    call_target: Option<ExprId>,
    /// The direct local functions (second pass): calling them captures
    /// nothing, their name is not a variable, and what they read from outside goes by
    /// parameter — the variable only needs a cell if some escaping
    /// function also captures it.
    directs: Option<HashSet<FunctionId>>,
    /// The type parameters of the class around the function: a type with one is read from the
    /// receiver.
    class_params: &'x [TypeParamId],
    /// The walk found a use of the receiver ([`Free::receiver`]).
    receiver: bool,
    /// What [`uses_parameters_in_closure`] asks for. With it, the initializer of a `late`
    /// variable is a function, and an `assert` that is not compiled has nothing.
    nested: Option<Nested>,
}

/// The places of a body that the VM looks at for the context of its closures.
#[derive(Default)]
struct Nested {
    /// The functions of depth 1.
    functions: Vec<Span>,
    /// The `assert` statements that are not compiled.
    ignored: Vec<Span>,
    /// The scopes, by number, with a variable that a function inside them uses.
    captured: HashSet<usize>,
    /// The scopes around each nested function, from the outside in: the number and the level.
    around: HashMap<FunctionId, Vec<(usize, u32)>>,
}

/// How a name is used.
#[derive(Clone, Copy, PartialEq)]
enum Use {
    Read,
    /// What a call calls.
    Called,
    /// An assignment, which may read it first (`x += 1`).
    Written,
    /// An assignment that never reads it: of a pattern.
    Stored,
}

/// What the variables of a pattern are.
#[derive(Clone, Copy, PartialEq)]
enum Names {
    /// New variables: `var (a, b) = …`, `case (var a, int b)`.
    Declared,
    /// Existing variables that it writes: `(a, b) = …`.
    Assigned,
}

impl<'x, 'a> Walk<'x, 'a> {
    fn new(ctx: &'x Context<'a>, unit: UnitId, ast: &'x ast::Ast) -> Self {
        Self {
            ctx,
            unit,
            ast,
            scopes: vec![Scope {
                names: HashMap::new(),
                number: 0,
                level: 0,
            }],
            last_scope: 0,
            level: 0,
            prof: 0,
            captured: HashSet::new(),
            assigned: HashSet::new(),
            free_set: Vec::new(),
            read_free: HashSet::new(),
            stored_free: HashSet::new(),
            stack: Vec::new(),
            local_functions: HashMap::new(),
            refs: Vec::new(),
            discarded_set: HashSet::new(),
            second_side: false,
            lates: HashSet::new(),
            late_inits: HashMap::new(),
            walking_late_inits: HashSet::new(),
            outside_lates: HashSet::new(),
            call_target: None,
            directs: None,
            class_params: &[],
            receiver: false,
            nested: None,
        }
    }

    /// A type that the code needs when it runs.
    fn reads_type(&mut self, t: Option<TypeId>) {
        self.receiver = self.receiver
            || (!self.class_params.is_empty()
                && t.is_some_and(|t| {
                    super::typed_entry::mentions_params(self.ctx, t, self.class_params)
                }));
    }

    /// The same of the types written in the code.
    fn reads_written<'t>(&mut self, written: impl IntoIterator<Item = &'t ast::TypeId>) {
        if self.class_params.is_empty() {
            return;
        }
        let ctx = self.ctx;
        let known = &ctx.bodies.units[self.unit.0 as usize].annotation_types;
        for t in written {
            self.reads_type(known.get(t).copied());
        }
    }

    fn needs_receiver(&mut self, e: ExprId) {
        self.receiver =
            self.receiver || needs_receiver(self.ctx, self.unit, self.ast, e, self.class_params);
    }

    fn open(&mut self) {
        self.last_scope += 1;
        self.scopes.push(Scope {
            names: HashMap::new(),
            number: self.last_scope,
            level: self.level,
        });
    }

    fn close(&mut self) {
        self.scopes.pop();
    }

    fn declare(&mut self, name: ast::Name) {
        let scope = self.scopes.last_mut().expect("scope");
        let d = Decl {
            offset: name.span.start,
            prof: self.prof,
            scope: scope.number,
        };
        scope.names.insert(name.sym, d);
        if !self.class_params.is_empty() {
            self.reads_type(self.ctx.local_type(self.unit, name.span.start));
        }
    }

    fn lookup(&self, sym: SymbolId) -> Option<Decl> {
        (self.scopes.iter().rev()).find_map(|e| e.names.get(&sym).copied())
    }

    /// The initializer `init` of the `late` local `sym`, which a nested function
    /// may run: its names are those of the declaration, not the ones that an
    /// inner scope hides.
    fn late_initializer(&mut self, sym: SymbolId, init: ExprId) {
        let depth = self
            .scopes
            .iter()
            .rposition(|e| e.names.contains_key(&sym))
            .map_or(self.scopes.len(), |i| i + 1);
        let inner = self.scopes.split_off(depth);
        self.expr(init);
        self.scopes.extend(inner);
    }

    /// A reference to a name (read or write) in expression `e`.
    fn reference(&mut self, e: ExprId, sym: SymbolId, writes: bool) {
        match self.ctx.get_resolved(self.unit, e) {
            None | Some(Resolved::Local(_)) | Some(Resolved::Parameter { .. }) => {}
            Some(_) => return,
        }
        self.name(
            sym,
            match writes {
                true => Use::Written,
                false if self.call_target == Some(e) => Use::Called,
                false => Use::Read,
            },
        );
    }

    /// The use of a name that is not a member or a declaration of the library.
    fn name(&mut self, sym: SymbolId, used: Use) {
        let writes = matches!(used, Use::Written | Use::Stored);
        match self.lookup(sym) {
            Some(d) => {
                if self.prof > d.prof
                    && let Some(nested) = &mut self.nested
                {
                    nested.captured.insert(d.scope);
                }
                let crossed = self.stack[(d.prof as usize).min(self.stack.len())..].to_vec();
                if let Some(&f) = self.local_functions.get(&d.offset) {
                    self.refs.push((f, used == Use::Called, crossed.clone()));
                    // The name of a direct function is not a variable.
                    if self.directs.as_ref().is_some_and(|s| s.contains(&f)) {
                        return;
                    }
                }
                if self.lates.contains(&d.offset) {
                    self.discarded_set.extend(crossed.iter().flatten().copied());
                }
                self.use_declaration(d, writes, &crossed);
                // A `late` read from a nested function may run its initializer
                // there: what the initializer reads is captured as well.
                if self.prof > d.prof
                    && used != Use::Stored
                    && let Some(&init) = self.late_inits.get(&d.offset)
                    && self.walking_late_inits.insert(d.offset)
                {
                    self.late_initializer(sym, init);
                    self.walking_late_inits.remove(&d.offset);
                }
            }
            None => {
                if self.outside_lates.contains(&sym) {
                    self.discarded_set
                        .extend(self.stack.iter().flatten().copied());
                }
                if !self.free_set.contains(&sym) {
                    self.free_set.push(sym);
                }
                if writes {
                    self.stored_free.insert(sym);
                } else {
                    self.read_free.insert(sym);
                }
            }
        }
    }

    /// A read or write of declaration `d`, seen from inside the functions
    /// `crossed`: from depth 0, it is a capture (through the environment) if
    /// some of them escapes, and a direct capture (by parameter) if all are
    /// direct local functions.
    fn use_declaration(&mut self, d: Decl, writes: bool, crossed: &[Option<FunctionId>]) {
        if d.prof != 0 {
            return;
        }
        if self.prof > 0 {
            let only_directs = self
                .directs
                .as_ref()
                .is_some_and(|s| crossed.iter().all(|f| f.is_some_and(|f| s.contains(&f))));
            // Only by direct functions: the variable stays in the frame of its
            // declarer and goes by address (`direct_functions.rs`).
            if !only_directs {
                self.captured.insert(d.offset);
            }
        }
        if writes {
            self.assigned.insert(d.offset);
        }
    }

    /// A nested function (closure or local): parameters and body one
    /// depth further. `local`: it is the declaration of a local function.
    fn function(&mut self, fid: FunctionId) {
        self.function_of(fid, false);
    }

    fn function_of(&mut self, fid: FunctionId, local: bool) {
        let f = self.ast.function(fid);
        self.note_nested(f.span);
        if let Some(nested) = &mut self.nested {
            let scopes = &self.scopes;
            // The initializer of a `late` variable is walked again where a function reads it.
            (nested.around.entry(fid))
                .or_insert_with(|| scopes.iter().map(|s| (s.number, s.level)).collect());
        }
        self.stack.push(local.then_some(fid));
        self.prof += 1;
        self.level += 1;
        self.open();
        if let Some(params) = &f.parameters {
            self.parameters(params);
        }
        self.body(&f.body);
        self.close();
        self.level -= 1;
        self.prof -= 1;
        self.stack.pop();
    }

    fn note_nested(&mut self, span: Span) {
        if let Some(nested) = self.nested.as_mut().filter(|_| self.prof == 0) {
            nested.functions.push(span);
        }
    }

    /// A default value sees none of the parameters of its own list.
    fn parameters(&mut self, params: &[ast::Parameter]) {
        for d in params.iter().filter_map(|p| p.default_value) {
            self.expr(d);
        }
        for n in params.iter().filter_map(|p| p.name) {
            self.declare(n);
        }
    }

    fn body(&mut self, body: &FunctionBody) {
        match body {
            FunctionBody::Block(s) => self.stmt(*s),
            FunctionBody::Expression(e) => self.expr(*e),
            FunctionBody::Empty | FunctionBody::Native(_) => {}
        }
    }

    fn variable_list(&mut self, list: &ast::VariableList) {
        for v in list.variables.iter() {
            match v.initializer {
                Some(i) if list.late && self.nested.is_some() => {
                    self.note_nested(self.ast.expr(i).span);
                    self.stack.push(None);
                    self.prof += 1;
                    self.level += 1;
                    self.expr(i);
                    self.level -= 1;
                    self.prof -= 1;
                    self.stack.pop();
                }
                Some(i) => self.expr(i),
                None => {}
            }
            self.declare(v.name);
            if list.late {
                self.lates.insert(v.name.span.start);
                if let Some(i) = v.initializer {
                    self.late_inits.insert(v.name.span.start, i);
                }
            }
            // Even without an explicit write, the initialization mark of a
            // `late` must be shared with the closure (with an initializer, the
            // closure may be the one that runs it).
            if list.late {
                self.assigned.insert(v.name.span.start);
            }
        }
    }

    fn stmt(&mut self, s: StmtId) {
        let ast = self.ast;
        match &ast.stmt(s).kind {
            StmtKind::Block(ss) => {
                self.open();
                for &x in ss.iter() {
                    self.stmt(x);
                }
                self.close();
            }
            StmtKind::Variables(list) => self.variable_list(list),
            StmtKind::PatternVariables { pattern, value, .. } => {
                self.expr(*value);
                self.pattern(*pattern, Names::Declared);
            }
            StmtKind::Function(fid) => {
                // The name exists before the body (recursion) and is bound after
                // the closure exists: it counts as assigned — except for the
                // direct function, whose name is not a variable.
                let f = ast.function(*fid);
                if let Some(n) = f.name {
                    self.declare(n);
                    self.local_functions.insert(n.span.start, *fid);
                    let direct = self.directs.as_ref().is_some_and(|s| s.contains(fid));
                    if self.prof == 0 && !direct {
                        self.assigned.insert(n.span.start);
                    }
                }
                let params = f.parameters.as_deref().unwrap_or(&[]);
                if !f.type_params.is_empty()
                    || f.modifier != ast::AsyncModifier::None
                    || params.iter().any(|p| {
                        p.kind != ast::ParameterKind::Required || p.default_value.is_some()
                    })
                    || !matches!(f.body, FunctionBody::Block(_) | FunctionBody::Expression(_))
                {
                    self.discarded_set.insert(*fid);
                }
                self.function_of(*fid, true);
            }
            StmtKind::Expression(e) => self.expr(*e),
            StmtKind::If {
                condition,
                case_pattern,
                guard,
                then,
                else_,
            } => {
                self.expr(*condition);
                self.open();
                if let Some(p) = case_pattern {
                    self.pattern(*p, Names::Declared);
                }
                if let Some(g) = guard {
                    self.expr(*g);
                }
                self.stmt(*then);
                self.close();
                if let Some(e) = else_ {
                    self.stmt(*e);
                }
            }
            StmtKind::For {
                init,
                condition,
                updates,
                body,
                ..
            } => {
                self.level += 1;
                self.open();
                match init {
                    Some(ForInit::Variables(l)) => self.variable_list(l),
                    Some(ForInit::Expression(e)) => self.expr(*e),
                    Some(ForInit::Pattern { pattern, value, .. }) => {
                        self.expr(*value);
                        self.pattern(*pattern, Names::Declared);
                    }
                    None => {}
                }
                if let Some(c) = condition {
                    self.expr(*c);
                }
                for &u in updates.iter() {
                    self.expr(u);
                }
                self.stmt(*body);
                self.close();
                self.level -= 1;
            }
            StmtKind::ForIn {
                target,
                iterable,
                body,
                ..
            } => {
                self.expr(*iterable);
                self.level += 1;
                self.open();
                self.for_in_target(target);
                self.stmt(*body);
                self.close();
                self.level -= 1;
            }
            StmtKind::While { condition, body } => {
                self.level += 1;
                self.expr(*condition);
                self.stmt(*body);
                self.level -= 1;
            }
            StmtKind::DoWhile { body, condition } => {
                self.level += 1;
                self.stmt(*body);
                self.expr(*condition);
                self.level -= 1;
            }
            StmtKind::Switch { value, cases } => {
                self.expr(*value);
                for c in cases.iter() {
                    self.open();
                    if let Some(p) = c.pattern {
                        self.pattern(p, Names::Declared);
                    }
                    if let Some(g) = c.guard {
                        self.expr(g);
                    }
                    for &x in c.body.iter() {
                        self.stmt(x);
                    }
                    self.close();
                }
            }
            StmtKind::Return(e) => {
                if let Some(e) = e {
                    self.expr(*e);
                }
            }
            StmtKind::Yield { value, .. } => self.expr(*value),
            StmtKind::Try {
                body,
                catches,
                finally_,
            } => {
                self.stmt(*body);
                for c in catches.iter() {
                    self.reads_written(&c.on_type);
                    self.open();
                    if let Some(n) = c.exception {
                        self.declare(n);
                    }
                    if let Some(n) = c.stack_trace {
                        self.declare(n);
                    }
                    self.stmt(c.body);
                    self.close();
                }
                if let Some(f) = finally_ {
                    self.stmt(*f);
                }
            }
            StmtKind::Labeled { body, .. } => self.stmt(*body),
            StmtKind::Assert { condition, message } => {
                if let Some(nested) = self.nested.as_mut().filter(|_| !self.ctx.enable_asserts) {
                    nested.ignored.push(ast.stmt(s).span);
                    return;
                }
                let receiver = self.receiver;
                self.expr(*condition);
                if let Some(m) = message {
                    self.expr(*m);
                }
                if !self.ctx.enable_asserts {
                    self.receiver = receiver;
                }
            }
            StmtKind::Break(_) | StmtKind::Continue(_) | StmtKind::Empty => {}
        }
    }

    fn for_in_target(&mut self, target: &ForInTarget) {
        match target {
            ForInTarget::Declared { name, .. } => self.declare(*name),
            ForInTarget::Pattern { pattern, .. } => self.pattern(*pattern, Names::Declared),
            ForInTarget::Expression(e) => self.assignment_target(*e, false),
        }
    }

    /// The target of an assignment: an identifier is a write, and also a read where
    /// the new value depends on the old one (`reads`); the rest, reads of the
    /// subexpressions.
    fn assignment_target(&mut self, e: ExprId, reads: bool) {
        if let ExprKind::Identifier(n) = &self.ast.expr(e).kind {
            self.needs_receiver(e);
            self.reference(e, n.sym, true);
            if reads && self.lookup(n.sym).is_none() && self.free_set.contains(&n.sym) {
                self.read_free.insert(n.sym);
            }
        } else {
            self.expr(e);
        }
    }

    fn pattern(&mut self, p: PatternId, names: Names) {
        let ast = self.ast;
        match &ast.pattern(p).kind {
            PatternKind::Wildcard { ty } | PatternKind::Variable { ty, .. } => {
                self.reads_written(ty)
            }
            PatternKind::Cast { ty, .. } | PatternKind::Object { ty, .. } => {
                self.reads_written([ty])
            }
            PatternKind::List { type_args, .. } | PatternKind::Map { type_args, .. } => {
                self.reads_written(type_args.iter())
            }
            _ => {}
        }
        match &ast.pattern(p).kind {
            PatternKind::Wildcard { .. } => {}
            PatternKind::Variable { name, .. } if names == Names::Assigned => {
                self.name(name.sym, Use::Stored)
            }
            PatternKind::Variable { name, .. } => {
                let other = self.second_side
                    && (self.scopes.last()).is_some_and(|s| s.names.contains_key(&name.sym));
                if !other {
                    self.declare(*name);
                }
            }
            PatternKind::Constant(e) => self.expr(*e),
            PatternKind::Relational { value, .. } => self.expr(*value),
            PatternKind::Or(a, b) => {
                self.pattern(*a, names);
                let outer = std::mem::replace(&mut self.second_side, true);
                self.pattern(*b, names);
                self.second_side = outer;
            }
            PatternKind::And(a, b) => {
                self.pattern(*a, names);
                self.pattern(*b, names);
            }
            PatternKind::NullCheck(x)
            | PatternKind::NullAssert(x)
            | PatternKind::Parenthesized(x)
            | PatternKind::Cast { pattern: x, .. } => self.pattern(*x, names),
            PatternKind::List { elements, .. } => {
                for el in elements.iter() {
                    match el {
                        ListPatternElement::Pattern(x) | ListPatternElement::Rest(Some(x)) => {
                            self.pattern(*x, names)
                        }
                        ListPatternElement::Rest(None) => {}
                    }
                }
            }
            PatternKind::Map { entries, .. } => {
                for en in entries.iter() {
                    self.expr(en.key);
                    self.pattern(en.value, names);
                }
            }
            PatternKind::Record { fields } | PatternKind::Object { fields, .. } => {
                for f in fields.iter() {
                    self.pattern(f.pattern, names);
                }
            }
        }
    }

    fn element(&mut self, el: &CollectionElement) {
        match el {
            CollectionElement::Expression(e) | CollectionElement::NullAwareExpression(e) => {
                self.expr(*e)
            }
            CollectionElement::MapEntry { key, value, .. } => {
                self.expr(*key);
                self.expr(*value);
            }
            CollectionElement::Spread { value, .. } => self.expr(*value),
            CollectionElement::If {
                condition,
                case_pattern,
                guard,
                then,
                else_,
            } => {
                self.expr(*condition);
                self.open();
                if let Some(p) = case_pattern {
                    self.pattern(*p, Names::Declared);
                }
                if let Some(g) = guard {
                    self.expr(*g);
                }
                self.element(then);
                self.close();
                if let Some(e) = else_ {
                    self.element(e);
                }
            }
            CollectionElement::For {
                init,
                condition,
                updates,
                body,
                ..
            } => {
                self.level += 1;
                self.open();
                match init {
                    Some(ForInit::Variables(l)) => self.variable_list(l),
                    Some(ForInit::Expression(e)) => self.expr(*e),
                    Some(ForInit::Pattern { pattern, value, .. }) => {
                        self.expr(*value);
                        self.pattern(*pattern, Names::Declared);
                    }
                    None => {}
                }
                if let Some(c) = condition {
                    self.expr(*c);
                }
                for &u in updates.iter() {
                    self.expr(u);
                }
                self.element(body);
                self.close();
                self.level -= 1;
            }
            CollectionElement::ForIn {
                target,
                iterable,
                body,
                ..
            } => {
                self.expr(*iterable);
                self.level += 1;
                self.open();
                self.for_in_target(target);
                self.element(body);
                self.close();
                self.level -= 1;
            }
        }
    }

    fn arguments(&mut self, a: &ast::Arguments) {
        if !self.class_params.is_empty() {
            let ctx = self.ctx;
            let types = &ctx.bodies.units[self.unit.0 as usize];
            for &t in types.instantiation(a.span.start).unwrap_or_default() {
                self.reads_type(Some(t));
            }
        }
        for x in a.args.iter() {
            self.expr(x.value);
        }
    }

    fn expr(&mut self, e: ExprId) {
        let ast = self.ast;
        self.needs_receiver(e);
        match &ast.expr(e).kind {
            ExprKind::Int(_)
            | ExprKind::Double(_)
            | ExprKind::Bool(_)
            | ExprKind::Null
            | ExprKind::Symbol(_)
            | ExprKind::CascadeTarget
            // `.id` (3.10) names a static member of the declaration of the
            // context: it does not read a local.
            | ExprKind::DotShorthand { .. }
            | ExprKind::Rethrow => {}
            ExprKind::String(s) => {
                for p in s.parts.iter() {
                    if let ast::StringPart::Interpolation(x) = p {
                        self.expr(*x);
                    }
                }
            }
            ExprKind::Identifier(n) => self.reference(e, n.sym, false),
            ExprKind::This | ExprKind::Super => {}
            ExprKind::Parenthesized(x) | ExprKind::Await(x) | ExprKind::Throw(x) => self.expr(*x),
            ExprKind::List { elements, .. } | ExprKind::SetOrMap { elements, .. } => {
                for el in elements.iter() {
                    self.element(el);
                }
            }
            ExprKind::Record {
                positional, named, ..
            } => {
                for &x in positional.iter() {
                    self.expr(x);
                }
                for (_, x) in named.iter() {
                    self.expr(*x);
                }
            }
            ExprKind::InstanceCreation { arguments, .. } => self.arguments(arguments),
            ExprKind::FunctionExpression(fid) => self.function(*fid),
            ExprKind::Property { target, .. } => self.expr(*target),
            ExprKind::Index { target, index, .. } => {
                self.expr(*target);
                self.expr(*index);
            }
            ExprKind::Call { target, arguments } => {
                let saved = self.call_target.replace(*target);
                self.expr(*target);
                self.call_target = saved;
                self.arguments(arguments);
            }
            ExprKind::TypeArguments { target, type_args } => {
                self.reads_written(type_args.iter());
                self.expr(*target);
            }
            ExprKind::Unary { op, operand } => match op {
                UnaryOp::PrefixInc | UnaryOp::PrefixDec | UnaryOp::PostfixInc | UnaryOp::PostfixDec => {
                    self.assignment_target(*operand, true)
                }
                _ => self.expr(*operand),
            },
            ExprKind::Binary { left, right, .. } => {
                self.expr(*left);
                self.expr(*right);
            }
            ExprKind::Conditional {
                condition,
                then,
                else_,
            } => {
                self.expr(*condition);
                self.expr(*then);
                self.expr(*else_);
            }
            ExprKind::Is { value, ty, .. } | ExprKind::As { value, ty } => {
                self.reads_written([ty]);
                self.expr(*value);
            }
            ExprKind::Assign { op, target, value } => {
                self.assignment_target(*target, !matches!(op, ast::AssignOp::Assign));
                self.expr(*value);
            }
            ExprKind::PatternAssign { pattern, value } => {
                self.expr(*value);
                self.pattern(*pattern, Names::Assigned);
            }
            ExprKind::Cascade {
                target, sections, ..
            } => {
                self.expr(*target);
                for &s in sections.iter() {
                    self.expr(s);
                }
            }
            ExprKind::Switch { value, cases } => {
                self.expr(*value);
                for c in cases.iter() {
                    self.open();
                    self.pattern(c.pattern, Names::Declared);
                    if let Some(g) = c.guard {
                        self.expr(g);
                    }
                    self.expr(c.body);
                    self.close();
                }
            }
        }
    }
}

/// What the analysis of a function hands to the lowering.
pub struct Captures {
    /// Offsets of the declarations of this function that live in a cell.
    pub cells: HashSet<usize>,
    /// Offsets of the declarations of this function written at some point.
    pub assigned: HashSet<usize>,
    /// The local functions (at any depth) called only
    /// directly, from inside functions that are also direct
    /// (`direct_functions.rs`).
    pub directs: HashSet<FunctionId>,
}

/// The body of a function to analyze: parameters and the executable parts.
#[derive(Clone, Copy)]
pub struct Root<'x> {
    pub parameters: &'x [ast::Parameter],
    pub body: Option<&'x FunctionBody>,
    /// The initializer list of a constructor.
    pub initializers: &'x [ast::Initializer],
}

/// The cells of the variables declared in function `root` (parameters and
/// locals of the body, outside the nested closures).
pub fn analyze(ctx: &Context, unit: UnitId, ast: &ast::Ast, root: Root) -> Captures {
    analyze_with(ctx, unit, ast, root, false, &HashSet::new())
}

/// [`analyze`]; with `with_direct`, the local functions that do not escape become
/// direct (`direct_functions.rs`): first the references to each local
/// function, and the escape analysis — only a function whose name appears
/// only as the target of an `f(…)` call, from inside the function that declares it
/// or from other direct functions, is direct (an escaping closure could call it
/// after the outer function returns, with the addresses of its
/// locals) —; then the cells with that set.
///
/// `outside_lates`: the names from outside the root (already bound captures) that are
/// `late`; a function that reads them cannot be direct either.
pub fn analyze_with(
    ctx: &Context,
    unit: UnitId,
    ast: &ast::Ast,
    root: Root,
    with_direct: bool,
    outside_lates: &HashSet<SymbolId>,
) -> Captures {
    let directs = if with_direct {
        let mut p = Walk::new(ctx, unit, ast);
        p.outside_lates = outside_lates.clone();
        p.walk(&root);
        let mut directs: HashSet<FunctionId> = p
            .local_functions
            .values()
            .copied()
            .filter(|f| !p.discarded_set.contains(f))
            .collect();
        loop {
            let before = directs.len();
            for (f, target, crossed) in &p.refs {
                if directs.contains(f)
                    && !(*target
                        && crossed
                            .iter()
                            .all(|g| g.is_some_and(|g| directs.contains(&g))))
                {
                    directs.remove(f);
                }
            }
            if directs.len() == before {
                break;
            }
        }
        directs
    } else {
        HashSet::new()
    };
    let mut p = Walk::new(ctx, unit, ast);
    p.directs = Some(directs.clone());
    p.walk(&root);
    let cells: HashSet<usize> = p.captured.intersection(&p.assigned).copied().collect();
    Captures {
        cells,
        assigned: p.assigned,
        directs,
    }
}

/// The levels of the scopes around each function nested in `root`, lowered at the level
/// `level` ([`super::fn_builder::FnBuilder::level`]), that hold a variable which some function
/// captures, from the outside in. The VM makes one context for each
/// (`LocalScope::AllocateVariables`, `runtime/vm/scopes.cc`), and the closure holds all of
/// them, whatever it uses.
pub fn scopes_around(
    ctx: &Context,
    unit: UnitId,
    ast: &ast::Ast,
    root: &Root,
    level: u32,
) -> Vec<(FunctionId, Vec<u32>)> {
    let mut walk = Walk::new(ctx, unit, ast);
    walk.nested = Some(Nested::default());
    walk.level = level;
    walk.scopes[0].level = level;
    walk.walk(root);
    let nested = walk.nested.unwrap_or_default();
    let levels = |scopes: Vec<(usize, u32)>| {
        let held = (scopes.into_iter()).filter(|(number, _)| nested.captured.contains(number));
        let mut levels: Vec<u32> = held.map(|(_, level)| level).collect();
        levels.dedup();
        levels
    };
    (nested.around.into_iter())
        .map(|(function, scopes)| (function, levels(scopes)))
        .collect()
}

impl Walk<'_, '_> {
    fn free(self) -> Free {
        Free {
            names: self.free_set,
            read: self.read_free,
            stored: self.stored_free,
            receiver: self.receiver,
        }
    }

    /// Walks the whole function `root`: parameters, initializer
    /// list and body.
    fn walk(&mut self, root: &Root) {
        self.parameters(root.parameters);
        for i in root.initializers {
            match i {
                ast::Initializer::Field { value, .. } => self.expr(*value),
                ast::Initializer::Super { arguments, .. }
                | ast::Initializer::Redirect { arguments, .. } => self.arguments(arguments),
                ast::Initializer::Assert {
                    condition, message, ..
                } => {
                    self.expr(*condition);
                    if let Some(m) = message {
                        self.expr(*m);
                    }
                }
            }
        }
        if let Some(c) = root.body {
            self.body(c);
        }
    }
}

/// A function inside the method `function` uses a parameter of it or its receiver, as the
/// VM counts them (`scope_builder.cc`): the initializer of a `late` variable is a function,
/// an `assert` counts only where it is compiled, and a type with one of `class_params`, the
/// type parameters of the class, reads the receiver. Found once: every call of the method
/// asks.
pub fn uses_parameters_in_closure(
    ctx: &Context,
    unit: UnitId,
    function: FunctionId,
    class_params: &[TypeParamId],
) -> bool {
    let memo = &ctx.parameters_in_closure_memo;
    let known = memo.read().unwrap_or_else(|e| e.into_inner());
    if let Some(&known) = known.get(&(unit, function)) {
        return known;
    }
    drop(known);
    let uses = find_parameters_in_closure(ctx, unit, function, class_params);
    let mut memo = memo.write().unwrap_or_else(|e| e.into_inner());
    memo.insert((unit, function), uses);
    uses
}

fn find_parameters_in_closure(
    ctx: &Context,
    unit: UnitId,
    function: FunctionId,
    class_params: &[TypeParamId],
) -> bool {
    let ast = &ctx.program.unit(unit).ast;
    let f = ast.function(function);
    let parameters = f.parameters.as_deref().unwrap_or(&[]);
    let mut walk = Walk::new(ctx, unit, ast);
    walk.nested = Some(Nested::default());
    walk.walk(&Root {
        parameters,
        body: Some(&f.body),
        initializers: &[],
    });
    let nested = walk.nested.unwrap_or_default();
    if nested.functions.is_empty() {
        return false;
    }
    let mut names = parameters.iter().filter_map(|p| p.name);
    if names.any(|n| walk.captured.contains(&n.span.start)) {
        return true;
    }
    let within = |start: usize, end: usize| {
        let in_one = |all: &[Span]| all.iter().any(|s| s.start <= start && end <= s.end);
        in_one(&nested.functions) && !in_one(&nested.ignored)
    };
    let of_class = |t: TypeId| super::typed_entry::mentions_params(ctx, t, class_params);
    let reads_receiver = |(i, e): (usize, &ast::Expr)| {
        within(e.span.start, e.span.end)
            && needs_receiver(ctx, unit, ast, ExprId(i as u32), class_params)
    };
    let types = &ctx.bodies.units[unit.0 as usize];
    ast.exprs.iter().enumerate().any(reads_receiver)
        || (types.local_types.iter()).any(|(at, t)| within(*at, *at) && of_class(*t))
        || (types.instantiations.iter())
            .any(|(at, all)| within(*at, *at) && all.iter().any(|t| of_class(*t)))
        || types.annotation_types.iter().any(|(written, t)| {
            let span = ast.ty(*written).span;
            within(span.start, span.end) && of_class(*t)
        })
}

/// The expression `e`, without those inside it, uses the receiver of the method around it:
/// it names it or one of its members, or makes a value whose type has one of `class_params`.
fn needs_receiver(
    ctx: &Context,
    unit: UnitId,
    ast: &ast::Ast,
    e: ExprId,
    class_params: &[TypeParamId],
) -> bool {
    let of_instance = |f: FunctionElementId| !ctx.program.functions[f.0 as usize].static_;
    match &ast.expr(e).kind {
        ExprKind::This | ExprKind::Super => true,
        ExprKind::Identifier(_) => match ctx.get_resolved(unit, e) {
            Some(Resolved::Member { member, .. }) => match member {
                MemberRef::Variable(v) => !ctx.program.variables[v.0 as usize].static_,
                MemberRef::Function(f) => of_instance(*f),
            },
            Some(Resolved::ExtensionMember { member, .. }) => of_instance(*member),
            Some(Resolved::TypeParameter(p)) => class_params.contains(p),
            // `this.name`, in an extension on a function, a record or `dynamic`.
            Some(Resolved::Dynamic) => true,
            _ => false,
        },
        ExprKind::Call { .. }
            if !matches!(ctx.get_resolved(unit, e), Some(Resolved::Constructor(_))) =>
        {
            false
        }
        ExprKind::Call { .. }
        | ExprKind::InstanceCreation { .. }
        | ExprKind::List { .. }
        | ExprKind::SetOrMap { .. }
        | ExprKind::FunctionExpression(_) => (ctx.get_type(unit, e))
            .is_some_and(|t| super::typed_entry::mentions_params(ctx, t, class_params)),
        _ => false,
    }
}

/// The names a piece of code uses without declaring them.
pub struct Free {
    /// In order of first reference.
    pub names: Vec<SymbolId>,
    /// Those whose value it reads, or that it calls.
    pub read: HashSet<SymbolId>,
    /// Those it writes (assignment, `++`/`--`, compound assignment, pattern;
    /// also from inside nested closures).
    pub stored: HashSet<SymbolId>,
    /// It uses the receiver of the method around it, as the VM counts the uses
    /// (`scope_builder.cc`): by name, or in a type with a type parameter of the class.
    pub receiver: bool,
}

/// The free variables of the nested function `fid`, in a class with the type parameters
/// `class_params`.
pub fn free_set(
    ctx: &Context,
    unit: UnitId,
    ast: &ast::Ast,
    fid: FunctionId,
    class_params: &[TypeParamId],
) -> Free {
    let mut p = Walk::new(ctx, unit, ast);
    p.class_params = class_params;
    let f = ast.function(fid);
    if let Some(params) = &f.parameters {
        p.parameters(params);
    }
    p.body(&f.body);
    p.free()
}

/// The free variables of the expression `e` (the initializer of a `late`
/// local that a closure may run).
pub fn expression_free_set(
    ctx: &Context,
    unit: UnitId,
    ast: &ast::Ast,
    e: ExprId,
    class_params: &[TypeParamId],
) -> Free {
    let mut p = Walk::new(ctx, unit, ast);
    p.class_params = class_params;
    p.expr(e);
    p.free()
}

/// The names declared outside a loop that its `body` and its `condition` use:
/// what decides whether a `for` loop is counted (`statements.rs`).
pub fn free_of_loop(
    ctx: &Context,
    unit: UnitId,
    ast: &ast::Ast,
    body: StmtId,
    condition: ExprId,
) -> Free {
    let mut p = Walk::new(ctx, unit, ast);
    p.stmt(body);
    p.expr(condition);
    p.free()
}
