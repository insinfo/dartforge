//! The production file in parts (`docs/JS-PRODUCAO-TAMANHO.md` §24): the code
//! only the deferred imports reach leaves the initial file and goes to
//! `<file>_N.part.js`, loaded by `p.loadLibrary()`.
//!
//! The emitter marks the elements of each module and
//! `own_sdk::group_by_unit` puts the code of each unit after a
//! `//@dartforge:unit N` line. Here:
//!
//! 1. [`wrap_units`]: each such chunk becomes `$__dfp(N, function () { … });`
//!    in the place it had in its module. The chunk is now a scope of its own,
//!    but still lexically inside the module and the file: every pass of the
//!    assembly and of the minifier (property renaming, identifier renaming,
//!    inlining, removal of what nobody cites) still sees the whole program
//!    at once, so nothing a part uses is removed or renamed on one side only.
//!    The passes that move statements around ([`per_region`]) run on each
//!    region apart.
//! 2. [`localize`] (minifier only): a `var` of the scopes around the parts
//!    that only one part cites (a constant cache, a deduplicated string, a
//!    flattened member of the part's libraries) moves into that part, where
//!    the identifier renaming gives it a short name of its own.
//! 3. [`split`], on the printed file: each `$__dfp(N, F)` is cut out. What `F`
//!    cites from the scopes around it goes through *shared objects*: the
//!    names of the scope that holds every part (the file's wrapper) in one
//!    object for the whole program (`globalThis.$__dfG = () => ({a, b, …})`, which
//!    each part file binds once), and the names of a module's own scope in
//!    that site's object (`$__dfp(N, j, () => ({k, …}))`, gone when there are
//!    none). A name is passed by value when nothing ever assigns it again,
//!    and through an accessor otherwise (read and written as `E.x` in the
//!    part). The part file is `$__dfpart(N, function (G) { var {a, b} = G;
//!    return [function (L) { var {k} = L; …F… }, …]; })`: the same names
//!    rebound, so each `F` runs as it would have in place. What [`localize`]
//!    could not move yet (what the compression left) moves here.
//!
//! The loader ([`LOADER`], in the bootstrap only when there are parts) keeps
//! the objects and the bodies. `dart.loadLibrary` (patched in
//! `emit_js::sdk_patches`) receives the parts of its import, in an order where
//! a part runs after the parts it depends on, fetches the missing ones (the
//! page's `self.dartDeferredLibraryLoader` when defined, as `dart2js`; a
//! `<script>` next to the main one; `importScripts`; `require` under Node)
//! and runs them; a failure becomes a `DeferredLoadException`.
//!
//! A program without deferred imports never reaches this module.
//! `DARTFORGE_JSPROD_PARTS=0` keeps every unit in the initial file.

use oxc_ast::ast::{
    Argument, AssignmentTargetPropertyIdentifier, BindingPattern, CallExpression, Expression,
    IdentifierReference, ObjectProperty, Statement, VariableDeclarationKind,
};
use oxc_ast_visit::{Visit, walk};
use oxc_semantic::{Scoping, SemanticBuilder, SymbolId};
use oxc_span::{GetSpan, Span};
use oxc_syntax::scope::ScopeFlags;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

/// The function the initial file calls in place of each part.
pub const REGISTER: &str = "$__dfp";
/// The function each part file calls.
pub const DEFINE: &str = "$__dfpart";
/// Where the loader's file name goes: [`split`]'s caller replaces it with the
/// name of the main file (`main.dart.js`), the base of the parts' names.
pub const FILE_NAME_PLACEHOLDER: &str = "__DARTFORGE_MAIN_FILE__";
/// First line of a wrapped unit ([`wrap_units`]); `{n}` is the unit.
const BEGIN: &str = "function () { //@dartforge:part";
/// Last line of a wrapped unit.
const END: &str = "}); //@dartforge:end";

/// Whether the units after the initial one become parts
/// (`DARTFORGE_JSPROD_PARTS=0` keeps them in the initial file).
pub fn enabled() -> bool {
    std::env::var("DARTFORGE_JSPROD_PARTS").map_or(true, |v| v != "0")
}

/// Property names the loader reads on host objects: they survive property
/// renaming when there are parts.
pub const LOADER_NAMES: &[&str] = &[
    "currentScript",
    "src",
    "nonce",
    "crossOrigin",
    "onload",
    "onerror",
    "head",
    "appendChild",
    "createElement",
    "createPolicy",
    "createScriptURL",
    "trustedTypes",
    "dartDeferredLibraryLoader",
    "split",
    "slice",
    "lastIndexOf",
    "replace",
    "push",
    "join",
    "message",
    "$__dfp",
    "$__dfpart",
    "$__dfLoad",
    "$__dfG",
];

