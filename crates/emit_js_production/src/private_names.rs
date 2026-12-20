//! The runtime's private-name declarations grouped per library.
//!
//! Each private member of the SDK is a symbol created at load time by its own
//! declarator, `$P__rti__as = dart$$privateName(dart_rti, "_as")`; minified,
//! every one of them repeats the call around its name (`ie=v(h,`_as`),`). A
//! run of such declarators at the top of the file becomes one destructuring
//! per library:
//!
//! ```js
//! var t$V = (l, s) => s.split(" ").map(n => dart$$privateName(l, n)),
//!   [$P__rti__as, $P__rti__eval] = t$V(dart_rti, "_as _eval");
//! ```
//!
//! The same calls, in the same library order of first appearance, with the
//! same arguments: `privateName` caches one symbol per library and name, so
//! a variable that named an already declared pair becomes an alias of the
//! first one (`_as = $P__rti__as`) and still holds the same symbol. It runs on
//! the compressed tree, after `oxc` dropped the declarators nobody reads, and
//! only touches consecutive declarators of one `var` at the top level of the
//! file whose description has no space. `t$` is a prefix the emitter
//! reserves. `DARTFORGE_JSPROD_GROUP_PRIVATE_NAMES=0` turns it off.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, BindingPattern, Expression, Program, Statement, VariableDeclarator};

/// Name of the helper the grouped declarators call.
const HELPER: &str = "t$V";

/// Smallest run worth grouping: the helper costs about as much as five
/// declarators save.
const MIN_RUN: usize = 6;

/// `NAME = F(LIB, "DESC")`: the texts of a groupable declarator.
struct Declaration {
    name: String,
    callee: String,
    library: String,
    description: String,
}

/// Groups the private-name declarators of `program` in place. Returns the
/// descriptions of the runtime's declarators (those that start before
/// `runtime_end`, the SDK end marker): their literals reserved them as
/// property names, and the caller keeps them reserved.
pub fn group<'a>(
    allocator: &'a Allocator,
    program: &mut Program<'a>,
    runtime_end: u32,
) -> Vec<String> {
    let mut descriptions = Vec::new();
    let Some(body) = outer_body(program) else {
        return descriptions;
    };
    if mentions(body, HELPER) {
        return descriptions;
    }
    let mut helper: Option<String> = None;
    // Every grouped pair, with the variable that holds its symbol: a later
    // declarator of the same pair (`_as = dart$$privateName(dart_rti,
    // "_as")`, hoisted by the emitter) becomes an alias.
    let mut seen: rustc_hash::FxHashMap<(String, String), String> =
        rustc_hash::FxHashMap::default();
    for s in body.iter_mut() {
        let Statement::VariableDeclaration(v) = s else {
            continue;
        };
        let found: Vec<Option<Declaration>> = v.declarations.iter().map(declaration).collect();
        // Runs of consecutive groupable declarators with the same callee.
        let mut runs: Vec<(usize, usize)> = Vec::new();
        let mut i = 0;
        while i < found.len() {
            let Some(first) = &found[i] else {
                i += 1;
                continue;
            };
            let mut j = i + 1;
            while j < found.len() && found[j].as_ref().is_some_and(|d| d.callee == first.callee) {
                j += 1;
            }
            if j - i >= MIN_RUN && helper.as_ref().is_none_or(|h| *h == first.callee) {
                runs.push((i, j));
            }
            i = j;
        }
        let aliased = |seen: &rustc_hash::FxHashMap<(String, String), String>, k: usize| {
            found[k]
                .as_ref()
                .and_then(|d| seen.get(&(d.library.clone(), d.description.clone())))
                .map(|first| format!("{} = {first}", found[k].as_ref().map_or("", |d| &d.name)))
        };
        if runs.is_empty() && !(0..found.len()).any(|k| aliased(&seen, k).is_some()) {
            continue;
        }
        let old = std::mem::replace(&mut v.declarations, oxc_allocator::Vec::new_in(&allocator));
        let mut next_run = 0;
        for (k, d) in old.into_iter().enumerate() {
            let in_run = runs.get(next_run).is_some_and(|&(start, _)| k >= start);
            if !in_run {
                match aliased(&seen, k) {
                    Some(alias) => {
                        for g in parse_declarators(allocator, &alias) {
                            v.declarations.push(g);
                        }
                    }
                    None => v.declarations.push(d),
                }
                continue;
            }
            let (start, end) = runs[next_run];
            if k == start {
                let run: Vec<&Declaration> = found[start..end].iter().flatten().collect();
                let mut snippet = String::new();
                if helper.is_none() {
                    helper = Some(run[0].callee.clone());
                    snippet.push_str(&if bare_storage_symbols() {
                        format!(
                            "{HELPER} = (l, s) => s.split(\" \").map(n => n == \".\" ? Symbol() : {}(l, n)), ",
                            run[0].callee
                        )
                    } else {
                        format!(
                            "{HELPER} = (l, s) => s.split(\" \").map(n => {}(l, n)), ",
                            run[0].callee
                        )
                    });
                }
                snippet.push_str(&grouped(
                    &run,
                    d.span.start < runtime_end,
                    &mut descriptions,
                    &seen,
                ));
                for d in &run {
                    seen.entry((d.library.clone(), d.description.clone()))
                        .or_insert_with(|| d.name.clone());
                }
                for g in parse_declarators(allocator, &snippet) {
                    v.declarations.push(g);
                }
            }
            if k + 1 == end {
                next_run += 1;
            }
        }
    }
    descriptions
}

