//! Short names for the bindings of the whole file: the algorithm of
//! `oxc_mangler` 0.155 (MIT), with the same names as a result, and the liveness
//! of the slots kept by scope.
//!
//! Two bindings share a *slot*, and so a name, when no scope sees both. The
//! original keeps, for every slot, a bit for every scope of the file. A program
//! of a thousand components has tens of thousands of slots and hundreds of
//! thousands of scopes, almost all of those bits are zero, and they were half
//! a gigabyte: the highest point of the whole compilation. Here each scope
//! lists the slots that live through it, until its own bindings are named.

use oxc_ast::ast::Program;
use oxc_semantic::{Reference, ScopeId, Scoping, SemanticBuilder, SymbolId};
use rustc_hash::FxHashSet as HashSet;

/// A slot and its bindings.
struct Slot {
    /// Slots are born in declaration order.
    number: u32,
    references: usize,
    symbols: Vec<SymbolId>,
}

/// Names every binding of `program`, top level included; the printer takes the
/// names from the result. `None` when a class has private elements (`#x`),
/// which the emitter never writes: they need `oxc`'s own pass.
///
/// With parts (`parts.rs`), the declarations only one part cites move into
/// it first ([`crate::parts::plan_moves`]): they are named as the part's
/// locals; the caller moves them in the tree ([`crate::parts::cut_tree`]).
/// `parts`: the file may have parts (otherwise there is nothing to plan).
pub fn mangle(program: &Program<'_>, parts: bool) -> Option<(Scoping, crate::parts::Plan)> {
    let mut semantic = SemanticBuilder::new()
        .with_build_nodes(true)
        .with_class_table(true)
        .build(program)
        .semantic;
    if (semantic.classes().elements.iter().flatten()).any(|element| element.is_private) {
        return None;
    }
    let (scoping, nodes) = semantic.scoping_mut_and_nodes();
    let moves = if parts {
        crate::parts::plan_moves(program, scoping)
    } else {
        crate::parts::Plan::default()
    };
    let scopes = scoping.scopes_len();
    let mut slots: Vec<Slot> = Vec::new();
    let mut assigned: Vec<u32> = vec![u32::MAX; scoping.symbols_len()];
    // The slots that live through each scope not yet visited. A scope is
    // visited before the ones inside it, and only marks those.
    let mut live: Vec<Vec<u32>> = vec![Vec::new(); scopes];
    // For each scope, the last symbol that marked it and the last visited scope
    // that it contains or is (plus one; 0 is none).
    let mut marked: Vec<u32> = vec![0; scopes];
    let mut contains: Vec<u32> = vec![0; scopes];
    // Names that a direct `eval` sees stay, and nothing may take them.
    let mut eval_names: HashSet<String> = HashSet::default();
    let mut bindings: Vec<SymbolId> = Vec::new();
    for (scope, names) in scoping.iter_bindings() {
        let mut busy = std::mem::take(&mut live[scope.index()]);
        if names.is_empty() {
            continue;
        }
        if scoping.scope_flags(scope).contains_direct_eval() {
            eval_names.extend(names.keys().map(|n| n.as_str().to_string()));
            continue;
        }
        let keeps_name = |s: SymbolId| scoping.symbol_name(s) == "arguments";
        bindings.clear();
        bindings.extend(names.values().copied().filter(|&s| !keeps_name(s)));
        if bindings.is_empty() {
            continue;
        }
        // In declaration order.
        bindings.sort_unstable();
        busy.sort_unstable();
        let mut busy = busy.into_iter().peekable();
        let stamp = scope.index() as u32 + 1;
        for above in scoping.scope_ancestors(scope) {
            contains[above.index()] = stamp;
        }
        let mut next = 0;
        for &symbol in &bindings {
            // The first slot that does not live through the scope, or a new one.
            while let Some(b) = busy.next_if(|&b| b <= next) {
                if b == next {
                    next += 1;
                }
            }
            let slot = next;
            next += 1;
            if slot as usize == slots.len() {
                slots.push(Slot {
                    number: slot,
                    references: 0,
                    symbols: Vec::new(),
                });
            }
            assigned[symbol.index()] = slot;
            // `var` is hoisted: the scope where it is written counts too.
            let written = std::iter::once(scoping.symbol_declaration(symbol))
                .chain((scoping.symbol_redeclarations(symbol).iter()).map(|r| r.declaration))
                .map(|node| nodes.get_node(node).scope_id());
            let read = scoping
                .get_resolved_references(symbol)
                .map(Reference::scope_id);
            let mark = symbol.index() as u32 + 1;
            for used in read.chain(written) {
                for inner in scoping.scope_ancestors(used) {
                    let i = inner.index();
                    if contains[i] == stamp || marked[i] == mark {
                        break;
                    }
                    marked[i] = mark;
                    live[i].push(slot);
                }
            }
        }
        if let Some((hidden, shadower)) = shadowed_function_name(scoping, nodes, scope)
            && !keeps_name(hidden)
            && assigned[shadower.index()] != u32::MAX
        {
            assigned[hidden.index()] = assigned[shadower.index()];
        }
    }
    drop((live, marked, contains));
    for (i, &slot) in assigned.iter().enumerate() {
        if let Some(s) = slots.get_mut(slot as usize) {
            let symbol = SymbolId::from_usize(i);
            s.references += scoping.get_resolved_reference_ids(symbol).len();
            s.symbols.push(symbol);
        }
    }
    // The shortest names for the slots with more references.
    slots.sort_unstable_by_key(|s| std::cmp::Reverse(s.references));
    let names: Vec<String> = {
        let free: HashSet<&str> = (scoping.root_unresolved_references().keys())
            .map(|n| n.as_str())
            .collect();
        let taken = |n: &str| {
            oxc_syntax::keyword::is_reserved_keyword(n)
                || n == "arguments"
                || free.contains(n)
                || eval_names.contains(n)
        };
        (0..)
            .map(|k| oxc_mangler::base54(k).as_str().to_string())
            .filter(|n| !taken(n))
            .take(slots.len())
            .collect()
    };
    // Within one length, in declaration order: neighbours get similar names,
    // which compress better.
    let mut rest = slots.as_mut_slice();
    for same_length in names.chunk_by(|a, b| a.len() == b.len()) {
        let (now, later) = rest.split_at_mut(same_length.len());
        now.sort_unstable_by_key(|s| s.number);
        for (slot, name) in now.iter().zip(same_length) {
            scoping.set_symbol_names(&slot.symbols, name.as_str().into());
        }
        rest = later;
    }
    Some((semantic.into_scoping(), moves))
}