/// The loader of the parts, in the bootstrap. `$__dfLoad(list, ok, fail)`
/// loads the parts of `list` (`"3,1"`, in run order) and runs those not run
/// yet; `fail` receives the message of the `DeferredLoadException`.
pub const LOADER: &str = r#"(function () {
  var s = self, envs = {}, bodies = {}, ran = {}, waiting = {}, policy;
  var doc = typeof document == "undefined" ? null : document;
  var script = doc && doc.currentScript;
  var src = script && script.src ? ("" + script.src).replace(/[?#].*/, "") : "";
  var file = "__DARTFORGE_MAIN_FILE__";
  s.$__dfp = function (n, j, env) {
    (envs[n] || (envs[n] = {}))[j] = env;
  };
  s.$__dfpart = function (n, f) {
    bodies[n] = f;
  };
  function fetchPart(n, done) {
    if (bodies[n]) return done(null);
    var queue = waiting[n];
    if (queue) return void queue.push(done);
    queue = waiting[n] = [done];
    var name = file + "_" + n + ".part.js";
    var url = src.slice(0, src.lastIndexOf("/") + 1) + name;
    var settled = false;
    function finish(error) {
      if (settled) return;
      settled = true;
      if (!error && !bodies[n]) error = "the file did not define the part";
      delete waiting[n];
      for (var i = 0; i < queue.length; i++) {
        queue[i](error ? "Loading " + url + " failed: " + error : null);
      }
    }
    function ok() {
      finish(null);
    }
    function fail(e) {
      finish("" + (e && e.message || e || "unknown error"));
    }
    try {
      if (typeof s.dartDeferredLibraryLoader == "function") {
        s.dartDeferredLibraryLoader(url, ok, fail, "" + n);
      } else if (doc) {
        var tag = doc.createElement("script");
        if (script && script.nonce) tag.nonce = script.nonce;
        if (script && script.crossOrigin) tag.crossOrigin = script.crossOrigin;
        if (policy === void 0) {
          policy = null;
          try {
            if (s.trustedTypes && s.trustedTypes.createPolicy) {
              policy = s.trustedTypes.createPolicy("dart.deferred-loading", {
                createScriptURL: function (u) { return u; }
              });
            }
          } catch (e) {}
        }
        tag.src = policy ? policy.createScriptURL(url) : url;
        tag.onload = ok;
        tag.onerror = function () { fail("network error"); };
        doc.head.appendChild(tag);
      } else if (typeof importScripts == "function") {
        importScripts(url);
        ok();
      } else if (typeof require == "function" && typeof __dirname == "string") {
        require(require("path").join(__dirname, name));
        ok();
      } else {
        fail("no way to load a script here");
      }
    } catch (e) {
      fail(e);
    }
  }
  s.$__dfLoad = function (list, ok, fail) {
    var parts = list.split(","), left = parts.length, failed = null;
    function arrived(error) {
      if (error && failed === null) failed = error;
      if (--left) return;
      if (failed !== null) return fail(failed);
      for (var i = 0; i < parts.length; i++) {
        var n = parts[i];
        if (ran[n]) continue;
        ran[n] = true;
        var g = s.$__dfG, e = envs[n] || {}, b = bodies[n](g ? g() : {});
        for (var j = 0; j < b.length; j++) {
          var f = b[j];
          f(e[j] ? e[j]() : {});
        }
      }
      ok();
    }
    for (var i = 0; i < parts.length; i++) fetchPart(parts[i], arrived);
  };
})();
"#;

/// Whether some module body has a unit after the initial one.
pub fn has_units(body: &str) -> bool {
    body.contains("//@dartforge:unit ")
}

/// Each `//@dartforge:unit N` chunk of a module body (`own_sdk::group_by_unit`
/// puts them after the initial code) becomes `$__dfp(N, function () { … });`
/// in its place.
pub fn wrap_units(body: &str) -> String {
    let mut out = String::with_capacity(body.len() + 64);
    let mut open = false;
    for line in body.split_inclusive('\n') {
        if let Some(n) = line.trim_end().strip_prefix("//@dartforge:unit ") {
            if open {
                out.push_str(END);
                out.push('\n');
            }
            out.push_str(&format!("{REGISTER}({n}, {BEGIN}\n"));
            open = true;
            continue;
        }
        out.push_str(line);
    }
    if open {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(END);
        out.push('\n');
    }
    out
}

/// Applies `f` to the initial file (the wrapped units in it replaced by
/// placeholder comments, `initial = true`) and to the body of each wrapped
/// unit (`initial = false`), and puts the units back: the passes that gather
/// statements into one place (the rules, the resources) gather each region
/// in itself, so nothing of a part moves into the initial file, nor the other
/// way around.
pub fn per_region(js: &str, mut f: impl FnMut(&str, bool) -> String) -> String {
    if !js.contains(BEGIN) {
        return f(js, true);
    }
    let mut initial = String::with_capacity(js.len());
    let mut units: Vec<(String, String)> = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in js.split_inclusive('\n') {
        let trimmed = line.trim_end();
        if let Some(c) = current.as_mut() {
            if trimmed == END {
                units.push(current.take().unwrap_or_default());
            } else {
                c.1.push_str(line);
            }
            continue;
        }
        if trimmed.starts_with(REGISTER) && trimmed.ends_with(BEGIN) {
            initial.push_str(&format!("//@dartforge:slot {}\n", units.len()));
            current = Some((line.to_string(), String::new()));
            continue;
        }
        initial.push_str(line);
    }
    if let Some(c) = current {
        // An unterminated unit (never written so): left as it was.
        initial.push_str(&c.0);
        initial.push_str(&c.1);
    }
    let initial = f(&initial, true);
    let units: Vec<String> = units
        .into_iter()
        .map(|(head, body)| {
            let mut body = f(&body, false);
            if !body.is_empty() && !body.ends_with('\n') {
                body.push('\n');
            }
            format!("{head}{body}{END}\n")
        })
        .collect();
    let mut out =
        String::with_capacity(initial.len() + units.iter().map(String::len).sum::<usize>());
    for line in initial.split_inclusive('\n') {
        if let Some(k) = line.trim_end().strip_prefix("//@dartforge:slot ")
            && let Some(u) = k.parse::<usize>().ok().and_then(|k| units.get(k))
        {
            out.push_str(u);
            continue;
        }
        out.push_str(line);
    }
    out
}