/// The declarators that replace one run (without `var`), separated by commas.
fn grouped<'r>(
    run: &[&'r Declaration],
    runtime: bool,
    descriptions: &mut Vec<String>,
    seen: &'r rustc_hash::FxHashMap<(String, String), String>,
) -> String {
    // Libraries in order of first appearance; a repeated pair is an alias of
    // its first variable, also when an earlier run declared it.
    let mut libraries: Vec<(&str, Vec<&str>, Vec<&str>)> = Vec::new();
    let mut first: rustc_hash::FxHashMap<(&str, &str), &str> = rustc_hash::FxHashMap::default();
    let mut aliases: Vec<(&str, &str)> = Vec::new();
    let cross_runs = bare_member_symbols_on();
    for d in run {
        let key = (d.library.as_str(), d.description.as_str());
        if let Some(f) = first.get(&key) {
            aliases.push((&d.name, f));
            continue;
        }
        if cross_runs && let Some(f) = seen.get(&(d.library.clone(), d.description.clone())) {
            aliases.push((&d.name, f.as_str()));
            continue;
        }
        first.insert(key, &d.name);
        match libraries.iter_mut().find(|(l, _, _)| *l == d.library) {
            Some((_, names, descs)) => {
                names.push(&d.name);
                descs.push(&d.description);
            }
            None => libraries.push((&d.library, vec![&d.name], vec![&d.description])),
        }
        if runtime {
            descriptions.push(d.description.clone());
        }
    }
    // A storage symbol (`C.f`, the field behind a getter) is only read and
    // written by its class's code: a fresh symbol without description
    // (`.` in the list) is the same key.
    let bare = bare_storage_symbols();
    let mut parts: Vec<String> = libraries
        .iter()
        .map(|(library, names, descs)| {
            let descs: Vec<&str> = descs
                .iter()
                .map(|d| if bare && is_storage(d) { "." } else { *d })
                .collect();
            format!(
                "[{}] = {HELPER}({library}, {})",
                names.join(", "),
                dartforge_emit_js::js::string_literal(&descs.join(" "))
            )
        })
        .collect();
    parts.extend(aliases.iter().map(|(name, to)| format!("{name} = {to}")));
    parts.join(", ")
}

/// Whether the storage symbols and the runtime's own symbols are created
/// without a description (`DARTFORGE_JSPROD_BARE_SYMBOLS=0` keeps them).
pub fn bare_storage_symbols() -> bool {
    std::env::var("DARTFORGE_JSPROD_BARE_SYMBOLS").map_or(true, |v| v != "0")
}

/// Whether a private-name description is the storage of a field (`C.f`,
/// `emit_js`'s virtual fields): a member name is an identifier, so only a
/// storage name has a period. Its symbol is never a member name, so no
/// message shows it.
fn is_storage(description: &str) -> bool {
    description.contains('.') && description != "."
}

/// Whether member symbols that are only ever property keys lose their
/// description (`DARTFORGE_JSPROD_BARE_MEMBER_SYMBOLS=0` keeps them).
pub fn bare_member_symbols_on() -> bool {
    std::env::var("DARTFORGE_JSPROD_BARE_MEMBER_SYMBOLS").map_or(true, |v| v != "0")
}