/// The name of a function expression whose body declares the same name, and
/// that declaration (`(function f() { var f; })`): the binding of the
/// expression is in no scope, and must keep the name of the one that hides it.
fn shadowed_function_name(
    scoping: &Scoping,
    nodes: &oxc_semantic::AstNodes<'_>,
    scope: ScopeId,
) -> Option<(SymbolId, SymbolId)> {
    if !scoping.scope_flags(scope).is_function() {
        return None;
    }
    let function = nodes.kind(scoping.get_node_id(scope)).as_function()?;
    let id = function.id.as_ref().filter(|_| function.is_expression())?;
    let shadower = *scoping.get_bindings(scope).get(&id.name)?;
    (shadower != id.symbol_id()).then(|| (id.symbol_id(), shadower))
}

#[cfg(test)]
mod tests {
    use oxc_allocator::Allocator;
    use oxc_codegen::{Codegen, CodegenOptions};
    use oxc_parser::Parser;
    use oxc_span::SourceType;

    fn print(program: &oxc_ast::ast::Program<'_>, scoping: oxc_semantic::Scoping) -> String {
        Codegen::new()
            .with_options(CodegenOptions::minify())
            .with_scoping(Some(scoping))
            .build(program)
            .code
    }

    /// Our names and those of `oxc_mangler`.
    fn both(source: &str) -> (Option<String>, String) {
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, source, SourceType::cjs()).parse();
        assert!(parsed.diagnostics.is_empty(), "{source}");
        let ours = super::mangle(&parsed.program, false).map(|(s, _)| print(&parsed.program, s));
        let theirs = oxc_mangler::Mangler::new()
            .with_options(oxc_mangler::MangleOptions {
                top_level: Some(true),
                ..oxc_mangler::MangleOptions::default()
            })
            .build(&parsed.program);
        (ours, print(&parsed.program, theirs.scoping))
    }

    #[test]
    fn names_are_those_of_oxc() {
        for source in [
            "",
            "var a0 = 1, b0 = a0; function foo(x, y) { let z = x + b0; { let w = z; y(w); } }",
            // Hoisting, redeclaration, loops, catch.
            "function f(n) { { var late = n; let y = late; g(y); } for (var i = 0; i < n; i++) \
             { var i; h(i); } try { k(); } catch (e) { var e = 1; } return late; }",
            // The name of a function expression that its body hides.
            "x = function inner() { var inner = 1; return inner; }; y = function self() { return self; };",
            // Unresolved globals and `arguments` keep their names.
            "function q() { var t = arguments; e(t); n(t); return (() => arguments)(); }",
            // A direct `eval` keeps what it sees.
            "var out = 1; function has(secret) { let inner = secret; return eval('inner'); } has(out);",
            "class Base { m(p) { return p; } } class D extends Base { m(p) { return super.m(p); } } new D();",
        ] {
            let (ours, theirs) = both(source);
            assert_eq!(ours.as_deref(), Some(theirs.as_str()), "{source}");
        }
        // Enough bindings for names of two and three letters, shared by scopes.
        let mut many = String::new();
        for i in 0..4000 {
            many.push_str(&format!(
                "var top{i} = {i}; function fn{i}(p, q) {{ let r = p + top{}; return () => q(r, fn{}); }}\n",
                i * 7 % (i + 1),
                i * 3 % (i + 1),
            ));
        }
        let (ours, theirs) = both(&many);
        assert!(ours.as_deref() == Some(theirs.as_str()));
    }

    #[test]
    fn private_elements_are_left_to_oxc() {
        assert!(
            both("class C { #x = 1; get() { return this.#x; } } new C();")
                .0
                .is_none()
        );
    }
}