/// A `$__dfp(N, F)` call of the source: the unit, the call and `F`.
struct Site {
    unit: u32,
    call: Span,
    function: Span,
    /// `F`'s body, without braces (an arrow's expression: the expression).
    body: Span,
    expression_body: bool,
    /// `F`'s scope (`None` without semantic analysis).
    scope: Option<oxc_semantic::ScopeId>,
}

/// `$__dfp(N, F)` with a literal `N` and a function `F`.
fn site(call: &CallExpression<'_>) -> Option<Site> {
    let Expression::Identifier(callee) = &call.callee else {
        return None;
    };
    if callee.name != REGISTER || call.arguments.len() != 2 {
        return None;
    }
    let Argument::NumericLiteral(n) = &call.arguments[0] else {
        return None;
    };
    let unit = n.value as u32;
    match &call.arguments[1] {
        Argument::FunctionExpression(f) => {
            let body = f.body.as_ref()?;
            Some(Site {
                unit,
                call: call.span,
                function: f.span,
                body: Span::new(body.span.start + 1, body.span.end - 1),
                expression_body: false,
                scope: f.scope_id.get(),
            })
        }
        Argument::ArrowFunctionExpression(f) => {
            let (body, expression_body) = match &f.body {
                oxc_ast::ast::ArrowFunctionBody::FunctionBody(b) => {
                    (Span::new(b.span.start + 1, b.span.end - 1), false)
                }
                e => (e.span(), true),
            };
            Some(Site {
                unit,
                call: call.span,
                function: f.span,
                body,
                expression_body,
                scope: f.scope_id.get(),
            })
        }
        _ => None,
    }
}

/// Finds the sites, without entering them.
struct Sites(Vec<Site>);

impl<'a> Visit<'a> for Sites {
    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if let Some(s) = site(it) {
            self.0.push(s);
            return;
        }
        walk::walk_call_expression(self, it);
    }
}

/// The spans of the parts' functions in `program`, in source order.
pub fn part_spans(program: &oxc_ast::ast::Program<'_>) -> Vec<Span> {
    let mut sites = Sites(Vec::new());
    sites.visit_program(program);
    sites.0.iter().map(|s| s.function).collect()
}

/// The index of the part (in [`part_spans`]) that contains `at`; `None`: the
/// initial file.
pub fn region(parts: &[Span], at: u32) -> Option<usize> {
    let k = parts.partition_point(|s| s.start <= at);
    (k > 0 && at < parts[k - 1].end).then(|| k - 1)
}

/// For each scope, the site it is in (`None`: the initial file). Scopes are
/// numbered parents first.
fn site_of_scopes(scoping: &Scoping, sites: &[Site]) -> Vec<Option<u32>> {
    let mut of: Vec<Option<u32>> = vec![None; scoping.scopes_len()];
    let by_scope: HashMap<usize, u32> = (sites.iter().enumerate())
        .filter_map(|(k, s)| Some((s.scope?.index(), k as u32)))
        .collect();
    for i in 0..of.len() {
        let id = oxc_semantic::ScopeId::new(i);
        of[i] = by_scope.get(&i).copied().or_else(|| {
            scoping
                .scope_parent_id(id)
                .and_then(|p| of.get(p.index()).copied().flatten())
        });
    }
    of
}

/// A declaration of the shared scope that may move into a part: `var x;`,
/// `var x = <literal>;` or `var x = t$R(<literal>);`.
struct Movable {
    declarator: Span,
    statement: Span,
}

/// The `var` declarations of statement level outside the sites, by symbol;
/// and every declarator of each such statement, in order.
struct Declarations<'s> {
    scoping: &'s Scoping,
    movable: HashMap<SymbolId, Movable>,
    statements: HashMap<u32, (Span, Vec<Span>)>,
}

fn literal(e: &Expression<'_>) -> bool {
    match e {
        Expression::StringLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_) => true,
        Expression::TemplateLiteral(t) => t.expressions.is_empty(),
        Expression::UnaryExpression(u) => {
            u.operator == oxc_syntax::operator::UnaryOperator::Void && literal(&u.argument)
        }
        _ => false,
    }
}

/// `t$R("…")`: a type evaluated from its recipe, the same object whenever it
/// is evaluated (the universe caches it) and with no other effect, so it may
/// as well be evaluated when the part runs (`own_sdk::recipe_function`;
/// `alias_recipes` declares one for each recipe cited twice).
fn recipe(e: &Expression<'_>) -> bool {
    matches!(e, Expression::CallExpression(c)
        if matches!(&c.callee, Expression::Identifier(f) if f.name == "t$R")
            && c.arguments.len() == 1
            && c.arguments[0].as_expression().is_some_and(literal))
}