/// Turns into `.` (a fresh `Symbol()`) every description of a grouped
/// private name whose symbol is only ever used as a property key: the key of
/// a computed member access (`o[s]`, also as an assignment target) or of a
/// class member (`[s]() {}`), directly or through a top-level alias
/// (`var a = s`) that nothing reassigns.
///
/// A symbol's description is only read by code that receives the symbol as
/// a value: the dynamic-call paths (`_toSymbolName` from `_dartSymbol`, for
/// `NoSuchMethodError` and `Invocation.memberName`), the lazy-field helper
/// (whose `LateError` shows the name), `defineAccessor`, `bind`… All of them
/// get it as an argument or as an object-literal key, never as a member key,
/// so a symbol that only appears as a member key never reaches them, and a
/// fresh symbol is the same key. A pair that some other `privateName` call
/// still creates keeps its description, so that call gets the same cached
/// symbol. Runs after [`group`], on the compressed tree.
pub fn bare_member_symbols<'a>(allocator: &'a Allocator, program: &mut Program<'a>) {
    use oxc_ast_visit::Visit;
    use oxc_syntax::reference::ReferenceId;
    use oxc_syntax::symbol::SymbolId;
    use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

    /// The reference ids in member-key position, and the `privateName`
    /// calls outside the groups.
    #[derive(Default)]
    struct Keys {
        keys: HashSet<ReferenceId>,
        other_pairs: HashSet<(String, String)>,
    }
    impl Keys {
        fn key(&mut self, k: &oxc_ast::ast::PropertyKey<'_>, computed: bool) {
            if computed
                && let oxc_ast::ast::PropertyKey::Identifier(i) = k
                && let Some(r) = i.reference_id.get()
            {
                self.keys.insert(r);
            }
        }
    }
    impl<'a> Visit<'a> for Keys {
        fn visit_computed_member_expression(
            &mut self,
            it: &oxc_ast::ast::ComputedMemberExpression<'a>,
        ) {
            if let Expression::Identifier(i) = &it.expression
                && let Some(r) = i.reference_id.get()
            {
                self.keys.insert(r);
            }
            oxc_ast_visit::walk::walk_computed_member_expression(self, it);
        }
        fn visit_method_definition(&mut self, it: &oxc_ast::ast::MethodDefinition<'a>) {
            self.key(&it.key, it.computed);
            oxc_ast_visit::walk::walk_method_definition(self, it);
        }
        fn visit_property_definition(&mut self, it: &oxc_ast::ast::PropertyDefinition<'a>) {
            self.key(&it.key, it.computed);
            oxc_ast_visit::walk::walk_property_definition(self, it);
        }
        fn visit_accessor_property(&mut self, it: &oxc_ast::ast::AccessorProperty<'a>) {
            self.key(&it.key, it.computed);
            oxc_ast_visit::walk::walk_accessor_property(self, it);
        }
        fn visit_call_expression(&mut self, it: &oxc_ast::ast::CallExpression<'a>) {
            if crate::unwrap::dart_member(&it.callee) == Some("privateName")
                && let [Argument::Identifier(l), Argument::StringLiteral(d)] = &it.arguments[..]
                && let Some(description) = d.value.as_str()
            {
                self.other_pairs
                    .insert((l.name.to_string(), description.to_string()));
            }
            oxc_ast_visit::walk::walk_call_expression(self, it);
        }
    }

    let semantic = oxc_semantic::SemanticBuilder::new().build(program).semantic;
    let scoping = semantic.scoping();
    let mut keys = Keys::default();
    keys.visit_program(program);
    let Some(Statement::ExpressionStatement(e)) = program.body.first() else {
        return;
    };
    let Expression::CallExpression(c) = &e.expression else {
        return;
    };
    let mut callee = &c.callee;
    while let Expression::ParenthesizedExpression(p) = callee {
        callee = &p.expression;
    }
    let Expression::FunctionExpression(f) = callee else {
        return;
    };
    let Some(body) = f.body.as_ref() else {
        return;
    };
    // Top-level aliases `var x = y`: the reference `y` → the symbol of `x`.
    let mut aliases: HashMap<ReferenceId, SymbolId> = HashMap::default();
    // Each group call, in order: its library and its bindings (`None` for a
    // hole).
    let mut groups: Vec<(String, Vec<String>, Vec<Option<SymbolId>>)> = Vec::new();
    for s in &body.statements {
        let Statement::VariableDeclaration(v) = s else {
            continue;
        };
        for d in &v.declarations {
            match (&d.id, &d.init) {
                (BindingPattern::BindingIdentifier(x), Some(Expression::Identifier(y))) => {
                    if let (Some(sx), Some(ry)) = (x.symbol_id.get(), y.reference_id.get()) {
                        aliases.insert(ry, sx);
                    }
                }
                (BindingPattern::ArrayPattern(a), Some(Expression::CallExpression(call))) if matches!(&call.callee, Expression::Identifier(h) if h.name == HELPER) =>
                {
                    let [Argument::Identifier(l), Argument::StringLiteral(text)] =
                        &call.arguments[..]
                    else {
                        continue;
                    };
                    let bindings = a
                        .elements
                        .iter()
                        .map(|e| match e {
                            Some(BindingPattern::BindingIdentifier(b)) => b.symbol_id.get(),
                            _ => None,
                        })
                        .collect();
                    let Some(description) = text.value.as_str() else {
                        continue;
                    };
                    groups.push((
                        l.name.to_string(),
                        description.split(' ').map(str::to_string).collect(),
                        bindings,
                    ));
                }
                _ => {}
            }
        }
    }
    // A symbol whose every reference is a member key or the initializer of
    // an alias that itself qualifies, and that nothing writes.
    fn only_keys(
        s: SymbolId,
        scoping: &oxc_semantic::Scoping,
        keys: &HashSet<ReferenceId>,
        aliases: &HashMap<ReferenceId, SymbolId>,
        depth: usize,
    ) -> bool {
        depth < 4
            && scoping.get_resolved_reference_ids(s).iter().all(|&r| {
                !scoping.get_reference(r).is_write()
                    && (keys.contains(&r)
                        || aliases
                            .get(&r)
                            .is_some_and(|&a| only_keys(a, scoping, keys, aliases, depth + 1)))
            })
    }
    // A pair that two group calls create relies on `privateName`'s cache.
    let mut counts: HashMap<(&str, &str), usize> = HashMap::default();
    for (library, words, _) in &groups {
        for w in words {
            *counts.entry((library, w)).or_default() += 1;
        }
    }
    let mut plan: Vec<Option<String>> = Vec::new();
    for (library, words, bindings) in &groups {
        let mut changed = false;
        let new: Vec<&str> = words
            .iter()
            .enumerate()
            .map(|(i, w)| {
                if w == "."
                    || counts.get(&(library.as_str(), w.as_str())) != Some(&1)
                    || keys.other_pairs.contains(&(library.clone(), w.clone()))
                {
                    return w.as_str();
                }
                let bare = match bindings.get(i).copied().flatten() {
                    Some(s) => only_keys(s, scoping, &keys.keys, &aliases, 0),
                    None => true,
                };
                if bare {
                    changed = true;
                    "."
                } else {
                    w.as_str()
                }
            })
            .collect();
        plan.push(changed.then(|| new.join(" ")));
    }
    drop(semantic);
    // Rewrites the group calls' literals, in the same order. The calls left
    // with only fresh symbols become one destructuring of
    // `Array.from(Array(n), Symbol)` at the place of the first (each
    // `Symbol(undefined, i)` is a symbol without description), and the
    // helper goes when no call is left.
    let merge = std::env::var("DARTFORGE_JSPROD_MERGE_BARE_SYMBOLS").map_or(true, |v| v != "0");
    let Some(body) = outer_body(program) else {
        return;
    };
    let mut next = plan.into_iter();
    let mut merged: Vec<String> = Vec::new();
    let mut first_merged: Option<(usize, usize)> = None;
    let mut calls_left = 0usize;
    for (k, s) in body.iter_mut().enumerate() {
        let Statement::VariableDeclaration(v) = s else {
            continue;
        };
        let old = std::mem::replace(&mut v.declarations, oxc_allocator::Vec::new_in(&allocator));
        for mut d in old {
            let (BindingPattern::ArrayPattern(pattern), Some(Expression::CallExpression(call))) =
                (&d.id, &mut d.init)
            else {
                v.declarations.push(d);
                continue;
            };
            if !matches!(&call.callee, Expression::Identifier(h) if h.name == HELPER) {
                v.declarations.push(d);
                continue;
            }
            let [Argument::Identifier(_), Argument::StringLiteral(text)] = &mut call.arguments[..]
            else {
                v.declarations.push(d);
                continue;
            };
            if text.value.as_str().is_none() {
                v.declarations.push(d);
                continue;
            }
            if let Some(Some(new)) = next.next() {
                text.value = allocator.alloc_str(&new).into();
                text.raw = None;
            }
            let names: Option<Vec<String>> = pattern
                .elements
                .iter()
                .flatten()
                .map(|e| match e {
                    BindingPattern::BindingIdentifier(b) => Some(b.name.to_string()),
                    _ => None,
                })
                .collect();
            match names {
                Some(names)
                    if merge
                        && text
                            .value
                            .as_str()
                            .is_some_and(|s| s.split(' ').all(|w| w == ".")) =>
                {
                    first_merged.get_or_insert((k, v.declarations.len()));
                    merged.extend(names);
                }
                _ => {
                    calls_left += 1;
                    v.declarations.push(d);
                }
            }
        }
    }
    let Some((at, position)) = first_merged else {
        return;
    };
    if !merged.is_empty() {
        let snippet = format!(
            "[{}] = Array.from(Array({}), Symbol)",
            merged.join(", "),
            merged.len()
        );
        let Statement::VariableDeclaration(v) = &mut body[at] else {
            return;
        };
        // At the first one's place: a later initializer of the same
        // statement (a class with computed keys) already reads them.
        for (i, g) in parse_declarators(allocator, &snippet)
            .into_iter()
            .enumerate()
        {
            v.declarations.insert(position + i, g);
        }
    }
    if calls_left == 0 {
        for s in body.iter_mut() {
            if let Statement::VariableDeclaration(v) = s {
                v.declarations.retain(
                    |d| !matches!(&d.id, BindingPattern::BindingIdentifier(b) if b.name == HELPER),
                );
            }
        }
    }
    body.retain(|s| !matches!(s, Statement::VariableDeclaration(v) if v.declarations.is_empty()));
}