impl<'a> Visit<'a> for Declarations<'_> {
    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if site(it).is_some() {
            return;
        }
        walk::walk_call_expression(self, it);
    }
    fn visit_statement(&mut self, it: &Statement<'a>) {
        if let Statement::VariableDeclaration(d) = it
            && d.kind == VariableDeclarationKind::Var
        {
            let mut all = Vec::new();
            for x in &d.declarations {
                all.push(x.span);
                if let BindingPattern::BindingIdentifier(id) = &x.id
                    && let Some(sym) = id.symbol_id.get()
                    && x.init.as_ref().is_none_or(|e| literal(e) || recipe(e))
                    && self.scoping.symbol_redeclarations(sym).is_empty()
                {
                    self.movable.insert(
                        sym,
                        Movable {
                            declarator: x.span,
                            statement: d.span,
                        },
                    );
                }
            }
            self.statements.insert(d.span.start, (d.span, all));
        }
        walk::walk_statement(self, it);
    }
}

/// The declarations that move into a part: each `var` of the scopes around
/// the parts (with no value or a literal one) that only one part cites — the
/// module's constant caches (`K1$… ??= …`), the deduplicated strings, the
/// flattened members of the libraries the part has. The part runs once, so
/// its own variable is the shared one, and the initial file stops carrying it.
/// Returns the symbol → site of each, the edits of the initial file and the
/// declaration that opens each site's body.
fn moved_declarations(
    program: &oxc_ast::ast::Program<'_>,
    scoping: &Scoping,
    sites: &[Site],
    js: &str,
) -> (HashSet<SymbolId>, Vec<Edit>, HashMap<usize, String>) {
    let of = site_of_scopes(scoping, sites);
    let mut d = Declarations {
        scoping,
        movable: HashMap::default(),
        statements: HashMap::default(),
    };
    d.visit_program(program);
    // A statement with a part inside it (a sequence in a value) stays whole.
    let holds_site = |statement: Span| {
        sites
            .iter()
            .any(|s| statement.start <= s.call.start && s.call.end <= statement.end)
    };
    let mut moved: HashSet<SymbolId> = HashSet::default();
    let mut by_site: HashMap<usize, Vec<Span>> = HashMap::default();
    let mut removed: HashSet<u32> = HashSet::default();
    let mut touched: HashSet<u32> = HashSet::default();
    for (&sym, m) in &d.movable {
        if of[scoping.symbol_scope_id(sym).index()].is_some() || holds_site(m.statement) {
            continue;
        }
        let mut only: Option<u32> = None;
        let mut any = false;
        let mut ok = true;
        for r in scoping.get_resolved_references(sym) {
            any = true;
            match of[r.scope_id().index()] {
                Some(k) if only.is_none_or(|o| o == k) => only = Some(k),
                _ => {
                    ok = false;
                    break;
                }
            }
        }
        if let (true, true, Some(k)) = (ok, any, only) {
            moved.insert(sym);
            by_site.entry(k as usize).or_default().push(m.declarator);
            removed.insert(m.declarator.start);
            touched.insert(m.statement.start);
        }
    }
    let text = |s: Span| &js[s.start as usize..s.end as usize];
    let mut edits: Vec<(u32, u32, String)> = Vec::new();
    for start in touched {
        let Some((span, all)) = d.statements.get(&start) else {
            continue;
        };
        let kept: Vec<&str> = (all.iter())
            .filter(|s| !removed.contains(&s.start))
            .map(|&s| text(s))
            .collect();
        // An emptied statement leaves `;` (it may be the body of a label or
        // stand where a statement is required).
        let new = if kept.is_empty() {
            ";".to_string()
        } else {
            format!("var {};", kept.join(","))
        };
        edits.push((span.start, span.end, new));
    }
    let openings = by_site
        .into_iter()
        .map(|(k, mut decls)| {
            decls.sort_unstable_by_key(|s| s.start);
            let list: Vec<&str> = decls.iter().map(|&s| text(s)).collect();
            (k, format!("var {};", list.join(",")))
        })
        .collect();
    (moved, edits, openings)
}

/// [`moved_declarations`] on the text the minifier compacts, before its
/// compression and renaming: a declaration that moves there becomes a local
/// of the part, which the identifier renaming then gives a short name of the
/// part's own (on the printed file, [`split`] moves the few that are left,
/// with the names they already have).
///
/// # Errors
///
/// The text is not valid JS for the parser.
pub fn localize(source: &str) -> Result<String, String> {
    if !source.contains(BEGIN) {
        return Ok(source.to_string());
    }
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, source, oxc_span::SourceType::cjs()).parse();
    if let Some(e) = parsed.diagnostics.first() {
        return Err(format!("oxc could not parse the production file: {e}"));
    }
    let program = parsed.program;
    let semantic = SemanticBuilder::new().build(&program).semantic;
    let mut sites = Sites(Vec::new());
    sites.visit_program(&program);
    let (_, mut edits, openings) =
        moved_declarations(&program, semantic.scoping(), &sites.0, source);
    if openings.is_empty() {
        return Ok(source.to_string());
    }
    for (k, declaration) in openings {
        let at = sites.0[k].body.start;
        edits.push((at, at, declaration));
    }
    edits.sort_unstable_by_key(|e| (e.0, e.1));
    let mut out = String::with_capacity(source.len());
    let mut pos = 0usize;
    for (s, e, new) in edits {
        let (s, e) = (s as usize, e as usize);
        if s < pos {
            continue;
        }
        out.push_str(&source[pos..s]);
        out.push_str(&new);
        pos = e;
    }
    out.push_str(&source[pos..]);
    Ok(out)
}