/// The runtime's `Symbol("name")` keys (`Symbol("sigMethod")`,
/// `Symbol("_thrownValue")`…) become `Symbol()`: each is a property key of
/// the runtime, and nothing reads its description. The extension symbols
/// (`dartx.` names) keep theirs, which `JSNoSuchMethodError` parses. Only
/// calls that start before `runtime_end` (the SDK) change.
pub fn strip_symbol_descriptions(program: &mut Program<'_>, runtime_end: u32) {
    use oxc_ast_visit::VisitMut;
    struct R {
        end: u32,
    }
    impl<'a> VisitMut<'a> for R {
        fn visit_call_expression(&mut self, it: &mut oxc_ast::ast::CallExpression<'a>) {
            if it.span.start < self.end
                && matches!(&it.callee, Expression::Identifier(i) if i.name == "Symbol")
                && it.arguments.len() == 1
                && matches!(&it.arguments[0], Argument::StringLiteral(l)
                    if !l.value.starts_with("dartx."))
            {
                it.arguments.clear();
            }
            oxc_ast_visit::walk_mut::walk_call_expression(self, it);
        }
    }
    R { end: runtime_end }.visit_program(program);
}

/// Parses `var <snippet>;` in the program's allocator and returns its
/// declarators.
fn parse_declarators<'a>(allocator: &'a Allocator, snippet: &str) -> Vec<VariableDeclarator<'a>> {
    let text = allocator.alloc_str(&format!("var {snippet};"));
    let parsed = oxc_parser::Parser::new(allocator, text, oxc_span::SourceType::cjs()).parse();
    debug_assert!(parsed.diagnostics.is_empty(), "{text}");
    let mut out = Vec::new();
    for s in parsed.program.body {
        if let Statement::VariableDeclaration(v) = s {
            out.extend(v.unbox().declarations);
        }
    }
    out
}

/// The statements of the function that wraps the whole file.
fn outer_body<'b, 'a>(
    program: &'b mut Program<'a>,
) -> Option<&'b mut oxc_allocator::Vec<'a, Statement<'a>>> {
    let Some(Statement::ExpressionStatement(e)) = program.body.first_mut() else {
        return None;
    };
    let Expression::CallExpression(c) = &mut e.expression else {
        return None;
    };
    let mut callee = &mut c.callee;
    while let Expression::ParenthesizedExpression(p) = callee {
        callee = &mut p.expression;
    }
    match callee {
        Expression::FunctionExpression(f) => f.body.as_mut().map(|b| &mut b.statements),
        _ => None,
    }
}

/// Whether an identifier named `name` appears among the top-level
/// declarations (the helper's name must be free).
fn mentions(body: &oxc_allocator::Vec<'_, Statement<'_>>, name: &str) -> bool {
    body.iter().any(|s| match s {
        Statement::VariableDeclaration(v) => v
            .declarations
            .iter()
            .any(|d| matches!(&d.id, BindingPattern::BindingIdentifier(b) if b.name == name)),
        Statement::FunctionDeclaration(f) => f.id.as_ref().is_some_and(|i| i.name == name),
        _ => false,
    })
}

/// `NAME = dart$$privateName(LIB, "DESC")` (or `dart.privateName`): an
/// identifier library and a description without spaces.
fn declaration(d: &VariableDeclarator<'_>) -> Option<Declaration> {
    let BindingPattern::BindingIdentifier(id) = &d.id else {
        return None;
    };
    let Some(Expression::CallExpression(c)) = &d.init else {
        return None;
    };
    if crate::unwrap::dart_member(&c.callee) != Some("privateName") || c.arguments.len() != 2 {
        return None;
    }
    let callee = match &c.callee {
        Expression::Identifier(i) => i.name.to_string(),
        Expression::StaticMemberExpression(m) => format!("dart.{}", m.property.name),
        _ => return None,
    };
    let Argument::Identifier(library) = &c.arguments[0] else {
        return None;
    };
    let Argument::StringLiteral(text) = &c.arguments[1] else {
        return None;
    };
    let description = text.value.as_str()?;
    if description.is_empty()
        || description
            .chars()
            .any(|c| !c.is_ascii_graphic() || c == '"' || c == '\\')
    {
        return None;
    }
    Some(Declaration {
        name: id.name.to_string(),
        callee,
        library: library.name.to_string(),
        description: description.to_string(),
    })
}

/// Drops the top-level statements that only read an extension symbol
/// (`dartx.markFixedList;`, left by an alias nobody reads): `dartx` is a
/// plain object of symbols, and reading one of them does nothing.
pub fn drop_bare_extension_reads(program: &mut Program<'_>) {
    let Some(body) = outer_body(program) else {
        return;
    };
    body.retain(|s| {
        !matches!(s, Statement::ExpressionStatement(e)
            if matches!(&e.expression, Expression::StaticMemberExpression(m)
                if matches!(&m.object, Expression::Identifier(o) if o.name == "dartx")))
    });
}