/// Collects, inside one site, the references to symbols declared outside it.
struct Citations<'s> {
    scoping: &'s Scoping,
    inside: Span,
    /// The scope whose names (and its ancestors') go in the program's
    /// shared object, and the ancestors.
    shared: &'s HashSet<oxc_semantic::ScopeId>,
    /// The parameters of the program's object and of the site's own.
    global_env: &'s str,
    local_env: &'s str,
    /// symbol → (read, written) inside the site.
    symbols: HashMap<SymbolId, (bool, bool)>,
    edits: Vec<(u32, u32, String)>,
    /// Whether each symbol is ever assigned (cache shared by the sites).
    assigned: &'s mut HashMap<SymbolId, bool>,
    /// The declarations that move into their part ([`moved_declarations`]).
    moved: &'s HashSet<SymbolId>,
}

impl Citations<'_> {
    /// The outer symbol of a reference, with the object an assigned one is
    /// reached through (`None`: never assigned, bound by value).
    fn outer(&mut self, it: &IdentifierReference<'_>) -> Option<(SymbolId, Option<String>)> {
        let r = it.reference_id.get()?;
        let sym = self.scoping.get_reference(r).symbol_id()?;
        let span = self.scoping.symbol_span(sym);
        if (span.start >= self.inside.start && span.end <= self.inside.end)
            || self.moved.contains(&sym)
        {
            return None;
        }
        let scoping = self.scoping;
        let assigned = *self
            .assigned
            .entry(sym)
            .or_insert_with(|| scoping.get_resolved_references(sym).any(|r| r.is_write()));
        let env = if self.shared.contains(&scoping.symbol_scope_id(sym)) {
            self.global_env
        } else {
            self.local_env
        };
        Some((sym, assigned.then(|| format!("{env}.{}", it.name))))
    }
    fn note(&mut self, sym: SymbolId, it: &IdentifierReference<'_>) {
        let r = it.reference_id.get().map(|r| self.scoping.get_reference(r));
        let e = self.symbols.entry(sym).or_default();
        if let Some(r) = r {
            e.0 |= r.is_read();
            e.1 |= r.is_write();
        }
    }
}

impl<'a> Visit<'a> for Citations<'_> {
    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        if let Some((sym, via)) = self.outer(it) {
            self.note(sym, it);
            if let Some(via) = via {
                self.edits.push((it.span.start, it.span.end, via));
            }
        }
    }
    fn visit_object_property(&mut self, it: &ObjectProperty<'a>) {
        if it.shorthand
            && let Expression::Identifier(id) = &it.value
            && let Some((sym, Some(via))) = self.outer(id)
        {
            self.note(sym, id);
            self.edits
                .push((it.span.start, it.span.end, format!("{}:{via}", id.name)));
            return;
        }
        walk::walk_object_property(self, it);
    }
    fn visit_assignment_target_property_identifier(
        &mut self,
        it: &AssignmentTargetPropertyIdentifier<'a>,
    ) {
        if let Some((sym, Some(via))) = self.outer(&it.binding) {
            self.note(sym, &it.binding);
            let b = &it.binding;
            self.edits
                .push((b.span.start, b.span.end, format!("{}:{via}", b.name)));
            if let Some(init) = &it.init {
                self.visit_expression(init);
            }
            return;
        }
        walk::walk_assignment_target_property_identifier(self, it);
    }
    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        // `f(x)` with an assigned `f`: `(0, E.f)(x)`, so `this` stays
        // undefined.
        if let Expression::Identifier(id) = &it.callee
            && let Some((sym, Some(via))) = self.outer(id)
        {
            self.note(sym, id);
            self.edits
                .push((id.span.start, id.span.end, format!("(0,{via})")));
            if let Some(t) = &it.type_arguments {
                self.visit_ts_type_parameter_instantiation(t);
            }
            for a in &it.arguments {
                self.visit_argument(a);
            }
            return;
        }
        walk::walk_call_expression(self, it);
    }
    fn visit_tagged_template_expression(
        &mut self,
        it: &oxc_ast::ast::TaggedTemplateExpression<'a>,
    ) {
        if let Expression::Identifier(id) = &it.tag
            && let Some((sym, Some(via))) = self.outer(id)
        {
            self.note(sym, id);
            self.edits
                .push((id.span.start, id.span.end, format!("(0,{via})")));
            self.visit_template_literal(&it.quasi);
            return;
        }
        walk::walk_tagged_template_expression(self, it);
    }
}

/// Two names for the parameters of the shared objects that appear nowhere in
/// `texts`.
fn fresh_names<'t>(texts: impl Iterator<Item = &'t str>) -> (String, String) {
    let mut words: HashSet<&str> = HashSet::default();
    for t in texts {
        words.extend(t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')));
    }
    let mut free = (0..)
        .map(|k| format!("${k}"))
        .filter(|n| !words.contains(n.as_str()));
    let a = free.next().unwrap_or_default();
    let b = free.next().unwrap_or_default();
    (a, b)
}

/// A text edit: start, end, replacement.
type Edit = (u32, u32, String);

/// What one site cites: (name, read, written, assigned anywhere, shared).
type Cited = Vec<(String, bool, bool, bool, bool)>;

/// Finds the sites and reads each one's citations as it meets it.
struct Cutter<'s> {
    scoping: &'s Scoping,
    shared: &'s HashSet<oxc_semantic::ScopeId>,
    /// The parameters of each unit's part (`fresh_names`).
    envs: &'s HashMap<u32, (String, String)>,
    assigned: HashMap<SymbolId, bool>,
    moved: &'s HashSet<SymbolId>,
    /// Per site, in source order: the site, what it cites and the edits of
    /// its body.
    found: Vec<(Site, Cited, Vec<Edit>)>,
}

impl Cutter<'_> {
    fn cut(&mut self, site: Site, citations: impl FnOnce(&mut Citations<'_>)) {
        let (global_env, local_env) = self.envs.get(&site.unit).cloned().unwrap_or_default();
        let mut c = Citations {
            scoping: self.scoping,
            inside: site.function,
            shared: self.shared,
            global_env: &global_env,
            local_env: &local_env,
            symbols: HashMap::default(),
            edits: Vec::new(),
            assigned: &mut self.assigned,
            moved: self.moved,
        };
        citations(&mut c);
        let edits = std::mem::take(&mut c.edits);
        let symbols = std::mem::take(&mut c.symbols);
        let mut cited: Cited = symbols
            .into_iter()
            .map(|(sym, (read, write))| {
                (
                    self.scoping.symbol_name(sym).to_string(),
                    read,
                    write,
                    self.assigned.get(&sym).copied().unwrap_or(false),
                    self.shared.contains(&self.scoping.symbol_scope_id(sym)),
                )
            })
            .collect();
        cited.sort_unstable();
        self.found.push((site, cited, edits));
    }
}

impl<'a> Visit<'a> for Cutter<'_> {
    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        let Some(site) = site(it) else {
            walk::walk_call_expression(self, it);
            return;
        };
        match &it.arguments[1] {
            Argument::FunctionExpression(f) => {
                self.cut(site, |c| c.visit_function(f, ScopeFlags::Function));
            }
            Argument::ArrowFunctionExpression(f) => {
                self.cut(site, |c| c.visit_arrow_function_expression(f));
            }
            _ => {}
        }
    }
}

/// Where the body of the function with scope `scope` starts (after its
/// `{`).
struct BodyOf {
    scope: oxc_semantic::ScopeId,
    at: Option<u32>,
}

impl<'a> Visit<'a> for BodyOf {
    fn visit_function(&mut self, it: &oxc_ast::ast::Function<'a>, flags: ScopeFlags) {
        if self.at.is_some() {
            return;
        }
        if it.scope_id.get() == Some(self.scope) {
            self.at = it.body.as_ref().map(|b| b.span.start + 1);
            return;
        }
        walk::walk_function(self, it, flags);
    }
    fn visit_arrow_function_expression(&mut self, it: &oxc_ast::ast::ArrowFunctionExpression<'a>) {
        if self.at.is_some() {
            return;
        }
        if it.scope_id.get() == Some(self.scope) {
            if let oxc_ast::ast::ArrowFunctionBody::FunctionBody(b) = &it.body {
                self.at = Some(b.span.start + 1);
            }
            return;
        }
        walk::walk_arrow_function_expression(self, it);
    }
}

/// The accessors and values of a shared object.
fn members(cited: &[(String, bool, bool, bool)]) -> String {
    let mut out: Vec<String> = Vec::new();
    for (name, read, write, assigned) in cited {
        if !assigned {
            out.push(name.clone());
            continue;
        }
        let v = if name == "v" { "w" } else { "v" };
        if *read || !*write {
            out.push(format!("get {name}(){{return {name}}}"));
        }
        if *write {
            out.push(format!("set {name}({v}){{{name}={v}}}"));
        }
    }
    out.join(",")
}