/// Name of the helper of [`group_extension_symbols`].
const SYMBOLS_HELPER: &str = "t$Y";

/// The bootstrap's `for (const n of [...]) dartx[n] = Symbol("dartx." + n)`
/// and the top-level aliases `$n = dartx.n` (`own_sdk::hoist_preludes`)
/// become one destructuring at the loop's place:
/// `var [$a, , $c] = t$Y(dartx, "a b c")`, with `t$Y` creating each symbol in
/// the same order and returning them. The aliases are `var`s of the same
/// scope, now initialized earlier — and never read before the loop, which
/// precedes every class. A name with a second alias keeps that one as it
/// was. Runs with [`group`], on the compressed tree; the names stay
/// reserved because their literals were seen before. Returns whether it
/// changed anything.
pub fn group_extension_symbols<'a>(allocator: &'a Allocator, program: &mut Program<'a>) -> bool {
    let Some(body) = outer_body(program) else {
        return false;
    };
    if mentions(body, SYMBOLS_HELPER) {
        return false;
    }
    // The loop: its index, the names and the `dartx` object's name.
    let mut found: Option<(usize, Vec<String>, String)> = None;
    for (i, s) in body.iter().enumerate() {
        if let Some((names, g)) = symbol_loop(s) {
            if found.is_some() {
                return false;
            }
            found = Some((i, names, g));
        }
    }
    let Some((at, names, g)) = found else {
        return false;
    };
    if names
        .iter()
        .any(|n| n.is_empty() || n.contains([' ', '"', '\\']))
    {
        return false;
    }
    // The aliases: `var` declarators `X = g.n` / `X = g["n"]` at the top
    // level, the first one per name.
    let mut alias: rustc_hash::FxHashMap<String, String> = rustc_hash::FxHashMap::default();
    for s in body.iter() {
        let Statement::VariableDeclaration(v) = s else {
            continue;
        };
        if v.kind != oxc_ast::ast::VariableDeclarationKind::Var {
            continue;
        }
        for d in &v.declarations {
            if let Some((x, n)) = alias_of(d, &g)
                && names.contains(&n)
                && !alias.contains_key(&n)
            {
                alias.insert(n, x);
            }
        }
    }
    if alias.is_empty() {
        return false;
    }
    let chosen: rustc_hash::FxHashSet<String> = alias.values().cloned().collect();
    for s in body.iter_mut() {
        let Statement::VariableDeclaration(v) = s else {
            continue;
        };
        if v.kind != oxc_ast::ast::VariableDeclarationKind::Var {
            continue;
        }
        let old = std::mem::replace(&mut v.declarations, oxc_allocator::Vec::new_in(&allocator));
        for d in old {
            let drop = alias_of(&d, &g)
                .is_some_and(|(x, n)| chosen.contains(&x) && alias.get(&n) == Some(&x));
            if !drop {
                v.declarations.push(d);
            }
        }
    }
    // Every name with its alias (a hole when it has none): the trailing
    // holes are left out.
    let mut pattern: Vec<&str> = names
        .iter()
        .map(|n| alias.get(n).map_or("", String::as_str))
        .collect();
    while pattern.last() == Some(&"") {
        pattern.pop();
    }
    let snippet = format!(
        "{SYMBOLS_HELPER} = (g, s) => s.split(\" \").map(n => g[n] = Symbol(\"dartx.\" + n)), [{}] = {SYMBOLS_HELPER}({g}, {})",
        pattern.join(", "),
        dartforge_emit_js::js::string_literal(&names.join(" "))
    );
    let text = allocator.alloc_str(&format!("var {snippet};"));
    let parsed = oxc_parser::Parser::new(allocator, text, oxc_span::SourceType::cjs()).parse();
    let Some(statement) = parsed.program.body.into_iter().next() else {
        return false;
    };
    body[at] = statement;
    // A declaration left without declarators is not valid JS.
    body.retain(|s| !matches!(s, Statement::VariableDeclaration(v) if v.declarations.is_empty()));
    true
}