/// Cuts the parts out of the printed file: the initial file and, for each
/// unit, the text of `<file>_N.part.js` (see the module documentation).
/// Without sites the file comes back as it was.
///
/// The names of the scope that holds every part (the file's wrapper) go in
/// one object for the whole program, `globalThis.$__dfG` (it runs before the
/// bootstrap defines `self` under Node), which each part file
/// binds once; the names of a module's own scope go in that site's object,
/// `$__dfp(N, j, () => ({…}))` (none when it cites none).
///
/// # Errors
///
/// The text is not valid JS for the parser.
pub fn split(js: &str) -> Result<(String, Vec<(u32, String)>), String> {
    if !js.contains(REGISTER) {
        return Ok((js.to_string(), Vec::new()));
    }
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, js, oxc_span::SourceType::cjs()).parse();
    if let Some(e) = parsed.diagnostics.first() {
        return Err(format!("oxc could not parse the production file: {e}"));
    }
    let program = parsed.program;
    let semantic = SemanticBuilder::new().build(&program).semantic;
    let scoping = semantic.scoping();
    let mut sites = Sites(Vec::new());
    sites.visit_program(&program);
    if sites.0.is_empty() {
        return Ok((js.to_string(), Vec::new()));
    }
    // The deepest function (or the program) that holds every site.
    let ancestors = |s: oxc_semantic::ScopeId| -> Vec<oxc_semantic::ScopeId> {
        let mut v = Vec::new();
        let mut c = scoping.scope_parent_id(s);
        while let Some(p) = c {
            v.push(p);
            c = scoping.scope_parent_id(p);
        }
        v
    };
    let mut common: Option<Vec<oxc_semantic::ScopeId>> = None;
    for site in &sites.0 {
        let Some(scope) = site.scope else {
            return Err("a part without a scope".to_string());
        };
        let chain = ancestors(scope);
        common = Some(match common {
            None => chain,
            Some(c) => {
                let set: HashSet<_> = chain.into_iter().collect();
                c.into_iter().filter(|s| set.contains(s)).collect()
            }
        });
    }
    let common = common.unwrap_or_default();
    let holder = common
        .iter()
        .copied()
        .find(|&s| {
            let f = scoping.scope_flags(s);
            f.is_function() || f.is_top()
        })
        .unwrap_or_else(|| scoping.root_scope_id());
    let shared: HashSet<oxc_semantic::ScopeId> =
        std::iter::once(holder).chain(ancestors(holder)).collect();
    let insert_at = if holder == scoping.root_scope_id() {
        0
    } else {
        let mut b = BodyOf {
            scope: holder,
            at: None,
        };
        b.visit_program(&program);
        b.at.ok_or("the scope that holds the parts has no body")?
    };
    // The parameters of each part, fresh over all its sites.
    let mut texts: HashMap<u32, Vec<&str>> = HashMap::default();
    for site in &sites.0 {
        texts
            .entry(site.unit)
            .or_default()
            .push(&js[site.function.start as usize..site.function.end as usize]);
    }
    let envs: HashMap<u32, (String, String)> = texts
        .into_iter()
        .map(|(u, t)| (u, fresh_names(t.into_iter())))
        .collect();
    let (moved, mut initial_edits, openings) = moved_declarations(&program, scoping, &sites.0, js);
    drop(sites);
    let mut cutter = Cutter {
        scoping,
        shared: &shared,
        envs: &envs,
        assigned: HashMap::default(),
        moved: &moved,
        found: Vec::new(),
    };
    cutter.visit_program(&program);
    // name → (read, written, assigned) over every part.
    let mut program_object: std::collections::BTreeMap<String, (bool, bool, bool)> =
        Default::default();
    // unit → (shared names it binds, bodies).
    let mut parts: std::collections::BTreeMap<u32, (Vec<String>, Vec<String>)> = Default::default();
    let mut next: HashMap<u32, u32> = HashMap::default();
    for (k, (site, cited, mut edits)) in cutter.found.into_iter().enumerate() {
        let (global_env, local_env) = envs.get(&site.unit).cloned().unwrap_or_default();
        let mut local: Vec<(String, bool, bool, bool)> = Vec::new();
        let part = parts.entry(site.unit).or_default();
        for (name, read, write, assigned, global) in cited {
            if global {
                let e = program_object.entry(name.clone()).or_default();
                e.0 |= read;
                e.1 |= write;
                e.2 |= assigned;
                if !assigned && !part.0.contains(&name) {
                    part.0.push(name);
                }
            } else {
                local.push((name, read, write, assigned));
            }
        }
        let j = next.entry(site.unit).or_default();
        let index = *j;
        *j += 1;
        // The site's own object, in the initial file.
        let call = if local.is_empty() {
            "0".to_string()
        } else {
            format!(
                "{REGISTER}({},{index},()=>({{{}}}))",
                site.unit,
                members(&local)
            )
        };
        initial_edits.push((site.call.start, site.call.end, call));
        // The body, in the part file.
        let mut body = String::with_capacity((site.body.end - site.body.start) as usize + 64);
        let mut pos = site.body.start as usize;
        edits.sort_unstable_by_key(|e| (e.0, e.1));
        for (s, e, new) in &edits {
            let (s, e) = (*s as usize, *e as usize);
            if s < pos {
                continue;
            }
            body.push_str(&js[pos..s]);
            body.push_str(new);
            pos = e;
        }
        body.push_str(&js[pos..site.body.end as usize]);
        if site.expression_body {
            body.push(';');
        }
        let fixed: Vec<&str> = (local.iter())
            .filter(|l| !l.3)
            .map(|l| l.0.as_str())
            .collect();
        let bind = if fixed.is_empty() {
            String::new()
        } else {
            format!("var{{{}}}={local_env};", fixed.join(","))
        };
        let param = if local.is_empty() { "" } else { &local_env };
        let _ = global_env;
        let opening = openings.get(&k).map_or("", String::as_str);
        part.1
            .push(format!("function({param}){{{opening}{bind}{body}\n}}"));
    }
    let members_of_program: Vec<(String, bool, bool, bool)> = program_object
        .into_iter()
        .map(|(n, (r, w, a))| (n, r, w, a))
        .collect();
    initial_edits.push((
        insert_at,
        insert_at,
        format!(
            "globalThis.$__dfG=()=>({{{}}});",
            members(&members_of_program)
        ),
    ));
    initial_edits.sort_unstable_by_key(|e| (e.0, e.1));
    let mut initial = String::with_capacity(js.len());
    let mut pos = 0usize;
    for (s, e, new) in initial_edits {
        let (s, e) = (s as usize, e as usize);
        initial.push_str(&js[pos..s]);
        initial.push_str(&new);
        pos = e;
    }
    initial.push_str(&js[pos..]);
    let parts = parts
        .into_iter()
        .map(|(n, (mut shared, bodies))| {
            let (global_env, _) = envs.get(&n).cloned().unwrap_or_default();
            shared.sort_unstable();
            let bind = if shared.is_empty() {
                String::new()
            } else {
                format!("var{{{}}}={global_env};", shared.join(","))
            };
            (
                n,
                format!(
                    "{DEFINE}({n},function({global_env}){{{bind}return[{}]}});\n",
                    bodies.join(",")
                ),
            )
        })
        .collect();
    Ok((initial, parts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_become_registered_functions() {
        let body =
            "var K;\nL.a = 1;\n//@dartforge:unit 2\nL.b = K;\n//@dartforge:unit 5\nL.c = 3;\n";
        assert_eq!(
            wrap_units(body),
            format!(
                "var K;\nL.a = 1;\n$__dfp(2, {BEGIN}\nL.b = K;\n{END}\n$__dfp(5, {BEGIN}\nL.c = 3;\n{END}\n"
            )
        );
        assert_eq!(wrap_units("L.a = 1;\n"), "L.a = 1;\n");
    }

    #[test]
    fn each_region_is_rewritten_apart() {
        let js = wrap_units("a;\n//@dartforge:unit 1\nb;\n");
        let mut seen = Vec::new();
        let out = per_region(&js, |text, initial| {
            seen.push((initial, text.to_string()));
            text.replace("a;", "A;").replace("b;", "B;")
        });
        assert_eq!(out, js.replace("a;", "A;").replace("b;", "B;"));
        assert_eq!(seen[0], (true, "a;\n//@dartforge:slot 0\n".to_string()));
        assert_eq!(seen[1], (false, "b;\n".to_string()));
    }

    #[test]
    fn the_part_rebinds_what_it_cites() {
        let js = "(function(){var a=1,b,c=2;function g(){return b}\
                  $__dfp(1,function(){b=2;f(a,g(),{b});var d=c;b++;});\
                  $__dfp(1,()=>a);})();";
        let (initial, parts) = split(js).unwrap();
        assert_eq!(
            initial,
            "(function(){globalThis.$__dfG=()=>({a,get b(){return b},set b(v){b=v},g});\
             var a=1,b;function g(){return b}0;0;})();"
        );
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].0, 1);
        assert_eq!(
            parts[0].1,
            "$__dfpart(1,function($0){var{a,g}=$0;return[function(){var c=2;\
             $0.b=2;f(a,g(),{b:$0.b});var d=c;$0.b++;\n},function(){a;\n}]});\n"
        );
    }

    #[test]
    fn a_module_scope_goes_in_the_sites_own_object() {
        let js = "(function(){var t=1;(function(){var K,m=f();$__dfp(2,function(){K=t+m});g(K)})();\
                  (function(){$__dfp(2,function(){t})})()})();";
        let (initial, parts) = split(js).unwrap();
        assert_eq!(
            initial,
            "(function(){globalThis.$__dfG=()=>({t});var t=1;(function(){var K,m=f();\
             $__dfp(2,0,()=>({set K(v){K=v},m}));g(K)})();(function(){0})()})();"
        );
        assert_eq!(
            parts[0].1,
            "$__dfpart(2,function($0){var{t}=$0;return[function($1){var{m}=$1;$1.K=t+m\n},\
             function(){t\n}]});\n"
        );
    }

    #[test]
    fn an_assigned_callee_keeps_an_undefined_this() {
        let js = "var h;h=function(){};$__dfp(3,function(){h(1)});";
        let (initial, parts) = split(js).unwrap();
        assert!(
            initial.starts_with("globalThis.$__dfG=()=>({get h(){return h}});"),
            "{initial}"
        );
        assert!(parts[0].1.contains("(0,$0.h)(1)"), "{}", parts[0].1);
    }

    #[test]
    fn a_declaration_only_one_part_cites_moves_into_it() {
        let js = "(function(){var K,s=`x`,t=`y`,u=f();(function(){$__dfp(1,function(){K??=s+t+u})})();\
                  (function(){$__dfp(1,function(){t})})();g(t)})();";
        let (initial, parts) = split(js).unwrap();
        assert!(initial.contains("var t=`y`,u=f();"), "{initial}");
        assert!(initial.contains("$__dfG=()=>({t,u})"), "{initial}");
        assert!(
            parts[0].1.contains("function(){var K,s=`x`;K??=s+t+u"),
            "{}",
            parts[0].1
        );
    }

    #[test]
    fn the_minifier_moves_a_declaration_into_its_part() {
        let js = format!(
            "(function(){{var K, s=\"x\", t=\"y\", u=f();\n\
             $__dfp(1, {BEGIN}\nK ??= s + t + u;\n{END}\ng(t);}})();"
        );
        let out = localize(&js).unwrap();
        assert!(out.contains("var t=\"y\",u=f();"), "{out}");
        assert!(out.contains("{var K,s=\"x\"; //@dartforge:part"), "{out}");
    }

    #[test]
    fn a_file_without_parts_comes_back_as_it_was() {
        let js = "var a=1;f(a);";
        assert_eq!(split(js).unwrap(), (js.to_string(), Vec::new()));
    }
}