/// `for (const n of <names>) g[n] = Symbol("dartx." + n)`, with `<names>` an
/// array of strings or `"a.b".split(".")` (compression's form): the names and
/// `g`.
fn symbol_loop(s: &Statement<'_>) -> Option<(Vec<String>, String)> {
    let Statement::ForOfStatement(f) = s else {
        return None;
    };
    let names: Vec<String> = match &f.right {
        Expression::ArrayExpression(a) => a
            .elements
            .iter()
            .map(|e| match e {
                oxc_ast::ast::ArrayExpressionElement::StringLiteral(l) => {
                    l.value.as_str().map(str::to_string)
                }
                _ => None,
            })
            .collect::<Option<_>>()?,
        Expression::CallExpression(c) => {
            let Expression::StaticMemberExpression(m) = &c.callee else {
                return None;
            };
            let (Expression::StringLiteral(text), [Argument::StringLiteral(sep)]) =
                (&m.object, &c.arguments[..])
            else {
                return None;
            };
            if m.property.name != "split" || sep.value.is_empty() {
                return None;
            }
            text.value
                .as_str()?
                .split(sep.value.as_str()?)
                .map(str::to_string)
                .collect()
        }
        _ => return None,
    };
    let Statement::ExpressionStatement(e) = &f.body else {
        return None;
    };
    let Expression::AssignmentExpression(a) = &e.expression else {
        return None;
    };
    let oxc_ast::ast::AssignmentTarget::ComputedMemberExpression(m) = &a.left else {
        return None;
    };
    let Expression::Identifier(g) = &m.object else {
        return None;
    };
    let Expression::CallExpression(sym) = &a.right else {
        return None;
    };
    if !matches!(&sym.callee, Expression::Identifier(i) if i.name == "Symbol") {
        return None;
    }
    Some((names, g.name.to_string()))
}

/// `X = g.n` or `X = g["n"]`: `(X, n)`.
fn alias_of(d: &VariableDeclarator<'_>, g: &str) -> Option<(String, String)> {
    let BindingPattern::BindingIdentifier(id) = &d.id else {
        return None;
    };
    let n = match d.init.as_ref()? {
        Expression::StaticMemberExpression(m) if matches!(&m.object, Expression::Identifier(o) if o.name == g) => {
            m.property.name.to_string()
        }
        Expression::ComputedMemberExpression(m) if matches!(&m.object, Expression::Identifier(o) if o.name == g) => {
            match &m.expression {
                Expression::StringLiteral(l) => l.value.as_str()?.to_string(),
                _ => return None,
            }
        }
        _ => return None,
    };
    Some((id.name.to_string(), n))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> (String, Vec<String>) {
        let allocator = Allocator::default();
        let parsed = oxc_parser::Parser::new(&allocator, src, oxc_span::SourceType::cjs()).parse();
        assert!(parsed.diagnostics.is_empty());
        let mut program = parsed.program;
        let d = group(&allocator, &mut program, u32::MAX);
        (oxc_codegen::Codegen::new().build(&program).code, d)
    }

    fn decls(lines: &[(&str, &str, &str)]) -> String {
        lines
            .iter()
            .map(|(n, l, d)| format!("{n} = dart$$privateName({l}, \"{d}\")"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    #[test]
    fn a_run_becomes_one_destructuring_per_library() {
        let body = decls(&[
            ("a", "core", "_a"),
            ("b", "rti", "_b"),
            ("c", "core", "_c"),
            ("d", "rti", "_d"),
            ("e", "core", "_e"),
            ("f", "rti", "_b"),
            ("g", "core", "Box.value"),
        ]);
        let src = format!(
            "(function () {{\nvar dart$$privateName = function (l, n) {{}}, {body}, z = 1;\nuse(a, f, g);\n}})();\n"
        );
        let (out, descs) = run(&src);
        // A storage symbol (`Box.value`) is a fresh symbol without description.
        assert!(
            out.contains(
                "t$V = (l, s) => s.split(\" \").map((n) => n == \".\" ? Symbol() : dart$$privateName(l, n))"
            ),
            "{out}"
        );
        assert!(
            out.contains("[a, c, e, g] = t$V(core, \"_a _c _e .\")"),
            "{out}"
        );
        assert!(out.contains("[b, d] = t$V(rti, \"_b _d\")"), "{out}");
        assert!(out.contains("f = b, z = 1"), "{out}");
        assert_eq!(descs, ["_a", "_b", "_c", "_d", "_e", "Box.value"]);
        let allocator = Allocator::default();
        let parsed = oxc_parser::Parser::new(&allocator, &out, oxc_span::SourceType::cjs()).parse();
        assert!(parsed.diagnostics.is_empty(), "{out}");
    }

    #[test]
    fn only_key_symbols_lose_their_description() {
        let body = decls(&[
            ("a", "core", "_a"),
            ("b", "core", "_b"),
            ("c", "core", "_c"),
            ("d", "core", "_d"),
            ("e", "core", "_e"),
            ("f", "core", "_f"),
            ("g", "core", "_g"),
        ]);
        // `a` is a member key, `b` an argument, `c` a key through an alias,
        // `d` a key through an alias that is passed on, `e` an object-literal
        // key, `f` a class member key, `g` unused; then `z` creates `_f` again.
        let src = format!(
            "(function () {{\nvar dart$$privateName = function (l, n) {{}}, {body};\nvar ca = c, da = d;\no[a] = o[ca](); dsend(o, b); use(da); defineLazy(o, {{ get [e]() {{ return 1; }} }});\nclass K {{ [f]() {{}} }}\n}})();\n"
        );
        let allocator = Allocator::default();
        let parsed = oxc_parser::Parser::new(&allocator, &src, oxc_span::SourceType::cjs()).parse();
        assert!(parsed.diagnostics.is_empty());
        let mut program = parsed.program;
        group(&allocator, &mut program, u32::MAX);
        bare_member_symbols(&allocator, &mut program);
        let out = oxc_codegen::Codegen::new().build(&program).code;
        assert!(
            out.contains("[a, b, c, d, e, f, g] = t$V(core, \". _b . _d _e . .\")"),
            "{out}"
        );
        let src2 = src.replace(
            "class K",
            "function z() {\nreturn dart$$privateName(core, \"_f\");\n}\nclass K",
        );
        let parsed =
            oxc_parser::Parser::new(&allocator, &src2, oxc_span::SourceType::cjs()).parse();
        let mut program = parsed.program;
        group(&allocator, &mut program, u32::MAX);
        bare_member_symbols(&allocator, &mut program);
        let out = oxc_codegen::Codegen::new().build(&program).code;
        assert!(out.contains("_e _f ."), "{out}");
    }

    #[test]
    fn groups_of_fresh_symbols_merge_into_one_destructuring() {
        let core = decls(&[
            ("a", "core", "_a"),
            ("b", "core", "_b"),
            ("c", "core", "_c"),
        ]);
        let rti = decls(&[("d", "rti", "_d"), ("e", "rti", "_e"), ("f", "rti", "_f")]);
        let src = format!(
            "(function () {{\nvar dart$$privateName = function (l, n) {{}}, {core}, {rti}, K = class {{ [a]() {{}} }};\nvar x = c;\no[a] = o[b](o[x]); o[d] = o[f];\n}})();\n"
        );
        let allocator = Allocator::default();
        let parsed = oxc_parser::Parser::new(&allocator, &src, oxc_span::SourceType::cjs()).parse();
        let mut program = parsed.program;
        group(&allocator, &mut program, u32::MAX);
        bare_member_symbols(&allocator, &mut program);
        let out = oxc_codegen::Codegen::new().build(&program).code;
        assert!(
            out.contains("[a, b, c, d, e, f] = Array.from(Array(6), Symbol), K = class"),
            "{out}"
        );
        assert!(!out.contains("t$V"), "{out}");
        let reparsed =
            oxc_parser::Parser::new(&allocator, &out, oxc_span::SourceType::cjs()).parse();
        assert!(reparsed.diagnostics.is_empty(), "{out}");
    }

    #[test]
    fn extension_symbols_and_their_aliases_become_one_destructuring() {
        let src = "(function () {\nvar dartx = {};\nfor (const n of \"a.b.c.d\".split(\".\")) dartx[n] = Symbol(\"dartx.\" + n);\nvar x = 1, $a = dartx.a, $c = dartx[\"c\"], $a2 = dartx.a;\nvar $d = dartx.d;\nuse($a, $c, $a2, $d);\n})();\n";
        let allocator = Allocator::default();
        let parsed = oxc_parser::Parser::new(&allocator, src, oxc_span::SourceType::cjs()).parse();
        let mut program = parsed.program;
        assert!(group_extension_symbols(&allocator, &mut program));
        let out = oxc_codegen::Codegen::new().build(&program).code;
        assert!(
            out.contains("[$a, , $c, $d] = t$Y(dartx, \"a b c d\")"),
            "{out}"
        );
        let allocator2 = Allocator::default();
        let reparsed =
            oxc_parser::Parser::new(&allocator2, &out, oxc_span::SourceType::cjs()).parse();
        assert!(reparsed.diagnostics.is_empty(), "{out}");
        assert!(!out.contains("for ("), "{out}");
        assert!(out.contains("var x = 1, $a2 = dartx.a;"), "{out}");
    }

    #[test]
    fn short_runs_nested_scopes_and_odd_descriptions_stay() {
        let short = decls(&[("a", "core", "_a"), ("b", "core", "_b")]);
        let (out, _) = run(&format!("(function () {{\nvar {short};\n}})();\n"));
        assert!(!out.contains("t$V"), "{out}");
        let six = decls(&[
            ("a", "core", "_a"),
            ("b", "core", "_b"),
            ("c", "core", "_c"),
            ("d", "core", "_d"),
            ("e", "core", "_e"),
            ("f", "core", "_f"),
        ]);
        let (out, _) = run(&format!(
            "(function () {{\n(function () {{\nvar {six};\n}})();\n}})();\n"
        ));
        assert!(!out.contains("t$V"), "{out}");
        let (out, _) = run(&format!(
            "(function () {{\nvar {six}, g = dart$$privateName(core, \"a b\");\n}})();\n"
        ));
        assert!(
            out.contains("g = dart$$privateName(core, \"a b\")"),
            "{out}"
        );
        assert!(out.contains("[a, b, c, d, e, f] = t$V(core"), "{out}");
    }
}
